// Les séances de PL côté interface : les types de la séance envoyée par Rust
// (pl.rs, qui applique toutes les règles), quelques calculs pour l'affichage
// et le dessin d'une entrée du journal. Partagé par l'onglet PL (pl-tab.ts)
// et le bandeau PL (pl-pip.ts).

import { invoke } from "@tauri-apps/api/core";

// ---------------------------------------------------------------------------
// Types (les mêmes que dans pl.rs, en camelCase)
// ---------------------------------------------------------------------------

/** Un achat de combats, au prix unitaire du moment. */
export interface PlLot {
  id: number;
  count: number;
  price: number;
}

export interface PlClient {
  name: string;
  /** Prix perso, ou `null` : le client suit le prix d'un combat. */
  customPrice: number | null;
  lots: PlLot[];
}

export type PlEntryKind =
  | "newClient"
  | "payment"
  | "fight"
  | "undo"
  | "price"
  | "clientPrice"
  | "correction"
  | "removed"
  | "endSession";

export interface PlEntry {
  /** « 2026-12-18 14:10:43 ». */
  at: string;
  kind: PlEntryKind;
  title: string;
  detail: string;
  lines: string[];
}

export interface PlSession {
  active: boolean;
  price: number;
  clients: PlClient[];
  collected: number;
  earned: number;
  /** Les combats terminés qu'on peut encore annuler. */
  history: unknown[];
  journal: PlEntry[];
}

/** Ce qu'on peut demander à Rust (`PlAction` dans pl.rs). */
export type PlAction =
  | { type: "addClient"; name: string; count: number; price: number | null }
  | { type: "buy"; name: string; count: number }
  | { type: "setPrice"; price: number }
  | { type: "setClientPrice"; name: string; price: number | null }
  | { type: "fight" }
  | { type: "undo" }
  | { type: "correct"; name: string }
  | { type: "remove"; name: string }
  | { type: "endSession" }
  | { type: "setActive"; active: boolean };

// ---------------------------------------------------------------------------
// Échanges avec Rust
// ---------------------------------------------------------------------------

/** La séance en cours. */
export function readPl(): Promise<PlSession> {
  return invoke<PlSession>("pl_state");
}

/**
 * Applique une action. Rust prévient ensuite toutes les fenêtres
 * (événement `pl-changed`), celle-ci comprise.
 */
export function applyPl(action: PlAction): Promise<PlSession> {
  return invoke<PlSession>("pl_apply", { action });
}

// ---------------------------------------------------------------------------
// Calculs et textes
// ---------------------------------------------------------------------------

/** Combats restants d'un client. */
export function remaining(client: PlClient): number {
  return client.lots.reduce((sum, lot) => sum + lot.count, 0);
}

/** Ce qu'il faudrait lui rendre s'il s'arrêtait (chaque combat à son prix). */
export function owed(client: PlClient): number {
  return client.lots.reduce((sum, lot) => sum + lot.count * lot.price, 0);
}

/** Le prix unitaire d'un client : son prix perso, sinon le prix d'un combat. */
export function unitPrice(session: Pick<PlSession, "price">, client: PlClient): number {
  return client.customPrice ?? session.price;
}

/**
 * « 10 000 k » : les chiffres groupés par trois avec une espace fine
 * insécable (U+202F), exactement comme `kamas` dans pl.rs.
 */
export function kamas(n: number): string {
  const digits = String(Math.trunc(n));
  let out = "";
  for (let i = 0; i < digits.length; i++) {
    if (i > 0 && (digits.length - i) % 3 === 0) out += "\u202f";
    out += digits[i];
  }
  return `${out} k`;
}

/** « 0 combat », « 1 combat », « 4 combats ». */
export function combats(n: number): string {
  return `${n} combat${n > 1 ? "s" : ""}`;
}

/**
 * Le nom du raccourci « combat terminé » dans les messages de Rust
 * (shortcuts.rs) : chaque problème de raccourci commence par
 * « nom de l'action : ».
 */
