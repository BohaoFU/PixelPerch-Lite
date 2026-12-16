//! Shared appearance values; no Win32 state or pixel sampling here.

use crate::config::{Backdrop, Rgba, Theme};

/// Lighter adaptation of the LiquidGlass2 tray overflow.
/// The native graph stays; the visual has less blur and no dark veil.
pub const TRAY_SIGMA: f32 = 3.5;
pub const TRAY_SATURATION: f32 = 1.35;
pub const TRAY_TINT: Rgba = Rgba(0xF8, 0xFB, 0xFF, 0x0A);
pub const TRAY_RIM: [(f32, Rgba); 7] = [
    (0.00, Rgba(0xFF, 0xFF, 0xFF, 0xA0)),
    (0.15, Rgba(0xDC, 0xE8, 0xF8, 0x6C)),
    (0.28, Rgba(0xBC, 0xCF, 0xE9, 0x40)),
    (0.50, Rgba(0x83, 0x99, 0xB5, 0x37)),
    (0.72, Rgba(0xAD, 0xC5, 0xE0, 0x46)),
    (0.85, Rgba(0xD7, 0xE8, 0xFA, 0x66)),
    (1.00, Rgba(0xF6, 0xFB, 0xFF, 0x7C)),
];
pub const ISLAND_SIGMA: f32 = 5.0;
pub const ISLAND_SATURATION: f32 = 1.3;
pub const ISLAND_RIM: [(f32, Rgba); 5] = [
    (0.00, Rgba(0xF1, 0xF5, 0xFF, 0x70)),
    (0.19, Rgba(0xC4, 0xD8, 0xF3, 0x58)),
    (0.54, Rgba(0x73, 0x83, 0x99, 0x36)),
    (0.82, Rgba(0x93, 0xB0, 0xCF, 0x49)),
    (1.00, Rgba(0xE9, 0xF4, 0xFF, 0x83)),
];

// Less round than a capsule, even in a one-row popup; its existing cells,
// window rectangle, and hit testing are unaffected.
pub fn tray_radius((w, h): (f32, f32)) -> f32 {
    (h * 0.27).clamp(11.0, 18.0).min(w.min(h) * 0.5)
}

pub fn tray_theme(theme: &Theme) -> Theme {
    Theme { backdrop: Backdrop::Glass, tint: TRAY_TINT, chosen: false, ..theme.clone() }
}

/// The Dock sits on a light/clear material; use ink rather than the
/// selected Island palette's white glyphs. Coloured application art stays
/// untouched. A one-pixel white edge on neutral system glyphs provides
/// contrast when a dark window happens to pass underneath.
pub fn dock_foreground(theme: &Theme) -> Theme {
    Theme { text: Rgba(0x18, 0x24, 0x32, 0xFF), subtext: Rgba(0x27, 0x36, 0x46, 0xFF), ..theme.clone() }
}

pub fn light_ink(Rgba(r, g, b, _): Rgba) -> bool {
    u32::from(r) * 213 + u32::from(g) * 715 + u32::from(b) * 72 >= 128_000
}

pub fn island_theme(theme: &Theme) -> Theme {
    // This panel holds text, unlike the icon-only overflow. Start with
    // translucent smoke / ice over the same native material, not a flat
    // fill. Respect a user's explicit translucent opacity override.
    let tint = if light_ink(theme.text) { Rgba(10, 14, 20, 0x9F) } else { Rgba(245, 249, 255, 0xAE) };
    Theme { backdrop: Backdrop::Glass, tint: if theme.chosen { Rgba(tint.0, tint.1, tint.2, theme.tint.3) } else { tint }, ..theme.clone() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overflow_radius_preserves_small_surfaces_and_reference_anchors() {
        assert!((tray_radius((48.0, 48.0)) - 13.0).abs() < 0.1);
        assert_eq!(tray_radius((192.0, 84.0)), 18.0);
        assert_eq!(tray_radius((192.0, 120.0)), 18.0);
        assert_eq!(tray_radius((8.0, 6.0)), 3.0);
        assert_eq!((TRAY_SIGMA, TRAY_SATURATION, TRAY_TINT), (3.5, 1.35, Rgba(248, 251, 255, 10)));
        assert_eq!(TRAY_RIM[0], (0., Rgba(0xFF, 0xFF, 0xFF, 0xA0)));
        assert_eq!(TRAY_RIM[6], (1., Rgba(0xF6, 0xFB, 0xFF, 0x7C)));
        assert!(TRAY_RIM.windows(2).all(|s| s[0].0 < s[1].0));
    }

    #[test]
    fn dock_ink_contrasts_with_whites_without_tinting_app_colours() {
        let theme = Theme::default();
        let ink = dock_foreground(&theme);
        assert!(!light_ink(ink.text) && !light_ink(ink.subtext));
        assert_eq!(ink.text.3, 255);
        assert_eq!((ink.tint, ink.accent), (theme.tint, theme.accent));
    }

    #[test]
    fn the_island_preserves_theme_foreground_and_explicit_opacity() {
        let dark = Theme::default();
        let smoke = island_theme(&dark);
        assert_eq!((smoke.text, smoke.subtext, smoke.accent), (dark.text, dark.subtext, dark.accent));
        assert_eq!(smoke.tint, Rgba(10, 14, 20, 0x9F));
        let light = Theme { text: Rgba(0x1C, 0x1C, 0x1E, 0xFF), chosen: true, ..dark };
        let ice = island_theme(&light);
        assert_eq!(ice.tint, Rgba(245, 249, 255, light.tint.3));
    }
}
