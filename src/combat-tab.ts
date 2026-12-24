// L'onglet « Combats » de la fenêtre principale : écrire des plans de combat,
// les partager, et lancer le suivi du combat.
//
// Toutes les règles sont côté Rust (combat_app.rs). Ici, on envoie des
// actions (`act`) et on redessine l'état que Rust renvoie, ou qu'il annonce
// avec l'événement `combat-changed` quand il change ailleurs (bandeau,
// raccourci, changement de fenêtre pendant un combat).
//
// Les textes d'un plan peuvent venir d'un inconnu : toujours `textContent`
// ou `value`, jamais `innerHTML`.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { classBadge, CLASSES, className } from "./classes";
import {
  applyCombat,
  candidates,
  CombatAction,
  CombatPlan,
  CombatRole,
  CombatState,
  copyMessage,
  dropIndex,
  previewText,
  readCombat,
  roleLabel,
  selectedPlan,
  SharedPlan,
} from "./combat";
import { updateGrid } from "./combat-grid";
import { copyText, handler, iconButton } from "./common";

/** La taille maximale d'un fichier de plan (MAX_JSON_BYTES dans combat_share.rs). */
const MAX_FILE_BYTES = 1_048_576;

const el = (id: string) => document.getElementById(id)!;
const input = (id: string) => el(id) as HTMLInputElement;
const button = (id: string) => el(id) as HTMLButtonElement;
const area = (id: string) => el(id) as HTMLTextAreaElement;

/** Le dernier état reçu de Rust (`undefined` avant le premier). */
let state: CombatState | undefined;
/** Vrai si un redessin des rôles attend la fin d'une saisie ou d'un glisser. */
let rolesPending = false;
let dragging = false;
/** Le texte du plan à importer, une fois vérifié par Rust. */
let importText: string | null = null;

// ---------------------------------------------------------------------------
// Échanges avec Rust
// ---------------------------------------------------------------------------

function showError(text: string | null): void {
  el("combat-error").textContent = text ?? "";
  el("combat-error").hidden = text === null;
}

/**
 * Envoie une action et redessine. Rend les lignes de notes illisibles, ou
 * `null` si Rust a refusé l'action (le message est alors affiché en haut).
 */
function act(action: CombatAction): Promise<string[] | null> {
  const task = send(action);
  lastSent = task;
  return task;
}

/** La dernière action envoyée, pour l'attendre avant de fermer. */
let lastSent: Promise<unknown> = Promise.resolve();

/**
 * Enregistre la saisie en cours avant la fermeture (Alt+F4 pendant qu'on
 * tape) : quitter un champ envoie son contenu, puis on attend Rust. Pas plus
 * d'une seconde : rien ne doit empêcher de fermer.
 */
export async function finishCombatEdits(): Promise<void> {
  if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
  await Promise.race([lastSent, new Promise((resolve) => setTimeout(resolve, 1000))]);
}

async function send(action: CombatAction): Promise<string[] | null> {
  try {
    const reply = await applyCombat(action);
    showError(reply.saveError && `Plan non enregistré : ${reply.saveError}`);
    render(reply.state);
    return reply.unreadable;
  } catch (error) {
    showError(String(error));
    if (state) render(state); // une case cochée à tort se décoche
    return null;
  }
}

/** Relit l'état : l'onglet s'affiche, ou un personnage vient d'arriver. */
export async function refreshCombat(): Promise<void> {
  if (!el("tab-combat").hidden) render(await readCombat());
}

/** Exécute `action` avec le plan choisi, s'il y en a un. */
const withPlan = (action: (plan: CombatPlan) => Promise<unknown>) =>
  handler(async () => {
    const plan = state && selectedPlan(state);
    if (plan) await action(plan);
  });

// ---------------------------------------------------------------------------
// Dessin
// ---------------------------------------------------------------------------

