//! Les séances de PL (« power leveling ») : des clients, personnages
//! d'autres joueurs, paient des combats ; à chaque combat terminé, chacun en
//! perd un. Ce module contient les règles, sans rien d'autre (ni fichier ni
//! fenêtre) : elles sont ainsi faciles à tester.
//!
//! L'argent se compte en kamas, avec des entiers (`u64`) : pas de virgule,
//! donc pas d'erreur d'arrondi.

use serde::{Deserialize, Serialize};

/// Le prix d'un combat proposé à la toute première séance.
pub const DEFAULT_PRICE: u64 = 10_000;

/// Le journal gardé dans la séance (pour l'écran) ne dépasse pas ce nombre
/// d'entrées. Le fichier `pl.log`, lui, garde tout.
pub const JOURNAL_MAX: usize = 200;

/// Un achat de combats, au prix unitaire du moment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Lot {
    pub id: u64,
    pub count: u32,
    pub price: u64,
}

/// Un client et ses achats.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Client {
    pub name: String,
    pub custom_price: Option<u64>,
    pub lots: Vec<Lot>,
}

/// Un combat retiré à un client lors d'un « combat terminé ».
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Consumed {
    pub client: String,
    pub lot_id: u64,
    pub price: u64,
}

/// Un « combat terminé » : un combat retiré à chaque client concerné.
pub type Fight = Vec<Consumed>;

/// Le type d'une entrée du journal (il choisit sa couleur à l'écran).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EntryKind {
    NewClient,
    Payment,
    Fight,
    Undo,
    Price,
    ClientPrice,
    Correction,
    Removed,
    EndSession,
}

/// Une entrée du journal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub at: String,
    pub kind: EntryKind,
    pub title: String,
    pub detail: String,
    pub lines: Vec<String>,
}

/// La séance en cours.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Session {
    pub active: bool,
    pub price: u64,
    pub clients: Vec<Client>,
    pub collected: u64,
    pub earned: u64,
    pub history: Vec<Fight>,
    pub journal: Vec<Entry>,
    pub next_lot_id: u64,
}

impl Default for Session {
    fn default() -> Self {
        Session {
            active: false,
            price: DEFAULT_PRICE,
            clients: Vec::new(),
            collected: 0,
            earned: 0,
            history: Vec::new(),
            journal: Vec::new(),
            next_lot_id: 1,
        }
    }
}

/// Ce que l'interface (ou un raccourci) demande de faire.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum PlAction {
    AddClient {
        name: String,
        count: u32,
        price: Option<u64>,
    },
    Buy {
        name: String,
        count: u32,
    },
    SetPrice {
        price: u64,
    },
    SetClientPrice {
        name: String,
        price: Option<u64>,
    },
    Fight,
    Undo,
    Correct {
        name: String,
    },
    Remove {
        name: String,
    },
    EndSession,
    SetActive {
        active: bool,
    },
}

/// Combats restants d'un client (tous ses lots).
#[must_use]
pub fn remaining(client: &Client) -> u32 {
    client.lots.iter().map(|l| l.count).sum()
}

/// Ce qu'il faudrait rendre à un client s'il s'arrêtait : ses combats
/// restants, chacun au prix auquel il a été payé.
#[must_use]
pub fn owed(client: &Client) -> u64 {
    client
        .lots
        .iter()
        .map(|l| u64::from(l.count) * l.price)
        .sum()
}

/// Un montant en kamas, à la française : « 10 000 k ». Les chiffres sont
/// groupés par trois avec une espace fine insécable (U+202F), qui ne coupe
/// jamais un nombre en fin de ligne. L'interface (pl.ts) fait de même.
#[must_use]
pub fn kamas(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        // Une espace avant chaque groupe de trois chiffres, sauf au début.
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('\u{202F}');
        }
        out.push(digit);
    }
    out + " k"
}

