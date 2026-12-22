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
        && source_address(text).is_some()
}
fn source_address(text: &str) -> Option<&str> {
    let address = field(text, "Physical Address");
    let parts: Vec<_> = address.split('.').collect();
    if parts.len() != 4
        || parts
            .iter()
            .any(|part| part.len() != 1 || !part.bytes().all(|v| v.is_ascii_hexdigit()))
        || parts[0] == "0"
        || address.eq_ignore_ascii_case("f.f.f.f")
    {
        return None;
    }
    let mut zero = false;
    for part in parts {
        if part == "0" {
            zero = true;
        } else if zero {
            return None;
        }
    }
    Some(address)
}
fn tv_is_on(text: &str) -> bool {
    text.contains("Received from TV (0)") && field(text, "pwr-state") == "on (0x00)"
}
fn announce_source(path: &Path, info: &str, cancel: &AtomicBool) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(30);
    announce_source_with(
        info,
        |args| control(path, args, cancel),
        || {
            // Only the initial/explicit handshake waits; no later source reclaim.
            for _ in 0..10 {
                if cancel.load(Ordering::Relaxed) || Instant::now() >= deadline {
                    return false;
                }
                thread::sleep(Duration::from_millis(50));
            }
            Instant::now() < deadline
        },
    )
}
fn announce_source_with(
    info: &str,
    mut query: impl FnMut(&[&str]) -> Result<String, String>,
    mut retry: impl FnMut() -> bool,
) -> Result<(), String> {
    let address = source_address(info).ok_or("Keine gültige eigene CEC-Quelladresse")?;
    let mut waiting = false;
    loop {
        let power = query(&[
            "--to",
            "0",
            "--timeout",
            "800",
            "--give-device-power-status",
        ])?;
        if tv_is_on(&power) {
            break;
        }
        if !waiting {
            eprintln!("JELLYBOX_CEC source_announcement=waiting_for_tv_on");
            waiting = true;
        }
        if !retry() {
            return Err(
                "Keine frische TV-On-Antwort im Startzeitfenster; Quelle bleibt unverändert".into(),
            );
        }
    }
    let observed = Instant::now();
    let current = query(&[])?;
    if source_address(&current) != Some(address)
        || field(&current, "DRM Connector Info") != field(info, "DRM Connector Info")
        || field(&current, "Logical Address Mask") != field(info, "Logical Address Mask")
        || field(&current, "OSD Name") != "'JellyBox'"
        || observed.elapsed() > Duration::from_secs(2)
    {
        return Err(
            "CEC-Zuordnung geändert oder TV-Antwort zu alt; Quelle bleibt unverändert".into(),
        );
    }
    query(&[
        "--to",
        "15",
        "--active-source",
        &format!("phys-addr={address}"),
    ])?;
    eprintln!("JELLYBOX_CEC source_announcement=requested physical={address}");
    Ok(())
}
struct Input {
    device: Device,
    keys: Keys,
    source_requested: bool,
    key_seen: bool,
}
fn connect(
    connector: u32,
    cancel: &AtomicBool,
    source_attempted: &AtomicBool,
) -> Result<Input, String> {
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
        // One attempt per application activation or explicit user request, never
        // periodically reclaim the source after the user switches TV inputs.
        let source_requested = if !source_attempted.swap(true, Ordering::Relaxed) {
            match announce_source(&path, &info, cancel) {
                Ok(()) => true,
                Err(error) => {
                    eprintln!("JELLYBOX_CEC source_announcement=skipped reason={error}");
                    false
                }
            }
        } else {
            false
        };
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
            source_requested,
            key_seen: false,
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
    source_attempted: Arc<AtomicBool>,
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
            source_attempted: Arc::new(AtomicBool::new(false)),
        }
    }
    pub fn reconnect(&mut self) {
        if self.worker.is_some() {
            return;
        }
        self.input = None;
        self.source_attempted.store(false, Ordering::Relaxed);
        self.retry = Instant::now();
        self.status = Some("TV-Fernbedienung wird neu verbunden. USB-Tastatur bleibt verfügbar.");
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
                        self.status = Some(if input.source_requested {
                            "CEC-Quellenanmeldung gesendet. TV-Fernbedienung bitte prüfen."
                        } else {
                            "CEC-Eingabegerät bereit. Bei Bedarf in Einstellungen die TV-Fernbedienung verbinden."
                        });
                        self.input = Some(input);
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
            let source_attempted = self.source_attempted.clone();
            self.worker = Some((
                thread::spawn(move || {
                    let _ = sender.send(connect(connector, &cancel, &source_attempted));
                }),
                receiver,
            ));
        }
        let Some(input) = &mut self.input else {
            return vec![];
        };
        let result: Result<Vec<Action>, io::Error> = match input.device.fetch_events() {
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
            Ok(actions) => {
                if !actions.is_empty() && !input.key_seen {
                    input.key_seen = true;
                    self.status = Some(
                        "TV-Fernbedienung: Tastenempfang bestätigt. USB-Tastatur bleibt verfügbar.",
                    );
                    eprintln!("JELLYBOX_CEC key_received=true");
                }
                actions
            }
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
    const OWN_INFO: &str = "Physical Address: 1.0.0.0\nDRM Connector Info: card 1, connector 35\nLogical Address Mask: 0x0100\nOSD Name: 'JellyBox'\n";
    const ON: &str = "Received from TV (0):\npwr-state: on (0x00)";
    #[test]
    fn late_tv_on_is_retried_but_source_is_sent_exactly_once() {
        let mut queries = 0;
        let mut sources = 0;
        let mut pauses = 0;
        announce_source_with(
            OWN_INFO,
            |args| {
                if args.contains(&"--give-device-power-status") {
                    queries += 1;
                    Ok(if queries < 3 {
                        "Transmit failed: NACK"
                    } else {
                        ON
                    }
                    .into())
                } else if args.is_empty() {
                    Ok(OWN_INFO.into())
                } else {
                    assert!(args.contains(&"--active-source"));
                    sources += 1;
                    Ok(String::new())
                }
            },
            || {
                pauses += 1;
                true
            },
        )
        .unwrap();
        assert_eq!((queries, pauses, sources), (3, 2, 1));
    }
    #[test]
    fn retry_budget_or_cancellation_expires_without_source_announcement() {
        let mut queries = 0;
        let mut remaining = 2;
        let result = announce_source_with(
            OWN_INFO,
            |args| {
                assert!(args.contains(&"--give-device-power-status"));
                queries += 1;
                Ok("Received from TV (0):\npwr-state: standby (0x01)".into())
            },
            || {
                remaining -= 1;
                remaining > 0
            },
        );
        assert!(result.is_err());
        assert_eq!(queries, 2);
    }
    #[test]
    fn changed_mapping_after_wait_prevents_source_announcement() {
        let mut queries = 0;
        let result = announce_source_with(
            OWN_INFO,
            |args| {
                if args.contains(&"--give-device-power-status") {
                    queries += 1;
                    Ok(if queries == 1 { "No reply" } else { ON }.into())
                } else {
                    assert!(
                        args.is_empty(),
                        "No source announcement after mapping change"
                    );
                    Ok(OWN_INFO.replace("0x0100", "0x0010"))
                }
            },
            || true,
        );
        assert!(result.is_err());
    }
    #[test]
    fn adapter_must_match_active_drm_connector_and_valid_physical_address() {
        let text = "DRM Connector Info : card 1, connector 35\nPhysical Address : 1.0.0.0\n";
        assert!(matches_connector(text, 35));
        assert!(!matches_connector(text, 44));
        assert!(!matches_connector(&text.replace("1.0.0.0", "f.f.f.f"), 35));
        assert!(!matches_connector("", 35));
    }
    #[test]
    fn source_address_and_fresh_tv_on_reply_are_required() {
        for address in [
            "", "0.0.0.0", "f.f.f.f", "1.0.2.0", "1.0.0", "1.0.0.00", "1.0.0.g",
        ] {
            assert!(source_address(&format!("Physical Address: {address}")).is_none());
        }
        for address in ["1.0.0.0", "2.3.0.0", "a.b.c.d"] {
            assert_eq!(
                source_address(&format!("Physical Address: {address}")),
                Some(address)
            );
        }
        let reply = "Received from TV (0):\nREPORT_POWER_STATUS (0x90):\npwr-state: on (0x00)";
        assert!(tv_is_on(reply));
        for state in ["standby (0x01)", "to-on (0x02)", "to-standby (0x03)"] {
            assert!(!tv_is_on(&reply.replace("on (0x00)", state)));
        }
        assert!(!tv_is_on("pwr-state: on (0x00)"));
        assert!(!tv_is_on("Transmit failed: NACK"));
    }
    #[test]
    fn explicit_reconnect_resets_the_one_shot_gate_without_starting_hardware() {
        let mut cec = Cec::new(35);
        cec.source_attempted.store(true, Ordering::Relaxed);
        cec.reconnect();
        assert!(!cec.source_attempted.load(Ordering::Relaxed));
        assert!(cec.worker.is_none() && cec.input.is_none());
    }
}
