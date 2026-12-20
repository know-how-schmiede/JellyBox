//! Local TV-test files. Private paths are supplied at runtime, never compiled into the app.
use crate::catalog::{demo_servers, Title};
use std::path::{Path, PathBuf};

pub struct TestMedia {
    paths: Vec<PathBuf>,
}
impl TestMedia {
    pub fn new(paths: Vec<PathBuf>) -> Result<Self, String> {
        if !(1..=3).contains(&paths.len()) {
            return Err("Ein bis drei --test-video-Dateien angeben".into());
        }
        Ok(Self { paths })
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.paths.iter().any(|path| !path.is_file()) {
            return Err("Die lokale Testdatei fehlt oder ist keine Datei".into());
        }
        Ok(())
    }
    pub fn file_count(&self) -> usize {
        self.paths.len()
    }
    pub fn titles(&self) -> Vec<Title> {
        if self.paths.len() == 1 {
            return demo_servers().remove(0).titles;
        }
        (1..=self.paths.len())
            .map(|n| Title {
                id: format!("tv-test-{n}"),
                name: format!("Testvideo {n}"),
                year: 0,
                minutes: 0,
            })
            .collect()
    }
    pub fn path(&self, index: usize) -> Option<&Path> {
        if self.paths.len() == 1 {
            if index >= demo_servers()[0].titles.len() {
                return None;
            }
            Some(self.paths[0].as_path())
        } else {
            self.paths.get(index).map(PathBuf::as_path)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        gui_model::{MenuCommand, MenuState},
        input::Action,
    };
    #[test]
    fn selecting_other_titles_really_selects_other_files() {
        let media = TestMedia::new(
            ["reference.mp4", "second.mp4", "third.mp4"]
                .map(PathBuf::from)
                .to_vec(),
        )
        .unwrap();
        let mut menu = MenuState::with_exit(media.titles(), 0, false);
        menu.action(Action::Down);
        assert_eq!(menu.action(Action::Select), Some(MenuCommand::Play(1)));
        assert_eq!(media.path(menu.selected()), Some(Path::new("second.mp4")));
        assert_eq!(menu.selected_title_id(), Some("tv-test-2"));
        menu.action(Action::Down);
        assert_eq!(media.path(menu.selected()), Some(Path::new("third.mp4")));
        assert_eq!(media.path(3), None);
    }
    #[test]
    fn one_file_retains_the_original_demo_contract() {
        let media = TestMedia::new(vec!["reference.mp4".into()]).unwrap();
        assert_eq!(media.titles()[1].name, "Tiefblau");
        for n in 0..3 {
            assert_eq!(media.path(n), Some(Path::new("reference.mp4")));
        }
        assert_eq!(media.path(3), None);
    }
    #[test]
    fn empty_excess_or_absent_files_are_rejected() {
        assert!(TestMedia::new(vec![]).is_err());
        assert!(TestMedia::new(vec!["a".into(); 4]).is_err());
        assert!(TestMedia::new(vec!["/jellybox-missing-tv-file.mp4".into()])
            .unwrap()
            .validate()
            .is_err());
    }
}
