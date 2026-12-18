// Le bandeau PL : les clients de la séance de PL, avec « combat terminé »,
// annuler, +1 / +5, retirer et ajouter un client, sans quitter le jeu.
//
// Comme l'onglet PL, il ne fait qu'envoyer des actions à Rust (pl.rs) et
// redessiner la séance reçue. Sa taille et sa disposition (orientation,
// colonnes / rangées) sont gérées par pip-window.ts, comme pour le bandeau
// des comptes, avec des préférences à lui (« pl-pip-... »).

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  applyTheme,
  fireAndForget,
  handler,
  placePip,
  reportUncaughtErrors,
  restoreMain,
} from "./common";
import {
  applyPl,
  canFight,
  combats,
  kamas,
  PlAction,
  PlSession,
  readPl,
  remaining,
  renderClientCell,
} from "./pl";
import { Orientation, PipParts } from "./pip-layout";
import { managePipWindow, PipWindow } from "./pip-window";

/** Combien de temps le ✕ attend le second clic de confirmation. */
const CONFIRM_MS = 3000;

const el = (id: string) => document.getElementById(id)!;
const parts: PipParts = { root: el("root"), characters: el("clients"), tools: el("tools") };
const form = el("add-form") as HTMLFormElement;
const nameInput = el("add-name") as HTMLInputElement;
const countInput = el("add-count") as HTMLInputElement;

let session: PlSession;
let pipWindow: PipWindow;
/** Vrai pendant la saisie d'un client (le bandeau a alors le focus). */
let adding = false;
/** Le client dont le ✕ attend sa confirmation, et le minuteur qui l'annule. */
let confirming: { name: string; timer: number } | null = null;

async function act(action: PlAction): Promise<void> {
  render(await applyPl(action));
}

// ---------------------------------------------------------------------------
// Dessin
// ---------------------------------------------------------------------------

function render(next: PlSession): void {
  session = next;
  if (session.clients.length === 0) {
    const empty = document.createElement("span");
    empty.className = "empty";
    empty.textContent = "Aucun client";
    parts.characters.replaceChildren(empty);
  } else {
    parts.characters.replaceChildren(
      ...session.clients.map((client) => renderClientCell(client, true)),
    );
  }
  renderConfirming();
  (el("fight-button") as HTMLButtonElement).disabled = !canFight(session);
  (el("undo-button") as HTMLButtonElement).disabled = session.history.length === 0;
  el("earned").textContent = `gagné ${kamas(session.earned)}`;
  pipWindow.layout();
}

/** Le ✕ en attente de confirmation devient « ✕ ? ». */
function renderConfirming(): void {
  for (const cell of parts.characters.querySelectorAll<HTMLElement>(".pl-cell")) {
    const waiting = confirming !== null && cell.dataset.client === confirming.name;
    cell.classList.toggle("confirming", waiting);
    const remove = cell.querySelector<HTMLButtonElement>('[data-action="remove"]');
    if (!remove) continue;
    remove.textContent = waiting ? "✕ ?" : "✕";
    if (waiting) remove.title = `Cliquer encore pour retirer ${cell.dataset.client}`;
  }
}

/** Après chaque disposition : le bouton d'orientation montre l'autre. */
function renderOrientationButton(orientation: Orientation): void {
  const button = el("orientation-button");
  const vertical = orientation === "vertical";
  const label = vertical
    ? "Passer le bandeau PL à l'horizontale"
    : "Passer le bandeau PL à la verticale";
  button.textContent = vertical ? "⇆" : "⇅";
  button.title = label;
  button.setAttribute("aria-label", label);
}

// ---------------------------------------------------------------------------
// Clients : +1, +5, ✕ (un seul écouteur pour toutes les cases)
// ---------------------------------------------------------------------------

function cancelConfirming(): void {
  if (!confirming) return;
  clearTimeout(confirming.timer);
  confirming = null;
  renderConfirming();
}

/**
 * ✕ : un client à qui il reste des combats n'est retiré qu'au second clic
 * (une boîte de dialogue prendrait le focus au jeu). Sans combat restant, il
 * part tout de suite.
 */
