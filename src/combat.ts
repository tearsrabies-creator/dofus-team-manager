// Les plans de combat côté interface : les types de ce que Rust envoie
// (combat_app.rs, qui applique toutes les règles) et quelques calculs pour
// l'affichage. Partagé par l'onglet Combats (combat-tab.ts, combat-grid.ts)
// et le bandeau combat (combat-pip.ts).

import { invoke } from "@tauri-apps/api/core";
import { classBadge, className } from "./classes";

// ---------------------------------------------------------------------------
// Types (les mêmes que dans combat.rs, combat_turns.rs et combat_app.rs)
// ---------------------------------------------------------------------------

/** Une place dans l'ordre de jeu. */
export interface CombatRole {
  id: number;
  /** La clé de la classe (« cra »). */
  class: string;
  /** Le personnage qui la joue ; vide si on ne l'a pas précisé. */
  name: string;
  /** « C'est moi » : mon personnage choisi à la main pour ce rôle. */
  linked: string | null;
}

export interface CombatTurn {
  /** Identifiant du rôle → ses actions. */
  actions: Record<string, string[]>;
  /** Les consignes pour tous. */
  everyone: string[];
}

export interface CombatPlan {
  id: number;
  name: string;
  /** Dans l'ordre de jeu. */
  roles: CombatRole[];
  turns: CombatTurn[];
}

export interface CombatCheck {
  turn: number;
  role: number;
  index: number;
}

export interface CombatFight {
  active: boolean;
  plan: number | null;
  turn: number;
  /** Le rôle dont c'est le tour. */
  current: number | null;
  last: number | null;
  otherWindow: boolean;
  front: number | null;
  seen: number[];
  manual: number;
  /** Le personnage au premier plan, s'il n'est pas dans le plan. */
  outsider: string | null;
  checks: CombatCheck[];
  auto: boolean;
}

export interface CombatCharacter {
  name: string;
  class: string | null;
  connected: boolean;
}

export interface CombatState {
  plans: CombatPlan[];
  fight: CombatFight;
  /** Mes rôles : identifiant du rôle → mon personnage. */
  mine: Record<string, string>;
  characters: CombatCharacter[];
}

export interface CombatReply {
  state: CombatState;
  /** Les lignes de notes que Rust n'a pas comprises. */
  unreadable: string[];
  saveError: string | null;
}

/** Un plan reçu, tel qu'il voyage (combat_share.rs). */
export interface SharedPlan {
  v: number;
  name: string;
  roles: { class: string; name: string }[];
  turns: { actions: string[][]; everyone: string[] }[];
}

/** Ce qu'on peut demander à Rust (`CombatAction` dans combat_app.rs). */
export type CombatAction =
  | { type: "createPlan"; name: string }
  | { type: "createFromNotes"; name: string; text: string }
  | { type: "selectPlan"; planId: number }
  | { type: "renamePlan"; planId: number; name: string }
  | { type: "duplicatePlan"; planId: number }
  | { type: "deletePlan"; planId: number }
  | { type: "addRole"; planId: number; class: string }
  | { type: "removeRole"; roleId: number }
  | { type: "moveRole"; roleId: number; to: number }
  | { type: "renameRole"; roleId: number; name: string }
  | { type: "linkRole"; roleId: number; character: string | null }
  | {
      type: "setActions";
      planId: number;
      turn: number;
      roleId: number | null;
      lines: string[];
    }
  | { type: "addTurn"; planId: number }
  | { type: "importNotes"; planId: number; text: string }
  | { type: "importPlan"; text: string }
  | { type: "setActive"; active: boolean }
  | { type: "setAuto"; auto: boolean }
  | { type: "nextTurn" }
  | { type: "previousTurn" }
  | { type: "newFight" }
  | { type: "toggleCheck"; turn: number; roleId: number; index: number };

// ---------------------------------------------------------------------------
// Échanges avec Rust
// ---------------------------------------------------------------------------

export function readCombat(): Promise<CombatState> {
  return invoke<CombatState>("combat_state");
}

export function applyCombat(action: CombatAction): Promise<CombatReply> {
  return invoke<CombatReply>("combat_apply", { action });
}

// ---------------------------------------------------------------------------
// Calculs pour l'affichage
// ---------------------------------------------------------------------------

/** Le plan choisi, ou `null` s'il n'y en a aucun. */
export function selectedPlan(state: CombatState): CombatPlan | null {
  return state.plans.find((plan) => plan.id === state.fight.plan) ?? null;
}

