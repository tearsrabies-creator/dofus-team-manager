//! La configuration enregistrée sur le disque : ordre des fenêtres, fenêtres
//! cochées, chef de groupe et raccourcis clavier.
//!
//! Elle est stockée en JSON dans le dossier de configuration de l'application,
//! sous Windows : `%APPDATA%\com.dofusteammanager.desktop\config.json`.
//! On peut l'ouvrir avec un éditeur de texte pour voir à quoi elle ressemble.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

use crate::{classes, json_store};

/// `Serialize` / `Deserialize` (fournis par serde) savent convertir cette
/// structure en JSON et inversement, champ par champ.
/// `#[serde(default)]` : si un champ manque dans le fichier (ancienne version
/// par exemple), on prend sa valeur par défaut au lieu de tout refuser.
/// `#[serde(alias = "...")]` : accepte aussi l'ancien nom (français) du champ,
/// pour relire les fichiers écrits par les premières versions.
/// `Clone` permet de faire une copie complète avec `.clone()`.
/// `Default` : la configuration vide, quand il n'y a pas encore de fichier ;
/// chaque champ prend sa propre valeur par défaut.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Tous les personnages déjà vus, dans l'ordre choisi par l'utilisateur.
    /// On garde aussi ceux qui ne sont pas connectés en ce moment, pour
    /// retrouver le même ordre à la prochaine session.
    #[serde(alias = "ordre")]
    pub order: Vec<String>,
    /// Les personnages cochés, entre lesquels on navigue avec les raccourcis.
    pub selection: Vec<String>,
    /// Le personnage qui porte la couronne : le chef de groupe, celui qui
    /// invite les autres. Il n'y en a qu'un : `None` tant qu'aucune couronne
    /// n'est posée.
    #[serde(alias = "chef")]
    pub leader: Option<String>,
    #[serde(alias = "raccourcis")]
    pub shortcuts: Shortcuts,
    pub advanced: Advanced,
    /// La classe de chaque personnage déjà vu (personnage → clé de classe,
    /// voir classes.rs), pour les plans de combat.
    pub classes: BTreeMap<String, String>,
    /// Les parties facultatives affichées. Un fichier d'avant ce réglage
    /// garde le PL, que tout le monde voyait.
    #[serde(default = "Features::before_the_choice")]
    pub features: Features,
}

/// Les parties facultatives de l'application, en plus de la gestion de
/// l'équipe. Décochées (le cas d'une première installation), elles sont
/// cachées et ne font rien ; leurs données restent sur le disque.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Features {
    /// Les séances de PL.
    pub pl: bool,
    /// Les plans de combat.
    pub combat: bool,
}

impl Features {
    fn before_the_choice() -> Self {
        Features {
            pl: true,
            combat: false,
        }
    }
}

/// Les réglages avancés.
/// `rename_all = "camelCase"` : en JSON, `distinguish_sides` s'écrit
/// `distinguishSides`, à la façon JavaScript.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Advanced {
    /// Distinguer les touches gauche et droite (Ctrl, Maj, Alt, Win) dans les
    /// raccourcis. Utilise un crochet clavier au lieu des raccourcis Windows.
    pub distinguish_sides: bool,
    /// Chercher et télécharger les nouvelles versions au lancement (voir
    /// updater.rs). Désactivé par défaut : rien n'est demandé à internet
    /// tant que l'utilisateur ne l'a pas choisi.
    pub auto_update: bool,
}

/// Les raccourcis, écrits comme « Control+Tab » ou « Alt+Digit1 ».
/// Un texte vide veut dire « pas de raccourci ».
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Shortcuts {
    #[serde(alias = "suivante")]
    pub next: String,
    #[serde(alias = "precedente")]
    pub previous: String,
    /// L'interrupteur : coupe ou réactive tous les autres raccourcis.
    pub toggle: String,
    /// Raccourci optionnel propre à chaque personnage : nom → raccourci.
    /// Un `BTreeMap` est un dictionnaire (clé → valeur) dont les clés restent
    /// triées : le fichier JSON garde ainsi toujours le même ordre.
    /// En JSON, il s'écrit comme un objet : `{ "Joueur1": "Alt+Digit1" }`.
    #[serde(alias = "personnages")]
    pub characters: BTreeMap<String, String>,
    /// « Combat terminé » d'une séance de PL (voir pl.rs). Vide par défaut.
    /// `rename` : en JSON, `plFight`, à la façon JavaScript.
    #[serde(rename = "plFight")]
    pub pl_fight: String,
    /// Tour suivant / précédent d'un combat (voir `combat_turns.rs`). Vides
    /// par défaut.
    #[serde(rename = "combatNext")]
    pub combat_next: String,
    #[serde(rename = "combatPrevious")]
    pub combat_previous: String,
}