/// « 0 combat », « 1 combat », « 4 combats ».
#[must_use]
pub fn combats(n: u32) -> String {
    format!("{n} combat{}", if n > 1 { "s" } else { "" })
}

/// Ce qu'une action veut écrire au journal ; l'horodatage est ajouté par
/// `apply`.
struct Draft {
    kind: EntryKind,
    title: &'static str,
    detail: String,
    lines: Vec<String>,
}

impl Session {
    /// Le prix unitaire d'un client : son prix perso, sinon le prix d'un combat.
    #[must_use]
    pub fn unit_price(&self, client: &Client) -> u64 {
        client.custom_price.unwrap_or(self.price)
    }

    /// Applique une action. Rend l'entrée écrite au journal, ou `None` si
    /// rien n'a changé (par exemple « combat terminé » sans combat restant).
    ///
    /// # Errors
    ///
    /// Un message en français si l'action est invalide : nom vide, client
    /// inconnu, nombre de combats nul. La séance n'est alors pas modifiée.
    pub fn apply(&mut self, action: PlAction, at: &str) -> Result<Option<Entry>, String> {
        let draft = match action {
            PlAction::AddClient { name, count, price } => {
                Some(self.add_client(&name, count, price)?)
            }
            PlAction::Buy { name, count } => {
                let index = self.find(&name)?;
                Some(self.buy(index, count)?)
            }
            PlAction::SetPrice { price } => self.set_price(price),
            PlAction::SetClientPrice { name, price } => self.set_client_price(&name, price)?,
            PlAction::Fight => self.fight(),
            PlAction::Undo => self.undo(),
            PlAction::Correct { name } => self.correct(&name)?,
            PlAction::Remove { name } => Some(self.remove(&name)?),
            PlAction::EndSession => Some(self.end_session()),
            PlAction::SetActive { active } => {
                self.active = active;
                None
            }
        };
        Ok(draft.map(|d| {
            let entry = Entry {
                at: at.to_string(),
                kind: d.kind,
                title: d.title.to_string(),
                detail: d.detail,
                lines: d.lines,
            };
            self.journal.push(entry.clone());
            if self.journal.len() > JOURNAL_MAX {
                let excess = self.journal.len() - JOURNAL_MAX;
                self.journal.drain(..excess);
            }
            entry
        }))
    }

    /// La position d'un client, d'après son nom (espaces autour et
    /// majuscules ignorées).
    fn find(&self, name: &str) -> Result<usize, String> {
        let wanted = name.trim().to_lowercase();
        self.clients
            .iter()
            .position(|c| c.name.to_lowercase() == wanted)
            .ok_or_else(|| format!("Client inconnu : {}", name.trim()))
    }

    /// Un prix égal au prix d'un combat n'est pas un prix perso.
    fn custom(&self, price: Option<u64>) -> Option<u64> {
        price.filter(|p| *p != self.price)
    }

    /// « Nom : 4 combats », pour chaque client.
    fn rest_lines(&self) -> Vec<String> {
        self.clients
            .iter()
            .map(|c| format!("{} : {}", c.name, combats(remaining(c))))
            .collect()
    }

    fn add_client(&mut self, name: &str, count: u32, price: Option<u64>) -> Result<Draft, String> {
        let name = name.trim();
        if name.is_empty() {
            return Err("Le nom du client est vide.".into());
        }
        if count == 0 {
            return Err("Le nombre de combats doit être d'au moins 1.".into());
        }
        // Déjà client : c'est un nouveau paiement, au prix tapé s'il y en a un
        // (qui devient son prix unitaire ; vide : il garde le sien).
        if let Ok(index) = self.find(name) {
            let old = self.unit_price(&self.clients[index]);
            if price.is_some() {
                self.clients[index].custom_price = self.custom(price);
            }
            let new = self.unit_price(&self.clients[index]);
            let mut draft = self.buy(index, count)?;
            if new != old {
                draft.detail = format!(
                    "— prix unitaire de {} : {} → {}",
                    self.clients[index].name,
                    kamas(old),
                    kamas(new)
                );
            }
            return Ok(draft);
        }
        let custom_price = self.custom(price);
        let unit = custom_price.unwrap_or(self.price);
        let total = u64::from(count) * unit;
        self.clients.push(Client {
            name: name.to_string(),
            custom_price,
            lots: vec![Lot {
                id: self.next_lot_id,
                count,
                price: unit,
            }],
        });
        self.next_lot_id += 1;
        self.collected += total;
        Ok(Draft {
            kind: EntryKind::NewClient,
            title: "Nouveau client",
            detail: String::new(),
            lines: vec![format!(
                "{name} : {} à {}{} ({})",
                combats(count),
                kamas(unit),
                if custom_price.is_some() {
                    " (prix perso)"
                } else {
                    ""
                },
                kamas(total)
            )],
        })
    }

