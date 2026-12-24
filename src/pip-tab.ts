// L'onglet « Bandeau » de la fenêtre principale : réglages et aperçu.
//
// Orientation et nombre de lignes sont des préférences partagées avec le
// bandeau (pip-layout.ts) : il les applique dès qu'elles changent ici, et
// l'aperçu suit quand on les change sur le bandeau lui-même (événement
// `storage`).

import { el, GameWindow, readPref, writePref } from "./common";
import {
  isPipPref,
  layoutPip,
  linesForSize,
  linesLabel,
  Orientation,
  PipParts,
  readLines,
  readOrientation,
  renderCharacters,
  saveLines,
  Size,
  writeOrientation,
  type PipKind,
} from "./pip-layout";
import { kamas, renderClientCell } from "./pl";
import { plSession } from "./pl-tab";

/** L'aperçu n'est jamais plus haut que ça (en pixels) : au-delà, il est réduit. */
const MAX_PREVIEW_HEIGHT = 320;

const previewParts: PipParts = {
  root: el("pip-preview"),
  characters: el("pip-preview-characters"),
  tools: el("pip-preview-tools"),
};
/**
 * Le bandeau réglé dans l'onglet : celui des comptes ou celui des séances de
 * PL (sélecteur « Comptes | PL »), retenu pour le prochain lancement.
 */
let pickedPip: PipKind = readPref("pip-settings-kind") === "pl" ? "pl" : "team";

/** Donne la dernière liste des fenêtres de jeu (tenue à jour par main.ts). */
let getWindows: () => GameWindow[] = () => [];

/** La réduction appliquée à l'aperçu (1 : taille réelle). */
let previewScale = 1;

/**
 * L'étirement en cours de l'aperçu, ou `null` : la position de départ de la
 * souris et la taille de l'aperçu à ce moment. Pendant l'étirement, la
 * réduction reste figée : sinon l'aperçu changerait d'échelle sous la souris.
 */
let resizing: { x: number; y: number; size: Size } | null = null;

/** Redessine l'aperçu du bandeau et les réglages, d'après les préférences. */
export function renderPipPreview(): void {
  if (el("tab-pip").hidden) return;
  const orientation = readOrientation(pickedPip);
  const lines = readLines(pickedPip, orientation);
  const { root } = previewParts;

  // Le même contenu et la même disposition que le vrai bandeau.
  if (pickedPip === "pl") renderPlPreview();
  else renderCharacters(previewParts.characters, getWindows());
  renderPreviewTools(orientation);
  root.style.transform = "";
  layoutPip(previewParts, orientation, lines);

  // Trop grand pour le cadre : on le réduit. La taille est mesurée avant
  // la réduction (transform remis à zéro ci-dessus), arrondie au-dessus :
  // `offsetWidth` arrondirait au plus proche, et pourrait couper un bord.
  const measured = root.getBoundingClientRect();
  const width = Math.ceil(measured.width);
  const height = Math.ceil(measured.height);
  const frame = el("pip-preview-frame");
  const style = getComputedStyle(frame);
  const room = frame.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
  const scale = resizing ? previewScale : Math.min(1, room / width, MAX_PREVIEW_HEIGHT / height);
  previewScale = scale;
  if (scale < 1) root.style.transform = `scale(${scale})`;
  const stage = el("pip-preview-stage");
  stage.style.width = `${width * scale}px`;
  stage.style.height = `${height * scale}px`;
  // Une seule poignée : le bord perpendiculaire (droit en vertical, bas en
  // horizontal), le seul qui change quelque chose.
  stage.classList.toggle("vertical", orientation === "vertical");

  // Les réglages.
  el("pip-horizontal").setAttribute("aria-pressed", String(orientation === "horizontal"));
  el("pip-vertical").setAttribute("aria-pressed", String(orientation === "vertical"));
  el("pip-lines").textContent = linesLabel(orientation, lines);
  (el("pip-reset-size") as HTMLButtonElement).disabled =
    readLines(pickedPip, "horizontal") === 1 && readLines(pickedPip, "vertical") === 1;
}

/** Les clients de la séance de PL, dans l'aperçu du bandeau PL. */
function renderPlPreview(): void {
  const clients = plSession()?.clients ?? [];
  if (clients.length === 0) {
    const empty = document.createElement("span");
    empty.className = "empty";
    empty.textContent = "Aucun client";
    previewParts.characters.replaceChildren(empty);
  } else {
    previewParts.characters.replaceChildren(
      ...clients.map((client) => renderClientCell(client, false)),
    );
  }
}

/** Les boutons de l'aperçu : ceux du bandeau choisi (ils ne font rien). */
function renderPreviewTools(orientation: Orientation): void {
  const flip = orientation === "vertical" ? "⇆" : "⇅";
  const labels =
    pickedPip === "pl" ? ["⚔✓", "↶", "+ client", flip, "⤢"] : ["👥", "🔃", "⏸", flip, "⤢"];
  const buttons = labels.map((text, i) => {
    const button = document.createElement("button");
    button.type = "button";
    // Le premier bouton du bandeau PL est mis en avant, comme dans le vrai.
    if (pickedPip !== "pl" || i > 0) button.className = "small";
    button.textContent = text;
    return button;
  });
  const tools: HTMLElement[] = buttons;
  if (pickedPip === "pl") {
    const earned = document.createElement("span");
    earned.className = "pl-earned";
    earned.textContent = `gagné ${kamas(plSession()?.earned ?? 0)}`;
    tools.push(earned);
  }
  previewParts.tools.replaceChildren(...tools);
}

