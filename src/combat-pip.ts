// Le bandeau combat : ce que doit faire le personnage dont c'est le tour,
// puis la suite jusqu'à mon prochain personnage.
//
// Il ne fait qu'afficher l'état envoyé par Rust (combat_app.rs), qui suit les
// tours tout seul, et envoyer des actions. Il ne prend jamais le focus.

import { listen } from "@tauri-apps/api/event";
import { classBadge } from "./classes";
import {
  actionsOf,
  applyCombat,
  CombatAction,
  CombatPlan,
  CombatRole,
  CombatState,
  readCombat,
  roleBadge,
  roleLabel,
  selectedPlan,
  upcoming,
} from "./combat";
import { applyTheme, handler, placePip, readPref, reportUncaughtErrors, writePref } from "./common";
import { pipPrefKey } from "./pip-layout";
import { stickToContent } from "./pip-window";

/** La largeur du bandeau (en pixels CSS), qu'on règle en l'étirant. */
const DEFAULT_WIDTH = 330;
const MIN_WIDTH = 220;
/** Combien de temps ↺ attend le second clic de confirmation. */
const CONFIRM_MS = 3000;

const el = (id: string) => document.getElementById(id)!;
const root = el("root");
const widthKey = pipPrefKey("combat", "width");

/** Le minuteur qui annule la demande de confirmation de ↺, s'il y en a une. */
let confirming: number | null = null;

async function act(action: CombatAction): Promise<void> {
  const reply = await applyCombat(action);
  render(reply.state);
  if (reply.saveError) {
    el("content").prepend(textBlock("combat-note error", `Non enregistré : ${reply.saveError}`));
  }
}

// ---------------------------------------------------------------------------
// Dessin
// ---------------------------------------------------------------------------

function textBlock(className: string, text: string): HTMLElement {
  const block = document.createElement("p");
  block.className = className;
  block.textContent = text;
  return block;
}

function render(state: CombatState): void {
  const plan = selectedPlan(state);
  if (!plan) return; // le bandeau est alors caché
  const { fight } = state;
  el("plan-name").textContent = plan.name;
  el("turn").textContent = ` · Tour ${fight.turn}`;

  const blocks: HTMLElement[] = [];
  if (fight.outsider) {
    blocks.push(textBlock("combat-note", `${fight.outsider} n'a pas de rôle dans ce plan`));
  }
  const everyone = actionsOf(plan, fight.turn, null);
  if (everyone.length > 0) blocks.push(textBlock("combat-everyone", everyone.join("\n")));

  const current = plan.roles.find((role) => role.id === fight.current);
  if (current) blocks.push(currentRole(state, plan, current), ...nextRoles(state, plan));
  else blocks.push(textBlock("combat-note", "En attente du tour d'un de tes personnages…"));
  el("content").replaceChildren(...blocks);
}

/** Le rôle qui joue, en grand, et ses actions à cocher. */
function currentRole(state: CombatState, plan: CombatPlan, role: CombatRole): HTMLElement {
  const mine = state.mine[role.id] !== undefined;
  const box = document.createElement("section");
  box.className = `combat-now ${mine ? "mine" : "ally"}`;

  const title = document.createElement("div");
  title.className = "combat-now-title";
  const name = document.createElement("span");
  name.className = "role-name";
  name.textContent = roleLabel(state, plan, role);
  title.append(classBadge(role.class), name);
  if (mine) {
    const tag = document.createElement("span");
    tag.className = "combat-you";
    tag.textContent = "À TOI";
    title.append(tag);
  }
  box.append(title);

  const { turn, checks } = state.fight;
  const actions = actionsOf(plan, turn, role.id);
  if (actions.length === 0) box.append(textBlock("muted", "Rien de prévu pour ce tour"));
  actions.forEach((text, index) => {
    const checked = checks.some(
      (check) => check.turn === turn && check.role === role.id && check.index === index,
    );
    const button = document.createElement("button");
    button.type = "button";
    button.className = "combat-action";
    button.setAttribute("role", "checkbox");
    button.setAttribute("aria-checked", String(checked));
    button.textContent = text;
    button.addEventListener(
      "click",
      handler(() => act({ type: "toggleCheck", turn, roleId: role.id, index })),
    );
    box.append(button);
  });
  return box;
}

/** La suite : les coéquipiers, puis « Ensuite, toi : ... ». */
function nextRoles(state: CombatState, plan: CombatPlan): HTMLElement[] {
  return upcoming(state, plan).map(({ role, turn, mine, actions }) => {
    const row = document.createElement("div");
    row.className = "combat-next";
    const badge = roleBadge(state, plan, role);
    if (mine) row.append("Ensuite, toi : ");
    row.append(badge);
    if (turn !== state.fight.turn) row.append(` (T${turn})`);
    // De mon côté, la première action suffit : le détail viendra à son tour.
    const shown = mine ? actions.slice(0, 1) : actions;
    if (shown.length > 0) row.append(textBlock("combat-next-actions", shown.join("\n")));
    return row;
  });
}

// ---------------------------------------------------------------------------
// ↺ : nouveau combat, au second clic (une boîte de dialogue prendrait le
// focus au jeu)
// ---------------------------------------------------------------------------

function setConfirming(waiting: boolean): void {
  if (confirming !== null) clearTimeout(confirming);
  confirming = waiting ? window.setTimeout(() => setConfirming(false), CONFIRM_MS) : null;
  const button = el("restart-button");
  button.textContent = waiting ? "↺ ?" : "↺";
  const label = waiting
    ? "Cliquer encore pour recommencer au tour 1"
    : "Nouveau combat : retour au tour 1, actions décochées";
  button.title = label;
  button.setAttribute("aria-label", label);
}

async function onRestart(): Promise<void> {
  if (confirming === null) {
    setConfirming(true);
    return;
  }
  setConfirming(false);
  await act({ type: "newFight" });
}

// ---------------------------------------------------------------------------
// Taille et démarrage
// ---------------------------------------------------------------------------

/** La largeur retenue ; la hauteur suit le contenu, sans remplir l'écran. */
function applySize(): void {
  const width = Number(readPref(widthKey));
  root.style.width = `${width >= MIN_WIDTH ? width : DEFAULT_WIDTH}px`;
  root.style.maxHeight = `${Math.round(screen.availHeight * 0.8)}px`;
}

async function start(): Promise<void> {
  applyTheme();
  // Le thème a pu être changé dans la fenêtre principale.
  window.addEventListener("storage", () => applyTheme());
  applySize();
  stickToContent(root, (size) => {
    writePref(widthKey, String(Math.max(MIN_WIDTH, Math.round(size.width))));
    applySize();
  });

  const onClick = (id: string, action: () => Promise<void>) =>
    el(id).addEventListener("click", handler(action));
  onClick("previous-button", () => act({ type: "previousTurn" }));
  onClick("next-button", () => act({ type: "nextTurn" }));
  onClick("restart-button", onRestart);
  onClick("end-button", () => act({ type: "setActive", active: false }));
  setConfirming(false);

  await listen<CombatState>("combat-changed", (event) => render(event.payload));
  render(await readCombat());
  await placePip("combat");
}

reportUncaughtErrors();
window.addEventListener("DOMContentLoaded", handler(start));
