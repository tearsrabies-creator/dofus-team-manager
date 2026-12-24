//! Le combat en cours : quel tour, à qui de jouer, quelles actions cochées.
//!
//! Dofus sait donner le premier plan à la fenêtre du personnage dont c'est
//! le tour. On en déduit le tour en cours : quand un personnage placé AVANT
//! le précédent dans l'ordre de jeu prend la main, c'est qu'un nouveau tour a
//! commencé. Rien d'autre n'est lu dans le jeu. Logique pure et testée.

use serde::{Deserialize, Serialize};

use crate::combat::{Book, Plan};

/// Une action cochée : la `index`-ième du rôle, à ce tour.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Check {
    pub turn: u32,
    pub role: u64,
    pub index: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Fight {
    /// « Combat en cours » : le bandeau est affiché et les tours sont suivis.
    pub active: bool,
    /// Le plan choisi dans l'onglet (même hors combat).
    pub plan: Option<u64>,
    /// Le tour en cours, à partir de 1.
    pub turn: u32,
    /// Le rôle dont le bandeau montre les actions.
    pub current: Option<u64>,
    /// Le dernier rôle détecté, pour reconnaître un nouveau tour.
    pub last: Option<u64>,
    /// Une fenêtre Dofus sans rôle est passée devant depuis `last`.
    pub other_window: bool,
    /// Le rôle dont la fenêtre Dofus est devant, même si c'est l'application
    /// qui l'a affichée.
    pub front: Option<u64>,
    /// Les rôles déjà passés devant depuis le début du combat : au tour 1,
    /// un rôle encore jamais vu ne peut pas être en train de rejouer.
    pub seen: Vec<u64>,
    /// Les tours ajoutés (▶) ou retirés (◀) à la main depuis `last`.
    pub manual: i32,
    /// Le personnage au premier plan, s'il n'a pas de rôle dans le plan.
    pub outsider: Option<String>,
    pub checks: Vec<Check>,
    /// Suivi automatique des tours ; sinon seul ▶ change de tour.
    pub auto: bool,
}

impl Default for Fight {
    fn default() -> Self {
        Fight {
            active: false,
            plan: None,
            turn: 1,
            current: None,
            last: None,
            other_window: false,
            front: None,
            seen: Vec::new(),
            manual: 0,
            outsider: None,
            checks: Vec::new(),
            auto: true,
        }
    }
}

impl Fight {
    /// Nouveau combat : tour 1, rien de coché. Garde le plan, les réglages et
    /// la fenêtre qui est devant : si c'est celle du premier à jouer, Windows
    /// ne signalera pas le début de son tour.
    pub fn restart(&mut self) {
        *self = Fight {
            active: self.active,
            plan: self.plan,
            auto: self.auto,
            front: self.front,
            ..Fight::default()
        };
    }

    /// ▶. Le tour affiché est alors tenu pour juste : `manual` retient cette
    /// avance, pour que le prochain focus ne compte pas ce tour une 2e fois.
    pub fn next_turn(&mut self) {
        self.turn = self.turn.saturating_add(1);
        self.manual = self.manual.saturating_add(1);
    }

    /// ◀. Rattrape un tour compté en trop, ou annule un ▶ : l'avance retenue
    /// diminue d'autant. Au tour 1, il n'y a rien à retirer.
    pub fn previous_turn(&mut self) {
        if self.turn > 1 {
            self.turn -= 1;
            self.manual = self.manual.saturating_sub(1);
        }
    }

    /// L'application a elle-même affiché la fenêtre de `role` : une simple
    /// visite, le combat n'avance pas. On retient juste qui est devant.
    pub fn visit(&mut self, role: Option<u64>) {
        self.front = role;
    }

