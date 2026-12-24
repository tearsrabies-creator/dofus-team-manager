//! Les plans de combat dans l'application : les actions demandées par
//! l'interface, l'enregistrement, et l'état envoyé aux fenêtres.
//!
//! Comme pour le PL, Rust est propriétaire des données : l'onglet et le
//! bandeau envoient des actions (`combat_apply`) et redessinent l'état reçu
//! avec l'événement `combat-changed`.
//!
//! Les plans sont dans `combat-plans.json` et le combat en cours dans
//! `combat-session.json`, à côté de `config.json`.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::time::Instant;
use tauri::{AppHandle, Emitter, Manager};

use crate::combat::{Book, Character, Plan, UNKNOWN_PLAN};
use crate::combat_turns::{Check, Fight};
use crate::{
    combat_notes, combat_share, crash_log, game_windows, json_store, navigation, window_list,
    AppState,
};

/// Les plans et le combat en cours.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Combat {
    pub book: Book,
    pub fight: Fight,
}

/// Ce que l'interface (ou un raccourci) demande de faire.
/// `rename_all` ne renomme que les actions ; `rename_all_fields` s'occupe de
/// leurs champs (`plan_id` s'écrit `planId` en JSON).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum CombatAction {
    CreatePlan {
        name: String,
    },
    CreateFromNotes {
        name: String,
        text: String,
    },
    SelectPlan {
        plan_id: u64,
    },
    RenamePlan {
        plan_id: u64,
        name: String,
    },
    DuplicatePlan {
        plan_id: u64,
    },
    DeletePlan {
        plan_id: u64,
    },
    AddRole {
        plan_id: u64,
        class: String,
    },
    RemoveRole {
        role_id: u64,
    },
    MoveRole {
        role_id: u64,
        to: usize,
    },
    RenameRole {
        role_id: u64,
        name: String,
    },
    LinkRole {
        role_id: u64,
        character: Option<String>,
    },
    /// Remplace une case ; `role_id` absent : les consignes pour tous.
    SetActions {
        plan_id: u64,
        turn: u32,
        role_id: Option<u64>,
        lines: Vec<String>,
    },
    AddTurn {
        plan_id: u64,
    },
    ImportNotes {
        plan_id: u64,
        text: String,
    },
    ImportPlan {
        text: String,
    },
    SetActive {
        active: bool,
    },
    SetAuto {
        auto: bool,
    },
    NextTurn,
    PreviousTurn,
    NewFight,
    ToggleCheck {
        turn: u32,
        role_id: u64,
        index: usize,
    },
}

impl Combat {
    /// Choisit un plan. En changer recommence le combat.
    fn select(&mut self, plan: u64) {
        if self.fight.plan != Some(plan) {
            self.fight.plan = Some(plan);
            self.fight.restart();
        }
    }

    /// La fenêtre Dofus de `character` est passée au premier plan (`None` :
    /// une fenêtre pas encore connectée). `own` : à la demande de
    /// l'application, ce n'est donc pas un début de tour.
    fn focus(&mut self, character: Option<&str>, team: &[Character], own: bool) {
        let Some(plan) = self.fight.plan.and_then(|id| self.book.plan(id)) else {
            return;
        };
        let mine = plan.assign(team);
        let role = mine
            .iter()
            .find(|(_, name)| Some(name.as_str()) == character)
            .map(|(role, _)| *role);
        if own {
            self.fight.visit(role);
        } else {
            self.fight.focus(plan, role, character);
        }
    }

    /// Les actions d'une case, pour savoir si une modification change
    /// vraiment quelque chose.
    fn cell(&self, plan: u64, turn: u32, role: u64) -> Option<Vec<String>> {
        let index = usize::try_from(turn).ok()?.checked_sub(1)?;
        let turn = self.book.plan(plan)?.turns.get(index)?;
        turn.actions.get(&role).cloned()
    }

