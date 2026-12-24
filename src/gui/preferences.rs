//! Validated display preferences, independent of server credentials and releases.
use serde::{Deserialize, Serialize};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

pub use crate::jellyfin::PAGE_SIZES;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum View {
    List,
    Poster,
    #[default]
    Cards,
}
impl View {
    pub fn label(self) -> &'static str {
        match self {
            Self::List => "Liste",
            Self::Poster => "Poster",
            Self::Cards => "Posterkarten",
        }
    }
    pub fn index(self) -> i32 {
        match self {
            Self::List => 0,
            Self::Poster => 1,
            Self::Cards => 2,
        }
    }
    fn step(self, delta: i32) -> Self {
        [Self::List, Self::Poster, Self::Cards][(self.index() + delta).clamp(0, 2) as usize]
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Display {
    pub view: View,
    pub columns: usize,
    pub page_size: usize,
}
impl Display {
    pub fn valid(self) -> bool {
        (2..=10).contains(&self.columns) && PAGE_SIZES.contains(&self.page_size)
    }
    pub fn adjust(&mut self, field: usize, delta: i32) {
        let mut p = Preferences {
            view: self.view,
            columns: self.columns,
            page_size: self.page_size,
            ..Default::default()
        };
        p.adjust(field, delta);
        *self = p.display();
    }
    pub fn cycle(&mut self, field: usize) {
        let mut p = Preferences {
            view: self.view,
            columns: self.columns,
            page_size: self.page_size,
            ..Default::default()
        };
        p.cycle(field);
        *self = p.display();
    }
    pub fn grid(self) -> (usize, usize) {
        Preferences {
            view: self.view,
            columns: self.columns,
            page_size: self.page_size,
            ..Default::default()
        }
        .grid()
    }
}
pub const SCOPES: [&str; 3] = ["Filme", "Sammlungen", "Serien"];
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preferences {
    pub schema: u8,
    pub view: View,
    pub columns: usize,
    pub page_size: usize,
    #[serde(default = "home_defaults", deserialize_with = "read_home_counts")]
    pub home_counts: [usize; 4],
    #[serde(default)]
    pub scopes: Option<[Display; 3]>,
}
fn home_defaults() -> [usize; 4] {
    [8; 4]
}
fn read_home_counts<'de, D>(de: D) -> Result<[usize; 4], D::Error>
where
    D: serde::Deserializer<'de>,
{
    let values = Vec::<usize>::deserialize(de)?;
    match values.as_slice() {
        [a, b, c] => Ok([*a, *b, *c, 8]),
        [a, b, c, d] => Ok([*a, *b, *c, *d]),
        _ => Err(serde::de::Error::custom(
            "Expected three legacy or four home counts",
        )),
    }
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            schema: 1,
            view: View::Cards,
            columns: 4,
            page_size: 25,
            home_counts: home_defaults(),
            scopes: None,
        }
    }
}
impl Preferences {
    pub fn display(self) -> Display {
        Display {
            view: self.view,
            columns: self.columns,
            page_size: self.page_size,
        }
    }
    pub fn scoped(self, index: usize) -> Display {
        self.scopes.map_or(self.display(), |s| s[index.min(2)])
    }
    pub fn migrate_scopes(&mut self) {
        if self.scopes.is_none() {
            self.scopes = Some([self.display(); 3]);
        }
    }