/** Sélecteur « Comptes | PL » : change le bandeau réglé dans l'onglet. */
function pickPip(kind: PipKind): void {
  pickedPip = kind;
  writePref("pip-settings-kind", kind);
  renderPipKind();
  renderPipPreview();
}

/** Les séances de PL sont affichées ou cachées : leur bandeau se règle ou non. */
export function showPlPipSettings(shown: boolean): void {
  document.querySelector<HTMLElement>(".pip-kind")!.hidden = !shown;
  if (!shown && pickedPip === "pl") pickPip("team");
}

function renderPipKind(): void {
  el("pip-kind-team").setAttribute("aria-pressed", String(pickedPip === "team"));
  el("pip-kind-pl").setAttribute("aria-pressed", String(pickedPip === "pl"));
  previewParts.root.classList.toggle("pl-pip", pickedPip === "pl");
  el("pip-display-team").hidden = pickedPip !== "team";
  el("pip-display-pl").hidden = pickedPip !== "pl";
}

function setPipOrientation(orientation: Orientation): void {
  writeOrientation(pickedPip, orientation);
  renderPipPreview();
}

/**
 * Étirement de l'aperçu par sa poignée. Un cadre en pointillés suit la
 * souris ; le bandeau, lui, colle à son contenu et passe à une colonne (ou
 * rangée) de plus dès qu'elle tient dans le cadre. Le vrai bandeau suit (il
 * reçoit la préférence modifiée). `setPointerCapture` : la poignée continue
 * de recevoir les mouvements même quand la souris la dépasse.
 */
function enablePreviewResize(handle: HTMLElement): void {
  const ghost = el("pip-preview-ghost");
  handle.addEventListener("pointerdown", (event) => {
    if (event.button !== 0) return;
    event.preventDefault();
    handle.setPointerCapture(event.pointerId);
    const root = previewParts.root;
    resizing = {
      x: event.clientX,
      y: event.clientY,
      size: { width: root.offsetWidth, height: root.offsetHeight },
    };
    el("pip-preview-frame").classList.add("resizing");
  });

  // Un seul calcul par image affichée, même si la souris envoie plus de
  // mouvements (`requestAnimationFrame` : « juste avant le prochain dessin »).
  let pending: PointerEvent | null = null;
  const applyResize = () => {
    if (!resizing || pending === null) return;
    const orientation = readOrientation(pickedPip);
    const vertical = orientation === "vertical";
    const { x, y, size } = resizing;
    // Les mouvements de la souris sont divisés par la réduction de l'aperçu :
    // à mi-taille, 10 pixels de souris font 20 pixels de bandeau.
    const target = {
      width: vertical ? Math.max(0, size.width + (pending.clientX - x) / previewScale) : size.width,
      height: vertical
        ? size.height
        : Math.max(0, size.height + (pending.clientY - y) / previewScale),
    };
    pending = null;
    ghost.style.width = `${target.width * previewScale}px`;
    ghost.style.height = `${target.height * previewScale}px`;
    const lines = linesForSize(previewParts, orientation, target);
    if (lines !== readLines(pickedPip, orientation)) {
      saveLines(pickedPip, orientation, lines);
      renderPipPreview();
    }
  };
  handle.addEventListener("pointermove", (event) => {
    if (!resizing) return;
    if (pending === null) requestAnimationFrame(applyResize);
    pending = event;
  });

  const stop = () => {
    if (!resizing) return;
    applyResize();
    resizing = null;
    el("pip-preview-frame").classList.remove("resizing");
    // L'échelle de l'aperçu s'adapte à sa nouvelle taille.
    renderPipPreview();
  };
  handle.addEventListener("pointerup", stop);
  handle.addEventListener("pointercancel", stop);
}

/** Bouton « Tailles par défaut » : une seule ligne, dans les deux orientations. */
function resetPipSizes(): void {
  saveLines(pickedPip, "horizontal", 1);
  saveLines(pickedPip, "vertical", 1);
  renderPipPreview();
}

/**
 * Prépare l'onglet Bandeau. À appeler une fois, au démarrage de la fenêtre.
 * `windows` donne les fenêtres de jeu à montrer dans l'aperçu.
 */
export function startPipTab(windows: () => GameWindow[]): void {
  getWindows = windows;
  el("pip-kind-team").addEventListener("click", () => pickPip("team"));
  el("pip-kind-pl").addEventListener("click", () => pickPip("pl"));
  renderPipKind();
  el("pip-horizontal").addEventListener("click", () => setPipOrientation("horizontal"));
  el("pip-vertical").addEventListener("click", () => setPipOrientation("vertical"));
  for (const handle of document.querySelectorAll<HTMLElement>(".resize-handle")) {
    enablePreviewResize(handle);
  }
  el("pip-reset-size").addEventListener("click", resetPipSizes);
  // Le bandeau a été étiré, tourné... (l'événement `storage` ne vient que des
  // autres fenêtres, jamais de nos propres écritures).
  window.addEventListener("storage", (event) => {
    if (isPipPref(pickedPip, event.key) && !resizing) renderPipPreview();
  });
}
