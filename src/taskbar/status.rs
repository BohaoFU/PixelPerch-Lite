//! Compact, stable-width status typography on the Dock.
use crate::layout::RectF;

/// Exactly five ASCII characters. Copying the time into each bar's paint
/// scene doesn't allocate a string or query the system clock again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DockTime([u8; 5]);

impl DockTime {
    pub fn new(hour: u16, minute: u16) -> Self {
        let (h, m) = ((hour % 24) as u8, (minute % 60) as u8);
        Self([b'0' + h / 10, b'0' + h % 10, b':', b'0' + m / 10, b'0' + m % 10])
    }

    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.0).expect("DockTime always contains ASCII")
    }
}

pub const BATTERY_ICON: f32 = 18.0;
pub const BATTERY_GAP: f32 = 4.0;

/// Three simple aligned shapes: the outline, current charge, and contact.
/// The fill is empty at zero; a very small nonzero charge still reads on a
/// low-DPI display. The rounded outline is painted separately.
pub fn battery_marks(cell: RectF, pct: u8) -> (RectF, RectF, RectF) {
    let body = RectF { x: cell.x + (cell.w - BATTERY_ICON) / 2.0, y: cell.y + (cell.h - 9.0) / 2.0, w: 15.5, h: 9.0 };
    let shell = body.inset(1.9);
    let fill_w = shell.w * f32::from(pct.min(100)) / 100.0;
    let fill = RectF { w: if pct == 0 { 0.0 } else { fill_w.max(0.8) }, ..shell };
    let contact = RectF { x: body.x + body.w + 1.0, y: body.y + 2.6, w: 1.5, h: 3.8 };
    (body, fill, contact)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_clock_is_padded_twenty_four_hour_time_without_seconds() {
        for (hour, minute, text) in [(0, 0, "00:00"), (5, 9, "05:09"), (12, 15, "12:15"), (18, 5, "18:05"), (23, 59, "23:59")] {
            assert_eq!(DockTime::new(hour, minute).as_str(), text);
        }
    }

    #[test]
    fn battery_fill_never_crosses_the_outline_and_shows_low_charge() {
        let cell = RectF { x: 12.0, y: 18.0, w: BATTERY_ICON, h: 32.0 };
        let (body, empty, contact) = battery_marks(cell, 0);
        let (_, low, _) = battery_marks(cell, 1);
        let (_, half, _) = battery_marks(cell, 50);
        let (_, full, _) = battery_marks(cell, 100);
        assert_eq!(empty.w, 0.0);
        assert!(0.0 < low.w && low.w < half.w && half.w < full.w);
        assert!(full.x > body.x && full.x + full.w < body.x + body.w);
        assert_eq!(contact.x + contact.w, cell.x + cell.w);
        assert!((body.y + body.h / 2.0 - contact.y - contact.h / 2.0).abs() < 0.01);
        assert_eq!(full, battery_marks(cell, 255).1);
    }
}