    /// Applique une action. Rend les lignes de notes illisibles, s'il y en a.
    ///
    /// # Errors
    ///
    /// Un message à afficher ; les données peuvent alors être à moitié
    /// modifiées : l'appelant travaille sur une copie (voir `apply` plus bas).
    pub fn apply(&mut self, action: CombatAction) -> Result<Vec<String>, String> {
        let mut unreadable = Vec::new();
        match action {
            CombatAction::CreatePlan { name } => {
                let plan = self.book.create(&name);
                self.select(plan);
            }
            CombatAction::CreateFromNotes { name, text } => {
                let mut book = self.book.clone();
                let plan = book.create(&name);
                unreadable = combat_notes::import(&mut book, plan, &text)?;
                if book.plan(plan).is_none_or(|p| p.turns.is_empty()) {
                    return Err("Aucune ligne lisible. Exemple : « Sram T1 : Brume ».".into());
                }
                self.book = book;
                self.select(plan);
            }
            CombatAction::SelectPlan { plan_id } => {
                self.book.plan(plan_id).ok_or(UNKNOWN_PLAN)?;
                self.select(plan_id);
            }
            CombatAction::RenamePlan { plan_id, name } => self.book.rename(plan_id, &name)?,
            CombatAction::DuplicatePlan { plan_id } => {
                let copy = self.book.duplicate(plan_id)?;
                self.select(copy);
            }
            CombatAction::DeletePlan { plan_id } => self.book.delete(plan_id)?,
            CombatAction::AddRole { plan_id, class } => {
                self.book.add_role(plan_id, &class)?;
            }
            CombatAction::RemoveRole { role_id } => self.book.remove_role(role_id)?,
            CombatAction::MoveRole { role_id, to } => self.book.move_role(role_id, to)?,
            CombatAction::RenameRole { role_id, name } => self.book.rename_role(role_id, &name)?,
            CombatAction::LinkRole { role_id, character } => {
                self.book.link_role(role_id, character)?;
            }
            CombatAction::SetActions {
                plan_id,
                turn,
                role_id,
                lines,
            } => {
                let cell = |combat: &Combat| role_id.and_then(|id| combat.cell(plan_id, turn, id));
                let before = cell(self);
                self.book.set_actions(plan_id, turn, role_id, lines)?;
                // Les coches portent un numéro de ligne : il ne veut plus
                // rien dire quand les lignes ont changé.
                if let Some(role) = role_id.filter(|_| cell(self) != before) {
                    self.fight.clear_checks(turn, role);
                }
            }
            CombatAction::AddTurn { plan_id } => self.book.add_turn(plan_id)?,
            CombatAction::ImportNotes { plan_id, text } => {
                unreadable = combat_notes::import(&mut self.book, plan_id, &text)?;
            }
            CombatAction::ImportPlan { text } => {
                let shared = combat_share::read(&text)?;
                let plan = combat_share::add_to(&mut self.book, shared)?;
                self.select(plan);
            }
            CombatAction::SetActive { active } => {
                if active && !self.fight.active {
                    let plan = self.fight.plan.and_then(|id| self.book.plan(id));
                    if plan.is_none_or(|p| p.roles.is_empty()) {
                        return Err("Ajoutez d'abord un personnage au plan.".into());
                    }
                    self.fight.restart();
                    // Hors combat, les fenêtres n'étaient pas suivies.
                    self.fight.front = None;
                }
                self.fight.active = active;
            }
            CombatAction::SetAuto { auto } => self.fight.auto = auto,
            // Le reste n'a de sens que pendant un combat.
            _ if !self.fight.active => {}
            CombatAction::NextTurn => self.fight.next_turn(),
            CombatAction::PreviousTurn => self.fight.previous_turn(),
            CombatAction::NewFight => self.fight.restart(),
            CombatAction::ToggleCheck {
                turn,
                role_id,
                index,
            } => self.fight.toggle_check(Check {
                turn,
                role: role_id,
                index,
            }),
        }
        self.fight.repair(&self.book);
        Ok(unreadable)
    }
}

/// Tout ce que l'interface affiche.
#[derive(Debug, Clone, Serialize)]
pub struct CombatState {
    plans: Vec<Plan>,
    fight: Fight,
    /// Mes rôles, tous plans confondus : identifiant du rôle → mon personnage.
    mine: BTreeMap<u64, String>,
    /// Mes personnages, dans l'ordre de la liste.
    characters: Vec<Character>,
}

/// La réponse à une action.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CombatReply {
    state: CombatState,
    unreadable: Vec<String>,
    /// L'enregistrement a échoué : à montrer, un plan ne doit pas se perdre.
    save_error: Option<String>,
}