function render(next: CombatState): void {
  state = next;
  const plan = selectedPlan(next);
  const wasEmpty = el("combat-content").hidden;
  el("combat-empty").hidden = plan !== null;
  el("combat-content").hidden = plan === null;
  if (wasEmpty !== (plan === null)) placePanels();
  applyCombatWidth();
  el("combat-notes-name-row").hidden = plan !== null;
  el("combat-notes-title").textContent = plan ? "Importer des notes" : "Coller mes notes";
  button("combat-notes-submit").textContent = plan ? "Remplir le tableau" : "Créer le plan";
  if (!plan) return;

  renderPlanList(next);
  input("combat-active").checked = next.fight.active;
  input("combat-auto").checked = next.fight.auto;
  renderRoles();
  updateGrid(el("combat-grid") as HTMLTableElement, next, plan, (planId, turn, roleId, lines) => {
    void act({ type: "setActions", planId, turn, roleId, lines });
  });
}

/** La fenêtre s'élargit pour la grille, seulement quand elle est affichée. */
export function applyCombatWidth(): void {
  const shown = !el("tab-combat").hidden && !el("combat-content").hidden;
  el("root").classList.toggle("wide", shown);
}

/**
 * Les panneaux « notes » et « importer » servent avec ou sans plan : on les
 * range près des boutons qui les ouvrent.
 */
function placePanels(): void {
  const empty = el("combat-content").hidden;
  el(empty ? "combat-empty" : "combat-turns").append(el("combat-notes"));
  el(empty ? "combat-empty" : "combat-share").append(el("combat-import"));
}

function renderPlanList(current: CombatState): void {
  const list = el("combat-plan-list") as HTMLSelectElement;
  const options = current.plans.map((plan) => new Option(plan.name, String(plan.id)));
  // Ne pas toucher à une liste identique : elle est peut-être dépliée.
  const same =
    list.options.length === options.length &&
    options.every((o, i) => o.value === list.options[i].value && o.text === list.options[i].text);
  if (!same) list.replaceChildren(...options);
  list.value = String(current.fight.plan);
}

// ---------------------------------------------------------------------------
// Ordre de jeu
// ---------------------------------------------------------------------------

/** Les vignettes des rôles. Attend la fin d'une saisie ou d'un glisser. */
function renderRoles(): void {
  const plan = state && selectedPlan(state);
  if (!state || !plan) return;
  const list = el("combat-roles");
  const focused = document.activeElement;
  const typing = focused instanceof HTMLInputElement || focused instanceof HTMLSelectElement;
  if (dragging || (typing && list.contains(focused))) {
    rolesPending = true;
    return;
  }
  rolesPending = false;
  const current = state;
  if (plan.roles.length === 0) {
    const empty = document.createElement("span");
    empty.className = "empty";
    empty.textContent = "Ajoutez les personnages dans l'ordre où ils jouent.";
    list.replaceChildren(empty);
    return;
  }
  list.replaceChildren(...plan.roles.map((role) => roleChip(current, plan, role)));
}

/** La vignette d'un rôle : poignée, classe, nom, « C'est moi », ✕. */
function roleChip(current: CombatState, plan: CombatPlan, role: CombatRole): HTMLElement {
  const label = roleLabel(current, plan, role);
  const mine = current.mine[role.id] !== undefined;
  const chip = document.createElement("div");
  chip.className = `role-chip ${mine ? "mine" : "ally"}`;

  const grip = document.createElement("span");
  grip.className = "grip";
  grip.textContent = "⠿";
  grip.title = "Glisser pour changer l'ordre de jeu";
  enableRoleDrag(grip, chip, role.id);
  chip.append(grip, classBadge(role.class));

  const others = candidates(current, plan, role);
  if (role.linked) {
    const name = document.createElement("span");
    name.className = "role-name";
    name.textContent = role.linked;
    const unlink = iconButton("✕ lien", `Ce rôle n'est plus joué par ${role.linked}`, () => {
      void act({ type: "linkRole", roleId: role.id, character: null });
    });
    chip.append(name, unlink);
  } else {
    chip.append(...nameField(current, plan, role, others));
    if (!mine && others.length > 0) chip.append(linkList(role, label, others));
  }

  chip.append(
    iconButton(
      "✕",
      `Retirer ${label} du plan`,
      handler(() => removeRole(plan, role, label)),
    ),
  );
  return chip;
}

