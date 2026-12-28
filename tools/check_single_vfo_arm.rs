//! Compile-only ARM probe; not a firmware entry point or flash artifact.
//! No bus, timing, power, GPIO, RF, or storage object is created here.
//! The existing hardware adapter requires separately qualified initialization.
//! Function-pointer timing types force actual Spi3Lcd monomorphization without
//! inventing a delay or claiming a qualified clock/panel profile.
#![no_std]
#![forbid(unsafe_code)]

use uv98_display::{Delay, Display};
use uv98_handheld_ui::single_vfo_bridge::{Error, FirstFrame, FirstFrameProgress, PanelWords};
use uv98_lcd_at32::{hardware::Spi3Lcd, BusTiming, TimingPhase};

pub struct CallerTiming(pub fn(TimingPhase));
impl BusTiming for CallerTiming {
    fn wait(&mut self, phase: TimingPhase) {
        (self.0)(phase);
    }
}

pub struct CallerDelay(pub fn(u32));
impl Delay for CallerDelay {
    fn delay_ms(&mut self, milliseconds: u32) {
        (self.0)(milliseconds);
    }
}

pub type HardwareDisplay = Display<Spi3Lcd<CallerTiming>, CallerDelay>;
pub type HardwareFirstFrame<'a> = FirstFrame<'a, Spi3Lcd<CallerTiming>, CallerDelay>;

/// No initialization or I/O; borrow an already qualified display.
pub fn arm_first_frame_begin(display: &mut HardwareDisplay, order: PanelWords) -> HardwareFirstFrame<'_> {
    FirstFrame::new(display, order)
}

/// Materializes the real logical transport + SPI3 implementation on ARM.
/// No executable entry point is supplied and no test invokes this function.
pub fn arm_first_frame_step(frame: &mut HardwareFirstFrame<'_>) -> Result<FirstFrameProgress, Error<uv98_lcd_at32::Error>> {
    frame.step()
}