// `impl Default for ...` écrit à la main : contrairement aux autres
// structures, les raccourcis par défaut ne sont pas vides.
impl Default for Shortcuts {
    fn default() -> Self {
        Shortcuts {
            next: "Control+Tab".into(),
            previous: "Control+Shift+Tab".into(),
            toggle: String::new(),
            characters: BTreeMap::new(),
            pl_fight: String::new(),
            combat_next: String::new(),
            combat_previous: String::new(),
        }
    }
}

impl Config {
    /// Lit la configuration depuis `path`. Si le fichier n'existe pas, on part
    /// de la configuration par défaut ; s'il est illisible aussi, mais il est
    /// gardé de côté (voir `json_store.rs`).
    /// Les champs inconnus (venant d'une ancienne version) sont ignorés.
    pub fn load(path: &Path) -> Config {
        json_store::load(path)
    }

    /// Lit la configuration depuis `path` ; si elle n'existe pas encore,
    /// reprend celle de `previous` (le fichier d'un ancien nom de
    /// l'application) et l'enregistre au nouvel emplacement. Ainsi, un
    /// changement de nom ne fait perdre aucun réglage.
    pub fn load_or_migrate(path: &Path, previous: &Path) -> Config {
        if !path.exists() && previous.exists() {
            let config = Config::load(previous);
            // En cas d'échec, on garde quand même la configuration lue : elle
            // sera écrite au nouvel emplacement à la prochaine modification.
            let _ = config.save(path);
            return config;
        }
        Config::load(path)
    }

    /// Écrit la configuration dans `path` (en créant le dossier si besoin).
    pub fn save(&self, path: &Path) -> Result<(), String> {
        json_store::save(self, path)
    }

    /// Ajoute à l'ordre et à la sélection les personnages jamais vus.
    /// Un nouveau personnage est donc coché par défaut ; on peut le décocher.
    /// Rend `true` si quelque chose a changé (il faudra alors enregistrer).
    pub fn add_new_characters(&mut self, characters: &[String]) -> bool {
        let mut changed = false;
        for name in characters {
            if !self.order.contains(name) {
                self.order.push(name.clone());
                self.selection.push(name.clone());
                changed = true;
            }
        }
        changed
    }

