//! A short-lived hand-off for clicks involving Windows panels. No mouse hook,
//! fake second click, worker thread, or timer when there is nothing to do.
use windows::Win32::Foundation::{HANDLE, HWND};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetLastInputInfo, LASTINPUTINFO, VK_CONTROL, VK_ESCAPE, VK_LBUTTON, VK_LWIN, VK_MENU, VK_RBUTTON, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetMessageTime, GetPropW, KillTimer, RemovePropW, SetPropW, SetTimer, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN,
};
use windows::core::{PCWSTR, w};

use super::buttons::now_ms;
use super::switch::{Focus, Panel, Plan, SearchCheck, SearchStep, Step, released_recently};
use super::{BarHit, BatteryOpens, Host, Place, click, quick, winwatch};

pub(super) const TIMER: usize = 18;

// Read-only diagnostics on the Dock's own HWND. Compare Down and Up before
// and after one click to distinguish shell interception from routing. No
// coordinates, keys, app identities, titles, history or files.
const DOWN: PCWSTR = w!("PixelPerch.DockClick.Down");
const UP: PCWSTR = w!("PixelPerch.DockClick.Up");
const STATE: PCWSTR = w!("PixelPerch.DockClick.State");
const DIRECT: usize = 1;
const WAITING: usize = 2;
const DISMISSED: usize = 3;
const DISPATCHED: usize = 4;
const SATISFIED: usize = 5;
const CANCELLED: usize = 6;
const SEARCH_RETRIED: usize = 7;

fn mark(hwnd: HWND, prop: PCWSTR, n: usize) {
    unsafe { let _ = SetPropW(hwnd, prop, Some(HANDLE(n as *mut _))); }
}

pub(super) fn count(hwnd: HWND, msg: u32) {
    let prop = if matches!(msg, WM_LBUTTONDOWN | WM_LBUTTONDBLCLK) { DOWN } else { UP };
    let n = unsafe { GetPropW(hwnd, prop) }.0 as usize;
    mark(hwnd, prop, n.wrapping_add(1));
}

pub(super) fn clear(hwnd: HWND) {
    for prop in [DOWN, UP, STATE] {
        unsafe { let _ = RemovePropW(hwnd, prop); }
    }
}

fn focus(hwnd: isize) -> Focus {
    let h = HWND(hwnd as *mut _);
    let panel = if hwnd == 0 {
        None
    } else if quick::is_panel(h) {
        Some(Panel::Quick)
    } else {
        winwatch::panel_for(h)
    };
    Focus { hwnd, panel }
}

fn current() -> Focus {
    focus(winwatch::foreground().unwrap_or(0))
}

fn last_input() -> Option<u32> {
    let mut info = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, ..Default::default() };
    unsafe { GetLastInputInfo(&mut info) }.as_bool().then_some(info.dwTime)
}

fn target(hit: BarHit, battery: BatteryOpens) -> Option<Panel> {
    match hit {
        BarHit::Start => Some(Panel::Start),
        BarHit::Search => Some(Panel::Search),
        BarHit::Battery | BarHit::Quick if battery == BatteryOpens::Windows => Some(Panel::Quick),
        _ => None,
    }
}

struct Pending {
    bar: HWND,
    hit: BarHit,
    task: Option<super::tasks::Group>,
    plan: Plan,
    search: Option<SearchCheck>,
    saw_search: bool,
}

#[derive(Default)]
pub(super) struct HandOff {
    pressed: Option<(HWND, BarHit, Focus)>,
    previous: Option<(isize, u32)>,
    pending: Option<Pending>,
}

impl HandOff {
    pub(super) fn note_front_change(&mut self, previous: Option<isize>) {
        // Do not erase the click-away candidate as focus briefly goes NULL.
        if let Some(h) = previous {
            self.previous = Some((h, now_ms() as u32));
            if let Some(p) = self.pending.as_mut().filter(|p| p.search.is_some())
                && focus(h).panel == Some(Panel::Search)
            {
                p.saw_search = true;
            }
        }
    }

