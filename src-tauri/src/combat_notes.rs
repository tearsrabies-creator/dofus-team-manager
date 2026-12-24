//! Lire des notes de combat collées telles quelles, pour remplir un plan :
//!
//! ```text
//! 1. Sram T1 : Guet-apens ; Brume
//! T7 consigne pour tout le monde
//! ```
//!
//! Une ligne se lit `[numéro.] [qui] Tn [:] actions`. Les lignes qu'on ne
//! comprend pas sont rendues à l'utilisateur, jamais perdues en silence.

use std::collections::HashMap;

use crate::classes;
use crate::combat::{Book, Plan, MAX_ROLES, MAX_TURNS, UNKNOWN_PLAN};

/// Une ligne de notes découpée.
struct Note<'a> {
    /// « Sram », « Cra 2 », un pseudo... ; vide : pour tous.
    target: &'a str,
    turn: u32,
    actions: Vec<String>,
}

/// Retire ce qui numérote la ligne : « 1. », « 10) », « - »...
fn strip_number(line: &str) -> &str {
    let line = line.trim();
    if let Some(rest) = line.strip_prefix(['-', '•', '*']) {
        return rest.trim_start();
    }
    let rest = line.trim_start_matches(|c: char| c.is_ascii_digit());
    match rest.strip_prefix(['.', ')']) {
        Some(after) if rest.len() < line.len() => after.trim_start(),
        _ => line,
    }
}

/// Découpe une ligne, ou `None` si elle n'a pas la forme attendue.
fn parse_line(line: &str) -> Option<Note<'_>> {
    let line = strip_number(line);
    let mut word_start = true;
    for (index, c) in line.char_indices() {
        if word_start && matches!(c, 't' | 'T') {
            let after = &line[index + 1..];
            let rest = after.trim_start_matches(|c: char| c.is_ascii_digit());
            let digits = &after[..after.len() - rest.len()];
            let ends = rest
                .chars()
                .next()
                .is_none_or(|next| next == ':' || next.is_whitespace());
            if !digits.is_empty() && ends {
                // Un nombre trop grand pour un `u32` rend `None` ici aussi.
                let turn: u32 = digits.parse().ok()?;
                let text = rest.trim_start();
                let text = text.strip_prefix(':').unwrap_or(text);
                let actions: Vec<String> = text
                    .split(';')
                    .map(|part| part.trim().to_string())
                    .filter(|part| !part.is_empty())
                    .collect();
                let valid = (1..=MAX_TURNS).contains(&usize::try_from(turn).ok()?);
                return (valid && !actions.is_empty()).then_some(Note {
                    target: line[..index].trim(),
                    turn,
                    actions,
                });
            }
        }
        word_start = c.is_whitespace();
    }
    None
}

/// « Cra 2 » → la classe et le numéro ; « Cra » → la classe seule.
fn parse_class(target: &str) -> Option<(&'static str, Option<usize>)> {
    let folded = classes::fold(target);
    let name = folded.trim_end_matches(|c: char| c.is_ascii_digit());
    let class = classes::find(name)?;
    match &folded[name.len()..] {
        "" => Some((class, None)),
        digits => {
            let number = digits.parse().ok()?;
            (number >= 1).then_some((class, Some(number)))
        }
    }
}

/// Les rôles de cette classe, dans l'ordre de jeu.
fn roles_of_class(plan: &Plan, class: &str) -> Vec<u64> {
    let same = plan.roles.iter().filter(|r| r.class == class);
    same.map(|r| r.id).collect()
}

