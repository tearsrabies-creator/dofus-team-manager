//! Les commandes appelables depuis l'interface (TypeScript), avec
//! `invoke("nom_de_la_commande", { ...arguments })`.
//!
//! `#[tauri::command]` fabrique automatiquement le code qui reçoit l'appel
//! JavaScript, convertit les arguments depuis le JSON et renvoie le résultat.
//! Les paramètres `AppHandle` et `State<AppState>` sont fournis par Tauri : ce
//! n'est pas l'interface qui les passe. Ces commandes s'exécutent sur le
//! thread principal, comme le reste de la gestion des raccourcis.
//!
//! Elles restent volontairement courtes : elles traduisent l'appel puis
//! délèguent aux autres modules.

// Tauri impose de recevoir `AppHandle`, `State` et les arguments par valeur :
// l'avertissement de clippy (« argument passé par valeur mais pas consommé »)
// ne s'applique pas ici.
#![allow(clippy::needless_pass_by_value)]

use std::os::windows::process::CommandExt;

use tauri::{AppHandle, Emitter, Manager, State};

use crate::combat_app::{CombatAction, CombatReply, CombatState};
use crate::combat_share::SharedPlan;
use crate::config::Config;
use crate::pl::{PlAction, Session};
use crate::{
    clipboard, combat_app, combat_share, game_windows, shortcuts, updater, AppState, GameWindow,
};

/// Note une erreur de l'interface dans le journal des problèmes
/// (`crash_log.rs`), qui sinon ne voit que les erreurs du code Rust.
#[tauri::command]
pub fn log_error(message: String) {
    crate::crash_log::write(&format!("Interface : {message}"));
}

/// Liste les fenêtres de jeu pour l'affichage.
#[tauri::command]
pub fn list_windows(state: State<AppState>) -> Vec<GameWindow> {
    crate::collect_game_windows(&state)
}

/// Rend la configuration actuelle.
#[tauri::command]
pub fn read_config(state: State<AppState>) -> Config {
    crate::lock(&state.config).clone()
}

/// Enregistre une nouvelle configuration et réapplique les raccourcis.
/// Rend la liste des raccourcis qui n'ont pas pu être enregistrés.
#[tauri::command]
pub fn save_config(
    app: AppHandle,
    state: State<AppState>,
    config: Config,
) -> Result<Vec<String>, String> {
    config.save(&state.config_path)?;
    let features = config.features;
    let auto_update = config.advanced.auto_update;
    // `replace` met la nouvelle configuration en place et rend l'ancienne.
    let before = std::mem::replace(&mut *crate::lock(&state.config), config);
    // Une partie qu'on vient de cacher s'arrête : son bandeau se ferme, et les
    // tours ne sont plus suivis. Ses données restent.
    if !features.pl && crate::lock(&state.pl).active {
        crate::pl_apply(&app, PlAction::SetActive { active: false })?;
    }
    if !features.combat && crate::lock(&state.combat).fight.active {
        combat_app::apply(&app, CombatAction::SetActive { active: false })?;
    }
    // Si la mise à jour automatique vient d'être activée, on vérifie tout de
    // suite plutôt qu'au prochain lancement.
    if auto_update && !before.advanced.auto_update {
        updater::check_in_background(&app);
    }
    Ok(shortcuts::sync(&app, true))
}

/// Donne la couronne à `character` (ou la retire avec `None`), depuis la
/// fenêtre principale ou le bandeau. Prévient ensuite les deux fenêtres
/// (`config-changed`) : chacune relit la configuration, et aucune ne risque
/// d'écraser ce choix avec une copie dépassée.
#[tauri::command]
pub fn set_leader(
    app: AppHandle,
    state: State<AppState>,
    character: Option<String>,
) -> Result<(), String> {
    {
        let mut config = crate::lock(&state.config);
        config.leader = character;
        config.save(&state.config_path)?;
    } // le verrou est relâché ici, avant de prévenir l'interface
    let _ = app.emit("config-changed", ());
    Ok(())
}

/// Libère tous les raccourcis pendant que l'utilisateur en saisit un nouveau.
/// Sans ça, Windows intercepterait la combinaison avant qu'elle n'arrive dans
/// le champ de saisie si elle est déjà utilisée.
#[tauri::command]
pub fn suspend_shortcuts(app: AppHandle, state: State<AppState>) {
    crate::lock(&state.control).capturing = true;
    shortcuts::sync(&app, false);
}

/// Réenregistre les raccourcis à la fin d'une saisie.
#[tauri::command]
pub fn resume_shortcuts(app: AppHandle, state: State<AppState>) -> Vec<String> {
    crate::lock(&state.control).capturing = false;
    shortcuts::sync(&app, true)
}