    fn buy(&mut self, index: usize, count: u32) -> Result<Draft, String> {
        if count == 0 {
            return Err("Le nombre de combats doit être d'au moins 1.".into());
        }
        let unit = self.unit_price(&self.clients[index]);
        let total = u64::from(count) * unit;
        let id = self.next_lot_id;
        self.next_lot_id += 1;
        self.collected += total;
        let client = &mut self.clients[index];
        client.lots.push(Lot {
            id,
            count,
            price: unit,
        });
        Ok(Draft {
            kind: EntryKind::Payment,
            title: "Paiement",
            detail: String::new(),
            lines: vec![format!(
                "{} : +{} à {} ({}), reste {}",
                client.name,
                combats(count),
                kamas(unit),
                kamas(total),
                combats(remaining(client))
            )],
        })
    }

    fn set_price(&mut self, price: u64) -> Option<Draft> {
        if price == self.price {
            return None;
        }
        let old = self.price;
        self.price = price;
        // Les clients sans prix perso suivent le nouveau prix pour leurs
        // prochains achats (les combats déjà payés gardent leur prix).
        let followers: Vec<String> = self
            .clients
            .iter()
            .filter(|c| c.custom_price.is_none())
            .map(|c| c.name.clone())
            .collect();
        let mut detail = format!("{} → {}", kamas(old), kamas(price));
        if !followers.is_empty() {
            detail.push_str(" — s'applique aussi à :");
        }
        Some(Draft {
            kind: EntryKind::Price,
            title: "Prix d'un combat",
            detail,
            lines: followers,
        })
    }

    fn set_client_price(
        &mut self,
        name: &str,
        price: Option<u64>,
    ) -> Result<Option<Draft>, String> {
        let index = self.find(name)?;
        let custom_price = self.custom(price);
        let old = self.unit_price(&self.clients[index]);
        if self.clients[index].custom_price == custom_price {
            return Ok(None);
        }
        let client = &mut self.clients[index];
        client.custom_price = custom_price;
        let new = custom_price.unwrap_or(self.price);
        Ok(Some(Draft {
            kind: EntryKind::ClientPrice,
            title: "Prix unitaire",
            detail: format!(
                "— {} : {} → {}{}",
                client.name,
                kamas(old),
                kamas(new),
                if custom_price.is_none() {
                    " (prix d'un combat)"
                } else {
                    ""
                }
            ),
            lines: Vec::new(),
        }))
    }

    fn fight(&mut self) -> Option<Draft> {
        let mut fight: Fight = Vec::new();
        for client in &mut self.clients {
            // Le plus ancien lot non vide : on consomme dans l'ordre d'achat.
            if let Some(lot) = client.lots.iter_mut().find(|l| l.count > 0) {
                lot.count -= 1;
                self.earned += lot.price;
                fight.push(Consumed {
                    client: client.name.clone(),
                    lot_id: lot.id,
                    price: lot.price,
                });
            }
        }
        if fight.is_empty() {
            return None;
        }
        self.history.push(fight);
        Some(Draft {
            kind: EntryKind::Fight,
            title: "Fin de combat",
            detail: "— reste :".into(),
            lines: self.rest_lines(),
        })
    }