async function onRemove(name: string): Promise<void> {
  const client = session.clients.find((c) => c.name === name);
  if (!client) return;
  if (remaining(client) > 0 && confirming?.name !== name) {
    cancelConfirming();
    confirming = { name, timer: window.setTimeout(cancelConfirming, CONFIRM_MS) };
    renderConfirming();
    const remove = parts.characters.querySelector<HTMLButtonElement>(
      `.confirming [data-action="remove"]`,
    );
    if (remove) {
      remove.title = `${name} a encore ${combats(remaining(client))} : cliquer encore pour le retirer (on le rembourse)`;
    }
    return;
  }
  cancelConfirming();
  await act({ type: "remove", name });
}

function onClientsClick(event: MouseEvent): void {
  const button = (event.target as HTMLElement).closest<HTMLButtonElement>("button[data-action]");
  const name = button?.closest<HTMLElement>(".pl-cell")?.dataset.client;
  if (!button || name === undefined) return;
  switch (button.dataset.action) {
    case "buy1":
      fireAndForget(act({ type: "buy", name, count: 1 }));
      break;
    case "buy5":
      fireAndForget(act({ type: "buy", name, count: 5 }));
      break;
    case "remove":
      fireAndForget(onRemove(name));
      break;
  }
}

// ---------------------------------------------------------------------------
// Nouveau client : le bandeau prend le focus le temps de la saisie
// ---------------------------------------------------------------------------

async function startAdding(): Promise<void> {
  if (adding) return;
  adding = true;
  cancelConfirming();
  parts.tools.hidden = true;
  form.hidden = false;
  nameInput.value = "";
  countInput.value = "5";
  pipWindow.layout();
  await invoke("pl_input", { begin: true });
  nameInput.focus();
}

/** Fin de la saisie (validée ou non) : le focus revient au jeu. */
async function stopAdding(): Promise<void> {
  if (!adding) return;
  adding = false;
  form.hidden = true;
  parts.tools.hidden = false;
  pipWindow.layout();
  await invoke("pl_input", { begin: false });
}

async function onSubmit(event: SubmitEvent): Promise<void> {
  event.preventDefault();
  const name = nameInput.value.trim();
  const count = Number(countInput.value);
  if (name && Number.isInteger(count) && count >= 1) {
    await act({ type: "addClient", name, count, price: null });
  }
  await stopAdding();
}

// ---------------------------------------------------------------------------
// Démarrage
// ---------------------------------------------------------------------------

async function start(): Promise<void> {
  applyTheme();
  // Le thème a pu être changé dans la fenêtre principale.
  window.addEventListener("storage", () => applyTheme());
  pipWindow = managePipWindow("pl", parts, renderOrientationButton);

  el("fight-button").addEventListener(
    "click",
    handler(() => act({ type: "fight" })),
  );
  el("undo-button").addEventListener(
    "click",
    handler(() => act({ type: "undo" })),
  );
  el("add-button").addEventListener("click", handler(startAdding));
  el("orientation-button").addEventListener("click", handler(pipWindow.toggleOrientation));
  el("restore-button").addEventListener(
    "click",
    handler(() => restoreMain({ hidePip: false })),
  );
  // `detail === 2` : deuxième clic rapide (voir pip.ts).
  el("grip").addEventListener("mousedown", (event) => {
    if (event.detail === 2) fireAndForget(pipWindow.resetLines());
  });
  parts.characters.addEventListener("click", onClientsClick);
  // Un clic ailleurs annule un ✕ en attente.
  document.addEventListener("mousedown", (event) => {
    if (!(event.target as HTMLElement).closest(".confirming")) cancelConfirming();
  });

  form.addEventListener("submit", handler(onSubmit));
  form.addEventListener("keydown", (event) => {
    if (event.key === "Escape") fireAndForget(stopAdding());
  });
  // Le focus quitte la saisie (clic dans le jeu...) : on abandonne.
  form.addEventListener("focusout", (event) => {
    if (!form.contains(event.relatedTarget as Node | null)) fireAndForget(stopAdding());
  });
  window.addEventListener("blur", () => fireAndForget(stopAdding()));

  render(await readPl());
  await placePip("pl");
  await listen<PlSession>("pl-changed", (event) => render(event.payload));
}

reportUncaughtErrors();
window.addEventListener("DOMContentLoaded", handler(start));
