// L'onglet « Apparence » de la fenêtre principale : palette de couleurs et
// mode jour / nuit. (Les « fonctions affichées » du même onglet font partie de
// la configuration : voir main.ts.)
//
// Ce sont des préférences partagées avec les bandeaux, qui les relisent quand
// elles changent.

import {
  applyTheme,
  currentPalette,
  currentTheme,
  el,
  Palette,
  PALETTES,
  readPref,
  writePref,
} from "./common";

type ThemeChoice = "auto" | "light" | "dark";

/** Le mode retenu : « auto » quand on suit Windows. */
function themeChoice(): ThemeChoice {
  const chosen = readPref("theme");
  return chosen === "light" || chosen === "dark" ? chosen : "auto";
}

/** Bouton ☾ / ☀ : passe du jour à la nuit. */
export function toggleTheme(): void {
  setTheme(currentTheme() === "dark" ? "light" : "dark");
}

/** Applique le thème et met à jour tout ce qui le montre. */
function renderTheme(): void {
  // Le bouton ☾ / ☀ suit le thème par le CSS seul (styles.css).
  applyTheme();
  for (const choice of ["auto", "light", "dark"] as const) {
    el(`mode-${choice}`).setAttribute("aria-pressed", String(choice === themeChoice()));
  }
  const palette = currentPalette();
  const mode = currentTheme();
  for (const half of document.querySelectorAll<HTMLElement>(".palette-half")) {
    const chosen = half.dataset.palette === palette && half.dataset.theme === mode;
    half.setAttribute("aria-pressed", String(chosen));
  }
  for (const card of document.querySelectorAll<HTMLElement>(".palette-card")) {
    card.classList.toggle("chosen", card.dataset.for === palette);
  }
}

function setTheme(choice: ThemeChoice): void {
  writePref("theme", choice);
  renderTheme();
}

function setPalette(palette: Palette, mode?: "light" | "dark"): void {
  writePref("palette", palette);
  if (mode) writePref("theme", mode);
  renderTheme();
}

/**
 * Une moitié de carte : un petit aperçu du thème dans un mode. Elle porte
 * elle-même `data-palette` et `data-theme`, donc le CSS lui donne les
 * couleurs de ce thème, quel que soit celui de la page.
 */
function paletteHalf(palette: Palette, name: string, mode: "light" | "dark"): HTMLElement {
  const half = document.createElement("button");
  half.type = "button";
  half.className = "palette-half";
  half.dataset.palette = palette;
  half.dataset.theme = mode;
  half.title = `${name}, version ${mode === "light" ? "jour" : "nuit"}`;
  half.setAttribute("aria-label", half.title);
  half.innerHTML =
    '<span class="swatch-surface"><span class="swatch-text"></span></span>' +
    '<span class="swatch-accent"></span>';
  half.addEventListener("click", () => setPalette(palette, mode));
  return half;
}

/** Dessine une carte par palette (une seule fois, au démarrage). */
function renderPaletteList(): void {
  const list = el("palette-list");
  for (const { id, name } of PALETTES) {
    const card = document.createElement("div");
    card.className = "palette-card";
    card.dataset.for = id;
    const halves = document.createElement("div");
    halves.className = "palette-halves";
    halves.append(paletteHalf(id, name, "light"), paletteHalf(id, name, "dark"));
    const label = document.createElement("button");
    label.type = "button";
    label.className = "palette-name";
    label.textContent = name;
    label.title = "Choisir ce thème en gardant le mode actuel";
    label.addEventListener("click", () => setPalette(id));
    card.append(halves, label);
    list.append(card);
  }
}

/** Prépare l'onglet Apparence. À appeler une fois, au démarrage de la fenêtre. */
export function startLookTab(): void {
  renderPaletteList();
  for (const choice of ["auto", "light", "dark"] as const) {
    el(`mode-${choice}`).addEventListener("click", () => setTheme(choice));
  }
  // En mode Auto, suivre Windows quand il passe du clair au sombre.
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", renderTheme);
  renderTheme();
}
