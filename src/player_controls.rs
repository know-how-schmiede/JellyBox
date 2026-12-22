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
            Action::Left | Action::Right | Action::Up | Action::Down if !self.visible => {
                self.visible = true;
                self.focused = match action {
                    Action::Left => 2,
                    Action::Right => 3,
                    Action::Up if self.has_chapters => 5,
                    Action::Down if self.has_chapters => 4,
                    _ => 0,
                };
                None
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
                if self.has_chapters {
                    self.focused = if action == Action::Up { 5 } else { 4 };
                    Some(Command::Chapter(action == Action::Up))
                } else {
                    None
                }
            }
            Action::Rewind | Action::FastForward => {
                self.visible = true;
                self.focused = if action == Action::Rewind { 2 } else { 3 };
                Some(Command::Seek(if action == Action::Rewind {
                    -10
                } else {
                    30
                }))
            }
            Action::PreviousChapter | Action::NextChapter => {
                self.visible = true;
                if self.has_chapters {
                    self.focused = if action == Action::PreviousChapter {
                        4
                    } else {
                        5
                    };
                }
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
    key: Option<Action>,
    down: bool,
    last_event_ms: u64,
    held_since_ms: u64,
    motion_ms: u64,
    direction: i64,
    duration: u64,
    release_at: Option<u64>,
}
impl SeekPreview {
    pub fn step(&mut self, delta: i64, position: u64, duration: u64, now: u64) {
        if duration == 0 {
            return;
        }
        self.direction = delta.signum();
        self.target = Some(seek_target(
            self.target.unwrap_or(position),
            duration,
            delta,
        ));
        self.duration = duration;
        self.motion_ms = now;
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
            self.motion_ms = now;
            self.direction = 0;
        }
    }
    pub fn hold(&mut self, key: Action, now: u64) {
        if self.target.is_some() {
            self.key = Some(key);
            self.down = true;
            self.held_since_ms = now;
            self.last_event_ms = now;
            self.motion_ms = now;
            self.release_at = None;
        }
    }
    pub fn heartbeat(&mut self, key: Action, now: u64) {
        if self.key == Some(key) && self.down {
            self.last_event_ms = now;
        }
    }
    pub fn release(&mut self, key: Action, now: u64) {
        if self.key == Some(key) && self.down {
            self.advance(now);
            self.down = false;
            // Merge short RC release gaps; never commit while the key is held.
            self.release_at = Some(now.saturating_add(120));
        }
    }
    pub fn cancel(&mut self) {
        *self = Self::default();
    }
    pub fn advance(&mut self, now: u64) {
        if !self.down {
            return;
        }
        if now.saturating_sub(self.last_event_ms) >= 15_000 {
            self.cancel();
            return;
        }
        let steps = now.saturating_sub(self.motion_ms) / 100;
        if steps == 0 || self.direction == 0 {
            return;
        }
        self.motion_ms = self.motion_ms.saturating_add(steps * 100);
        let multiplier = match now.saturating_sub(self.held_since_ms) {
            0..=1999 => 1,
            2000..=4999 => 2,
            5000..=9999 => 4,
            _ => 10,
        };
        let delta = if self.direction < 0 { -1 } else { 3 } * multiplier;
        if let Some(target) = self.target {
            self.target = Some(seek_target(
                target,
                self.duration,
                delta * steps.min(150) as i64,
            ));
        }
    }
    /// Back and horizontal navigation discard a preview; release commits it.
    pub fn intercept(&mut self, action: Action) -> bool {
        if self.target.is_none() {
            return false;
        }
        match action {
            Action::Back => {
                self.cancel();
                true
            }
            Action::Left | Action::Right => {
                // Choosing a different button must not commit an older preview later.
                self.cancel();
                false
            }
            _ => false,
        }
    }
    pub fn take_ready(&mut self, now: u64) -> Option<u64> {
        self.advance(now);
        if !self.down && self.release_at.is_some_and(|at| now >= at) {
            let target = self.target;
            self.cancel();
            target
        } else {
            None
        }
    }
}

