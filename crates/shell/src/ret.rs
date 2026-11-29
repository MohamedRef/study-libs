//! Return points for jumps across the curriculum.
//!
//! A link inside a lesson, a study card, a question or a case ("explain it
//! to me", a book page, a lecture, a calculator) takes the learner somewhere
//! else. Before it moves, the app leaves the spot it is on here; the
//! destination then offers one control that goes straight back to it, with
//! the lesson step, card or question as it was. Jumps can chain: each return
//! goes one spot back, and the one before it is offered next.
//!
//! The app owns what a spot is (a lesson and its step, a screen with a
//! session running) and how to reopen it. This type only keeps the order.

/// How many spots are kept. Older ones are let go first.
pub const MAX_RETURN_SPOTS: usize = 12;

/// The spots to go back to, the latest last.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReturnTrail<Spot> {
    stack: Vec<Spot>,
}

impl<Spot> Default for ReturnTrail<Spot> {
    fn default() -> Self {
        Self { stack: Vec::new() }
    }
}

impl<Spot: PartialEq> ReturnTrail<Spot> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Remembers `from`, the spot a jump is leaving. A spot already on the
    /// trail is moved to the top with everything after it let go, so going
    /// round in circles never lengthens the way back.
    pub fn leave(&mut self, from: Spot) {
        if let Some(position) = self.stack.iter().position(|spot| *spot == from) {
            self.stack.truncate(position);
        }
        self.stack.push(from);
        if self.stack.len() > MAX_RETURN_SPOTS {
            self.stack.remove(0);
        }
    }

    /// The spot the return control goes to.
    pub fn top(&self) -> Option<&Spot> {
        self.stack.last()
    }

    /// Takes the spot to go back to; the one before it is offered next.
    pub fn take(&mut self) -> Option<Spot> {
        self.stack.pop()
    }

    /// The learner is on `here`: a spot he reached by himself (closing the
    /// lesson he jumped to, say) needs no return control any more. Returns
    /// whether the trail changed.
    pub fn arrived(&mut self, here: &Spot) -> bool {
        let before = self.stack.len();
        while self.stack.last() == Some(here) {
            self.stack.pop();
        }
        self.stack.len() != before
    }

    /// Lets every spot go (the learner dismissed the control).
    pub fn clear(&mut self) {
        self.stack.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.stack.is_empty()
    }

    pub fn len(&self) -> usize {
        self.stack.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chained_jumps_return_one_spot_at_a_time() {
        let mut trail = ReturnTrail::new();
        assert_eq!(trail.top(), None);
        trail.leave(("lesson A", 4));
        trail.leave(("lesson B", 2));
        assert_eq!(trail.top(), Some(&("lesson B", 2)));
        assert_eq!(trail.take(), Some(("lesson B", 2)));
        assert_eq!(trail.top(), Some(&("lesson A", 4)));
        assert_eq!(trail.take(), Some(("lesson A", 4)));
        assert!(trail.is_empty());
        assert_eq!(trail.take(), None);
    }

    #[test]
    fn leaving_a_spot_again_drops_the_detour_after_it() {
        let mut trail = ReturnTrail::new();
        for spot in ["a", "b", "c", "b"] {
            trail.leave(spot);
        }
        assert_eq!(trail.len(), 2);
        assert_eq!(trail.take(), Some("b"));
        assert_eq!(trail.take(), Some("a"));
    }

    #[test]
    fn reaching_the_spot_by_hand_hides_its_return() {
        let mut trail = ReturnTrail::new();
        trail.leave("study");
        trail.leave("lesson");
        assert!(!trail.arrived(&"bank"), "elsewhere keeps both");
        assert!(trail.arrived(&"lesson"));
        assert_eq!(trail.top(), Some(&"study"));
        assert!(trail.arrived(&"study"));
        assert!(trail.is_empty());
    }

    #[test]
    fn only_the_latest_spots_are_kept_and_clear_lets_all_go() {
        let mut trail = ReturnTrail::new();
        for n in 0..MAX_RETURN_SPOTS + 5 {
            trail.leave(n);
        }
        assert_eq!(trail.len(), MAX_RETURN_SPOTS);
        assert_eq!(trail.top(), Some(&(MAX_RETURN_SPOTS + 4)));
        trail.clear();
        assert!(trail.is_empty());
    }
}
