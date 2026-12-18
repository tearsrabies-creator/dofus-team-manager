# Séances de PL — plan de réalisation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Suivre des séances de PL (clients, combats payés, prix, argent, journal) depuis un onglet « PL », un second bandeau et un raccourci clavier.

**Architecture:** Rust est propriétaire de la séance. Un module pur et testé (`pl.rs`) applique les règles, `pl_store.rs` l'enregistre sur disque et écrit `pl.log`, une commande unique `pl_apply` reçoit les actions des trois surfaces et prévient les fenêtres par l'événement `pl-changed`. L'interface ne fait qu'afficher la vue renvoyée par Rust. Le second bandeau réutilise la disposition du bandeau existant, rendue paramétrable par « genre » de bandeau (`team` / `pl`).

**Tech Stack:** Tauri 2.12, Rust (serde, crate `windows`), TypeScript sans framework, Vite, Vitest.

**Spec:** `docs/superpowers/specs/2026-12-18-seances-pl-design.md`

## Global Constraints

- Tout texte visible est en français, avec les accents ; le code et les commentaires suivent le style pédagogique existant (commentaires en français qui expliquent le « pourquoi »).
- CSP de production `style-src 'self'` : pas d'attribut `style=` dans le HTML. Poser les styles par script (`element.style.x = …`) reste permis, comme dans `pip-layout.ts`.
- « Ne pas gêner le jeu » : rien ne tourne en boucle, aucun appel bloquant sur le thread principal. Écritures de fichiers petites et ponctuelles.
- Montants en kamas : entiers `u64`. Format affiché et écrit : groupes de trois chiffres séparés par U+202F (espace fine insécable), suffixe `" k"`, par exemple `10 000 k`. Même règle en Rust (`kamas()`) et en TypeScript (`kamas()`).
- Accord : « 1 combat », « 0 combat », « 2 combats ».
- Horodatage des entrées : `AAAA-MM-JJ HH:MM:SS`, heure locale (réutiliser `crash_log::now()`, à rendre `pub(crate)`).
- Vérifications à passer avant chaque commit : `npm run check`, `npm test`, et dans `src-tauri` : `cargo fmt --check`, `cargo clippy --all-targets -- -W clippy::pedantic -D warnings`, `cargo test`.
- Messages de commit en français, terminés par `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Review Focus

1. **Annuler après un retrait ou un paiement** : annuler un combat après avoir retiré un client ou ajouté un lot doit rendre le combat au bon lot (identifié, pas par position), ignorer le client retiré et garder des totaux justes. Testé à la tâche 1.
2. **Fichier de séance abîmé ou d'une version future** : un `pl-session.json` illisible ne doit pas empêcher le démarrage. On repart d'une séance vide et on garde l'ancien fichier sous `pl-session.bad.json`. Testé à la tâche 2.
3. **Noms de clients à la casse près, ou avec des espaces autour** : « bidule » et « Bidule » désignent le même client, et un nom vide est refusé. Testé à la tâche 1.
4. **Champ de prix vidé ou négatif** : vider le prix d'un client le remet au défaut. Un prix global vide ou invalide ne change rien et laisse le champ revenir à la valeur actuelle. Testé aux tâches 1 et 5.
5. **Le bandeau PL ne doit pas garder le focus** après « + client », y compris quand on valide avec Entrée, annule avec Échap, ou clique dans le jeu sans valider. Le focus revient à la fenêtre d'avant et la fenêtre redevient non activable. C'est vérifié à la main à la tâche 6, car l'environnement de test n'a pas de fenêtres.

---

### Task 1 : modèle et règles de la séance (Rust, pur)

**Files:**

- Create: `src-tauri/src/pl.rs`
- Modify: `src-tauri/src/lib.rs` (ligne `mod pl;` et entrée dans la liste des modules du commentaire d'en-tête)

**Interfaces:**

- Produces (toutes les structures en `#[derive(Debug, Clone, Serialize, Deserialize)]`, `#[serde(default, rename_all = "camelCase")]` quand c'est utile) :
  - `pub struct Lot { pub id: u64, pub count: u32, pub price: u64 }`
  - `pub struct Client { pub name: String, pub custom_price: Option<u64>, pub lots: Vec<Lot> }`
  - `pub struct Consumed { pub client: String, pub lot_id: u64, pub price: u64 }`, et `pub type Fight = Vec<Consumed>`
  - `pub enum EntryKind { NewClient, Payment, Fight, Undo, Price, ClientPrice, Correction, Removed, EndSession }`, en JSON `rename_all = "camelCase"`
  - `pub struct Entry { pub at: String, pub kind: EntryKind, pub title: String, pub detail: String, pub lines: Vec<String> }`
  - `pub struct Session { pub active: bool, pub price: u64, pub clients: Vec<Client>, pub collected: u64, pub earned: u64, pub history: Vec<Fight>, pub journal: Vec<Entry>, pub next_lot_id: u64 }`, avec `Default` : `price = 10_000`, `active = false`
  - `pub enum PlAction`, `#[serde(tag = "type", rename_all = "camelCase")]` : `AddClient { name: String, count: u32, price: Option<u64> }`, `Buy { name: String, count: u32 }`, `SetPrice { price: u64 }`, `SetClientPrice { name: String, price: Option<u64> }`, `Fight`, `Undo`, `Correct { name: String }`, `Remove { name: String }`, `EndSession`, `SetActive { active: bool }`
  - `impl Session { pub fn apply(&mut self, action: PlAction, at: &str) -> Result<Option<Entry>, String> }` : modifie la séance, ajoute l'entrée au journal (borné aux 200 dernières entrées) et la rend. `Ok(None)` quand rien n'a changé (exemple : Fight sans combat restant) ou pour `SetActive`. `Err(message en français)` pour une action invalide (nom vide, client inconnu, count = 0).
  - `pub fn unit_price(&self, client: &Client) -> u64` (prix perso, sinon prix global), `pub fn remaining(client: &Client) -> u32`, `pub fn owed(client: &Client) -> u64`, `pub fn kamas(n: u64) -> String`, `pub fn combats(n: u32) -> String` (« 4 combats »)

