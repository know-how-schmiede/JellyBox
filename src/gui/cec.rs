//! One CEC owner, asynchronous bounded jobs, kernel RC as the only key path.
use super::cec_observer::{Event, Observer};
use crate::{
    cec_input::Keys,
    cec_recovery::{Outcome, Recovery, State},
    input::KeyEvent,
};
use evdev::{Device, EventType};
use std::{
    io::{self, Read},
    os::{fd::AsRawFd, unix::process::CommandExt},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc, Arc,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

struct Process(Child, bool);
impl Drop for Process {
    fn drop(&mut self) {
        if self.1 {
            return;
        }
        // The helper and any inherited-pipe children share this process group.
        unsafe {
            libc::kill(-(self.0.id() as i32), libc::SIGKILL);
        }
        let _ = self.0.wait();
    }
}
fn control(path: &Path, args: &[&str], cancel: &dyn Fn() -> bool) -> Result<String, String> {
    run_control("cec-ctl", path, args, cancel, Duration::from_secs(5))
}
fn run_control(
    program: &str,
    path: &Path,
    args: &[&str],
    cancel: &dyn Fn() -> bool,
    budget: Duration,
) -> Result<String, String> {
    if cancel() {
        return Err("CEC-Auftrag abgebrochen".into());
    }
    let child = Command::new(program)
        .arg("-d")
        .arg(path)
        .args(args)
        .env("LC_ALL", "C")
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("cec-ctl: {e}"))?;
    let mut child = Process(child, false);
    let mut output = child.0.stdout.take().ok_or("CEC-Ausgabe fehlt")?;
    let fd = output.as_raw_fd();
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
    if flags < 0 || unsafe { libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) } < 0 {
        return Err("CEC-Ausgabekanal nicht verfügbar".into());
    }
    let deadline = Instant::now() + budget;
    let mut bytes = Vec::new();
    let mut eof = false;
    loop {
        if cancel() || Instant::now() >= deadline {
            return Err("CEC-Einzelaufruf ohne Bestätigung beendet".into());
        }
        let mut buffer = [0; 4096];
        loop {
            match output.read(&mut buffer) {
                Ok(0) => {
                    eof = true;
                    break;
                }
                Ok(count) => {
                    bytes.extend_from_slice(&buffer[..count]);
                    if bytes.len() > 32768 {
                        return Err("CEC-Ausgabe zu groß".into());
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e.to_string()),
            }
        }
        if let Some(status) = child.0.try_wait().map_err(|e| e.to_string())? {
            if !status.success() {
                return Err(format!("CEC-Einzelaufruf fehlgeschlagen: {status}"));
            }
            if eof {
                child.1 = true;
                return String::from_utf8(bytes).map_err(|_| "Ungültige CEC-Ausgabe".into());
            }
            // A descendant must not keep an inherited output pipe open indefinitely.
            unsafe {
                libc::kill(-(child.0.id() as i32), libc::SIGKILL);
            }
        }
        thread::sleep(Duration::from_millis(20));
    }
}
fn field<'a>(text: &'a str, key: &str) -> &'a str {
    text.lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.trim() == key)
        .map(|(_, value)| value.trim())
        .unwrap_or("")
}
fn source_address(text: &str) -> Option<&str> {
    let address = field(text, "Physical Address");
    let parts: Vec<_> = address.split('.').collect();
    if parts.len() != 4
        || parts
            .iter()
            .any(|p| p.len() != 1 || !p.bytes().all(|v| v.is_ascii_hexdigit()))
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
fn matches_connector(text: &str, connector: u32) -> bool {
    field(text, "DRM Connector Info")
        .rsplit_once("connector ")
        .and_then(|(_, v)| v.parse::<u32>().ok())
        == Some(connector)
        && source_address(text).is_some()
}
fn tv_is_on(text: &str) -> bool {
    text.contains("Received from TV (0)") && field(text, "pwr-state") == "on (0x00)"
}
fn probe_with(
    info: &str,
    mut query: impl FnMut(&[&str]) -> Result<String, String>,
    allowed: impl Fn() -> bool,
) -> Outcome {
    let Some(address) = source_address(info) else {
        return Outcome::Changed;
    };
    if !allowed() {
        return Outcome::Changed;
    }
    let power = match query(&[
        "--to",
        "0",
        "--timeout",
        "800",
        "--give-device-power-status",
    ]) {
        Ok(v) => v,
        Err(_) => return Outcome::Waiting,
    };
    if !tv_is_on(&power) {
        return Outcome::Waiting;
    }
    let observed = Instant::now();
    let current = match query(&[]) {
        Ok(v) => v,
        Err(_) => return Outcome::Waiting,
    };
    if !allowed()
        || source_address(&current) != Some(address)
        || field(&current, "DRM Connector Info") != field(info, "DRM Connector Info")
        || field(&current, "Logical Address Mask") != field(info, "Logical Address Mask")
        || field(&current, "OSD Name") != "'JellyBox'"
        || observed.elapsed() > Duration::from_secs(2)
    {
        return Outcome::Changed;
    }
    // From here, an error is an uncertain write, never a retryable read failure.
    match query(&[
        "--to",
        "15",
        "--active-source",
        &format!("phys-addr={address}"),
    ]) {
        Ok(text)
            if text.contains("ACTIVE_SOURCE (0x82)")
                && text.contains("Sequence:")
                && !text.contains("Transmit failed") =>
        {
            Outcome::Sent
        }
        _ => Outcome::Unconfirmed,
    }
}
struct Input {
    device: Device,
    keys: Keys,
    path: PathBuf,
    info: String,
    observer: Option<Observer>,
    key_seen: bool,
}
fn connect(connector: u32, cancel: &AtomicBool) -> Result<Input, String> {
    let cancelled = || cancel.load(Ordering::Acquire);
    for n in 0..8 {
        let path = PathBuf::from(format!("/dev/cec{n}"));
        if !path.exists() {
            continue;
        }
        let mut info = control(&path, &[], &cancelled)?;
        if !matches_connector(&info, connector) {
            continue;
        }
        match field(&info, "Logical Address Mask") {
            "0x0000" => {
                control(
                    &path,
                    &["--playback", "--cec-version-1.4", "--osd-name", "JellyBox"],
                    &cancelled,
                )?;
                info = control(&path, &[], &cancelled)?;
            }
            _ if field(&info, "OSD Name") != "'JellyBox'" => {
                return Err("CEC-Adapter ist anderweitig konfiguriert".into())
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
        let physical = u16::from_str_radix(
            &source_address(&info)
                .ok_or("CEC-Adresse fehlt")?
                .replace('.', ""),
            16,
        )
        .map_err(|_| "Ungültige CEC-Adresse")?;
        let logical = u16::from_str_radix(
            field(&info, "Logical Address Mask").trim_start_matches("0x"),
            16,
        )
        .map_err(|_| "Ungültige CEC-Zuordnung")?;
        let observer = match Observer::open(&path, physical, logical) {
            Ok(v) => Some(v),
            Err(e) => {
                eprintln!("JELLYBOX_CEC routing_observer=unavailable reason={e}");
                None
            }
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
            path,
            info,
            observer,
            key_seen: false,
        });
    }
    Err("Kein CEC-Adapter am aktiven Bildschirm".into())
}
enum Reply {
    Connected(Result<Box<Input>, String>),
    Probed(u64, Outcome),
}
struct Worker {
    handle: JoinHandle<()>,
    receiver: mpsc::Receiver<Reply>,
    cancel: Arc<AtomicBool>,
    generation: u64,
}
pub struct Cec {
    connector: u32,
    input: Option<Input>,
    worker: Option<Worker>,
    policy: Recovery,
    generation: Arc<AtomicU64>,
    started: Instant,
    retry: Instant,
    failures: u32,
    status: Option<&'static str>,
}
impl Cec {
    pub fn new(connector: u32) -> Self {
        Self {
            connector,
            input: None,
            worker: None,
            policy: Recovery::new(0),
            generation: Arc::new(AtomicU64::new(1)),
            started: Instant::now(),
            retry: Instant::now(),
            failures: 0,
            status: Some("TV-Fernbedienung wird verbunden. USB-Tastatur bleibt verfügbar."),
        }
    }
    fn now(&self) -> u64 {
        self.started.elapsed().as_millis() as u64
    }
    fn publish(&self) {
        self.generation
            .store(self.policy.generation(), Ordering::Release);
        if let Some(worker) = &self.worker {
            if worker.generation != self.policy.generation() {
                worker.cancel.store(true, Ordering::Release);
            }
        }
    }
    pub fn reconnect(&mut self) {
        self.policy.request(self.now());
        self.publish();
        self.retry = Instant::now();
        self.status = Some("TV-Fernbedienung wird neu verbunden. Eingabe bleibt verfügbar.");
    }
    pub fn status_change(&mut self) -> Option<&'static str> {
        self.status.take()
    }
    pub fn connected(&self) -> bool {
        self.input.is_some()
    }
    pub fn poll(&mut self, player_active: bool) -> Vec<KeyEvent> {
        let before = self.policy.state;
        self.policy.expire(self.now());
        self.publish();
        if before != self.policy.state && self.policy.state == State::AwaitingSelection {
            self.status = Some("Warte auf erneute Auswahl von JellyBox am TV oder Neuverbindung.");
            eprintln!("JELLYBOX_CEC awaiting_source_selection=true");
        }
        if self.worker.as_ref().is_some_and(|w| w.handle.is_finished()) {
            let worker = self.worker.take().expect("finished worker");
            let _ = worker.handle.join();
            if worker.generation == self.policy.generation() {
                match worker.receiver.try_recv() {
                    Ok(Reply::Connected(Ok(input))) => {
                        self.input = Some(*input);
                        self.failures = 0;
                        self.status =
                            Some("CEC-Eingabegerät bereit. Quellenanmeldung wird geprüft.");
                    }
                    Ok(Reply::Connected(Err(error))) => {
                        self.failures = self.failures.saturating_add(1);
                        self.retry = Instant::now()
                            + Duration::from_millis((500_u64 << self.failures.min(6)).min(30_000));
                        eprintln!("JELLYBOX_CEC waiting_for_device: {error}");
                        self.status = Some("Warte auf CEC-Gerät. USB-Tastatur bleibt verfügbar.");
                    }
                    Ok(Reply::Probed(ticket, outcome)) => {
                        self.policy.finish(ticket, outcome, self.now());
                        match outcome {
                            Outcome::Sent => {
                                eprintln!("JELLYBOX_CEC source_announcement=requested");
                                self.status =
                                    Some("CEC-Anmeldung gesendet. Tastenempfang wird geprüft.");
                            }
                            Outcome::Waiting => {
                                self.status =
                                    Some("Warte auf TV-Antwort. Eingabe bleibt verfügbar.")
                            }
                            Outcome::Unconfirmed => {
                                eprintln!("JELLYBOX_CEC source_announcement=unconfirmed");
                                self.status = Some(
                                    "CEC-Anmeldung unbestätigt. Keine automatische Wiederholung.",
                                );
                            }
                            Outcome::Changed => {
                                self.input = None;
                                self.retry = Instant::now() + Duration::from_secs(1);
                                self.status =
                                    Some("CEC-Zuordnung geändert. Verbindung wird erneut geprüft.");
                            }
                        }
                    }
                    Err(_) => {
                        self.policy
                            .finish(worker.generation, Outcome::Unconfirmed, self.now());
                        self.retry = Instant::now() + Duration::from_secs(1);
                        self.status =
                            Some("CEC-Auftrag unbestätigt. Neuverbindung bleibt verfügbar.");
                    }
                }
            }
        }
        let mut events = vec![];
        let mut disconnected = false;
        let mut actions = vec![];
        if let Some(input) = &mut self.input {
            if let Some(observer) = &mut input.observer {
                match observer.poll() {
                    Ok(value) => events = value,
                    Err(_) => disconnected = true,
                }
            }
            match input.device.fetch_events() {
                Ok(keys) => {
                    for event in keys {
                        if event.event_type() == EventType::SYNCHRONIZATION && event.code() == 3 {
                            input.keys = Keys::default();
                            actions.push(KeyEvent::Cancelled);
                            continue;
                        }
                        if event.event_type() != EventType::KEY {
                            continue;
                        }
                        if let Some(action) =
                            input.keys.event(event.code(), event.value(), player_active)
                        {
                            eprintln!(
                                "JELLYBOX_INPUT source=cec code={} value={} action={action:?}",
                                event.code(),
                                event.value()
                            );
                            actions.push(action);
                        }
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
                Err(_) => disconnected = true,
            }
        }
        let mut away = false;
        for event in events {
            match event {
                Event::Selected => {
                    self.policy.selected(self.now());
                    eprintln!("JELLYBOX_CEC selected_by_tv=true");
                }
                Event::Away => {
                    away = true;
                    self.policy.away();
                    self.status = Some("TV-Quelle derzeit nicht JellyBox. USB bleibt verfügbar.");
                }
                Event::Changed => disconnected = true,
            }
            self.publish();
        }
        if away || disconnected {
            actions.clear();
            actions.push(KeyEvent::Cancelled);
        }
        if disconnected {
            self.input = None;
            self.policy.away();
            self.retry = Instant::now() + Duration::from_secs(1);
            self.status = Some("CEC-Verbindung geändert. Eingabegerät wird erneut gesucht.");
        } else if actions
            .iter()
            .any(|e| matches!(e, KeyEvent::Press(_) | KeyEvent::Repeat(_)))
        {
            self.policy.keys_work();
            if let Some(input) = &mut self.input {
                if !input.key_seen {
                    input.key_seen = true;
                    eprintln!("JELLYBOX_CEC key_received=true");
                }
            }
            self.status = Some("TV-Fernbedienung: Tastenempfang bestätigt. USB bleibt verfügbar.");
        }
        let previous = self.policy.state;
        let ticket = if self.worker.is_none() && self.input.is_some() {
            self.policy.next(self.now())
        } else {
            None
        };
        if previous != self.policy.state && self.policy.state == State::AwaitingSelection {
            self.status = Some("Warte auf erneute Auswahl von JellyBox am TV oder Neuverbindung.");
            eprintln!("JELLYBOX_CEC awaiting_source_selection=true");
        }
        self.publish();
        if self.worker.is_none() {
            let cancel = Arc::new(AtomicBool::new(false));
            let cancelled = cancel.clone();
            let (sender, receiver) = mpsc::channel();
            let generation = self.policy.generation();
            if self.input.is_none() && Instant::now() >= self.retry {
                let connector = self.connector;
                self.worker = Some(Worker {
                    handle: thread::spawn(move || {
                        let _ = sender.send(Reply::Connected(
                            connect(connector, &cancelled).map(Box::new),
                        ));
                    }),
                    receiver,
                    cancel,
                    generation,
                });
            } else if let Some(ticket) = ticket {
                let input = self.input.as_ref().expect("probe needs input");
                let path = input.path.clone();
                let info = input.info.clone();
                let latest = self.generation.clone();
                self.worker = Some(Worker {
                    handle: thread::spawn(move || {
                        let aborted = || {
                            cancelled.load(Ordering::Acquire)
                                || latest.load(Ordering::Acquire) != ticket
                        };
                        let outcome =
                            probe_with(&info, |args| control(&path, args, &aborted), || !aborted());
                        let _ = sender.send(Reply::Probed(ticket, outcome));
                    }),
                    receiver,
                    cancel,
                    generation,
                });
            }
        }
        actions
    }
}
impl Drop for Cec {
    fn drop(&mut self) {
        if let Some(worker) = self.worker.take() {
            worker.cancel.store(true, Ordering::Release);
            let deadline = Instant::now() + Duration::from_millis(250);
            while !worker.handle.is_finished() && Instant::now() < deadline {
                thread::sleep(Duration::from_millis(10));
            }
            if worker.handle.is_finished() {
                let _ = worker.handle.join();
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const INFO:&str="Physical Address: 1.0.0.0\nDRM Connector Info: card 1, connector 35\nLogical Address Mask: 0x0100\nOSD Name: 'JellyBox'\n";
    const ON: &str = "Received from TV (0):\npwr-state: on (0x00)";
    #[test]
    fn missing_tv_never_sends_and_uncertain_transmit_is_not_a_read_failure() {
        let result = probe_with(
            INFO,
            |args| {
                assert!(args.contains(&"--give-device-power-status"));
                Ok("NACK".into())
            },
            || true,
        );
        assert_eq!(result, Outcome::Waiting);
        let mut sends = 0;
        let result = probe_with(
            INFO,
            |args| {
                if args.is_empty() {
                    Ok(INFO.into())
                } else if args.contains(&"--active-source") {
                    sends += 1;
                    Err("lost output".into())
                } else {
                    Ok(ON.into())
                }
            },
            || true,
        );
        assert_eq!(result, Outcome::Unconfirmed);
        assert_eq!(sends, 1);
    }
    #[test]
    fn changed_mapping_and_stale_authorization_prevent_source_write() {
        let result = probe_with(
            INFO,
            |args| {
                if args.is_empty() {
                    Ok(INFO.replace("0x0100", "0x0010"))
                } else {
                    assert!(!args.contains(&"--active-source"));
                    Ok(ON.into())
                }
            },
            || true,
        );
        assert_eq!(result, Outcome::Changed);
        assert_eq!(
            probe_with(INFO, |_| panic!("cancelled before any IO"), || false),
            Outcome::Changed
        );
    }
    #[test]
    fn valid_on_rechecks_owner_before_a_single_write() {
        let mut calls = 0;
        let result = probe_with(
            INFO,
            |args| {
                calls += 1;
                Ok(if args.is_empty() {
                    INFO
                } else if args.contains(&"--active-source") {
                    "ACTIVE_SOURCE (0x82)\nSequence: 4"
                } else {
                    ON
                }
                .into())
            },
            || true,
        );
        assert_eq!(result, Outcome::Sent);
        assert_eq!(calls, 3);
        assert!(matches_connector(INFO, 35));
        assert!(!matches_connector(INFO, 44));
        assert!(!tv_is_on("pwr-state: on (0x00)"));
        for value in ["0.0.0.0", "f.f.f.f", "1.0.2.0"] {
            assert!(source_address(&format!("Physical Address: {value}")).is_none());
        }
    }
    #[test]
    fn reconnect_fences_previous_work_without_starting_hardware() {
        let mut cec = Cec::new(35);
        let before = cec.policy.generation();
        cec.reconnect();
        assert!(cec.policy.generation() > before);
        assert!(cec.worker.is_none());
    }
    #[test]
    fn helper_output_flood_and_inherited_pipe_are_bounded_and_reaped() {
        use std::{fs, os::unix::fs::PermissionsExt};
        let folder = std::env::temp_dir().join(format!(
            "jellybox-cec-helper-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&folder).unwrap();
        let helper = folder.join("helper");
        for text in [
            "#!/bin/sh\nwhile :; do printf '0123456789012345678901234567890123456789'; done\n",
            "#!/bin/sh\nsleep 60 &\nexit 0\n",
        ] {
            fs::write(&helper, text).unwrap();
            fs::set_permissions(&helper, fs::Permissions::from_mode(0o700)).unwrap();
            let start = Instant::now();
            let _ = run_control(
                helper.to_str().unwrap(),
                Path::new("unused"),
                &[],
                &|| false,
                Duration::from_millis(300),
            );
            assert!(start.elapsed() < Duration::from_secs(2));
        }
        fs::remove_file(helper).unwrap();
        fs::remove_dir(folder).unwrap();
    }
}
