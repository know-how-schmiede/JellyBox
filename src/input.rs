#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Up,
    Down,
    Left,
    Right,
    Select,
    Back,
    PlayPause,
    Rewind,
    FastForward,
    PreviousChapter,
    NextChapter,
}

/// Device events retain release edges so previewing never implies an early seek.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyEvent {
    Press(Action),
    Repeat(Action),
    Release(Action),
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Action(Action),
    Stop,
    Ended,
    Quit,
    Help,
}

pub fn parse(text: &str) -> Option<Command> {
    Some(match text.trim().to_ascii_lowercase().as_str() {
        "up" | "hoch" => Command::Action(Action::Up),
        "down" | "runter" => Command::Action(Action::Down),
        "left" | "links" => Command::Action(Action::Left),
        "right" | "rechts" => Command::Action(Action::Right),
        "select" | "ok" => Command::Action(Action::Select),
        "back" | "zurueck" => Command::Action(Action::Back),
        "playpause" => Command::Action(Action::PlayPause),
        "stop" | "stopp" => Command::Stop,
        "ended" | "ende" => Command::Ended,
        "quit" => Command::Quit,
        "help" | "hilfe" => Command::Help,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directions_and_actions_are_separate_from_simulated_events() {
        for (text, action) in [
            ("up", Action::Up),
            ("down", Action::Down),
            ("left", Action::Left),
            ("right", Action::Right),
            ("select", Action::Select),
            ("back", Action::Back),
            ("playpause", Action::PlayPause),
        ] {
            assert_eq!(parse(text), Some(Command::Action(action)));
        }
        assert_eq!(parse("stop"), Some(Command::Stop));
        assert_eq!(parse("ended"), Some(Command::Ended));
    }

    #[test]
    fn german_commands_whitespace_and_invalid_input() {
        assert_eq!(parse("  OK \n"), Some(Command::Action(Action::Select)));
        assert_eq!(parse("zurueck"), Some(Command::Action(Action::Back)));
        assert_eq!(parse("hilfe"), Some(Command::Help));
        assert_eq!(parse("quit"), Some(Command::Quit));
        assert_eq!(parse(""), None);
        assert_eq!(parse("unbekannt"), None);
    }
}