/// Coupe ou réactive les raccourcis (boutons ⏸ / ▶ de l'interface).
#[tauri::command]
pub fn toggle_pause(app: AppHandle) -> bool {
    crate::toggle_pause(&app)
}

/// Vrai si les raccourcis sont coupés.
#[tauri::command]
pub fn is_paused(state: State<AppState>) -> bool {
    crate::lock(&state.control).paused
}

/// Met une fenêtre de jeu au premier plan (clic sur un pseudo du bandeau).
#[tauri::command]
pub fn activate_window(state: State<AppState>, id: isize) -> Result<(), String> {
    crate::activate_from_app(&state, id)
}

/// Range les boutons des fenêtres Dofus dans la barre des tâches, dans
/// l'ordre de la liste de l'application.
///
/// Commande `async` : le rangement prend un peu de temps (voir
/// `game_windows.rs`). `spawn_blocking` l'exécute sur un thread à part, et
/// l'interface reste réactive en attendant la réponse.
#[tauri::command]
pub async fn reorder_taskbar(state: State<'_, AppState>) -> Result<(), String> {
    let ids: Vec<isize> = crate::collect_game_windows(&state)
        .iter()
        .map(GameWindow::id)
        .collect();
    tauri::async_runtime::spawn_blocking(move || game_windows::reorder_taskbar(&ids))
        .await
        .map_err(|e| e.to_string())?
}

/// Met un texte dans le presse-papiers (bouton des invitations de groupe).
#[tauri::command]
pub fn copy_text(app: AppHandle, text: String) -> Result<(), String> {
    // La fenêtre principale sert de « propriétaire » du contenu copié.
    let owner = app
        .get_webview_window("main")
        .and_then(|window| window.hwnd().ok())
        .map(|hwnd| hwnd.0 as isize)
        .ok_or("Fenêtre principale introuvable.")?;
    clipboard::copy_text(&text, owner)
}

/// Le numéro de la nouvelle version déjà téléchargée, s'il y en a une
/// (l'interface le demande au démarrage, au cas où l'événement `update-ready`
/// serait arrivé avant qu'elle ne l'écoute).
#[tauri::command]
pub fn pending_update(app: AppHandle) -> Option<String> {
    updater::ready_version(&app)
}

/// Installe la nouvelle version : l'application se ferme puis se relance.
#[tauri::command]
pub fn install_update(app: AppHandle) -> Result<(), String> {
    updater::install(&app)
}

/// La séance de PL en cours (au démarrage de chaque fenêtre).
#[tauri::command]
pub fn pl_state(state: State<AppState>) -> Session {
    crate::lock(&state.pl).clone()
}

/// Une action sur la séance de PL (voir `crate::pl_apply`).
#[tauri::command]
pub fn pl_apply(app: AppHandle, action: PlAction) -> Result<Session, String> {
    crate::pl_apply(&app, action)
}

/// Ouvre l'Explorateur Windows sur le dossier de `pl.log`, le fichier
/// sélectionné (ou seulement le dossier s'il n'existe pas encore).
#[tauri::command]
pub fn open_pl_log_folder(state: State<AppState>) -> Result<(), String> {
    let path = &state.pl_log_path;
    // `raw_arg` (CommandExt) : l'argument est passé tel quel, sans guillemets ajoutés.
    let mut command = std::process::Command::new("explorer");
    if path.exists() {
        command.raw_arg(explorer_select_arg(path));
    } else {
        let folder = path.parent().ok_or("Dossier du journal introuvable.")?;
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        command.arg(folder);
    }
    let mut child = command.spawn().map_err(|e| e.to_string())?;
    // On attend la fin de l'Explorateur sur un thread à part, pour ne pas
    // bloquer l'interface ni laisser de processus orphelin.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// Le bandeau PL ne prend jamais le focus (le jeu le garde), sauf le temps de
/// taper le nom d'un nouveau client. `begin` : il devient activable et prend
/// le focus, en retenant la fenêtre qui l'avait. Sinon : il redevient non
/// activable et rend le focus à cette fenêtre (Dofus, en général), sauf si
/// l'utilisateur a cliqué dans une autre fenêtre (voir `focus_to_restore`).
#[tauri::command]
pub fn pl_input(app: AppHandle, state: State<AppState>, begin: bool) -> Result<(), String> {
    let window = app
        .get_webview_window("pl-pip")
        .ok_or("Bandeau PL introuvable.")?;
    if begin {
        *crate::lock(&state.pl_input_return) = Some(game_windows::foreground());
        window.set_focusable(true).map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())?;
    } else {
        window.set_focusable(false).map_err(|e| e.to_string())?;
        let previous = crate::lock(&state.pl_input_return).take();
        let bandeau = window.hwnd().map_or(0, |hwnd| hwnd.0 as isize);
        if let Some(id) = focus_to_restore(game_windows::foreground(), bandeau, previous) {
            let _ = crate::activate_from_app(&state, id);
        }
    }
    Ok(())
}

