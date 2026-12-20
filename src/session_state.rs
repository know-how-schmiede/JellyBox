//! Small local checkpoint for service updates. It does not resume a Jellyfin session.
use std::{fs, io, path::Path};

#[derive(Debug, PartialEq, Eq)]
pub struct Checkpoint {
    pub title_id: String,
    pub position_seconds: u64,
}
impl Checkpoint {
    pub fn load(path: &Path) -> Option<Self> {
        let text = fs::read_to_string(path).ok()?;
        let mut lines = text.lines();
        if lines.next()? != "format=1" {
            return None;
        }
        let title_id = lines.next()?.strip_prefix("title_id=")?.to_owned();
        let position_seconds = lines
            .next()?
            .strip_prefix("position_seconds=")?
            .parse()
            .ok()?;
        if lines.next().is_some() {
            return None;
        }
        Some(Self {
            title_id,
            position_seconds,
        })
    }
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if self.title_id.contains(['\n', '\r']) {
            return Err(io::Error::other("Ungültige Titel-ID"));
        }
        let parent = path
            .parent()
            .ok_or_else(|| io::Error::other("Statuspfad ohne Verzeichnis"))?;
        fs::create_dir_all(parent)?;
        let temporary = path.with_extension("next");
        fs::write(
            &temporary,
            format!(
                "format=1\ntitle_id={}\nposition_seconds={}\n",
                self.title_id, self.position_seconds
            ),
        )?;
        fs::rename(temporary, path)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checkpoint_roundtrip_and_replacement_are_complete() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "jellybox-checkpoint-{}-{nonce}",
            std::process::id()
        ));
        let path = dir.join("playback.state");
        let mut state = Checkpoint {
            title_id: "tiefblau".into(),
            position_seconds: 5,
        };
        state.save(&path).unwrap();
        assert_eq!(
            Checkpoint::load(&path),
            Some(Checkpoint {
                title_id: "tiefblau".into(),
                position_seconds: 5
            })
        );
        state.position_seconds = 12;
        state.save(&path).unwrap();
        assert_eq!(Checkpoint::load(&path), Some(state));
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn invalid_or_missing_checkpoints_are_not_used() {
        assert!(Checkpoint::load(Path::new("/jellybox-no-checkpoint")).is_none());
        assert!(Checkpoint {
            title_id: "bad\nname".into(),
            position_seconds: 0
        }
        .save(Path::new("unused"))
        .is_err());
    }
}
