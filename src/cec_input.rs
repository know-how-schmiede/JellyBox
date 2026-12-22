//! Kernel RC key normalization; raw CEC messages are deliberately not consumed here.
use crate::{gui_model::keyboard_action, input::Action};
use std::collections::HashSet;

#[derive(Default)]
pub struct Keys {
    pressed: HashSet<u16>,
}
impl Keys {
    pub fn action(&mut self, code: u16, value: i32) -> Option<Action> {
        if value == 0 {
            self.pressed.remove(&code);
            return None;
        }
        let action = match code {
            352 | 353 => Some(Action::Select),
            158 | 174 => Some(Action::Back),
            _ => keyboard_action(code, 1),
        }?;
        if !matches!(value, 1 | 2) {
            return None;
        }
        let direction = matches!(
            action,
            Action::Up
                | Action::Down
                | Action::Left
                | Action::Right
                | Action::Rewind
                | Action::FastForward
        );
        let first = self.pressed.insert(code);
        (direction || (value == 1 && first)).then_some(action)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arrows_repeat_but_confirmation_back_and_playpause_do_not() {
        for (code, action) in [
            (352, Action::Select),
            (353, Action::Select),
            (28, Action::Select),
            (158, Action::Back),
            (174, Action::Back),
            (1, Action::Back),
            (164, Action::PlayPause),
            (165, Action::PreviousChapter),
            (163, Action::NextChapter),
        ] {
            let mut keys = Keys::default();
            assert_eq!(keys.action(code, 1), Some(action));
            assert_eq!(keys.action(code, 1), None);
            assert_eq!(keys.action(code, 2), None);
            assert_eq!(keys.action(code, 0), None);
            assert_eq!(keys.action(code, 1), Some(action));
        }
        let mut keys = Keys::default();
        for (code, action) in [
            (103, Action::Up),
            (108, Action::Down),
            (105, Action::Left),
            (106, Action::Right),
            (168, Action::Rewind),
            (208, Action::FastForward),
        ] {
            for value in [1, 1, 2] {
                assert_eq!(keys.action(code, value), Some(action));
            }
        }
    }
    #[test]
    fn power_volume_and_invalid_events_have_no_application_action() {
        let mut keys = Keys::default();
        for code in [116, 113, 114, 115, 30] {
            assert_eq!(keys.action(code, 1), None);
        }
        for value in [-1, 0, 3] {
            assert_eq!(keys.action(352, value), None);
        }
    }
}
