//! Le cœur de l'application : il relie les modules entre eux et expose les
//! « commandes », c'est-à-dire les fonctions Rust que l'interface (TypeScript)
//! peut appeler avec `invoke("nom_de_la_commande", { ...arguments })`.
//!
//! Organisation du code Rust :
//! - `game_windows` : appels à Windows (lister, mettre au premier plan) ;
//! - `foreground`   : être prévenu quand la fenêtre au premier plan change ;
//! - `own_focus`    : reconnaître les changements de fenêtre faits par l'application ;
//! - `navigation`   : logique pure et testée (titre, ordre, suivante...) ;
//! - `config`       : lecture et écriture du fichier de configuration ;
//! - `shortcuts`    : quels raccourcis existent et lesquels sont actifs ;
//! - `combo`        : lire une combinaison de touches, logique pure et testée ;
//! - `input`        : l'écoute du clavier, sur son propre thread ;
//! - `clipboard`    : écrire dans le presse-papiers ;
//! - `commands`     : les commandes appelables par l'interface ;
//! - `classes`      : les classes de Dofus et leurs abréviations ;
//! - `combat`       : les plans de combat, logique pure et testée ;
//! - `combat_app`   : les actions sur les plans et le combat, l'enregistrement ;
//! - `combat_turns` : le combat en cours et le suivi des tours ;
//! - `combat_notes` : lire les notes collées pour remplir un plan ;
//! - `combat_share` : le code et le fichier pour partager un plan ;
//! - `updater`      : la mise à jour automatique ;
//! - `tray`         : l'icône dans la zone de notification ;
//! - `crash_log`    : le journal des problèmes ;
//! - `pl`           : les règles des séances de PL, logique pure et testée ;
//! - `json_store`   : lire et écrire un fichier JSON sans risque de l'abîmer ;
//! - `pl_store`     : la séance de PL sur le disque et le journal `pl.log`.
//!
//! Légèreté : rien ne tourne en boucle côté Rust. Le programme ne se réveille
//! que pour un raccourci, un changement de premier plan ou une demande de
//! l'interface.

// `mod x;` dit au compilateur d'inclure le fichier `x.rs`.
mod classes;
mod clipboard;
mod combat;
mod combat_app;
mod combat_notes;
mod combat_share;
mod combat_turns;
mod combo;
mod commands;
mod config;
mod crash_log;
mod foreground;
mod game_windows;
mod input;
mod json_store;
mod navigation;
mod own_focus;
mod pl;
mod pl_store;
mod shortcuts;
mod tray;
mod updater;

use serde::Serialize;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Instant;
use tauri::{AppHandle, Emitter, Manager, WindowEvent};

use combat_app::{Combat, CombatAction};
use config::Config;
use own_focus::OwnFocus;
use pl::{PlAction, Session};
use shortcuts::{Action, Control};

/// L'identifiant de l'application avant son changement de nom (version
/// 0.1.0, « Dofus Organizer ») : c'est aussi le nom de son ancien dossier de
/// configuration.
const PREVIOUS_IDENTIFIER: &str = "com.dofusorganizer.desktop";

