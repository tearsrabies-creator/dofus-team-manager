//! Les plans de combat : pour chaque tour et chaque personnage, ce qu'il doit
//! faire. Ce module contient les plans et leurs modifications, sans rien
//! d'autre (ni fichier ni fenêtre) : c'est facile à tester.
//!
//! Un plan décrit des « rôles » (une classe, et un nom de personnage
//! facultatif) rangés dans l'ordre de jeu. Le combat en cours, lui, est dans
//! `combat_turns.rs`.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::classes;

/// Au-delà, un numéro de tour est une faute de frappe : on le refuse plutôt
/// que de créer des millions de tours vides.
pub const MAX_TURNS: usize = 100;
pub const MAX_ROLES: usize = 16;

const DEFAULT_NAME: &str = "Nouveau plan";
pub const UNKNOWN_PLAN: &str = "Ce plan n'existe plus.";
const UNKNOWN_ROLE: &str = "Ce personnage n'est plus dans le plan.";

/// Une place dans l'ordre de jeu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Role {
    pub id: u64,
    /// La clé de la classe (voir `classes.rs`).
    pub class: String,
    /// Le personnage qui la joue ; vide si on ne l'a pas précisé.
    pub name: String,
    /// « C'est moi » : mon personnage qui tient ce rôle, choisi à la main.
    /// Reste sur ce PC : il ne part pas avec un plan partagé.
    #[serde(default)]
    pub linked: Option<String>,
}

impl Role {
    /// Le personnage désigné pour ce rôle, s'il y en a un.
    pub fn owner(&self) -> Option<&str> {
        self.linked
            .as_deref()
            .or(Some(self.name.as_str()).filter(|name| !name.is_empty()))
    }
}

/// Ce qui est prévu pendant un tour.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Turn {
    /// Identifiant du rôle → ses actions. Un rôle sans action n'y est pas.
    pub actions: BTreeMap<u64, Vec<String>>,
    /// Les consignes pour tous.
    pub everyone: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    pub id: u64,
    pub name: String,
    /// Dans l'ordre de jeu.
    pub roles: Vec<Role>,
    /// Le premier est le tour 1.
    pub turns: Vec<Turn>,
}

/// Un de mes personnages, connu de l'application.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Character {
    pub name: String,
    pub class: Option<String>,
    pub connected: bool,
}

/// Deux noms de personnages identiques, aux majuscules et espaces près.
fn same_name(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// Les lignes utiles d'une saisie : sans espaces autour, ni lignes vides.
fn clean(lines: Vec<String>) -> Vec<String> {
    lines
        .into_iter()
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
        .collect()
}

impl Plan {
    /// La place d'un rôle dans l'ordre de jeu.
    pub fn position(&self, role: u64) -> Option<usize> {
        self.roles.iter().position(|r| r.id == role)
    }

    /// Le rôle tenu par ce personnage, d'après le nom écrit dans le plan.
    pub fn role_of(&self, character: &str) -> Option<u64> {
        self.roles
            .iter()
            .find(|r| r.owner().is_some_and(|owner| same_name(owner, character)))
            .map(|r| r.id)
    }

    /// Qui, parmi mes personnages, tient quel rôle (rôle → personnage).
    ///
    /// D'abord les rôles à leur nom. Puis, comme les noms sont facultatifs,
    /// chaque personnage connecté encore libre prend le premier rôle sans
    /// nom de sa classe. Les autres rôles sont ceux des coéquipiers.
    pub fn assign(&self, team: &[Character]) -> BTreeMap<u64, String> {
        let mut mine = BTreeMap::new();
        let mut free = Vec::new();
        for character in team {
            match self.role_of(&character.name) {
                Some(role) => {
                    mine.insert(role, character.name.clone());
                }
                None if character.connected => free.push(character),
                None => {}
            }
        }
        for character in free {
            let role = self.roles.iter().find(|r| {
                r.owner().is_none()
                    && Some(&r.class) == character.class.as_ref()
                    && !mine.contains_key(&r.id)
            });
            if let Some(role) = role {
                mine.insert(role.id, character.name.clone());
            }
        }
        mine
    }
}

/// Tous les plans.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Book {
    pub plans: Vec<Plan>,
    /// Le prochain identifiant libre, pour les plans comme pour les rôles :
    /// un identifiant n'est jamais réutilisé, même après une suppression.
    pub next_id: u64,
}

impl Default for Book {
    fn default() -> Self {
        Book {
            plans: Vec::new(),
            next_id: 1,
        }
    }
}

impl Book {
    fn new_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn plan(&self, id: u64) -> Option<&Plan> {
        self.plans.iter().find(|p| p.id == id)
    }

    fn plan_mut(&mut self, id: u64) -> Result<&mut Plan, String> {
        self.plans
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or_else(|| UNKNOWN_PLAN.into())
    }

