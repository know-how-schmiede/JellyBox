#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Stopped,
    Playing,
    Paused,
    Ended,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Started,
    Paused,
    Resumed,
    Stopped,
    Ended,
}

#[derive(Debug, Default)]
pub struct Playback {
    state: State,
    media_id: Option<String>,
    last_event: Option<Event>,
}

impl Playback {
    pub fn state(&self) -> State {
        self.state
    }
    pub fn media_id(&self) -> Option<&str> {
        self.media_id.as_deref()
    }
    pub fn last_event(&self) -> Option<Event> {
        self.last_event
    }

    pub fn start(&mut self, media_id: &str) {
        self.media_id = Some(media_id.into());
        self.state = State::Playing;
        self.last_event = Some(Event::Started);
    }

    pub fn play_pause(&mut self) {
        match self.state {
            State::Playing => {
                self.state = State::Paused;
                self.last_event = Some(Event::Paused);
            }
            State::Paused => {
                self.state = State::Playing;
                self.last_event = Some(Event::Resumed);
            }
            State::Stopped | State::Ended => {}
        }
    }

    pub fn stop(&mut self) {
        self.finish(State::Stopped, Event::Stopped);
    }
    pub fn media_ended(&mut self) {
        self.finish(State::Ended, Event::Ended);
    }

    fn finish(&mut self, state: State, event: Event) {
        if matches!(self.state, State::Playing | State::Paused) {
            self.state = state;
            self.last_event = Some(event);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pause_and_resume_preserve_media() {
        let mut player = Playback::default();
        player.start("sample");
        player.play_pause();
        assert_eq!(player.state(), State::Paused);
        assert_eq!(player.last_event(), Some(Event::Paused));
        player.play_pause();
        assert_eq!(player.state(), State::Playing);
        assert_eq!(player.last_event(), Some(Event::Resumed));
        assert_eq!(player.media_id(), Some("sample"));
    }

    #[test]
    fn manual_stop_and_regular_end_remain_distinct() {
        let mut player = Playback::default();
        player.start("sample");
        player.stop();
        assert_eq!(player.state(), State::Stopped);
        assert_eq!(player.last_event(), Some(Event::Stopped));
        player.start("sample");
        player.media_ended();
        assert_eq!(player.state(), State::Ended);
        assert_eq!(player.last_event(), Some(Event::Ended));
        player.stop();
        assert_eq!(player.last_event(), Some(Event::Ended));
    }

    #[test]
    fn idle_commands_do_not_invent_playback_or_events() {
        let mut player = Playback::default();
        player.play_pause();
        player.stop();
        player.media_ended();
        assert_eq!(player.state(), State::Stopped);
        assert_eq!(player.last_event(), None);
        assert_eq!(player.media_id(), None);
    }
}
