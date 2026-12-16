//! Shared appearance values; no Win32 state or pixel sampling here.

use crate::config::{Backdrop, Rgba, Theme};

// The same cool family ties together the Dock lip, tray and top panel.
// These are one-DIP specular rims over the native backdrop, not thick borders.
pub const DOCK_SIGMA: f32 = 2.6;
pub const DOCK_SATURATION: f32 = 1.37;
pub const DOCK_RIM: [(f32, Rgba); 5] = [
    (0.00, Rgba(255, 255, 255, 201)),
    (0.18, Rgba(222, 243, 255, 140)),
    (0.55, Rgba(120, 168, 205, 63)),
    (0.84, Rgba(177, 220, 252, 84)),
    (1.00, Rgba(244, 253, 255, 161)),
];
pub const TRAY_SIGMA: f32 = 3.0;
pub const TRAY_SATURATION: f32 = 1.38;
pub const TRAY_TINT: Rgba = Rgba(221, 243, 255, 38);
pub const TRAY_RIM: [(f32, Rgba); 5] = DOCK_RIM;
pub const ISLAND_SIGMA: f32 = 1.9;
pub const ISLAND_SATURATION: f32 = 1.22;
pub const ISLAND_RIM: [(f32, Rgba); 5] = [
    (0.00, Rgba(255, 255, 255, 210)),
    (0.14, Rgba(236, 249, 255, 136)),
    (0.57, Rgba(154, 194, 226, 36)),
    (0.83, Rgba(203, 234, 255, 93)),
    (1.00, Rgba(251, 254, 255, 182)),
];
pub const CARD_RIM: [(f32, Rgba); 4] = [
    (0.00, Rgba(255, 255, 255, 186)),
    (0.23, Rgba(235, 249, 255, 83)),
    (0.74, Rgba(154, 195, 229, 45)),
    (1.00, Rgba(237, 250, 255, 113)),
];

/// A clear central band and very slight specular shoulders. Native DWM
/// samples whatever is behind the window; this gradient never replaces it.
pub fn island_tint_stops(t: Rgba) -> [(f32, Rgba); 4] {
    let Rgba(r, g, b, a) = t;
    let glare = |amount: u16, alpha: u8| {
        let add = |c: u8| (u16::from(c) + (255 - u16::from(c)) * amount / 256) as u8;
        Rgba(add(r), add(g), add(b), alpha)
    };
    [
        (0.0, glare(35, a.saturating_add(15))),
        (0.18, glare(12, a)),
        (0.66, Rgba(r, g, b, a.saturating_sub(5))),
        (1.0, glare(22, a.saturating_add(7))),
    ]
}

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
    // A neutral theme becomes light, blue-clear glass, not smoked grey on
    // white pages. Deliberately chromatic dark themes stay dark. A separate
    // palette prevents the inherited white glyphs from disappearing on ice
    // glass. In the default tints even the smaller text has contrast against
    // black and white; do not override an explicitly chosen opacity.
    let Rgba(r, g, b, _) = theme.tint;
    let chromatic_dark = r.max(g).max(b) - r.min(g).min(b) >= 18 && light_ink(theme.text);
    let (mut tint, text, subtext) = if chromatic_dark {
        (Rgba(12, 24, 42, 165), Rgba(247, 251, 255, 255), Rgba(227, 237, 248, 255))
    } else {
        (Rgba(229, 246, 255, 116), Rgba(5, 13, 22, 255), Rgba(11, 22, 33, 255))
    };
    if theme.chosen {
        tint.3 = theme.tint.3;
    }
    Theme { backdrop: Backdrop::Glass, tint, text, subtext, ..theme.clone() }
}

#[derive(Clone, Copy)]
pub struct ToolColours {
    pub card: Rgba,
    pub sheen: Rgba,
    pub primary: Rgba,
    pub primary_rim: Rgba,
    pub quiet: Rgba,
    pub quiet_rim: Rgba,
}

