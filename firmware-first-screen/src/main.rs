//! Experimental standalone display-only link candidate. NOT flash-qualified.
//! Reuses the existing reference diagnostic startup and RF shutdown/readback
//! before LCD construction. No operational radio runtime, tune, TX, keypad,
//! NOR, settings writer, watchdog arming or firmware export is provided.
//! Target PCB, loader/physical erase boundaries and RF electrical state are
//! not established by this source, a successful link, or GPIO readback.
#![no_std]
#![no_main]

use core::{num::NonZeroU32, panic::PanicInfo, sync::atomic::{AtomicU32, Ordering}};
use cortex_m_rt::entry;
use uv98_boot_log::{Frame, Logger, hardware::{RawMmio, TxLogger}};
use uv98_diag_startup::hardware as startup;
use uv98_display::{Display, DisplayBus};
use uv98_handheld_ui::single_vfo_bridge::{FirstFrame, FirstFrameProgress, PanelWords};

#[path = "../../firmware/src/stage0_vectors.rs"]
mod reference_vectors;
mod present;

// Keep the diagnostic terminal path stackless before RAM is initialized.
core::arch::global_asm!(
    ".syntax unified",
    ".thumb",
    ".section .text.FirstScreenExceptions, \"ax\", %progbits",
    ".global HardFault",
    ".type HardFault, %function",
    ".thumb_func",
    "HardFault:",
    "b __diag_terminal_fail_stop",
    ".size HardFault, . - HardFault",
    ".global DefaultHandler",
    ".type DefaultHandler, %function",
    ".thumb_func",
    "DefaultHandler:",
    "b __diag_terminal_fail_stop",
    ".size DefaultHandler, . - DefaultHandler",
);

#[used]
#[no_mangle]
pub static UV98_FIRST_SCREEN_STATUS: AtomicU32 = AtomicU32::new(0);

fn mark(code: u32) {
    UV98_FIRST_SCREEN_STATUS.store(code, Ordering::Relaxed);
}

#[cold]
#[inline(never)]
fn stop(code: u32) -> ! {
    mark(code);
    // Same terminal contract as the diagnostic firmware: abandon all owners,
    // execute best-effort identity-gated low/shutdown before wired log.
    let _ = unsafe { startup::terminal_radio_off_requests() };
    let mut log = Logger::new(unsafe { RawMmio::new() });
    let _ = log.configure_for_current_clock();
    let _ = log.emit(Frame::new(code, [0; 3]));
    unsafe { startup::terminal_fail_stop() }
}

fn require<T, E>(result: Result<T, E>, code: u32) -> T {
    match result { Ok(value) => value, Err(_) => stop(code) }
}

fn feed() {
    // Successful diagnostic startup is a precondition. Never arm a watchdog.
    require(unsafe { startup::feed_watchdog() }, 0xE501)
}

struct Timing;
impl Timing {
    fn wait_us<const US: u32>(&mut self) {
        // Same checked nominal runtime and conservative delay upper bound
        // as the related diagnostic source. Not an oscillator measurement.
        const { assert!(uv98_clock_profile::CORE_UPPER_HZ % 1_000_000 == 0) };
        cortex_m::asm::delay((uv98_clock_profile::CORE_UPPER_HZ / 1_000_000) * US);
    }
}
impl uv98_display::Delay for Timing {
    fn delay_ms(&mut self, ms: u32) {
        for _ in 0..ms { feed(); self.wait_us::<1000>(); }
    }
}
impl uv98_lcd_at32::BusTiming for Timing {
    fn wait(&mut self, _: uv98_lcd_at32::TimingPhase) { self.wait_us::<1>(); }
}
impl uv98_rf_bus::Delay for Timing {
    fn wait(&mut self, _: uv98_rf_bus::Phase) { self.wait_us::<10>(); }
}

/// Reuse the existing pattern of servicing the inherited watchdog between
/// bounded transfers. There is deliberately no DMA or retry in this probe.
struct Serviced<B>(B);
impl<B: DisplayBus> DisplayBus for Serviced<B> {
    type Error = B::Error;
    fn reset(&mut self, value: bool) -> Result<(), Self::Error> {
        feed(); self.0.reset(value)
    }
    fn command(&mut self, cmd: u8) -> Result<(), Self::Error> {
        feed(); self.0.command(cmd)
    }
    fn data(&mut self, data: &[u8]) -> Result<(), Self::Error> {
        feed(); self.0.data(data)
    }
    fn pixels_rgb565(&mut self, pixels: &[u16]) -> Result<(), Self::Error> {
        feed(); self.0.pixels_rgb565(pixels)
    }
    fn queue_pixels_rgb565(&mut self, pixels: &[u16]) -> Result<(), Self::Error> {
        feed(); self.0.queue_pixels_rgb565(pixels)
    }
    fn flush_pixels(&mut self) -> Result<(), Self::Error> {
        feed(); self.0.flush_pixels()
    }
}

