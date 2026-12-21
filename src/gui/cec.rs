//! One CEC setup owner, with kernel RC passthrough as the only key event path.
use crate::{cec_input::Keys, input::Action};
use evdev::{Device, EventType};
use std::{
    io::{self, Read},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

fn control(path: &Path, args: &[&str], cancel: &AtomicBool) -> Result<String, String> {
    let mut child = Command::new("cec-ctl")
        .arg("-d")
        .arg(path)
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("cec-ctl: {e}"))?;
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if cancel.load(Ordering::Relaxed) || Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err("CEC-Einrichtung abgebrochen oder Zeitlimit erreicht".into());
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    return Err(format!("CEC-Diagnose fehlgeschlagen: {status}"));
                }
                let mut text = String::new();
                child
                    .stdout
                    .take()
                    .ok_or("CEC-Ausgabe fehlt")?
                    .read_to_string(&mut text)
                    .map_err(|e| e.to_string())?;
                return Ok(text);
            }
            Ok(None) => thread::sleep(Duration::from_millis(20)),
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(error.to_string());
            }
        }
    }
}
fn field<'a>(text: &'a str, key: &str) -> &'a str {
    text.lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.trim() == key)
        .map(|(_, value)| value.trim())
        .unwrap_or("")
}
fn matches_connector(text: &str, connector: u32) -> bool {
    field(text, "DRM Connector Info")
        .rsplit_once("connector ")
        .and_then(|(_, id)| id.parse::<u32>().ok())
        == Some(connector)
        && !matches!(field(text, "Physical Address"), "" | "f.f.f.f")
}
struct Input {
    device: Device,
    keys: Keys,
}
fn connect(connector: u32, cancel: &AtomicBool) -> Result<Input, String> {
    for n in 0..8 {
        let path = PathBuf::from(format!("/dev/cec{n}"));
        if !path.exists() {
            continue;
        }
        let mut info = control(&path, &[], cancel)?;
        if !matches_connector(&info, connector) {
            continue;
        }
        match field(&info, "Logical Address Mask") {
            "0x0000" => {
                control(
                    &path,
                    &["--playback", "--cec-version-1.4", "--osd-name", "JellyBox"],
                    cancel,
                )?;
                info = control(&path, &[], cancel)?;
            }
            _ if field(&info, "OSD Name") != "'JellyBox'" => {
                return Err("CEC-Adapter ist bereits anderweitig konfiguriert".into())
            }
            _ => {}
        }
        if matches!(
            field(&info, "Logical Address Mask"),
            "" | "0x0000" | "0x8000"
        ) || !info.contains("Allow RC Passthrough")
        {
            return Err("Keine CEC-Wiedergabeadresse mit Fernbedienungseingabe".into());
        }
        let name = field(&info, "Adapter Name");
        let mut devices: Vec<_> = evdev::enumerate()
            .filter(|(_, device)| device.name() == Some(name))
            .collect();
        if devices.len() != 1 {
            return Err("CEC-Eingabegerät nicht eindeutig".into());
        }
        let (input_path, mut device) = devices.remove(0);
        device.set_nonblocking(true).map_err(|e| e.to_string())?;
        device.grab().map_err(|e| e.to_string())?;
        eprintln!(
            "JELLYBOX_CEC ready=true adapter={} input={} physical={} logical={}",
            path.display(),
            input_path.display(),
            field(&info, "Physical Address"),
            field(&info, "Logical Address Mask")
        );
        return Ok(Input {
            device,
            keys: Keys::default(),
        });
    }
    Err("Kein CEC-Adapter am aktiven Bildschirm".into())
}

type Worker = (JoinHandle<()>, mpsc::Receiver<Result<Input, String>>);
pub struct Cec {
    connector: u32,
    input: Option<Input>,
    worker: Option<Worker>,
    cancel: Arc<AtomicBool>,
    retry: Instant,
    status: Option<&'static str>,
}
impl Cec {
    pub fn new(connector: u32) -> Self {
        Self {
            connector,
            input: None,
            worker: None,
            cancel: Arc::new(AtomicBool::new(false)),
            retry: Instant::now(),
            status: Some("TV-Fernbedienung wird verbunden. USB-Tastatur bleibt verfügbar."),
        }
    }
    pub fn status_change(&mut self) -> Option<&'static str> {
        self.status.take()
    }
    pub fn connected(&self) -> bool {
        self.input.is_some()
    }
    pub fn poll(&mut self) -> Vec<Action> {
        if let Some((_, receiver)) = &self.worker {
            let result = match receiver.try_recv() {
                Ok(result) => Some(result),
                Err(mpsc::TryRecvError::Empty) => None,
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some(Err("CEC-Einrichtung unerwartet beendet".into()))
                }
            };
            if let Some(result) = result {
                let (worker, _) = self.worker.take().expect("worker");
                let _ = worker.join();
                match result {
                    Ok(input) => {
                        self.input = Some(input);
                        self.status=Some("TV-Fernbedienung: Pfeile / OK / Zurück. USB-Tastatur bleibt verfügbar.");
                    }
                    Err(error) => {
                        eprintln!("JELLYBOX_CEC unavailable: {error}");
                        self.status =
                            Some("TV-Fernbedienung nicht verfügbar. USB-Tastatur verwenden.");
                    }
                }
                self.retry = Instant::now() + Duration::from_secs(10);
            }
        }
        if self.input.is_none() && self.worker.is_none() && Instant::now() >= self.retry {
            let (sender, receiver) = mpsc::channel();
            let cancel = self.cancel.clone();
            let connector = self.connector;
            self.worker = Some((
                thread::spawn(move || {
                    let _ = sender.send(connect(connector, &cancel));
                }),
                receiver,
            ));
        }
        let Some(input) = &mut self.input else {
            return vec![];
        };
        let result = match input.device.fetch_events() {
            Ok(events) => Ok(events
                .filter(|event| event.event_type() == EventType::KEY)
                .filter_map(|event| {
                    let action = input.keys.action(event.code(), event.value());
                    if let Some(action) = action {
                        eprintln!(
                            "JELLYBOX_INPUT source=cec code={} value={} action={action:?}",
                            event.code(),
                            event.value()
                        );
                    }
                    action
                })
                .collect()),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => Ok(vec![]),
            Err(error) => Err(error),
        };
        match result {
            Ok(actions) => actions,
            Err(error) => {
                eprintln!("JELLYBOX_CEC disconnected: {error}");
                self.input = None;
                self.retry = Instant::now() + Duration::from_secs(1);
                self.status = Some("TV-Fernbedienung getrennt. USB-Tastatur bleibt verfügbar.");
                vec![]
            }
        }
    }
}
impl Drop for Cec {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        if let Some((worker, _)) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adapter_must_match_active_drm_connector_and_valid_physical_address() {
        let text = "DRM Connector Info : card 1, connector 35\nPhysical Address : 1.0.0.0\n";
        assert!(matches_connector(text, 35));
        assert!(!matches_connector(text, 44));
        assert!(!matches_connector(&text.replace("1.0.0.0", "f.f.f.f"), 35));
        assert!(!matches_connector("", 35));
    }
}
