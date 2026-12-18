// Tests des calculs et des textes des séances de PL (pl.ts) : `npm test`.
// Les mêmes règles existent côté Rust (pl.rs) : les deux doivent afficher
// exactement les mêmes montants.

import { describe, expect, it } from "vitest";
import { combats, kamas, owed, PlClient, remaining, unitPrice } from "./pl";

const client = (lots: [number, number][], customPrice: number | null = null): PlClient => ({
  name: "A",
  customPrice,
  lots: lots.map(([count, price], i) => ({ id: i + 1, count, price })),
});

describe("kamas", () => {
  it("groupe les chiffres par trois avec une espace fine insécable", () => {
    expect(kamas(0)).toBe("0 k");
    expect(kamas(999)).toBe("999 k");
    expect(kamas(10000)).toBe("10\u202f000 k");
    expect(kamas(1234567)).toBe("1\u202f234\u202f567 k");
  });
});

describe("combats", () => {
  it("accorde au singulier jusqu'à 1", () => {
    expect(combats(0)).toBe("0 combat");
    expect(combats(1)).toBe("1 combat");
    expect(combats(2)).toBe("2 combats");
  });
});

describe("remaining et owed", () => {
  it("comptent chaque lot à son propre prix", () => {
    const c = client([
      [4, 10000],
      [5, 12000],
    ]);
    expect(remaining(c)).toBe(9);
    expect(owed(c)).toBe(100000);
  });
});

describe("unitPrice", () => {
  it("prend le prix perso, sinon le prix d'un combat", () => {
    expect(unitPrice({ price: 10000 }, client([], null))).toBe(10000);
    expect(unitPrice({ price: 10000 }, client([], 8000))).toBe(8000);
  });
});
