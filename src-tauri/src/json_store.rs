//! Lire et écrire un fichier JSON sans risquer de perdre ce qu'il contient.
//! Sert à la séance de PL et aux plans de combat.

use serde::{de::DeserializeOwned, Serialize};
use std::fs;
use std::path::Path;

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
        crate::crash_log::write(&format!(
            "{} illisible, mis de côté : {error}",
            path.display()
        ));
        let _ = fs::rename(path, path.with_extension("bad.json"));
        T::default()
    })
}

/// Enregistre une valeur en JSON. On écrit d'abord un fichier temporaire,
/// puis on le renomme : un plantage pendant l'écriture laisse l'ancien
/// fichier intact au lieu d'un fichier à moitié écrit.
///
/// # Errors
///
/// Le message de l'erreur d'écriture.
pub fn save<T: Serialize>(value: &T, path: &Path) -> Result<(), String> {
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
    fn corrupt_file_is_set_aside() {
        let dir = temp_dir("corrupt");
        let path = dir.join("combat-plans.json");
        fs::write(&path, "{pas du json").unwrap();
        assert_eq!(load::<Book>(&path), Book::default());
        let aside = fs::read_to_string(dir.join("combat-plans.bad.json")).unwrap();
        assert_eq!(aside, "{pas du json");
    }
}
