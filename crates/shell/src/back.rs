const MAX_BACK_SCREENS: usize = 30;

/// Top-level navigation history. The app defines its home route and which
/// screens must be reopened explicitly.
pub struct BackTrail<Screen> {
    home: Screen,
    remember: fn(Screen) -> bool,
    stack: Vec<Screen>,
    last: Option<Screen>,
    popping: bool,
}

impl<Screen: Copy + Eq> BackTrail<Screen> {
    pub fn new(home: Screen, remember: fn(Screen) -> bool) -> Self {
        Self {
            home,
            remember,
            stack: Vec::new(),
            last: None,
            popping: false,
        }
    }

    /// Record a move and return whether Back has a destination.
    pub fn visit(&mut self, current: Screen) -> bool {
        if let Some(last) = self.last
            && last != current
            && !std::mem::take(&mut self.popping)
        {
            if (self.remember)(last) {
                self.stack.push(last);
                if self.stack.len() > MAX_BACK_SCREENS {
                    self.stack.remove(0);
                }
            }
            if current == self.home {
                self.stack.clear();
            } else if let Some(position) = self.stack.iter().position(|screen| *screen == current) {
                self.stack.truncate(position);
            }
        }
        self.last = Some(current);
        !self.stack.is_empty() || current != self.home
    }

    pub fn back(&mut self, current: Screen) -> Option<Screen> {
        let destination = self
            .stack
            .pop()
            .or((current != self.home).then_some(self.home))?;
        self.popping = true;
        Some(destination)
    }
}

/// Preserve the names by which the app's installed native bridge calls the
/// WebView controller. The namespace is a fixed lower-case application ID.
pub fn system_back_script(namespace: &str) -> String {
    assert!(!namespace.is_empty() && namespace.bytes().all(|byte| byte.is_ascii_lowercase()));
    include_str!("system-back.js")
        .replace("__study", &format!("__{namespace}"))
        .replace("studyBackTrap", &format!("{namespace}BackTrap"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transient_and_revisited_screens_never_get_reopened_by_back() {
        let mut trail = BackTrail::new(0, |screen| screen != 9);
        assert!(!trail.visit(0));
        for screen in [1, 9, 1, 2, 1, 3] {
            assert!(trail.visit(screen));
        }
        assert_eq!(trail.back(3), Some(1));
        assert!(trail.visit(1));
        assert_eq!(trail.back(1), Some(0));
        assert!(!trail.visit(0));
        assert_eq!(trail.back(0), None);
    }

    #[test]
    fn history_discards_old_screens_after_reaching_the_limit() {
        let mut trail = BackTrail::new(0, |_| true);
        for screen in 0..=40 {
            trail.visit(screen);
        }
        for destination in (10..40).rev() {
            assert_eq!(trail.back(destination + 1), Some(destination));
            trail.visit(destination);
        }
        assert_eq!(trail.back(10), Some(0));
    }
}
