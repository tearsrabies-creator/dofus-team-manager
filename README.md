# Dofus Team Manager

Petit gestionnaire d'équipe multicompte pour Dofus (Windows), inspiré du module Organizer de nAiO :

- détecte les fenêtres Dofus ouvertes et reconnaît le personnage et sa classe grâce au titre de la fenêtre, avec le symbole de la classe ;
- permet de **cocher** les fenêtres entre lesquelles on navigue, et de choisir leur **ordre** en glissant les lignes par leur poignée ⠿ (gardé d'une session à l'autre) ;
- un bouton **« Ranger la barre des tâches »** remet les fenêtres Dofus de la barre des tâches dans l'ordre de la liste ;
- **raccourcis clavier globaux**, avec n'importe quelle combinaison (Ctrl + Alt + P…) : fenêtre suivante et précédente (parmi les fenêtres cochées), un raccourci facultatif par personnage, et un **interrupteur** qui coupe ou réactive tous les autres. Ils ne sont actifs que quand une fenêtre Dofus ou l'application est au premier plan. Une option avancée permet de **distinguer gauche et droite** (Alt G / Alt D, Ctrl G / Ctrl D…) ;
- une **couronne 👑** unique à donner au chef de groupe ;
- bouton **« Copier les invitations »** : met dans le presse-papiers `/invite Perso2; /invite Perso3…` (toutes les fenêtres cochées sauf le chef) pour former le groupe. Sans couronne, le personnage dont la fenêtre Dofus est au premier plan la reçoit ;
- un **bandeau** toujours au premier plan, à placer dans un coin : un clic sur un pseudo affiche sa fenêtre, la couronne (au survol) en fait le chef, 👥 copie les invitations de groupe, 🔃 range la barre des tâches, ⏸ coupe les raccourcis, ⇅ le passe à la verticale (⇆ pour revenir), ⤢ fait revenir l'application. Il peut s'ouvrir automatiquement quand on masque l'application ;
- un bandeau **horizontal ou vertical, sur plusieurs colonnes ou rangées** : en étirant ses bords (ou l'aperçu de l'onglet « Bandeau »), un bandeau vertical passe à deux colonnes de pseudos dès qu'elles tiennent, puis à trois…, et de même en hauteur pour un bandeau horizontal. Il colle toujours à son contenu : ses bords se recollent aux pseudos quand on relâche. Un double-clic sur sa poignée ⠿, ou le bouton « Tailles par défaut », le remet sur une seule ligne ;
- le bouton — **cache l'application dans la zone de notification** (près de l'horloge, du volume et de la langue du clavier) : un clic sur l'icône la fait revenir, un clic droit ouvre un menu (afficher, bandeau, quitter). Windows range d'abord les nouvelles icônes dans le menu des icônes cachées (^) : faites-la glisser vers la barre des tâches pour qu'elle reste visible ;
- une seule instance à la fois : relancer l'application réaffiche celle qui tourne déjà ;
- des **séances de PL** (onglet **PL**) : notez les clients (personnages d'autres joueurs) et le nombre de combats qu'ils ont payés, puis « ⚔ Combat terminé » retire un combat à chacun. Un prix par combat, modifiable à tout moment, avec un prix perso possible pour chaque client : les combats déjà payés gardent toujours leur prix. L'onglet compte l'argent encaissé, gagné et à rendre ; « ↶ Annuler » rattrape un clic de trop, ✕ retire un client en le remboursant, « Fin de session » écrit le bilan. Tout est noté dans un journal lisible (titres en couleur, un client par ligne), aussi écrit dans le fichier `pl.log` (un clic sur son nom ouvre son dossier). La séance est enregistrée à chaque action : elle survit à une fermeture ou à un plantage ;
- un **bandeau PL**, affiché quand « PL actif » est coché, en même temps que le bandeau des comptes : ⚔✓ (combat terminé), ↶, +1 / +5 par client, ✕ (deux clics s'il reste des combats), « + client » (le bandeau prend le clavier le temps de taper le nom, puis rend la main au jeu). Il s'oriente et s'étire comme l'autre bandeau, avec ses propres réglages, et un **raccourci clavier** facultatif fait « combat terminé » ;
- des **plans de combat** (onglet **Combats**) : l'ordre de jeu des personnages (une classe, et un nom facultatif), puis ce que chacun doit faire à chaque tour, avec des consignes pour tous. On peut coller des notes (« Sram T1 : Guet-apens ; Brume ») pour remplir le tableau, et **partager un plan** par un code à coller dans Discord ou par un fichier `.dtmplan` ;
- un **bandeau combat**, affiché quand « Combat en cours » est coché : les actions du personnage dont c'est le tour, à cocher au fur et à mesure, puis la suite jusqu'à votre prochain personnage. Il **suit les tours tout seul** si, dans Dofus, l'option qui passe au premier plan la fenêtre du personnage dont c'est le tour est activée sur chaque compte. ◀ ▶ (ou deux raccourcis facultatifs) corrigent le tour, ↺ recommence le combat ;
- **seulement ce qui vous sert** : dans l'onglet Apparence, « Fonctions affichées » montre ou cache les séances de PL et les plans de combat, avec leur bandeau et leurs raccourcis. À la première installation, il n'y a que la gestion de l'équipe ;
- une fenêtre en cinq onglets au plus : **Équipe** (fenêtres, groupe, raccourcis), **Bandeau** (réglages des bandeaux des comptes et de PL, avec un aperçu en direct), **PL** (séances de PL), **Combats** (plans de combat) et **Apparence** (fonctions affichées, thèmes) ;
- une fenêtre sans cadre Windows qui prend juste la taille de son contenu (on la déplace en la saisissant n'importe où, hors boutons et champs), des textes d'aide qu'on peut masquer (?), un thème clair ou sombre.

Ce que l'outil ne fait **pas**, volontairement : pas de connexion des comptes, pas de lecture de la mémoire du jeu, pas d'injection, pas de lecture du réseau. Il gère seulement des fenêtres Windows, comme nAiO.

Projet de fan, non officiel, sans lien avec Ankama.

## Première installation

1. Ouvrez la page des versions : <https://github.com/tearsrabies-creator/dofus-team-manager/releases/latest>.
2. Dans la partie **Assets**, téléchargez l'installateur `Dofus.Team.Manager_<version>_x64-setup.exe`.
3. Lancez-le. L'installation se fait pour votre compte Windows uniquement : elle ne demande pas de droits d'administrateur.
4. **Avertissement de Windows** (« Windows a protégé votre ordinateur ») : l'installateur n'est pas signé numériquement, ce qui est normal pour un petit projet. Cliquez sur **Informations complémentaires**, puis sur **Exécuter quand même**.
5. Lancez **Dofus Team Manager** depuis le menu Démarrer.

Configuration requise : Windows 10 ou 11 (64 bits). L'application s'appuie sur WebView2, déjà présent sur ces systèmes ; s'il manquait, l'installateur le télécharge.

**Mises à jour** : à partir de la version 0.3.0, si vous cochez « Mise à jour automatique » dans la section Avancé de l'onglet Équipe (désactivée par défaut), l'application vérifie à chaque lancement s'il existe une nouvelle version, la télécharge en arrière-plan, puis propose « Redémarrer et mettre à jour » : un clic suffit, vos réglages sont conservés. Elle n'installe jamais rien sans votre accord (l'installation ferme l'application, ce qui serait gênant en pleine partie). Pour passer d'une version plus ancienne à la 0.3.0, installez-la une fois à la main.

**Anciennes versions** : l'installateur remplace la version déjà installée. Il désinstalle aussi automatiquement « Dofus Organizer », l'ancien nom de l'application (0.1.0), dont les réglages sont repris.
**Désinstaller** : Paramètres Windows > Applications > Dofus Team Manager > Désinstaller.

## En cas de problème

L'application tient un journal des problèmes : `%LOCALAPPDATA%\com.dofusteammanager.desktop\logs\crash.log`. Si elle se ferme toute seule ou se comporte bizarrement, ce fichier indique la version, l'heure et l'endroit exact du code en cause : joignez-le à votre signalement. Le journal ne contient aucune donnée personnelle (pas de noms de personnages).

## Ne pas gêner le jeu

- **Rien ne tourne en boucle** côté Rust : Windows prévient l'application quand la fenêtre au premier plan change (`SetWinEventHook`), et elle ne fait rien d'autre entre deux événements.
- L'interface ne relit la liste des fenêtres **que si elle est visible** : réduite ou cachée, elle ne fait rien.
- **Aucun appel ne peut rester bloqué** sur une fenêtre Dofus figée : on lit les titres avec `InternalGetWindowText` et on restaure une fenêtre avec `ShowWindowAsync`, qui n'attendent pas de réponse du jeu.
- **En cas de plantage**, il ne reste rien d'ouvert : le seul objet ouvert (pour lire le nom d'un processus) est refermé aussitôt, et Windows libère seul les raccourcis, le crochet clavier et la surveillance du premier plan.
- Le clavier est écouté sur **son propre thread** : même si l'interface est occupée, la frappe n'est jamais ralentie. Par défaut, ce sont les raccourcis Windows (`RegisterHotKey`). Avec l'option « distinguer gauche et droite », c'est un crochet clavier (`WH_KEYBOARD_LL`), installé seulement quand Dofus ou l'application est au premier plan, et qui laisse passer toutes les touches sauf nos combinaisons.
- **Le suivi des tours de combat** ne se fie qu'au changement de fenêtre au premier plan : rien n'est lu dans le jeu et aucune touche ne lui est envoyée. Le bandeau combat ne prend jamais le focus.

## Configuration

Fichier : `%APPDATA%\com.dofusteammanager.desktop\config.json` (ordre, cases cochées, chef, raccourcis, dont `plFight` pour « combat terminé », `combatNext` et `combatPrevious` pour les tours de combat ; `features`, les fonctions affichées ; `classes`, la classe de chaque personnage déjà vu). On peut le lire et le modifier à la main, application fermée. Les fichiers des premières versions (clés en français) sont toujours relus.

Les préférences d'affichage (thème, aide, onglet affiché, position, orientation et nombre de colonnes / rangées de chaque bandeau, ouverture automatique du bandeau, heure dans le journal PL) sont gardées à part, dans le stockage du navigateur intégré.

La séance de PL en cours est dans `pl-session.json`, à côté de `config.json` ; s'il était abîmé, il serait mis de côté (`pl-session.bad.json`) et l'application repartirait d'une séance vide. Le journal des séances est `%LOCALAPPDATA%\com.dofusteammanager.desktop\logs\pl.log`, à côté de `crash.log` : il garde toutes les séances, une entrée par action.

Les plans de combat sont dans `combat-plans.json` et le combat en cours (plan, tour, actions cochées) dans `combat-session.json`, au même endroit. Un fichier abîmé est mis de côté de la même façon (`.bad.json`).

Les raccourcis s'écrivent avec les noms de touches du web, séparés par `+` : des modificateurs (`Control`, `Alt`, `Shift`, `Super`, ou avec un côté : `ControlLeft`, `AltRight`, `ShiftLeft`, `MetaRight`…), puis une touche (`Tab`, `KeyP`, `Digit1`, `F2`, `ArrowRight`, `Backquote` pour la touche ²…). Exemple : `ControlLeft+Alt+KeyP`.

La touche est désignée par sa **position physique** (nom QWERTY) : `KeyQ` est la touche qui porte un A sur un clavier AZERTY. L'application la traduit selon la disposition active, et l'interface affiche ce qui est écrit sur la touche (comme sur un clavier AZERTY si la disposition ne peut pas être lue).

## Développer

Il faut [Rust](https://rustup.rs/), [Node.js](https://nodejs.org/) et les « Build Tools » C++ de Visual Studio. La version de Rust est fixée dans `src-tauri/rust-toolchain.toml` : `rustup` l'installe tout seul à la première compilation. Les outils suivent leur dernière version, sauf TypeScript, resté en 6.0 tant que `typescript-eslint` n'accepte pas la 7.

```sh
npm install          # une seule fois : installe les outils de l'interface
npm run tauri dev    # lance l'application en mode développement
```

En mode dev, une modification de l'interface (`src/`, `index.html`, `pip.html`) s'affiche tout de suite. Une modification du code Rust (`src-tauri/src/`) relance automatiquement l'application après une recompilation.

### Qualité du code

Les mêmes vérifications tournent automatiquement sur GitHub à chaque envoi (`.github/workflows/checks.yml`) :

```sh
npm run check                 # TypeScript : numéros de version, types, ESLint, mise en forme (Prettier)
npm test                      # TypeScript : tests automatiques (Vitest)
npm run format                # remet en forme tout le code de l'interface
cd src-tauri
cargo fmt                     # remet en forme le code Rust
cargo clippy --all-targets -- -W clippy::pedantic -D warnings   # analyse du code Rust
cargo test                    # tests automatiques de la partie Rust
```

### Publier une version

1. Mettre le même numéro de version dans `package.json`, `src-tauri/Cargo.toml` et `src-tauri/tauri.conf.json`.
2. Créer et envoyer l'étiquette correspondante :

   ```sh
   git tag v0.2.0
   git push origin v0.2.0
   ```

GitHub vérifie alors que les trois numéros correspondent à l'étiquette et relance tous les tests ; si tout réussit, il compile l'installateur, le signe et crée la Release avec le fichier `latest.json` que consultent les applications installées pour se mettre à jour (`.github/workflows/release.yml`).

**Clé de signature des mises à jour** : chaque mise à jour est signée, et l'application refuse d'installer une version qui ne l'est pas avec la bonne clé. La clé publique est dans `src-tauri/tauri.conf.json` ; la clé privée est un secret du dépôt GitHub (`TAURI_SIGNING_PRIVATE_KEY`) et reste aussi, hors du dépôt, dans `%USERPROFILE%\.tauri\dofus-team-manager.key`. **Sauvegardez ce fichier** : sans lui, plus aucune mise à jour automatique ne pourrait être publiée pour les installations existantes.

Pour fabriquer l'installateur sur sa machine, la clé privée doit être fournie :

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = Get-Content "$env:USERPROFILE\.tauri\dofus-team-manager.key" -Raw
npm run tauri build   # résultat dans src-tauri/target/release/bundle/nsis/
```

## Comment c'est construit

L'application est en deux parties qui discutent entre elles :

```
┌────────────────────────────┐   invoke("commande", {...})   ┌───────────────────────────┐
│  Interface (TypeScript)    │ ────────────────────────────▶ │  Cœur (Rust)              │
│  index.html, pip.html,     │ ◀──────────────────────────── │  src-tauri/src/*.rs       │
│  src/*.ts                  │   réponse JSON, événements     │  Windows, config, touches │
└────────────────────────────┘                                └───────────────────────────┘
```

**Tauri** affiche l'interface (une page web) dans des fenêtres Windows et laisse le JavaScript appeler des fonctions Rust, appelées « commandes ». Rust fait tout ce qu'une page web n'a pas le droit de faire : lister les fenêtres des autres programmes, les mettre au premier plan, réserver des raccourcis pour tout le système. Dans l'autre sens, Rust envoie des **événements** à l'interface (`foreground-changed`, `shortcuts-paused-changed`, `config-changed`).

Le code (noms de fichiers, de variables, de fonctions) est en anglais ; les commentaires et les textes affichés sont en français.

### Les fichiers, dans l'ordre où les lire

| Fichier                                                                      | Rôle                                                                                                                               |
| ---------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| `src-tauri/src/navigation.rs`                                                | Logique pure : lire un titre de fenêtre, trier, choisir la fenêtre suivante. Le plus simple pour commencer, avec ses tests en bas. |
| `src-tauri/src/config.rs`                                                    | Le fichier de configuration JSON (ordre, sélection, chef, raccourcis).                                                             |
| `src-tauri/src/combo.rs`                                                     | Lire une combinaison (« ControlLeft+Alt+KeyP ») et la comparer à l'état du clavier. Logique pure, testée.                          |
| `src-tauri/src/game_windows.rs`                                              | Les appels à l'API Windows sur les fenêtres (code `unsafe` isolé ici).                                                             |
| `src-tauri/src/window_list.rs`                                               | La liste des fenêtres de jeu, avec les choix de l'utilisateur (ordre, case, chef).                                                 |
| `src-tauri/src/foreground.rs`                                                | Être prévenu des changements de premier plan.                                                                                      |
| `src-tauri/src/shortcuts.rs`                                                 | Les actions des raccourcis et la règle qui décide lesquels sont actifs.                                                            |
| `src-tauri/src/input.rs`                                                     | L'écoute du clavier sur son propre thread : raccourcis Windows ou crochet clavier.                                                 |
| `src-tauri/src/clipboard.rs`                                                 | Écrire dans le presse-papiers (marche aussi depuis le bandeau, qui n'a jamais le focus).                                           |
| `src-tauri/src/updater.rs`                                                   | La mise à jour automatique (vérification, téléchargement, installation).                                                           |
| `src-tauri/windows/hooks.nsh`                                                | Ajout à l'installateur Windows : désinstalle l'ancienne « Dofus Organizer ».                                                       |
| `src-tauri/src/tray.rs`                                                      | L'icône dans la zone de notification et son menu.                                                                                  |
| `src-tauri/src/pl.rs`                                                        | Les règles des séances de PL (lots, prix, annulation, remboursement, textes du journal). Logique pure, testée.                     |
| `src-tauri/src/pl_store.rs`                                                  | La séance de PL sur le disque et le journal `pl.log`.                                                                              |
| `src-tauri/src/json_store.rs`                                                | Lire et écrire un fichier JSON sans risquer de l'abîmer (réglages, PL et combats).                                                 |
| `src-tauri/src/classes.rs`                                                   | Les 19 classes, leurs noms et leurs abréviations.                                                                                  |
| `src-tauri/src/combat.rs`                                                    | Les plans de combat et leurs modifications. Logique pure, testée.                                                                  |
| `src-tauri/src/combat_turns.rs`                                              | Le combat en cours et la règle qui suit les tours. Logique pure, testée.                                                           |
| `src-tauri/src/own_focus.rs`                                                 | Reconnaître les changements de fenêtre faits par l'application, qui ne sont pas des tours.                                         |
| `src-tauri/src/combat_notes.rs`                                              | Lire des notes collées pour remplir un plan. Logique pure, testée.                                                                 |
| `src-tauri/src/combat_share.rs`                                              | Le code et le fichier de partage d'un plan, et leur vérification. Logique pure, testée.                                            |
| `src-tauri/src/combat_app.rs`                                                | Les actions sur les plans, l'enregistrement et le lien avec le premier plan.                                                       |
| `src-tauri/src/crash_log.rs`                                                 | Le journal des problèmes (paniques, erreurs de mise à jour).                                                                       |
| `src-tauri/src/commands.rs`                                                  | Les commandes appelables par l'interface.                                                                                          |
| `src-tauri/src/lib.rs`                                                       | L'état partagé, les actions, et le démarrage qui relie le tout.                                                                    |
| `src/common.ts`                                                              | Ce qui sert à toutes les fenêtres : types, invitations, couronne, préférences, taille automatique.                                 |
| `src/shortcut-field.ts`                                                      | Les champs de saisie des raccourcis.                                                                                               |
| `src/classes.ts`                                                             | Les symboles de classe (images dans `public/classes/`).                                                                            |
| `src/main.ts`                                                                | La fenêtre principale : onglets, liste, glisser-déposer, invitations, raccourcis, masquage.                                        |
| `src/order.ts`                                                               | L'ordre des personnages après un glisser-déposer. Logique pure, testée.                                                            |
| `src/pip-tab.ts`, `src/look-tab.ts`                                          | Les onglets Bandeau (réglages et aperçu) et Apparence (thèmes).                                                                    |
| `src/pip.ts`                                                                 | Le bandeau : les pseudos cliquables, sa taille qui colle au contenu.                                                               |
| `src/pip-window.ts`                                                          | La fenêtre d'un bandeau : taille qui colle au contenu, étirement, orientation (comptes et PL).                                     |
| `src/pl.ts`, `src/pl-tab.ts`                                                 | Les séances de PL côté interface : types, montants, journal, et l'onglet PL.                                                       |
| `src/pl-pip.ts`                                                              | Le bandeau PL : clients, combat terminé, saisie d'un client.                                                                       |
| `src/combat.ts`, `src/combat-tab.ts`, `src/combat-grid.ts`                   | Les plans de combat côté interface : types et calculs, l'onglet Combats, la grille des actions.                                    |
| `src/combat-pip.ts`                                                          | Le bandeau combat : le personnage qui joue, ses actions, la suite.                                                                 |
| `src/pip-layout.ts`                                                          | La disposition du bandeau (orientation, colonnes / lignes), partagée avec son aperçu dans l'onglet « Bandeau ».                    |
| `index.html`, `pip.html`, `pl-pip.html`, `combat-pip.html`, `src/styles.css` | La structure des quatre fenêtres et leur apparence.                                                                                |
| `scripts/check-version.js`                                                   | Vérifie que les trois numéros de version concordent (avant une publication).                                                       |
| `src-tauri/tauri.conf.json`                                                  | Réglages de Tauri (fenêtres, sécurité, installateur).                                                                              |
| `src-tauri/capabilities/default.json`                                        | Les fonctions de Tauri que l'interface a le droit d'utiliser.                                                                      |
| `src-tauri/Cargo.toml`, `package.json`                                       | Les dépendances côté Rust et côté interface.                                                                                       |

### Notions Rust croisées dans le code

- **Possession et emprunt** : `String` (texte possédé) contre `&str` (texte emprunté), `&` pour prêter une valeur sans la donner. L'erreur E0716 (une valeur temporaire détruite trop tôt) se corrige en rangeant la valeur dans une variable : voir `toggle_pause` dans `lib.rs`.
- **`Option` et `Result`** : Rust n'a ni `null` ni exceptions ; une valeur absente est `None`, une erreur est `Err(...)`, et le compilateur oblige à traiter ces cas.
- **`match`** et **`enum`** avec données : `Action::Character(String)` dans `shortcuts.rs`.
- **Itérateurs** : `iter().filter(...).map(...).collect()` pour transformer des listes.
- **`Mutex`** et **`OnceLock`** : partager une donnée entre plusieurs parties du programme sans conflit.
- **`unsafe`** et **`extern "system"`** : appeler Windows et être appelé par lui (`foreground.rs`).
- **Conversions vérifiées** : `i32::try_from(...)` plutôt que `as`, qui peut tronquer un nombre sans prévenir.
- **`#[derive(...)]`** et **serde** : le compilateur écrit pour nous la conversion vers et depuis le JSON, y compris les anciens noms de champs (`alias`).

## Symboles de classe

Les images de `public/classes/` sont les symboles des classes de Dofus, récupérés sur DofusDB (`https://api.dofusdb.fr/img/breeds/symbol_N.png`, où N est le numéro de la classe dans le jeu) et réduits à 64 × 64 pixels. Ils sont inclus dans l'application : rien n'est téléchargé pendant qu'on joue. Ces symboles sont la propriété d'Ankama.

## Licence

Tous droits réservés. Le code est visible publiquement, mais il n'est pas sous licence libre : il n'est pas permis de le réutiliser, de le modifier pour le redistribuer ou de redistribuer l'application sans autorisation. Les symboles de classe restent la propriété d'Ankama.

## Points à vérifier en jeu

- **Commande chaînée** : il reste à vérifier que le chat de Dofus accepte plusieurs `/invite` séparés par `; ` dans un seul message. Sinon, on changera `INVITE_SEPARATOR` dans `src/common.ts`, ou le fonctionnement du bouton.
- **Format des titres** : la détection suppose des titres comme `Perso - Classe - Version - Release`. Le numéro de version n'est jamais lu, donc une 3.10 ou une bêta passent sans changement. Si Dofus change le format lui-même, il faut ajuster `parse_title` dans `navigation.rs`.
- **Conflits de touches** : quand Dofus est au premier plan, un raccourci enregistré n'arrive plus au jeu. Choisissez des combinaisons que vous n'utilisez pas dans Dofus, ou coupez-les avec l'interrupteur.
- **Suivi des tours de combat** : il n'a été essayé qu'avec des fenêtres simulées, il reste à le confirmer en combat. Deux limites connues : si vous affichez vous-même la fenêtre d'un personnage qui a déjà joué, le tour avance à tort (◀ corrige) ; s'il ne vous reste qu'un personnage en vie, sa fenêtre reste au premier plan et rien ne signale le tour suivant (▶).