    /// Une fenêtre Dofus passe au premier plan : celle du rôle `role`, ou
    /// celle d'un personnage sans rôle dans ce plan (`None`).
    pub fn focus(&mut self, plan: &Plan, role: Option<u64>, character: Option<&str>) {
        // Le rôle qui était devant a pu jouer sans que Windows le signale : sa
        // fenêtre y était déjà. On le note au moment où une autre la remplace.
        if let Some(before) = self.front.filter(|front| Some(*front) != role) {
            self.mark_seen(before);
        }
        self.front = role;
        let Some(role) = role else {
            self.other_window = true;
            self.outsider = character.map(str::to_string);
            return;
        };
        self.outsider = None;
        // Les places sont relues dans le plan : l'ordre a pu changer.
        let position = plan.position(role);
        let last = self.last.and_then(|id| plan.position(id));
        let new_turn = match (position, last) {
            (Some(now), Some(before)) => now < before || (now == before && self.other_window),
            _ => false, // premier focus du combat
        };
        // Au tour 1, revenir en arrière vers un rôle jamais vu, c'est le vrai
        // début du combat : la fenêtre d'avant servait au placement.
        let placement = self.turn == 1 && !self.seen.contains(&role);
        // ▶ a déjà compté ce tour.
        let counted = self.manual > 0;
        if self.auto && new_turn && !placement && !counted {
            self.turn = self.turn.saturating_add(1);
        }
        self.current = Some(role);
        self.last = Some(role);
        self.other_window = false;
        self.manual = 0;
        self.mark_seen(role);
    }

    fn mark_seen(&mut self, role: u64) {
        if !self.seen.contains(&role) {
            self.seen.push(role);
        }
    }

    /// Coche ou décoche une action.
    pub fn toggle_check(&mut self, check: Check) {
        let before = self.checks.len();
        self.checks.retain(|c| *c != check);
        if self.checks.len() == before {
            self.checks.push(check);
        }
    }

    /// Oublie les coches d'une case du plan (ses actions ont changé).
    pub fn clear_checks(&mut self, turn: u32, role: u64) {
        self.checks.retain(|c| (c.turn, c.role) != (turn, role));
    }