    /// Retient la classe d'un personnage, lue dans le titre de sa fenêtre.
    /// Rend `true` si c'est nouveau ; une classe inconnue est ignorée.
    pub fn learn_class(&mut self, character: &str, class_name: &str) -> bool {
        let Some(class) = classes::find(class_name) else {
            return false;
        };
        let before = self.classes.insert(character.into(), class.into());
        before.as_deref() != Some(class)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn new_characters_added_and_selected() {
        let mut config = Config {
            order: vec!["Joueur1".into()],
            ..Default::default()
        };
        let changed = config.add_new_characters(&["Joueur1".into(), "Joueur-2".into()]);
        assert!(changed);
        assert_eq!(
            config.order,
            vec!["Joueur1".to_string(), "Joueur-2".to_string()]
        );
        assert_eq!(config.selection, vec!["Joueur-2".to_string()]);
        // Une deuxième fois, rien ne change.
        assert!(!config.add_new_characters(&["Joueur-2".into()]));
    }

    #[test]
    fn previous_config_migrated_once() {
        // Un dossier de travail temporaire, propre à ce test.
        let folder = std::env::temp_dir().join(format!("dtm-test-{}", std::process::id()));
        let previous = folder.join("ancien").join("config.json");
        let path = folder.join("nouveau").join("config.json");
        let old = Config {
            leader: Some("Joueur1".into()),
            ..Default::default()
        };
        old.save(&previous).unwrap();

        // Pas encore de nouvelle configuration : on reprend l'ancienne...
        let migrated = Config::load_or_migrate(&path, &previous);
        assert_eq!(migrated.leader.as_deref(), Some("Joueur1"));
        assert!(path.exists());
        // ... puis, la fois suivante, c'est la nouvelle qui compte.
        let newer = Config {
            leader: Some("Joueur-2".into()),
            ..Default::default()
        };
        newer.save(&path).unwrap();
        let reloaded = Config::load_or_migrate(&path, &previous);
        assert_eq!(reloaded.leader.as_deref(), Some("Joueur-2"));

        let _ = fs::remove_dir_all(folder);
    }

    #[test]
    fn auto_update_off_by_default() {
        assert!(!Config::default().advanced.auto_update);
        // Un fichier écrit avant l'existence de l'option la laisse désactivée.
        let config: Config =
            serde_json::from_str(r#"{ "advanced": { "distinguishSides": true } }"#).unwrap();
        assert!(!config.advanced.auto_update);
    }

    #[test]
    fn partial_json_filled_with_defaults() {
        let config: Config = serde_json::from_str(r#"{ "order": ["Joueur1"] }"#).unwrap();
        assert_eq!(config.order, vec!["Joueur1".to_string()]);
        assert_eq!(config.shortcuts.next, "Control+Tab");
    }

    #[test]
    fn pl_fight_shortcut_read_and_defaulted() {
        let old: Config = serde_json::from_str(r#"{ "shortcuts": { "next": "F2" } }"#).unwrap();
        assert_eq!(old.shortcuts.pl_fight, "");
        let new: Config =
            serde_json::from_str(r#"{ "shortcuts": { "plFight": "Control+Alt+KeyF" } }"#).unwrap();
        assert_eq!(new.shortcuts.pl_fight, "Control+Alt+KeyF");
        let text = serde_json::to_string(&new).unwrap();
        assert!(text.contains(r#""plFight":"Control+Alt+KeyF""#));
    }

    #[test]
    fn existing_config_keeps_pl() {
        // Un fichier d'avant ce réglage : personne ne perd l'onglet PL.
        let old: Config = serde_json::from_str(r#"{ "order": ["Joueur1"] }"#).unwrap();
        assert!(old.features.pl);
        assert!(!old.features.combat);
        let chosen: Config = serde_json::from_str(r#"{ "features": { "combat": true } }"#).unwrap();
        assert!(!chosen.features.pl);
        assert!(chosen.features.combat);
    }

    #[test]
    fn new_install_starts_with_the_team_only() {
        let config = Config::load(Path::new("C:/ce/fichier/n-existe-pas.json"));
        assert_eq!(config.features, Features::default());
        assert!(!config.features.pl && !config.features.combat);
    }

    #[test]
    fn combat_shortcuts_default_to_empty() {
        let old: Config = serde_json::from_str(r#"{ "shortcuts": { "next": "F2" } }"#).unwrap();
        assert_eq!(old.shortcuts.combat_next, "");
        assert_eq!(old.shortcuts.combat_previous, "");
        let new: Config =
            serde_json::from_str(r#"{ "shortcuts": { "combatNext": "F3" } }"#).unwrap();
        assert_eq!(new.shortcuts.combat_next, "F3");
    }

    #[test]
    fn learn_class_reports_changes() {
        // Un fichier d'avant ce réglage se charge.
        let mut config: Config = serde_json::from_str(r#"{ "order": ["Joueur1"] }"#).unwrap();
        assert!(config.learn_class("Joueur1", "Xélor"));
        assert_eq!(config.classes["Joueur1"], "xelor");
        assert!(!config.learn_class("Joueur1", "Xélor"));
        assert!(!config.learn_class("Joueur1", "Dofus Retro v1.47"));
    }

    #[test]
    fn french_keys_from_older_versions_accepted() {
        let text = r#"{
            "ordre": ["Joueur1"], "chef": "Joueur1",
            "raccourcis": { "suivante": "F2", "personnages": { "Joueur1": "F5" }, "numeros": ["F9"] }
        }"#;
        let config: Config = serde_json::from_str(text).unwrap();
        assert_eq!(config.order, vec!["Joueur1".to_string()]);
        assert_eq!(config.leader.as_deref(), Some("Joueur1"));
        assert_eq!(config.shortcuts.next, "F2");
        assert_eq!(
            config
                .shortcuts
                .characters
                .get("Joueur1")
                .map(String::as_str),
            Some("F5")
        );
    }

    /// Un dossier vide, propre à un test.
    fn temp_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("dtm-config-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn corrupt_config_is_set_aside() {
        let dir = temp_dir("corrupt");
        let path = dir.join("config.json");
        fs::write(&path, r#"{ "order": ["Joueur1""#).unwrap();
        let config = Config::load(&path);
        assert!(config.order.is_empty());
        // L'enregistrement suivant n'efface pas ce qu'on peut récupérer.
        config.save(&path).unwrap();
        let aside = fs::read_to_string(dir.join("config.bad.json")).unwrap();
        assert_eq!(aside, r#"{ "order": ["Joueur1""#);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn locked_config_is_never_overwritten() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = temp_dir("locked");
        let path = dir.join("config.json");
        fs::write(&path, r#"{ "order": ["Joueur1"] }"#).unwrap();
        // Un antivirus ou une sauvegarde garde le fichier pour lui seul.
        let lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&path)
            .unwrap();
        let config = Config::load(&path);
        drop(lock);
        assert!(config.save(&path).is_err());
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            r#"{ "order": ["Joueur1"] }"#
        );
        let _ = fs::remove_dir_all(dir);
    }
}
