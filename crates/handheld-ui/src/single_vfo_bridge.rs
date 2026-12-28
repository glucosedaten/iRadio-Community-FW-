//! Adapter between the isolated single-VFO view and the existing logical LCD
//! stream / receive reports. Not a board driver or a hardware test. No calls
//! to initialize/reset a display, tune RF, enable TX, write storage or GPIO.
//! The caller owns hardware qualification, scheduling and sample provenance.

use crate::single_vfo::{paint_row, RelativeSample, RxObservation, View, HEIGHT, WIDTH};
use uv98_display::{Delay, Display, DisplayBus};

/// Matches the existing runtime report's 100 ms freshness boundary. Age must
/// be measured by the caller's monotonic clock, not invented by this module.
pub const FRESH_SAMPLE_LIMIT_MS: u32 = 100;
/// Bounded work per call. Scheduler may release control between chunks.
pub const MAX_ROWS_PER_CALL: u16 = 8;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BackendPhase {
    Starting,
    Receiving,
    Unavailable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StampedLevel {
    pub frequency_10hz: u32,
    pub age_ms: u32,
    pub sample: RelativeSample,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReceiveEvidence {
    pub phase: BackendPhase,
    /// True only for the ordinary selected VFO, not scan/scope/alternate
    /// context, shortwave, signaling search or TX. False fails closed.
    pub ordinary_vfo: bool,
    /// Backend's applied receive profile, not the UI request. The runtime
    /// must report Receiving after applying it; this is not physical PLL proof.
    pub applied_frequency_10hz: Option<u32>,
    /// The caller must invalidate the previous sample on every context change.
    pub level: Option<StampedLevel>,
}

pub fn apply_receive_evidence(view: &mut View, evidence: ReceiveEvidence) {
    let snapshot = match (evidence.ordinary_vfo, evidence.phase, evidence.applied_frequency_10hz) {
        (true, BackendPhase::Starting, _) => RxObservation::Pending,
        (true, BackendPhase::Receiving, Some(frequency_10hz))
            if frequency_10hz == view.frequency_10hz() => {
                let sample = evidence.level.filter(|s| {
                    s.frequency_10hz == frequency_10hz && s.age_ms < FRESH_SAMPLE_LIMIT_MS
                }).map(|s| s.sample);
                RxObservation::Confirmed { frequency_10hz, sample }
            }
        _ => RxObservation::Unavailable,
    };
    view.observe(snapshot);
}

/// Color mapping is explicit; never infer physical color order from dimensions
/// or silently change MADCTL/GPIO. The eventual board adapter selects it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PanelWords {
    Rgb565,
    Bgr565,
}

const fn panel_word(word: u16, order: PanelWords) -> u16 {
    match order {
        PanelWords::Rgb565 => word,
        PanelWords::Bgr565 =>
            (word & 0x07e0) | ((word & 0xf800) >> 11) | ((word & 0x001f) << 11),
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error<E> {
    WrongDimensions,
    InvalidRowRange,
    Display(uv98_display::Error<E>),
}

/// Paint a bounded half-open range on an ALREADY initialized portrait display.
/// Validation precedes all bus access. The caller owns the next chunk and
/// retries/recovery; bus errors propagate, no blind initialization or retry.
/// Only one 480-byte pixel row is retained. The driver owns any staging buffer.
pub fn write_rows<B: DisplayBus, D: Delay>(
    display: &mut Display<B, D>,
    view: View,
    first: u16,
    end: u16,
    order: PanelWords,
) -> Result<(), Error<B::Error>> {
    if usize::from(display.width()) != WIDTH || usize::from(display.height()) != HEIGHT {
        return Err(Error::WrongDimensions);
    }
    if first >= end || usize::from(end) > HEIGHT || end - first > MAX_ROWS_PER_CALL {
        return Err(Error::InvalidRowRange);
    }
    display.begin_window(0, first, WIDTH as u16, end - first).map_err(Error::Display)?;
    let mut row = [0u16; WIDTH];
    for y in first..end {
        // The entire range was validated before opening the window.
        let _ = paint_row(view, usize::from(y), &mut row);
        if order == PanelWords::Bgr565 {
            for word in &mut row { *word = panel_word(*word, order); }
        }
        display.write_pixels(&row).map_err(Error::Display)?;
    }
    display.finish_pixels().map_err(Error::Display)
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use self::std::vec::Vec;
    use crate::single_vfo::RxStatus;

    #[derive(Default)]
    struct Bus {
        commands: Vec<u8>,
        rows: usize,
        pixels: Vec<u16>,
        resets: usize,
        flushes: usize,
        fail_row: Option<usize>,
    }

    impl DisplayBus for Bus {
        type Error = u8;
        fn reset(&mut self, _: bool) -> Result<(), u8> { self.resets += 1; Ok(()) }
        fn command(&mut self, cmd: u8) -> Result<(), u8> { self.commands.push(cmd); Ok(()) }
        fn data(&mut self, _: &[u8]) -> Result<(), u8> { Ok(()) }
        fn queue_pixels_rgb565(&mut self, pixels: &[u16]) -> Result<(), u8> {
            self.rows += 1;
            if self.fail_row == Some(self.rows) { return Err(7); }
            self.pixels.extend_from_slice(pixels);
            Ok(())
        }
        fn flush_pixels(&mut self) -> Result<(), u8> { self.flushes += 1; Ok(()) }
    }
    struct NoDelay;
    impl Delay for NoDelay {
        fn delay_ms(&mut self, _: u32) {}
    }

    fn level(frequency_10hz: u32, age_ms: u32) -> StampedLevel {
        StampedLevel { frequency_10hz, age_ms, sample: RelativeSample { raw:160, floor:100 } }
    }

    #[test]
    fn applied_receive_and_fresh_sample_are_separate_from_request() {
        let mut view = View::preview();
        let freq = view.frequency_10hz();
        let mut evidence = ReceiveEvidence { phase: BackendPhase::Starting,
            ordinary_vfo: true, applied_frequency_10hz: Some(freq), level: Some(level(freq,0)) };
        apply_receive_evidence(&mut view, evidence);
        assert_eq!(view.rx_status(), RxStatus::Pending);
        assert_eq!(view.needle(), None);
        evidence.phase = BackendPhase::Receiving;
        apply_receive_evidence(&mut view, evidence);
        assert_eq!(view.rx_status(), RxStatus::Confirmed);
        assert_eq!(view.needle(), Some(255));
        evidence.applied_frequency_10hz = Some(freq+1);
        apply_receive_evidence(&mut view, evidence);
        assert_eq!(view.rx_status(), RxStatus::Unavailable);
        assert_eq!(view.needle(), None);
        evidence.applied_frequency_10hz = None;
        apply_receive_evidence(&mut view, evidence);
        assert_eq!(view.rx_status(), RxStatus::Unavailable);
    }

    #[test]
    fn stale_alternate_and_unavailable_reports_clear_previous_needle() {
        let mut view = View::preview();
        let freq = view.frequency_10hz();
        let mut evidence = ReceiveEvidence { phase: BackendPhase::Receiving,
            ordinary_vfo: true, applied_frequency_10hz: Some(freq), level: Some(level(freq,99)) };
        apply_receive_evidence(&mut view, evidence);
        assert_eq!(view.needle(), Some(255));
        evidence.level = Some(level(freq,100));
        apply_receive_evidence(&mut view, evidence);
        assert_eq!(view.rx_status(),RxStatus::Confirmed);
        assert_eq!(view.needle(),None);
        evidence.level = Some(level(freq+1,0));
        apply_receive_evidence(&mut view, evidence);
        assert_eq!(view.needle(),None);
        evidence.level = Some(level(freq,0));
        evidence.ordinary_vfo = false;
        apply_receive_evidence(&mut view, evidence);
        assert_eq!(view.rx_status(),RxStatus::Unavailable);
        assert_eq!(view.needle(),None);
        evidence.ordinary_vfo = true;
        evidence.phase = BackendPhase::Unavailable;
        apply_receive_evidence(&mut view,evidence);
        assert_eq!(view.rx_status(),RxStatus::Unavailable);
    }

    #[test]
    fn wrong_geometry_range_and_uninitialized_display_do_not_touch_bus() {
        let view = View::preview();
        let mut landscape = Display::new(Bus::default(), NoDelay);
        assert_eq!(write_rows(&mut landscape,view,0,1,PanelWords::Rgb565),Err(Error::WrongDimensions));
        let (bus,_) = landscape.into_parts();
        assert!(bus.commands.is_empty() && bus.resets == 0);
        let mut portrait = Display::new_portrait(Bus::default(), NoDelay);
        for (start,end) in [(0,0),(2,1),(319,321),(0,9)] {
            assert_eq!(write_rows(&mut portrait,view,start,end,PanelWords::Rgb565),Err(Error::InvalidRowRange));
        }
        assert_eq!(write_rows(&mut portrait,view,0,1,PanelWords::Rgb565),
                   Err(Error::Display(uv98_display::Error::NotInitialized)));
        let (bus,_) = portrait.into_parts();
        assert!(bus.commands.is_empty() && bus.resets == 0 && bus.rows == 0);
    }

    #[test]
    fn valid_chunk_matches_actual_row_painter_and_closes_window() {
        let mut portrait = Display::new_portrait(Bus::default(), NoDelay);
        portrait.initialize().unwrap(); // Mock bus only.
        let view = View::preview();
        write_rows(&mut portrait, view, 71, 79, PanelWords::Rgb565).unwrap();
        assert_eq!(portrait.remaining_pixels(),0);
        let (bus,_) = portrait.into_parts();
        assert_eq!(bus.rows, 8);
        assert_eq!(bus.pixels.len(),8*WIDTH);
        assert_eq!(&bus.commands[bus.commands.len()-3..], &[0x2a,0x2b,0x2c]);
        assert_eq!(bus.flushes,1);
        let mut row = [0;WIDTH];
        for i in 0..8 {
            assert!(paint_row(view,71+i,&mut row));
            assert_eq!(&bus.pixels[i*WIDTH..(i+1)*WIDTH], &row);
        }
    }

    #[test]
    fn explicitly_selected_word_order_swaps_only_red_blue() {
        assert_eq!(panel_word(0xf800, PanelWords::Bgr565),0x001f);
        assert_eq!(panel_word(0x001f, PanelWords::Bgr565),0xf800);
        assert_eq!(panel_word(0x07e0, PanelWords::Bgr565),0x07e0);
        let mut p = Display::new_portrait(Bus::default(), NoDelay);
        p.initialize().unwrap();
        write_rows(&mut p, View::preview(),71,72,PanelWords::Bgr565).unwrap();
        let (bus,_) = p.into_parts();
        let mut row = [0;WIDTH];
        paint_row(View::preview(),71,&mut row);
        assert_eq!(bus.pixels.len(),WIDTH);
        assert!(bus.pixels.iter().zip(row).all(|(&actual, logical)|
            actual == panel_word(logical,PanelWords::Bgr565)));
    }

    #[test]
    fn transport_failure_propagates_without_retry_or_reset() {
        let mut p = Display::new_portrait(Bus { fail_row:Some(2),..Bus::default() },NoDelay);
        p.initialize().unwrap();
        assert_eq!(write_rows(&mut p,View::preview(),0,3,PanelWords::Rgb565),
                   Err(Error::Display(uv98_display::Error::Bus(7))));
        assert!(!p.is_initialized());
        let (bus,_) = p.into_parts();
        assert_eq!(bus.rows,2);
        assert_eq!(bus.pixels.len(),WIDTH);
        assert_eq!(bus.resets,3); // Initialization only, no automatic recovery.
        assert_eq!(bus.flushes,0);
    }
}