/// Normalized chapter positions; unknown duration has no meaningful timeline.
pub fn chapter_markers(chapters: &[u64], duration: u64) -> Vec<f32> {
    if duration == 0 {
        return vec![];
    }
    let mut positions: Vec<_> = chapters.iter().copied().filter(|&v| v < duration).collect();
    positions.sort_unstable();
    positions.dedup();
    positions
        .into_iter()
        .map(|v| v as f32 / duration as f32)
        .collect()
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
    fn hidden_arrows_reveal_and_focus_without_seeking_or_chapter_jump() {
        for (action, focus) in [
            (Action::Left, 2),
            (Action::Right, 3),
            (Action::Up, 5),
            (Action::Down, 4),
        ] {
            let mut c = Controls::new(0);
            c.has_chapters = true;
            c.tick(4000);
            assert_eq!(c.action(action, 5000), None);
            assert!(c.visible);
            assert_eq!(c.focused, focus);
        }
    }
    #[test]
    fn vertical_arrows_choose_chapters_only_when_visible_and_available() {
        let mut c = Controls::new(0);
        assert_eq!(c.action(Action::Down, 1), None);
        assert_eq!(c.focused, 0);
        c.has_chapters = true;
        assert_eq!(c.action(Action::Up, 2), Some(Command::Chapter(true)));
        assert_eq!(c.focused, 5);
        assert_eq!(c.action(Action::Down, 3), Some(Command::Chapter(false)));
        assert_eq!(c.focused, 4);
    }
    #[test]
    fn choosing_another_button_discards_pending_preview_without_a_late_seek() {
        let mut c = Controls::new(0);
        let mut s = SeekPreview::default();
        c.action(Action::FastForward, 10);
        s.step(30, 10, 200, 10);
        assert_eq!(c.focused, 3);
        assert!(!s.intercept(Action::Left));
        assert_eq!(c.action(Action::Left, 100), None);
        assert_eq!(c.focused, 2);
        assert_eq!(s.take_ready(2000), None);
        assert_eq!(c.action(Action::Select, 2100), Some(Command::Seek(-10)));
    }
    #[test]
    fn chapter_markers_are_sorted_unique_and_within_the_known_duration() {
        assert!(chapter_markers(&[0, 10], 0).is_empty());
        assert!(chapter_markers(&[], 100).is_empty());
        assert_eq!(
            chapter_markers(&[50, 0, 50, 100, u64::MAX], 100),
            vec![0.0, 0.5]
        );
    }
    #[test]
    fn seeks_clamp_without_wrapping_and_time_is_readable() {
        assert_eq!(seek_target(2, 15, -10), 0);
        assert_eq!(seek_target(2, 15, 30), 14);
        assert_eq!(seek_target(2, 0, 30), 0);
        assert_eq!(time_label(65), "01:05");
    }
    #[test]
    fn held_preview_moves_without_seeking_and_commits_once_after_release() {
        let mut s = SeekPreview::default();
        s.step(30, 100, 1000, 0);
        s.hold(Action::FastForward, 0);
        assert_eq!(s.take_ready(1000), None);
        assert_eq!(s.target, Some(160));
        s.heartbeat(Action::FastForward, 2000);
        assert_eq!(s.take_ready(2000), None);
        assert_eq!(s.target, Some(220));
        s.release(Action::Rewind, 2000);
        assert_eq!(s.take_ready(2050), None);
        s.release(Action::FastForward, 2100);
        let target = s.target;
        assert_eq!(s.take_ready(2219), None);
        assert_eq!(s.take_ready(2220), target);
        assert_eq!(s.take_ready(3000), None);
    }
    #[test]
    fn missing_release_and_back_cancel_without_an_automatic_jump() {
        let mut s = SeekPreview::default();
        s.step(-10, 100, 1000, 0);
        s.hold(Action::Select, 0);
        assert_eq!(s.take_ready(15_000), None);
        assert_eq!(s.target, None);
        s.release(Action::Select, 16_000);
        assert_eq!(s.take_ready(20_000), None);
        s.step(30, 100, 1000, 21_000);
        s.hold(Action::FastForward, 21_000);
        assert!(s.intercept(Action::Back));
        s.release(Action::FastForward, 22_000);
        assert_eq!(s.take_ready(23_000), None);
    }
    #[test]
    fn chapter_preview_waits_for_release_and_short_repeat_gaps_do_not_commit() {
        let mut s = SeekPreview::default();
        s.chapter(true, &[0, 50, 100], 10, 0);
        s.hold(Action::Up, 0);
        assert_eq!(s.take_ready(1000), None);
        assert_eq!(s.target, Some(50));
        s.release(Action::Up, 1000);
        s.chapter(true, &[0, 50, 100], 10, 1050);
        s.hold(Action::Up, 1050);
        assert_eq!(s.take_ready(1120), None);
        s.release(Action::Up, 1200);
        assert_eq!(s.take_ready(1320), Some(100));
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