    fn released_front(&self, current: Focus, dest: Option<Panel>) -> Focus {
        // Some Windows shells emit an UP for the Dock after a dismiss layer
        // already consumed DOWN. For a different shell button, preserve
        // that transition if the just-dismissed source is still identifiable.
        // Never infer same-button toggle-off without a matching native DOWN.
        if current.panel.is_none()
            && matches!(dest, Some(Panel::Start | Panel::Search))
            && let Some((previous, changed)) = self.previous
            && released_recently(unsafe { GetMessageTime() } as u32, changed)
            && let old = focus(previous)
            && matches!(old.panel, Some(Panel::Start | Panel::Search))
            && old.panel != dest
        {
            old
        } else {
            current
        }
    }

    pub(super) fn cancel(&mut self) {
        self.pressed = None;
        if let Some(p) = self.pending.take() {
            unsafe { let _ = KillTimer(Some(p.bar), TIMER); }
            mark(p.bar, STATE, CANCELLED);
        }
    }

    pub(super) fn press(&mut self, hwnd: HWND, hit: Option<BarHit>, battery: BatteryOpens) {
        self.cancel();
        let Some(h) = hit.filter(|h| matches!(h, BarHit::Task(_)) || target(*h, battery).is_some()) else { return };
        let mut source = current();
        // A queued DOWN may be processed just after Windows' click-away
        // foreground event. Only consider changes after that DOWN was posted,
        // never an earlier Escape / deliberate close. Both clocks wrap at 32 bits.
        let posted = unsafe { GetMessageTime() } as u32;
        if source.panel.is_none()
            && let Some((previous, changed)) = self.previous
            && changed.wrapping_sub(posted) < 160
            && let old = focus(previous)
            && old.panel.is_some()
        {
            source = old;
        }
        self.pressed = Some((hwnd, h, source));
    }
}

impl Host {
    /// True when the release was handled here, including a cancelled switch.
    pub(super) fn switch_click(&mut self, i: usize, hit: Option<BarHit>) -> bool {
        let bar = self.bars[i].hwnd;
        let down = self.handoff.pressed.take();
        mark(bar, STATE, DIRECT);
        let Some(hit) = hit else { return false };
        let dest = target(hit, self.cfg.battery);
        if dest.is_none() && !matches!(hit, BarHit::Task(_)) {
            return false;
        }
        let front = current();
        let origin = match down {
            Some((b, h, _)) if b != bar || h != hit => {
                mark(bar, STATE, CANCELLED);
                return true;
            }
            Some((_, _, seen)) if dest == Some(Panel::Search) && seen.panel.is_none() => self.handoff.released_front(seen, dest),
            Some((_, _, seen)) => seen,
            None => self.handoff.released_front(front, dest),
        };
        if dest.is_none() && origin.panel.is_none() && front.panel.is_none() {
            return false; // ordinary app click: keep native minimize/preview behavior
        }
        self.handoff.cancel();
        let task = if let BarHit::Task(g) = hit { self.bar_groups(i).get(g).cloned() } else { None };
        if unsafe { SetTimer(Some(bar), TIMER, 16, None) } == 0 {
            mark(bar, STATE, CANCELLED);
            return true;
        }
        mark(bar, STATE, WAITING);
        self.handoff.pending = Some(Pending { bar, hit, task, plan: Plan::new(origin, dest, now_ms()), search: None, saw_search: false });
        self.switch_tick(i);
        true
    }

