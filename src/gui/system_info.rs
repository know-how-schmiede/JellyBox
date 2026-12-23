//! Read-only local diagnostics. No shell, credentials, device IDs or privileged calls.
use std::{
    ffi::CString,
    fs,
    os::unix::ffi::OsStrExt,
    path::Path,
    sync::mpsc,
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

fn text(path: &str) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|value| value.trim_matches(['\0', '\n', '\r', ' ']).to_owned())
        .filter(|value| !value.is_empty())
}
fn gib(bytes: u64) -> String {
    format!("{:.1} GiB", bytes as f64 / 1_073_741_824.0)
}
fn field_kib(value: &str, name: &str) -> Option<u64> {
    let line = value
        .lines()
        .find(|line| line.split_once(':').is_some_and(|(key, _)| key == name))?;
    let mut parts = line.split_once(':')?.1.split_whitespace();
    let count = parts.next()?.parse::<u64>().ok()?;
    if parts.next()? != "kB" {
        return None;
    }
    Some(count.saturating_mul(1024))
}
fn memory(value: &str) -> Option<String> {
    let total = field_kib(value, "MemTotal").filter(|v| *v > 0)?;
    let available = field_kib(value, "MemAvailable")?.min(total);
    Some(format!(
        "RAM: {} gesamt · {} genutzt · {} verfügbar",
        gib(total),
        gib(total - available),
        gib(available)
    ))
}
fn temperature(value: &str) -> Option<String> {
    let value = value.trim().parse::<i32>().ok()?;
    (-40_000..=150_000)
        .contains(&value)
        .then(|| format!("{:.1} °C", value as f64 / 1000.0))
}
fn disk(path: &Path) -> Option<(u64, u64)> {
    let name = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut info = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    // statvfs writes a complete structure only on success; the pathname is NUL terminated.
    if unsafe { libc::statvfs(name.as_ptr(), info.as_mut_ptr()) } != 0 {
        return None;
    }
    let info = unsafe { info.assume_init() };
    Some((
        info.f_blocks.saturating_mul(info.f_frsize),
        info.f_bavail.saturating_mul(info.f_frsize),
    ))
}
fn snapshot() -> String {
    let unknown = || "Nicht verfügbar".to_owned();
    let model = text("/proc/device-tree/model").unwrap_or_else(unknown);
    let os = text("/etc/os-release")
        .and_then(|value| {
            value.lines().find_map(|line| {
                line.strip_prefix("PRETTY_NAME=")
                    .map(|v| v.trim_matches('"').to_owned())
            })
        })
        .unwrap_or_else(unknown);
    let kernel = text("/proc/sys/kernel/osrelease").unwrap_or_else(unknown);
    let temperature = text("/sys/class/thermal/thermal_zone0/temp")
        .and_then(|value| temperature(&value))
        .unwrap_or_else(unknown);
    let ram = text("/proc/meminfo")
        .and_then(|value| memory(&value))
        .unwrap_or_else(|| "RAM: Nicht verfügbar".into());
    let storage = disk(Path::new("/"))
        .map(|(total, free)| format!("{} gesamt · {} frei", gib(total), gib(free)))
        .unwrap_or_else(unknown);
    let sd = text("/sys/class/block/mmcblk0/size")
        .and_then(|value| value.parse::<u64>().ok())
        .map(|sectors| gib(sectors.saturating_mul(512)))
        .unwrap_or_else(unknown);
    let uptime = text("/proc/uptime")
        .and_then(|value| value.split_whitespace().next()?.parse::<f64>().ok())
        .filter(|v| v.is_finite() && *v >= 0.0)
        .map(|seconds| {
            let minutes = seconds as u64 / 60;
            format!(
                "{} Tage · {} Std. {} Min.",
                minutes / 1440,
                minutes / 60 % 24,
                minutes % 60
            )
        })
        .unwrap_or_else(unknown);
    format!("Modell: {model}\nSystem: {os}\nKernel: {kernel} · {}\nTemperatur: {temperature}\n{ram}\nSystemlaufwerk (/): {storage}\nSD-Karte (Rohkapazität): {sd}\nBetriebszeit: {uptime}\n\nAktualisierung alle 5 Sekunden. Fehlende Messwerte: Nicht verfügbar.", std::env::consts::ARCH)
}

#[derive(Default)]
pub struct Monitor {
    job: Option<(JoinHandle<()>, mpsc::Receiver<String>)>,
    last: Option<Instant>,
    refresh_pending: bool,
}
impl Monitor {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn refresh(&mut self) {
        self.last = None;
        self.refresh_pending = true;
    }
    pub fn poll(&mut self) -> Option<String> {
        let mut result = None;
        if let Some((handle, receiver)) = &self.job {
            if handle.is_finished() {
                if !self.refresh_pending {
                    result = receiver.try_recv().ok();
                }
                if let Some((handle, _)) = self.job.take() {
                    let _ = handle.join();
                }
                self.last = if self.refresh_pending {
                    None
                } else {
                    Some(Instant::now())
                };
            }
        }
        if self.job.is_none()
            && self
                .last
                .is_none_or(|last| last.elapsed() >= Duration::from_secs(5))
        {
            self.refresh_pending = false;
            let (sender, receiver) = mpsc::sync_channel(1);
            self.job = Some((
                thread::spawn(move || {
                    let _ = sender.send(snapshot());
                }),
                receiver,
            ));
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn diagnostics_distinguish_available_ram_missing_sensors_and_invalid_values() {
        let value = "MemTotal: 2048000 kB\nMemFree: 10000 kB\nMemAvailable: 1024000 kB\n";
        let label = memory(value).unwrap();
        assert!(label.contains("2.0 GiB gesamt"));
        assert!(label.contains("1.0 GiB verfügbar"));
        assert!(memory("MemTotal: 1 kB").is_none());
        assert!(memory("MemTotal: nope kB\nMemAvailable: 1 kB").is_none());
        assert_eq!(temperature("45678\n"), Some("45.7 °C".into()));
        assert!(temperature("invalid").is_none());
        assert!(temperature("200000").is_none());
        assert!(disk(Path::new("/nonexistent-jellybox-diagnostics")).is_none());
    }
    #[test]
    fn explicit_refresh_discards_a_finished_older_sample() {
        let mut monitor = Monitor::new();
        let (sender, receiver) = mpsc::sync_channel(1);
        let handle = thread::spawn(move || sender.send("old sample".into()).unwrap());
        while !handle.is_finished() {
            thread::yield_now();
        }
        monitor.job = Some((handle, receiver));
        monitor.refresh();
        assert!(monitor.poll().is_none());
        assert!(monitor.job.is_some());
        assert!(!monitor.refresh_pending);
    }
    #[test]
    fn snapshot_works_without_root_or_external_commands() {
        let value = snapshot();
        for field in [
            "Modell:",
            "System:",
            "Temperatur:",
            "RAM:",
            "Systemlaufwerk (/):",
            "SD-Karte",
            "Betriebszeit:",
        ] {
            assert!(value.contains(field));
        }
        assert!(!value.contains("Serial"));
    }
}
