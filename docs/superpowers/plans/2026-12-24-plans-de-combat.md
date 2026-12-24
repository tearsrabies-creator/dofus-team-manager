# Plans de combat — plan de réalisation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Écrire des plans de combat (ordre de jeu, actions par tour et par personnage), puis les suivre en combat dans un bandeau qui avance tout seul, et les partager par un code ou un fichier.

**Architecture:** Comme pour le PL, Rust est propriétaire des données : des modules purs et testés (plans, suivi des tours, notes, partage), une commande unique `combat_apply`, et l'événement `combat-changed` qui prévient toutes les fenêtres. Le suivi s'appuie sur la surveillance du premier plan qui existe déjà (`foreground.rs`). L'onglet « Combats » et le bandeau `combat-pip` ne font qu'afficher l'état reçu et envoyer des actions.

**Tech Stack:** Tauri 2, Rust 1.94.1 (serde, crate `windows` ; nouveaux : `flate2`, `base64`, `tauri-plugin-dialog`), TypeScript sans framework, Vite, Vitest + happy-dom.

**Spec:** `docs/superpowers/specs/2026-12-21-plans-de-combat-design.md`. La maquette à côté est antérieure aux derniers retours : en cas d'écart, la spec l'emporte.

## Global Constraints

- Aucune lecture du jeu, de sa mémoire ni du réseau, aucune touche envoyée au jeu. DTM se fie seulement au changement de fenêtre au premier plan.
- Le bandeau combat ne vole **jamais** le focus : fenêtre `focusable: false`, aucun appel à `set_focus`.
- Tout texte de plan est affiché avec `textContent` ou `value`, jamais `innerHTML`.
- Texte visible en français avec les accents ; commentaires pédagogiques en français, comme le code existant.
- CSP de production `style-src 'self'` : pas d'attribut `style=` dans le HTML. `element.style.x = …` par script reste permis.
- Rien ne tourne en boucle. Quand aucun combat n'est en cours, un changement de premier plan ne coûte rien de plus.
- Limites : `MAX_TURNS = 100`, `MAX_ROLES = 16`, `MAX_CODE_BYTES = 65_536` (texte importé), `MAX_JSON_BYTES = 1_048_576` (une fois décompressé).
- Orange = à moi, bleu = coéquipier. Un rôle s'affiche symbole de classe + nom ; sans nom, le nom de sa classe tel que DTM l'écrit déjà (« Crâ »), numéroté s'il y a plusieurs rôles de cette classe (« Crâ 1 », « Crâ 2 »).
- Avant chaque commit : `npm run check`, `npm test`, et dans `src-tauri` : `cargo fmt --check`, `cargo clippy --all-targets -- -W clippy::pedantic -D warnings`, `cargo test`.
- Messages de commit en français, terminés par `Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>`.

## Décisions prises dans ce plan

La spec les laisse ouvertes ; elles peuvent être revues à la relecture.

1. **▶ oublie le dernier rôle détecté, ◀ le garde.** Après ▶, le tour affiché est tenu pour juste : le prochain focus ne le fait pas avancer une seconde fois.
2. **Cocher « Combat en cours » démarre toujours un nouveau combat** (tour 1, coches vides). Un combat laissé actif survit à une fermeture de DTM. Changer de plan pendant un combat le recommence aussi.
3. **Deux lignes de la même classe au même tour** : si la classe est créée par cet import, la seconde ligne crée un second rôle (les deux Cra de ses notes). Si elle était déjà dans le plan, les lignes en trop vont au dernier rôle de cette classe.
4. **DTM retient la classe de chaque personnage** (`config.classes`), pour proposer les noms de la bonne classe même quand le personnage n'est pas connecté.
5. **Les raccourcis « Tour précédent / suivant »** se règlent dans l'onglet Combats, comme « combat terminé » dans l'onglet PL.
6. **Les noms de personnages sont optionnels** (demande du 2026-12-24). Un rôle sans nom est à moi si un de mes personnages **connectés** a cette classe ; DTM affiche alors son nom. Avec deux rôles sans nom de la même classe, le premier est pris ; « C'est moi » corrige.
7. **Contenu provisoire** : l'utilisateur donnera ses vrais plans plus tard. Tests et essais utilisent des actions bidon (« A », « B », « faire cuire des crêpes »).
8. **« Fonctions affichées »** (demande du 2026-12-24) : une seule application, dont les parties PL et Combats se décochent. Ce sont des parties intégrées, pas des plugins externes : charger du code tiers obligerait à lui faire confiance et à figer une interface.

## Review Focus

