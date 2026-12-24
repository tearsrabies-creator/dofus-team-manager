//! Reconnaître les changements de fenêtre faits par l'application elle-même
//! (raccourci, clic sur un pseudo...), pour ne pas les prendre pour le début
//! d'un tour de combat. Logique pure et testée.

use std::time::{Duration, Instant};

/// Windows annonce le changement un peu après la demande.
const DELAY: Duration = Duration::from_secs(1);

/// La fenêtre que l'application vient de demander, et quand.
#[derive(Debug, Default)]
pub struct OwnFocus(Option<(isize, Instant)>);

impl OwnFocus {
    /// À appeler juste avant de mettre la fenêtre `id` au premier plan.
    pub fn expect(&mut self, id: isize, now: Instant) {
        self.0 = Some((id, now));
    }

    /// La demande a échoué.
    pub fn cancel(&mut self) {
        self.0 = None;
    }

    /// La fenêtre `id` est maintenant au premier plan : est-ce notre fait ?
    /// Reste vrai pendant une seconde, car Windows répète parfois
    /// l'événement ; une autre fenêtre met fin à l'attente.
    pub fn is_own(&mut self, id: isize, now: Instant) -> bool {
        let own = self
            .0
            .is_some_and(|(expected, at)| expected == id && now.duration_since(at) <= DELAY);
        if !own {
            self.0 = None;
        }
        own
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(start: Instant, ms: u64) -> Instant {
        start + Duration::from_millis(ms)
    }

    #[test]
    fn expected_window_is_own_even_twice() {
        let (mut own, now) = (OwnFocus::default(), Instant::now());
        own.expect(5, now);
        assert!(own.is_own(5, after(now, 100)));
        assert!(own.is_own(5, after(now, 200))); // Windows répète l'événement
    }

    #[test]
    fn expires_after_a_second() {
        let (mut own, now) = (OwnFocus::default(), Instant::now());
        own.expect(5, now);
        assert!(!own.is_own(5, after(now, 1001)));
    }

    #[test]
    fn another_window_cancels() {
        let (mut own, now) = (OwnFocus::default(), Instant::now());
        own.expect(5, now);
        assert!(!own.is_own(7, after(now, 100)));
        assert!(!own.is_own(5, after(now, 200)));
    }

    #[test]
    fn cancel_forgets() {
        let (mut own, now) = (OwnFocus::default(), Instant::now());
        own.expect(5, now);
        own.cancel();
        assert!(!own.is_own(5, now));
    }
}
