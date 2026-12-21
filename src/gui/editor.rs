//! TV-remote text entry; the same buffer also accepts USB characters.
use crate::input::Action;
const CHARS: &str = "1234567890qwertzuiopasdfghjkl:yxcvbnm.-/";
pub struct Editor {
    pub value: String,
    pub selected: usize,
    upper: bool,
    pub search: bool,
}
pub enum Result {
    Changed,
    Accept,
    Cancel,
}
impl Editor {
    pub fn new(value: String, search: bool) -> Self {
        Self {
            value,
            selected: 0,
            upper: false,
            search,
        }
    }
    pub fn keys(&self) -> Vec<String> {
        CHARS
            .chars()
            .map(|c| {
                if self.upper {
                    c.to_ascii_uppercase().to_string()
                } else {
                    c.to_string()
                }
            })
            .chain(
                [
                    "Groß/Klein",
                    "Leerzeichen",
                    "http://",
                    "https://",
                    ":8096",
                    "Löschen",
                    "Leeren",
                    if self.search { "Suchen" } else { "Übernehmen" },
                    "Abbrechen",
                ]
                .map(str::to_owned),
            )
            .collect()
    }
    pub fn text(&mut self, text: &str) {
        for c in text.chars().filter(|c| !c.is_control()) {
            if self.value.len() + c.len_utf8() <= if self.search { 128 } else { 256 } {
                self.value.push(c);
            }
        }
    }
    pub fn delete(&mut self) {
        self.value.pop();
    }
    pub fn action(&mut self, action: Action) -> Result {
        let count = self.keys().len();
        match action {
            Action::Left => self.selected = self.selected.saturating_sub(1),
            Action::Right => self.selected = (self.selected + 1).min(count - 1),
            Action::Up => self.selected = self.selected.saturating_sub(10),
            Action::Down => self.selected = (self.selected + 10).min(count - 1),
            Action::Back => return Result::Cancel,
            Action::Select if self.selected < 40 => {
                let text = self.keys()[self.selected].clone();
                self.text(&text);
            }
            Action::Select => match self.selected - 40 {
                0 => self.upper = !self.upper,
                1 => self.text(" "),
                2 => self.text("http://"),
                3 => self.text("https://"),
                4 => self.text(":8096"),
                5 => self.delete(),
                6 => self.value.clear(),
                7 => return Result::Accept,
                _ => return Result::Cancel,
            },
            _ => {}
        }
        Result::Changed
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn remote_keyboard_and_usb_share_bounded_buffer() {
        let mut e = Editor::new(String::new(), false);
        e.action(Action::Select);
        assert_eq!(e.value, "1");
        e.text("92.0.2.1");
        assert_eq!(e.value, "192.0.2.1");
        e.selected = 45;
        e.action(Action::Select);
        assert_eq!(e.value, "192.0.2.");
        e.text(&"x".repeat(300));
        assert_eq!(e.value.len(), 256);
        e.selected = 47;
        assert!(matches!(e.action(Action::Select), Result::Accept));
        assert!(matches!(e.action(Action::Back), Result::Cancel));
    }
}