/** Le nom (facultatif) du personnage, avec les miens en suggestion. */
function nameField(
  current: CombatState,
  plan: CombatPlan,
  role: CombatRole,
  suggestions: string[],
): HTMLElement[] {
  const field = document.createElement("input");
  field.type = "text";
  field.value = role.name;
  field.placeholder = roleLabel(current, plan, { ...role, name: "" });
  field.title = "Nom du personnage (facultatif)";
  field.setAttribute("aria-label", `Nom du personnage ${className(role.class)} (facultatif)`);
  const list = document.createElement("datalist");
  list.id = `combat-names-${role.id}`;
  list.append(...suggestions.map((name) => new Option(name, name)));
  field.setAttribute("list", list.id);
  field.addEventListener("change", () => {
    void act({ type: "renameRole", roleId: role.id, name: field.value });
  });
  field.addEventListener("keydown", (event) => {
    if (event.key === "Enter") field.blur();
  });
  return [field, list];
}

/** « C'est moi : … » : dire lequel de mes personnages tient ce rôle. */
function linkList(role: CombatRole, label: string, names: string[]): HTMLSelectElement {
  const list = document.createElement("select");
  list.setAttribute("aria-label", `Mon personnage qui joue ${label}`);
  list.append(new Option("C'est moi : …", ""), ...names.map((name) => new Option(name, name)));
  list.addEventListener("change", () => {
    const character = list.value;
    list.blur(); // le choix est fait : la vignette peut être redessinée
    if (character) void act({ type: "linkRole", roleId: role.id, character });
  });
  return list;
}

async function removeRole(plan: CombatPlan, role: CombatRole, label: string): Promise<void> {
  const planned = plan.turns.some((turn) => (turn.actions[role.id] ?? []).length > 0);
  if (planned && !confirm(`Retirer ${label} du plan ? Ses actions seront effacées.`)) return;
  await act({ type: "removeRole", roleId: role.id });
}

/**
 * Glisser une vignette par sa poignée. Rien ne bouge pendant le geste : un
 * trait montre où la vignette ira.
 */
function enableRoleDrag(grip: HTMLElement, chip: HTMLElement, roleId: number): void {
  grip.addEventListener("pointerdown", (down) => {
    if (down.button !== 0) return;
    down.preventDefault(); // pas de sélection de texte
    dragging = true;
    chip.classList.add("dragging");
    const chips = [...el("combat-roles").querySelectorAll<HTMLElement>(".role-chip")];
    const from = chips.indexOf(chip);
    let target = from;

    const clearMark = () =>
      chips.forEach((other) => other.classList.remove("drop-before", "drop-after"));
    const onMove = (move: PointerEvent) => {
      const boxes = chips.map((other) => other.getBoundingClientRect());
      target = dropIndex(boxes, move.clientX, move.clientY);
      clearMark();
      if (target < chips.length) chips[target].classList.add("drop-before");
      else chips[chips.length - 1].classList.add("drop-after");
    };
    const stop = () => {
      document.removeEventListener("pointermove", onMove);
      document.removeEventListener("pointerup", onUp);
      document.removeEventListener("pointercancel", stop);
      clearMark();
      chip.classList.remove("dragging");
      dragging = false;
      if (rolesPending) renderRoles();
    };
    const onUp = () => {
      stop();
      // La vignette libère sa place : tout ce qui la suit avance d'un cran.
      const to = target > from ? target - 1 : target;
      if (to !== from) void act({ type: "moveRole", roleId, to });
    };
    document.addEventListener("pointermove", onMove);
    document.addEventListener("pointerup", onUp);
    document.addEventListener("pointercancel", stop);
  });
}

/** Les 19 symboles de « + Personnage ». Un clic ajoute un rôle à la fin. */
function fillClassPicker(): void {
  const choices = Object.keys(CLASSES).map((key) => {
    const choice = document.createElement("button");
    choice.type = "button";
    choice.className = "small";
    choice.title = className(key);
    choice.setAttribute("aria-label", `Ajouter ${className(key)}`);
    choice.append(classBadge(key));
    choice.addEventListener(
      "click",
      withPlan((plan) => act({ type: "addRole", planId: plan.id, class: key })),
    );
    return choice;
  });
  el("combat-classes").append(...choices);
}

// ---------------------------------------------------------------------------
// Plans : créer, renommer, supprimer
// ---------------------------------------------------------------------------

