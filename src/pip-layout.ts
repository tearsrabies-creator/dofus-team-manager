// La disposition du bandeau, partagée par le bandeau lui-même (pip.ts) et par
// son aperçu dans l'onglet « Bandeau » de la fenêtre principale (pip-tab.ts) :
// les deux utilisent le même code et le même CSS, l'aperçu est donc fidèle.
//
// Le bandeau est horizontal ou vertical, et ses pseudos sont répartis sur un
// nombre de « lignes » choisi : des colonnes en vertical, des rangées en
// horizontal (une seule par défaut). On le choisit en étirant le bandeau
// dans le sens perpendiculaire : un bandeau vertical élargi assez pour deux
// colonnes de pseudos passe à deux colonnes, puis à trois... La fenêtre, elle,
// colle toujours à son contenu : ce sont les pseudos qui donnent sa taille,
// et les boutons se rangent dans la place qu'ils laissent.
//
// Orientation et nombre de lignes sont des préférences (common.ts),
// partagées par toutes les fenêtres : quand l'une les change, les autres
// reçoivent l'événement `storage` du navigateur et se mettent à jour (voir
// isPipPref).

import { invoke } from "@tauri-apps/api/core";
import { classBadge } from "./classes";
import { crownButton, fireAndForget, GameWindow, readPref, writePref } from "./common";
import { clampLines, extentOf, linesIn, Size } from "./sizing";

export type { Size };
export type Orientation = "horizontal" | "vertical";

/** Les éléments d'un bandeau (le vrai, ou son aperçu). */
export type PipParts = { root: HTMLElement; characters: HTMLElement; tools: HTMLElement };

// ---------------------------------------------------------------------------
// Préférences
// ---------------------------------------------------------------------------

/**
 * Les bandeaux à colonnes ou rangées : celui des comptes (`team`, le bandeau d'origine) et
 * celui des séances de PL (`pl`). Chacun a ses propres préférences.
 */
export type PipKind = "team" | "pl";

/**
 * Tous les bandeaux. Celui des combats a une disposition à lui
 * (combat-pip.ts) : ni orientation, ni colonnes, mais une largeur.
 */
export type AnyPip = PipKind | "combat";

type PipPrefName = "orientation" | "position" | "width" | `lines-${Orientation}`;

/**
 * Le nom d'une préférence d'un bandeau. Le bandeau des comptes garde les
 * noms d'origine (« pip-orientation »...) pour que personne ne perde sa
 * disposition ; les autres commencent par « pl- » ou « combat- ».
 */
export function pipPrefKey(kind: AnyPip, name: PipPrefName): string {
  return `${kind === "team" ? "" : `${kind}-`}pip-${name}`;
}

export function readOrientation(kind: PipKind): Orientation {
  return readPref(pipPrefKey(kind, "orientation")) === "vertical" ? "vertical" : "horizontal";
}

export function writeOrientation(kind: PipKind, orientation: Orientation): void {
  writePref(pipPrefKey(kind, "orientation"), orientation);
}

/** Le nombre de lignes choisi pour une orientation (1 par défaut). */
export function readLines(kind: PipKind, orientation: Orientation): number {
  const lines = Number(readPref(pipPrefKey(kind, `lines-${orientation}`)));
  return Number.isInteger(lines) && lines >= 1 ? lines : 1;
}

export function saveLines(kind: PipKind, orientation: Orientation, lines: number): void {
  writePref(pipPrefKey(kind, `lines-${orientation}`), String(lines));
}

/**
 * Vrai si une préférence modifiée (clé reçue avec l'événement `storage`)
 * concerne la disposition du bandeau `kind`. `null` : tout a été effacé.
 */
export function isPipPref(kind: PipKind, key: string | null): boolean {
  if (key === null) return true;
  const linesPrefix = pipPrefKey(kind, "lines-vertical").replace(/vertical$/, "");
  return key === pipPrefKey(kind, "orientation") || key.startsWith(linesPrefix);
}

// ---------------------------------------------------------------------------
// Contenu
// ---------------------------------------------------------------------------

/** Dessine les pseudos des fenêtres connectées (sans pseudo, rien à afficher). */
export function renderCharacters(container: HTMLElement, windows: GameWindow[]): void {
  const connected = windows.filter((w) => w.character !== null);
  if (connected.length === 0) {
    const empty = document.createElement("span");
    empty.className = "empty";
    empty.textContent = "Aucun personnage";
    container.replaceChildren(empty);
  } else {
    container.replaceChildren(...connected.map(characterBox));
  }
}

/**
 * L'encadré d'un personnage : le bouton du pseudo et sa couronne (deux
 * boutons distincts : un bouton ne peut pas en contenir un autre).
 */