1. **Numéro de tour absurde dans des notes ou un code** (« Cra T99999999 ») : la ligne est signalée illisible, ou le code refusé, sans réserver de mémoire. Tâches 3 et 4.
2. **Code recopié de Discord** avec retours à la ligne, espaces ou accents graves autour : il est accepté. Un petit code qui se décompresse en contenu énorme est refusé. Tâche 4.
3. **Le combat avance pendant qu'on tape dans la grille** : la case en cours de saisie garde son texte et son curseur. Tâche 7.
4. **DTM rend lui-même le focus à Dofus** (raccourci, clic sur un pseudo, fin de saisie d'un client PL) : le tour ne bouge pas. Tâche 6.
5. **Plan modifié pendant le combat** (rôle déplacé ou supprimé, plan supprimé) : pas de plantage, le suivi repart de l'état restant. Tâches 2 et 5.

## Fichiers

| Fichier                                                            | Rôle                                                                     |
| ------------------------------------------------------------------ | ------------------------------------------------------------------------ |
| `src-tauri/src/classes.rs` (créé)                                  | Les 19 classes : clé, nom affiché, abréviations                          |
| `src-tauri/src/combat.rs` (créé)                                   | Plans, rôles, tours et leurs modifications (pur)                         |
| `src-tauri/src/combat_turns.rs` (créé)                             | Combat en cours et règle de suivi des tours (pur)                        |
| `src-tauri/src/combat_notes.rs` (créé)                             | Lecture des notes collées (pur)                                          |
| `src-tauri/src/combat_share.rs` (créé)                             | Code et fichier de partage (pur)                                         |
| `src-tauri/src/combat_app.rs` (créé)                               | Actions, état envoyé à l'interface, événement, lien avec le premier plan |
| `src-tauri/src/json_store.rs` (créé)                               | Lecture / écriture sûre d'un JSON, extraite de `pl_store.rs`             |
| `src/combat.ts`, `src/combat-grid.ts`, `src/combat-tab.ts` (créés) | Types et calculs partagés, grille, onglet                                |
| `combat-pip.html`, `src/combat-pip.ts` (créés)                     | Bandeau combat                                                           |
| `src/pip-window.ts`                                                | On en extrait la partie « la fenêtre colle à son contenu »               |

---

### Task 1 : classes et modèle des plans (Rust, pur)

**Files:**

- Create: `src-tauri/src/classes.rs`, `src-tauri/src/combat.rs`
- Modify: `src-tauri/src/lib.rs` (`mod`, liste des modules en en-tête)

**Interfaces:**

- Produces, dans `classes.rs` :
  - `pub fn fold(text: &str) -> String` : minuscules, accents français retirés (y compris les accents combinants U+0300–U+036F), tout ce qui n'est pas `a-z0-9` supprimé.
  - `pub fn find(text: &str) -> Option<&'static str>` : la clé de classe (noms de fichiers de `public/classes/`) depuis un nom français, anglais (mêmes correspondances que `src/classes.ts`) ou une abréviation. Abréviations : `elio`, `enu`, `hupper`, `huppe`, `panda`, `sadi`, `osa`, `eca`, `eni`, `steam`, `roub`, `ougi`, `forge`, `sacri`, `xel`, `zob`.
  - `pub fn label(key: &str) -> &'static str` : « Crâ », « Xélor »…, les mêmes noms que `src/classes.ts`.
- Produces, dans `combat.rs` (`Serialize, Deserialize, Debug, Clone, PartialEq`, JSON en camelCase) :
  - `pub struct Role { pub id: u64, pub class: String, pub name: String, pub linked: Option<String> }` : `name` vide = sans nom ; `linked` = lien manuel, local.
  - `pub struct Turn { pub actions: BTreeMap<u64, Vec<String>>, pub everyone: Vec<String> }` (clé : id du rôle ; `Default`)
  - `pub struct Plan { pub id: u64, pub name: String, pub roles: Vec<Role>, pub turns: Vec<Turn> }` : `turns[0]` est le tour 1, l'ordre de `roles` est l'ordre de jeu.
  - `pub struct Book { pub plans: Vec<Plan>, pub next_id: u64 }`, `next_id` = 1 par défaut. Les id de plans et de rôles viennent tous de `next_id` : un id de rôle est unique dans tout le livre.
  - `impl Role { pub fn owner(&self) -> Option<&str> }` : `linked`, sinon `name` s'il n'est pas vide.
  - `impl Plan { pub fn position(&self, role: u64) -> Option<usize>; pub fn role_of(&self, character: &str) -> Option<u64> }` : `role_of` compare `owner()` après `trim`, sans tenir compte de la casse, et rend le premier rôle trouvé.
  - `pub struct Character { pub name: String, pub class: Option<String>, pub connected: bool }` et `Plan::assign(&self, team: &[Character]) -> BTreeMap<u64, String>` (rôle → mon personnage). D'abord les rôles dont `owner()` est un de mes personnages, connecté ou non. Ensuite, chaque personnage **connecté** encore libre prend le premier rôle de sa classe sans nom ni lien. Un personnage ne tient qu'un rôle.
  - `impl Book` : `plan(&self, id) -> Option<&Plan>`, `create(&mut self, name: &str) -> u64`, `rename(id, name: &str) -> Result<(), String>`, `duplicate(id) -> Result<u64, String>`, `delete(id) -> Result<(), String>`, `add_role(plan, class: &str) -> Result<u64, String>`, `remove_role(role) -> Result<(), String>`, `move_role(role, to: usize) -> Result<(), String>`, `rename_role(role, name: &str) -> Result<(), String>`, `link_role(role, character: Option<String>) -> Result<(), String>`, `set_actions(plan, turn: u32, role: Option<u64>, lines: Vec<String>) -> Result<(), String>` (`None` = consignes pour tous), `add_turn(plan) -> Result<(), String>`, `unique_name(&self, wanted: &str) -> String`.

Règles :

- Nom de plan : `trim`, vide refusé en renommage ; `create("")` donne « Nouveau plan ». Un nom déjà pris devient « Nom (2) », « Nom (3) »…
- `duplicate` donne de nouveaux id aux rôles et reporte leurs actions dessus.
- `set_actions` retire les lignes vides, crée les tours manquants jusqu'à `turn`, et refuse `turn == 0` ou `turn > MAX_TURNS`. Une case vidée disparaît du `BTreeMap`. Les tours vides en fin de plan sont gardés (« + Tour » en ajoute exprès).

- [ ] **Step 1 : écrire les tests qui échouent.**
  - `classes` : `find("Élio") == Some("eliotrope")`, `find("HUPPER") == Some("huppermage")`, `find("crâ") == Some("cra")`, `find("Rogue") == Some("roublard")`, `find("Dard") == None` ; chaque clé a un fichier `../public/classes/<clé>.png`.
  - `role_of_ignores_case_and_spaces` : un rôle nommé « MonSram » est trouvé par `" monsram "`.
  - `link_wins_over_name` : rôle `name: "Ami"`, `linked: Some("MonCra")` → `role_of("MonCra")` trouvé, `role_of("Ami") == None`.
  - `unnamed_role_goes_to_my_connected_character` ; `offline_character_does_not_claim_an_unnamed_role` ; `named_role_is_mine_even_offline`.
  - `one_character_takes_one_role` : deux Cra sans nom, un seul Cra à moi → le premier rôle ; relié au second → le second seulement.
  - `role_named_after_a_friend_is_not_mine`, même avec un personnage connecté de cette classe.
  - `names_are_made_unique` : deux `create("Zuhul")` → « Zuhul », « Zuhul (2) ».
  - `duplicate_keeps_actions_under_new_ids` : aucun id de rôle commun, mêmes actions par position.
  - `moving_a_role_keeps_its_actions` ; `removing_a_role_removes_its_actions_everywhere`.
  - `set_actions_creates_missing_turns` : tour 7 sur un plan vide → `turns.len() == 7`, tours 1 à 6 vides.
  - `set_actions_refuses_bad_turns` : 0 et 101 rendent `Err`, `turns.len()` inchangé.
- [ ] **Step 2 : lancer**, dans `src-tauri`, `cargo test classes::` puis `cargo test combat::`. Attendu : échec de compilation.
- [ ] **Step 3 : implémenter** `classes.rs` et `combat.rs`.
- [ ] **Step 4 : relancer** les tests et clippy. Attendu : PASS, aucun avertissement (hors `dead_code`, à lever par `#[allow(dead_code)]` sur le `mod`, retiré à la tâche 5).
- [ ] **Step 5 : committer** « Combats : classes et modèle des plans ».

### Task 2 : suivi des tours (Rust, pur)

**Files:**

- Create: `src-tauri/src/combat_turns.rs`
- Modify: `src-tauri/src/lib.rs`

**Interfaces:**

- Consumes : `Plan`, `Plan::position` (tâche 1).
- Produces (camelCase, `#[serde(default)]`) :
  - `pub struct Check { pub turn: u32, pub role: u64, pub index: usize }`
  - `pub struct Fight { pub active: bool, pub plan: Option<u64>, pub turn: u32, pub current: Option<u64>, pub last: Option<u64>, pub other_window: bool, pub outsider: Option<String>, pub checks: Vec<Check>, pub auto: bool }`. `Default` : `turn = 1`, `auto = true`. `plan` est le plan choisi dans l'onglet, même hors combat. `outsider` : le personnage au premier plan quand il n'a pas de rôle.
  - `impl Fight { pub fn restart(&mut self); pub fn next_turn(&mut self); pub fn previous_turn(&mut self); pub fn focus(&mut self, plan: &Plan, role: Option<u64>, character: Option<&str>); pub fn toggle_check(&mut self, check: Check); pub fn clear_checks(&mut self, turn: u32, role: u64); pub fn repair(&mut self, book: &Book) }`

`focus` est appelée à chaque passage d'une **fenêtre Dofus** au premier plan. L'algorithme :

```rust
let Some(role) = role else {
    // Une autre fenêtre Dofus, sans rôle dans ce plan : le tour ne bouge pas.
    self.other_window = true;
    self.outsider = character.map(str::to_string);
    return;
};
self.outsider = None;
let position = plan.position(role);
let last = self.last.and_then(|id| plan.position(id)); // None aussi si le rôle a été supprimé
if self.auto {
    let new_turn = match (position, last) {
        (Some(p), Some(l)) => p < l || (p == l && self.other_window),
        _ => false, // premier focus du combat, ou juste après ▶
    };
    if new_turn { self.turn = self.turn.saturating_add(1); }
}
self.current = Some(role);
self.last = Some(role);
self.other_window = false;
```

- `restart` : tour 1, `current`, `last`, `outsider` à `None`, `other_window` faux, coches vidées ; garde `active`, `plan`, `auto`.
- `next_turn` : tour + 1 et `last = None`. `previous_turn` : tour − 1, jamais sous 1, `last` gardé.
- `repair` : si `plan` n'est plus dans le livre, choisit le premier plan (ou `None`), appelle `restart` et passe `active` à faux. Si `current` ou `last` n'est plus dans le plan, il devient `None`, et ses coches sont retirées.

- [ ] **Step 1 : écrire les tests qui échouent**, avec un plan de quatre rôles A, B, C, D où A, B et D sont à moi :
  - `first_focus_is_turn_one` : focus D → tour 1.
  - `cycle_advances_when_order_wraps` : A, B, D, A → tours 1, 1, 1, 2.
  - `dead_character_does_not_matter` : A, B, D, B → tour 2.
  - `same_role_after_discord_stays` : A, A → tour 1.
  - `same_role_after_other_dofus_window_advances` : A, fenêtre sans rôle, A → tour 2.
  - `outsider_is_reported_without_moving` : fenêtre « Mule » sans rôle → `outsider == Some("Mule")`, tour et `current` inchangés ; un focus sur A l'efface.
  - `next_turn_is_not_counted_twice` : A, D, ▶ (tour 2), B → tour 2 ; puis A → tour 3.
  - `previous_turn_repairs_a_wrong_window` : A, B, D, A (visite, tour 2), D (tour 2), ◀ (tour 1), A → tour 2.
  - `previous_turn_stops_at_one`.
  - `manual_mode_follows_without_counting` : `auto = false`, A, D, A → tour 1, `current` = A.
  - `role_removed_during_fight` : `last = D`, D supprimé, `repair`, focus A → pas de panique, tour inchangé.
  - `role_moved_during_fight` : la position est relue dans le plan à chaque focus.
  - `plan_deleted_ends_the_fight` : `repair` → `active == false`, `turn == 1`.
  - `restart_clears_checks`.
- [ ] **Step 2 : lancer** `cargo test combat_turns::`. Attendu : échec de compilation.
- [ ] **Step 3 : implémenter.**
- [ ] **Step 4 : relancer** les tests et clippy. Attendu : PASS.
- [ ] **Step 5 : committer** « Combats : suivi des tours ».

### Task 3 : lecture des notes collées (Rust, pur)

**Files:**

- Create: `src-tauri/src/combat_notes.rs`
- Modify: `src-tauri/src/lib.rs`

**Interfaces:**

- Consumes : `Book`, `Plan`, `classes::{find, fold}` (tâche 1).
- Produces : `pub fn import(book: &mut Book, plan: u64, text: &str) -> Result<Vec<String>, String>`. Ajoute les notes au plan et rend les lignes illisibles, telles qu'elles ont été écrites. `Err` seulement si le plan est inconnu.

Lecture d'une ligne, dans l'ordre :

1. Ligne vide : ignorée sans rien signaler.
2. Retirer une puce (`-`, `•`, `*`) ou un numéro (`1.`, `10)`) en tête.
3. Chercher le premier mot de la forme `T` ou `t` + chiffres, suivi d'une espace, de `:` ou de la fin. Ce qui précède est la cible, ce qui suit (`:` facultatif retiré) est le texte.
4. Cible vide ou « Tous » : consigne pour tous. Sinon, dans l'ordre : nom d'un personnage du plan (`role_of`), classe suivie d'un numéro (« Cra 2 » = deuxième Cra), classe.
5. Texte coupé sur `;` seulement ; morceaux nettoyés, vides retirés.
6. Illisible : pas de tour, tour 0 ou > `MAX_TURNS`, cible inconnue, texte vide, ou rôle à créer alors que le plan en a déjà `MAX_ROLES`.

Rôles : une classe absente du plan est créée à la fin. La k-ième ligne d'une classe pour un tour donné va au k-ième rôle de cette classe. S'il manque : on crée le rôle si la classe était absente **avant** cet import, sinon on prend le dernier. Les actions s'ajoutent aux cases existantes.

- [ ] **Step 1 : écrire les tests qui échouent.**

  - `notes_import_without_a_loss`, sur un plan vide, avec :

    ```text
    1. Elio T1 : A, puis B
    2. Zobal T1 : A + B, double C + D
    3. Enu T1 : faire cuire des crêpes
    4. Sram T1 : A sur les 2 mobs ; B (nécessaire ?) ; C
    5. Cra T1 D + E
    6. Hupper T1 : E (à revoir ?)
    7. Cra T1 : un peu de A (2 fois), B
    8. Enu T2 : retourner les crêpes ?
    9. T7 Manger les crêpes
    10. Tous T8 : faire la vaisselle (les 2 plus lents)
    ```

    Attendu : aucune ligne illisible ; classes dans l'ordre `eliotrope, zobal, enutrof, sram, cra, huppermage, cra` ; 3 actions pour le Sram au tour 1 ; 1 action pour chaque Cra ; `turns.len() == 8` ; `turns[6].everyone == ["Manger les crêpes"]`.

    Mêmes formes que les notes de l'utilisateur, contenu bidon.

  - `existing_class_takes_extra_lines` : plan avec un seul Cra, deux lignes « Cra T1 » → un seul rôle, 2 actions.
  - `character_name_is_accepted` : rôle Sram nommé « MonSram », ligne « monsram T2 Brume ».
  - `numbered_class_targets_the_nth_role` : « Cra 2 T1 x » va au second Cra.
  - `import_adds_to_existing_cells`.
  - `unreadable_lines_are_returned` : `["Bonjour", "Dragon T1 : feu", "Cra T0 x", "Cra T99999999 x", "Cra T99999999999999999999 x", "Cra T1 :"]` sont toutes rendues, et `turns` reste vide.
  - `windows_line_endings` : `"Cra T1 x\r\nSram T1 y"` → deux actions sans `\r`.

- [ ] **Step 2 : lancer** `cargo test combat_notes::`. Attendu : échec de compilation.
- [ ] **Step 3 : implémenter**, sans expressions régulières (pas de nouvelle dépendance).
- [ ] **Step 4 : relancer** les tests et clippy. Attendu : PASS.
- [ ] **Step 5 : committer** « Combats : lecture des notes collées ».

### Task 4 : code et fichier de partage (Rust, pur)

**Files:**

- Create: `src-tauri/src/combat_share.rs`
- Modify: `src-tauri/Cargo.toml` (`flate2 = "1"`, `base64 = "0.23"`, déjà présents dans `Cargo.lock` par d'autres dépendances), `src-tauri/src/lib.rs`

**Interfaces:**

- Consumes : `Book`, `Plan` (tâche 1).
- Produces :
  - `pub struct SharedRole { pub class: String, pub name: String }`, `pub struct SharedTurn { pub actions: Vec<Vec<String>>, pub everyone: Vec<String> }` (une liste par rôle, dans l'ordre), `pub struct SharedPlan { pub v: u32, pub name: String, pub roles: Vec<SharedRole>, pub turns: Vec<SharedTurn> }`, avec `v = 1`.
  - `pub fn from_plan(plan: &Plan) -> SharedPlan` : ni id ni `linked`.
  - `pub fn to_code(plan: &Plan) -> Result<String, String>` : `DTM-PLAN1:` + JSON compact compressé (deflate) + base64 URL sans remplissage.
  - `pub fn to_file(plan: &Plan) -> Result<String, String>` : le même contenu en JSON indenté.
  - `pub fn read(text: &str) -> Result<SharedPlan, String>` : accepte un code ou le contenu d'un fichier.
  - `pub fn add_to(book: &mut Book, shared: SharedPlan) -> u64` : toujours un nouveau plan, au nom rendu unique.

`read` : refuse au-delà de `MAX_CODE_BYTES`. Si le texte, une fois retirés espaces, retours à la ligne et accents graves, commence par `DTM-PLAN`, c'est un code ; sinon du JSON. La décompression s'arrête à `MAX_JSON_BYTES` (`Read::take`). Puis vérifie `v`, le nombre de rôles et de tours, des classes connues, et autant de listes d'actions que de rôles.

Messages exacts : « Ce code vient d'une version plus récente de Dofus Team Manager. » (version inconnue), « Ce plan est trop gros. », « Ce code est abîmé ou incomplet. » (tout le reste).

- [ ] **Step 1 : écrire les tests qui échouent.**
  - `code_roundtrip` et `file_roundtrip` : nom, classes, noms de personnages, ordre, actions et consignes identiques, avec accents et « ; ».
  - `manual_links_are_not_shared` : le nom du lien n'apparaît pas dans `to_file`.
  - `pasted_code_with_line_breaks_is_read` : code coupé par `\n` tous les 80 caractères et entouré de ` ``` `.
  - `newer_version_is_refused` : `DTM-PLAN2:abc` et un fichier `{"v":2,…}` donnent le premier message.
  - `damaged_code_is_refused` : dernier tiers retiré, base64 invalide, texte quelconque, texte vide.
  - `huge_input_is_refused` : texte de 65 537 octets ; code valide de moins de 64 Kio qui se décompresse en 2 Mio.
  - `too_many_turns_or_roles_is_refused` : 101 tours, 17 rôles.
  - `import_never_overwrites` : importer deux fois « Zuhul » donne « Zuhul » et « Zuhul (2) ».
- [ ] **Step 2 : lancer** `cargo test combat_share::`. Attendu : échec de compilation.
- [ ] **Step 3 : implémenter.**
- [ ] **Step 4 : relancer** les tests et clippy. Attendu : PASS.
- [ ] **Step 5 : committer** « Combats : code et fichier de partage ».

### Task 5 : actions, enregistrement et commandes

**Files:**

- Create: `src-tauri/src/json_store.rs`, `src-tauri/src/combat_app.rs`
- Modify: `src-tauri/src/pl_store.rs`, `src-tauri/src/config.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/commands.rs`, `src-tauri/Cargo.toml` (`tauri-plugin-dialog = "2"`), `src/common.ts` (`Config.classes`)

**Interfaces:**

- Consumes : tout ce que produisent les tâches 1 à 4.
- Produces :
  - `json_store::load<T: DeserializeOwned + Default>(path: &Path) -> T` et `json_store::save<T: Serialize>(value: &T, path: &Path) -> Result<(), String>` : le code actuel de `pl_store::load` / `save`, avec le fichier abîmé renommé `<nom>.bad.json`. `pl_store` les appelle ; ses tests ne changent pas.
  - `Config.classes: BTreeMap<String, String>` (personnage → clé de classe) et `Config::learn_class(&mut self, character: &str, class_name: &str) -> bool`, appelée par `collect_game_windows` avec `classes::find`. En TS : `classes: Record<string, string>`.
  - `combat_app.rs` :
    - `pub struct Combat { pub book: Book, pub fight: Fight }`
    - `pub enum CombatAction`, `#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]` (sans `rename_all_fields`, `plan_id` ne serait pas lu depuis `planId`) : `CreatePlan { name: String }`, `CreateFromNotes { name: String, text: String }`, `SelectPlan { plan_id: u64 }`, `RenamePlan { plan_id: u64, name: String }`, `DuplicatePlan { plan_id: u64 }`, `DeletePlan { plan_id: u64 }`, `AddRole { plan_id: u64, class: String }`, `RemoveRole { role_id: u64 }`, `MoveRole { role_id: u64, to: usize }`, `RenameRole { role_id: u64, name: String }`, `LinkRole { role_id: u64, character: Option<String> }`, `SetActions { plan_id: u64, turn: u32, role_id: Option<u64>, lines: Vec<String> }`, `AddTurn { plan_id: u64 }`, `ImportNotes { plan_id: u64, text: String }`, `ImportPlan { text: String }`, `SetActive { active: bool }`, `SetAuto { auto: bool }`, `NextTurn`, `PreviousTurn`, `NewFight`, `ToggleCheck { turn: u32, role_id: u64, index: usize }`.
    - `impl Combat { pub fn apply(&mut self, action: CombatAction) -> Result<Vec<String>, String> }` : le `Vec` contient les lignes illisibles d'un import. Finit toujours par `fight.repair(&book)`.
    - `pub struct CombatState { pub plans: Vec<Plan>, pub fight: Fight, pub mine: BTreeMap<u64, String>, pub characters: Vec<Character> }` : `mine` réunit `Plan::assign` de tous les plans ; `characters` suit `config.order`, avec `config.classes` et les fenêtres ouvertes.
    - `pub struct CombatReply { pub state: CombatState, pub unreadable: Vec<String>, pub save_error: Option<String> }`
    - `pub(crate) fn state(app: &AppHandle) -> CombatState`
    - `pub(crate) fn apply(app: &AppHandle, action: CombatAction) -> Result<CombatReply, String>` : applique, enregistre `combat-plans.json` seulement si le livre a changé, et `combat-session.json` si le combat a changé, relâche les verrous, affiche ou cache `combat-pip` si `active` a changé, puis émet `combat-changed` (avec le `CombatState`).
  - `AppState` : `combat: Mutex<Combat>`, `combat_plans_path`, `combat_session_path`. Ordre des verrous : jamais `config` et `combat` en même temps (cloner `order` et `classes` d'abord).
  - Commandes : `combat_state() -> CombatState`, `combat_apply(action) -> Result<CombatReply, String>`, `combat_code(plan_id: u64) -> Result<String, String>`, `combat_preview(text: String) -> Result<SharedPlan, String>`, `combat_save_file(plan_id: u64) -> Result<bool, String>` (`async`, boîte « Enregistrer sous » de `tauri_plugin_dialog` appelée depuis Rust, extension `dtmplan`, nom proposé = nom du plan sans `\ / : * ? " < > |` ; `false` si l'utilisateur annule).

Règles d'`apply` :

- Un plan créé, dupliqué ou importé devient le plan choisi. `SelectPlan` d'un autre plan appelle `fight.restart()`.
- `CreateFromNotes` où aucune ligne n'est lisible : `Err("Aucune ligne lisible. Exemple : « Sram T1 : Brume ».")`, sans créer de plan.
- `SetActive { active: true }` : `Err("Ajoutez d'abord un personnage au plan.")` sans plan ou sans rôle ; sinon `restart()` puis `active = true`.
- `SetActions` sur le plan en cours retire les coches de cette case (`clear_checks`), car leurs numéros ne correspondent plus.
- `NextTurn`, `PreviousTurn`, `NewFight`, `ToggleCheck` : sans effet si aucun combat n'est actif.

- [ ] **Step 1 : écrire les tests qui échouent.**
  - `json_store` : `corrupt_file_is_set_aside` pour `combat-plans.json` → `combat-plans.bad.json` existe et `Book::default()` est rendu ; un aller-retour d'un `Book` avec actions (clés entières dans le JSON).
  - `config` : `learn_class_reports_changes` (`true`, puis `false` la seconde fois) ; une ancienne configuration sans `classes` se charge.
  - `combat_app` : `actions_are_read_from_camel_case` : `{"type":"setActions","planId":1,"turn":2,"roleId":null,"lines":["x"]}` se lit ; `failed_notes_create_nothing` ; `active_needs_a_role` ; `activating_starts_at_turn_one` ; `editing_a_cell_clears_its_checks` (les coches des autres cases restent) ; `deleting_the_plan_in_use_ends_the_fight` ; `turn_buttons_do_nothing_without_a_fight` ; `missing_plan_in_saved_session_is_repaired` ; `mine_follows_known_characters` (rôle « monsram » et personnage connu « MonSram » → `mine` donne « MonSram »).
- [ ] **Step 2 : lancer** `cargo test`. Attendu : échec de compilation.
- [ ] **Step 3 : implémenter**, brancher `AppState`, `setup` (chargement, `repair`, bandeau réaffiché si `active`), le plugin dialog et les commandes. Retirer les `#[allow(dead_code)]`.
- [ ] **Step 4 : relancer** `cargo test`, clippy et `npm run check`. Attendu : PASS.
- [ ] **Step 5 : committer** « Combats : actions, enregistrement et commandes ».

### Task 6 : premier plan et raccourcis

**Files:**

- Create: `src-tauri/src/own_focus.rs`
- Modify: `src-tauri/src/lib.rs` (`on_foreground_changed`, `run_action`), `src-tauri/src/commands.rs` (`activate_window`, `pl_input`), `src-tauri/src/game_windows.rs`, `src-tauri/src/combat_app.rs`, `src-tauri/src/config.rs`, `src-tauri/src/shortcuts.rs`, `src/common.ts`

**Interfaces:**

- Consumes : `Fight::focus`, `combat_app::apply`, `CombatAction::{NextTurn, PreviousTurn}`.
- Produces :

  - `own_focus.rs`, pur : `pub struct OwnFocus` (`Default`), `pub fn expect(&mut self, id: isize, now: Instant)`, `pub fn cancel(&mut self)`, `pub fn is_own(&mut self, id: isize, now: Instant) -> bool`. `is_own` est vrai pour la fenêtre attendue pendant 1 s, même plusieurs fois (Windows peut répéter l'événement) ; une autre fenêtre au premier plan annule l'attente.
  - `pub(crate) fn activate_from_app(state: &AppState, id: isize) -> Result<(), String>` dans `lib.rs` : si `id` n'est pas déjà au premier plan, `expect`, puis `game_windows::activate`, `cancel` en cas d'échec. Remplace **tous** les appels directs à `game_windows::activate` : `run_action`, `activate_window`, `pl_input`.
  - `game_windows::dofus_title(id: isize) -> Option<String>` : le titre si la fenêtre appartient à un client Dofus (et pas à DTM).
  - `combat_app::on_focus(app: &AppHandle, id: isize)` : rend tout de suite la main si aucun combat n'est actif. Sinon : `is_own` → rien ; `dofus_title` → `None` → rien ; `parse_title` ; le personnage est ajouté à la configuration s'il est nouveau ; le rôle que `Plan::assign` donne à ce personnage ; `Fight::focus` ; enregistre la session et émet `combat-changed` si quelque chose a changé. Appelée à la fin d'`on_foreground_changed`. `is_own` est évaluée même sans combat, pour que l'attente s'annule.
  - `Shortcuts.combat_next` / `combat_previous`, JSON `combatNext` / `combatPrevious`, vides par défaut, aussi en TS. `Action::CombatNext`, `Action::CombatPrevious`, en `Mode::All` seulement, libellés « Tour suivant » et « Tour précédent ».

- [ ] **Step 1 : écrire les tests qui échouent.**
  - `own_focus` : `expected_window_is_own_even_twice` ; `expires_after_a_second` (1 001 ms) ; `another_window_cancels` (attendre 5, voir 7, puis 5 → faux) ; `cancel_forgets`.
  - `shortcuts` : `combat_turn_shortcuts_only_in_all_mode`. `config` : `combat_shortcuts_default_to_empty`.
- [ ] **Step 2 : lancer** `cargo test`. Attendu : échec de compilation.
- [ ] **Step 3 : implémenter.** Vérifier ensuite que `grep -rn "game_windows::activate(" src-tauri/src` ne montre que l'appel d'`activate_from_app`.
- [ ] **Step 4 : relancer** `cargo test`, clippy et `npm run check`. Attendu : PASS.
- [ ] **Step 5 : committer** « Combats : suivi du premier plan et raccourcis de tour ».

### Task 7 : onglet « Combats » — plan, ordre de jeu, grille

**Files:**

- Create: `src/combat.ts`, `src/combat.test.ts`, `src/combat-grid.ts`, `src/combat-grid.test.ts` (happy-dom), `src/combat-tab.ts`
- Modify: `index.html` (onglet entre « PL » et « Apparence »), `src/main.ts` (`Tab` gagne `"combat"`, `showTab`, restauration de `main-tab`, `startCombatTab`, raccourcis, erreurs), `src/pl.ts` (`splitShortcutErrors` → `{ team, pl, combat }`) et `src/pl.test.ts`, `src/classes.ts` (exporter `CLASSES`), `src/styles.css`

**Interfaces:**

- Consumes : commandes et événement des tâches 5 et 6.
- Produces, dans `src/combat.ts` :
  - types miroirs : `CombatRole`, `CombatTurn` (`actions: Record<string, string[]>`), `CombatPlan`, `CombatFight`, `CombatState`, `CombatReply`, `SharedPlan`, `CombatAction` (union sur `type`) ;
  - `applyCombat(action: CombatAction): Promise<CombatReply>`, `readCombat(): Promise<CombatState>` ;
  - `selectedPlan(state): CombatPlan | null`, `roleLabel(state, plan, role): string` (`linked`, sinon `name`, sinon le personnage donné par `mine`, sinon « Crâ » / « Crâ 2 »), `actionsOf(plan, turn, roleId | null): string[]`, `candidates(state, plan, role): string[]` (mes personnages de cette classe sans autre rôle dans le plan) ;
  - `roleBadge(state, plan, role): HTMLElement` : symbole + nom, classe CSS `mine` ou `ally`. Réutilisé par la grille et le bandeau.
- Produces, dans `src/combat-grid.ts` : `updateGrid(table: HTMLTableElement, state: CombatState, plan: CombatPlan, onEdit: (turn: number, roleId: number | null, lines: string[]) => void): void`.
- Produces, dans `src/combat-tab.ts` : `startCombatTab(): Promise<void>`, et `dropIndex(boxes: { x: number; y: number; width: number; height: number }[], x: number, y: number): number` (place d'insertion dans des vignettes sur plusieurs rangées, sens de lecture).

Contenu de l'onglet, avec au moins un plan :

- **Plan** : liste déroulante, « Nouveau », « Renommer » (champ à la place de la liste, Entrée valide, Échap annule), « Dupliquer », « Supprimer » (`confirm()`), et la case « Combat en cours (affiche le bandeau combat) ».
- **Ordre de jeu** : vignettes ⠿ + symbole + champ de nom (`<datalist>` alimenté par `candidates`) + ✕ (`confirm()` si le rôle a des actions). « + Personnage » ouvre les 19 symboles. Sur un rôle bleu avec au moins un candidat, une petite liste « C'est moi : … » envoie `linkRole` ; un rôle relié montre « ✕ lien ».
- **Actions par tour** : une ligne par tour, une colonne par rôle, puis « Tous ». Chaque case est un `<textarea>` (`field-sizing: content`), une action par ligne. « + Tour » dessous.
- **Suivi** (`<details>` replié) : case « Suivi automatique des tours », les deux raccourcis, leurs erreurs, et l'aide : « Dans Dofus, activez l'option qui passe au premier plan la fenêtre du personnage dont c'est le tour, sur chaque compte. »

Comportement :

- La grille est mise à jour **en place** : un `<textarea>` qui a le focus n'est ni remplacé ni réécrit. La saisie part 300 ms après la dernière frappe, et aussitôt au `blur`, avec le `plan_id` du moment où elle a commencé.
- Le tableau a `data-tauri-drag-region="false"` et défile en largeur dans son cadre. `.main` prend la classe `wide` (largeur 860 px) quand cet onglet montre un plan, et la perd ailleurs.
- La case du rôle qui joue au tour en cours porte `current`. Couleurs par variables CSS `--mine` et `--ally`, versions claire et sombre.
- L'état est relu (`combat_state`) quand l'onglet s'affiche et quand `refresh` de `main.ts` voit la liste des fenêtres changer : un personnage qui vient de se connecter devient aussitôt « à moi ».
- `save_error` s'affiche en haut de l'onglet : « Plan non enregistré : … ».

- [ ] **Step 1 : écrire les tests qui échouent.**
  - `combat.test.ts` : `roleLabel` (un seul Cra sans nom → « Crâ » ; deux → « Crâ 1 », « Crâ 2 » ; nom ; lien prioritaire ; sans nom mais dans `mine` → mon personnage) ; `actionsOf` au-delà du dernier tour → `[]` ; `candidates` exclut une autre classe et un personnage déjà placé ; `dropIndex` sur deux rangées de trois (début, milieu, fin de rangée, après la dernière).
  - `combat-grid.test.ts` : `updateGrid` crée tours × (rôles + 1) cases ; un texte `<img src=x onerror=alert(1)>` reste du texte (aucun élément `img` ajouté) ; **une case en cours de saisie garde son élément, sa valeur et `selectionStart`** quand `updateGrid` est rappelée avec un autre tour ; les lignes vides ne sont pas envoyées ; changer de plan avant la fin des 300 ms envoie la saisie à l'ancien plan.
  - `pl.test.ts` : `splitShortcutErrors(["Tour suivant : x"])` → dans `combat` ; les tests existants attendent aussi `combat: []`.
- [ ] **Step 2 : lancer** `npm test`. Attendu : FAIL, modules introuvables.
- [ ] **Step 3 : implémenter.**
- [ ] **Step 4 : vérifier.** `npm test`, `npm run check`, puis `npm run tauri dev` : créer un plan, ajouter et glisser des rôles, taper des actions, fermer aussitôt DTM par ✕, relancer : tout est là. Les autres onglets gardent leur largeur.
- [ ] **Step 5 : committer** « Combats : onglet, ordre de jeu et actions par tour ».

### Task 8 : premier contact, notes et partage dans l'onglet

**Files:**

- Modify: `index.html`, `src/combat-tab.ts`, `src/combat.ts`, `src/combat.test.ts`, `src/styles.css`

**Interfaces:**

- Consumes : `createFromNotes`, `importNotes`, `importPlan`, `combat_code`, `combat_preview`, `combat_save_file` (tâche 5), `copyText` (`common.ts`).
- Produces, dans `combat.ts` : `DISCORD_LIMIT = 2000`, `copyMessage(code: string): string`, `previewText(plan: SharedPlan): string` (« Zuhul — 7 personnages, 8 tours »).

Comportement :

- **Sans aucun plan** : l'onglet ne montre qu'une phrase (« Préparez ce que chaque personnage doit faire à chaque tour ; un bandeau vous le rappelle pendant le combat. »), deux gros boutons « Coller mes notes » (mis en avant) et « Plan vide », et le lien « Importer un plan reçu ».
- **Coller mes notes** : nom du plan (facultatif), zone de texte, l'exemple « Sram T1 : Guet-apens ; Brume », « Créer le plan ». Dans un plan existant, le même bloc s'appelle « Importer des notes », avec « Remplir le tableau ».
- Lignes illisibles : listées sous la zone, avec « Ces lignes n'ont pas été comprises : ». La zone ne garde que ces lignes, pour les corriger et réessayer sans doubler les autres.
- **Partager** : « Copier le code du plan », « Enregistrer en fichier… », « Importer un code ou un fichier… ». L'import accepte un texte collé ou un fichier (`<input type="file" accept=".dtmplan">`, refusé au-delà de 65 536 octets avant lecture), montre `previewText` et les rôles, puis « Ajouter ».
- `copyMessage` : « Code copié. », ou au-delà de 2 000 caractères « Code copié, mais il dépasse la limite d'un message Discord (2 000 caractères) : envoyez plutôt le fichier. »

- [ ] **Step 1 : écrire les tests qui échouent** : `copyMessage` à 2 000 et 2 001 caractères ; `previewText` avec 1 personnage et 1 tour (singulier), puis 7 et 8.
- [ ] **Step 2 : lancer** `npm test`. Attendu : FAIL.
- [ ] **Step 3 : implémenter.**
- [ ] **Step 4 : vérifier.** `npm test`, `npm run check`, puis `npm run tauri dev` sans aucun plan : coller les notes de la tâche 3 crée 7 rôles et 8 tours. Copier le code, l'importer : « Zuhul (2) » identique. Même chose par fichier. Un code tronqué affiche le message d'erreur.
- [ ] **Step 5 : committer** « Combats : notes collées et partage des plans ».

### Task 9 : bandeau combat

**Files:**

- Create: `combat-pip.html`, `src/combat-pip.ts`
- Modify: `src/pip-window.ts`, `src/pip-layout.ts`, `src/pip-layout.test.ts`, `src/common.ts` (`placePip`), `src/combat.ts`, `src/combat.test.ts`, `src-tauri/tauri.conf.json` (fenêtre `combat-pip`, mêmes options que `pl-pip`, 330 × 120), `src-tauri/capabilities/default.json`, `vite.config.ts` (`combatPip`), `src/styles.css`

**Interfaces:**

- Consumes : `CombatState`, `applyCombat`, `roleBadge`, `actionsOf` (tâche 7).
- Produces :
  - `pip-window.ts` : `export function stickToContent(root: HTMLElement, onStretch: (size: Size) => void): { fit(): Promise<void> }`. On y déplace tel quel `ownSizes`, `isOwnResize`, `fitToContent`, le `ResizeObserver`, la taille minimale et le délai de fin d'étirement. `managePipWindow` l'utilise, sans changement visible.
  - `pip-layout.ts` : `export type AnyPip = PipKind | "combat"` ; `pipPrefKey` et `placePip` l'acceptent (préfixe `combat-`). `PipKind` ne change pas. Position par défaut : 120 px sous celle du bandeau des comptes.
  - `combat.ts` : `upcoming(state: CombatState, plan: CombatPlan): { role: CombatRole; turn: number; mine: boolean; actions: string[] }[]` : de après le rôle courant jusqu'à mon prochain rôle inclus, en repassant par le début avec `turn + 1`. `[]` sans rôle courant.

Affichage, de haut en bas : l'en-tête et les parties de la spec (« Bandeau combat »). Textes exacts :

- avant le premier focus : « En attente du tour d'un de tes personnages… » ;
- aucune action : « Rien de prévu pour ce tour » ;
- `outsider` : « NomDuPerso n'a pas de rôle dans ce plan » ;
- la suite : « Ensuite, toi : », avec « (T3) » si le tour change.

Comportement :

- Seule la **largeur** se règle en étirant (préférence `combat-pip-width`, 330 par défaut, minimum 220). La hauteur suit le contenu, au plus 80 % de l'écran ; au-delà, le contenu défile (zone en `data-tauri-drag-region="false"`).
- ↺ demande un second clic dans les 3 s (« ↺ ? »), comme le ✕ du bandeau PL. ✕ envoie `setActive: false`.
- Suit le thème (`applyTheme`, événement `storage`).

- [ ] **Step 1 : écrire les tests qui échouent.** `upcoming` : rôles A (moi), B (ami), C (ami), D (moi) : depuis A → B, C, D au même tour ; depuis D → A au tour suivant ; un seul rôle à moi → tout le cycle jusqu'à lui-même au tour suivant ; sans rôle courant → `[]`. `pipPrefKey("combat", "position") === "combat-pip-position"` ; les clés `team` et `pl` sont inchangées.
- [ ] **Step 2 : lancer** `npm test`. Attendu : FAIL.
- [ ] **Step 3 : extraire `stickToContent`**, puis vérifier que `npm test` passe et que les bandeaux Comptes et PL s'étirent, tournent et se recollent comme avant. Committer « Bandeau : fenêtre collée à son contenu, partagée ».
- [ ] **Step 4 : implémenter** le bandeau combat.
- [ ] **Step 5 : vérifier.** `npm test`, `npm run check`, `npm run build` (produit `dist/combat-pip.html`), `cargo test`. Puis `npm run tauri dev`, le Bloc-notes au premier plan : ◀ ▶ ↺ ✕ et les coches agissent sans lui prendre le focus. Redémarrer DTM : le bandeau revient au même tour, avec ses coches.
- [ ] **Step 6 : committer** « Combats : bandeau combat ».

### Task 10 : « Fonctions affichées »

**Files:**

- Modify: `src-tauri/src/config.rs`, `src-tauri/src/shortcuts.rs`, `src-tauri/src/commands.rs` (`save_config`), `src-tauri/src/lib.rs`, `src/common.ts`, `src/main.ts`, `index.html`, `src/styles.css`

**Interfaces:**

- Produces : `pub struct Features { pub pl: bool, pub combat: bool }` (camelCase, `Default` : tout à faux) et `Config.features`. Absent d'un fichier existant : `{ pl: true, combat: false }`, pour que personne ne perde le PL. Pas de fichier du tout : `{ pl: false, combat: false }`. En TS : `features: { pl: boolean; combat: boolean }`.

Comportement :

- En haut de l'onglet « Apparence », section « Fonctions affichées » : cases « Séances de PL » et « Plans de combat ».
- Une fonction décochée : son onglet et son choix dans l'onglet « Bandeau » disparaissent, son bandeau se ferme (`SetActive { active: false }`), ses raccourcis ne sont plus enregistrés et le suivi des tours s'arrête. **Ses données restent** et reviennent quand on la recoche.
- Si l'onglet retenu au lancement est masqué, l'onglet Équipe s'affiche.

- [ ] **Step 1 : écrire les tests qui échouent.** `config` : `existing_config_keeps_pl` (JSON sans `features` → PL vrai, combats faux) ; `new_install_starts_with_the_team_only` (fichier absent). `shortcuts` : `hidden_features_have_no_shortcut`.
- [ ] **Step 2 : lancer** `cargo test`. Attendu : FAIL.
- [ ] **Step 3 : implémenter.**
- [ ] **Step 4 : vérifier.** Toutes les vérifications globales, puis dans l'application : décocher et recocher chaque fonction, y compris pendant une séance de PL.
- [ ] **Step 5 : committer** « Fonctions affichées : PL et combats au choix ».

### Task 11 : documentation et essai en jeu

**Files:**

- Modify: `README.md`

- [ ] **Step 1 : compléter le README** : la fonctionnalité dans la liste ; « cinq onglets » ; dans Configuration, `combat-plans.json`, `combat-session.json`, `classes`, `combatNext` / `combatPrevious` ; les nouveaux fichiers dans le tableau ; dans « Ne pas gêner le jeu », le suivi par premier plan seulement ; dans « Points à vérifier en jeu », les deux limites (fenêtre d'un personnage déjà passé affichée à la main ; un seul personnage en vie → ▶).
- [ ] **Step 2 : lancer toutes les vérifications** des contraintes globales, puis `npm run tauri build`. Attendu : tout passe, installateur produit.
- [ ] **Step 3 : essai en jeu par l'utilisateur**, sur un combat facile avec au moins deux comptes : le bandeau passe au bon personnage ; le tour avance quand l'ordre recommence ; Discord ne change rien ; ◀ ▶ corrigent ; le jeu ne perd jamais le focus ; un raccourci DTM « fenêtre suivante » ne fait pas avancer le tour. Noter les écarts avant toute publication de version.
- [ ] **Step 4 : committer** « README : plans de combat ».