/// L'état partagé de l'application, accessible depuis toutes les commandes.
///
/// Plusieurs morceaux du programme peuvent vouloir lire ou modifier ces
/// données. Un `Mutex` (« exclusion mutuelle ») protège une donnée : pour la
/// lire ou la modifier, il faut d'abord la verrouiller avec `.lock()`, et une
/// seule partie du programme peut la tenir à la fois. Le verrou est relâché
/// automatiquement à la fin du bloc où il a été pris. On verrouille toujours
/// avec la fonction `lock` ci-dessous.
pub struct AppState {
    pub(crate) config: Mutex<Config>,
    pub(crate) config_path: PathBuf,
    /// Ce qui décide quels raccourcis sont actifs (voir shortcuts.rs).
    pub(crate) control: Mutex<Control>,
    /// La séance de PL en cours (voir pl.rs), et où l'enregistrer.
    pub(crate) pl: Mutex<Session>,
    pub(crate) pl_path: PathBuf,
    /// Le journal des séances de PL, à côté de `crash.log`.
    pub(crate) pl_log_path: PathBuf,
    /// Pendant la saisie d'un client dans le bandeau PL : la fenêtre à qui
    /// rendre le focus ensuite (voir la commande `pl_input`).
    pub(crate) pl_input_return: Mutex<Option<isize>>,
    /// Les plans de combat et le combat en cours (voir `combat_app.rs`).
    /// Ne jamais verrouiller `config` pendant qu'on tient ce verrou.
    pub(crate) combat: Mutex<Combat>,
    /// La fenêtre que l'application vient de mettre au premier plan.
    pub(crate) own_focus: Mutex<OwnFocus>,
    pub(crate) combat_plans_path: PathBuf,
    pub(crate) combat_session_path: PathBuf,
}

/// Verrouille un `Mutex` et rend la donnée protégée.
///
/// Si une autre partie du programme a « paniqué » (erreur imprévue) en
/// tenant ce verrou, Rust le marque comme « empoisonné » et `lock().unwrap()`
/// ferait planter tout le programme à chaque utilisation suivante. Ici, on
/// récupère quand même la donnée (`PoisonError::into_inner`) : une erreur
/// isolée, déjà notée dans le journal (voir `crash_log.rs`), n'entraîne pas
/// toute l'application avec elle.
pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Une fenêtre de jeu telle qu'on l'envoie à l'interface.
///
/// `Serialize` la convertit en objet JSON ; `rename_all = "camelCase"` écrit
/// les noms de champs à la façon JavaScript (`class_name` devient `className`).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameWindow {
    /// Identifiant Windows, pour l'activer depuis l'interface.
    id: isize,
    /// La clé qui sert dans la configuration : le nom du personnage, ou un
    /// identifiant provisoire si la fenêtre n'est pas encore connectée.
    key: String,
    character: Option<String>,
    class_name: Option<String>,
    title: String,
    selected: bool,
    /// Vrai si c'est la fenêtre au premier plan.
    active: bool,
    /// Vrai si ce personnage porte la couronne (le chef de groupe).
    leader: bool,
    /// Sa position dans la liste de navigation (1, 2, 3...) si elle est cochée.
    number: Option<usize>,
}

impl GameWindow {
    /// L'identifiant Windows de la fenêtre.
    pub(crate) fn id(&self) -> isize {
        self.id
    }
}

/// Rassemble les fenêtres Dofus ouvertes, triées dans l'ordre choisi, avec
/// leur état (cochée, active, chef, numéro). Ajoute au passage les nouveaux
/// personnages à la configuration (et l'enregistre si elle a changé).
pub(crate) fn collect_game_windows(state: &AppState) -> Vec<GameWindow> {
    let raw = game_windows::list();
    let foreground = game_windows::foreground();

    // Pour chaque fenêtre, on lit le titre et on choisit sa clé.
    let infos: Vec<_> = raw
        .iter()
        .map(|w| navigation::parse_title(&w.title))
        .collect();
    let keys: Vec<String> = raw
        .iter()
        .zip(&infos) // `zip` avance dans deux listes en même temps
        .map(|(w, info)| match &info.character {
            Some(name) => name.clone(),
            None => format!("window-{}", w.id),
        })
        .collect();

    let mut config = lock(&state.config);
    // On n'enregistre que les vrais personnages, pas les fenêtres non connectées.
    let characters: Vec<String> = infos.iter().filter_map(|i| i.character.clone()).collect();
    let mut changed = config.add_new_characters(&characters);
    for info in &infos {
        if let (Some(character), Some(class)) = (&info.character, &info.class_name) {
            changed |= config.learn_class(character, class);
        }
    }
    if changed {
        let _ = config.save(&state.config_path);
    }

    let mut number = 0;
    navigation::sort_by_order(&keys, &config.order)
        .into_iter()
        .map(|i| {
            let selected = config.selection.contains(&keys[i]);
            if selected {
                number += 1;
            }
            GameWindow {
                id: raw[i].id,
                key: keys[i].clone(),
                character: infos[i].character.clone(),
                class_name: infos[i].class_name.clone(),
                title: raw[i].title.clone(),
                selected,
                active: raw[i].id == foreground,
                // Vrai seulement s'il y a un personnage ET que c'est le chef
                // (une fenêtre non connectée n'est jamais chef).
                leader: infos[i].character.is_some() && infos[i].character == config.leader,
                number: selected.then_some(number),
            }
        })
        .collect()
}