    /// Le plan qui contient ce rôle, et la place du rôle dedans.
    fn role_mut(&mut self, role: u64) -> Result<(&mut Plan, usize), String> {
        self.plans
            .iter_mut()
            .find_map(|plan| plan.position(role).map(|index| (plan, index)))
            .ok_or_else(|| UNKNOWN_ROLE.into())
    }

    /// `wanted`, ou « Nom (2) », « Nom (3) »... s'il est déjà pris.
    pub fn unique_name(&self, wanted: &str) -> String {
        let wanted = match wanted.trim() {
            "" => DEFAULT_NAME,
            name => name,
        };
        let taken = |name: &str| self.plans.iter().any(|p| same_name(&p.name, name));
        if !taken(wanted) {
            return wanted.into();
        }
        // Il y a moins de noms pris que de nombres essayés : l'un est libre.
        (2..=self.plans.len() + 2)
            .map(|n| format!("{wanted} ({n})"))
            .find(|name| !taken(name))
            .unwrap_or_default()
    }

    /// Crée un plan vide et rend son identifiant.
    pub fn create(&mut self, name: &str) -> u64 {
        let name = self.unique_name(name);
        let id = self.new_id();
        self.plans.push(Plan {
            id,
            name,
            roles: Vec::new(),
            turns: Vec::new(),
        });
        id
    }

    pub fn rename(&mut self, id: u64, name: &str) -> Result<(), String> {
        let name = name.trim();
        if name.is_empty() {
            return Err("Donnez un nom au plan.".into());
        }
        if same_name(&self.plan_mut(id)?.name, name) {
            self.plan_mut(id)?.name = name.into(); // seules les majuscules changent
            return Ok(());
        }
        let name = self.unique_name(name);
        self.plan_mut(id)?.name = name;
        Ok(())
    }

    /// Copie un plan et rend l'identifiant de la copie.
    pub fn duplicate(&mut self, id: u64) -> Result<u64, String> {
        let mut copy = self.plan_mut(id)?.clone();
        copy.name = self.unique_name(&copy.name);
        copy.id = self.new_id();
        // Ancien identifiant de rôle → nouveau, pour y reporter les actions.
        let mut ids = BTreeMap::new();
        for role in &mut copy.roles {
            let new = self.new_id();
            ids.insert(role.id, new);
            role.id = new;
        }
        for turn in &mut copy.turns {
            turn.actions = std::mem::take(&mut turn.actions)
                .into_iter()
                .filter_map(|(role, lines)| Some((*ids.get(&role)?, lines)))
                .collect();
        }
        let id = copy.id;
        self.plans.push(copy);
        Ok(id)
    }

    pub fn delete(&mut self, id: u64) -> Result<(), String> {
        self.plan_mut(id)?;
        self.plans.retain(|p| p.id != id);
        Ok(())
    }

    /// Ajoute un rôle sans nom à la fin de l'ordre de jeu.
    pub fn add_role(&mut self, plan: u64, class: &str) -> Result<u64, String> {
        let class = classes::find(class).ok_or("Classe inconnue.")?;
        if self.plan_mut(plan)?.roles.len() >= MAX_ROLES {
            return Err(format!("Un plan contient au plus {MAX_ROLES} personnages."));
        }
        let id = self.new_id();
        self.plan_mut(plan)?.roles.push(Role {
            id,
            class: class.into(),
            name: String::new(),
            linked: None,
        });
        Ok(id)
    }

    pub fn remove_role(&mut self, role: u64) -> Result<(), String> {
        let (plan, index) = self.role_mut(role)?;
        plan.roles.remove(index);
        for turn in &mut plan.turns {
            turn.actions.remove(&role);
        }
        Ok(())
    }

    /// Déplace un rôle à la place `to` de l'ordre de jeu.
    pub fn move_role(&mut self, role: u64, to: usize) -> Result<(), String> {
        let (plan, index) = self.role_mut(role)?;
        let moved = plan.roles.remove(index);
        plan.roles.insert(to.min(plan.roles.len()), moved);
        Ok(())
    }

    pub fn rename_role(&mut self, role: u64, name: &str) -> Result<(), String> {
        let (plan, index) = self.role_mut(role)?;
        plan.roles[index].name = name.trim().into();
        Ok(())
    }

    /// « C'est moi » (ou `None` pour l'annuler).
    pub fn link_role(&mut self, role: u64, character: Option<String>) -> Result<(), String> {
        let (plan, index) = self.role_mut(role)?;
        plan.roles[index].linked = character;
        Ok(())
    }

