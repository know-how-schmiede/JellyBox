//! Portable menu state and a deliberately small private window-process protocol.
use crate::{catalog::Title, input::Action};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuCommand {
    Play(usize),
    Quit,
}

pub struct MenuState {
    titles: Vec<Title>,
    selected: usize,
}

impl MenuState {
    pub fn new(titles: Vec<Title>, selected: usize) -> Self {
        let selected = selected.min(titles.len());
        Self { titles, selected }
    }
    pub fn selected(&self) -> usize {
        self.selected
    }
    pub fn labels(&self) -> Vec<String> {
        self.titles
            .iter()
            .map(|title| title.name.clone())
            .chain(std::iter::once("Beenden".into()))
            .collect()
    }
    pub fn selected_name(&self) -> &str {
        self.titles
            .get(self.selected)
            .map_or("JellyBox schließen", |title| title.name.as_str())
    }
    pub fn action(&mut self, action: Action) -> Option<MenuCommand> {
        match action {
            Action::Up => self.selected = self.selected.saturating_sub(1),
            Action::Down => self.selected = self.selected.saturating_add(1).min(self.titles.len()),
            Action::Select if self.selected == self.titles.len() => return Some(MenuCommand::Quit),
            Action::Select | Action::PlayPause if self.selected < self.titles.len() => {
                return Some(MenuCommand::Play(self.selected))
            }
            _ => {}
        }
        None
    }
}

pub fn parse_window_reply(output: &str, title_count: usize) -> Result<MenuCommand, String> {
    let replies: Vec<_> = output
        .lines()
        .filter_map(|line| line.strip_prefix("JELLYBOX_UI "))
        .collect();
    if replies.len() != 1 {
        return Err("Grafikfenster lieferte keine eindeutige Aktion".into());
    }
    let words: Vec<_> = replies[0].split_whitespace().collect();
    match words.as_slice() {
        ["QUIT"] => Ok(MenuCommand::Quit),
        ["PLAY", index] => {
            let index: usize = index.parse().map_err(|_| "Ungültige Titelauswahl")?;
            if index >= title_count {
                return Err("Titelauswahl außerhalb der Liste".into());
            }
            Ok(MenuCommand::Play(index))
        }
        _ => Err("Grafikfenster meldete einen Eingabe- oder Protokollfehler".into()),
    }
}

/// Linux key codes are translated without depending on a graphics or input library.
/// Only arrows repeat; confirmations, back and play/pause act once per press.
pub fn keyboard_action(code: u16, value: i32) -> Option<Action> {
    if value != 1 && value != 2 {
        return None;
    }
    let action = match code {
        103 => Action::Up,
        108 => Action::Down,
        105 => Action::Left,
        106 => Action::Right,
        28 | 96 => Action::Select,
        1 => Action::Back,
        57 | 164 => Action::PlayPause,
        _ => return None,
    };
    if value == 2
        && !matches!(
            action,
            Action::Up | Action::Down | Action::Left | Action::Right
        )
    {
        return None;
    }
    Some(action)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::demo_servers;

    #[test]
    fn focus_clamps_including_explicit_exit_and_back_never_quits() {
        let mut menu = MenuState::new(demo_servers().remove(0).titles, 0);
        menu.action(Action::Up);
        assert_eq!(menu.selected(), 0);
        for _ in 0..10 {
            menu.action(Action::Down);
        }
        assert_eq!(menu.selected(), 3);
        assert_eq!(menu.action(Action::Back), None);
        assert_eq!(menu.action(Action::PlayPause), None);
        assert_eq!(menu.action(Action::Select), Some(MenuCommand::Quit));
    }
    #[test]
    fn selected_title_survives_a_window_round_trip() {
        let titles = demo_servers().remove(0).titles;
        let mut menu = MenuState::new(titles.clone(), 1);
        assert_eq!(menu.action(Action::Select), Some(MenuCommand::Play(1)));
        let restored = MenuState::new(titles, menu.selected());
        assert_eq!(restored.selected_name(), "Tiefblau");
    }
    #[test]
    fn an_empty_menu_still_has_an_explicit_exit() {
        let mut menu = MenuState::new(vec![], usize::MAX);
        assert_eq!(menu.labels(), vec!["Beenden"]);
        assert_eq!(menu.action(Action::Select), Some(MenuCommand::Quit));
    }
    #[test]
    fn private_protocol_rejects_invalid_and_duplicate_requests() {
        assert_eq!(
            parse_window_reply("diagnostic\nJELLYBOX_UI PLAY 1\n", 3),
            Ok(MenuCommand::Play(1))
        );
        assert_eq!(
            parse_window_reply("JELLYBOX_UI QUIT\n", 3),
            Ok(MenuCommand::Quit)
        );
        for value in [
            "",
            "JELLYBOX_UI PLAY 3",
            "JELLYBOX_UI PLAY -1",
            "JELLYBOX_UI PLAY a",
            "JELLYBOX_UI QUIT\nJELLYBOX_UI QUIT",
            "JELLYBOX_UI ERROR",
        ] {
            assert!(parse_window_reply(value, 3).is_err());
        }
    }
    #[test]
    fn only_directions_accept_autorepeat() {
        assert_eq!(keyboard_action(108, 2), Some(Action::Down));
        for code in [28, 96, 1, 57, 164] {
            assert_eq!(keyboard_action(code, 2), None);
        }
        assert_eq!(keyboard_action(57, 1), Some(Action::PlayPause));
        assert_eq!(keyboard_action(1, 1), Some(Action::Back));
        assert_eq!(keyboard_action(108, 0), None);
        assert_eq!(keyboard_action(30, 1), None);
    }
}