function characterBox(w: GameWindow): HTMLSpanElement {
  const box = document.createElement("span");
  // `crown-host` : la couronne apparaît au survol de l'encadré (styles.css).
  box.className = "character crown-host";
  box.classList.toggle("active", w.active);
  box.classList.toggle("unselected", !w.selected);

  const button = document.createElement("button");
  button.type = "button";
  button.className = "character-name";
  button.title = `Afficher ${w.character}`;
  button.append(classBadge(w.className), w.character ?? "");
  button.addEventListener("click", () => fireAndForget(invoke("activate_window", { id: w.id })));

  // La couronne, partagée avec la fenêtre principale (voir common.ts).
  box.append(button, crownButton(w));
  return box;
}

// ---------------------------------------------------------------------------
// Disposition
// ---------------------------------------------------------------------------

/**
 * La taille naturelle du plus grand élément d'une grille, dans le sens
 * perpendiculaire (sa largeur en vertical, sa hauteur en horizontal). Le
 * navigateur ne redessine rien entre les deux changements de classe : pas de
 * clignotement.
 */
function itemSize(grid: HTMLElement, vertical: boolean): number {
  grid.classList.add("measuring");
  let size = 0;
  for (const item of grid.children) {
    const rect = item.getBoundingClientRect();
    size = Math.max(size, vertical ? rect.width : rect.height);
  }
  grid.classList.remove("measuring");
  return size;
}

/**
 * Place les éléments d'une grille sur `lines` lignes (des colonnes en
 * vertical, des rangées en horizontal).
 *
 * `fillAlong` : les pseudos remplissent une ligne avant de passer à la
 * suivante (colonne 1 de haut en bas, puis colonne 2...) ; les boutons, eux,
 * se rangent en travers (une rangée de boutons sous les pseudos en vertical).
 */
function place(grid: HTMLElement, vertical: boolean, lines: number, fillAlong: boolean): void {
  const perLine = Math.ceil(Math.max(grid.children.length, 1) / lines);
  if (vertical) {
    // `lines` colonnes de même largeur ; les pseudos s'y étirent.
    grid.style.gridTemplateColumns = `repeat(${lines}, ${fillAlong ? "1fr" : "auto"})`;
    grid.style.gridTemplateRows = `repeat(${perLine}, auto)`;
    grid.style.gridAutoFlow = fillAlong ? "column" : "row";
  } else {
    grid.style.gridTemplateRows = `repeat(${lines}, auto)`;
    grid.style.gridTemplateColumns = `repeat(${perLine}, auto)`;
    grid.style.gridAutoFlow = fillAlong ? "row" : "column";
  }
}

/**
 * Dispose un bandeau avec `lines` lignes de pseudos (au plus une par pseudo).
 * Les boutons ne dépassent pas l'étendue des pseudos : ils se rangent sur
 * autant de lignes qu'il en tient dans cette place.
 */
export function layoutPip(parts: PipParts, orientation: Orientation, lines: number): void {
  const { root, characters, tools } = parts;
  const vertical = orientation === "vertical";
  root.classList.toggle("vertical", vertical);
  root.classList.toggle("horizontal", !vertical);

  const characterLines = clampLines(characters.children.length, lines);
  place(characters, vertical, characterLines, true);
  // L'étendue des pseudos dans le sens perpendiculaire : leurs lignes et les
  // écarts entre elles.
  const extent = extentOf(characterLines, itemSize(characters, vertical));
  const toolLines = linesIn(extent, itemSize(tools, vertical));
  place(tools, vertical, clampLines(tools.children.length, toolLines), false);
}

/**
 * Le nombre de lignes de pseudos qui tiennent dans un bandeau de taille
 * `size` (par exemple pendant qu'on l'étire) : seul compte le sens
 * perpendiculaire, une fois retirés la bordure et la marge intérieure.
 */
export function linesForSize(parts: PipParts, orientation: Orientation, size: Size): number {
  const vertical = orientation === "vertical";
  const style = getComputedStyle(parts.root);
  const px = (property: string) => parseFloat(style.getPropertyValue(property)) || 0;
  const room = vertical
    ? size.width -
      px("padding-left") -
      px("padding-right") -
      px("border-left-width") -
      px("border-right-width")
    : size.height -
      px("padding-top") -
      px("padding-bottom") -
      px("border-top-width") -
      px("border-bottom-width");
  const item = itemSize(parts.characters, vertical);
  return clampLines(parts.characters.children.length, linesIn(room, item));
}

/** « 2 colonnes », « 1 rangée »... */
export function linesLabel(orientation: Orientation, lines: number): string {
  const word = orientation === "vertical" ? "colonne" : "rangée";
  return `${lines} ${word}${lines > 1 ? "s" : ""}`;
}
