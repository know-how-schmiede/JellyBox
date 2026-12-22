//! One active server, independent of login credentials and image defaults.
use crate::jellyfin::{self, Error};
use serde::{Deserialize, Serialize};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::{fs, io::Write, path::Path};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub schema: u8,
    pub address: Option<String>,
}
pub fn address(input: &str) -> Result<String, Error> {
    let input = input.trim();
    if input.is_empty() || input.len() > 256 {
        return Err(Error::Address);
    }
    let implicit = !input.contains("://");
    let candidate = if implicit {
        format!("http://{input}")
    } else {
        input.into()
    };
    let mut url = jellyfin::address(&candidate)?;
    if implicit && url.port().is_none() {
        url.set_port(Some(8096)).map_err(|_| Error::Address)?;
    }
    Ok(url.to_string().trim_end_matches('/').into())
}
pub fn load(path: &Path) -> Result<Option<Settings>, Error> {
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(Error::Storage),
    };
    if !meta.is_file() || meta.file_type().is_symlink() || meta.len() > 4096 {
        return Err(Error::Storage);
    }
    let value: Settings = serde_json::from_slice(&fs::read(path).map_err(|_| Error::Storage)?)
        .map_err(|_| Error::Storage)?;
    if value.schema != 1
        || value
            .address
            .as_ref()
            .is_some_and(|v| address(v).as_ref() != Ok(v))
    {
        return Err(Error::Storage);
    }
    Ok(Some(value))
}
pub fn save(path: &Path, address: Option<String>) -> Result<(), Error> {
    if address
        .as_ref()
        .is_some_and(|v| self::address(v).as_ref() != Ok(v))
    {
        return Err(Error::Address);
    }
    if fs::symlink_metadata(path).is_ok_and(|m| !m.is_file() || m.file_type().is_symlink()) {
        return Err(Error::Storage);
    }
    let parent = path.parent().ok_or(Error::Storage)?;
    let mut directory = fs::DirBuilder::new();
    directory.recursive(true);
    #[cfg(unix)]
    directory.mode(0o700);
    directory.create(parent).map_err(|_| Error::Storage)?;
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| Error::Storage)?
        .as_nanos();
    let temp = parent.join(format!(".server-{}-{nonce}.next", std::process::id()));
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    options.mode(0o600);
    let result = (|| {
        let mut file = options.open(&temp).map_err(|_| Error::Storage)?;
        file.write_all(
            &serde_json::to_vec(&Settings { schema: 1, address }).map_err(|_| Error::Storage)?,
        )
        .map_err(|_| Error::Storage)?;
        file.sync_all().map_err(|_| Error::Storage)?;
        fs::rename(&temp, path).map_err(|_| Error::Storage)
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn addresses_and_explicit_removal_survive_restart() {
        assert_eq!(address("192.0.2.1").unwrap(), "http://192.0.2.1:8096");
        assert_eq!(
            address("https://example.test/media/").unwrap(),
            "https://example.test/media"
        );
        assert_eq!(
            address("[2001:db8::1]:8096").unwrap(),
            "http://[2001:db8::1]:8096"
        );
        for value in [
            "",
            "ftp://example.test",
            "http://user:pass@example.test",
            "http://example.test/?secret=a",
            "host with spaces",
        ] {
            assert!(address(value).is_err());
        }
        let dir = std::env::temp_dir().join(format!("jellybox-server-{}", std::process::id()));
        let path = dir.join("server.json");
        save(&path, Some(address("example.test").unwrap())).unwrap();
        assert_eq!(
            load(&path).unwrap().unwrap().address,
            Some("http://example.test:8096".into())
        );
        save(&path, None).unwrap();
        assert_eq!(load(&path).unwrap().unwrap().address, None);
        fs::write(&path, b"invalid").unwrap();
        assert!(load(&path).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
