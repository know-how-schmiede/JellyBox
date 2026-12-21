//! Confirmation state for a manually requested OS shutdown; no hardware access.
use crate::input::Action;

#[derive(Default)]
pub struct ShutdownMenu {
    pub visible: bool,
    pub confirm_selected: bool,
    pub busy: bool,
}
impl ShutdownMenu {
    pub fn open(&mut self) {
        self.visible = true;
        self.confirm_selected = false;
        self.busy = false;
    }
    pub fn failed(&mut self) {
        self.busy = false;
        self.confirm_selected = false;
    }
    pub fn action(&mut self, action: Action) -> bool {
        if !self.visible || self.busy {
            return false;
        }
        match action {
            Action::Back => self.visible = false,
            Action::Left | Action::Up => self.confirm_selected = false,
            Action::Right | Action::Down => self.confirm_selected = true,
            Action::Select if self.confirm_selected => {
                self.busy = true;
                return true;
            }
            Action::Select => self.visible = false,
            _ => {}
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shutdown_needs_explicit_selection_and_confirmation_once() {
        let mut menu = ShutdownMenu::default();
        assert!(!menu.action(Action::Select));
        menu.open();
        assert!(!menu.action(Action::Select));
        assert!(!menu.visible);
        menu.open();
        assert!(!menu.action(Action::PlayPause));
        menu.action(Action::Right);
        assert!(menu.action(Action::Select));
        assert!(!menu.action(Action::Select));
        assert!(!menu.action(Action::Back));
        assert!(menu.visible && menu.busy);
    }
    #[test]
    fn back_cancels_and_failure_returns_to_cancel_focus() {
        let mut menu = ShutdownMenu::default();
        menu.open();
        menu.action(Action::Down);
        menu.action(Action::Back);
        assert!(!menu.visible);
        menu.open();
        assert!(!menu.confirm_selected);
        menu.action(Action::Down);
        menu.action(Action::Select);
        menu.failed();
        assert!(!menu.confirm_selected && !menu.busy);
        assert!(!menu.action(Action::Select));
    }
}
