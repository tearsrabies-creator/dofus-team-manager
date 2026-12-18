//! Où vit la séance de PL sur le disque, et le journal `pl.log`.
//!
//! - La séance : `%APPDATA%\com.dofusteammanager.desktop\pl-session.json`,
//!   réécrite à chaque action : une séance en cours survit à une fermeture
//!   ou à un plantage.
//! - Le journal : `%LOCALAPPDATA%\com.dofusteammanager.desktop\logs\pl.log`,
//!   à côté de `crash.log`, en ajout seul (il garde toutes les séances).

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

use crate::pl::{Entry, Session};

/// Lit la séance enregistrée. Fichier absent : séance vide. Fichier
/// illisible : il est mis de côté (`pl-session.bad.json`, pour pouvoir le
/// récupérer à la main) et on repart d'une séance vide plutôt que de bloquer
/// le démarrage.
pub fn load(path: &Path) -> Session {
    let parsed = match fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text).map_err(|e| e.to_string()),
        // Pas encore de séance enregistrée : rien à mettre de côté.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Session::default();
        }
        // Illisible (pas du texte UTF-8...) : à mettre de côté aussi, sinon
        // le prochain enregistrement l'écraserait.
        Err(error) => Err(error.to_string()),
    };
    parsed.unwrap_or_else(|error| {
        crate::crash_log::write(&format!("Séance de PL illisible, mise de côté : {error}"));
        let _ = fs::rename(path, path.with_file_name("pl-session.bad.json"));
        Session::default()
    })
}

/// Enregistre la séance. On écrit d'abord un fichier temporaire, puis on le
/// renomme : un plantage pendant l'écriture laisse l'ancien fichier intact
/// au lieu d'un fichier à moitié écrit.
///
/// # Errors
///
/// Le message de l'erreur d'écriture.
pub fn save(session: &Session, path: &Path) -> Result<(), String> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(session).map_err(|e| e.to_string())?;
    let temp = path.with_extension("json.tmp");
    fs::write(&temp, text).map_err(|e| e.to_string())?;
    fs::rename(&temp, path).map_err(|e| e.to_string())
}

/// Le texte d'une entrée dans `pl.log` : la date, le titre et le détail sur
/// une ligne, puis une ligne par client.
pub fn format_entry(entry: &Entry) -> String {
    let mut text = format!("[{}] {}", entry.at, entry.title);
    if !entry.detail.is_empty() {
        text.push(' ');
        text.push_str(&entry.detail);
    }
    text.push('\n');
    for line in &entry.lines {
        text.push_str("    • ");
        text.push_str(line);
        text.push('\n');
    }
    text
}

/// Ajoute une entrée à `pl.log`. N'échoue jamais : un journal impossible à
/// écrire ne doit pas empêcher de compter les combats.
pub fn append_log(entry: &Entry, path: &Path) {
    if let Some(folder) = path.parent() {
        let _ = fs::create_dir_all(folder);
    }
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = file.write_all(format_entry(entry).as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pl::{EntryKind, PlAction};
    use std::path::PathBuf;

    /// Un dossier vide, propre à chaque test.
    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("dtm-pl-store-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("dossier temporaire");
        dir
    }

    fn entry(detail: &str, lines: &[&str]) -> Entry {
        Entry {
            at: "2026-12-18 14:10:43".into(),
            kind: EntryKind::Fight,
            title: "Fin de combat".into(),
            detail: detail.into(),
            lines: lines.iter().map(ToString::to_string).collect(),
        }
    }

    #[test]
    fn format_entry_matches_log_format() {
        let e = entry(
            "— reste :",
            &["Tartenpion : 4 combats", "Bidule : 0 combat"],
        );
        assert_eq!(
            format_entry(&e),
            "[2026-12-18 14:10:43] Fin de combat — reste :\n    • Tartenpion : 4 combats\n    • Bidule : 0 combat\n"
        );
    }

    #[test]
    fn format_entry_without_detail() {
        let mut e = entry(
            "",
            &["Tartenpion : 5 combats à 10\u{202F}000 k (50\u{202F}000 k)"],
        );
        e.title = "Nouveau client".into();
        assert_eq!(
            format_entry(&e),
            "[2026-12-18 14:10:43] Nouveau client\n    • Tartenpion : 5 combats à 10\u{202F}000 k (50\u{202F}000 k)\n"
        );
    }

    #[test]
    fn save_then_load_roundtrip() {
        let dir = temp_dir("roundtrip");
        let path = dir.join("pl-session.json");
        let mut session = Session::default();
        session
            .apply(
                PlAction::AddClient {
                    name: "A".into(),
                    count: 5,
                    price: Some(8_000),
                },
                "2026-12-18 14:00:00",
            )
            .expect("action valide");
        session
            .apply(PlAction::Fight, "2026-12-18 14:01:00")
            .expect("action valide");
        save(&session, &path).expect("écriture");
        assert_eq!(load(&path), session);
    }

    #[test]
    fn missing_file_gives_empty_session() {
        let dir = temp_dir("missing");
        assert_eq!(load(&dir.join("pl-session.json")), Session::default());
    }

    #[test]
    fn corrupt_file_is_set_aside() {
        let dir = temp_dir("corrupt");
        let path = dir.join("pl-session.json");
        fs::write(&path, "{pas du json").expect("écriture");
        assert_eq!(load(&path), Session::default());
        assert!(dir.join("pl-session.bad.json").exists());
    }

    #[test]
    fn unreadable_text_is_set_aside() {
        // Pas de l'UTF-8 valide : illisible sans même être du JSON.
        let dir = temp_dir("not-utf8");
        let path = dir.join("pl-session.json");
        fs::write(&path, [0xff, 0xfe, 0x00, 0x7b]).expect("écriture");
        assert_eq!(load(&path), Session::default());
        assert!(dir.join("pl-session.bad.json").exists());
    }

    #[test]
    fn append_log_adds_entries() {
        let dir = temp_dir("append");
        let path = dir.join("logs").join("pl.log");
        append_log(&entry("— reste :", &["A : 1 combat"]), &path);
        append_log(&entry("— reste :", &["A : 0 combat"]), &path);
        let text = fs::read_to_string(&path).expect("lecture");
        assert_eq!(text.matches("Fin de combat").count(), 2);
    }
}
