//! Les classes de Dofus : leur clé (le nom de leur image dans
//! `public/classes/`), leur nom affiché, et les façons courantes de les
//! écrire (« Elio », « Hupper », « rogue »...). Logique pure et testée.
//!
//! La même liste existe côté interface (`src/classes.ts`) pour les symboles.

/// (clé, nom affiché) des 19 classes.
pub const CLASSES: [(&str, &str); 19] = [
    ("feca", "Féca"),
    ("osamodas", "Osamodas"),
    ("enutrof", "Enutrof"),
    ("sram", "Sram"),
    ("xelor", "Xélor"),
    ("ecaflip", "Ecaflip"),
    ("eniripsa", "Eniripsa"),
    ("iop", "Iop"),
    ("cra", "Crâ"),
    ("sadida", "Sadida"),
    ("sacrieur", "Sacrieur"),
    ("pandawa", "Pandawa"),
    ("roublard", "Roublard"),
    ("zobal", "Zobal"),
    ("steamer", "Steamer"),
    ("eliotrope", "Eliotrope"),
    ("huppermage", "Huppermage"),
    ("ouginak", "Ouginak"),
    ("forgelance", "Forgelance"),
];

/// Autres écritures → clé : noms anglais du jeu, puis abréviations.
const ALIASES: [(&str, &str); 20] = [
    ("sacrier", "sacrieur"),
    ("rogue", "roublard"),
    ("masqueraider", "zobal"),
    ("foggernaut", "steamer"),
    ("elio", "eliotrope"),
    ("enu", "enutrof"),
    ("hupper", "huppermage"),
    ("huppe", "huppermage"),
    ("panda", "pandawa"),
    ("sadi", "sadida"),
    ("osa", "osamodas"),
    ("eca", "ecaflip"),
    ("eni", "eniripsa"),
    ("steam", "steamer"),
    ("roub", "roublard"),
    ("ougi", "ouginak"),
    ("forge", "forgelance"),
    ("sacri", "sacrieur"),
    ("xel", "xelor"),
    ("zob", "zobal"),
];

/// Ramène un texte à ses lettres et chiffres, en minuscules et sans accents :
/// « Xélor », « XELOR » et « xelor » donnent tous « xelor ».
pub fn fold(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            other => other,
        })
        // Retire aussi les accents écrits à part (« e » suivi de « ´ »).
        .filter(char::is_ascii_alphanumeric)
        .collect()
}

/// La clé d'une classe, d'après son nom ou une abréviation.
pub fn find(text: &str) -> Option<&'static str> {
    let folded = fold(text);
    let known = CLASSES.iter().map(|(key, _)| (*key, *key));
    known
        .chain(ALIASES)
        .find(|(written, _)| *written == folded)
        .map(|(_, key)| key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_abbreviations_are_found() {
        assert_eq!(find("Élio"), Some("eliotrope"));
        assert_eq!(find("HUPPER"), Some("huppermage"));
        assert_eq!(find("crâ"), Some("cra"));
        assert_eq!(find("Rogue"), Some("roublard"));
        assert_eq!(find("Xélor"), Some("xelor"));
        assert_eq!(find("Dard"), None);
        assert_eq!(find(""), None);
    }

    #[test]
    fn combining_accents_are_removed() {
        // « é » écrit en deux caractères : la lettre, puis son accent.
        assert_eq!(fold("Xe\u{301}lor !"), "xelor");
    }

    #[test]
    fn every_class_has_its_picture_and_name() {
        assert_eq!(CLASSES.len(), 19);
        for (key, name) in CLASSES {
            let path = format!("{}/../public/classes/{key}.png", env!("CARGO_MANIFEST_DIR"));
            assert!(std::path::Path::new(&path).exists(), "{path}");
            assert_eq!(find(name), Some(key));
        }
    }
}