/// Ajoute les notes au plan et rend les lignes illisibles.
///
/// # Errors
///
/// Seulement si le plan n'existe pas.
pub fn import(book: &mut Book, plan_id: u64, text: &str) -> Result<Vec<String>, String> {
    let plan = book.plan(plan_id).ok_or(UNKNOWN_PLAN)?;
    // Les classes déjà là : l'utilisateur a choisi combien il y en a. Pour
    // les autres, les notes elles-mêmes disent combien de rôles créer.
    let known: Vec<String> = plan.roles.iter().map(|r| r.class.clone()).collect();
    let mut seen: HashMap<(&str, u32), usize> = HashMap::new();
    let mut unreadable = Vec::new();

    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let done = parse_line(line).and_then(|note| {
            let role = if note.target.is_empty() || classes::fold(note.target) == "tous" {
                None
            } else if let Some(role) = book.plan(plan_id)?.role_of(note.target) {
                Some(role)
            } else {
                let (class, number) = parse_class(note.target)?;
                // Sans numéro, la 2e ligne d'une classe au même tour parle
                // du 2e personnage de cette classe.
                let wanted = number.unwrap_or_else(|| {
                    let count = seen.entry((class, note.turn)).or_default();
                    *count += 1;
                    *count
                });
                let roles = roles_of_class(book.plan(plan_id)?, class);
                let may_create = !known.iter().any(|k| k == class);
                Some(match roles.get(wanted - 1) {
                    Some(role) => *role,
                    None if may_create => create_up_to(book, plan_id, class, wanted)?,
                    None if number.is_none() => *roles.last()?,
                    None => return None, // « Cra 3 » dans un plan à deux Cra
                })
            };
            let plan = book.plan(plan_id)?;
            let index = usize::try_from(note.turn).ok()? - 1;
            let mut lines = match (plan.turns.get(index), role) {
                (None, _) => Vec::new(),
                (Some(turn), None) => turn.everyone.clone(),
                (Some(turn), Some(id)) => turn.actions.get(&id).cloned().unwrap_or_default(),
            };
            lines.extend(note.actions);
            book.set_actions(plan_id, note.turn, role, lines).ok()
        });
        if done.is_none() {
            unreadable.push(line.trim().to_string());
        }
    }
    Ok(unreadable)
}