async function createPlan(): Promise<void> {
  if ((await act({ type: "createPlan", name: "" })) === null) return;
  startRename(); // autant lui donner son nom tout de suite
}

/** Le champ de renommage prend la place de la liste des plans. */
function startRename(): void {
  const plan = state && selectedPlan(state);
  if (!plan) return;
  const field = input("combat-rename");
  field.value = plan.name;
  field.dataset.plan = String(plan.id);
  field.hidden = false;
  el("combat-plan-list").hidden = true;
  field.focus();
  field.select();
}

/** Entrée ou clic ailleurs : on enregistre ; Échap : on abandonne. */
async function endRename(keep: boolean): Promise<void> {
  const field = input("combat-rename");
  if (field.hidden) return; // déjà fini (Entrée fait aussi perdre le focus)
  field.hidden = true;
  el("combat-plan-list").hidden = false;
  const name = field.value.trim();
  if (keep && name) await act({ type: "renamePlan", planId: Number(field.dataset.plan), name });
}

async function deletePlan(plan: CombatPlan): Promise<void> {
  if (!confirm(`Supprimer le plan « ${plan.name} » ?`)) return;
  await act({ type: "deletePlan", planId: plan.id });
}

// ---------------------------------------------------------------------------
// Coller des notes
// ---------------------------------------------------------------------------

function openNotes(): void {
  el("combat-import").hidden = true;
  el("combat-notes").hidden = false;
  area("combat-notes-text").focus();
}

function closeNotes(): void {
  el("combat-notes").hidden = true;
  input("combat-notes-name").value = "";
  area("combat-notes-text").value = "";
  showUnreadable([]);
}

function showUnreadable(lines: string[]): void {
  el("combat-unreadable").hidden = lines.length === 0;
  el("combat-unreadable-lines").replaceChildren(
    ...lines.map((line) => {
      const item = document.createElement("li");
      item.textContent = line;
      return item;
    }),
  );
}

async function onNotes(event: SubmitEvent): Promise<void> {
  event.preventDefault();
  const text = area("combat-notes-text").value;
  if (!text.trim() || !state) return;
  const plan = selectedPlan(state);
  const unreadable = await act(
    plan
      ? { type: "importNotes", planId: plan.id, text }
      : { type: "createFromNotes", name: input("combat-notes-name").value, text },
  );
  if (unreadable === null) return; // refusé : la saisie reste là
  if (unreadable.length === 0) {
    closeNotes();
    return;
  }
  // On ne garde que ces lignes : les corriger et réessayer ne double pas
  // celles qui sont déjà dans le plan.
  area("combat-notes-text").value = unreadable.join("\n");
  showUnreadable(unreadable);
}

// ---------------------------------------------------------------------------
// Partager et importer
// ---------------------------------------------------------------------------

function showShareResult(text: string): void {
  el("combat-share-result").textContent = text;
}

async function copyCode(plan: CombatPlan): Promise<void> {
  try {
    const code = await invoke<string>("combat_code", { planId: plan.id });
    await copyText(code);
    showShareResult(copyMessage(code));
  } catch (error) {
    showShareResult(`Échec : ${String(error)}`);
  }
}

async function saveFile(plan: CombatPlan): Promise<void> {
  try {
    const saved = await invoke<boolean>("combat_save_file", { planId: plan.id });
    showShareResult(saved ? "Fichier enregistré." : "");
  } catch (error) {
    showShareResult(`Échec : ${String(error)}`);
  }
}

function openImport(): void {
  el("combat-notes").hidden = true;
  el("combat-import").hidden = false;
  area("combat-import-text").focus();
}

function closeImport(): void {
  el("combat-import").hidden = true;
  area("combat-import-text").value = "";
  input("combat-import-file").value = "";
  void preview("");
}

/** Numéro du dernier aperçu demandé : une réponse en retard est ignorée. */
let previews = 0;