Règles (spec, partie « Modèle et règles d'argent ») :

- Les noms sont comparés après `trim()`, sans tenir compte de la casse (`to_lowercase`). Le nom gardé est celui de la première saisie.
- `AddClient` sur un nom existant se comporte comme `Buy`. Le `price` d'`AddClient` égal au prix global devient `None`.
- `Buy` crée un lot `{ id: next_lot_id, count, price: unit_price }` et ajoute `count × price` à `collected`.
- `Fight` : pour chaque client, retire 1 au **plus ancien** lot non vide, ajoute son prix à `earned` et le note dans le `Fight` (`lot_id`). Si aucun client n'a de combat, `Ok(None)`.
- `Undo` : dépile le dernier `Fight`. Pour chaque `Consumed` dont le client existe encore, remet 1 au lot `lot_id`. Si ce lot a été vidé par une correction, recrée-le `{ id: lot_id, count: 1, price }` en tête de liste. Soustrait le prix de `earned`.
- `Correct` : retire 1 au **plus récent** lot non vide et soustrait son prix de `collected`.
- `Remove` : retire le client et soustrait `owed(client)` de `collected` (on le rembourse). `earned` ne bouge pas.
- `SetClientPrice` : `None`, ou une valeur égale au prix global, remet `custom_price` à `None`.
- `EndSession` : écrit le bilan, puis vide `clients`, `history`, et remet `collected` et `earned` à 0. `price` est gardé.
- Textes des entrées : reprendre exactement le tableau « Journal » de la spec (titres, détails, une ligne par client).

- [ ] **Step 1 : écrire les tests qui échouent** dans `#[cfg(test)] mod tests` de `pl.rs`. Avec `const AT: &str = "2026-12-18 14:00:00";` et une séance à `price = 10_000` :

  - `add_then_fight_consumes_oldest_lot` : AddClient Tartenpion 5, Buy Tartenpion 5 après `SetPrice 12_000`, puis Fight. On attend `remaining = 9`, `earned = 10_000`, `collected = 110_000`, `owed = 4×10_000 + 5×12_000`.
  - `fight_entry_lists_every_client` : deux clients (5 et 1), deux Fight. L'entrée a le titre `"Fin de combat"`, le détail `"— reste :"` et les lignes `["Tartenpion : 3 combats", "Bidule : 0 combat"]`. Le second Fight ne touche pas Bidule.
  - `fight_without_remaining_does_nothing` : `apply(Fight)` rend `Ok(None)` et `history` reste vide.
  - `undo_restores_exact_lot_after_payment_and_correction` : AddClient A 1 ; Fight ; Buy A 5 au nouveau prix 12_000 ; Correct A ; Undo. On attend que le lot d'origine (10_000) soit recréé avec `count = 1`, que `earned` revienne à 0 et que `remaining = 5`.
  - `undo_skips_removed_client` : A 5, B 5, Fight, Remove B, Undo. On attend `remaining(A) = 5` et `earned = 10_000` (le combat de B reste gagné).
  - `remove_refunds_remaining` : A 5, Fight, Remove A. On attend `collected = 10_000` et `earned = 10_000`, et les lignes de l'entrée `["A : 4 combats non faits, 40 000 k à rendre"]` (U+202F dans le montant).
  - `names_match_trimmed_and_case_insensitive` : AddClient « Bidule », puis AddClient « bidule » 2. Il reste un seul client « Bidule », avec 2 lots.
  - `empty_name_is_refused` : `AddClient { name: "  " }` rend `Err`.
  - `client_price_back_to_default` : `SetClientPrice A Some(8_000)`, puis `Some(10_000)`. On attend `custom_price = None`. Un `Buy` ultérieur après `SetPrice 12_000` utilise 12_000.
  - `end_session_reports_and_resets` : l'entrée a le kind `EndSession`, avec un détail qui contient « encaissé », « gagné » et « à rendre », et une ligne par client à qui il reste des combats. Après : `clients` vide, `collected = earned = 0`, `price` gardé.
  - `kamas_groups_thousands` : `kamas(0) == "0 k"`, `kamas(10_000) == "10\u{202F}000 k"`, `kamas(1_234_567) == "1\u{202F}234\u{202F}567 k"`.
  - `journal_is_capped` : après 250 actions, `journal.len() == 200`.

- [ ] **Step 2 : lancer les tests, ils doivent échouer.** Commande : `cd src-tauri && cargo test pl::`. Résultat attendu : erreurs de compilation, parce que les types n'existent pas encore.
- [ ] **Step 3 : implémenter `pl.rs`** selon les interfaces et les règles ci-dessus.
- [ ] **Step 4 : relancer les tests, ils doivent passer.** Commande : `cargo test pl::`. Résultat attendu : tous en PASS. Lancer ensuite `cargo clippy --all-targets -- -W clippy::pedantic -D warnings`, qui ne doit afficher aucun avertissement.
- [ ] **Step 5 : committer** avec le message « PL : modèle et règles de la séance ».

### Task 2 : enregistrement, pl.log, commandes et événement

**Files:**

- Create: `src-tauri/src/pl_store.rs`
- Modify: `src-tauri/src/lib.rs` (`AppState`, `setup`, `invoke_handler`), `src-tauri/src/commands.rs`, `src-tauri/src/crash_log.rs` (`now` en `pub(crate)`), `src-tauri/capabilities/default.json` (fenêtre `pl-pip`, permission `core:window:allow-set-focusable`)

**Interfaces:**

- Consumes : `Session`, `PlAction`, `Entry` (tâche 1).
- Produces :
  - `pl_store::load(path: &Path) -> Session` : fichier absent → `Session::default()`. Fichier illisible → renommé en `pl-session.bad.json`, puis `Session::default()`.
  - `pl_store::save(session: &Session, path: &Path) -> Result<(), String>` : écrit d'abord dans `pl-session.json.tmp`, puis renomme, pour qu'un plantage pendant l'écriture n'abîme pas le fichier.
  - `pl_store::format_entry(entry: &Entry) -> String` : le texte ajouté à `pl.log`, par exemple `"[2026-12-18 14:10:43] Fin de combat — reste :\n    • Tartenpion : 4 combats\n    • Bidule : 0 combat\n"`. Le titre et le détail sont séparés par une espace, et le détail est omis quand il est vide.
  - `pl_store::append_log(entry: &Entry, path: &Path)` : ajoute au fichier sans jamais échouer, comme `crash_log::write`.
  - Dans `AppState` : `pub(crate) pl: Mutex<Session>`, `pub(crate) pl_path: PathBuf` (`app_config_dir/pl-session.json`), `pub(crate) pl_log_path: PathBuf` (`app_log_dir/pl.log`), `pub(crate) pl_input_return: Mutex<Option<isize>>`.
  - `pub(crate) fn pl_apply(app: &AppHandle, action: PlAction) -> Result<Session, String>` dans `lib.rs` : verrouille, applique avec `crash_log::now()`, enregistre, ajoute l'entrée à `pl.log`, relâche le verrou, puis émet `pl-changed` (avec la `Session` en contenu). Pour `SetActive`, affiche ou cache la fenêtre `pl-pip`. Au démarrage, `setup` l'affiche si `active` est vrai, après la création des fenêtres.
  - Commandes : `pl_state() -> Session`, `pl_apply(action: PlAction) -> Result<Session, String>`, `open_pl_log_folder() -> Result<(), String>` (`std::process::Command::new("explorer").arg(format!("/select,{}", path.display()))` ; si `pl.log` n'existe pas encore, ouvre seulement le dossier), `pl_input(begin: bool)` (voir la tâche 6).
- La `Session` envoyée à l'interface contient l'historique d'annulation : c'est accepté, la taille reste petite.

- [ ] **Step 1 : écrire les tests qui échouent** dans `pl_store.rs`, avec un dossier temporaire créé sous `std::env::temp_dir()` :
  - `format_entry_matches_log_format` : on vérifie la chaîne exacte de l'exemple ci-dessus.
  - `format_entry_without_detail` : `"[…] Nouveau client\n    • Tartenpion : 5 combats à 10 000 k (50 000 k)\n"`.
  - `save_then_load_roundtrip` : la séance relue est identique (on compare clients, totaux, `next_lot_id` et `journal.len()`).
  - `corrupt_file_is_set_aside` : on écrit `"{pas du json"`, puis `load`. On attend `Session::default()`, et `pl-session.bad.json` doit exister.
- [ ] **Step 2 : lancer les tests, ils doivent échouer.** Commande : `cargo test pl_store::`. Résultat attendu : FAIL, compilation impossible.
- [ ] **Step 3 : implémenter `pl_store.rs`**, puis brancher `AppState`, `pl_apply`, les commandes et la capacité.
- [ ] **Step 4 : relancer les tests, ils doivent passer.** Commande : `cargo test`. Lancer aussi `cargo clippy`. Tout doit être en PASS, sans avertissement.
- [ ] **Step 5 : committer** avec le message « PL : enregistrement de la séance, pl.log et commandes ».

### Task 3 : raccourci « combat terminé »

**Files:**

- Modify: `src-tauri/src/config.rs`, `src-tauri/src/shortcuts.rs`, `src-tauri/src/lib.rs` (`run_action`), `src/common.ts` (`Shortcuts`)

**Interfaces:**

- Produces :

  - `Shortcuts.pl_fight: String`, avec `#[serde(rename = "plFight")]`, vide par défaut. En TS : `plFight: string`.
  - `Action::PlFight`, ajouté par `build_bindings` en `Mode::All` uniquement, avec le libellé « Combat terminé ».
  - Dans `run_action`, `Action::PlFight` appelle `pl_apply(app, PlAction::Fight)`. Une erreur est notée dans `crash_log`.

- [ ] **Step 1 : écrire les tests qui échouent** dans `shortcuts.rs` :
  - `pl_fight_only_in_all_mode` : avec `pl_fight: "Control+Alt+KeyF"`, on attend 1 binding `Action::PlFight` en `Mode::All` et 0 en `Mode::ToggleOnly`.
  - Dans `config.rs`, `old_config_without_pl_fight_loads` : un JSON sans `plFight` se charge avec `pl_fight == ""`.
- [ ] **Step 2 : lancer les tests, ils doivent échouer.** Commande : `cargo test shortcuts:: config::`. Résultat attendu : FAIL.
- [ ] **Step 3 : implémenter** le champ, l'action et le branchement.
- [ ] **Step 4 : relancer les tests, ils doivent passer.** Commandes : `cargo test` et `npm run check`. Résultat attendu : PASS.
- [ ] **Step 5 : committer** avec le message « PL : raccourci « combat terminé » ».

### Task 4 : bandeaux paramétrables par genre (refactorisation sans changement visible)

**Files:**

- Modify: `src/pip-layout.ts`, `src/pip.ts`, `src/main.ts`, `src/common.ts`
- Create: `src/pip-window.ts`, `src/pip-layout.test.ts`

**Interfaces:**

- Produces :

  - `export type PipKind = "team" | "pl";`
  - `export function pipPrefKey(kind: PipKind, name: "orientation" | "position" | `lines-${Orientation}`): string`, dans `pip-layout.ts`. Pour `team`, elle rend les clés actuelles inchangées (`pip-orientation`, `pip-position`, `pip-lines-vertical`…), pour garder les réglages des utilisateurs. Pour `pl`, elle préfixe par `pl-` (`pl-pip-orientation`…).
  - `readOrientation(kind)`, `writeOrientation(kind, o)`, `readLines(kind, o)`, `saveLines(kind, o, n)`, `isPipPref(kind, key)` : le paramètre `kind` est ajouté en premier.
  - `placePip(kind)` dans `common.ts` : la position par défaut de `pl` est sous celle du bandeau des comptes (coin en haut à droite, décalé de 60 px vers le bas).
  - `pip-window.ts` : `export function managePipWindow(kind: PipKind, parts: PipParts, onLayout: () => void): { layout(): void; applyPrefs(): Promise<void>; toggleOrientation(): Promise<void>; resetLines(): Promise<void> }`. On y déplace tel quel le code de `pip.ts` qui gère la taille : `ownSizes`, `isOwnResize`, `fitToContent`, `onWindowResized`, l'écoute de `storage`, le `ResizeObserver` et la taille minimale. `pip.ts` l'appelle avec `"team"`.

- [ ] **Step 1 : écrire le test qui échoue**, `src/pip-layout.test.ts` :
  - `team keys are unchanged` : `pipPrefKey("team", "orientation") === "pip-orientation"`, `pipPrefKey("team", "lines-vertical") === "pip-lines-vertical"`, `pipPrefKey("team", "position") === "pip-position"`.
  - `pl keys are separate` : `pipPrefKey("pl", "orientation") === "pl-pip-orientation"`.
  - `isPipPref("pl", "pip-orientation") === false` et `isPipPref("pl", null) === true`.
- [ ] **Step 2 : lancer le test, il doit échouer.** Commande : `npm test`. Résultat attendu : FAIL, `pipPrefKey` n'est pas exporté.
- [ ] **Step 3 : implémenter la refactorisation.** `pip.ts` et l'aperçu de `main.ts` passent `"team"` partout.
- [ ] **Step 4 : vérifier.** Commandes : `npm test` et `npm run check`, qui doivent passer. Puis `npm run tauri dev` : le bandeau des comptes s'étire, tourne et se recolle comme avant, et garde sa position et ses lignes d'avant.
- [ ] **Step 5 : committer** avec le message « Bandeau : disposition et taille paramétrables par genre de bandeau ».

### Task 5 : onglet « PL »

**Files:**

- Create: `src/pl.ts` (types et formatage partagés), `src/pl.test.ts`, `src/pl-tab.ts`
- Modify: `index.html` (bouton d'onglet entre Bandeau et Apparence, panneau `tab-pl`), `src/main.ts` (`Tab` devient `"team" | "pip" | "pl" | "look"` ; appel de `startPlTab()`), `src/styles.css`

**Interfaces:**

- Consumes : les commandes `pl_state`, `pl_apply`, `open_pl_log_folder` et l'événement `pl-changed` (tâche 2), le raccourci `plFight` (tâche 3).
- Produces, dans `src/pl.ts` :
  - les types TS qui reflètent la `Session` en camelCase : `PlSession`, `PlClient`, `PlLot`, `PlEntry`, `PlEntryKind`, `PlAction` (union discriminée par `type`, mêmes noms que Rust) ;
  - `kamas(n: number): string` et `combats(n: number): string`, identiques à Rust ;
  - `remaining(c)`, `owed(c)`, `unitPrice(s, c)` ;
  - `applyPl(action: PlAction): Promise<PlSession>`, qui enveloppe `invoke("pl_apply", { action })` ;
  - `renderEntry(e: PlEntry, showTime: boolean): HTMLElement`, avec la classe `entry kind-<kind>`, un `<time>` qui montre la partie `HH:MM:SS`, le titre dans `.title` et une `.sub` par ligne.
  - `pl-tab.ts` : `export function startPlTab(context: ShortcutFieldContext): Promise<void>`.
- Contenu et comportement : la maquette validée et la spec, partie « Onglet PL ». Couleurs des titres : variables CSS `--kind-newClient`, etc., avec une version claire et une version sombre (`[data-theme="dark"]`). Valeurs claires : `#2e7d32 #1565c0 #c25e00 #6b655c #7a4fc4 #7a4fc4 #8a6a00 #b3261e #00796b`. Valeurs sombres : `#7fcf83 #7ab4f0 #f0a050 #b0a898 #b99af0 #b99af0 #e6c45a #f2867d #5fd0c0`, dans l'ordre de `EntryKind`. Le journal fait `height: calc(6 * 1.45em + 8px)` avec `overflow-y: auto` et défile jusqu'en bas à chaque nouvelle entrée. La préférence « Afficher l'heure » est stockée sous la clé `pl-show-time`, cochée par défaut.
- Champ de prix global : une valeur vide, non numérique ou négative est ignorée, et le champ reprend la valeur actuelle. Prix d'un client : un champ vide envoie `SetClientPrice { price: null }`. Le ✕ demande une confirmation avec `confirm()` s'il reste des combats. Le raccourci utilise `shortcutField` comme les autres (clé `plFight`).

- [ ] **Step 1 : écrire les tests qui échouent**, `src/pl.test.ts` :
  - `kamas` : `kamas(0) === "0 k"`, `kamas(10000) === "10\u202f000 k"`, `kamas(1234567) === "1\u202f234\u202f567 k"`.
  - `combats` : `combats(0) === "0 combat"`, `combats(1) === "1 combat"`, `combats(2) === "2 combats"`.
  - `owed` : avec les lots `[{count:4, price:10000}, {count:5, price:12000}]`, on attend `100000`.
  - `unitPrice` : `customPrice: null` donne le prix de la séance, `customPrice: 8000` donne 8000.
- [ ] **Step 2 : lancer les tests, ils doivent échouer.** Commande : `npm test`. Résultat attendu : FAIL, le module est introuvable.
- [ ] **Step 3 : implémenter** `pl.ts`, `pl-tab.ts`, le HTML et le CSS.
- [ ] **Step 4 : vérifier.** Commandes : `npm test` et `npm run check`, qui doivent passer. Puis `npm run tauri dev` et un essai complet : ajouter des clients, +1, +5, −, ✕, combat terminé, annuler, changer les prix, fin de session, « Afficher l'heure », clic sur pl.log (l'Explorateur s'ouvre avec le fichier sélectionné). Redémarrer : la séance est toujours là. Contrôler `pl.log` à la main.
- [ ] **Step 5 : committer** avec le message « PL : onglet de gestion des séances ».

### Task 6 : bandeau PL

**Files:**

- Create: `pl-pip.html`, `src/pl-pip.ts`
- Modify: `src-tauri/tauri.conf.json` (fenêtre `pl-pip`, mêmes options que `pip` avec `"url": "pl-pip.html"`), `vite.config.ts` (entrée `plPip: "pl-pip.html"`), `src-tauri/src/commands.rs` (`pl_input`), `src/common.ts` (`plPipWindow()`, `restoreMain({ hidePip })`), `src/pl.ts` (`renderClientCell`), `src/styles.css`

**Interfaces:**

- Consumes : `managePipWindow("pl", …)` et `placePip("pl")` (tâche 4), `PlSession`, `applyPl`, `kamas` (tâche 5), `pl-changed` (tâche 2).
- Produces :
  - `renderClientCell(c: PlClient, interactive: boolean): HTMLElement`, dans `pl.ts` : nom, reste, +1, +5, ✕. La classe `done` est posée quand il ne reste rien. L'aperçu de la tâche 7 l'utilise avec `interactive = false`.
  - La commande `pl_input(begin: bool)`. Avec `begin = true` : elle retient `game_windows::foreground()` dans `pl_input_return`, puis appelle `set_focusable(true)` et `set_focus()` sur `pl-pip`. Avec `begin = false` : elle appelle `set_focusable(false)`, puis `game_windows::activate` sur la fenêtre retenue, si elle existe.
  - `restoreMain` reçoit une option `hidePip` (vrai par défaut, ce qui garde le comportement actuel). Le ⤢ du bandeau PL l'appelle avec `false` : le bandeau PL reste affiché.
- Structure : `PipParts` avec `characters` = la grille des clients et `tools` = ⚔✓, ↶, « + client », ⇆/⇅, ⤢ et l'étiquette « gagné X k ». « + client » remplace le contenu de `tools` par un champ nom, un nombre (5 par défaut) et ↵. Entrée valide, Échap annule, et un `blur` du champ annule aussi : tous ces cas appellent `pl_input(false)`.
- ✕ avec des combats restants : premier clic → la cellule affiche « ✕ ? » et passe en classe `confirming` pour 3 s. Un second clic retire le client. Un clic ailleurs ou la fin du délai annule.
- `pl-pip` suit le thème (`applyTheme()` et l'événement `storage`, comme `pip.ts`).

- [ ] **Step 1 : écrire le test qui échoue**, dans `src/pl.test.ts` : `renderClientCell` avec un client à 0 combat a la classe `done` et 3 boutons (+1, +5, ✕). Avec `interactive = false`, aucun bouton n'est focusable (`tabIndex === -1`). Ajouter `// @vitest-environment happy-dom` en tête de fichier, et `happy-dom` en devDependency, seulement si le DOM n'est pas déjà disponible dans les tests.
- [ ] **Step 2 : lancer le test, il doit échouer.** Commande : `npm test`. Résultat attendu : FAIL.
- [ ] **Step 3 : implémenter** la fenêtre, la page, le script, la commande et `restoreMain`.
- [ ] **Step 4 : vérifier.** Commandes : `npm test`, `npm run check`, `npm run build` (qui doit produire `pl-pip.html` dans `dist`) et `cargo test`. Puis `npm run tauri dev` : cocher « PL actif » affiche le bandeau PL en même temps que celui des comptes. ⚔✓, ↶, +1, +5 et ✕ (double clic de confirmation) fonctionnent, avec Dofus ou le Bloc-notes au premier plan, sans lui voler le focus. Pour « + client » : taper un nom puis Entrée, et vérifier que le focus revient à la fenêtre d'avant ; même chose avec Échap et avec un clic ailleurs. L'étirement, ⇆/⇅ et le double-clic sur ⠿ fonctionnent. Le thème suit l'onglet Apparence. Décocher cache le bandeau, et il revient au redémarrage si la case était cochée.
- [ ] **Step 5 : committer** avec le message « PL : bandeau PL ».

### Task 7 : onglet « Bandeau » pour les deux bandeaux, et README

**Files:**

- Modify: `index.html` (sélecteur « Comptes | PL » en tête de `tab-pip`, paragraphe de rappel pour le PL), `src/main.ts` (l'aperçu et les réglages utilisent un `pickedPip: PipKind`, avec la préférence `pip-settings-kind`), `src/styles.css`, `README.md`

**Interfaces:**

- Consumes : `PipKind` et les fonctions de préférences paramétrées (tâche 4), `renderClientCell` (tâche 6), `PlSession` (via `pl_state` et `pl-changed`).
- Comportement : en mode PL, l'aperçu affiche les clients réels de la séance, ou une cellule « Aucun client » quand il n'y en a pas. L'orientation, la répartition, « Tailles par défaut » et l'étirement s'appliquent aux clés `pl-pip-…`. La section Affichage est remplacée par le texte : « Le bandeau PL s'affiche quand la case « PL actif » de l'onglet PL est cochée. »
- README : ajouter à la liste des fonctionnalités l'onglet PL, le bandeau PL et le raccourci. Dans « Configuration », ajouter `pl-session.json` (dans le même dossier que `config.json`), `pl.log` (à côté de `crash.log`) et la clé `plFight`. Dans la liste des onglets, passer à quatre onglets.

- [ ] **Step 1 : vérifier que la refactorisation de la tâche 4 couvre ce qu'il faut.** Pas de nouveau test automatique : c'est du DOM mesuré, comme l'aperçu actuel, qui n'en a pas. Relire `pip-layout.test.ts` et y ajouter un cas si une nouvelle clé de préférence apparaît (`pip-settings-kind` n'est pas une préférence de bandeau : `isPipPref` doit rendre `false` pour elle).
- [ ] **Step 2 : lancer les tests.** Commande : `npm test`. Résultat attendu : PASS.
- [ ] **Step 3 : implémenter** le sélecteur, l'aperçu paramétré et le README.
- [ ] **Step 4 : vérifier.** Commande : `npm run check`, qui doit passer. Puis `npm run tauri dev` : passer de Comptes à PL change l'aperçu et les réglages. Étirer l'aperçu PL modifie le vrai bandeau PL en direct, et l'inverse aussi. Les réglages du bandeau des comptes ne bougent pas.
- [ ] **Step 5 : committer** avec le message « Bandeau : réglages du bandeau PL dans l'onglet Bandeau ».