fn view(combat: &Combat, team: Vec<Character>) -> CombatState {
    let plans = &combat.book.plans;
    CombatState {
        plans: plans.clone(),
        fight: combat.fight.clone(),
        mine: plans.iter().flat_map(|plan| plan.assign(&team)).collect(),
        characters: team,
    }
}

/// Mes personnages : tous ceux de la configuration, connectés ou non.
fn team(state: &AppState) -> Vec<Character> {
    // Relit les fenêtres ouvertes, et retient au passage les nouveaux
    // personnages et leur classe.
    let connected: Vec<String> = window_list::collect(state)
        .into_iter()
        .filter_map(|window| window.character)
        .collect();
    let config = crate::lock(&state.config);
    let character = |name: &String| Character {
        name: name.clone(),
        class: config.classes.get(name).cloned(),
        connected: connected.contains(name),
    };
    config.order.iter().map(character).collect()
}

/// L'état actuel (au démarrage de chaque fenêtre).
pub(crate) fn state(app: &AppHandle) -> CombatState {
    let state = app.state::<AppState>();
    let team = team(&state);
    let combat = crate::lock(&state.combat);
    view(&combat, team)
}

/// Remplace les données par `next` et enregistre ce qui a changé. Rend le
/// message de l'erreur d'écriture, s'il y en a une.
fn store(state: &AppState, combat: &mut Combat, next: Combat) -> Option<String> {
    let mut error = None;
    if next.book != combat.book {
        error = json_store::save(&next.book, &state.combat_plans_path).err();
    }
    if next.fight != combat.fight {
        let result = json_store::save(&next.fight, &state.combat_session_path);
        error = error.or(result.err());
    }
    if let Some(error) = &error {
        crash_log::write(&format!("Plans de combat non enregistrés : {error}"));
    }
    // Même mal enregistrées, les données en mémoire sont à jour.
    *combat = next;
    error
}

/// Applique une action, d'où qu'elle vienne (onglet, bandeau, raccourci),
/// l'enregistre, puis prévient toutes les fenêtres.
pub(crate) fn apply(app: &AppHandle, action: CombatAction) -> Result<CombatReply, String> {
    let state = app.state::<AppState>();
    let team = team(&state);
    let (view, unreadable, save_error, was_active) = {
        let mut combat = crate::lock(&state.combat);
        let was_active = combat.fight.active;
        // Sur une copie : une action refusée ne laisse aucune trace.
        let mut next = combat.clone();
        let unreadable = next.apply(action)?;
        let save_error = store(&state, &mut combat, next);
        (view(&combat, team), unreadable, save_error, was_active)
    }; // le verrou est relâché ici, avant de prévenir l'interface
    if view.fight.active != was_active {
        crate::show_window(app, "combat-pip", view.fight.active);
    }
    let _ = app.emit("combat-changed", &view);
    Ok(CombatReply {
        state: view,
        unreadable,
        save_error,
    })
}

/// La fenêtre `id` vient de passer au premier plan (voir
/// `on_foreground_changed`). Pendant un combat, si c'est Dofus qui l'a
/// voulu, le personnage de cette fenêtre commence son tour. Si c'est
/// l'application, on retient seulement quelle fenêtre est devant.
pub(crate) fn on_focus(app: &AppHandle, id: isize) {
    let state = app.state::<AppState>();
    // À vérifier même sans combat : l'attente se termine ici.
    let own = crate::lock(&state.own_focus).is_own(id, Instant::now());
    if !crate::lock(&state.combat).fight.active {
        return;
    }
    let Some(title) = game_windows::dofus_title(id) else {
        return; // Discord, l'application... : rien ne change
    };
    let character = navigation::parse_title(&title).character;
    let team = team(&state);
    let view = {
        let mut combat = crate::lock(&state.combat);
        let mut next = combat.clone();
        next.focus(character.as_deref(), &team, own);
        if next == *combat {
            return;
        }
        store(&state, &mut combat, next);
        view(&combat, team)
    };
    let _ = app.emit("combat-changed", &view);
}

