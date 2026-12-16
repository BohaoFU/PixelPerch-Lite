//! One Dock click, one destination. Pure so that Windows' asynchronous
//! foreground changes (including a transient NULL HWND) can be replayed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Start,
    Search,
    Quick,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Focus {
    pub hwnd: isize,
    pub panel: Option<Panel>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    Wait,
    Dismiss,
    Dispatch,
    Satisfied,
    Cancel,
}

// Allow native click-away to run first. Never retry a toggle shortcut:
// a late successful open would otherwise turn into a close.
const GRACE: u64 = 32;
const SETTLE: u64 = 48;
const DEADLINE: u64 = 650;

/// GetMessageTime and the foreground watcher both use wrapping tick counts.
/// Their messages can be dequeued in either order for the same gesture.
pub fn released_recently(up: u32, changed: u32) -> bool {
    up.wrapping_sub(changed) <= 160 || changed.wrapping_sub(up) <= 32
}

pub struct Plan {
    pub origin: Focus,
    pub target: Option<Panel>, // None is an application
    started: u64,
    dismissed: bool,
    stable: Option<(isize, u64)>,
}

impl Plan {
    pub fn new(origin: Focus, target: Option<Panel>, now: u64) -> Plan {
        Plan { origin, target, started: now, dismissed: false, stable: None }
    }

    /// The owner consumes this plan on any terminal step.
    pub fn step(&mut self, front: Focus, now: u64) -> Step {
        let age = now.saturating_sub(self.started);
        if age >= DEADLINE {
            return Step::Cancel;
        }
        if front.hwnd == 0 {
            self.stable = None;
            return Step::Wait;
        }
        let toggle_off = self.origin.panel.is_some() && self.target == self.origin.panel;
        if let Some(current) = front.panel {
            if Some(current) == self.target && !toggle_off {
                return Step::Satisfied;
            }
            // Shell hosts can replace their foreground HWND while the
            // same Start/Search surface animates. Focus names the logical
            // panel; the owner will still dismiss only the exact HWND just
            // rechecked in front. Quick remains tied to its starting HWND.
            let same_source = front == self.origin
                || matches!(current, Panel::Start | Panel::Search) && Some(current) == self.origin.panel;
            if !same_source || self.stable.is_some() {
                return Step::Cancel; // another panel took over
            }
            if age >= GRACE && !self.dismissed {
                self.dismissed = true;
                return Step::Dismiss;
            }
            return Step::Wait;
        }
        if toggle_off {
            return Step::Satisfied; // native click-away closed it; don't reopen it
        }
        // Once the shell has handed focus back, unrelated focus changes
        // supersede this click. Never issue a stale Win shortcut into a new app.
        if self.origin.panel.is_none() {
            if self.origin.hwnd != 0 && front != self.origin {
                return Step::Cancel;
            }
            return if age >= 16 { Step::Dispatch } else { Step::Wait };
        }
        let &(window, since) = &*self.stable.get_or_insert((front.hwnd, now));
        if window != front.hwnd {
            return Step::Cancel;
        }
        if now.saturating_sub(since) < SETTLE { Step::Wait } else { Step::Dispatch }
    }
}

#[cfg(test)]
mod tests {
    use super::{Focus, Panel::*, Plan, Step::*, released_recently};

    const START: Focus = Focus { hwnd: 1, panel: Some(Start) };
    const SEARCH: Focus = Focus { hwnd: 2, panel: Some(Search) };
    const QUICK: Focus = Focus { hwnd: 3, panel: Some(Quick) };
    const APP: Focus = Focus { hwnd: 4, panel: None };
    const NULL: Focus = Focus { hwnd: 0, panel: None };
    const OTHER: Focus = Focus { hwnd: 5, panel: None };

    #[test]
    fn either_panel_to_another_or_an_app() {
        for from in [START, SEARCH, QUICK] {
            for to in [START, SEARCH, QUICK, APP].into_iter().filter(|f| *f != from) {
                let mut p = Plan::new(from, to.panel, 10);
                assert_eq!(p.step(from, 10), Wait);
                assert_eq!(p.step(from, 42), Dismiss);
                assert_eq!(p.step(from, 65), Wait);
                assert_eq!(p.step(NULL, 96), Wait);
                assert_eq!(p.step(APP, 125), Wait);
                assert_eq!(p.step(APP, 180), Dispatch);
            }
        }
    }

    #[test]
    fn click_away_between_down_and_up() {
        let mut switch = Plan::new(SEARCH, Some(Start), 0);
        assert_eq!(switch.step(APP, 0), Wait);
        assert_eq!(switch.step(APP, 48), Dispatch);
        for from in [START, SEARCH, QUICK] {
            let mut toggle = Plan::new(from, from.panel, 0);
            assert_eq!(toggle.step(APP, 0), Satisfied);
            let mut still_open = Plan::new(from, from.panel, 0);
            assert_eq!(still_open.step(from, 35), Dismiss);
            assert_eq!(still_open.step(APP, 60), Satisfied);
        }
    }

    #[test]
    fn app_to_panel_does_not_toggle_back_off() {
        for to in [START, SEARCH, QUICK] {
            let mut p = Plan::new(APP, to.panel, 0);
            assert_eq!(p.step(APP, 0), Wait);
            assert_eq!(p.step(APP, 16), Dispatch);
            let mut already_open = Plan::new(APP, to.panel, 0);
            assert_eq!(already_open.step(to, 16), Satisfied);
        }
    }

    #[test]
    fn cancel_if_replaced_interrupted_or_expired() {
        let mut p = Plan::new(SEARCH, Some(Start), 0);
        assert_eq!(p.step(QUICK, 32), Cancel);
        let mut p = Plan::new(SEARCH, None, 0);
        assert_eq!(p.step(APP, 32), Wait);
        assert_eq!(p.step(OTHER, 65), Cancel);
        let mut p = Plan::new(START, None, 0);
        assert_eq!(p.step(START, 50), Dismiss);
        assert_eq!(p.step(START, 640), Wait);
        assert_eq!(p.step(START, 651), Cancel);
        assert_eq!(Plan::new(APP, Some(Start), 0).step(OTHER, 32), Cancel);
    }

    #[test]
    fn both_switches_follow_the_native_panel_across_its_hwnd_replacement() {
        for (from, to) in [(START, SEARCH), (SEARCH, START)] {
            let mut p = Plan::new(from, to.panel, 0);
            let bridge = Focus { hwnd: 90, panel: from.panel };
            assert_eq!(p.step(bridge, 16), Wait);
            assert_eq!(p.step(bridge, 33), Dismiss);
            assert_eq!(p.step(bridge, 49), Wait);
            assert_eq!(p.step(NULL, 65), Wait);
            assert_eq!(p.step(APP, 80), Wait);
            assert_eq!(p.step(APP, 128), Dispatch);
        }
    }

    #[test]
    fn release_only_fallback_is_bound_to_the_same_short_gesture() {
        assert!(released_recently(100, 91));
        assert!(released_recently(100, 115)); // the user's UP was queued first
        assert!(released_recently(10, u32::MAX - 4)); // tick rollover
        assert!(!released_recently(400, 1));
        assert!(!released_recently(100, 200));
    }

    #[test]
    fn a_transient_empty_foreground_is_not_a_safe_dispatch() {
        let mut p = Plan::new(START, None, 5);
        assert_eq!(p.step(APP, 30), Wait);
        assert_eq!(p.step(NULL, 120), Wait);
        assert_eq!(p.step(APP, 160), Wait);
        assert_eq!(p.step(APP, 209), Dispatch);
    }
}