/** « Crâ », ou « Crâ 2 » si le plan contient plusieurs rôles de cette classe. */
function classLabel(plan: CombatPlan, role: CombatRole): string {
  const same = plan.roles.filter((r) => r.class === role.class);
  const label = className(role.class);
  return same.length > 1 ? `${label} ${same.findIndex((r) => r.id === role.id) + 1}` : label;
}

/** Le nom d'un rôle : le personnage qui le tient, sinon sa classe. */
export function roleLabel(state: CombatState, plan: CombatPlan, role: CombatRole): string {
  return role.linked || role.name || state.mine[role.id] || classLabel(plan, role);
}

/** Les actions d'une case ; `roleId` vaut `null` pour les consignes. */
export function actionsOf(plan: CombatPlan, turn: number, roleId: number | null): string[] {
  const planned = plan.turns[turn - 1];
  if (!planned) return [];
  return (roleId === null ? planned.everyone : planned.actions[roleId]) ?? [];
}

/**
 * Mes personnages qui pourraient tenir ce rôle : ceux de sa classe, sauf
 * ceux désignés par leur nom pour un autre rôle du plan.
 */
export function candidates(state: CombatState, plan: CombatPlan, role: CombatRole): string[] {
  const fold = (name: string) => name.trim().toLowerCase();
  const taken = new Set(
    plan.roles.filter((r) => r.id !== role.id).map((r) => fold(r.linked ?? r.name)),
  );
  return state.characters
    .filter((c) => c.class === role.class && !taken.has(fold(c.name)))
    .map((c) => c.name);
}

/**
 * Ceux qui jouent après le rôle en cours, jusqu'à mon prochain personnage
 * (inclus). Après le dernier rôle, on repart du premier, au tour suivant.
 */
export function upcoming(
  state: CombatState,
  plan: CombatPlan,
): { role: CombatRole; turn: number; mine: boolean; actions: string[] }[] {
  const position = plan.roles.findIndex((role) => role.id === state.fight.current);
  if (position < 0) return [];
  const after = plan.roles.slice(position + 1);
  const next = [...after, ...plan.roles.slice(0, position + 1)].map((role, index) => {
    const turn = state.fight.turn + (index < after.length ? 0 : 1);
    const mine = state.mine[role.id] !== undefined;
    return { role, turn, mine, actions: actionsOf(plan, turn, role.id) };
  });
  const me = next.findIndex((step) => step.mine);
  return me < 0 ? next : next.slice(0, me + 1);
}

/** Le symbole et le nom d'un rôle : orange s'il est à moi, bleu sinon. */
export function roleBadge(state: CombatState, plan: CombatPlan, role: CombatRole): HTMLElement {
  const badge = document.createElement("span");
  badge.className = `role ${state.mine[role.id] ? "mine" : "ally"}`;
  const name = document.createElement("span");
  name.className = "role-name";
  name.textContent = roleLabel(state, plan, role);
  badge.append(classBadge(role.class), name);
  return badge;
}

/**
 * Où déposer une vignette lâchée en (x, y), parmi des vignettes rangées sur
 * plusieurs lignes : la place, dans le sens de la lecture, de la première
 * vignette située après ce point.
 */
export function dropIndex(
  boxes: { x: number; y: number; width: number; height: number }[],
  x: number,
  y: number,
): number {
  const index = boxes.findIndex(
    (box) => y < box.y || (y <= box.y + box.height && x < box.x + box.width / 2),
  );
  return index < 0 ? boxes.length : index;
}

// ---------------------------------------------------------------------------
// Partage
// ---------------------------------------------------------------------------

/** La longueur maximale d'un message Discord (sans abonnement). */
const DISCORD_LIMIT = 2000;

/** Ce qu'on affiche après avoir copié le code d'un plan. */
export function copyMessage(code: string): string {
  if (code.length <= DISCORD_LIMIT) return "Code copié.";
  return (
    "Code copié, mais il dépasse la limite d'un message Discord (2 000 caractères) : " +
    "envoyez plutôt le fichier."
  );
}

/** « Zuhul — 7 personnages, 8 tours ». */
export function previewText(plan: SharedPlan): string {
  const count = (n: number, word: string) => `${n} ${word}${n > 1 ? "s" : ""}`;
  return `${plan.name} — ${count(plan.roles.length, "personnage")}, ${count(plan.turns.length, "tour")}`;
}
