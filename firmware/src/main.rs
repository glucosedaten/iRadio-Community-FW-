//! Build-only Cortex-M4 startup exercise, not a radio firmware release.
//!
//! The pre-RAM assembly hook is unchanged. The post-RAM gate only observes
//! already-described reference registers and stops on mismatches. It never
//! configures board clocks, GPIOs, LCD, RF, storage or serial drivers.
//! This executable must not be flashed until board bring-up and recovery are qualified.
#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::sync::atomic::{AtomicU32, Ordering};
use cortex_m_rt::entry;

mod clock_observe;
mod startup_context;
mod startup_dma;
mod startup_gate;
mod startup_nvic;
mod startup_peripherals;
mod stage0_vectors;

use startup_gate::{ClockCheck, ContextCheck, Probe, Status, WatchdogCheck};

// cortex-m-rt calls __pre_init from Reset before .data/.bss initialization.
// Keep this hook assembly-only: no Rust, stack, RAM, constants or MMIO.
core::arch::global_asm!(include_str!("pre_init.s"));

/// Research status in ordinary application RAM, not persistent radio storage.
/// Low 16 bits: Status; bits 16..23: 0=unknown, 1=stock48, 2=runtime150, 3=loader24.
/// No status asserts physical board qualification or that TX is inactive.
/// This is not a display/UART output and must not be used as flash permission.
#[used]
#[no_mangle]
pub static UV98_STAGE0_STATUS: AtomicU32 = AtomicU32::new(0);

struct Stage0Probe {
    clock_tag: u32,
}

impl Probe for Stage0Probe {
    fn record(&mut self, status: Status) {
        UV98_STAGE0_STATUS.store((self.clock_tag << 16) | status as u32, Ordering::Relaxed);
    }

    fn context(&mut self) -> ContextCheck {
        use startup_context::Context;
        match startup_context::observe() {
            Context::PrivilegedThreadMspInterruptsMasked => ContextCheck::Accepted,
            Context::HandlerMode => ContextCheck::HandlerMode,
            Context::UnprivilegedOrPsp => ContextCheck::UnprivilegedOrPsp,
            Context::InterruptsNotMasked => ContextCheck::InterruptsUnmasked,
        }
    }

    fn clock(&mut self) -> ClockCheck {
        use clock_observe::{ClockProfile, Observation};
        // Safety still requires the related AT32F423 system memory map.
        // A software identity observation cannot itself prove the board.
        match unsafe { clock_observe::read_profile() } {
            Observation::Profile(ClockProfile::Stock48Mhz) => {
                self.clock_tag = 1;
                ClockCheck::Stock48
            }
            Observation::Profile(ClockProfile::Loader24Mhz) => {
                self.clock_tag = 3;
                ClockCheck::Loader24
            }
            Observation::Profile(ClockProfile::Runtime150Mhz) => {
                self.clock_tag = 2;
                ClockCheck::Runtime150
            }
            Observation::Profile(ClockProfile::Unknown) => ClockCheck::UnknownProfile,
            Observation::UnsupportedMcu => ClockCheck::UnsupportedMcu,
            Observation::UnstableRegisters => ClockCheck::UnstableRegisters,
        }
    }

    fn inherited_interrupts(&mut self) -> bool {
        let state = unsafe { startup_nvic::observe() };
        state.status() == startup_nvic::InventoryStatus::ExternalIrqStatePresent
            || state.active_exception() != 0
            || state.pending_exception() != 0
            || state.systick_pending()
    }

    fn dma_channel_enabled(&mut self) -> bool {
        use startup_dma::ChannelState;
        let state = unsafe { startup_dma::observe() };
        state.dma1.state() == ChannelState::ChannelEnabled
            || state.dma2.state() == ChannelState::ChannelEnabled
    }

    fn watchdogs(&mut self) -> WatchdogCheck {
        use startup_peripherals::{IndependentWatchdogState, WindowWatchdogState};
        let state = unsafe { startup_peripherals::observe() };
        if state.window_watchdog_state() == WindowWatchdogState::Enabled {
            return WatchdogCheck::WindowEnabled;
        }
        match state.independent_watchdog_state() {
            IndependentWatchdogState::ConfigurationBusy => WatchdogCheck::IndependentBusy,
            IndependentWatchdogState::WindowRestrictsReload => WatchdogCheck::IndependentWindowRestricted,
            IndependentWatchdogState::ConfigurationReadable => WatchdogCheck::ReadableRunningUnknown,
        }
    }
}

#[entry]
fn main() -> ! {
    let mut probe = Stage0Probe { clock_tag: 0 };
    let _observation = startup_gate::observe(&mut probe);
    // Every outcome terminates without taking peripheral ownership. PRIMASK
    // remains as observed, and inherited watchdog/NMI behaviour is not known.
    idle()
}

fn idle() -> ! {
    loop {
        cortex_m::asm::wfi();
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo<'_>) -> ! {
    cortex_m::interrupt::disable();
    idle()
}
