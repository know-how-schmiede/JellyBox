use crate::{cec_input::Keys, input::KeyEvent};
use evdev::{Device, EventType, KeyCode};
use std::{
    io,
    path::{Path, PathBuf},
};

pub struct Keyboard {
    device: Device,
    shift: u8,
    altgr: bool,
    text: Vec<String>,
    keys: Keys,
}

impl Keyboard {
    pub fn open(path: Option<&Path>) -> Result<Self, String> {
        let (path, mut device) = if let Some(path) = path {
            (
                path.to_path_buf(),
                Device::open(path).map_err(|e| format!("Tastatur öffnen: {e}"))?,
            )
        } else {
            let mut candidates: Vec<(PathBuf, Device)> = evdev::enumerate()
                .filter(|(_, device)| {
                    device.input_id().bus_type() == evdev::BusType::BUS_USB
                        && device.supported_keys().is_some_and(|keys| {
                            keys.contains(KeyCode::KEY_ENTER) && keys.contains(KeyCode::KEY_UP)
                        })
                })
                .collect();
            if candidates.len() != 1 {
                return Err(format!(
                    "{} Tastaturen gefunden; --input-device angeben",
                    candidates.len()
                ));
            }
            candidates.remove(0)
        };
        if !device
            .supported_keys()
            .is_some_and(|keys| keys.contains(KeyCode::KEY_ENTER) && keys.contains(KeyCode::KEY_UP))
        {
            return Err("Das gewählte Eingabegerät ist keine passende Tastatur".into());
        }
        device.set_nonblocking(true).map_err(|e| e.to_string())?;
        device
            .grab()
            .map_err(|e| format!("Tastatur exklusiv öffnen ({}): {e}", path.display()))?;
        Ok(Self {
            device,
            shift: 0,
            altgr: false,
            text: vec![],
            keys: Keys::default(),
        })
    }
    pub fn take_text(&mut self) -> Vec<String> {
        std::mem::take(&mut self.text)
    }
    pub fn poll(&mut self, text_mode: bool, player_active: bool) -> Result<Vec<KeyEvent>, String> {
        let events = match self.device.fetch_events() {
            Ok(events) => events.collect::<Vec<_>>(),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(vec![]),
            Err(error) => return Err(format!("Tastaturereignis: {error}")),
        };
        let mut actions = vec![];
        for event in events {
            if event.event_type() == EventType::SYNCHRONIZATION && event.code() == 3 {
                self.keys = Keys::default();
                actions.push(KeyEvent::Cancelled);
                continue;
            }
            if event.event_type() != EventType::KEY {
                continue;
            }
            let code = event.code();
            let value = event.value();
            if code == 100 {
                self.altgr = value != 0;
            }
            if code == 42 || code == 54 {
                let bit = if code == 42 { 1 } else { 2 };
                if value == 0 {
                    self.shift &= !bit;
                } else {
                    self.shift |= bit;
                }
            }
            if text_mode && value == 1 {
                if let Some(text) = text_key(code, self.shift != 0, self.altgr) {
                    self.text.push(text);
                    continue;
                }
            }
            if let Some(action) = self.keys.event(code, value, player_active) {
                actions.push(action);
            }
        }
        Ok(actions)
    }
}
fn text_key(code: u16, shift: bool, altgr: bool) -> Option<String> {
    if altgr {
        return Some(
            match code {
                8 => "{",
                9 => "[",
                10 => "]",
                11 => "}",
                12 => "\\",
                16 => "@",
                86 => "|",
                _ => return None,
            }
            .into(),
        );
    }
    if let Some(value) = match code {
        71 => Some("7"),
        72 => Some("8"),
        73 => Some("9"),
        75 => Some("4"),
        76 => Some("5"),
        77 => Some("6"),
        79 => Some("1"),
        80 => Some("2"),
        81 => Some("3"),
        82 => Some("0"),
        83 => Some("."),
        _ => None,
    } {
        return Some(value.into());
    }
    let rows = [(16, "qwertzuiop"), (30, "asdfghjkl"), (44, "yxcvbnm")];
    for (first, letters) in rows {
        if code >= first && (code - first) < letters.len() as u16 {
            let c = letters.as_bytes()[(code - first) as usize] as char;
            return Some(if shift { c.to_ascii_uppercase() } else { c }.to_string());
        }
    }
    if (2..=11).contains(&code) {
        let value = if shift {
            "!\"§$%&/()=".chars().nth((code - 2) as usize)?
        } else {
            "1234567890".chars().nth((code - 2) as usize)?
        };
        return Some(value.to_string());
    }
    Some(
        match code {
            14 => "\u{8}",
            28 | 96 => "\n",
            57 => " ",
            51 => {
                if shift {
                    ";"
                } else {
                    ","
                }
            }
            52 => {
                if shift {
                    ":"
                } else {
                    "."
                }
            }
            53 => {
                if shift {
                    "_"
                } else {
                    "-"
                }
            }
            12 => {
                if shift {
                    "?"
                } else {
                    "ß"
                }
            }
            43 => {
                if shift {
                    "'"
                } else {
                    "#"
                }
            }
            27 => {
                if shift {
                    "*"
                } else {
                    "+"
                }
            }
            26 => {
                if shift {
                    "Ü"
                } else {
                    "ü"
                }
            }
            39 => {
                if shift {
                    "Ö"
                } else {
                    "ö"
                }
            }
            40 => {
                if shift {
                    "Ä"
                } else {
                    "ä"
                }
            }
            _ => return None,
        }
        .into(),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn german_address_characters_and_keypad_enter_are_available() {
        assert_eq!(text_key(8, true, false).as_deref(), Some("/"));
        assert_eq!(text_key(52, true, false).as_deref(), Some(":"));
        assert_eq!(text_key(9, false, true).as_deref(), Some("["));
        assert_eq!(text_key(10, false, true).as_deref(), Some("]"));
        assert_eq!(text_key(83, false, false).as_deref(), Some("."));
        assert_eq!(text_key(96, false, false).as_deref(), Some("\n"));
        assert!(text_key(103, false, false).is_none());
    }
}
