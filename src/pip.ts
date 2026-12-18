// La logique du bandeau : une rangée de pseudos cliquables pour passer d'une
// fenêtre Dofus à l'autre en un clic, sans quitter le jeu des yeux. Sa
// disposition (orientation, colonnes / rangées) est dans pip-layout.ts.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  applyTheme,
  copyInvites,
  fireAndForget,
  GameWindow,
  handler,
  invitePlan,
  placePip,
  refreshWhileVisible,
  renderPauseButton,
  reportUncaughtErrors,
  restoreMain,
} from "./common";
import { Orientation, PipParts, renderCharacters } from "./pip-layout";
import { managePipWindow, PipWindow } from "./pip-window";

// Le bandeau relit la liste un peu plus souvent que la fenêtre principale,
// pour que la fenêtre active soit vite à jour (seulement quand il est visible).
const REFRESH_INTERVAL_MS = 1500;

const parts: PipParts = {
  root: document.getElementById("root")!,
  characters: document.getElementById("characters")!,
  tools: document.getElementById("tools")!,
};
const inviteButton = document.getElementById("invite-button") as HTMLButtonElement;
const reorderButton = document.getElementById("reorder-button")!;
const pauseButton = document.getElementById("pause-button")!;
const orientationButton = document.getElementById("orientation-button")!;
let lastRendered = "";
// La dernière liste reçue, pour calculer la commande d'invitation au clic.
let windows: GameWindow[] = [];

/** La taille et la disposition de la fenêtre (voir pip-window.ts). */
let pipWindow: PipWindow;

/** Relit les fenêtres et redessine les pseudos si quelque chose a changé. */
async function refresh(): Promise<void> {
  // Le thème peut avoir été changé dans la fenêtre principale.
  applyTheme();

  windows = await invoke<GameWindow[]>("list_windows");
  renderInviteButton();
  const rendered = JSON.stringify(windows.filter((w) => w.character !== null));
  if (rendered === lastRendered) return;
  lastRendered = rendered;
  renderCharacters(parts.characters, windows);
  pipWindow.layout();
}

/**
 * Le bouton 👥 suit les règles de `invitePlan` (common.ts) : grisé s'il n'y a
 * rien à copier ; le survol montre la commande, et le personnage qui recevra
 * la couronne s'il n'y en a pas encore.
 */
function renderInviteButton(): void {
  const plan = invitePlan(windows);
  inviteButton.disabled = plan.kind !== "ready";
  let label: string;
  if (plan.kind !== "ready") label = `Copier les invitations : ${plan.reason}`;
  else if (plan.newLeader) label = `Couronner ${plan.newLeader} et copier : ${plan.command}`;
  else label = `Copier les invitations : ${plan.command}`;
  inviteButton.title = label;
  inviteButton.setAttribute("aria-label", label);
}

/**
 * Copie les invitations, et affiche ✓ (ou ✗ en cas d'échec) un court instant.
 * On relit d'abord la liste : sans couronne, c'est la fenêtre au premier
 * plan à cet instant qui devient chef.
 */
async function onCopyInvites(): Promise<void> {
  windows = await invoke<GameWindow[]>("list_windows");
  const plan = invitePlan(windows);
  if (plan.kind !== "ready") return;
  let ok = true;
  try {
    await copyInvites(plan);
  } catch {
    ok = false;
  }
  inviteButton.textContent = ok ? "✓" : "✗";
  setTimeout(() => (inviteButton.textContent = "👥"), 1500);
}

/**
 * Bouton 🔃 : range les fenêtres Dofus de la barre des tâches dans l'ordre de
 * la liste (comme le bouton de la fenêtre principale), puis affiche ✓ (ou ✗
 * en cas d'échec) un court instant.
 */
async function onReorderTaskbar(): Promise<void> {
  let ok = true;
  try {
    await invoke("reorder_taskbar");
  } catch {
    ok = false;
  }
  reorderButton.textContent = ok ? "✓" : "✗";
  setTimeout(() => (reorderButton.textContent = "🔃"), 1500);
}

/** Après chaque disposition : le bouton d'orientation montre l'autre. */
function renderOrientationButton(orientation: Orientation): void {
  const vertical = orientation === "vertical";
  const label = vertical ? "Passer le bandeau à l'horizontale" : "Passer le bandeau à la verticale";
  orientationButton.textContent = vertical ? "⇆" : "⇅";
  orientationButton.title = label;
  orientationButton.setAttribute("aria-label", label);
}

async function start(): Promise<void> {
  applyTheme();
  pipWindow = managePipWindow("team", parts, renderOrientationButton);
  pipWindow.layout();
  orientationButton.addEventListener("click", handler(pipWindow.toggleOrientation));
  // `detail === 2` : deuxième clic rapide. On écoute `mousedown` car le
  // premier clic lance le déplacement de la fenêtre, et l'événement
  // `dblclick` n'arriverait pas toujours.
  document.getElementById("grip")!.addEventListener("mousedown", (event) => {
    if (event.detail === 2) fireAndForget(pipWindow.resetLines());
  });
  document.getElementById("restore-button")!.addEventListener(
    "click",
    handler(() => restoreMain()),
  );
  pauseButton.addEventListener("click", () => fireAndForget(invoke("toggle_pause")));
  inviteButton.addEventListener("click", handler(onCopyInvites));
  reorderButton.addEventListener("click", handler(onReorderTaskbar));
  // Le rafraîchissement régulier démarre en premier : si un appel à Rust
  // échoue au démarrage, les pseudos apparaîtront quand même.
  refreshWhileVisible(() => fireAndForget(refresh()), REFRESH_INTERVAL_MS);
  fireAndForget(refresh());
  fireAndForget(
    invoke<boolean>("is_paused").then((paused) => renderPauseButton(pauseButton, paused)),
  );
  await placePip("team");
  // Rust prévient quand la fenêtre active change, quand les raccourcis sont
  // coupés / réactivés, et quand la couronne change (ici ou ailleurs).
  await listen("foreground-changed", () => {
    if (!document.hidden) fireAndForget(refresh());
  });
  await listen<boolean>("shortcuts-paused-changed", (event) =>
    renderPauseButton(pauseButton, event.payload),
  );
  await listen("config-changed", handler(refresh));
}

reportUncaughtErrors();
window.addEventListener("DOMContentLoaded", handler(start));