    pub(super) fn switch_tick(&mut self, i: usize) {
        let hwnd = self.bars[i].hwnd;
        if self.handoff.pending.as_ref().is_none_or(|p| p.bar != hwnd) {
            unsafe { let _ = KillTimer(Some(hwnd), TIMER); }
            return;
        }
        let Some(mut p) = self.handoff.pending.take() else { return };
        let front = current();
        // Only sample held buttons while this short transition is live.
        // Never combine a delayed shell shortcut with a user's modifier.
        let interrupted = [VK_LBUTTON, VK_RBUTTON, VK_ESCAPE, VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
            .iter().any(|k| unsafe { GetAsyncKeyState(i32::from(k.0)) } < 0);
        let interrupted = interrupted || self.bars[i].hiding.place() != Place::Out;
        if let Some(probe) = p.search.take() {
            let result = if interrupted {
                SearchStep::Cancel
            } else {
                probe.step(front, now_ms(), last_input(), p.saw_search)
            };
            if result == SearchStep::Wait {
                p.search = Some(probe);
                self.handoff.pending = Some(p);
                return;
            }
            unsafe { let _ = KillTimer(Some(hwnd), TIMER); }
            match result {
                SearchStep::Open if winwatch::foreground() == Some(front.hwnd) && probe.accepts_input(last_input()) => {
                    // Microsoft documents Win+Q as the alternate Search key.
                    // The timer is already stopped: no open/close retry loop.
                    crate::controls::system::send_keys(&[VK_LWIN.0, u16::from(b'Q')]);
                    mark(hwnd, STATE, SEARCH_RETRIED);
                }
                SearchStep::Satisfied => mark(hwnd, STATE, SATISFIED),
                _ => mark(hwnd, STATE, CANCELLED),
            }
            return;
        }
        let step = if interrupted { Step::Cancel } else { p.plan.step(front, now_ms()) };
        if matches!(step, Step::Wait | Step::Dismiss) {
            if step == Step::Dismiss && winwatch::foreground() == Some(front.hwnd) {
                // Only the previously identified foreground panel, once.
                if front.panel == Some(Panel::Quick) {
                    quick::toggle(true);
                } else {
                    winwatch::close_panel(front.hwnd);
                }
                mark(hwnd, STATE, DISMISSED);
            }
            self.handoff.pending = Some(p);
            return;
        }
        if step == Step::Dispatch && p.plan.origin.panel == Some(Panel::Start) && p.plan.target == Some(Panel::Search)
            && winwatch::foreground() == Some(front.hwnd)
            && let Some(input) = last_input()
        {
            let sent = now_ms();
            if crate::controls::system::send_keys_at(&[VK_LWIN.0, u16::from(b'S')], sent as u32) {
                mark(hwnd, STATE, DISPATCHED);
                p.search = Some(SearchCheck::new(front, sent, input));
                self.handoff.pending = Some(p);
                return;
            }
            // No second attempt after Windows rejected a partial input batch.
            unsafe { let _ = KillTimer(Some(hwnd), TIMER); }
            mark(hwnd, STATE, CANCELLED);
            return;
        }
        unsafe { let _ = KillTimer(Some(hwnd), TIMER); }
        if step == Step::Satisfied {
            mark(hwnd, STATE, SATISFIED);
            return;
        }
        mark(hwnd, STATE, CANCELLED);
        if step != Step::Dispatch || winwatch::foreground() != Some(front.hwnd) {
            return;
        }
        if let Some(was) = p.task {
            // Indexes can move during the hand-off. Never launch a different
            // app or reinterpret a closed window as a click on a pinned app.
            let groups = self.bar_groups(i);
            let Some(g) = groups.iter().position(|v| v.key == was.key && v.windows == was.windows && v.pin == was.pin) else { return };
            let anchor = self.bars[i].part_on_screen(BarHit::Task(g));
            if let [only] = was.windows.as_slice() {
                // The app just exposed by closing the panel isn't a second
                // click on that app. In particular, don't minimize it!
                if Some(*only) != winwatch::foreground() || winwatch::is_minimised(*only) {
                    winwatch::activate_after_panel(*only);
                }
            } else {
                self.click_task(i, g, anchor); // existing pinned launch or chooser
            }
        } else if p.plan.target.is_some() && target(p.hit, self.cfg.battery) == p.plan.target {
            click(p.hit, &self.tx, self.cfg.battery);
        } else {
            return;
        }
        mark(hwnd, STATE, DISPATCHED); // command issued; not proof of foreground
    }
}
