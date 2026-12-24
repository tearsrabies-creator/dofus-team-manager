import { describe, expect, it } from "vitest";
import {
  actionsOf,
  candidates,
  CombatPlan,
  CombatRole,
  CombatState,
  copyMessage,
  dropIndex,
  previewText,
  roleLabel,
  selectedPlan,
} from "./combat";

const role = (id: number, className: string, more: Partial<CombatRole> = {}): CombatRole => ({
  id,
  class: className,
  name: "",
  linked: null,
  ...more,
});

function stateOf(roles: CombatRole[], more: Partial<CombatState> = {}): CombatState {
  const plan: CombatPlan = {
    id: 1,
    name: "Test",
    roles,
    turns: [{ actions: { "10": ["A", "B"] }, everyone: ["Tous"] }],
  };
  return {
    plans: [plan],
    fight: {
      active: true,
      plan: 1,
      turn: 1,
      current: null,
      last: null,
      otherWindow: false,
      outsider: null,
      checks: [],
      auto: true,
    },
    mine: {},
    characters: [],
    ...more,
  };
}

describe("roleLabel", () => {
  const label = (state: CombatState, index: number) =>
    roleLabel(state, state.plans[0], state.plans[0].roles[index]);

  it("montre la classe, numérotée seulement s'il y en a plusieurs", () => {
    expect(label(stateOf([role(10, "cra"), role(11, "sram")]), 0)).toBe("Crâ");
    const two = stateOf([role(10, "cra"), role(11, "sram"), role(12, "cra")]);
    expect(label(two, 0)).toBe("Crâ 1");
    expect(label(two, 2)).toBe("Crâ 2");
  });

  it("préfère le lien, puis le nom, puis mon personnage trouvé", () => {
    const state = stateOf(
      [
        role(10, "cra", { name: "Ami", linked: "MonCra" }),
        role(11, "cra", { name: "Ami" }),
        role(12, "cra"),
      ],
      { mine: { "12": "Autre" } },
    );
    expect([0, 1, 2].map((i) => label(state, i))).toEqual(["MonCra", "Ami", "Autre"]);
  });
});

describe("actionsOf", () => {
  const plan = stateOf([role(10, "cra"), role(11, "sram")]).plans[0];
  it("donne les actions d'un rôle ou les consignes pour tous", () => {
    expect(actionsOf(plan, 1, 10)).toEqual(["A", "B"]);
    expect(actionsOf(plan, 1, 11)).toEqual([]);
    expect(actionsOf(plan, 1, null)).toEqual(["Tous"]);
  });
  it("ne prévoit rien après le dernier tour", () => {
    expect(actionsOf(plan, 9, 10)).toEqual([]);
    expect(actionsOf(plan, 9, null)).toEqual([]);
  });
});

describe("candidates", () => {
  const me = (name: string, className: string) => ({ name, class: className, connected: true });
  it("propose mes personnages de la classe, sauf ceux nommés ailleurs dans le plan", () => {
    const state = stateOf([role(10, "cra", { name: "crazy" }), role(11, "cra")], {
      characters: [me("Crazy", "cra"), me("MonCra", "cra"), me("MonSram", "sram")],
      mine: { "10": "Crazy" },
    });
    expect(candidates(state, state.plans[0], state.plans[0].roles[1])).toEqual(["MonCra"]);
  });
  it("propose aussi un personnage placé tout seul sur un autre rôle", () => {
    const state = stateOf([role(10, "cra"), role(11, "cra")], {
      characters: [me("MonCra", "cra")],
      mine: { "10": "MonCra" },
    });
    expect(candidates(state, state.plans[0], state.plans[0].roles[1])).toEqual(["MonCra"]);
  });
});

describe("selectedPlan", () => {
  it("rend null sans plan", () => {
    const state = stateOf([]);
    expect(selectedPlan(state)?.name).toBe("Test");
    expect(selectedPlan({ ...state, plans: [] })).toBeNull();
  });
});

describe("dropIndex", () => {
  // Deux rangées de trois vignettes de 100 × 30.
  const boxes = [0, 1, 2, 3, 4, 5].map((i) => ({
    x: (i % 3) * 110,
    y: Math.floor(i / 3) * 40,
    width: 100,
    height: 30,
  }));
  it("trouve la place dans le sens de la lecture", () => {
    expect(dropIndex(boxes, 5, 10)).toBe(0);
    expect(dropIndex(boxes, 120, 10)).toBe(1);
    expect(dropIndex(boxes, 330, 10)).toBe(3); // fin de la 1re rangée
    expect(dropIndex(boxes, 5, 55)).toBe(3);
    expect(dropIndex(boxes, 330, 55)).toBe(6);
    expect(dropIndex(boxes, 5, 300)).toBe(6); // sous la dernière rangée
    expect(dropIndex([], 5, 5)).toBe(0);
  });
});

describe("partage", () => {
  it("prévient quand le code dépasse un message Discord", () => {
    expect(copyMessage("a".repeat(2000))).toBe("Code copié.");
    expect(copyMessage("a".repeat(2001))).toContain("envoyez plutôt le fichier");
  });
  it("résume un plan reçu", () => {
    const shared = (roles: number, turns: number) => ({
      v: 1,
      name: "Zuhul",
      roles: Array.from({ length: roles }, () => ({ class: "cra", name: "" })),
      turns: Array.from({ length: turns }, () => ({ actions: [], everyone: [] })),
    });
    expect(previewText(shared(1, 1))).toBe("Zuhul — 1 personnage, 1 tour");
    expect(previewText(shared(7, 8))).toBe("Zuhul — 7 personnages, 8 tours");
  });
});
