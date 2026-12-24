import { expect, test } from "vitest";
import { buildShortcut, KeyPress, readable } from "./shortcut-field";

function press(more: Partial<KeyPress>): KeyPress {
  return {
    code: "KeyP",
    held: new Set(),
    browserFlags: [false, false, false, false],
    altGraph: false,
    distinguishSides: false,
    ...more,
  };
}

test("une touche seule", () => {
  expect(buildShortcut(press({ code: "F2" }))).toBe("F2");
});

test("sans les côtés : modificateurs génériques, toujours dans le même ordre", () => {
  const held = new Set(["ShiftRight", "AltLeft", "ControlLeft"]);
  expect(buildShortcut(press({ held }))).toBe("Control+Alt+Shift+KeyP");
});

test("avec les côtés", () => {
  const held = new Set(["AltRight", "ControlLeft"]);
  expect(buildShortcut(press({ held, distinguishSides: true }))).toBe("ControlLeft+AltRight+KeyP");
});

test("les deux côtés enfoncés : le modificateur générique", () => {
  const held = new Set(["AltLeft", "AltRight"]);
  expect(buildShortcut(press({ held, distinguishSides: true }))).toBe("Alt+KeyP");
});

test("un modificateur déjà enfoncé avant le clic dans le champ", () => {
  expect(buildShortcut(press({ browserFlags: [true, false, false, false] }))).toBe("Control+KeyP");
});

test("AltGr : son faux Ctrl gauche ne compte pas avec les côtés", () => {
  const altGr = press({
    held: new Set(["AltRight"]),
    browserFlags: [true, true, false, false],
    altGraph: true,
  });
  expect(buildShortcut({ ...altGr, distinguishSides: true })).toBe("AltRight+KeyP");
  expect(buildShortcut(altGr)).toBe("Control+Alt+KeyP");
});

test("affichage lisible, comme sur un clavier AZERTY par défaut", () => {
  expect(readable("")).toBe("");
  expect(readable("ControlLeft+Shift+KeyQ")).toBe("Ctrl G + Maj + A");
  expect(readable("Alt+Digit1")).toBe("Alt + 1");
  expect(readable("Numpad5")).toBe("Pavé 5");
  expect(readable("Super+KeyP")).toBe("Win + P");
});
