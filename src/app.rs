use crate::{
    catalog::{Server, Title},
    input::Action,
    playback::Playback,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Servers,
    Titles,
    Details,
    Playback,
}

#[derive(Debug)]
pub struct App {
    servers: Vec<Server>,
    server_index: usize,
    title_indices: Vec<usize>,
    screen: Screen,
    controls_visible: bool,
    playback: Playback,
}

impl App {
    pub fn new(servers: Vec<Server>) -> Self {
        Self {
            title_indices: vec![0; servers.len()],
            servers,
            server_index: 0,
            screen: Screen::Servers,
            controls_visible: false,
            playback: Playback::default(),
        }
    }
    pub fn screen(&self) -> Screen {
        self.screen
    }
    pub fn servers(&self) -> &[Server] {
        &self.servers
    }
    pub fn server_index(&self) -> usize {
        self.server_index
    }
    pub fn title_index(&self) -> usize {
        self.title_indices
            .get(self.server_index)
            .copied()
            .unwrap_or(0)
    }
    pub fn server(&self) -> Option<&Server> {
        self.servers.get(self.server_index)
    }
    pub fn title(&self) -> Option<&Title> {
        self.server()?.titles.get(self.title_index())
    }
    pub fn playback(&self) -> &Playback {
        &self.playback
    }
    pub fn controls_visible(&self) -> bool {
        self.controls_visible
    }

    pub fn dispatch(&mut self, action: Action) {
        match action {
            Action::Up | Action::Down => self.move_focus(action == Action::Down),
            Action::Left
            | Action::Right
            | Action::Rewind
            | Action::FastForward
            | Action::PreviousChapter
            | Action::NextChapter => {}
            Action::Select => match self.screen {
                Screen::Servers if self.server().is_some() => self.screen = Screen::Titles,
                Screen::Titles if self.title().is_some() => self.screen = Screen::Details,
                Screen::Details => self.start_selected(),
                Screen::Playback if !self.controls_visible => self.controls_visible = true,
                Screen::Playback => self.playback.play_pause(),
                _ => {}
            },
            Action::Back => match self.screen {
                Screen::Servers => {}
                Screen::Titles => self.screen = Screen::Servers,
                Screen::Details => self.screen = Screen::Titles,
                Screen::Playback if self.controls_visible => self.controls_visible = false,
                Screen::Playback => self.stop_playback(),
            },
            Action::PlayPause => match self.screen {
                Screen::Playback => {
                    self.playback.play_pause();
                    self.controls_visible = true;
                }
                Screen::Titles | Screen::Details => self.start_selected(),
                Screen::Servers => {}
            },
        }
    }

    fn move_focus(&mut self, forward: bool) {
        let (index, len) = match self.screen {
            Screen::Servers => (&mut self.server_index, self.servers.len()),
            Screen::Titles => {
                let Some(server) = self.servers.get(self.server_index) else {
                    return;
                };
                (
                    &mut self.title_indices[self.server_index],
                    server.titles.len(),
                )
            }
            Screen::Playback => {
                self.controls_visible = true;
                return;
            }
            Screen::Details => return,
        };
        *index = if forward {
            index.saturating_add(1).min(len.saturating_sub(1))
        } else {
            index.saturating_sub(1)
        };
    }

    fn start_selected(&mut self) {
        if let Some(title) = self.title() {
            let media_id = title.id.clone();
            self.playback.start(&media_id);
            self.screen = Screen::Playback;
            self.controls_visible = false;
        }
    }

    pub fn stop_playback(&mut self) {
        if self.screen == Screen::Playback {
            self.playback.stop();
            self.screen = Screen::Details;
            self.controls_visible = false;
        }
    }