/// An inner layer for the two tool cards. It deliberately adds less visual
/// weight than the shell and gives the primary action a distinct blue edge.
pub fn tool_colours(theme: &Theme) -> ToolColours {
    if light_ink(theme.text) {
        ToolColours {
            card: Rgba(16, 29, 46, 77), sheen: Rgba(207, 229, 255, 24),
            primary: Rgba(58, 133, 211, 94), primary_rim: Rgba(144, 205, 255, 144),
            quiet: Rgba(218, 239, 255, 29), quiet_rim: Rgba(207, 226, 247, 55),
        }
    } else {
        ToolColours {
            card: Rgba(248, 253, 255, 52), sheen: Rgba(255, 255, 255, 31),
            primary: Rgba(156, 210, 247, 56), primary_rim: Rgba(123, 183, 227, 92),
            quiet: Rgba(250, 253, 255, 31), quiet_rim: Rgba(160, 200, 230, 83),
        }
    }
}

pub fn toolbar_glass(theme: &Theme) -> Rgba {
    if light_ink(theme.text) { Rgba(12, 24, 42, 40) } else { Rgba(246, 252, 255, 49) }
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
        assert_eq!(TRAY_TINT, Rgba(221, 243, 255, 38));
        assert_eq!(TRAY_RIM, DOCK_RIM);
        assert_ne!(ISLAND_RIM, DOCK_RIM);
        assert_eq!(DOCK_RIM[0].0, 0.0);
        assert_eq!(DOCK_RIM[DOCK_RIM.len() - 1].0, 1.0);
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

    fn over(Rgba(r, g, b, a): Rgba, Rgba(br, bg, bb, _): Rgba) -> Rgba {
        let mix = |top, bottom| (((top as u32 * a as u32) + (bottom as u32 * (255 - a as u32)) + 127) / 255) as u8;
        Rgba(mix(r, br), mix(g, bg), mix(b, bb), 255)
    }

    fn contrast(a: Rgba, b: Rgba) -> f64 {
        let luma = |Rgba(r, g, b, _)| {
            let linear = |v: u8| {
                let x = f64::from(v) / 255.0;
                if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
        };
        let (a, b) = (luma(a), luma(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn the_native_glass_and_tool_card_keep_the_background_colour_visible() {
        let theme = island_theme(&Theme::default());
        let stops = island_tint_stops(theme.tint);
        assert!(stops.windows(2).all(|s| s[0].0 < s[1].0));
        assert!(stops[0].1.3 > stops[2].1.3, "centre is clearer than the highlight");
        let card = tool_colours(&theme).card;
        let red = over(card, over(stops[2].1, Rgba(244, 74, 82, 255)));
        let blue = over(card, over(stops[2].1, Rgba(64, 112, 239, 255)));
        assert!(red.0 - blue.0 >= 75 && blue.2 - red.2 >= 65, "cards must retain colour from what is behind them");
    }

    #[test]
    fn island_glass_and_its_tool_buttons_have_contrast_over_extremes() {
        let neutral = Theme::default();
        let ocean = Theme { tint: Rgba(11, 37, 59, 184), ..neutral.clone() };
        for original in [&neutral, &ocean] {
            let t = island_theme(original);
            let p = tool_colours(&t);
            assert_eq!(t.accent, original.accent);
            for bg in [Rgba(0, 0, 0, 255), Rgba(255, 255, 255, 255), Rgba(253, 64, 123, 255), Rgba(38, 44, 202, 255), Rgba(41, 249, 177, 255)] {
                let glass = over(island_tint_stops(t.tint)[2].1, bg);
                let card = over(p.card, glass);
                let header = over(toolbar_glass(&t), glass);
                assert!(contrast(t.text, glass) >= 3.2, "{t:?} on bare {bg:?}");
                for body in [card, header] {
                    assert!(contrast(t.text, body) >= 4.5, "{t:?} on {bg:?}");
                    assert!(contrast(t.subtext, body) >= 4.5, "{t:?} over {bg:?}");
                }
                for button in [over(p.primary, card), over(p.quiet, card)] {
                    assert!(contrast(t.text, button) >= 4.5, "{t:?} over {bg:?}");
                }
            }
        }
        assert!(!light_ink(island_theme(&neutral).text));
        let tint = island_theme(&neutral).tint;
        assert!(tint.0 < tint.1 && tint.1 < tint.2 && tint.3 <= 116);
        assert!(light_ink(island_theme(&ocean).text));
        let explicit = Theme { chosen: true, ..neutral };
        assert_eq!(island_theme(&explicit).tint.3, explicit.tint.3);
    }
}