/// Exécute l'action d'un raccourci.
pub(crate) fn run_action(app: &AppHandle, action: Action) {
    let state = app.state::<AppState>();

    // On cherche l'identifiant de la fenêtre à afficher.
    let target = match action {
        Action::TogglePause => {
            toggle_pause(app);
            return;
        }
        Action::PlFight => {
            if let Err(error) = pl_apply(app, PlAction::Fight) {
                crash_log::write(&format!("Combat terminé (raccourci) : {error}"));
            }
            return;
        }
        Action::CombatNext | Action::CombatPrevious => {
            let turn = if matches!(action, Action::CombatNext) {
                CombatAction::NextTurn
            } else {
                CombatAction::PreviousTurn
            };
            if let Err(error) = combat_app::apply(app, turn) {
                crash_log::write(&format!("Changement de tour (raccourci) : {error}"));
            }
            return;
        }
        Action::Cycle(direction) => {
            let all = collect_game_windows(&state);
            // La liste de navigation : seulement les fenêtres cochées, dans l'ordre.
            let list: Vec<&GameWindow> = all.iter().filter(|w| w.selected).collect();
            let current = list.iter().position(|w| w.active);
            navigation::target(direction, list.len(), current).map(|i| list[i].id)
        }
        Action::Character(name) => {
            // On range la liste dans une variable : une valeur « temporaire »
            // serait détruite trop tôt, pendant qu'on la parcourt encore.
            let all = collect_game_windows(&state);
            // `find` rend la première fenêtre qui correspond, ou `None`
            // (personnage pas connecté en ce moment : on ne fait rien).
            all.iter()
                .find(|w| w.character.as_ref() == Some(&name))
                .map(|w| w.id)
        }
    };

    if let Some(id) = target {
        let _ = activate_from_app(&state, id);
    }
}

/// Met une fenêtre au premier plan à la demande de l'application. Toujours
/// passer par ici plutôt que par `game_windows::activate` : le suivi des
/// tours de combat sait ainsi que ce n'est pas Dofus qui l'a voulu.
pub(crate) fn activate_from_app(state: &AppState, id: isize) -> Result<(), String> {
    // Déjà devant : Windows n'annoncera rien, il n'y a rien à attendre.
    if game_windows::foreground() != id {
        lock(&state.own_focus).expect(id, Instant::now());
    }
    let result = game_windows::activate(id);
    if result.is_err() {
        lock(&state.own_focus).cancel();
    }
    result
}

/// Coupe ou réactive les raccourcis, et prévient l'interface (les deux
/// fenêtres) du nouvel état. Rend `true` si les raccourcis sont coupés.
pub(crate) fn toggle_pause(app: &AppHandle) -> bool {
    // La « poignée » vers l'état doit vivre aussi longtemps que le verrou pris
    // dessus : on la range dans une variable (sinon, erreur E0716).
    let state = app.state::<AppState>();
    let paused = {
        let mut control = lock(&state.control);
        control.paused = !control.paused;
        control.paused
    };
    shortcuts::sync(app, false);
    let _ = app.emit("shortcuts-paused-changed", paused);
    paused
}

