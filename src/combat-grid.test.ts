// @vitest-environment happy-dom
//
// La grille des actions (combat-grid.ts) : elle ne doit jamais perdre ce que
// l'utilisateur est en train de taper.

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { CombatPlan, CombatState } from "./combat";
import { updateGrid } from "./combat-grid";

const plan = (id: number, first = "A"): CombatPlan => ({
  id,
  name: `Plan ${id}`,
  roles: [
    { id: id * 10, class: "cra", name: "", linked: null },
    { id: id * 10 + 1, class: "sram", name: "", linked: null },
  ],
  turns: [
    { actions: { [id * 10]: [first] }, everyone: [] },
    { actions: {}, everyone: ["Tous"] },
  ],
});

const state = (turn = 1, current: number | null = null): CombatState => ({
  plans: [],
  fight: {
    active: true,
    plan: 1,
    turn,
    current,
    last: null,
    otherWindow: false,
    front: null,
    seen: [],
    manual: 0,
    outsider: null,
    checks: [],
    auto: true,
  },
  mine: {},
  characters: [],
});

let table: HTMLTableElement;
const onEdit = vi.fn();
const cells = () => [...table.querySelectorAll("textarea")];

function type(cell: HTMLTextAreaElement, text: string): void {
  cell.focus();
  cell.value = text;
  cell.dispatchEvent(new Event("input", { bubbles: true }));
}

beforeEach(() => {
  vi.useFakeTimers();
  onEdit.mockReset();
  table = document.createElement("table");
  document.body.replaceChildren(table);
});
afterEach(() => vi.useRealTimers());

describe("updateGrid", () => {
  it("dessine une case par tour et par rôle, plus les consignes", () => {
    updateGrid(table, state(), plan(1), onEdit);
    expect(cells()).toHaveLength(6);
    expect(cells()[0].value).toBe("A");
    expect(cells()[5].value).toBe("Tous");
  });

  it("montre du texte, jamais du HTML", () => {
    const evil = "<img src=x onerror=alert(1)>";
    const before = plan(1, evil);
    before.roles[1].name = evil;
    updateGrid(table, state(), before, onEdit);
    expect(cells()[0].value).toBe(evil);
    expect(table.querySelector("img[src=x]")).toBeNull();
    expect(table.textContent).toContain(evil);
  });

  it("garde la case en cours de saisie quand le combat avance", () => {
    updateGrid(table, state(), plan(1), onEdit);
    const cell = cells()[0];
    type(cell, "A\nen cours");
    cell.setSelectionRange(3, 3);
    updateGrid(table, state(2, 11), plan(1), onEdit);
    expect(cells()[0]).toBe(cell);
    expect(cell.value).toBe("A\nen cours");
    expect(cell.selectionStart).toBe(3);
    expect(table.querySelectorAll("td.current")).toHaveLength(1);
    expect(cells()[4].closest("td")!.className).toContain("current");
  });

  it("envoie la saisie après une pause, sans les lignes vides", () => {
    updateGrid(table, state(), plan(1), onEdit);
    type(cells()[1], " B \n\n  \nC");
    expect(onEdit).not.toHaveBeenCalled();
    vi.advanceTimersByTime(300);
    expect(onEdit).toHaveBeenCalledExactlyOnceWith(1, 1, 11, ["B", "C"]);
  });

  it("envoie tout de suite en quittant la case, une seule fois", () => {
    updateGrid(table, state(), plan(1), onEdit);
    type(cells()[2], "Pour tous");
    cells()[2].blur();
    expect(onEdit).toHaveBeenCalledExactlyOnceWith(1, 1, null, ["Pour tous"]);
    vi.advanceTimersByTime(1000);
    expect(onEdit).toHaveBeenCalledTimes(1);
  });

  it("n'envoie rien quand rien n'a changé", () => {
    updateGrid(table, state(), plan(1), onEdit);
    cells()[0].focus();
    cells()[0].blur();
    expect(onEdit).not.toHaveBeenCalled();
  });

  it("envoie la saisie à l'ancien plan si on en change", () => {
    updateGrid(table, state(), plan(1), onEdit);
    type(cells()[0], "Z");
    updateGrid(table, state(), plan(2), onEdit);
    expect(onEdit).toHaveBeenCalledExactlyOnceWith(1, 1, 10, ["Z"]);
    expect(cells()[0].value).toBe("A");
  });
});