const PL_FIGHT_ERROR_PREFIX = "Combat terminé : ";
/** De même pour les raccourcis de tour des plans de combat. */
const COMBAT_ERROR_PREFIXES = ["Tour suivant : ", "Tour précédent : "];

/**
 * Range les problèmes de raccourcis par onglet : « combat terminé » dans
 * l'onglet PL, les tours dans l'onglet Combats, les autres dans l'onglet
 * Équipe.
 */
export function splitShortcutErrors(errors: string[]): {
  team: string[];
  pl: string[];
  combat: string[];
} {
  const isPl = (text: string) => text.startsWith(PL_FIGHT_ERROR_PREFIX);
  const isCombat = (text: string) => COMBAT_ERROR_PREFIXES.some((p) => text.startsWith(p));
  return {
    team: errors.filter((text) => !isPl(text) && !isCombat(text)),
    pl: errors.filter(isPl),
    combat: errors.filter(isCombat),
  };
}

/** Vrai s'il reste au moins un combat à faire. */
export function canFight(session: PlSession): boolean {
  return session.clients.some((c) => remaining(c) > 0);
}

// ---------------------------------------------------------------------------
// Journal
// ---------------------------------------------------------------------------

/**
 * Ce qui distingue la dernière entrée du journal : sert à savoir si une
 * entrée est arrivée. La longueur ne suffit pas : Rust ne garde que les 200
 * dernières, elle cesse donc de changer.
 */
export function lastEntryKey(journal: PlEntry[]): string {
  return JSON.stringify([journal.length, journal[journal.length - 1] ?? null]);
}

/**
 * Une entrée du journal : l'heure (masquable par la classe `no-time` sur le
 * journal), le titre coloré selon le type (classe `kind-...`), le détail,
 * puis une ligne par client.
 */
export function renderEntry(entry: PlEntry): HTMLElement {
  const item = document.createElement("div");
  item.className = `entry kind-${entry.kind}`;

  const time = document.createElement("time");
  time.dateTime = entry.at.replace(" ", "T");
  time.textContent = entry.at.slice(11); // « 14:10:43 »
  const title = document.createElement("span");
  title.className = "title";
  title.textContent = entry.title;
  item.append(time, title);
  if (entry.detail) item.append(` ${entry.detail}`);

  for (const line of entry.lines) {
    const sub = document.createElement("div");
    sub.className = "sub";
    sub.textContent = line;
    item.append(sub);
  }
  return item;
}

// ---------------------------------------------------------------------------
// Bandeau PL
// ---------------------------------------------------------------------------

/**
 * La case d'un client dans le bandeau PL (et dans son aperçu) : nom, reste,
 * +1, +5, ✕. Les boutons portent leur action (`data-action`) et la case le
 * nom du client (`data-client`) : le bandeau écoute les clics une seule fois
 * pour toutes les cases. `interactive = false` (l'aperçu) : boutons hors de
 * portée du clavier.
 */
export function renderClientCell(client: PlClient, interactive: boolean): HTMLElement {
  const left = remaining(client);
  const cell = document.createElement("span");
  cell.className = "pl-cell";
  cell.classList.toggle("done", left === 0);
  cell.dataset.client = client.name;

  const name = document.createElement("span");
  name.className = "pl-name";
  name.textContent = client.name;
  const count = document.createElement("span");
  count.className = "pl-count";
  count.textContent = String(left);
  cell.append(name, count);

  const buttons: [string, string, string][] = [
    ["buy1", "+1", `${client.name} paie 1 combat de plus`],
    ["buy5", "+5", `${client.name} paie 5 combats de plus`],
    ["remove", "✕", `Retirer ${client.name}`],
  ];
  for (const [action, text, label] of buttons) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "small";
    button.dataset.action = action;
    button.textContent = text;
    button.title = label;
    button.setAttribute("aria-label", label);
    if (!interactive) button.tabIndex = -1;
    cell.append(button);
  }
  return cell;
}