    /// Remplace les actions d'une case (`role`), ou les consignes pour tous
    /// (`None`), en créant les tours qui manquent.
    pub fn set_actions(
        &mut self,
        plan: u64,
        turn: u32,
        role: Option<u64>,
        lines: Vec<String>,
    ) -> Result<(), String> {
        let plan = self.plan_mut(plan)?;
        let number = usize::try_from(turn).unwrap_or(usize::MAX);
        if number == 0 || number > MAX_TURNS {
            return Err(format!("Un plan va du tour 1 au tour {MAX_TURNS}."));
        }
        if role.is_some_and(|id| plan.position(id).is_none()) {
            return Err(UNKNOWN_ROLE.into());
        }
        if plan.turns.len() < number {
            plan.turns.resize_with(number, Turn::default);
        }
        let turn = &mut plan.turns[number - 1];
        let lines = clean(lines);
        match role {
            None => turn.everyone = lines,
            Some(id) if lines.is_empty() => {
                turn.actions.remove(&id);
            }
            Some(id) => {
                turn.actions.insert(id, lines);
            }
        }
        Ok(())
    }

    /// Ajoute un tour vide à la fin.
    pub fn add_turn(&mut self, plan: u64) -> Result<(), String> {
        let plan = self.plan_mut(plan)?;
        if plan.turns.len() >= MAX_TURNS {
            return Err(format!("Un plan va du tour 1 au tour {MAX_TURNS}."));
        }
        plan.turns.push(Turn::default());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(texts: &[&str]) -> Vec<String> {
        texts.iter().map(ToString::to_string).collect()
    }

    fn me(name: &str, class: &str, connected: bool) -> Character {
        Character {
            name: name.into(),
            class: Some(class.into()),
            connected,
        }
    }

    /// Un livre avec un plan « Test » et un rôle sans nom par classe donnée.
    fn book(classes: &[&str]) -> (Book, u64, Vec<u64>) {
        let mut book = Book::default();
        let plan = book.create("Test");
        let roles = classes
            .iter()
            .map(|class| book.add_role(plan, class).expect("classe connue"))
            .collect();
        (book, plan, roles)
    }

    #[test]
    fn role_of_ignores_case_and_spaces() {
        let (mut book, plan, roles) = book(&["sram"]);
        book.rename_role(roles[0], " MonSram ").unwrap();
        let plan = book.plan(plan).unwrap();
        assert_eq!(plan.roles[0].name, "MonSram");
        assert_eq!(plan.role_of(" monsram "), Some(roles[0]));
        assert_eq!(plan.role_of(""), None);
    }

    #[test]
    fn link_wins_over_name() {
        let (mut book, plan, roles) = book(&["cra"]);
        book.rename_role(roles[0], "Ami").unwrap();
        book.link_role(roles[0], Some("MonCra".into())).unwrap();
        let plan = book.plan(plan).unwrap();
        assert_eq!(plan.role_of("MonCra"), Some(roles[0]));
        assert_eq!(plan.role_of("Ami"), None);
    }

    #[test]
    fn unnamed_role_goes_to_my_connected_character() {
        let (book, plan, roles) = book(&["cra", "sram"]);
        let mine = book
            .plan(plan)
            .unwrap()
            .assign(&[me("MonSram", "sram", true)]);
        assert_eq!(mine.len(), 1);
        assert_eq!(mine[&roles[1]], "MonSram");
    }

    #[test]
    fn offline_character_does_not_claim_an_unnamed_role() {
        let (book, plan, _) = book(&["sram"]);
        let mine = book
            .plan(plan)
            .unwrap()
            .assign(&[me("MonSram", "sram", false)]);
        assert!(mine.is_empty());
    }

    #[test]
    fn named_role_is_mine_even_offline() {
        let (mut book, plan, roles) = book(&["sram"]);
        book.rename_role(roles[0], "monsram").unwrap();
        let mine = book
            .plan(plan)
            .unwrap()
            .assign(&[me("MonSram", "sram", false)]);
        assert_eq!(mine[&roles[0]], "MonSram");
    }

    #[test]
    fn one_character_takes_one_role() {
        let (mut book, plan, roles) = book(&["cra", "cra"]);
        let team = [me("MonCra", "cra", true)];
        let mine = book.plan(plan).unwrap().assign(&team);
        assert_eq!(mine.keys().copied().collect::<Vec<_>>(), [roles[0]]);
        // « C'est moi » sur le second : le premier redevient celui de l'ami.
        book.link_role(roles[1], Some("MonCra".into())).unwrap();
        let mine = book.plan(plan).unwrap().assign(&team);
        assert_eq!(mine.keys().copied().collect::<Vec<_>>(), [roles[1]]);
    }

    #[test]
    fn role_named_after_a_friend_is_not_mine() {
        let (mut book, plan, roles) = book(&["cra"]);
        book.rename_role(roles[0], "CraDeLami").unwrap();
        let mine = book
            .plan(plan)
            .unwrap()
            .assign(&[me("MonCra", "cra", true)]);
        assert!(mine.is_empty());
    }

    #[test]
    fn names_are_made_unique() {
        let mut book = Book::default();
        let first = book.create(" Zuhul ");
        let second = book.create("Zuhul");
        let third = book.create("");
        assert_eq!(book.plan(first).unwrap().name, "Zuhul");
        assert_eq!(book.plan(second).unwrap().name, "Zuhul (2)");
        assert_eq!(book.plan(third).unwrap().name, "Nouveau plan");
        // Renommer un plan avec son propre nom ne le numérote pas.
        book.rename(second, "Zuhul (2)").unwrap();
        assert_eq!(book.plan(second).unwrap().name, "Zuhul (2)");
        assert!(book.rename(second, "  ").is_err());
    }

    #[test]
    fn duplicate_keeps_actions_under_new_ids() {
        let (mut book, plan, roles) = book(&["cra", "sram"]);
        book.set_actions(plan, 1, Some(roles[1]), lines(&["A", "B"]))
            .unwrap();
        book.set_actions(plan, 1, None, lines(&["Tous"])).unwrap();
        let copy = book.duplicate(plan).unwrap();
        let copy = book.plan(copy).unwrap();
        assert_eq!(copy.name, "Test (2)");
        assert!(copy.roles.iter().all(|r| !roles.contains(&r.id)));
        assert_eq!(copy.turns[0].actions[&copy.roles[1].id], ["A", "B"]);
        assert_eq!(copy.turns[0].everyone, ["Tous"]);
        assert_eq!(copy.turns[0].actions.len(), 1);
    }

    #[test]
    fn moving_a_role_keeps_its_actions() {
        let (mut book, plan, roles) = book(&["cra", "sram", "iop"]);
        book.set_actions(plan, 1, Some(roles[0]), lines(&["A"]))
            .unwrap();
        book.move_role(roles[0], 99).unwrap(); // au-delà de la fin : à la fin
        let plan = book.plan(plan).unwrap();
        assert_eq!(plan.position(roles[0]), Some(2));
        assert_eq!(plan.position(roles[1]), Some(0));
        assert_eq!(plan.turns[0].actions[&roles[0]], ["A"]);
    }

    #[test]
    fn removing_a_role_removes_its_actions_everywhere() {
        let (mut book, plan, roles) = book(&["cra", "sram"]);
        book.set_actions(plan, 1, Some(roles[0]), lines(&["A"]))
            .unwrap();
        book.set_actions(plan, 3, Some(roles[0]), lines(&["B"]))
            .unwrap();
        book.remove_role(roles[0]).unwrap();
        let plan = book.plan(plan).unwrap();
        assert_eq!(plan.position(roles[0]), None);
        assert!(plan.turns.iter().all(|t| t.actions.is_empty()));
    }

    #[test]
    fn set_actions_creates_missing_turns() {
        let (mut book, plan, roles) = book(&["cra"]);
        book.set_actions(plan, 7, Some(roles[0]), lines(&[" A ", "", "  "]))
            .unwrap();
        let turns = &book.plan(plan).unwrap().turns;
        assert_eq!(turns.len(), 7);
        assert!(turns[..6].iter().all(|t| *t == Turn::default()));
        assert_eq!(turns[6].actions[&roles[0]], ["A"]);
        book.set_actions(plan, 7, Some(roles[0]), Vec::new())
            .unwrap();
        assert!(book.plan(plan).unwrap().turns[6].actions.is_empty());
    }

    #[test]
    fn set_actions_refuses_bad_targets() {
        let (mut book, plan, _) = book(&["cra"]);
        assert!(book.set_actions(plan, 0, None, lines(&["A"])).is_err());
        assert!(book.set_actions(plan, 101, None, lines(&["A"])).is_err());
        assert!(book
            .set_actions(plan, 1, Some(9999), lines(&["A"]))
            .is_err());
        assert!(book.set_actions(9999, 1, None, lines(&["A"])).is_err());
        assert!(book.plan(plan).unwrap().turns.is_empty());
    }

    #[test]
    fn roles_and_turns_are_limited() {
        let (mut book, plan, _) = book(&["cra"; MAX_ROLES]);
        assert!(book.add_role(plan, "sram").is_err());
        assert!(book.add_role(plan, "dragon").is_err());
        for _ in 0..MAX_TURNS {
            book.add_turn(plan).unwrap();
        }
        assert!(book.add_turn(plan).is_err());
    }

    #[test]
    fn deleted_plan_is_gone() {
        let (mut book, plan, _) = book(&["cra"]);
        book.delete(plan).unwrap();
        assert!(book.plan(plan).is_none());
        assert!(book.delete(plan).is_err());
    }
}