/// Le nom de fichier proposé pour un plan : sans les caractères que Windows
/// refuse.
pub(crate) fn file_name(plan: &str) -> String {
    let kept: String = plan
        .chars()
        .filter(|c| !c.is_control() && !r#"\/:*?"<>|"#.contains(*c))
        .collect();
    let name = match kept.trim() {
        "" => "plan",
        name => name,
    };
    format!("{name}.dtmplan")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn act(combat: &mut Combat, action: CombatAction) -> Vec<String> {
        combat.apply(action).expect("action valide")
    }

    /// Un plan avec un Crâ et un Sram, une action pour chacun, combat lancé.
    fn fighting() -> (Combat, u64, [u64; 2]) {
        let mut combat = Combat::default();
        let text = "Cra T1 A ; B\nSram T1 C".into();
        act(
            &mut combat,
            CombatAction::CreateFromNotes {
                name: "Test".into(),
                text,
            },
        );
        act(&mut combat, CombatAction::SetActive { active: true });
        let plan = &combat.book.plans[0];
        let (id, roles) = (plan.id, [plan.roles[0].id, plan.roles[1].id]);
        (combat, id, roles)
    }

    fn check(role_id: u64, index: usize) -> CombatAction {
        CombatAction::ToggleCheck {
            turn: 1,
            role_id,
            index,
        }
    }

    #[test]
    fn actions_are_read_from_camel_case() {
        let json = r#"{"type":"setActions","planId":1,"turn":2,"roleId":null,"lines":["x"]}"#;
        assert_eq!(
            serde_json::from_str::<CombatAction>(json).unwrap(),
            CombatAction::SetActions {
                plan_id: 1,
                turn: 2,
                role_id: None,
                lines: vec!["x".into()]
            }
        );
    }

    #[test]
    fn new_plan_is_selected() {
        let mut combat = Combat::default();
        act(&mut combat, CombatAction::CreatePlan { name: "Un".into() });
        act(
            &mut combat,
            CombatAction::CreatePlan {
                name: "Deux".into(),
            },
        );
        assert_eq!(combat.fight.plan, Some(combat.book.plans[1].id));
        let plan_id = combat.book.plans[0].id;
        act(&mut combat, CombatAction::DuplicatePlan { plan_id });
        assert_eq!(combat.fight.plan, Some(combat.book.plans[2].id));
    }

    #[test]
    fn failed_notes_create_nothing() {
        let mut combat = Combat::default();
        let result = combat.apply(CombatAction::CreateFromNotes {
            name: "Test".into(),
            text: "Bonjour".into(),
        });
        assert_eq!(
            result.unwrap_err(),
            "Aucune ligne lisible. Exemple : « Sram T1 : Brume »."
        );
        assert!(combat.book.plans.is_empty());
    }

    #[test]
    fn unreadable_notes_are_returned() {
        let mut combat = Combat::default();
        let text = "Cra T1 A\nBonjour".into();
        let left = act(
            &mut combat,
            CombatAction::CreateFromNotes {
                name: String::new(),
                text,
            },
        );
        assert_eq!(left, ["Bonjour"]);
    }

    #[test]
    fn active_needs_a_role() {
        let mut combat = Combat::default();
        assert!(combat
            .apply(CombatAction::SetActive { active: true })
            .is_err());
        act(
            &mut combat,
            CombatAction::CreatePlan {
                name: "Vide".into(),
            },
        );
        assert!(combat
            .apply(CombatAction::SetActive { active: true })
            .is_err());
        assert!(!combat.fight.active);
    }

    #[test]
    fn activating_starts_at_turn_one() {
        let (mut combat, _, [cra, _]) = fighting();
        act(&mut combat, CombatAction::NextTurn);
        act(&mut combat, check(cra, 0));
        act(&mut combat, CombatAction::SetActive { active: false });
        act(&mut combat, CombatAction::SetActive { active: true });
        assert_eq!(combat.fight.turn, 1);
        assert!(combat.fight.checks.is_empty());
    }

    #[test]
    fn changing_plan_restarts_the_fight() {
        let (mut combat, plan, _) = fighting();
        act(&mut combat, CombatAction::NextTurn);
        act(&mut combat, CombatAction::SelectPlan { plan_id: plan });
        assert_eq!(combat.fight.turn, 2); // déjà choisi : rien ne change
        act(&mut combat, CombatAction::DuplicatePlan { plan_id: plan });
        assert_eq!(combat.fight.turn, 1);
        assert!(combat
            .apply(CombatAction::SelectPlan { plan_id: 999 })
            .is_err());
    }

    #[test]
    fn editing_a_cell_clears_its_checks() {
        let (mut combat, plan_id, [cra, sram]) = fighting();
        act(&mut combat, check(cra, 1));
        act(&mut combat, check(sram, 0));
        let edit = |lines: &[&str]| CombatAction::SetActions {
            plan_id,
            turn: 1,
            role_id: Some(cra),
            lines: lines.iter().map(ToString::to_string).collect(),
        };
        act(&mut combat, edit(&["A", "B"])); // rien n'a changé
        assert_eq!(combat.fight.checks.len(), 2);
        act(&mut combat, edit(&["B"]));
        assert_eq!(combat.fight.checks.len(), 1);
        assert_eq!(combat.fight.checks[0].role, sram);
    }

    #[test]
    fn deleting_the_plan_in_use_ends_the_fight() {
        let (mut combat, plan_id, _) = fighting();
        act(&mut combat, CombatAction::DeletePlan { plan_id });
        assert!(!combat.fight.active);
        assert_eq!(combat.fight.plan, None);
    }

    #[test]
    fn removing_the_last_role_ends_the_fight() {
        let (mut combat, _, roles) = fighting();
        for role_id in roles {
            act(&mut combat, CombatAction::RemoveRole { role_id });
        }
        assert!(!combat.fight.active);
    }

    #[test]
    fn turn_buttons_do_nothing_without_a_fight() {
        let (mut combat, _, [cra, _]) = fighting();
        act(&mut combat, CombatAction::SetActive { active: false });
        let before = combat.clone();
        for action in [
            CombatAction::NextTurn,
            CombatAction::PreviousTurn,
            check(cra, 0),
        ] {
            act(&mut combat, action);
        }
        assert_eq!(combat, before);
    }

    #[test]
    fn shared_plan_is_added() {
        let (mut combat, plan, _) = fighting();
        let text = combat_share::to_code(combat.book.plan(plan).unwrap()).unwrap();
        act(&mut combat, CombatAction::ImportPlan { text });
        assert_eq!(combat.book.plans.len(), 2);
        assert_eq!(combat.book.plans[1].name, "Test (2)");
        assert_eq!(combat.fight.plan, Some(combat.book.plans[1].id));
    }

    #[test]
    fn focus_follows_my_characters() {
        let (mut combat, _, [cra, sram]) = fighting();
        let me = |name: &str, class: &str| Character {
            name: name.into(),
            class: Some(class.into()),
            connected: true,
        };
        // Aucun nom dans le plan : c'est la classe qui fait le lien.
        let team = [
            me("MonSram", "sram"),
            me("MonCra", "cra"),
            me("Mule", "iop"),
        ];
        combat.focus(Some("MonCra"), &team, false);
        assert_eq!((combat.fight.current, combat.fight.turn), (Some(cra), 1));
        combat.focus(Some("MonSram"), &team, false);
        assert_eq!((combat.fight.current, combat.fight.turn), (Some(sram), 1));
        combat.focus(Some("Mule"), &team, false);
        assert_eq!(combat.fight.outsider.as_deref(), Some("Mule"));
        combat.focus(Some("MonCra"), &team, false);
        assert_eq!((combat.fight.current, combat.fight.turn), (Some(cra), 2));
        // Affichée par l'application : une simple visite.
        combat.focus(Some("MonSram"), &team, true);
        assert_eq!((combat.fight.current, combat.fight.turn), (Some(cra), 2));
        assert_eq!(combat.fight.front, Some(sram));
    }

    #[test]
    fn mine_gives_my_character() {
        let (mut combat, _, [cra, sram]) = fighting();
        act(
            &mut combat,
            CombatAction::RenameRole {
                role_id: sram,
                name: "monsram".into(),
            },
        );
        let team = vec![Character {
            name: "MonSram".into(),
            class: None,
            connected: false,
        }];
        let state = view(&combat, team);
        assert_eq!(state.mine.get(&sram).map(String::as_str), Some("MonSram"));
        assert!(!state.mine.contains_key(&cra));
    }

    #[test]
    fn file_name_has_no_forbidden_character() {
        assert_eq!(file_name("Zuhul : v1/2 ?"), "Zuhul  v12.dtmplan");
        assert_eq!(file_name("???"), "plan.dtmplan");
    }
}
