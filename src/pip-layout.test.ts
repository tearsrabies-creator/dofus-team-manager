// Tests des préférences des bandeaux (pip-layout.ts) : `npm test`.
//
// Le bandeau des comptes garde ses clés d'origine (sinon chaque utilisateur
// perdrait sa disposition à la mise à jour) ; le bandeau PL a les siennes.

import { describe, expect, it } from "vitest";
import { isPipPref, pipPrefKey } from "./pip-layout";

describe("pipPrefKey", () => {
  it("garde les clés d'origine du bandeau des comptes", () => {
    expect(pipPrefKey("team", "orientation")).toBe("pip-orientation");
    expect(pipPrefKey("team", "lines-vertical")).toBe("pip-lines-vertical");
    expect(pipPrefKey("team", "lines-horizontal")).toBe("pip-lines-horizontal");
    expect(pipPrefKey("team", "position")).toBe("pip-position");
  });

  it("donne des clés séparées au bandeau PL", () => {
    expect(pipPrefKey("pl", "orientation")).toBe("pl-pip-orientation");
    expect(pipPrefKey("pl", "lines-vertical")).toBe("pl-pip-lines-vertical");
    expect(pipPrefKey("pl", "position")).toBe("pl-pip-position");
  });

  it("donne des clés séparées au bandeau combat", () => {
    expect(pipPrefKey("combat", "position")).toBe("combat-pip-position");
    expect(pipPrefKey("combat", "width")).toBe("combat-pip-width");
  });
});

describe("isPipPref", () => {
  it("reconnaît les préférences de son bandeau seulement", () => {
    expect(isPipPref("team", "pip-orientation")).toBe(true);
    expect(isPipPref("team", "pip-lines-vertical")).toBe(true);
    expect(isPipPref("team", "pl-pip-orientation")).toBe(false);
    expect(isPipPref("pl", "pl-pip-lines-horizontal")).toBe(true);
    expect(isPipPref("pl", "pip-orientation")).toBe(false);
  });

  it("ignore la position et les autres préférences", () => {
    expect(isPipPref("team", "pip-position")).toBe(false);
    expect(isPipPref("team", "theme")).toBe(false);
    // Le choix du bandeau réglé dans l'onglet Bandeau n'est pas une disposition.
    expect(isPipPref("team", "pip-settings-kind")).toBe(false);
    expect(isPipPref("pl", "pip-settings-kind")).toBe(false);
  });

  it("considère un effacement complet comme un changement", () => {
    expect(isPipPref("pl", null)).toBe(true);
  });
});
