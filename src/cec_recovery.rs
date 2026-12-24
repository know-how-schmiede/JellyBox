//! Source authorization and retry policy. No hardware or key translation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Waiting,
    Sent,
    Unconfirmed,
    Changed,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Pending,
    AwaitingSelection,
    Ready,
    Unconfirmed,
}

pub struct Recovery {
    pub state: State,
    generation: u64,
    deadline: u64,
    retry_at: u64,
    attempts: u32,
    in_flight: bool,
    selected: bool,
}
impl Recovery {
    pub fn new(now: u64) -> Self {
        Self {
            state: State::Pending,
            generation: 1,
            deadline: now.saturating_add(30_000),
            retry_at: now,
            attempts: 0,
            in_flight: false,
            selected: false,
        }
    }
    pub fn generation(&self) -> u64 {
        self.generation
    }
    pub fn expire(&mut self, now: u64) {
        if self.state == State::Pending && now >= self.deadline {
            self.away();
        }
    }
    pub fn request(&mut self, now: u64) {
        self.generation = self.generation.saturating_add(1);
        self.state = State::Pending;
        self.deadline = now.saturating_add(30_000);
        self.retry_at = now;
        self.attempts = 0;
        self.in_flight = false;
    }
    pub fn selected(&mut self, now: u64) {
        // Repeated routing packets must not cause repeated source ownership.
        if !self.selected || self.state == State::AwaitingSelection {
            self.request(now);
        }
        self.selected = true;
    }
    pub fn away(&mut self) {
        self.generation = self.generation.saturating_add(1);
        self.state = State::AwaitingSelection;
        self.selected = false;
        self.in_flight = false;
    }
    pub fn keys_work(&mut self) {
        if self.state != State::Ready {
            self.generation = self.generation.saturating_add(1);
            self.state = State::Ready;
            self.in_flight = false;
        }
        self.selected = true;
    }
    pub fn next(&mut self, now: u64) -> Option<u64> {
        self.expire(now);
        if self.state != State::Pending {
            return None;
        }
        if now >= self.deadline {
            self.away();
            return None;
        }
        if self.in_flight || now < self.retry_at {
            return None;
        }
        self.in_flight = true;
        Some(self.generation)
    }
    pub fn finish(&mut self, ticket: u64, outcome: Outcome, now: u64) {
        if ticket != self.generation {
            return;
        }
        self.in_flight = false;
        match outcome {
            Outcome::Sent => {
                self.state = State::Ready;
                // Sending our announcement does not prove a TV source selection.
                // Keep the observed routing state so the first real selection
                // after startup can authorize its own single announcement.
            }
            Outcome::Unconfirmed => {
                self.state = State::Unconfirmed;
                self.selected = true;
            }
            Outcome::Changed => self.away(),
            Outcome::Waiting => {
                self.attempts = self.attempts.saturating_add(1);
                self.retry_at = now.saturating_add((500_u64 << self.attempts.min(5)).min(10_000));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_tv_selection_after_start_announcement_is_a_new_request() {
        let mut r = Recovery::new(0);
        let startup = r.next(0).unwrap();
        r.finish(startup, Outcome::Sent, 1000);
        assert_eq!(r.next(5000), None);
        r.selected(10_000);
        let selection = r.next(10_000).expect("first observed TV selection");
        assert_ne!(selection, startup);
        r.selected(10_001);
        assert_eq!(r.next(10_001), None);
        r.finish(selection, Outcome::Sent, 11_000);
        r.selected(11_001);
        assert_eq!(r.next(11_001), None);
    }
    #[test]
    fn working_keys_after_an_announcement_confirm_selection_without_a_retry() {
        let mut r = Recovery::new(0);
        let startup = r.next(0).unwrap();
        r.finish(startup, Outcome::Sent, 1000);
        r.keys_work();
        r.selected(5000);
        assert_eq!(r.next(5000), None);
        r.away();
        r.selected(6000);
        assert!(r.next(6000).is_some());
    }
    #[test]
    fn late_selection_restarts_a_waiting_request_after_any_duration() {
        let mut r = Recovery::new(0);
        let ticket = r.next(0).unwrap();
        r.finish(ticket, Outcome::Waiting, 800);
        assert_eq!(r.next(900), None);
        assert_eq!(r.next(30_000), None);
        assert_eq!(r.state, State::AwaitingSelection);
        r.selected(3_600_000);
        assert!(r.next(3_600_000).is_some());
    }
    #[test]
    fn old_answers_and_other_source_cannot_claim_or_retry() {
        let mut r = Recovery::new(0);
        let ticket = r.next(0).unwrap();
        r.away();
        r.finish(ticket, Outcome::Sent, 100);
        assert_eq!(r.state, State::AwaitingSelection);
        assert_eq!(r.next(5000), None);
        r.selected(6000);
        let ticket = r.next(6000).unwrap();
        r.finish(ticket, Outcome::Sent, 6100);
        r.selected(6200);
        assert_eq!(r.next(6200), None);
        r.away();
        r.selected(8000);
        assert!(r.next(8000).is_some());
    }
    #[test]
    fn uncertain_send_is_never_repeated_without_a_new_request() {
        let mut r = Recovery::new(0);
        let ticket = r.next(0).unwrap();
        r.finish(ticket, Outcome::Unconfirmed, 5000);
        r.selected(6000);
        assert_eq!(r.next(6000), None);
        r.request(7000);
        assert!(r.next(7000).is_some());
    }
    #[test]
    fn working_keys_cancel_pending_jobs_without_waiting_for_tv() {
        let mut r = Recovery::new(0);
        let ticket = r.next(0).unwrap();
        r.keys_work();
        r.finish(ticket, Outcome::Waiting, 800);
        assert_eq!(r.state, State::Ready);
        assert_eq!(r.next(1000), None);
    }
}