    fn undo(&mut self) -> Option<Draft> {
        let fight = self.history.pop()?;
        for consumed in fight {
            // Les lots ne sont jamais supprimés (ils restent à 0) : on
            // retrouve toujours celui d'origine par son identifiant, unique
            // pour toute la séance. Un client retiré entre-temps n'a plus de
            // lot : son combat reste gagné.
            let lot = self
                .clients
                .iter_mut()
                .flat_map(|c| c.lots.iter_mut())
                .find(|l| l.id == consumed.lot_id);
            if let Some(lot) = lot {
                lot.count += 1;
                self.earned = self.earned.saturating_sub(consumed.price);
            }
        }
        Some(Draft {
            kind: EntryKind::Undo,
            title: "Combat annulé",
            detail: "— reste :".into(),
            lines: self.rest_lines(),
        })
    }

    fn correct(&mut self, name: &str) -> Result<Option<Draft>, String> {
        let index = self.find(name)?;
        let client = &mut self.clients[index];
        // Le plus récent lot non vide : c'est l'achat saisi par erreur.
        let Some(lot) = client.lots.iter_mut().rev().find(|l| l.count > 0) else {
            return Ok(None);
        };
        lot.count -= 1;
        self.collected = self.collected.saturating_sub(lot.price);
        Ok(Some(Draft {
            kind: EntryKind::Correction,
            title: "Correction",
            detail: String::new(),
            lines: vec![format!(
                "{} : −1 combat, reste {}",
                client.name,
                combats(remaining(client))
            )],
        }))
    }

    fn remove(&mut self, name: &str) -> Result<Draft, String> {
        let index = self.find(name)?;
        let client = self.clients.remove(index);
        let left = remaining(&client);
        let refund = owed(&client);
        // On rembourse ce qui n'a pas été fait ; les combats faits restent gagnés.
        self.collected = self.collected.saturating_sub(refund);
        let line = if left > 0 {
            format!(
                "{} : {} non fait{}, {} à rendre",
                client.name,
                combats(left),
                if left > 1 { "s" } else { "" },
                kamas(refund)
            )
        } else {
            client.name
        };
        Ok(Draft {
            kind: EntryKind::Removed,
            title: "Client retiré",
            detail: String::new(),
            lines: vec![line],
        })
    }

    fn end_session(&mut self) -> Draft {
        let to_refund: u64 = self.clients.iter().map(owed).sum();
        let lines = self
            .clients
            .iter()
            .filter(|c| remaining(c) > 0)
            .map(|c| {
                format!(
                    "{} : {}, {} à rendre",
                    c.name,
                    combats(remaining(c)),
                    kamas(owed(c))
                )
            })
            .collect();
        let detail = format!(
            "— encaissé {}, gagné {}, à rendre {}",
            kamas(self.collected),
            kamas(self.earned),
            kamas(to_refund)
        );
        self.clients.clear();
        self.history.clear();
        self.collected = 0;
        self.earned = 0;
        Draft {
            kind: EntryKind::EndSession,
            title: "Fin de session",
            detail,
            lines,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: &str = "2026-12-18 14:00:00";

    fn run(session: &mut Session, action: PlAction) -> Option<Entry> {
        session.apply(action, AT).expect("action valide")
    }

    fn add(session: &mut Session, name: &str, count: u32) -> Option<Entry> {
        run(
            session,
            PlAction::AddClient {
                name: name.into(),
                count,
                price: None,
            },
        )
    }

    fn client<'a>(session: &'a Session, name: &str) -> &'a Client {
        session
            .clients
            .iter()
            .find(|c| c.name == name)
            .expect("client présent")
    }