/// Les plans de combat et le combat en cours (au démarrage de chaque fenêtre).
#[tauri::command]
pub fn combat_state(app: AppHandle) -> CombatState {
    combat_app::state(&app)
}

/// Une action sur les plans ou le combat (voir `combat_app.rs`).
#[tauri::command]
pub fn combat_apply(app: AppHandle, action: CombatAction) -> Result<CombatReply, String> {
    combat_app::apply(&app, action)
}

/// Le code d'un plan, à coller dans Discord.
#[tauri::command]
pub fn combat_code(state: State<AppState>, plan_id: u64) -> Result<String, String> {
    let combat = crate::lock(&state.combat);
    combat_share::to_code(combat.book.plan(plan_id).ok_or("Ce plan n'existe plus.")?)
}

/// Lit un code ou un fichier reçu, sans rien ajouter : pour l'aperçu.
#[tauri::command]
pub fn combat_preview(text: String) -> Result<SharedPlan, String> {
    combat_share::read(&text)
}

/// Enregistre un plan dans un fichier choisi par l'utilisateur. Rend `false`
/// s'il a annulé. Commande `async` : elle attend la réponse de l'utilisateur
/// sur un autre thread, sans figer l'application.
#[tauri::command]
pub async fn combat_save_file(app: AppHandle, plan_id: u64) -> Result<bool, String> {
    let (name, text) = {
        let state = app.state::<AppState>();
        let combat = crate::lock(&state.combat);
        let plan = combat.book.plan(plan_id).ok_or("Ce plan n'existe plus.")?;
        (
            combat_app::file_name(&plan.name),
            combat_share::to_file(plan)?,
        )
    };
    let mut dialog = rfd::FileDialog::new()
        .add_filter("Plan de combat", &["dtmplan"])
        .set_file_name(name);
    if let Some(window) = app.get_webview_window("main") {
        dialog = dialog.set_parent(&window);
    }
    let Some(path) = dialog.save_file() else {
        return Ok(false);
    };
    std::fs::write(path, text).map_err(|e| e.to_string())?;
    Ok(true)
}

/// L'argument de l'Explorateur qui sélectionne un fichier :
/// `/select,"C:\...\pl.log"`. Les guillemets entourent le chemin seul :
/// l'Explorateur ne comprend pas un argument entièrement entre guillemets,
/// ce que Rust ferait de lui-même si le chemin contient une espace (nom
/// d'utilisateur Windows « Jean Dupont »...).
/// À la fin d'une saisie dans le bandeau PL : la fenêtre à qui rendre le
/// focus. Si le bandeau l'a encore (Entrée, Échap), c'est la fenêtre d'avant
/// (Dofus, en général). Si l'utilisateur a cliqué ailleurs, Windows a déjà
/// donné le focus à la fenêtre cliquée : on la laisse.
fn focus_to_restore(foreground: isize, bandeau: isize, previous: Option<isize>) -> Option<isize> {
    if foreground == bandeau {
        previous
    } else {
        None
    }
}

fn explorer_select_arg(path: &std::path::Path) -> String {
    format!("/select,\"{}\"", path.display())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_goes_back_after_enter_or_escape() {
        // Le bandeau a encore le focus : on le rend à la fenêtre d'avant.
        assert_eq!(focus_to_restore(10, 10, Some(42)), Some(42));
    }

    #[test]
    fn focus_stays_where_the_user_clicked() {
        // Clic dans une autre fenêtre (Discord...) : Windows lui a déjà donné
        // le focus, on n'y touche pas.
        assert_eq!(focus_to_restore(77, 10, Some(42)), None);
    }

    #[test]
    fn nothing_to_restore_without_previous_window() {
        assert_eq!(focus_to_restore(10, 10, None), None);
    }

    #[test]
    fn select_argument_quotes_paths_with_spaces() {
        let path = std::path::Path::new(r"C:\Users\Jean Dupont\AppData\Local\x\logs\pl.log");
        assert_eq!(
            explorer_select_arg(path),
            r#"/select,"C:\Users\Jean Dupont\AppData\Local\x\logs\pl.log""#
        );
    }
}
