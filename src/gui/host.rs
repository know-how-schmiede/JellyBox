//! Bounded Linux helpers. Network discovery and logind never block the UI loop.
use std::{
    io::Read,
    process::{Command, Stdio},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

fn output(program: &str, args: &[&str]) -> Result<String, String> {
    let mut child = Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "Systemdienst nicht verfügbar".to_owned())?;
    let deadline = Instant::now() + Duration::from_secs(4);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    return Err("Systemanfrage abgelehnt".into());
                }
                let mut text = String::new();
                child
                    .stdout
                    .take()
                    .ok_or("Systemantwort fehlt")?
                    .read_to_string(&mut text)
                    .map_err(|_| "Systemantwort unlesbar")?;
                return Ok(text);
            }
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("Systemanfrage hat das Zeitlimit erreicht".into());
            }
        }
    }
}
fn network(text: &str) -> Result<String, String> {
    let interfaces: Vec<serde_json::Value> =
        serde_json::from_str(text).map_err(|_| "Netzwerkstatus unlesbar")?;
    let address = |name| {
        let Some(interface) = interfaces.iter().find(|i| i["ifname"] == name) else {
            return "nicht verbunden".to_owned();
        };
        if interface["operstate"] != "UP" {
            return "nicht verbunden".to_owned();
        }
        let mut addresses: Vec<_> = interface["addr_info"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|a| a["family"] == "inet" && a["scope"] == "global")
            .filter_map(|a| a["local"].as_str())
            .filter_map(|a| a.parse::<std::net::Ipv4Addr>().ok())
            .collect();
        addresses.sort();
        addresses.dedup();
        if addresses.is_empty() {
            "keine IP-Adresse".into()
        } else {
            addresses
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        }
    };
    Ok(format!(
        "LAN: {} · WLAN: {}",
        address("eth0"),
        address("wlan0")
    ))
}
fn bus(method: &str, args: &[&str]) -> Result<String, String> {
    let mut command = vec![
        "--system",
        "--timeout=3s",
        "call",
        "org.freedesktop.login1",
        "/org/freedesktop/login1",
        "org.freedesktop.login1.Manager",
        method,
    ];
    command.extend_from_slice(args);
    output("/usr/bin/busctl", &command)
}
fn allowed(reply: &str) -> bool {
    reply.trim() == "s \"yes\""
}
pub fn poweroff() -> JoinHandle<Result<(), String>> {
    thread::spawn(|| {
        if !allowed(&bus("CanPowerOff", &[])?) {
            return Err("Ausschalten ist nicht freigegeben oder wird vom System blockiert. Bitte Einrichtung prüfen.".into());
        }
        // Respect logind authorization and inhibitors; never use force or a shell.
        bus("PowerOff", &["b", "false"]).map(|_| ()).map_err(|_| {
            "Ausschalten wurde vom System abgelehnt. JellyBox bleibt bedienbar.".into()
        })
    })
}
pub struct Network {
    worker: Option<JoinHandle<Result<String, String>>>,
    next: Instant,
}
pub struct Clock {
    worker: Option<JoinHandle<Result<String, String>>>,
    next: Instant,
}
fn clock(text: &str) -> Option<(String, u64)> {
    let values = text
        .trim()
        .split(':')
        .map(str::parse::<u64>)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    if values.len() != 3 || values[0] > 23 || values[1] > 59 || values[2] > 59 {
        return None;
    }
    Some((format!("{:02}:{:02}", values[0], values[1]), 60 - values[2]))
}
impl Clock {
    pub fn new() -> Self {
        Self {
            worker: None,
            next: Instant::now(),
        }
    }
    pub fn poll(&mut self) -> Option<String> {
        if self.worker.as_ref().is_some_and(|w| w.is_finished()) {
            let parsed = self
                .worker
                .take()
                .expect("clock")
                .join()
                .ok()
                .and_then(Result::ok)
                .and_then(|v| clock(&v));
            let (label, delay) = parsed.unwrap_or_else(|| ("--:--".into(), 15));
            self.next = Instant::now() + Duration::from_secs(delay);
            return Some(label);
        }
        if self.worker.is_none() && Instant::now() >= self.next {
            self.worker = Some(thread::spawn(|| output("/usr/bin/date", &["+%H:%M:%S"])));
        }
        None
    }
}
impl Drop for Clock {
    fn drop(&mut self) {
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
impl Network {
    pub fn new() -> Self {
        Self {
            worker: None,
            next: Instant::now(),
        }
    }
    pub fn poll(&mut self) -> Option<String> {
        if self.worker.as_ref().is_some_and(|w| w.is_finished()) {
            let result = self.worker.take().expect("network worker").join();
            self.next = Instant::now() + Duration::from_secs(3);
            return Some(
                result
                    .ok()
                    .and_then(Result::ok)
                    .unwrap_or_else(|| "LAN: nicht verfügbar · WLAN: nicht verfügbar".into()),
            );
        }
        if self.worker.is_none() && Instant::now() >= self.next {
            self.worker = Some(thread::spawn(|| {
                network(&output("/usr/bin/ip", &["-j", "-4", "address", "show"])?)
            }));
        }
        None
    }
}
impl Drop for Network {
    fn drop(&mut self) {
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clock_uses_minute_boundary_and_rejects_bad_system_output() {
        assert_eq!(clock("09:07:59\n"), Some(("09:07".into(), 1)));
        assert_eq!(clock("23:59:00"), Some(("23:59".into(), 60)));
        for value in ["24:00:00", "10:60:00", "10:20:60", "10:00", "bad"] {
            assert!(clock(value).is_none());
        }
    }
    #[test]
    fn disconnected_interfaces_do_not_keep_an_old_address() {
        let json = r#"[{"ifname":"eth0","operstate":"DOWN","addr_info":[{"family":"inet","scope":"global","local":"192.0.2.5"}]},{"ifname":"wlan0","operstate":"UP","addr_info":[{"family":"inet6","scope":"global","local":"2001:db8::1"},{"family":"inet","scope":"global","local":"192.0.2.7"}]}]"#;
        assert_eq!(
            network(json).unwrap(),
            "LAN: nicht verbunden · WLAN: 192.0.2.7"
        );
        assert!(network("bad response").is_err());
        assert_eq!(
            network("[]").unwrap(),
            "LAN: nicht verbunden · WLAN: nicht verbunden"
        );
        assert_eq!(
            network(r#"[{"ifname":"eth0","operstate":"UP"}]"#).unwrap(),
            "LAN: keine IP-Adresse · WLAN: nicht verbunden"
        );
    }
    #[test]
    fn only_an_unconditional_yes_allows_a_shutdown() {
        assert!(allowed("s \"yes\"\n"));
        for reply in [
            "yes",
            "s \"challenge\"",
            "s \"no\"",
            "s \"na\"",
            "s \"inhibited\"",
        ] {
            assert!(!allowed(reply));
        }
    }
}
