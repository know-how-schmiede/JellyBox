use crate::{gui_model::keyboard_action, input::Action};
use evdev::{Device, EventType, KeyCode};
use std::{
    io,
    path::{Path, PathBuf},
};

pub struct Keyboard {
    device: Device,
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
        Ok(Self { device })
    }
    pub fn poll(&mut self) -> Result<Vec<Action>, String> {
        match self.device.fetch_events() {
            Ok(events) => Ok(events
                .filter(|event| event.event_type() == EventType::KEY)
                .filter_map(|event| keyboard_action(event.code(), event.value()))
                .collect()),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => Ok(vec![]),
            Err(error) => Err(format!("Tastaturereignis: {error}")),
        }
    }
}