/// Appelée (par foreground.rs) à chaque changement de premier plan.
///
/// On ne se fie pas à la fenêtre transmise par l'événement : quand on clique
/// dans l'application, Windows signale parfois une fenêtre interne du moteur
/// d'affichage (`WebView2`), qui appartient à un autre processus
/// (`msedgewebview2.exe`). On redemande donc la vraie fenêtre au premier plan.
pub(crate) fn on_foreground_changed(app: &AppHandle) {
    let foreground = game_windows::foreground();
    let allowed = game_windows::is_allowed_foreground(foreground);
    lock(&app.state::<AppState>().control).foreground_allowed = allowed;
    shortcuts::sync(app, false);
    // L'interface met à jour la fenêtre active (si elle est visible).
    let _ = app.emit("foreground-changed", ());
    // Pendant un combat : est-ce le tour d'un autre personnage ?
    combat_app::on_focus(app, foreground);
}

/// Applique une action sur la séance de PL, d'où qu'elle vienne (onglet PL,
/// bandeau PL, raccourci) : l'enregistre, l'écrit dans `pl.log`, puis
/// prévient toutes les fenêtres (`pl-changed`, avec la séance) pour qu'elles
/// se redessinent. Rend la séance à jour.
///
/// Si l'enregistrement échoue, la séance en mémoire reste juste : on le note
/// dans le journal des problèmes sans bloquer l'utilisateur.
pub(crate) fn pl_apply(app: &AppHandle, action: PlAction) -> Result<Session, String> {
    let state = app.state::<AppState>();
    let show = match action {
        PlAction::SetActive { active } => Some(active),
        _ => None,
    };
    let session = {
        let mut session = lock(&state.pl);
        let entry = session.apply(action, &crash_log::now())?;
        if let Err(error) = pl_store::save(&session, &state.pl_path) {
            crash_log::write(&format!("Séance de PL non enregistrée : {error}"));
        }
        if let Some(entry) = &entry {
            pl_store::append_log(entry, &state.pl_log_path);
        }
        session.clone()
    }; // le verrou est relâché ici, avant de prévenir l'interface
    if let Some(active) = show {
        show_window(app, "pl-pip", active);
    }
    let _ = app.emit("pl-changed", &session);
    Ok(session)
}

/// Affiche ou cache un bandeau (cases « PL actif » et « Combat en cours »).
pub(crate) fn show_window(app: &AppHandle, label: &str, visible: bool) {
    if let Some(window) = app.get_webview_window(label) {
        let _ = if visible {
            window.show()
        } else {
            window.hide()
        };
    }
}

