// @vitest-environment happy-dom
//
// Tests du dessin d'un client dans le bandeau PL (pl.ts) : `npm test`.
// Ce fichier a besoin d'une page (simulée par happy-dom).
// La ligne suivante donne à TypeScript les types de Node (pour lire styles.css).
/// <reference types="node" />

import { describe, expect, it } from "vitest";
import { PlClient, renderClientCell } from "./pl";

const client = (count: number): PlClient => ({
  name: "Tartenpion",
  customPrice: null,
  lots: [{ id: 1, count, price: 10000 }],
});

describe("renderClientCell", () => {
  it("montre le nom, le reste et les boutons +1, +5, ✕", () => {
    const cell = renderClientCell(client(4), true);
    expect(cell.querySelector(".pl-name")?.textContent).toBe("Tartenpion");
    expect(cell.querySelector(".pl-count")?.textContent).toBe("4");
    const actions = [...cell.querySelectorAll("button")].map((b) => b.dataset.action);
    expect(actions).toEqual(["buy1", "buy5", "remove"]);
    expect(cell.dataset.client).toBe("Tartenpion");
  });

  it("grise un client sans combat restant", () => {
    expect(renderClientCell(client(0), true).classList.contains("done")).toBe(true);
    expect(renderClientCell(client(1), true).classList.contains("done")).toBe(false);
  });

  it("ne rend aucun bouton atteignable dans l'aperçu", () => {
    const buttons = [...renderClientCell(client(4), false).querySelectorAll("button")];
    expect(buttons).toHaveLength(3);
    for (const button of buttons) expect(button.tabIndex).toBe(-1);
  });
});

describe("journal de l'onglet PL", () => {
  it("se fait défiler à la souris au lieu de déplacer la fenêtre", async () => {
    const { readFileSync } = await import("node:fs");
    // Sans les <link> : happy-dom ne charge pas les feuilles de style et le signale.
    const html = readFileSync("index.html", "utf-8").replace(/<link\b[^>]*>/g, "");
    const page = new DOMParser().parseFromString(html, "text/html");
    const journal = page.getElementById("pl-journal");
    expect(journal?.getAttribute("data-tauri-drag-region")).toBe("false");
  });
});