    pub fn valid(self) -> bool {
        self.scopes.is_none_or(|s| s.iter().all(|d| d.valid()))
            && self.schema == 1
            && (2..=10).contains(&self.columns)
            && PAGE_SIZES.contains(&self.page_size)
            && self.home_counts.iter().all(|n| (1..=20).contains(n))
    }
    pub fn adjust(&mut self, field: usize, delta: i32) {
        match field {
            0 => self.view = self.view.step(delta),
            1 => self.columns = (self.columns as i32 + delta).clamp(2, 10) as usize,
            2 => {
                let index = PAGE_SIZES
                    .iter()
                    .position(|v| *v == self.page_size)
                    .unwrap_or(0) as i32;
                self.page_size = PAGE_SIZES[(index + delta).clamp(0, 3) as usize];
            }
            _ => {}
        }
    }
    pub fn cycle(&mut self, field: usize) {
        if field == 0 && self.view == View::Cards {
            self.view = View::List;
        } else if field == 1 && self.columns == 10 {
            self.columns = 2;
        } else if field == 2 && self.page_size == 200 {
            self.page_size = 25;
        } else {
            self.adjust(field, 1);
        }
    }
    pub fn grid(self) -> (usize, usize) {
        if self.view == View::List {
            return (1, 7);
        }
        let width = (1824.0 - 16.0 * (self.columns - 1) as f64) / self.columns as f64;
        let height = if self.view == View::Poster {
            (width * 1.5).min(488.0) + 48.0
        } else {
            width * 9.0 / 16.0
        };
        (
            self.columns,
            ((552.0 / (height + 16.0)).floor() as usize).clamp(1, 6),
        )
    }
}
pub fn state_path(anchor: Option<&Path>) -> PathBuf {
    if let Some(parent) = anchor
        .and_then(Path::parent)
        .filter(|p| !p.as_os_str().is_empty())
    {
        return parent.join("ui-settings.json");
    }
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/state")
        })
        .join("jellybox/ui-settings.json")
}
pub fn load(path: &Path) -> Result<Preferences, &'static str> {
    let meta = match fs::symlink_metadata(path) {
        Ok(v) => v,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Preferences::default()),
        Err(_) => return Err("Anzeigeeinstellungen konnten nicht gelesen werden."),
    };
    if !meta.is_file() || meta.file_type().is_symlink() || meta.len() > 4096 {
        return Err("Ungültige Anzeigeeinstellungen. Standardansicht wird verwendet.");
    }
    let mut value: Preferences = serde_json::from_slice(
        &fs::read(path).map_err(|_| "Anzeigeeinstellungen konnten nicht gelesen werden.")?,
    )
    .map_err(|_| "Ungültige Anzeigeeinstellungen. Standardansicht wird verwendet.")?;
    if !value.valid() {
        return Err("Ungültige Anzeigeeinstellungen. Standardansicht wird verwendet.");
    }
    value.migrate_scopes();
    Ok(value)
}
pub fn save(path: &Path, value: Preferences) -> Result<(), &'static str> {
    let error="Anzeigeeinstellungen konnten nicht gespeichert werden. Bitte erneut versuchen oder verwerfen.";
    if !value.valid() {
        return Err(error);
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or(error)?;
    if fs::symlink_metadata(path).is_ok_and(|m| !m.is_file() || m.file_type().is_symlink()) {
        return Err(error);
    }
    let mut directory = fs::DirBuilder::new();
    directory.recursive(true);
    #[cfg(unix)]
    directory.mode(0o700);
    directory.create(parent).map_err(|_| error)?;
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| error)?
        .as_nanos();
    let temporary = parent.join(format!(".ui-settings-{}-{nonce}.next", std::process::id()));
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    options.mode(0o600);
    let result = (|| {
        let mut file = options.open(&temporary).map_err(|_| error)?;
        file.write_all(&serde_json::to_vec(&value).map_err(|_| error)?)
            .map_err(|_| error)?;
        file.sync_all().map_err(|_| error)?;
        fs::rename(&temporary, path).map_err(|_| error)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_preferences_keep_display_choices_and_home_counts_are_bounded() {
        let legacy: Preferences =
            serde_json::from_str(r#"{"schema":1,"view":"poster","columns":6,"page_size":100}"#)
                .unwrap();
        assert_eq!(legacy.home_counts, [8; 4]);
        assert_eq!(
            (legacy.view, legacy.columns, legacy.page_size),
            (View::Poster, 6, 100)
        );
        for invalid in [0, 21, usize::MAX] {
            assert!(!Preferences {
                home_counts: [8, invalid, 8, 8],
                ..legacy
            }
            .valid());
        }
        let changed = Preferences {
            home_counts: [1, 20, 7, 8],
            ..legacy
        };
        assert_eq!(
            serde_json::from_slice::<Preferences>(&serde_json::to_vec(&changed).unwrap()).unwrap(),
            changed
        );
    }
    #[test]
    fn three_row_settings_migrate_without_changing_existing_counts() {
        let value: Preferences = serde_json::from_str(
            r#"{"schema":1,"view":"cards","columns":5,"page_size":50,"home_counts":[2,9,17]}"#,
        )
        .unwrap();
        assert_eq!(value.home_counts, [2, 9, 17, 8]);
        assert_eq!((value.columns, value.page_size), (5, 50));
        assert!(value.valid());
        assert!(serde_json::from_str::<Preferences>(
            r#"{"schema":1,"view":"cards","columns":5,"page_size":50,"home_counts":[2,9]}"#
        )
        .is_err());
    }
    #[test]
    fn persistence_validation_and_failed_save_preserve_last_good_choice() {
        let dir = std::env::temp_dir().join(format!("jellybox-prefs-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ui.json");
        let mut choice = Preferences {
            view: View::Poster,
            columns: 8,
            page_size: 200,
            home_counts: [1, 20, 7, 8],
            ..Default::default()
        };
        choice.migrate_scopes();
        save(&path, choice).unwrap();
        assert_eq!(load(&path).unwrap(), choice);
        assert!(save(
            &path,
            Preferences {
                page_size: 201,
                ..choice
            }
        )
        .is_err());
        assert_eq!(load(&path).unwrap(), choice);
        fs::write(&path, b"{broken}").unwrap();
        assert!(load(&path).is_err());
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn legacy_scope_migration_and_nested_validation_keep_existing_choices() {
        let mut p: Preferences = serde_json::from_str(
            r#"{"schema":1,"view":"poster","columns":7,"page_size":100,"home_counts":[2,9,17]}"#,
        )
        .unwrap();
        p.migrate_scopes();
        let expected = Display {
            view: View::Poster,
            columns: 7,
            page_size: 100,
        };
        assert_eq!(p.scopes, Some([expected; 3]));
        assert_eq!(p.home_counts, [2, 9, 17, 8]);
        p.scopes.as_mut().unwrap()[1].columns = 0;
        assert!(!p.valid());
    }
    #[test]
    fn all_grid_settings_are_bounded_and_direction_changes_clamp() {
        for view in [View::List, View::Poster, View::Cards] {
            for columns in 2..=10 {
                let prefs = Preferences {
                    view,
                    columns,
                    ..Default::default()
                };
                let (cols, rows) = prefs.grid();
                assert!((1..=6).contains(&rows) || view == View::List);
                assert!(cols * rows <= 60);
            }
        }
        let mut prefs = Preferences::default();
        for _ in 0..30 {
            prefs.adjust(1, -1);
            prefs.adjust(2, 1);
        }
        assert_eq!((prefs.columns, prefs.page_size), (2, 200));
    }
}
