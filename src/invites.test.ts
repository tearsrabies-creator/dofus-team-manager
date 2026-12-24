import { expect, test } from "vitest";
import { GameWindow, invitePlan } from "./common";

/** Une fenêtre connectée et cochée. */
function win(character: string | null, more: Partial<GameWindow> = {}): GameWindow {
  return {
    id: 1,
    key: character ?? "window-1",
    character,
    className: null,
    title: "",
    selected: character !== null,
    active: false,
    leader: false,
    number: null,
    ...more,
  };
}

test("le chef invite les autres personnages cochés", () => {
  const plan = invitePlan([
    win("Aline"),
    win("Boris", { leader: true }),
    win("Chloe", { selected: false }),
    win("Denis"),
    win(null),
  ]);
  expect(plan).toEqual({
    kind: "ready",
    command: "/invite Aline; /invite Denis",
    newLeader: null,
  });
});

test("sans couronne, la fenêtre au premier plan la reçoit", () => {
  const plan = invitePlan([win("Aline"), win("Boris", { active: true })]);
  expect(plan).toEqual({ kind: "ready", command: "/invite Aline", newLeader: "Boris" });
});

test("la couronne passe avant la fenêtre au premier plan", () => {
  const plan = invitePlan([win("Aline", { leader: true }), win("Boris", { active: true })]);
  expect(plan).toMatchObject({ command: "/invite Boris", newLeader: null });
});

test("le bouton est grisé, avec la raison", () => {
  const reason = (windows: GameWindow[]) => {
    const plan = invitePlan(windows);
    return plan.kind === "disabled" ? plan.reason : "";
  };
  expect(reason([win("Aline"), win(null)])).toContain("au moins deux");
  expect(reason([win("Aline"), win("Boris")])).toContain("couronne");
  expect(reason([win("Aline", { leader: true }), win("Boris", { selected: false })])).toContain(
    "Cochez",
  );
});
