//! Fullscreen visibility and pointer bounds for the island.
//! Pure logic; the Win32 side lives in `app.rs`.

use crate::config::{Dodge, Idle, IslandCfg};
use crate::layout::{RectI, SizeClass};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Presence {
    /// Not shown at all (fullscreen app, with `hide_in_fullscreen`).
    Hidden,
    /// A thin line at the top edge (a maximized window is under the island).
    Slim,
    Normal,
}

/// Decides how the island shows given what is on its monitor.
pub fn presence(fullscreen: bool, maximized: bool, cfg: &IslandCfg) -> Presence {
    if fullscreen && cfg.hide_in_fullscreen {
        return Presence::Hidden;
    }
    if (fullscreen || maximized) && cfg.dodge == Dodge::Slim {
        return Presence::Slim;
    }
    Presence::Normal
}

/// Clock/Pill/Hidden are accepted for older user files, but the compact
/// edition always rests at the same visible strip (fullscreen and pause
/// hide the window separately).
pub fn rest_size(_idle: Idle) -> SizeClass {
    SizeClass::Slim
}

/// Modest input padding (DIP), not a change to the visible strip. No
/// extra hit area above it; the browser tabs around/under it still get the
/// pointer beyond this centered halo.
const STRIP_HIT_SIDE_DIP: f32 = 12.0;
const STRIP_HIT_BELOW_DIP: f32 = 10.0;

/// The Win32 region of the strip's hit area, clipped to its own frame and
/// expressed in window-local pixels. The visual still uses only the target.
pub fn strip_region(target: RectI, frame: RectI, scale: f32) -> Option<RectI> {
    if target.width() <= 0 || target.height() <= 0
        || target.right <= frame.left || target.left >= frame.right
        || target.bottom <= frame.top || target.top >= frame.bottom
    {
        return None;
    }
    let side = (STRIP_HIT_SIDE_DIP * scale).round() as i32;
    let below = (STRIP_HIT_BELOW_DIP * scale).round() as i32;
    let r = RectI {
        left: target.left.saturating_sub(side).max(frame.left) - frame.left,
        top: target.top.max(frame.top) - frame.top,
        right: target.right.saturating_add(side).min(frame.right) - frame.left,
        bottom: target.bottom.saturating_add(below).min(frame.bottom) - frame.top,
    };
    (r.width() > 0 && r.height() > 0).then_some(r)
}

/// The area that counts as "on the island" while it is open: its window
/// plus the strip above it up to the monitor's top edge (where the slim line
/// and the screen edge are), so resting there doesn't close it.
pub fn hover_zone(window: RectI, monitor_top: i32) -> RectI {
    RectI { top: monitor_top.min(window.top), ..window }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_centered_hit_halo_scales_without_resizing_the_visible_strip_or_panel() {
        use crate::layout::{frame_rect, island_rect};
        let monitor = RectI { left: -1920, top: 55, right: 0, bottom: 1135 };
        let cfg = IslandCfg::default();
        for (scale, vw, vh, hw, hh) in [
            (1., 120, 6, 144, 16),
            (1.25, 150, 8, 180, 21),
            (1.5, 180, 9, 216, 24),
            (2., 240, 12, 288, 32),
        ] {
            let visible = island_rect(monitor, scale, &cfg, SizeClass::Slim);
            let open_before = island_rect(monitor, scale, &cfg, SizeClass::Expanded);
            let frame = frame_rect(monitor, scale, &cfg);
            let local = strip_region(visible, frame, scale).unwrap();
            assert_eq!((visible.width(), visible.height()), (vw, vh));
            assert_eq!((local.width(), local.height()), (hw, hh));
            assert_eq!(local.top + frame.top, visible.top, "no extra area above the strip");
            assert_eq!((local.left + local.right) + 2 * frame.left, visible.left + visible.right);
            assert!(!local.contains(local.left - 1, local.top));
            assert!(!local.contains(local.left, local.top - 1));
            assert!(local.contains(local.right - 1, local.bottom - 1));
            assert!(!local.contains(local.right, local.top));
            assert!(!local.contains(local.left, local.bottom));
            assert_eq!(open_before, island_rect(monitor, scale, &cfg, SizeClass::Expanded));
        }
    }

    #[test]
    fn the_halo_is_clipped_to_the_real_frame_and_never_created_from_empty_space() {
        let frame = RectI { left: -1270, top: 49, right: -430, bottom: 450 };
        let strip = RectI { left: -1270, top: 444, right: -1250, bottom: 450 };
        assert_eq!(strip_region(strip, frame, 1.0), Some(RectI { left: 0, top: 395, right: 32, bottom: 401 }));
        assert_eq!(strip_region(frame, strip, 1.5), Some(RectI { left: 0, top: 0, right: 20, bottom: 6 }));
        assert!(strip_region(RectI::default(), frame, 1.0).is_none());
        let entirely_below = RectI { top: 451, bottom: 457, ..strip };
        assert!(strip_region(entirely_below, frame, 1.5).is_none());
        let entirely_left = RectI { left: -1300, right: -1271, ..strip };
        assert!(strip_region(entirely_left, frame, 1.5).is_none());
    }

    fn cfg(hide: bool, dodge: Dodge) -> IslandCfg {
        IslandCfg { hide_in_fullscreen: hide, dodge, ..IslandCfg::default() }
    }

    #[test]
    fn fullscreen_hides_when_enabled() {
        assert_eq!(presence(true, false, &cfg(true, Dodge::Slim)), Presence::Hidden);
    }

    #[test]
    fn fullscreen_without_hide_falls_back_to_dodge() {
        assert_eq!(presence(true, false, &cfg(false, Dodge::Slim)), Presence::Slim);
        assert_eq!(presence(true, false, &cfg(false, Dodge::Off)), Presence::Normal);
    }

    #[test]
    fn legacy_idle_choices_all_return_the_visible_strip() {
        for idle in [Idle::Line, Idle::Clock, Idle::Pill, Idle::Hidden] {
            assert_eq!(rest_size(idle), SizeClass::Slim);
        }
    }

    #[test]
    fn maximized_goes_slim_unless_dodge_off() {
        assert_eq!(presence(false, true, &cfg(true, Dodge::Slim)), Presence::Slim);
        assert_eq!(presence(false, true, &cfg(true, Dodge::Off)), Presence::Normal);
        assert_eq!(presence(false, false, &cfg(true, Dodge::Slim)), Presence::Normal);
    }

    #[test]
    fn hover_zone_reaches_the_monitor_top() {
        let w = RectI { left: 600, top: 10, right: 1300, bottom: 335 };
        let z = hover_zone(w, 0);
        assert_eq!(z, RectI { left: 600, top: 0, right: 1300, bottom: 335 });
        assert!(z.contains(900, 3), "pointer on the slim line counts as inside the open island");
    }
}