    /// Remet le combat d'accord avec les plans, après une modification ou au
    /// démarrage : plan ou rôle supprimé, fichier perdu...
    pub fn repair(&mut self, book: &Book) {
        self.turn = self.turn.max(1);
        let Some(plan) = self.plan.and_then(|id| book.plan(id)) else {
            self.active = false;
            self.plan = book.plans.first().map(|p| p.id);
            self.restart();
            return;
        };
        if plan.roles.is_empty() {
            self.active = false; // plus personne à suivre
        }
        let exists = |role: &u64| plan.position(*role).is_some();
        self.current = self.current.filter(exists);
        self.last = self.last.filter(exists);
        self.front = self.front.filter(exists);
        self.seen.retain(exists);
        self.checks.retain(|c| exists(&c.role));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Quatre rôles : A, B et D sont à moi, C est à un ami.
    fn setup() -> (Book, Fight, [u64; 4]) {
        let mut book = Book::default();
        let plan = book.create("Test");
        let roles = ["cra", "sram", "iop", "eniripsa"].map(|c| book.add_role(plan, c).unwrap());
        let fight = Fight {
            active: true,
            plan: Some(plan),
            ..Default::default()
        };
        (book, fight, roles)
    }

    fn focus(book: &Book, fight: &mut Fight, role: u64) -> u32 {
        let plan = book.plan(fight.plan.unwrap()).unwrap();
        fight.focus(plan, Some(role), Some("Perso"));
        fight.turn
    }

    fn other(book: &Book, fight: &mut Fight, name: &str) {
        let plan = book.plan(fight.plan.unwrap()).unwrap();
        fight.focus(plan, None, Some(name));
    }

    #[test]
    fn first_focus_is_turn_one() {
        let (book, mut fight, [_, _, _, d]) = setup();
        assert_eq!(focus(&book, &mut fight, d), 1);
        assert_eq!(fight.current, Some(d));
    }

    #[test]
    fn cycle_advances_when_order_wraps() {
        let (book, mut fight, [a, b, _, d]) = setup();
        let turns = [a, b, d, a, b, d, a].map(|role| focus(&book, &mut fight, role));
        assert_eq!(turns, [1, 1, 1, 2, 2, 2, 3]);
    }

    #[test]
    fn dead_character_does_not_matter() {
        let (book, mut fight, [a, b, _, d]) = setup();
        let turns = [a, b, d, b].map(|role| focus(&book, &mut fight, role));
        assert_eq!(turns, [1, 1, 1, 2]);
    }

    #[test]
    fn same_role_after_discord_stays() {
        let (book, mut fight, [a, ..]) = setup();
        focus(&book, &mut fight, a);
        assert_eq!(focus(&book, &mut fight, a), 1);
    }

    #[test]
    fn same_role_after_other_dofus_window_advances() {
        let (book, mut fight, [a, ..]) = setup();
        focus(&book, &mut fight, a);
        other(&book, &mut fight, "Mule");
        assert_eq!(focus(&book, &mut fight, a), 2);
        // La fenêtre sans rôle n'a compté qu'une fois.
        assert_eq!(focus(&book, &mut fight, a), 2);
    }

    #[test]
    fn outsider_is_reported_without_moving() {
        let (book, mut fight, [a, b, ..]) = setup();
        focus(&book, &mut fight, a);
        other(&book, &mut fight, "Mule");
        assert_eq!(fight.outsider.as_deref(), Some("Mule"));
        assert_eq!((fight.turn, fight.current), (1, Some(a)));
        focus(&book, &mut fight, b);
        assert_eq!(fight.outsider, None);
    }

    #[test]
    fn next_turn_is_not_counted_twice() {
        let (book, mut fight, [a, b, _, d]) = setup();
        focus(&book, &mut fight, a);
        focus(&book, &mut fight, d);
        fight.next_turn();
        assert_eq!(fight.turn, 2);
        assert_eq!(focus(&book, &mut fight, b), 2);
        assert_eq!(focus(&book, &mut fight, a), 3);
    }

    #[test]
    fn previous_turn_repairs_a_wrong_window() {
        let (book, mut fight, [a, b, _, d]) = setup();
        for role in [a, b, d] {
            focus(&book, &mut fight, role);
        }
        assert_eq!(focus(&book, &mut fight, a), 2); // simple visite
        assert_eq!(focus(&book, &mut fight, d), 2);
        fight.previous_turn();
        assert_eq!(fight.turn, 1);
        assert_eq!(focus(&book, &mut fight, a), 2); // son vrai tour
    }

    #[test]
    fn placement_window_is_not_a_turn() {
        // D a servi pendant le placement, puis le combat commence par A.
        let (book, mut fight, [a, b, _, d]) = setup();
        let turns = [d, a, b, d, a].map(|role| focus(&book, &mut fight, role));
        assert_eq!(turns, [1, 1, 1, 1, 2]);
    }

    #[test]
    fn restart_on_the_first_window_still_counts() {
        // ↺ alors que A est déjà devant : son tour 1 n'est pas signalé.
        let (book, mut fight, [a, b, _, d]) = setup();
        focus(&book, &mut fight, a);
        fight.restart();
        let turns = [b, d, a].map(|role| focus(&book, &mut fight, role));
        assert_eq!(turns, [1, 1, 2]);
    }

    #[test]
    fn restart_on_the_last_window_is_not_a_turn() {
        let (book, mut fight, [a, b, _, d]) = setup();
        focus(&book, &mut fight, d);
        fight.restart();
        let turns = [a, b, d, a].map(|role| focus(&book, &mut fight, role));
        assert_eq!(turns, [1, 1, 1, 2]);
    }

    #[test]
    fn window_shown_by_the_app_can_play_first() {
        // Un raccourci de l'application a affiché A, qui joue sans signal.
        let (book, mut fight, [a, b, _, d]) = setup();
        fight.visit(Some(a));
        assert_eq!((fight.turn, fight.current), (1, None));
        let turns = [b, d, a].map(|role| focus(&book, &mut fight, role));
        assert_eq!(turns, [1, 1, 2]);
    }

    #[test]
    fn next_then_previous_changes_nothing() {
        let (book, mut fight, [a, b, _, d]) = setup();
        for role in [a, b, d] {
            focus(&book, &mut fight, role);
        }
        fight.next_turn();
        fight.previous_turn();
        assert_eq!(fight.turn, 1);
        assert_eq!(focus(&book, &mut fight, a), 2);
    }

    #[test]
    fn previous_then_next_changes_nothing() {
        let (book, mut fight, [a, _, _, d]) = setup();
        let turns = [a, d, a, d].map(|role| focus(&book, &mut fight, role));
        assert_eq!(turns, [1, 1, 2, 2]);
        fight.previous_turn();
        fight.next_turn();
        assert_eq!(focus(&book, &mut fight, a), 3);
    }

    #[test]
    fn one_extra_next_turn_is_kept() {
        let (book, mut fight, [a, _, _, d]) = setup();
        focus(&book, &mut fight, a);
        focus(&book, &mut fight, d);
        fight.next_turn();
        fight.next_turn();
        fight.previous_turn();
        assert_eq!(focus(&book, &mut fight, a), 2);
    }

    #[test]
    fn previous_turn_stops_at_one() {
        let (_, mut fight, _) = setup();
        fight.previous_turn();
        assert_eq!(fight.turn, 1);
    }

    #[test]
    fn manual_mode_follows_without_counting() {
        let (book, mut fight, [a, _, _, d]) = setup();
        fight.auto = false;
        for role in [a, d, a] {
            assert_eq!(focus(&book, &mut fight, role), 1);
            assert_eq!(fight.current, Some(role));
        }
    }

    #[test]
    fn role_removed_during_fight() {
        let (mut book, mut fight, [a, _, _, d]) = setup();
        focus(&book, &mut fight, d);
        fight.toggle_check(check(1, d, 0));
        book.remove_role(d).unwrap();
        fight.repair(&book);
        assert!(fight.active);
        assert_eq!((fight.current, fight.last), (None, None));
        assert!(fight.checks.is_empty());
        assert_eq!(focus(&book, &mut fight, a), 1);
    }

    #[test]
    fn role_moved_during_fight() {
        let (mut book, mut fight, [a, b, ..]) = setup();
        focus(&book, &mut fight, a);
        focus(&book, &mut fight, b);
        book.move_role(b, 0).unwrap(); // B joue maintenant avant A
        assert_eq!(focus(&book, &mut fight, a), 1);
        assert_eq!(focus(&book, &mut fight, b), 2);
    }

    #[test]
    fn plan_deleted_ends_the_fight() {
        let (mut book, mut fight, [a, _, _, d]) = setup();
        let other = book.create("Autre");
        focus(&book, &mut fight, d);
        focus(&book, &mut fight, a);
        book.delete(fight.plan.unwrap()).unwrap();
        fight.repair(&book);
        assert!(!fight.active);
        assert_eq!((fight.turn, fight.plan), (1, Some(other)));
        book.delete(other).unwrap();
        fight.repair(&book);
        assert_eq!(fight.plan, None);
    }

    fn check(turn: u32, role: u64, index: usize) -> Check {
        Check { turn, role, index }
    }

    #[test]
    fn checks_toggle_and_clear() {
        let (_, mut fight, [a, b, ..]) = setup();
        fight.toggle_check(check(1, a, 0));
        fight.toggle_check(check(1, a, 1));
        fight.toggle_check(check(1, a, 1));
        fight.toggle_check(check(1, b, 0));
        assert_eq!(fight.checks, [check(1, a, 0), check(1, b, 0)]);
        fight.clear_checks(1, a);
        assert_eq!(fight.checks, [check(1, b, 0)]);
    }

    #[test]
    fn restart_clears_the_fight_but_keeps_settings() {
        let (book, mut fight, [a, _, _, d]) = setup();
        fight.auto = false;
        focus(&book, &mut fight, d);
        focus(&book, &mut fight, a);
        fight.next_turn();
        fight.toggle_check(check(1, a, 0));
        let plan = fight.plan;
        fight.restart();
        let expected = Fight {
            active: true,
            plan,
            auto: false,
            front: Some(a), // sa fenêtre est toujours devant
            ..Default::default()
        };
        assert_eq!(fight, expected);
    }
}
