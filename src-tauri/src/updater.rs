//! La mise à jour automatique, avec le plugin officiel `tauri-plugin-updater`.
//!
//! Uniquement si l'option « mise à jour automatique » est cochée (options
//! avancées, désactivée par défaut).
//!
//! 1. Au lancement, on demande à GitHub le fichier `latest.json` de la
//!    dernière version publiée (adresse dans tauri.conf.json).
//! 2. S'il annonce une version plus récente, on la télécharge en arrière-plan.
//!    Le plugin vérifie sa signature avec la clé publique de tauri.conf.json :
//!    seule une version signée avec notre clé privée peut être installée.
//! 3. On prévient l'interface (événement `update-ready`), qui propose de
//!    redémarrer. On n'installe jamais sans l'accord de l'utilisateur :
//!    l'installation ferme l'application, ce qui serait gênant en pleine partie.
//!
//! En développement (`npm run tauri dev`), rien n'est vérifié.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

/// Une mise à jour téléchargée et vérifiée, prête à être installée.
struct ReadyUpdate {
    update: Update,
    bytes: Vec<u8>,
}

/// La mise à jour en attente, s'il y en a une. Confiée à Tauri avec `manage`.
#[derive(Default)]
pub struct PendingUpdate {
    ready: Mutex<Option<ReadyUpdate>>,
    /// Vrai pendant une vérification. `AtomicBool` : un booléen que plusieurs
    /// threads peuvent changer sans `Mutex`.
    checking: Arc<AtomicBool>,
}

/// Une vérification en cours. Quand cette valeur est détruite, à la fin de la
/// vérification (réussie ou non), `drop` permet d'en lancer une autre.
struct Check(Arc<AtomicBool>);

impl Drop for Check {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

impl PendingUpdate {
    /// Commence une vérification, ou rend `None` s'il y en a déjà une :
    /// inutile de télécharger deux fois la même version.
    fn begin_check(&self) -> Option<Check> {
        // `swap` écrit `true` et rend l'ancienne valeur, d'un seul coup.
        let busy = self.checking.swap(true, Ordering::Acquire);
        (!busy).then(|| Check(self.checking.clone()))
    }
}

/// Lance la vérification en arrière-plan, sans bloquer le démarrage.
pub fn check_in_background(app: &AppHandle) {
    // `cfg!(debug_assertions)` est vrai en développement, faux dans la
    // version installée.
    if cfg!(debug_assertions) {
        return;
    }
    // Option désactivée (par défaut) : on ne contacte pas internet.
    if !crate::lock(&app.state::<crate::AppState>().config)
        .advanced
        .auto_update
    {
        return;
    }
    // Une mise à jour est déjà prête : inutile de la retélécharger.
    if ready_version(app).is_some() {
        return;
    }
    let Some(check) = app.state::<PendingUpdate>().begin_check() else {
        return;
    };
    let app = app.clone();
    // `async_runtime::spawn` exécute la tâche sur un autre thread : le
    // téléchargement ne ralentit ni l'interface ni le clavier.
    tauri::async_runtime::spawn(async move {
        let _check = check; // gardée jusqu'à la fin de la tâche
                            // Sans réseau ou sans nouvelle version, on ne dit rien : on
                            // réessaiera au prochain lancement.
        if let Err(error) = check_and_download(&app).await {
            crate::crash_log::write(&format!("Mise à jour impossible : {error}"));
        }
    });
}

/// Vérifie, télécharge et met de côté la nouvelle version s'il y en a une.
async fn check_and_download(app: &AppHandle) -> tauri_plugin_updater::Result<()> {
    let Some(update) = app.updater()?.check().await? else {
        return Ok(()); // déjà à jour
    };
    // Les deux fonctions vides : on pourrait y suivre l'avancement du
    // téléchargement, inutile ici.
    let bytes = update.download(|_, _| {}, || {}).await?;
    let version = update.version.clone();
    *crate::lock(&app.state::<PendingUpdate>().ready) = Some(ReadyUpdate { update, bytes });
    let _ = app.emit("update-ready", version);
    Ok(())
}

/// Le numéro de la version prête à être installée, s'il y en a une.
pub fn ready_version(app: &AppHandle) -> Option<String> {
    crate::lock(&app.state::<PendingUpdate>().ready)
        .as_ref()
        .map(|ready| ready.update.version.clone())
}

/// Installe la version téléchargée. Sous Windows, l'installateur se lance,
/// l'application se ferme, puis elle est relancée une fois la mise à jour
/// installée.
pub fn install(app: &AppHandle) -> Result<(), String> {
    install_from(&app.state::<PendingUpdate>().ready, |ready| {
        ready
            .update
            .install(&ready.bytes)
            .map_err(|e| e.to_string())
    })
}

/// Installe ce qui attend dans `slot`, sans l'en retirer : si l'installation
/// échoue, on peut réessayer sans tout retélécharger.
fn install_from<T>(
    slot: &Mutex<Option<T>>,
    install: impl FnOnce(&T) -> Result<(), String>,
) -> Result<(), String> {
    let ready = crate::lock(slot);
    install(ready.as_ref().ok_or("Aucune mise à jour prête.")?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_install_can_be_retried() {
        let slot = Mutex::new(Some("0.6.0"));
        assert_eq!(
            install_from(&slot, |_| Err("disque plein".into())),
            Err("disque plein".into())
        );
        assert_eq!(install_from(&slot, |_| Ok(())), Ok(()));
    }

    #[test]
    fn nothing_to_install() {
        let slot: Mutex<Option<&str>> = Mutex::new(None);
        assert!(install_from(&slot, |_| Ok(())).is_err());
    }

    #[test]
    fn one_check_at_a_time() {
        let pending = PendingUpdate::default();
        let first = pending.begin_check();
        assert!(first.is_some());
        assert!(pending.begin_check().is_none());
        // Finie (ou en échec) : on peut vérifier à nouveau.
        drop(first);
        assert!(pending.begin_check().is_some());
    }
}
