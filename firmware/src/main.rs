//! Build-only Cortex-M4 startup exercise, not a radio firmware release.
//!
//! Pre-RAM, an assembly hook masks configurable interrupts. Post-RAM, Stage0
//! performs read-only CPU-context, NVIC, peripheral/watchdog and MCU/clock observations. No board
//! clocks, GPIOs, LCD, RF, storage or serial drivers are configured.
//! This executable must not be flashed until board bring-up and recovery are qualified.
#![no_std]
#![no_main]

use at32f4xx_pac as _; // Supply AT32F423 interrupt vectors to cortex-m-rt.
use core::panic::PanicInfo;
use cortex_m_rt::entry;

mod clock_observe;
mod startup_context;
mod startup_dma;
mod startup_nvic;
mod startup_peripherals;

// cortex-m-rt calls __pre_init from Reset before .data/.bss initialization.
// Keep this hook assembly-only: no Rust, stack, RAM, constants or MMIO.
core::arch::global_asm!(include_str!("pre_init.s"));

#[entry]
fn main() -> ! {
    // Read-only checks after runtime memory initialization. Results are not
    // acted upon until a qualified output and recovery path exist.
    let _context = startup_context::observe();
    let _nvic = unsafe { startup_nvic::observe() };
    let _dma = unsafe { startup_dma::observe() };
    let _peripherals = unsafe { startup_peripherals::observe() };
    let _clock = unsafe { clock_observe::read_profile() };
    // PRIMASK remains set. No peripheral or interrupt ownership is assumed.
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
