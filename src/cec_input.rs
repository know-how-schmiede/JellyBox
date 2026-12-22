//! Kernel RC key normalization; raw CEC messages are deliberately not consumed here.
use crate::{
    gui_model::keyboard_action,
    input::{Action, KeyEvent},
};
use std::collections::HashSet;

#[derive(Default)]
pub struct Keys {
    pressed: HashSet<u16>,
}
impl Keys {
    pub fn event(&mut self, code: u16, value: i32, player_active: bool) -> Option<KeyEvent> {
        let held = self.pressed.contains(&code);
        let action = match code {
            352 | 353 => Some(Action::Select),
            158 | 174 => Some(Action::Back),
            _ => keyboard_action(code, 1),
        }?;
        if value == 0 {
            self.pressed.remove(&code);
            return (held && player_active).then_some(KeyEvent::Release(action));
        }
        if player_active
            && held
            && matches!(value, 1 | 2)
            && matches!(
                action,
                Action::Select
                    | Action::Up
                    | Action::Down
                    | Action::Rewind
                    | Action::FastForward
                    | Action::PreviousChapter
                    | Action::NextChapter
            )
        {
            return Some(KeyEvent::Repeat(action));
        }
        self.action_in_context(code, value, player_active)
            .map(|action| {
                if held || value == 2 {
                    KeyEvent::Repeat(action)
                } else {
                    KeyEvent::Press(action)
                }
            })
    }
    pub fn action(&mut self, code: u16, value: i32) -> Option<Action> {
        self.action_in_context(code, value, false)
    }
    pub fn action_in_context(
        &mut self,
        code: u16,
        value: i32,
        player_active: bool,
    ) -> Option<Action> {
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
            Action::Left | Action::Right | Action::Rewind | Action::FastForward
        ) || (!player_active && matches!(action, Action::Up | Action::Down));
        let first = self.pressed.insert(code);
        (direction || (value == 1 && first)).then_some(action)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn physical_release_and_hold_heartbeat_are_preserved_for_the_player() {
        let mut keys = Keys::default();
        assert_eq!(
            keys.event(352, 1, true),
            Some(KeyEvent::Press(Action::Select))
        );
        assert_eq!(
            keys.event(352, 2, true),
            Some(KeyEvent::Repeat(Action::Select))
        );
        assert_eq!(
            keys.event(352, 0, true),
            Some(KeyEvent::Release(Action::Select))
        );
        assert_eq!(keys.event(352, 0, true), None);
        assert_eq!(keys.event(103, 1, true), Some(KeyEvent::Press(Action::Up)));
        assert_eq!(keys.event(103, 1, true), Some(KeyEvent::Repeat(Action::Up)));
        assert_eq!(
            keys.event(103, 0, true),
            Some(KeyEvent::Release(Action::Up))
        );
        assert_eq!(keys.event(103, 0, false), None);
    }
    #[test]
    fn chapter_arrows_in_player_require_release_but_menu_directions_still_repeat() {
        for code in [103, 108] {
            let mut keys = Keys::default();
            assert!(keys.action_in_context(code, 1, true).is_some());
            assert_eq!(keys.action_in_context(code, 1, true), None);
            assert_eq!(keys.action_in_context(code, 2, true), None);
            keys.action_in_context(code, 0, true);
            assert!(keys.action_in_context(code, 1, true).is_some());
            assert!(keys.action_in_context(code, 2, false).is_some());
        }
    }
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