    #[test]
    fn add_then_fight_consumes_oldest_lot() {
        let mut s = Session::default();
        add(&mut s, "Tartenpion", 5);
        run(&mut s, PlAction::SetPrice { price: 12_000 });
        run(
            &mut s,
            PlAction::Buy {
                name: "Tartenpion".into(),
                count: 5,
            },
        );
        run(&mut s, PlAction::Fight);
        let c = client(&s, "Tartenpion");
        assert_eq!(remaining(c), 9);
        assert_eq!(s.earned, 10_000);
        assert_eq!(s.collected, 110_000);
        assert_eq!(owed(c), 4 * 10_000 + 5 * 12_000);
    }

    #[test]
    fn fight_entry_lists_every_client() {
        let mut s = Session::default();
        add(&mut s, "Tartenpion", 5);
        add(&mut s, "Bidule", 1);
        run(&mut s, PlAction::Fight);
        let entry = run(&mut s, PlAction::Fight).expect("une entrée");
        assert_eq!(entry.kind, EntryKind::Fight);
        assert_eq!(entry.title, "Fin de combat");
        assert_eq!(entry.detail, "— reste :");
        assert_eq!(entry.lines, ["Tartenpion : 3 combats", "Bidule : 0 combat"]);
        assert_eq!(s.history[1].len(), 1);
    }

    #[test]
    fn fight_without_remaining_does_nothing() {
        let mut s = Session::default();
        assert_eq!(run(&mut s, PlAction::Fight), None);
        assert!(s.history.is_empty());
    }

    #[test]
    fn undo_restores_exact_lot_after_payment_and_correction() {
        let mut s = Session::default();
        add(&mut s, "A", 1);
        run(&mut s, PlAction::Fight);
        run(&mut s, PlAction::SetPrice { price: 12_000 });
        run(
            &mut s,
            PlAction::Buy {
                name: "A".into(),
                count: 5,
            },
        );
        run(&mut s, PlAction::Correct { name: "A".into() });
        let entry = run(&mut s, PlAction::Undo).expect("une entrée");
        assert_eq!(entry.kind, EntryKind::Undo);
        let c = client(&s, "A");
        let first = c.lots.iter().find(|l| l.price == 10_000).expect("lot");
        assert_eq!(first.count, 1);
        assert_eq!(s.earned, 0);
        assert_eq!(remaining(c), 5);
    }

    #[test]
    fn undo_skips_removed_client() {
        let mut s = Session::default();
        add(&mut s, "A", 5);
        add(&mut s, "B", 5);
        run(&mut s, PlAction::Fight);
        run(&mut s, PlAction::Remove { name: "B".into() });
        run(&mut s, PlAction::Undo);
        assert_eq!(remaining(client(&s, "A")), 5);
        assert_eq!(s.earned, 10_000);
    }

    #[test]
    fn undo_without_history_does_nothing() {
        let mut s = Session::default();
        assert_eq!(run(&mut s, PlAction::Undo), None);
    }

    #[test]
    fn correct_removes_from_newest_lot() {
        let mut s = Session::default();
        add(&mut s, "A", 2);
        run(&mut s, PlAction::SetPrice { price: 12_000 });
        run(
            &mut s,
            PlAction::Buy {
                name: "A".into(),
                count: 1,
            },
        );
        let entry = run(&mut s, PlAction::Correct { name: "A".into() }).expect("entrée");
        assert_eq!(entry.lines, ["A : −1 combat, reste 2 combats"]);
        assert_eq!(s.collected, 20_000);
        assert_eq!(owed(client(&s, "A")), 20_000);
    }

    #[test]
    fn remove_refunds_remaining() {
        let mut s = Session::default();
        add(&mut s, "A", 5);
        run(&mut s, PlAction::Fight);
        let entry = run(&mut s, PlAction::Remove { name: "A".into() }).expect("entrée");
        assert_eq!(entry.kind, EntryKind::Removed);
        assert_eq!(s.collected, 10_000);
        assert_eq!(s.earned, 10_000);
        assert_eq!(
            entry.lines,
            ["A : 4 combats non faits, 40\u{202F}000 k à rendre"]
        );
        assert!(s.clients.is_empty());
    }