/** Fait lire un plan reçu par Rust et montre ce qu'il contient. */
async function preview(text: string): Promise<void> {
  const request = ++previews;
  importText = null;
  button("combat-import-add").disabled = true;
  let message = "";
  let plan: SharedPlan | null = null;
  if (text.trim()) {
    try {
      plan = await invoke<SharedPlan>("combat_preview", { text });
      message = previewText(plan);
    } catch (error) {
      message = String(error);
    }
  }
  if (request !== previews) return;
  el("combat-import-preview").textContent = message;
  el("combat-import-preview").classList.toggle("error", plan === null);
  el("combat-import-roles").replaceChildren(
    ...(plan?.roles ?? []).map((role) => {
      const badge = document.createElement("span");
      badge.className = "role ally";
      const name = document.createElement("span");
      name.className = "role-name";
      name.textContent = role.name || className(role.class);
      badge.append(classBadge(role.class), name);
      return badge;
    }),
  );
  if (plan) {
    importText = text;
    button("combat-import-add").disabled = false;
  }
}

async function onImportFile(): Promise<void> {
  const file = input("combat-import-file").files?.[0];
  if (!file) return;
  area("combat-import-text").value = "";
  if (file.size > MAX_FILE_BYTES) {
    await preview("");
    el("combat-import-preview").textContent = "Ce plan est trop gros.";
    return;
  }
  await preview(await file.text());
}

async function onImport(event: SubmitEvent): Promise<void> {
  event.preventDefault();
  if (importText === null) return;
  if ((await act({ type: "importPlan", text: importText })) !== null) closeImport();
}

// ---------------------------------------------------------------------------
// Démarrage
// ---------------------------------------------------------------------------

/** Prépare l'onglet Combats. À appeler une fois, au démarrage de la fenêtre. */
export async function startCombatTab(): Promise<void> {
  const onClick = (id: string, action: () => void) => el(id).addEventListener("click", action);

  // Sans plan.
  onClick("combat-start-notes", openNotes);
  onClick("combat-start-empty", handler(createPlan));
  onClick("combat-start-import", openImport);

  // Le plan.
  el("combat-plan-list").addEventListener("change", () => {
    const planId = Number((el("combat-plan-list") as HTMLSelectElement).value);
    void act({ type: "selectPlan", planId });
  });
  onClick("combat-new", handler(createPlan));
  onClick("combat-rename-button", startRename);
  onClick(
    "combat-duplicate",
    withPlan((plan) => act({ type: "duplicatePlan", planId: plan.id })),
  );
  onClick("combat-delete", withPlan(deletePlan));
  el("combat-rename").addEventListener("keydown", (event) => {
    if (event.key === "Enter") void endRename(true);
    if (event.key === "Escape") void endRename(false);
  });
  el("combat-rename").addEventListener("blur", () => void endRename(true));
  el("combat-active").addEventListener("change", () => {
    void act({ type: "setActive", active: input("combat-active").checked });
  });

  // L'ordre de jeu.
  fillClassPicker();
  onClick("combat-add-role", () => {
    const hidden = (el("combat-classes").hidden = !el("combat-classes").hidden);
    el("combat-add-role").setAttribute("aria-expanded", String(!hidden));
  });
  // Saisie finie : on rattrape un redessin mis en attente. `setTimeout` : une
  // fois que le focus est arrivé sur l'élément suivant.
  el("combat-roles").addEventListener("focusout", () => {
    setTimeout(() => {
      if (rolesPending) renderRoles();
    });
  });

  // La grille et les notes.
  onClick(
    "combat-add-turn",
    withPlan((plan) => act({ type: "addTurn", planId: plan.id })),
  );
  onClick("combat-open-notes", openNotes);
  el("combat-notes").addEventListener("submit", handler(onNotes));
  onClick("combat-notes-cancel", closeNotes);

  // Le partage.
  onClick("combat-copy", withPlan(copyCode));
  onClick("combat-save", withPlan(saveFile));
  onClick("combat-open-import", openImport);
  el("combat-import").addEventListener("submit", handler(onImport));
  el("combat-import-text").addEventListener("input", () => {
    input("combat-import-file").value = "";
    void preview(area("combat-import-text").value);
  });
  el("combat-import-file").addEventListener("change", handler(onImportFile));
  onClick("combat-import-cancel", closeImport);

  // Le suivi.
  el("combat-auto").addEventListener("change", () => {
    void act({ type: "setAuto", auto: input("combat-auto").checked });
  });

  await listen<CombatState>("combat-changed", (event) => render(event.payload));
  render(await readCombat());
}
