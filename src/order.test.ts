import { expect, test } from "vitest";
import { reorder } from "./order";

test("les personnages affichés prennent le nouvel ordre", () => {
  expect(reorder(["A", "B", "C"], ["C", "A", "B"])).toEqual(["C", "A", "B"]);
});

test("les personnages absents gardent leur place", () => {
  expect(reorder(["A", "absent", "B", "C"], ["C", "B", "A"])).toEqual(["C", "absent", "B", "A"]);
});

test("un nom inconnu de la configuration est ignoré", () => {
  expect(reorder(["A", "B"], ["inconnu", "B", "A"])).toEqual(["B", "A"]);
});