    #[test]
    fn names_match_trimmed_and_case_insensitive() {
        let mut s = Session::default();
        add(&mut s, "Bidule", 1);
        let entry = add(&mut s, "bidule  ", 2).expect("entrée");
        assert_eq!(entry.kind, EntryKind::Payment);
        assert_eq!(s.clients.len(), 1);
        assert_eq!(s.clients[0].name, "Bidule");
        assert_eq!(s.clients[0].lots.len(), 2);
    }

    #[test]
    fn readding_with_a_price_applies_it() {
        let mut s = Session::default();
        add(&mut s, "Bidule", 1);
        let entry = run(
            &mut s,
            PlAction::AddClient {
                name: "bidule".into(),
                count: 2,
                price: Some(8_000),
            },
        )
        .expect("entrée");
        let c = client(&s, "Bidule");
        assert_eq!(c.custom_price, Some(8_000));
        assert_eq!(c.lots[1].price, 8_000);
        assert_eq!(s.collected, 10_000 + 2 * 8_000);
        assert_eq!(entry.kind, EntryKind::Payment);
        assert_eq!(
            entry.detail,
            "— prix unitaire de Bidule : 10\u{202F}000 k → 8\u{202F}000 k"
        );
    }

    #[test]
    fn readding_without_price_keeps_custom_price() {
        let mut s = Session::default();
        run(
            &mut s,
            PlAction::AddClient {
                name: "A".into(),
                count: 1,
                price: Some(8_000),
            },
        );
        let entry = add(&mut s, "A", 1).expect("entrée");
        assert_eq!(client(&s, "A").custom_price, Some(8_000));
        assert_eq!(client(&s, "A").lots[1].price, 8_000);
        assert_eq!(entry.detail, "");
    }

    #[test]
    fn readding_with_global_price_returns_to_default() {
        let mut s = Session::default();
        run(
            &mut s,
            PlAction::AddClient {
                name: "A".into(),
                count: 1,
                price: Some(8_000),
            },
        );
        run(
            &mut s,
            PlAction::AddClient {
                name: "A".into(),
                count: 1,
                price: Some(10_000),
            },
        );
        assert_eq!(client(&s, "A").custom_price, None);
        assert_eq!(client(&s, "A").lots[1].price, 10_000);
    }

    #[test]
    fn empty_name_is_refused() {
        let mut s = Session::default();
        let result = s.apply(
            PlAction::AddClient {
                name: "  ".into(),
                count: 5,
                price: None,
            },
            AT,
        );
        assert!(result.is_err());
        assert!(s.clients.is_empty());
    }

    #[test]
    fn zero_count_is_refused() {
        let mut s = Session::default();
        let result = s.apply(
            PlAction::AddClient {
                name: "A".into(),
                count: 0,
                price: None,
            },
            AT,
        );
        assert!(result.is_err());
    }

    #[test]
    fn unknown_client_is_refused() {
        let mut s = Session::default();
        let result = s.apply(
            PlAction::Buy {
                name: "Personne".into(),
                count: 1,
            },
            AT,
        );
        assert!(result.is_err());
    }

    #[test]
    fn new_client_entry_text() {
        let mut s = Session::default();
        let entry = run(
            &mut s,
            PlAction::AddClient {
                name: "Kikoo".into(),
                count: 10,
                price: Some(8_000),
            },
        )
        .expect("entrée");
        assert_eq!(entry.kind, EntryKind::NewClient);
        assert_eq!(entry.title, "Nouveau client");
        assert_eq!(entry.at, AT);
        assert_eq!(
            entry.lines,
            ["Kikoo : 10 combats à 8\u{202F}000 k (prix perso) (80\u{202F}000 k)"]
        );
        assert_eq!(s.clients[0].custom_price, Some(8_000));
    }

