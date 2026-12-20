//! Input and timeout policy for the real player's overlay, independent of KMS/GStreamer.
use crate::input::Action;

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    TogglePause,
    Stop,
    Seek(i64),
}

pub struct Controls {
    pub visible: bool,
    pub stop_focused: bool,
    paused: bool,
    last_input_ms: u64,
}
impl Controls {
    pub fn new(now_ms: u64) -> Self {
        Self {
            visible: true,
            stop_focused: false,
            paused: false,
            last_input_ms: now_ms,
        }
    }
    pub fn set_paused(&mut self, paused: bool, now_ms: u64) {
        self.paused = paused;
        self.visible = true;
        self.last_input_ms = now_ms;
    }
    pub fn tick(&mut self, now_ms: u64) {
        if !self.paused && now_ms.saturating_sub(self.last_input_ms) >= 4000 {
            self.visible = false;
        }
    }
    pub fn action(&mut self, action: Action, now_ms: u64) -> Option<Command> {
        self.last_input_ms = now_ms;
        match action {
            Action::Back if self.visible => {
                self.visible = false;
                None
            }
            Action::Back => Some(Command::Stop),
            Action::PlayPause => {
                self.visible = true;
                Some(Command::TogglePause)
            }
            Action::Select if !self.visible => {
                self.visible = true;
                self.stop_focused = false;
                None
            }
            Action::Select => Some(if self.stop_focused {
                Command::Stop
            } else {
                Command::TogglePause
            }),
            Action::Left | Action::Right if !self.visible => {
                self.visible = true;
                Some(Command::Seek(if action == Action::Left { -10 } else { 30 }))
            }
            Action::Left => {
                self.stop_focused = false;
                None
            }
            Action::Right => {
                self.stop_focused = true;
                None
            }
            Action::Up | Action::Down => {
                self.visible = true;
                None
            }
        }
    }
}

pub fn seek_target(position_seconds: u64, duration_seconds: u64, delta: i64) -> u64 {
    let target = if delta < 0 {
        position_seconds.saturating_sub(delta.unsigned_abs())
    } else {
        position_seconds.saturating_add(delta as u64)
    };
    target.min(duration_seconds.saturating_sub(1))
}
pub fn time_label(seconds: u64) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn select_reveals_before_it_activates_and_back_closes_before_stop() {
        let mut c = Controls::new(0);
        c.tick(4000);
        assert!(!c.visible);
        assert_eq!(c.action(Action::Select, 4100), None);
        assert_eq!(c.action(Action::Select, 4200), Some(Command::TogglePause));
        assert_eq!(c.action(Action::Back, 4300), None);
        assert_eq!(c.action(Action::Back, 4400), Some(Command::Stop));
    }
    #[test]
    fn stop_is_reachable_by_arrows_and_ok() {
        let mut c = Controls::new(0);
        c.action(Action::Right, 1);
        assert_eq!(c.action(Action::Select, 2), Some(Command::Stop));
    }
    #[test]
    fn paused_overlay_stays_until_explicit_back() {
        let mut c = Controls::new(0);
        c.set_paused(true, 10);
        c.tick(10000);
        assert!(c.visible);
        c.action(Action::Back, 11000);
        assert!(!c.visible);
        c.action(Action::PlayPause, 12000);
        c.set_paused(false, 12000);
        c.tick(15999);
        assert!(c.visible);
        c.tick(16000);
        assert!(!c.visible);
    }
    #[test]
    fn hidden_arrows_seek_but_visible_arrows_choose_buttons() {
        let mut c = Controls::new(0);
        c.tick(4000);
        assert_eq!(c.action(Action::Left, 5000), Some(Command::Seek(-10)));
        assert_eq!(c.action(Action::Right, 5100), None);
    }
    #[test]
    fn seeks_clamp_without_wrapping_and_time_is_readable() {
        assert_eq!(seek_target(2, 15, -10), 0);
        assert_eq!(seek_target(2, 15, 30), 14);
        assert_eq!(seek_target(2, 0, 30), 0);
        assert_eq!(time_label(65), "01:05");
    }
}
