//! Select a single connected Pi HDMI receiver that advertises stereo LPCM.
use std::{fs, path::Path};

fn stereo_pcm(eld: &str) -> bool {
    let fields: Vec<_> = eld
        .lines()
        .filter_map(|line| line.split_once(char::is_whitespace))
        .collect();
    let value = |key: &str| {
        fields
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, v)| v.trim())
            .unwrap_or("")
    };
    !value("monitor_name").is_empty()
        && (0..16).any(|n| {
            value(&format!("sad{n}_coding_type")).ends_with("LPCM")
                && value(&format!("sad{n}_channels"))
                    .parse::<u32>()
                    .is_ok_and(|c| c >= 2)
                && value(&format!("sad{n}_rates"))
                    .split_whitespace()
                    .any(|r| r == "48000")
        })
}

pub fn device() -> Result<Option<String>, String> {
    discover(Path::new("/proc/asound"))
}

fn discover(root: &Path) -> Result<Option<String>, String> {
    let mut devices = Vec::new();
    for entry in fs::read_dir(root).map_err(|e| format!("HDMI-Audio: {e}"))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name();
        let Some(number) = name.to_str().and_then(|s| s.strip_prefix("card")) else {
            continue;
        };
        if number.parse::<u32>().is_err() {
            continue;
        }
        let path = entry.path();
        let id = fs::read_to_string(path.join("id")).map_err(|e| e.to_string())?;
        let id = id.trim();
        if !matches!(id, "vc4hdmi0" | "vc4hdmi1") {
            continue;
        }
        let supported = fs::read_dir(&path)
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .any(|f| {
                f.file_name().to_string_lossy().starts_with("eld#")
                    && fs::read_to_string(f.path()).is_ok_and(|eld| stereo_pcm(&eld))
            });
        if supported {
            devices.push(format!("hdmi:CARD={id},DEV=0"));
        }
    }
    match devices.len() {
        0 => Ok(None),
        1 => Ok(devices.pop()),
        _ => Err("Mehrere HDMI-Audioempfänger: bitte nur den Test-TV anschließen".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ELD: &str = "monitor_name\tSAMSUNG\nsad0_coding_type\t[0x1] LPCM\nsad0_channels\t2\nsad0_rates\t[0xe0] 32000 44100 48000\n";
    #[test]
    fn requires_connected_stereo_pcm_at_48khz() {
        assert!(stereo_pcm(ELD));
        for bad in [
            ELD.replace("SAMSUNG", ""),
            ELD.replace("LPCM", "AC-3"),
            ELD.replace("channels\t2", "channels\t1"),
            ELD.replace("48000", "96000"),
        ] {
            assert!(!stereo_pcm(&bad));
        }
    }
    #[test]
    fn uses_stable_hdmi_id_and_rejects_ambiguous_outputs() {
        let path = std::env::temp_dir().join(format!("jellybox-audio-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let card = |n, id, eld| {
            let folder = path.join(format!("card{n}"));
            fs::create_dir(&folder).unwrap();
            fs::write(folder.join("id"), id).unwrap();
            fs::write(folder.join("eld#0"), eld).unwrap();
        };
        card(0, "Headphones", ELD);
        card(4, "vc4hdmi1", "sad_count\t0\n");
        assert_eq!(discover(&path).unwrap(), None);
        card(7, "vc4hdmi0", ELD);
        assert_eq!(
            discover(&path).unwrap().as_deref(),
            Some("hdmi:CARD=vc4hdmi0,DEV=0")
        );
        fs::write(path.join("card4/eld#0"), ELD).unwrap();
        assert!(discover(&path).is_err());
        fs::remove_dir_all(path).unwrap();
    }
}
