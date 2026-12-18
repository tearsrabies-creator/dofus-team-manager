// L'onglet « PL » de la fenêtre principale : la séance de PL en cours.
//
// Toutes les règles (lots, prix, annulation, remboursement...) sont côté
// Rust (pl.rs). Ici, on envoie les actions (`applyPl`) et on redessine la
// séance que Rust renvoie, ou qu'il annonce avec l'événement `pl-changed`
// quand elle change ailleurs (bandeau PL, raccourci).

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { fireAndForget, handler, readPref, writePref } from "./common";
import {
  applyPl,
  canFight,
  combats,
  kamas,
  lastEntryKey,
  owed,
  PlAction,
  PlClient,
  PlSession,
  readPl,
  remaining,
  renderEntry,
  unitPrice,
} from "./pl";

const el = (id: string) => document.getElementById(id)!;
const input = (id: string) => el(id) as HTMLInputElement;

/** La dernière séance reçue de Rust (vide avant la première). */
let session: PlSession | undefined;
/** La même, une fois reçue : le reste du fichier ne s'en sert qu'après. */
let current: PlSession;
/** La dernière entrée du journal déjà affichée (pour ne défiler qu'au besoin). */
let shownEntry = "";
/** Vrai si un redessin des clients attend la fin d'une saisie de prix. */
let clientsPending = false;
/** Appelée après chaque redessin (l'aperçu du bandeau PL suit la séance). */
let onRender: () => void = () => undefined;

/** La dernière séance reçue de Rust (`undefined` avant la première). */
export function plSession(): PlSession | undefined {
  return session;
}

/** Envoie une action à Rust et redessine avec la séance renvoyée. */
async function act(action: PlAction): Promise<void> {
  render(await applyPl(action));
}

/**
 * Lit un montant tapé dans un champ : un entier positif ou nul, `null` si
 * le champ est vide, `undefined` s'il est invalide (négatif, illisible).
 */
function readAmount(field: HTMLInputElement): number | null | undefined {
  const text = field.value.trim();
  if (text === "") return null;
  const value = Number(text);
  return Number.isSafeInteger(value) && value >= 0 ? value : undefined;
}

// ---------------------------------------------------------------------------
// Dessin
// ---------------------------------------------------------------------------

function render(next: PlSession): void {
  session = next;
  current = next;
  input("pl-active").checked = current.active;
  // On ne remplace pas un prix en cours de saisie.
  if (document.activeElement !== el("pl-price")) input("pl-price").value = String(current.price);
  input("pl-new-price").placeholder = `${kamas(current.price)} (défaut)`;

  const toRefund = current.clients.reduce((sum, c) => sum + owed(c), 0);
  el("pl-collected").textContent = kamas(current.collected);
  el("pl-earned").textContent = kamas(current.earned);
  el("pl-owed").textContent = kamas(toRefund);

  (el("pl-fight") as HTMLButtonElement).disabled = !canFight(current);
  (el("pl-undo") as HTMLButtonElement).disabled = current.history.length === 0;
  (el("pl-end") as HTMLButtonElement).disabled =
    current.clients.length === 0 && current.collected === 0;

  renderClients();
  renderJournal();
  onRender();
}

/**
 * La liste des clients. Pendant qu'on tape un prix dans la liste, on attend
 * la fin de la saisie (sinon le champ disparaîtrait sous les doigts).
 */
function renderClients(): void {
  const list = el("pl-clients");
  if (list.contains(document.activeElement) && document.activeElement instanceof HTMLInputElement) {
    clientsPending = true;
    return;
  }
  clientsPending = false;
  if (current.clients.length === 0) {
    const empty = document.createElement("span");
    empty.className = "empty";
    empty.textContent = "Aucun client pour l'instant.";
    list.replaceChildren(empty);
    return;
  }
  const head = document.createElement("div");
  head.className = "pl-client pl-head";
  for (const text of ["Client", "Prix unitaire", "À rendre", "", "Reste"]) {
    const cell = document.createElement("span");
    cell.textContent = text;
    head.append(cell);
  }
  list.replaceChildren(head, ...current.clients.map(clientRow));
}

/** Un petit bouton de la liste. */
function smallButton(text: string, label: string, action: () => Promise<void>): HTMLButtonElement {
  const button = document.createElement("button");
  button.type = "button";
  button.className = "small";
  button.textContent = text;
  button.title = label;
  button.setAttribute("aria-label", label);
  button.addEventListener("click", handler(action));
  return button;
}

