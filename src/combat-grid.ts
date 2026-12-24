// La grille « Actions par tour » : une ligne par tour, une colonne par rôle,
// puis les consignes pour tous. Chaque case est un champ de texte, avec une
// action par ligne.
//
// La grille est mise à jour EN PLACE : le combat avance (et l'état change)
// pendant qu'on tape, et la case en cours de saisie ne doit perdre ni son
// texte ni son curseur.

import { actionsOf, CombatPlan, CombatState, roleBadge, roleLabel } from "./combat";

/** Le temps sans frappe après lequel une saisie est envoyée. */
const PAUSE_MS = 300;

export type OnEdit = (planId: number, turn: number, roleId: number | null, lines: string[]) => void;

interface Cell {
  td: HTMLTableCellElement;
  area: HTMLTextAreaElement;
  /** Les actions connues de Rust. */
  known: string[];
  /** Envoie la saisie en attente, s'il y en a une. */
  flush: () => void;
  /** Vrai entre une frappe et son envoi. */
  dirty: boolean;
}

interface Grid {
  planId: number;
  /** Les rôles et le nombre de tours affichés, pour savoir si ça a changé. */
  shape: string;
  cells: Map<string, Cell>;
  onEdit: OnEdit;
}

/** La grille dessinée dans chaque tableau. */
const grids = new WeakMap<HTMLTableElement, Grid>();

/** Les actions d'une saisie : une par ligne, sans les lignes vides. */
function readLines(text: string): string[] {
  return text
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => line !== "");
}

function createCell(grid: Grid, turn: number, roleId: number | null): Cell {
  const td = document.createElement("td");
  const area = document.createElement("textarea");
  area.rows = 1;
  area.spellcheck = false;
  td.append(area);

  let timer: ReturnType<typeof setTimeout> | undefined;
  const { planId } = grid; // le plan où la saisie a commencé
  const cell: Cell = {
    td,
    area,
    known: [],
    dirty: false,
    flush: () => {
      clearTimeout(timer);
      if (!cell.dirty) return;
      cell.dirty = false;
      const lines = readLines(area.value);
      if (lines.join("\n") === cell.known.join("\n")) return;
      cell.known = lines;
      grid.onEdit(planId, turn, roleId, lines);
    },
  };
  area.addEventListener("input", () => {
    cell.dirty = true;
    clearTimeout(timer);
    timer = setTimeout(cell.flush, PAUSE_MS);
  });
  area.addEventListener("blur", () => {
    cell.flush();
    area.value = cell.known.join("\n"); // retire les lignes vides
  });
  return cell;
}

/** Reconstruit les lignes du tableau, en gardant les cases qui existent. */
function rebuild(table: HTMLTableElement, grid: Grid, plan: CombatPlan): void {
  const focused = document.activeElement;
  const cells = new Map<string, Cell>();
  const body = document.createElement("tbody");
  plan.turns.forEach((_, index) => {
    const turn = index + 1;
    const row = document.createElement("tr");
    const title = document.createElement("th");
    title.scope = "row";
    title.textContent = `T${turn}`;
    row.append(title);
    for (const roleId of [...plan.roles.map((role) => role.id), null]) {
      const key = `${turn}:${roleId}`;
      const cell = grid.cells.get(key) ?? createCell(grid, turn, roleId);
      cells.set(key, cell);
      row.append(cell.td);
    }
    body.append(row);
  });
  grid.cells = cells;
  table.replaceChildren(document.createElement("thead"), body);
  // Déplacer un élément lui fait perdre le focus (mais pas son curseur).
  if (focused instanceof HTMLTextAreaElement && table.contains(focused)) focused.focus();
}

/** Les titres des colonnes : les rôles dans l'ordre de jeu, puis « Tous ». */
function renderHead(table: HTMLTableElement, state: CombatState, plan: CombatPlan): void {
  const row = document.createElement("tr");
  const titles = plan.roles.map((role) => roleBadge(state, plan, role));
  for (const content of ["", ...titles, "Tous"]) {
    const title = document.createElement("th");
    title.scope = "col";
    title.append(content);
    row.append(title);
  }
  table.tHead!.replaceChildren(row);
}

/**
 * Dessine le plan dans le tableau, ou met à jour ce qui a changé. `onEdit`
 * est appelée avec les nouvelles actions d'une case.
 */
export function updateGrid(
  table: HTMLTableElement,
  state: CombatState,
  plan: CombatPlan,
  onEdit: OnEdit,
): void {
  let grid = grids.get(table);
  if (grid?.planId !== plan.id) {
    // Un autre plan : ce qui restait à envoyer concerne l'ancien.
    grid?.cells.forEach((cell) => cell.flush());
    grid = { planId: plan.id, shape: "", cells: new Map(), onEdit };
    grids.set(table, grid);
  }
  grid.onEdit = onEdit;

  const shape = JSON.stringify([plan.roles.map((role) => role.id), plan.turns.length]);
  if (shape !== grid.shape) {
    grid.shape = shape;
    rebuild(table, grid, plan);
  }
  renderHead(table, state, plan);

  const { fight } = state;
  plan.turns.forEach((_, index) => {
    const turn = index + 1;
    for (const role of [...plan.roles, null]) {
      const cell = grid.cells.get(`${turn}:${role?.id ?? null}`)!;
      const who = role ? roleLabel(state, plan, role) : "Tous";
      cell.area.setAttribute("aria-label", `Tour ${turn}, ${who}`);
      cell.td.classList.toggle(
        "current",
        fight.active && fight.turn === turn && role !== null && fight.current === role.id,
      );
      if (cell.dirty) continue; // la saisie en cours l'emporte
      cell.known = actionsOf(plan, turn, role?.id ?? null);
      const text = cell.known.join("\n");
      if (document.activeElement !== cell.area && cell.area.value !== text) cell.area.value = text;
    }
  });
}
