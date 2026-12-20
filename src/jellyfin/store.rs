use super::{Error, Session};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Clone)]
pub struct Store {
    path: PathBuf,
}
impl Store {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
    fn parent(&self) -> Result<&Path, Error> {
        let parent = self
            .path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .ok_or(Error::Storage)?;
        let mut builder = fs::DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        builder.mode(0o700);
        builder.create(parent).map_err(|_| Error::Storage)?;
        #[cfg(unix)]
        if fs::metadata(parent)
            .map_err(|_| Error::Storage)?
            .permissions()
            .mode()
            & 0o077
            != 0
        {
            return Err(Error::Storage);
        }
        Ok(parent)
    }
    pub fn load(&self) -> Result<Option<Session>, Error> {
        let meta = match fs::symlink_metadata(&self.path) {
            Ok(meta) => meta,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(Error::Storage),
        };
        if !meta.is_file() || meta.file_type().is_symlink() || meta.len() > 65536 {
            return Err(Error::Storage);
        }
        #[cfg(unix)]
        if meta.permissions().mode() & 0o077 != 0 {
            return Err(Error::Storage);
        }
        let session: Session =
            serde_json::from_slice(&fs::read(&self.path).map_err(|_| Error::Storage)?)
                .map_err(|_| Error::Storage)?;
        if !session.valid() {
            return Err(Error::Storage);
        }
        Ok(Some(session))
    }
    pub fn save(&self, session: &Session) -> Result<(), Error> {
        if !session.valid() {
            return Err(Error::Storage);
        }
        let parent = self.parent()?;
        if fs::symlink_metadata(&self.path)
            .is_ok_and(|m| !m.is_file() || m.file_type().is_symlink())
        {
            return Err(Error::Storage);
        }
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| Error::Storage)?
            .as_nanos();
        let temporary = parent.join(format!(
            ".jellyfin-session-{}-{nonce}.next",
            std::process::id()
        ));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        options.mode(0o600);
        let mut file = options.open(&temporary).map_err(|_| Error::Storage)?;
        let result = (|| {
            file.write_all(&serde_json::to_vec(session).map_err(|_| Error::Storage)?)
                .map_err(|_| Error::Storage)?;
            file.sync_all().map_err(|_| Error::Storage)?;
            fs::rename(&temporary, &self.path).map_err(|_| Error::Storage)?;
            std::fs::File::open(parent)
                .and_then(|file| file.sync_all())
                .map_err(|_| Error::Storage)
        })();
        if result.is_err() {
            let _ = fs::remove_file(temporary);
        }
        result
    }
    pub fn forget(&self) -> Result<(), Error> {
        match fs::remove_file(&self.path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(Error::Storage),
        }
    }
    pub fn device_id(&self) -> Result<String, Error> {
        let path = self.parent()?.join("jellyfin-device-id");
        if path.exists() {
            if fs::symlink_metadata(&path)
                .map_err(|_| Error::Storage)?
                .file_type()
                .is_symlink()
            {
                return Err(Error::Storage);
            }
            let id = fs::read_to_string(path).map_err(|_| Error::Storage)?;
            super::auth_value(id.trim()).map_err(|_| Error::Storage)?;
            return Ok(id.trim().into());
        }
        let id = fs::read_to_string("/proc/sys/kernel/random/uuid").map_err(|_| Error::Storage)?;
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        options.mode(0o600);
        let mut file = options.open(path).map_err(|_| Error::Storage)?;
        file.write_all(id.as_bytes()).map_err(|_| Error::Storage)?;
        file.sync_all().map_err(|_| Error::Storage)?;
        Ok(id.trim().into())
    }
}
