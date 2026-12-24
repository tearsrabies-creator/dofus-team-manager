//! La liste des fenêtres de jeu, telle qu'on la montre à l'utilisateur : ce que
//! Windows sait (`game_windows`), complété par ses choix (`config`).

use serde::Serialize;

use crate::{game_windows, lock, navigation, AppState};

/// Une fenêtre de jeu telle qu'on l'envoie à l'interface.
///
/// `Serialize` la convertit en objet JSON ; `rename_all = "camelCase"` écrit
/// les noms de champs à la façon JavaScript (`class_name` devient `className`).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameWindow {
    /// Identifiant Windows, pour l'activer depuis l'interface.
    pub id: isize,
    /// La clé qui sert dans la configuration : le nom du personnage, ou un
    /// identifiant provisoire si la fenêtre n'est pas encore connectée.
    pub key: String,
    pub character: Option<String>,
    pub class_name: Option<String>,
    pub title: String,
    pub selected: bool,
    /// Vrai si c'est la fenêtre au premier plan.
    pub active: bool,
    /// Vrai si ce personnage porte la couronne (le chef de groupe).
    pub leader: bool,
    /// Sa position dans la liste de navigation (1, 2, 3...) si elle est cochée.
    pub number: Option<usize>,
}

/// Rassemble les fenêtres Dofus ouvertes, triées dans l'ordre choisi, avec
/// leur état (cochée, active, chef, numéro). Ajoute au passage les nouveaux
/// personnages à la configuration (et l'enregistre si elle a changé).
pub fn collect(state: &AppState) -> Vec<GameWindow> {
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
