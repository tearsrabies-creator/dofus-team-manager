// La fenêtre d'un bandeau : sa taille, qui colle au contenu
// (`stickToContent`, pour les trois bandeaux), et la disposition de ceux des
// comptes et des séances de PL (`managePipWindow` : orientation, nombre de
// colonnes ou de rangées). Le contenu lui-même est dessiné par pip.ts,
// pl-pip.ts ou combat-pip.ts ; ce module ne s'occupe que de la place qu'il
// prend.
//
// La fenêtre colle à son contenu. Quand l'utilisateur étire un bord, on
// laisse faire Windows pendant le geste, en redisposant les éléments selon la
// place (une colonne de plus dès qu'elle tient...) ; une fois le geste fini,
// le nombre de lignes est retenu et la fenêtre se recolle au contenu.

import { LogicalSize } from "@tauri-apps/api/dpi";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { fireAndForget, handler, moveBackOnScreen, setContentSize } from "./common";
import {
  isPipPref,
  layoutPip,
  linesForSize,
  Orientation,
  PipKind,
  PipParts,
  readLines,
  readOrientation,
  saveLines,
  writeOrientation,
} from "./pip-layout";
import { matchesAny, Size } from "./sizing";

/**
 * Combien de temps sans changement de taille avant de considérer qu'on a
 * fini d'étirer le bandeau (la fenêtre se recolle alors à son contenu).
 */
const RESIZE_SETTLE_MS = 250;

/**
 * Combien de temps, après un redimensionnement de notre part, les
 * changements de taille sont considérés comme les nôtres : le navigateur
 * les annonce un peu après, et Windows ne donne pas toujours la taille
 * exacte demandée (voir sizing.ts). Sans cela, une taille un peu différente
 * passerait pour un étirement par l'utilisateur, et pourrait lui retirer
 * une colonne.
 */
const OWN_RESIZE_GRACE_MS = 500;

/**
 * Fait coller la fenêtre à la taille de `root`, et la laisse s'étirer à la
 * souris : `onStretch` reçoit alors la taille de la fenêtre à chaque
 * mouvement, pour adapter le contenu. Le geste fini, la fenêtre se recolle.
 */
export function stickToContent(
  root: HTMLElement,
  onStretch: (size: Size) => void,
): { fit: () => Promise<void> } {
  /**
   * Les tailles que nous avons nous-mêmes données à la fenêtre ces dernières
   * secondes (demandées et obtenues) : un changement de taille qui n'en fait
   * pas partie vient de l'utilisateur (il étire un bord).
   */
  const ownSizes: (Size & { at: number })[] = [];
  /** Redimensionnements de notre part en cours, et la fin du dernier. */
  let ownResizes = 0;
  let ownResizeEnd = 0;
  /** Vrai pendant que l'utilisateur étire le bandeau : on ne le recolle pas. */
  let userResizing = false;
  let settleTimer: number | undefined;

  function rememberOwnSize(size: Size): void {
    const now = Date.now();
    ownSizes.push({ ...size, at: now });
    while (ownSizes.length > 0 && now - ownSizes[0].at > 2000) ownSizes.shift();
  }

  /** Vrai si un changement de taille vers `size` vient de nous. */
  function isOwnResize(size: Size): boolean {
    return (
      ownResizes > 0 ||
      Date.now() - ownResizeEnd < OWN_RESIZE_GRACE_MS ||
      matchesAny(size, ownSizes)
    );
  }

  /** La fenêtre prend la taille du contenu, et reste entièrement sur son écran. */
  async function fit(): Promise<void> {
    if (userResizing) return;
    const { width, height } = root.getBoundingClientRect();
    rememberOwnSize({ width: Math.ceil(width), height: Math.ceil(height) });
    ownResizes++;
    try {
      rememberOwnSize(await setContentSize({ width, height }));
    } finally {
      ownResizes--;
      ownResizeEnd = Date.now();
    }
    await moveBackOnScreen();
  }

  /** La fenêtre a changé de taille : à notre demande, ou par l'utilisateur. */
  function onWindowResized(): void {
    const size = { width: window.innerWidth, height: window.innerHeight };
    if (!userResizing && isOwnResize(size)) return;
    userResizing = true;
    onStretch(size);
    // Geste fini (plus de changement depuis un moment) : on recolle.
    clearTimeout(settleTimer);
    settleTimer = window.setTimeout(() => {
      userResizing = false;
      fireAndForget(fit());
    }, RESIZE_SETTLE_MS);
  }

  // Sans taille minimale, Windows empêche une fenêtre redimensionnable d'être
  // aussi basse que le bandeau horizontal.
  fireAndForget(getCurrentWindow().setMinSize(new LogicalSize(24, 24)));
  // La fenêtre suit le contenu (un élément de plus, une colonne de plus...).
  new ResizeObserver(handler(fit)).observe(root);
  window.addEventListener("resize", onWindowResized);
  return { fit };
}

/** Ce que le bandeau peut demander à sa fenêtre. */
export interface PipWindow {
  /** L'orientation actuelle. */
  orientation: () => Orientation;
  /** Redispose le contenu (après un changement de contenu). */
  layout: () => void;
  /** Bouton ⇅ / ⇆ : change d'orientation, avec le nombre de lignes retenu pour elle. */
  toggleOrientation: () => Promise<void>;
  /** Double-clic sur la poignée : retour à une seule ligne. */
  resetLines: () => Promise<void>;
}

/**
 * Prend en charge la taille et la disposition de la fenêtre du bandeau
 * `kind`. `onLayout` est appelée après chaque disposition (pour mettre à jour
 * le bouton d'orientation, par exemple).
 */
export function managePipWindow(
  kind: PipKind,
  parts: PipParts,
  onLayout: (orientation: Orientation) => void,
): PipWindow {
  let orientation: Orientation = readOrientation(kind);
  let lines = readLines(kind, orientation);

  function layout(): void {
    layoutPip(parts, orientation, lines);
    onLayout(orientation);
  }

  // L'utilisateur étire un bord : nombre de lignes selon la place (retenu
  // tout de suite, pour que l'aperçu de la fenêtre principale suive).
  const { fit } = stickToContent(parts.root, (size) => {
    const newLines = linesForSize(parts, orientation, size);
    if (newLines === lines) return;
    lines = newLines;
    saveLines(kind, orientation, lines);
    layout();
  });

  /**
   * Relit orientation et nombre de lignes dans les préférences et les
   * applique. Appelée quand elles changent ici (bouton ⇅, double-clic) ou
   * dans l'onglet « Bandeau » de la fenêtre principale.
   */
  async function applyPrefs(): Promise<void> {
    orientation = readOrientation(kind);
    lines = readLines(kind, orientation);
    layout();
    await fit();
  }

  // Réglages changés dans la fenêtre principale (l'événement `storage` ne
  // vient que des autres fenêtres, jamais de nos propres écritures).
  window.addEventListener("storage", (event) => {
    if (isPipPref(kind, event.key)) fireAndForget(applyPrefs());
  });

  return {
    orientation: () => orientation,
    layout,
    toggleOrientation: async () => {
      writeOrientation(kind, orientation === "vertical" ? "horizontal" : "vertical");
      await applyPrefs();
    },
    resetLines: async () => {
      saveLines(kind, orientation, 1);
      await applyPrefs();
    },
  };
}
