//! Input and timeout policy for the real player's overlay, independent of KMS/GStreamer.
use crate::input::Action;

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    TogglePause,
    Stop,
    Seek(i64),
    Chapter(bool),
}

pub struct Controls {
    pub visible: bool,
    pub focused: usize,
    pub has_chapters: bool,
    paused: bool,
    last_input_ms: u64,
}
impl Controls {
    pub fn new(now_ms: u64) -> Self {
        Self {
            visible: true,
            focused: 0,
            has_chapters: false,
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
    pub fn touch(&mut self, now_ms: u64) {
        self.last_input_ms = now_ms;
    }
    pub fn action(&mut self, action: Action, now_ms: u64) -> Option<Command> {
        self.touch(now_ms);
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
                self.focused = 0;
                None
            }
            Action::Select => Some(match self.focused {
                1 => Command::Stop,
                2 => Command::Seek(-10),
                3 => Command::Seek(30),
                4 => Command::Chapter(false),
                5 => Command::Chapter(true),
                _ => Command::TogglePause,
            }),
            Action::Left | Action::Right if !self.visible => {
                self.visible = true;
                Some(Command::Seek(if action == Action::Left { -10 } else { 30 }))
            }
            Action::Left => {
                self.focused = self.focused.saturating_sub(1);
                None
            }
            Action::Right => {
                self.focused = (self.focused + 1).min(if self.has_chapters { 5 } else { 3 });
                None
            }
            Action::Up | Action::Down => {
                self.visible = true;
                None
            }
            Action::Rewind | Action::FastForward => {
                self.visible = true;
                Some(Command::Seek(if action == Action::Rewind {
                    -10
                } else {
                    30
                }))
            }
            Action::PreviousChapter | Action::NextChapter => {
                self.visible = true;
                self.has_chapters
                    .then_some(Command::Chapter(action == Action::NextChapter))
            }
        }
    }
}

/// A short preview groups repeated inputs into one actual decoder/server seek.
#[derive(Default)]
pub struct SeekPreview {
    pub target: Option<u64>,
    last_input_ms: u64,
    direction: i64,
    repeats: u32,
    ready: bool,
}
impl SeekPreview {
    pub fn step(&mut self, delta: i64, position: u64, duration: u64, now: u64) {
        if duration == 0 {
            return;
        }
        self.repeats = if self.target.is_some()
            && self.direction == delta.signum()
            && now.saturating_sub(self.last_input_ms) < 900
        {
            self.repeats.saturating_add(1)
        } else {
            0
        };
        self.direction = delta.signum();
        let multiplier = match self.repeats {
            0..=2 => 1,
            3..=5 => 2,
            6..=9 => 4,
            _ => 10,
        };
        self.target = Some(seek_target(
            self.target.unwrap_or(position),
            duration,
            delta.saturating_mul(multiplier),
        ));
        self.last_input_ms = now;
        self.ready = false;
    }
    pub fn chapter(&mut self, next: bool, chapters: &[u64], position: u64, now: u64) {
        let position = self.target.unwrap_or(position);
        let target = if next {
            chapters.iter().copied().find(|&v| v > position)
        } else {
            chapters.iter().copied().rev().find(|&v| v < position)
        };
        if let Some(target) = target {
            self.target = Some(target);
            self.last_input_ms = now;
            self.ready = false;
            self.repeats = 0;
            self.direction = 0;
        }
    }
    /// OK confirms, Back discards. Other actions still reach the controls.
    pub fn intercept(&mut self, action: Action) -> bool {
        if self.target.is_none() {
            return false;
        }
        match action {
            Action::Back => {
                self.target = None;
                true
            }
            Action::Select => {
                self.ready = true;
                true
            }
            _ => false,
        }
    }
    pub fn take_ready(&mut self, now: u64) -> Option<u64> {
        if self.ready || now.saturating_sub(self.last_input_ms) >= 900 {
            self.ready = false;
            self.target.take()
        } else {
            None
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
    #[test]
    fn preview_groups_repeats_accelerates_reverses_and_commits_once() {
        let mut s = SeekPreview::default();
        for i in 0..4 {
            s.step(30, 100, 1000, i * 100);
        }
        assert_eq!(s.target, Some(250));
        s.step(-10, 100, 1000, 400);
        assert_eq!(s.target, Some(240));
        assert_eq!(s.take_ready(1299), None);
        assert_eq!(s.take_ready(1300), Some(240));
        assert_eq!(s.take_ready(1400), None);
        s.step(-10, 4, 1000, 2000);
        assert_eq!(s.target, Some(0));
        assert!(s.intercept(Action::Back));
        assert_eq!(s.take_ready(4000), None);
        s.step(30, 980, 1000, 5000);
        assert_eq!(s.target, Some(999));
        assert!(s.intercept(Action::Select));
        assert_eq!(s.take_ready(5001), Some(999));
        s.step(30, 10, 0, 6000);
        assert_eq!(s.target, None);
        for i in 0..11 {
            s.step(30, 0, 100000, 7000 + i * 100);
        }
        assert_eq!(s.target, Some(1050));
        s.step(30, 0, 100000, 9000);
        assert_eq!(s.target, Some(1080));
    }
    #[test]
    fn chapters_use_preview_position_and_do_not_wrap() {
        let mut s = SeekPreview::default();
        s.chapter(true, &[0, 50, 100], 10, 0);
        s.chapter(true, &[0, 50, 100], 10, 100);
        s.chapter(true, &[0, 50, 100], 10, 200);
        assert_eq!(s.target, Some(100));
        s.chapter(false, &[0, 50, 100], 10, 300);
        assert_eq!(s.target, Some(50));
        s.intercept(Action::Back);
        s.chapter(false, &[], 10, 400);
        assert_eq!(s.target, None);
    }
    #[test]
    fn seeking_and_chapters_are_reachable_with_arrows_and_media_keys() {
        let mut c = Controls::new(0);
        for _ in 0..20 {
            c.action(Action::Right, 1);
        }
        assert_eq!(c.focused, 3);
        assert_eq!(c.action(Action::Select, 2), Some(Command::Seek(30)));
        c.has_chapters = true;
        c.action(Action::Right, 3);
        assert_eq!(c.action(Action::Select, 4), Some(Command::Chapter(false)));
        c.action(Action::Right, 5);
        assert_eq!(c.action(Action::Select, 6), Some(Command::Chapter(true)));
        assert_eq!(c.action(Action::Rewind, 7), Some(Command::Seek(-10)));
        assert_eq!(c.action(Action::FastForward, 8), Some(Command::Seek(30)));
        c.has_chapters = false;
        assert_eq!(c.action(Action::NextChapter, 9), None);
    }
}