    #[test]
    fn add_with_global_price_is_not_custom() {
        let mut s = Session::default();
        run(
            &mut s,
            PlAction::AddClient {
                name: "A".into(),
                count: 1,
                price: Some(10_000),
            },
        );
        assert_eq!(s.clients[0].custom_price, None);
    }

    #[test]
    fn client_price_back_to_default() {
        let mut s = Session::default();
        add(&mut s, "A", 1);
        let entry = run(
            &mut s,
            PlAction::SetClientPrice {
                name: "A".into(),
                price: Some(8_000),
            },
        )
        .expect("entrée");
        assert_eq!(entry.kind, EntryKind::ClientPrice);
        run(
            &mut s,
            PlAction::SetClientPrice {
                name: "A".into(),
                price: Some(10_000),
            },
        );
        assert_eq!(client(&s, "A").custom_price, None);
        run(&mut s, PlAction::SetPrice { price: 12_000 });
        run(
            &mut s,
            PlAction::Buy {
                name: "A".into(),
                count: 1,
            },
        );
        assert_eq!(client(&s, "A").lots[1].price, 12_000);
    }

    #[test]
    fn price_change_lists_followers() {
        let mut s = Session::default();
        add(&mut s, "A", 1);
        run(
            &mut s,
            PlAction::AddClient {
                name: "B".into(),
                count: 1,
                price: Some(8_000),
            },
        );
        let entry = run(&mut s, PlAction::SetPrice { price: 12_000 }).expect("entrée");
        assert_eq!(entry.kind, EntryKind::Price);
        assert_eq!(entry.title, "Prix d'un combat");
        assert!(entry
            .detail
            .starts_with("10\u{202F}000 k → 12\u{202F}000 k"));
        assert_eq!(entry.lines, ["A"]);
        assert_eq!(run(&mut s, PlAction::SetPrice { price: 12_000 }), None);
    }

    #[test]
    fn end_session_reports_and_resets() {
        let mut s = Session::default();
        add(&mut s, "A", 5);
        add(&mut s, "B", 1);
        run(&mut s, PlAction::Fight);
        run(&mut s, PlAction::SetPrice { price: 12_000 });
        let entry = run(&mut s, PlAction::EndSession).expect("entrée");
        assert_eq!(entry.kind, EntryKind::EndSession);
        assert!(entry.detail.contains("encaissé"));
        assert!(entry.detail.contains("gagné"));
        assert!(entry.detail.contains("à rendre"));
        assert_eq!(entry.lines, ["A : 4 combats, 40\u{202F}000 k à rendre"]);
        assert!(s.clients.is_empty());
        assert!(s.history.is_empty());
        assert_eq!((s.collected, s.earned), (0, 0));
        assert_eq!(s.price, 12_000);
    }

    #[test]
    fn set_active_writes_nothing() {
        let mut s = Session::default();
        assert_eq!(run(&mut s, PlAction::SetActive { active: true }), None);
        assert!(s.active);
        assert!(s.journal.is_empty());
    }

    #[test]
    fn kamas_groups_thousands() {
        assert_eq!(kamas(0), "0 k");
        assert_eq!(kamas(999), "999 k");
        assert_eq!(kamas(10_000), "10\u{202F}000 k");
        assert_eq!(kamas(1_234_567), "1\u{202F}234\u{202F}567 k");
    }

    #[test]
    fn combats_agrees_in_number() {
        assert_eq!(combats(0), "0 combat");
        assert_eq!(combats(1), "1 combat");
        assert_eq!(combats(2), "2 combats");
    }

    #[test]
    fn journal_is_capped() {
        let mut s = Session::default();
        add(&mut s, "A", 1);
        for i in 0..250 {
            run(&mut s, PlAction::SetPrice { price: 20_000 + i });
        }
        assert_eq!(s.journal.len(), JOURNAL_MAX);
        assert_eq!(s.journal.last().map(|e| e.kind), Some(EntryKind::Price));
    }
}