/** Une ligne : nom, prix unitaire, à rendre, −, reste, +1, +5, ✕. */
function clientRow(client: PlClient): HTMLDivElement {
  const left = remaining(client);
  const row = document.createElement("div");
  row.className = "pl-client";
  row.classList.toggle("done", left === 0);

  const name = document.createElement("span");
  name.className = "pl-name";
  name.textContent = client.name;

  // Le prix unitaire : en gris tant que le client suit le prix d'un combat.
  const price = document.createElement("input");
  price.type = "number";
  price.min = "0";
  price.step = "1000";
  price.className = "pl-unit";
  price.classList.toggle("default", client.customPrice === null);
  price.value = String(unitPrice(current, client));
  price.title = `Prix unitaire de ${client.name}. Vide : prix d'un combat (${kamas(current.price)})`;
  price.setAttribute("aria-label", `Prix unitaire de ${client.name}`);
  price.addEventListener(
    "change",
    handler(async () => {
      const value = readAmount(price);
      if (value === undefined) {
        price.value = String(unitPrice(current, client));
        return;
      }
      await act({ type: "setClientPrice", name: client.name, price: value });
    }),
  );
  price.addEventListener("keydown", (event) => {
    if (event.key === "Enter") price.blur();
  });
  // Saisie finie : on rattrape un redessin mis en attente.
  price.addEventListener("blur", () => {
    if (clientsPending) setTimeout(renderClients);
  });

  const refund = document.createElement("span");
  refund.className = "pl-owed";
  refund.textContent = kamas(owed(client));

  const count = document.createElement("span");
  count.className = "pl-count";
  count.textContent = String(left);

  row.append(
    name,
    price,
    refund,
    smallButton("−", `Corriger : retirer un combat payé par erreur à ${client.name}`, () =>
      act({ type: "correct", name: client.name }),
    ),
    count,
    smallButton("+1", `${client.name} paie 1 combat de plus`, () =>
      act({ type: "buy", name: client.name, count: 1 }),
    ),
    smallButton("+5", `${client.name} paie 5 combats de plus`, () =>
      act({ type: "buy", name: client.name, count: 5 }),
    ),
    smallButton("✕", `Retirer ${client.name}`, () => removeClient(client)),
  );
  return row;
}

/** ✕ : s'il reste des combats, on demande confirmation (on le rembourse). */
async function removeClient(client: PlClient): Promise<void> {
  const left = remaining(client);
  if (
    left > 0 &&
    !confirm(
      `${client.name} a encore ${combats(left)} (${kamas(owed(client))} à rendre). Retirer quand même ?`,
    )
  ) {
    return;
  }
  await act({ type: "remove", name: client.name });
}

/** Le journal ; il défile jusqu'en bas quand une entrée arrive. */
function renderJournal(): void {
  const journal = el("pl-journal");
  journal.replaceChildren(...current.journal.map(renderEntry));
  const key = lastEntryKey(current.journal);
  if (key !== shownEntry) {
    shownEntry = key;
    journal.scrollTop = journal.scrollHeight;
  }
}

function applyShowTime(): void {
  const show = readPref("pl-show-time") !== "no";
  input("pl-show-time").checked = show;
  el("pl-journal").classList.toggle("no-time", !show);
}

// ---------------------------------------------------------------------------
// Contrôles
// ---------------------------------------------------------------------------

async function onAddClient(event: SubmitEvent): Promise<void> {
  event.preventDefault();
  const name = input("pl-new-name");
  const count = Number(input("pl-new-count").value);
  const price = readAmount(input("pl-new-price"));
  if (!name.value.trim() || !Number.isInteger(count) || count < 1 || price === undefined) return;
  await act({ type: "addClient", name: name.value.trim(), count, price });
  name.value = "";
  input("pl-new-price").value = "";
  name.focus();
}

async function onPriceChange(): Promise<void> {
  const field = input("pl-price");
  const price = readAmount(field);
  // Vide ou invalide : on revient au prix actuel, sans rien changer.
  if (price === null || price === undefined) {
    field.value = String(current.price);
    return;
  }
  await act({ type: "setPrice", price });
}

async function onEndSession(): Promise<void> {
  if (
    !confirm(
      "Terminer la session ? Le bilan sera écrit dans le journal, puis la liste des clients sera vidée.",
    )
  ) {
    return;
  }
  await act({ type: "endSession" });
}

/** Prépare l'onglet PL. À appeler une fois, au démarrage de la fenêtre. */
export async function startPlTab(onChange: () => void): Promise<void> {
  onRender = onChange;
  applyShowTime();
  el("pl-add").addEventListener("submit", handler(onAddClient));
  el("pl-price").addEventListener("change", handler(onPriceChange));
  el("pl-price").addEventListener("keydown", (event) => {
    if (event.key === "Enter") el("pl-price").blur();
  });
  el("pl-active").addEventListener(
    "change",
    handler(() => act({ type: "setActive", active: input("pl-active").checked })),
  );
  el("pl-fight").addEventListener(
    "click",
    handler(() => act({ type: "fight" })),
  );
  el("pl-undo").addEventListener(
    "click",
    handler(() => act({ type: "undo" })),
  );
  el("pl-end").addEventListener("click", handler(onEndSession));
  el("pl-open-log").addEventListener("click", () => fireAndForget(invoke("open_pl_log_folder")));
  el("pl-show-time").addEventListener("change", () => {
    writePref("pl-show-time", input("pl-show-time").checked ? "yes" : "no");
    applyShowTime();
  });
  // Les autres fenêtres changent la séance (bandeau PL, raccourci).
  await listen<PlSession>("pl-changed", (event) => render(event.payload));
  render(await readPl());
}