/// Point d'entrée, appelé par main.rs.
///
/// # Panics
///
/// S'arrête avec un message si Tauri ne peut pas démarrer (par exemple si le
/// composant `WebView2` de Windows est absent) : sans lui, rien n'est possible.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Instance unique : si l'application est relancée alors qu'elle tourne
        // déjà (depuis le menu Démarrer par exemple), la nouvelle s'arrête
        // aussitôt et c'est la première qui se réaffiche. Ce plugin doit être
        // déclaré en premier.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _folder| {
            tray::show_main(app);
        }))
        // Les boîtes de dialogue de Windows (« Enregistrer sous »).
        .plugin(tauri_plugin_dialog::init())
        // Le plugin officiel de mise à jour (voir updater.rs).
        .plugin(tauri_plugin_updater::Builder::new().build())
        // `setup` s'exécute une fois au démarrage, sur le thread principal.
        .setup(|app| {
            // En tout premier : le journal des problèmes (voir crash_log.rs).
            crash_log::install(&app.path().app_log_dir()?);
            let config_dir = app.path().app_config_dir()?;
            let config_path = config_dir.join("config.json");
            // L'application s'appelait « Dofus Organizer » jusqu'à la 0.1.0 :
            // on reprend sa configuration si elle existe (voir config.rs).
            let previous_path = config_dir
                .with_file_name(PREVIOUS_IDENTIFIER)
                .join("config.json");
            // `manage` confie l'état à Tauri, qui le fournira aux commandes.
            let pl_path = config_dir.join("pl-session.json");
            let pl_log_path = app.path().app_log_dir()?.join("pl.log");
            let combat_plans_path = config_dir.join("combat-plans.json");
            let combat_session_path = config_dir.join("combat-session.json");
            let mut combat = Combat {
                book: json_store::load(&combat_plans_path),
                fight: json_store::load(&combat_session_path),
            };
            combat.fight.repair(&combat.book);
            let config = Config::load_or_migrate(&config_path, &previous_path);
            let mut pl = pl_store::load(&pl_path);
            // Une partie cachée ne fait rien, même si elle était active.
            pl.active &= config.features.pl;
            combat.fight.active &= config.features.combat;
            app.manage(AppState {
                config: Mutex::new(config),
                config_path,
                control: Mutex::new(Control::default()),
                pl: Mutex::new(pl),
                pl_path,
                pl_log_path,
                pl_input_return: Mutex::new(None),
                combat: Mutex::new(combat),
                own_focus: Mutex::new(OwnFocus::default()),
                combat_plans_path,
                combat_session_path,
            });
            app.manage(updater::PendingUpdate::default());
            // Le thread qui écoute le clavier (voir input.rs).
            input::start(app.handle().clone());
            // On part de la fenêtre actuellement au premier plan, puis on
            // demande à Windows de nous prévenir de chaque changement.
            on_foreground_changed(app.handle());
            foreground::watch(app.handle().clone());
            // L'icône dans la zone de notification (voir tray.rs).
            tray::create(app)?;
            // Enfin les fenêtres (« create »: false dans tauri.conf.json). Tauri
            // les crée d'habitude AVANT cette fonction : leur page pouvait alors
            // appeler Rust avant que l'état ci-dessus existe, l'appel échouait
            // et la liste restait vide (surtout à une relance, quand la page
            // charge plus vite). Créées ici, elles trouvent tout prêt.
            for window_config in &app.config().app.windows {
                tauri::WebviewWindowBuilder::from_config(app.handle(), window_config)?.build()?;
            }
            // Cherche une nouvelle version en arrière-plan (version installée seulement).
            // Une séance de PL active au dernier lancement : son bandeau revient.
            if lock(&app.state::<AppState>().pl).active {
                show_window(app.handle(), "pl-pip", true);
            }
            if lock(&app.state::<AppState>().combat).fight.active {
                show_window(app.handle(), "combat-pip", true);
            }
            updater::check_in_background(app.handle());
            Ok(())
        })
        // Fermer la fenêtre principale (croix de l'en-tête, Alt+F4...) quitte
        // l'application, bandeau compris : sinon le bandeau caché garderait
        // le programme en vie sans aucune fenêtre visible.
        .on_window_event(|window, event| {
            if window.label() == "main" && matches!(event, WindowEvent::Destroyed) {
                window.app_handle().exit(0);
            }
        })
        // La liste des commandes que l'interface a le droit d'appeler.
        .invoke_handler(tauri::generate_handler![
            commands::log_error,
            commands::list_windows,
            commands::read_config,
            commands::save_config,
            commands::set_leader,
            commands::suspend_shortcuts,
            commands::resume_shortcuts,
            commands::toggle_pause,
            commands::is_paused,
            commands::activate_window,
            commands::copy_text,
            commands::reorder_taskbar,
            commands::pending_update,
            commands::install_update,
            commands::pl_state,
            commands::pl_apply,
            commands::open_pl_log_folder,
            commands::pl_input,
            commands::combat_state,
            commands::combat_apply,
            commands::combat_code,
            commands::combat_preview,
            commands::combat_save_file
        ])
        .run(tauri::generate_context!())
        .expect("erreur au lancement de l'application");
}