    pub fn media_ended(&mut self) {
        if self.screen == Screen::Playback {
            self.playback.media_ended();
            self.screen = Screen::Details;
            self.controls_visible = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        catalog::demo_servers,
        playback::{Event, State},
    };

    #[test]
    fn empty_server_list_is_safe_for_every_action() {
        let mut app = App::new(vec![]);
        for action in [
            Action::Up,
            Action::Down,
            Action::Left,
            Action::Right,
            Action::Select,
            Action::Back,
            Action::PlayPause,
        ] {
            app.dispatch(action);
        }
        assert_eq!(app.screen(), Screen::Servers);
        assert_eq!(app.server(), None);
        assert_eq!(app.title(), None);
        assert_eq!(app.playback().last_event(), None);
    }

    #[test]
    fn server_bounds_do_not_wrap_and_back_does_not_exit() {
        let mut app = App::new(demo_servers());
        app.dispatch(Action::Up);
        app.dispatch(Action::Back);
        assert_eq!(app.server_index(), 0);
        for _ in 0..5 {
            app.dispatch(Action::Down);
        }
        assert_eq!(app.server_index(), 1);
        app.dispatch(Action::Select);
        assert_eq!(app.screen(), Screen::Titles);
        app.dispatch(Action::Back);
        assert_eq!(app.server_index(), 1);
    }

    #[test]
    fn empty_title_list_has_a_working_back_path() {
        let mut app = App::new(demo_servers());
        app.dispatch(Action::Down);
        app.dispatch(Action::Select);
        for action in [Action::Up, Action::Down, Action::Select, Action::PlayPause] {
            app.dispatch(action);
        }
        assert_eq!(app.screen(), Screen::Titles);
        assert_eq!(app.title(), None);
        app.dispatch(Action::Back);
        assert_eq!(app.screen(), Screen::Servers);
    }

    #[test]
    fn title_bounds_selection_and_back_restore_focus() {
        let mut app = App::new(demo_servers());
        app.dispatch(Action::Select);
        app.dispatch(Action::Up);
        assert_eq!(app.title_index(), 0);
        for _ in 0..5 {
            app.dispatch(Action::Down);
        }
        assert_eq!(app.title_index(), 2);
        app.dispatch(Action::Up);
        app.dispatch(Action::Select);
        assert_eq!(app.title().unwrap().id, "tiefblau");
        assert_eq!(app.screen(), Screen::Details);
        app.dispatch(Action::Back);
        assert_eq!(app.title_index(), 1);
        app.dispatch(Action::Back);
        app.dispatch(Action::Down);
        app.dispatch(Action::Select);
        app.dispatch(Action::Back);
        app.dispatch(Action::Up);
        app.dispatch(Action::Select);
        assert_eq!(app.title_index(), 1);
    }

    #[test]
    fn play_pause_and_back_close_controls_before_stopping() {
        let mut app = App::new(demo_servers());
        app.dispatch(Action::Select);
        app.dispatch(Action::Select);
        app.dispatch(Action::Select);
        assert_eq!(app.playback().state(), State::Playing);
        app.dispatch(Action::PlayPause);
        assert_eq!(app.playback().state(), State::Paused);
        app.dispatch(Action::Back);
        assert_eq!(app.screen(), Screen::Playback);
        assert!(!app.controls_visible());
        app.dispatch(Action::Back);
        assert_eq!(app.screen(), Screen::Details);
        assert_eq!(app.playback().last_event(), Some(Event::Stopped));
    }

    #[test]
    fn select_shows_controls_before_toggling_pause() {
        let mut app = App::new(demo_servers());
        app.dispatch(Action::Select);
        app.dispatch(Action::PlayPause);
        app.dispatch(Action::Select);
        assert!(app.controls_visible());
        assert_eq!(app.playback().state(), State::Playing);
        app.dispatch(Action::Select);
        assert_eq!(app.playback().state(), State::Paused);
    }

    #[test]
    fn stop_and_end_have_separate_events_and_preserve_selection() {
        let mut app = App::new(demo_servers());
        app.dispatch(Action::Select);
        app.dispatch(Action::Down);
        app.dispatch(Action::PlayPause);
        app.stop_playback();
        assert_eq!(app.playback().last_event(), Some(Event::Stopped));
        app.dispatch(Action::PlayPause);
        app.media_ended();
        assert_eq!(app.screen(), Screen::Details);
        assert_eq!(app.playback().last_event(), Some(Event::Ended));
        app.dispatch(Action::Back);
        assert_eq!(app.title_index(), 1);
    }
}