fn event(log: &mut TxLogger, code: u32, details: [u32; 3]) {
    mark(code);
    let _ = log.emit(Frame::new(code, details));
}

#[entry]
fn main() -> ! {
    // This is the existing guarded diagnostic bootstrap, not a bypass of
    // the read-only Stage0 or a proof that this physical unit is compatible.
    {
        let mut log = Logger::new(unsafe { RawMmio::new() });
        let _ = log.configure_for_current_clock();
        mark(0x210);
        let _ = log.emit(Frame::new(0x210, [0; 3]));
        require(unsafe { startup::early_quiesce() }, 0xE502);
        let clocks = unsafe { startup::initialize() };
        let _ = log.configure_for_current_clock();
        require(clocks, 0xE503);
        mark(0x211);
        let _ = log.emit(Frame::new(0x211, [0; 3]));
    }

    let mut p = at32f4xx_pac::at32f423::Peripherals::take().unwrap_or_else(|| stop(0xE504));
    let pins = uv98_board_pins::BoardPins::split(p.GPIOA, p.GPIOB, p.GPIOC, p.GPIOD);
    let rf = pins.reserved.with_rf(p.GPIOF);
    let diagnostic = rf.reserved.with_diagnostic(rf.control);
    let cable = diagnostic.reserved.with_boot_log();
    let mut log = require(TxLogger::new_radio(p.USART6, cable.tx, uv98_clock_profile::APB2_HZ), 0xE505);

    // All three drivers inherit the *same* reference takeover preconditions
    // as the diagnostic firmware. Hardware compatibility remains unproven.
    let mut control = unsafe { uv98_diag_quiesce::hardware::Control::from_early_low_requests(
        diagnostic.control, &mut p.CRM) };
    let mut primary = unsafe { uv98_rf_at32::hardware::PrimaryPins::from_diagnostic_takeover(
        rf.primary, &mut p.CRM) }.into_bus(Timing);
    let mut secondary = unsafe { uv98_rf_at32::hardware::SecondaryPins::from_diagnostic_takeover(
        rf.secondary, &mut p.CRM) }.into_bus(Timing);
    let mut shutdown = require(uv98_diag_quiesce::Shutdown::new(
        &mut primary, &mut secondary, &mut control), 0xE506);
    require(shutdown.run_once(), 0xE507);
    event(&mut log, 0x212, [0; 3]);

    // No NOR, keypad, audio, RX-runtime, TX request or persistent storage
    // object is created. The display is constructed only after successful
    // RF shutdown readback; use the conservative historical Mode0/Div8.
    let lcd = unsafe { uv98_lcd_at32::hardware::Spi3Lcd::from_quiescent(
        p.SPI3, pins.lcd, &mut p.CRM,
        uv98_lcd_at32::Config {
            divider: uv98_lcd_at32::Divider::Div8,
            mode: uv98_lcd_at32::Mode::Mode0,
            poll_budget: NonZeroU32::new(10_000).unwrap(),
        }, Timing) };
    let mut display = Display::new_portrait(Serviced(lcd), Timing);
    require(display.initialize(), 0xE508);
    require(shutdown.verify_off(), 0xE509);
    event(&mut log, 0x213, [0; 3]);

    // Preserve the established logical RGB565 stream convention in this
    // candidate. Actual panel color order remains a physical test criterion.
    let mut frame = FirstFrame::new(&mut display, PanelWords::Rgb565);
    let shown = present::present(
        uv98_handheld_ui::single_vfo::HEIGHT as u16,
        uv98_handheld_ui::single_vfo_bridge::MAX_ROWS_PER_CALL,
        |action| {
            use present::{Action, Reply};
            match action {
                Action::VerifyOff => shutdown.verify_off()
                    .map(|_| Reply::Ack).map_err(|_| 0xE50A),
                Action::PaintChunk => frame.step().map(|progress| match progress {
                    FirstFrameProgress::Drawing { completed_rows } => Reply::Drawing(completed_rows),
                    FirstFrameProgress::Complete => Reply::Complete,
                    FirstFrameProgress::Failed => Reply::Failed,
                }).map_err(|_| 0xE50B),
                Action::Service => { feed(); Ok(Reply::Ack) }
                Action::EnableBacklight => shutdown.set_backlight(true)
                    .map(|_| Reply::Ack).map_err(|_| 0xE50E),
            }
        },
    );
    match shown {
        Ok(()) => {}
        Err(present::Error::Port(code)) => stop(code),
        Err(_) => stop(0xE50C),
    }
    event(&mut log, 0x214, [240, 320, 0]);
    // Stay in a bounded polling loop, no receiver or PTT handling. The
    // frequency on screen is explicitly pending, not an actual tuned RF.
    loop {
        feed();
        require(shutdown.verify_off(), 0xE50F);
        cortex_m::asm::delay(uv98_clock_profile::CORE_UPPER_HZ / 100);
    }
}

#[panic_handler]
fn panic(_: &PanicInfo<'_>) -> ! { stop(0xE5FF) }