/// Crée des rôles jusqu'à en avoir `wanted` de cette classe, et rend le
/// dernier. `None`, sans rien créer, s'il n'y a pas assez de place.
fn create_up_to(book: &mut Book, plan: u64, class: &str, wanted: usize) -> Option<u64> {
    if wanted > MAX_ROLES {
        return None;
    }
    let missing = wanted - roles_of_class(book.plan(plan)?, class).len();
    if book.plan(plan)?.roles.len() + missing > MAX_ROLES {
        return None;
    }
    let mut last = None;
    for _ in 0..missing {
        last = book.add_role(plan, class).ok();
    }
    last
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTES: &str = "1. Elio T1 : A, puis B
2. Zobal T1 : A + B, double C + D
3. Enu T1 : faire cuire des crêpes
4. Sram T1 : A sur les 2 mobs ; B (nécessaire ?) ; C
5. Cra T1 D + E
6. Hupper T1 : E (à revoir ?)
7. Cra T1 : un peu de A (2 fois), B
8. Enu T2 : retourner les crêpes ?
9. T7 Manger les crêpes
10. Tous T8 : faire la vaisselle (les 2 plus lents)";

    fn empty() -> (Book, u64) {
        let mut book = Book::default();
        let plan = book.create("Test");
        (book, plan)
    }

    /// Les actions du rôle à la position `role`, au tour `turn`.
    fn actions(book: &Book, plan: u64, turn: usize, role: usize) -> Vec<String> {
        let plan = book.plan(plan).unwrap();
        plan.turns[turn - 1]
            .actions
            .get(&plan.roles[role].id)
            .cloned()
            .unwrap_or_default()
    }

    #[test]
    fn notes_import_without_a_loss() {
        let (mut book, id) = empty();
        assert_eq!(import(&mut book, id, NOTES).unwrap(), Vec::<String>::new());
        let plan = book.plan(id).unwrap();
        let classes: Vec<&str> = plan.roles.iter().map(|r| r.class.as_str()).collect();
        assert_eq!(
            classes,
            [
                "eliotrope",
                "zobal",
                "enutrof",
                "sram",
                "cra",
                "huppermage",
                "cra"
            ]
        );
        assert_eq!(plan.turns.len(), 8);
        assert_eq!(plan.turns[6].everyone, ["Manger les crêpes"]);
        assert_eq!(
            plan.turns[7].everyone,
            ["faire la vaisselle (les 2 plus lents)"]
        );
        assert_eq!(actions(&book, id, 1, 0), ["A, puis B"]);
        assert_eq!(
            actions(&book, id, 1, 3),
            ["A sur les 2 mobs", "B (nécessaire ?)", "C"]
        );
        assert_eq!(actions(&book, id, 1, 4), ["D + E"]);
        assert_eq!(actions(&book, id, 1, 6), ["un peu de A (2 fois), B"]);
        assert_eq!(actions(&book, id, 2, 2), ["retourner les crêpes ?"]);
    }

    #[test]
    fn existing_class_takes_extra_lines() {
        let (mut book, id) = empty();
        book.add_role(id, "cra").unwrap();
        import(&mut book, id, "Cra T1 A\nCra T1 B").unwrap();
        assert_eq!(book.plan(id).unwrap().roles.len(), 1);
        assert_eq!(actions(&book, id, 1, 0), ["A", "B"]);
    }

    #[test]
    fn character_name_is_accepted() {
        let (mut book, id) = empty();
        let role = book.add_role(id, "sram").unwrap();
        book.rename_role(role, "MonSram").unwrap();
        assert!(import(&mut book, id, "monsram T2 : A").unwrap().is_empty());
        assert_eq!(actions(&book, id, 2, 0), ["A"]);
    }

    #[test]
    fn numbered_class_targets_the_nth_role() {
        let (mut book, id) = empty();
        book.add_role(id, "cra").unwrap();
        book.add_role(id, "cra").unwrap();
        assert!(import(&mut book, id, "Cra 2 T1 A").unwrap().is_empty());
        assert_eq!(actions(&book, id, 1, 0), Vec::<String>::new());
        assert_eq!(actions(&book, id, 1, 1), ["A"]);
        // Il n'y a pas de troisième Cra : on le signale.
        assert_eq!(import(&mut book, id, "Cra 3 T1 A").unwrap(), ["Cra 3 T1 A"]);
    }

    #[test]
    fn numbered_classes_create_missing_roles() {
        let (mut book, id) = empty();
        assert!(import(&mut book, id, "Cra 1 T1 A\nCra 2 T1 B")
            .unwrap()
            .is_empty());
        assert_eq!(book.plan(id).unwrap().roles.len(), 2);
        assert_eq!(actions(&book, id, 1, 1), ["B"]);
        let absurd = "Iop 99999 T1 A";
        assert_eq!(import(&mut book, id, absurd).unwrap(), [absurd]);
        // Le plus grand nombre possible : l'addition ne doit pas déborder.
        let huge = format!("Iop {} T1 A", usize::MAX);
        assert_eq!(import(&mut book, id, &huge).unwrap(), [huge]);
    }

    #[test]
    fn import_adds_to_existing_cells() {
        let (mut book, id) = empty();
        import(&mut book, id, "Cra T1 A\nT1 X").unwrap();
        import(&mut book, id, "Cra T1 B\nTous T1 Y").unwrap();
        assert_eq!(actions(&book, id, 1, 0), ["A", "B"]);
        assert_eq!(book.plan(id).unwrap().turns[0].everyone, ["X", "Y"]);
    }

    #[test]
    fn unreadable_lines_are_returned() {
        let (mut book, id) = empty();
        let bad = [
            "Bonjour",
            "Dragon T1 : feu",
            "Cra T0 x",
            "Cra T99999999 x",
            "Cra T99999999999999999999 x",
            "Cra T1 :",
            "Cra T1 ; ;",
        ];
        assert_eq!(import(&mut book, id, &bad.join("\n\n")).unwrap(), bad);
        assert_eq!(book.plan(id).unwrap().roles.len(), 0);
        assert!(book.plan(id).unwrap().turns.is_empty());
    }

    #[test]
    fn windows_line_endings() {
        let (mut book, id) = empty();
        assert!(import(&mut book, id, "Cra T1 x\r\nSram t1: y\r\n")
            .unwrap()
            .is_empty());
        assert_eq!(actions(&book, id, 1, 0), ["x"]);
        assert_eq!(actions(&book, id, 1, 1), ["y"]);
    }

    #[test]
    fn full_plan_reports_the_extra_roles() {
        let (mut book, id) = empty();
        for _ in 0..crate::combat::MAX_ROLES {
            book.add_role(id, "cra").unwrap();
        }
        assert_eq!(import(&mut book, id, "Sram T1 A").unwrap(), ["Sram T1 A"]);
    }

    #[test]
    fn unknown_plan_is_an_error() {
        assert!(import(&mut Book::default(), 1, "Cra T1 A").is_err());
    }
}
