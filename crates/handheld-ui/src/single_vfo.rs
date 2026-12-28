//! Isolated first single-VFO screen model and bounded RGB565 row painter.
//! No hardware, tuning, transmit, storage, clock or LCD access. The eventual
//! adapter must provide qualified receive observations and native panel order.
//! A preview frequency is a label, NOT a command or a live RF readback.

use crate::meter::receive_needle_position;

pub const WIDTH: usize = 240;
pub const HEIGHT: usize = 320;
/// 144.50000 MHz in 10 Hz display units; preview only.
pub const EXAMPLE_FREQUENCY_10HZ: u32 = 14_450_000;
pub const MAX_DISPLAY_10HZ: u32 = 99_999_999;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RelativeSample {
    pub raw: u16,
    pub floor: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RxObservation {
    Pending,
    Unavailable,
    /// The caller must only supply this after a qualified backend confirms
    /// the actual tuned RX context. A request/key press is not confirmation.
    Confirmed { frequency_10hz: u32, sample: Option<RelativeSample> },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RxStatus {
    Pending,
    Unavailable,
    Confirmed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct View {
    frequency_10hz: u32,
    rx: RxStatus,
    needle: Option<u8>,
}

impl View {
    pub const fn preview() -> Self {
        Self { frequency_10hz: EXAMPLE_FREQUENCY_10HZ, rx: RxStatus::Pending, needle: None }
    }

    /// Validate only the representable display range, not a radio band plan.
    pub const fn proposed(frequency_10hz: u32) -> Option<Self> {
        if frequency_10hz == 0 || frequency_10hz > MAX_DISPLAY_10HZ {
            None
        } else {
            Some(Self { frequency_10hz, rx: RxStatus::Pending, needle: None })
        }
    }

    pub const fn frequency_10hz(self) -> u32 { self.frequency_10hz }
    pub const fn rx_status(self) -> RxStatus { self.rx }
    pub const fn needle(self) -> Option<u8> { self.needle }

    /// Replace the previous observation completely: no stale reading survives
    /// a failed, unavailable, mismatched or unconfirmed receive snapshot.
    pub fn observe(&mut self, snapshot: RxObservation) {
        self.needle = None;
        self.rx = match snapshot {
            RxObservation::Pending => RxStatus::Pending,
            RxObservation::Unavailable => RxStatus::Unavailable,
            RxObservation::Confirmed { frequency_10hz, sample }
                if frequency_10hz == self.frequency_10hz => {
                    self.needle = sample.and_then(|s| receive_needle_position(Some(s.raw), s.floor));
                    RxStatus::Confirmed
                }
            RxObservation::Confirmed { .. } => RxStatus::Unavailable,
        };
    }
}

/// Eight digits (three whole MHz + five fractional); decimal rendered apart.
pub fn frequency_digits(mut frequency_10hz: u32) -> Option<[u8; 8]> {
    if frequency_10hz == 0 || frequency_10hz > MAX_DISPLAY_10HZ { return None; }
    let mut digits = [0; 8];
    for digit in digits.iter_mut().rev() {
        *digit = (frequency_10hz % 10) as u8;
        frequency_10hz /= 10;
    }
    Some(digits)
}

// Logical RGB565 colors, not a verified physical panel BGR setting.
const BG: u16 = 0x0022;
const CARD: u16 = 0x0864;
const BORDER: u16 = 0x1374;
const CYAN: u16 = 0x4eff;
const WHITE: u16 = 0xe7ff;
const MUTED: u16 = 0x8c74;
const GOLD: u16 = 0xfda0;
const NEEDLE: u16 = 0xff20;
const GOOD: u16 = 0x4eab;
const DIM_SEGMENT: u16 = 0x10c6;

type Point = (i16, i16);
const PIVOT: Point = (120, 236);
const ARC: [Point; 11] = [
    (28, 206), (41, 183), (58, 166), (77, 155), (99, 148),
    (120, 146), (141, 148), (163, 155), (182, 166), (199, 183), (212, 206),
];

fn inset(p: Point, percent: i32) -> Point {
    let x = i32::from(PIVOT.0) + (i32::from(p.0 - PIVOT.0) * percent) / 100;
    let y = i32::from(PIVOT.1) + (i32::from(p.1 - PIVOT.1) * percent) / 100;
    (x as i16, y as i16)
}

/// Piecewise linear arc approximation; 256 integer positions, no trig/heap.
fn needle_tip(position: u8) -> Point {
    let scaled = u16::from(position) * 10;
    let index = usize::from(scaled / 255);
    if index == 10 { return inset(ARC[10], 86); }
    let fraction = i32::from(scaled % 255);
    let a = ARC[index];
    let b = ARC[index + 1];
    let x = i32::from(a.0) + i32::from(b.0 - a.0) * fraction / 255;
    let y = i32::from(a.1) + i32::from(b.1 - a.1) * fraction / 255;
    inset((x as i16, y as i16), 86)
}

fn rect(row: &mut [u16; WIDTH], y: usize, x: usize, top: usize,
        w: usize, h: usize, color: u16) {
    if y < top || y >= top.saturating_add(h) { return; }
    let begin = x.min(WIDTH);
    let end = x.saturating_add(w).min(WIDTH);
    if begin < end { row[begin..end].fill(color); }
}

fn frame(row: &mut [u16; WIDTH], y: usize, x: usize, top: usize, w: usize, h: usize) {
    rect(row, y, x, top, w, h, CARD);
    rect(row, y, x, top, w, 1, BORDER);
    rect(row, y, x, top + h - 1, w, 1, BORDER);
    rect(row, y, x, top, 1, h, BORDER);
    rect(row, y, x + w - 1, top, 1, h, BORDER);
}

// Minimal label glyphs; all labels are ASCII in this research UI. Five columns
// and seven rows, 2x scaling for legibility. No full-size bitmap assets.
fn glyph(c: u8) -> [u8; 7] {
    match c {
        b'A' => [14,17,17,31,17,17,17], b'C' => [14,17,16,16,16,17,14],
        b'D' => [30,17,17,17,17,17,30], b'E' => [31,16,16,30,16,16,31],
        b'F' => [31,16,16,30,16,16,16], b'G' => [14,17,16,23,17,17,15],
        b'H' => [17,17,17,31,17,17,17], b'I' => [31,4,4,4,4,4,31],
        b'K' => [17,18,20,24,20,18,17], b'L' => [16,16,16,16,16,16,31],
        b'M' => [17,27,21,21,17,17,17], b'N' => [17,25,21,19,17,17,17],
        b'O' => [14,17,17,17,17,17,14], b'P' => [30,17,17,30,16,16,16],
        b'R' => [30,17,17,30,20,18,17], b'S' => [15,16,16,14,1,1,30],
        b'T' => [31,4,4,4,4,4,4], b'U' => [17,17,17,17,17,17,14],
        b'V' => [17,17,17,17,17,10,4], b'W' => [17,17,17,21,21,21,10],
        b'X' => [17,17,10,4,10,17,17], b'Y' => [17,17,10,4,4,4,4],
        b'Z' => [31,1,2,4,8,16,31], b'/' => [1,2,2,4,8,8,16],
        _ => [0; 7],
    }
}

fn text(row: &mut [u16; WIDTH], y: usize, x: usize, top: usize, label: &[u8], color: u16) {
    if y < top || y >= top + 14 { return; }
    let line = (y - top) / 2;
    for (i, &c) in label.iter().enumerate() {
        let bits = glyph(c)[line];
        for col in 0..5 {
            if bits & (1 << (4 - col)) != 0 {
                rect(row, y, x + i * 12 + col * 2, y, 2, 1, color);
            }
        }
    }
}

const DIGITS: [u8; 10] = [0x3f,0x06,0x5b,0x4f,0x66,0x6d,0x7d,0x07,0x7f,0x6f];
const SEGMENTS: [(usize,usize,usize,usize); 7] = [
    (4,0,14,4),(18,4,4,18),(18,26,4,18),(4,44,14,4),
    (0,26,4,18),(0,4,4,18),(4,22,14,4),
];

fn digit(row: &mut [u16; WIDTH], y: usize, x: usize, top: usize, value: u8) {
    let mask = DIGITS[usize::from(value)];
    for (i, &(dx, dy, w, h)) in SEGMENTS.iter().enumerate() {
        let ink = if mask & (1 << i) != 0 { CYAN } else { DIM_SEGMENT };
        rect(row, y, x + dx, top + dy, w, h, ink);
    }
}

fn line_row(row: &mut [u16; WIDTH], y: usize, a: Point, b: Point, color: u16) {
    let y = y as i16;
    if y < a.1.min(b.1) || y > a.1.max(b.1) { return; }
    let (mut x0, mut y0) = a;
    let (x1, y1) = b;
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut error = dx + dy;
    loop {
        if y0 == y && x0 >= 0 && (x0 as usize) < WIDTH {
            row[x0 as usize] = color;
        }
        if x0 == x1 && y0 == y1 { break; }
        let e2 = 2 * error;
        if e2 >= dy { error += dy; x0 += sx; }
        if e2 <= dx { error += dx; y0 += sy; }
    }
}

/// Paint exactly one logical scanline, or leave it unchanged if out of range.
/// The view consumes only caller-owned 480-byte row storage. No physical LCD
/// calls, no frame buffer, no RF control, and no TX qualification claim.
pub fn paint_row(view: View, y: usize, row: &mut [u16; WIDTH]) -> bool {
    if y >= HEIGHT { return false; }
    row.fill(BG);
    text(row,y,12,10,b"ROCKY RF",CYAN);
    text(row,y,166,10,b"VFO A",WHITE);
    rect(row,y,10,31,220,1,BORDER);
    frame(row,y,8,42,224,91);
    let status: &[u8] = if view.rx == RxStatus::Confirmed { b"RX TUNED" } else { b"PRESET" };
    text(row,y,16,49,status,if view.rx == RxStatus::Confirmed { GOOD } else { MUTED });
    text(row,y,184,49,b"MHZ",MUTED);
    if let Some(digits) = frequency_digits(view.frequency_10hz) {
        for (i, value) in digits.into_iter().enumerate() {
            digit(row,y,14 + i * 26 + if i >= 3 { 10 } else { 0 },71,value);
        }
        rect(row,y,91,112,5,5,CYAN);
    }
    frame(row,y,8,140,224,113);
    // Relative scale only: no dBm/S-unit labels until actual calibration.
    for i in 0..ARC.len() {
        let a = ARC[i];
        let b = inset(a, if i % 2 == 0 { 84 } else { 91 });
        let ink = if i >= 8 { GOLD } else { MUTED };
        line_row(row,y,a,b,ink);
        if i + 1 < ARC.len() { line_row(row,y,a,ARC[i+1],BORDER); }
    }
    if let Some(position) = view.needle {
        line_row(row,y,PIVOT,needle_tip(position),NEEDLE);
        rect(row,y,117,233,7,7,NEEDLE);
    }
    text(row,y,23,224,b"LOW",MUTED);
    text(row,y,176,224,b"HIGH",MUTED);
    text(row,y,60,258,b"SIGNAL REL",CYAN);
    let rx_label: &[u8] = match (view.rx, view.needle) {
        (RxStatus::Confirmed, Some(_)) => b"RX DATA",
        (RxStatus::Confirmed, None) => b"NO RX DATA",
        (RxStatus::Pending, _) => b"RX WAIT",
        (RxStatus::Unavailable, _) => b"RX N/A",
    };
    text(row,y,16,280,rx_label,if view.needle.is_some() { GOOD } else { MUTED });
    // UI development state only; cannot establish physical PA inhibition.
    text(row,y,60,301,b"TX NOT READY",GOLD);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_frequency_and_invalid_display_range() {
        let v = View::preview();
        assert_eq!(v.frequency_10hz(), 14_450_000);
        assert_eq!(frequency_digits(v.frequency_10hz()), Some([1,4,4,5,0,0,0,0]));
        assert_eq!(v.rx_status(), RxStatus::Pending);
        assert_eq!(v.needle(), None);
        assert!(View::proposed(0).is_none());
        assert!(View::proposed(MAX_DISPLAY_10HZ + 1).is_none());
        assert_eq!(frequency_digits(MAX_DISPLAY_10HZ), Some([9;8]));
    }

    #[test]
    fn confirmed_matching_observation_only_and_stale_sample_cleared() {
        let mut v = View::preview();
        let sample = Some(RelativeSample { raw:160, floor:100 });
        v.observe(RxObservation::Confirmed { frequency_10hz: v.frequency_10hz(), sample });
        assert_eq!(v.rx_status(),RxStatus::Confirmed);
        assert_eq!(v.needle(), Some(255));
        v.observe(RxObservation::Confirmed { frequency_10hz: v.frequency_10hz()+1, sample });
        assert_eq!(v.rx_status(),RxStatus::Unavailable);
        assert_eq!(v.needle(),None);
        v.observe(RxObservation::Confirmed { frequency_10hz: v.frequency_10hz(),
            sample: Some(RelativeSample { raw:512, floor:0 }) });
        assert_eq!(v.rx_status(),RxStatus::Confirmed);
        assert_eq!(v.needle(),None);
        v.observe(RxObservation::Confirmed { frequency_10hz: v.frequency_10hz(), sample });
        assert_eq!(v.needle(), Some(255));
        v.observe(RxObservation::Unavailable);
        assert_eq!(v.rx_status(),RxStatus::Unavailable);
        assert_eq!(v.needle(),None);
        v.observe(RxObservation::Pending);
        assert_eq!(v.rx_status(),RxStatus::Pending);
        assert_eq!(v.needle(),None);
    }

    #[test]
    fn bounded_screen_storage() {
        assert_eq!(core::mem::size_of::<[u16; WIDTH]>(), 480);
        assert!(core::mem::size_of::<View>() <= 16);
    }

    #[test]
    fn full_preview_has_no_fake_needle_and_outside_rows_are_untouched() {
        let mut row = [0u16; WIDTH];
        for y in 0..HEIGHT {
            assert!(paint_row(View::preview(),y,&mut row));
            assert!(!row.contains(&NEEDLE));
        }
        row.fill(1234);
        assert!(!paint_row(View::preview(),HEIGHT,&mut row));
        assert_eq!(row,[1234;WIDTH]);
    }

    #[test]
    fn all_needle_positions_stay_inside_relative_meter() {
        let mut previous_x = 0;
        for value in 0..=u8::MAX {
            let (x,y) = needle_tip(value);
            assert!(x >= previous_x && (9..231).contains(&x));
            assert!((141..236).contains(&y));
            previous_x=x;
        }
    }

    #[test]
    fn change_in_confirmed_level_only_affects_meter_rows() {
        let mut low = View::preview();
        low.observe(RxObservation::Confirmed { frequency_10hz: low.frequency_10hz(),
            sample: Some(RelativeSample { raw:104, floor:100 }) });
        let mut high=low;
        high.observe(RxObservation::Confirmed { frequency_10hz: high.frequency_10hz(),
            sample: Some(RelativeSample { raw:160, floor:100 }) });
        let (mut a,mut b)=([0;WIDTH],[0;WIDTH]);
        let mut different=0;
        let mut needle_pixels=0;
        for y in 0..HEIGHT {
            paint_row(low,y,&mut a); paint_row(high,y,&mut b);
            needle_pixels+=b.iter().filter(|&&c|c==NEEDLE).count();
            if a!=b {
                assert!((140..253).contains(&y));
                different+=1;
            }
        }
        assert!(different>0 && needle_pixels>0);
    }
}
