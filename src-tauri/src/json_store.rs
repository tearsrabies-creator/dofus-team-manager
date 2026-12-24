//! Lire et écrire un fichier JSON sans risquer de perdre ce qu'il contient.
//! Sert aux réglages, à la séance de PL et aux plans de combat.

use serde::{de::DeserializeOwned, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

/// Les fichiers qu'on n'a pu ni lire ni mettre de côté (verrouillés par un
/// antivirus, une sauvegarde...) : les écraser perdrait leur contenu.
static PROTECTED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Lit un fichier JSON. Fichier absent : valeur par défaut. Fichier
/// illisible : il est mis de côté (`nom.bad.json`, pour pouvoir le récupérer
/// à la main) et on repart de la valeur par défaut plutôt que de bloquer le
/// démarrage.
pub fn load<T: DeserializeOwned + Default>(path: &Path) -> T {
    let parsed = match fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text).map_err(|e| e.to_string()),
        // Rien d'enregistré pour l'instant : rien à mettre de côté.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return T::default(),
        // Illisible (pas du texte UTF-8...) : à mettre de côté aussi, sinon
        // le prochain enregistrement l'écraserait.
        Err(error) => Err(error.to_string()),
    };
    parsed.unwrap_or_else(|error| {
        crate::crash_log::write(&format!("{} illisible : {error}", path.display()));
        if fs::rename(path, path.with_extension("bad.json")).is_err() {
            let mut protected = PROTECTED.lock().unwrap_or_else(PoisonError::into_inner);
            protected.push(path.into());
        }
        T::default()
    })
}

/// Enregistre une valeur en JSON. On écrit d'abord un fichier temporaire,
/// puis on le renomme : un plantage pendant l'écriture laisse l'ancien
/// fichier intact au lieu d'un fichier à moitié écrit.
///
/// # Errors
///
/// Le message de l'erreur d'écriture. Refuse aussi d'écraser un fichier que
/// `load` n'a pu ni lire ni mettre de côté.
pub fn save<T: Serialize>(value: &T, path: &Path) -> Result<(), String> {
    let protected = PROTECTED.lock().unwrap_or_else(PoisonError::into_inner);
    if protected.iter().any(|p| p == path) {
        return Err(
            "le fichier était utilisé par un autre programme au démarrage. \
             Relancez l'application pour retrouver son contenu."
                .into(),
        );
    }
    drop(protected);
    // L'opérateur `?` arrête la fonction et renvoie l'erreur si une étape échoue.
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    let temp = path.with_extension("json.tmp");
    fs::write(&temp, text).map_err(|e| e.to_string())?;
    fs::rename(&temp, path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::Book;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("dtm-json-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("dossier temporaire");
        dir
    }

    #[test]
    fn book_roundtrip() {
        let path = temp_dir("book").join("combat-plans.json");
        let mut book = Book::default();
        let plan = book.create("Test");
        let role = book.add_role(plan, "cra").unwrap();
        book.set_actions(plan, 2, Some(role), vec!["A".into()])
            .unwrap();
        save(&book, &path).unwrap();
        assert_eq!(load::<Book>(&path), book);
    }

    #[test]
    fn locked_file_is_never_overwritten() {
        use std::os::windows::fs::OpenOptionsExt;
        let path = temp_dir("locked").join("combat-plans.json");
        fs::write(&path, "mes plans").unwrap();
        // Un antivirus ou une sauvegarde garde le fichier pour lui seul.
        let lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&path)
            .unwrap();
        assert_eq!(load::<Book>(&path), Book::default());
        drop(lock);
        assert!(save(&Book::default(), &path).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "mes plans");
    }

    #[test]
    fn corrupt_file_is_set_aside() {
        let dir = temp_dir("corrupt");
        let path = dir.join("combat-plans.json");
        fs::write(&path, "{pas du json").unwrap();
        assert_eq!(load::<Book>(&path), Book::default());
        let aside = fs::read_to_string(dir.join("combat-plans.bad.json")).unwrap();
        assert_eq!(aside, "{pas du json");
    }
}
