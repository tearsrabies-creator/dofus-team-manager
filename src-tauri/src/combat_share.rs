//! Partager un plan : un code à coller dans Discord, ou un fichier.
//!
//! Le code est une seule ligne : `DTM-PLAN1:` puis le plan en JSON,
//! compressé et écrit en base64 (lettres et chiffres). Le fichier `.dtmplan`
//! contient le même JSON, lisible.
//!
//! Un code vient de n'importe qui : sa taille est limitée à chaque étape et
//! tout est vérifié avant d'entrer dans les plans. Ce n'est que du texte :
//! rien n'y est jamais exécuté.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use flate2::{read::DeflateDecoder, write::DeflateEncoder, Compression};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};

use crate::classes;
use crate::combat::{Book, Plan, MAX_ROLES, MAX_TURNS};

/// La version du format. À augmenter si un ancien DTM ne peut plus lire les
/// nouveaux plans.
const VERSION: u32 = 1;
const PREFIX: &str = "DTM-PLAN";
/// La taille maximale d'un code (compressé), et celle du plan décompressé.
pub const MAX_CODE_BYTES: usize = 65_536;
pub const MAX_JSON_BYTES: usize = 1_048_576;

const NEWER: &str = "Ce code vient d'une version plus récente de Dofus Team Manager.";
const TOO_BIG: &str = "Ce plan est trop gros.";
const DAMAGED: &str = "Ce code est abîmé ou incomplet.";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SharedRole {
    pub class: String,
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SharedTurn {
    /// Une liste d'actions par rôle, dans l'ordre de jeu.
    pub actions: Vec<Vec<String>>,
    #[serde(default)]
    pub everyone: Vec<String>,
}

/// Un plan tel qu'il voyage : sans nos identifiants ni « C'est moi ».
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SharedPlan {
    pub v: u32,
    pub name: String,
    pub roles: Vec<SharedRole>,
    pub turns: Vec<SharedTurn>,
}

pub fn from_plan(plan: &Plan) -> SharedPlan {
    let roles = plan.roles.iter().map(|role| SharedRole {
        class: role.class.clone(),
        name: role.name.clone(),
    });
    let turns = plan.turns.iter().map(|turn| SharedTurn {
        actions: plan
            .roles
            .iter()
            .map(|role| turn.actions.get(&role.id).cloned().unwrap_or_default())
            .collect(),
        everyone: turn.everyone.clone(),
    });
    SharedPlan {
        v: VERSION,
        name: plan.name.clone(),
        roles: roles.collect(),
        turns: turns.collect(),
    }
}

/// Compresse et encode un texte JSON.
fn encode(json: &[u8]) -> Result<String, String> {
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(json).map_err(|e| e.to_string())?;
    let compressed = encoder.finish().map_err(|e| e.to_string())?;
    Ok(format!(
        "{PREFIX}{VERSION}:{}",
        URL_SAFE_NO_PAD.encode(compressed)
    ))
}

/// Un texte prêt à partager, s'il n'est pas trop gros pour être relu.
fn limited(text: String, max: usize) -> Result<String, String> {
    if text.len() > max {
        return Err(TOO_BIG.into());
    }
    Ok(text)
}

/// Le code à copier.
pub fn to_code(plan: &Plan) -> Result<String, String> {
    let json = serde_json::to_string(&from_plan(plan)).map_err(|e| e.to_string())?;
    let json = limited(json, MAX_JSON_BYTES)?;
    limited(encode(json.as_bytes())?, MAX_CODE_BYTES)
}

/// Le contenu du fichier `.dtmplan`.
pub fn to_file(plan: &Plan) -> Result<String, String> {
    let json = serde_json::to_string_pretty(&from_plan(plan)).map_err(|e| e.to_string())?;
    limited(json, MAX_JSON_BYTES)
}

/// Le JSON contenu dans un code (déjà débarrassé de ses espaces).
fn decode(code: &str) -> Result<String, String> {
    if code.len() > MAX_CODE_BYTES {
        return Err(TOO_BIG.into());
    }
    let (version, data) = code
        .strip_prefix(PREFIX)
        .and_then(|rest| rest.split_once(':'))
        .ok_or(DAMAGED)?;
    if version.parse::<u32>().map_err(|_| DAMAGED)? != VERSION {
        return Err(NEWER.into());
    }
    let compressed = URL_SAFE_NO_PAD.decode(data).map_err(|_| DAMAGED)?;
    // On s'arrête juste après la limite : un petit code peut se décompresser
    // en un texte gigantesque.
    let mut json = Vec::new();
    DeflateDecoder::new(compressed.as_slice())
        .take(MAX_JSON_BYTES as u64 + 1)
        .read_to_end(&mut json)
        .map_err(|_| DAMAGED)?;
    if json.len() > MAX_JSON_BYTES {
        return Err(TOO_BIG.into());
    }
    String::from_utf8(json).map_err(|_| DAMAGED.into())
}

/// Lit un code collé ou le contenu d'un fichier, et vérifie tout.
pub fn read(text: &str) -> Result<SharedPlan, String> {
    if text.len() > MAX_JSON_BYTES {
        return Err(TOO_BIG.into());
    }
    // Discord peut couper un code en lignes ou l'entourer de ```.
    let code: String = text
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '`')
        .collect();
    let json = if code.starts_with(PREFIX) {
        decode(&code)?
    } else {
        text.to_string()
    };
    // La version d'abord : un format plus récent peut avoir d'autres champs.
    let value: serde_json::Value = serde_json::from_str(&json).map_err(|_| DAMAGED)?;
    match value.get("v").and_then(serde_json::Value::as_u64) {
        Some(v) if v == u64::from(VERSION) => {}
        Some(_) => return Err(NEWER.into()),
        None => return Err(DAMAGED.into()),
    }
    let shared: SharedPlan = serde_json::from_value(value).map_err(|_| DAMAGED)?;
    if shared.roles.len() > MAX_ROLES || shared.turns.len() > MAX_TURNS {
        return Err(TOO_BIG.into());
    }
    let known_classes = shared
        .roles
        .iter()
        .all(|r| classes::find(&r.class).is_some());
    let complete = shared
        .turns
        .iter()
        .all(|t| t.actions.len() == shared.roles.len());
    if !known_classes || !complete {
        return Err(DAMAGED.into());
    }
    Ok(shared)
}

/// Ajoute un plan reçu, toujours comme un nouveau plan.
///
/// # Errors
///
/// En pratique jamais pour un plan rendu par `read`, qui a tout vérifié.
pub fn add_to(book: &mut Book, shared: SharedPlan) -> Result<u64, String> {
    let plan = book.create(&shared.name);
    let mut roles = Vec::new();
    for role in shared.roles {
        let id = book.add_role(plan, &role.class)?;
        book.rename_role(id, &role.name)?;
        roles.push(id);
    }
    for (number, turn) in (1..).zip(shared.turns) {
        book.set_actions(plan, number, None, turn.everyone)?;
        for (role, lines) in roles.iter().zip(turn.actions) {
            book.set_actions(plan, number, Some(*role), lines)?;
        }
    }
    Ok(plan)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> (Book, u64) {
        let mut book = Book::default();
        let id = book.create("Zuhul — crêpes");
        let cra = book.add_role(id, "cra").unwrap();
        let sram = book.add_role(id, "sram").unwrap();
        book.rename_role(cra, "CraDeLami").unwrap();
        book.link_role(sram, Some("NomSecret".into())).unwrap();
        book.set_actions(id, 1, Some(sram), vec!["Été ; A".into(), "B".into()])
            .unwrap();
        book.set_actions(id, 3, None, vec!["Tous à table".into()])
            .unwrap();
        (book, id)
    }

    fn check_copy(text: &str) {
        let (mut book, id) = sample();
        let shared = read(text).unwrap();
        assert_eq!(shared, from_plan(book.plan(id).unwrap()));
        let copy = add_to(&mut book, shared).unwrap();
        let copy = book.plan(copy).unwrap();
        assert_eq!(copy.name, "Zuhul — crêpes (2)");
        assert_eq!(copy.roles[0].name, "CraDeLami");
        assert_eq!(copy.roles[1].class, "sram");
        assert_eq!(copy.roles[1].linked, None);
        assert_eq!(copy.turns.len(), 3);
        assert_eq!(copy.turns[0].actions[&copy.roles[1].id], ["Été ; A", "B"]);
        assert_eq!(copy.turns[0].actions.len(), 1);
        assert_eq!(copy.turns[2].everyone, ["Tous à table"]);
    }

    #[test]
    fn code_roundtrip() {
        let (book, id) = sample();
        let code = to_code(book.plan(id).unwrap()).unwrap();
        assert!(code.starts_with("DTM-PLAN1:"));
        check_copy(&code);
    }

    #[test]
    fn file_roundtrip() {
        let (book, id) = sample();
        check_copy(&to_file(book.plan(id).unwrap()).unwrap());
    }

    #[test]
    fn manual_links_are_not_shared() {
        let (book, id) = sample();
        assert!(!to_file(book.plan(id).unwrap())
            .unwrap()
            .contains("NomSecret"));
    }

    #[test]
    fn pasted_code_with_line_breaks_is_read() {
        let (book, id) = sample();
        let code = to_code(book.plan(id).unwrap()).unwrap();
        let broken: Vec<String> = code
            .as_bytes()
            .chunks(80)
            .map(|c| String::from_utf8(c.to_vec()).unwrap())
            .collect();
        check_copy(&format!("```\n{}\n```  ", broken.join("\r\n")));
    }

    #[test]
    fn newer_version_is_refused() {
        assert_eq!(read("DTM-PLAN2:abc").unwrap_err(), NEWER);
        let file = r#"{"v":2,"autre":"format"}"#;
        assert_eq!(read(file).unwrap_err(), NEWER);
    }

    #[test]
    fn damaged_code_is_refused() {
        let (book, id) = sample();
        let code = to_code(book.plan(id).unwrap()).unwrap();
        for text in [
            &code[..code.len() * 2 / 3],
            "DTM-PLAN1:@@@",
            "DTM-PLAN1:",
            "bonjour",
            "",
            r#"{"v":1,"name":"x","roles":[{"class":"dragon","name":""}],"turns":[]}"#,
            r#"{"v":1,"name":"x","roles":[],"turns":[{"actions":[["A"]],"everyone":[]}]}"#,
        ] {
            assert_eq!(read(text).unwrap_err(), DAMAGED, "{text}");
        }
    }

    #[test]
    fn huge_input_is_refused() {
        assert_eq!(read(&" ".repeat(MAX_JSON_BYTES + 1)).unwrap_err(), TOO_BIG);
        let long_code = format!("DTM-PLAN1:{}", "a".repeat(MAX_CODE_BYTES));
        assert_eq!(read(&long_code).unwrap_err(), TOO_BIG);
        // Un petit code, énorme une fois décompressé.
        let bomb = encode(&vec![b' '; 2 * 1024 * 1024]).unwrap();
        assert!(bomb.len() < MAX_CODE_BYTES);
        assert_eq!(read(&bomb).unwrap_err(), TOO_BIG);
    }

    #[test]
    fn too_many_turns_or_roles_is_refused() {
        let role = SharedRole {
            class: "cra".into(),
            name: String::new(),
        };
        let plan = |roles: usize, turns: usize| {
            let shared = SharedPlan {
                v: 1,
                name: "x".into(),
                roles: vec![role.clone(); roles],
                turns: vec![
                    SharedTurn {
                        actions: vec![Vec::new(); roles],
                        everyone: Vec::new()
                    };
                    turns
                ],
            };
            read(&serde_json::to_string(&shared).unwrap())
        };
        assert!(plan(MAX_ROLES, MAX_TURNS).is_ok());
        assert_eq!(plan(MAX_ROLES + 1, 1).unwrap_err(), TOO_BIG);
        assert_eq!(plan(1, MAX_TURNS + 1).unwrap_err(), TOO_BIG);
    }

    #[test]
    fn exported_plan_can_always_be_imported() {
        // Un plan trop gros pour être relu est refusé dès l'export.
        let mut book = Book::default();
        let id = book.create("Énorme");
        book.set_actions(id, 1, None, vec!["é".repeat(MAX_JSON_BYTES)])
            .unwrap();
        assert_eq!(to_code(book.plan(id).unwrap()).unwrap_err(), TOO_BIG);
        assert_eq!(to_file(book.plan(id).unwrap()).unwrap_err(), TOO_BIG);
    }
}
