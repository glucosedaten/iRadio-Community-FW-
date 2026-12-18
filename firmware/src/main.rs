//! Build-only Cortex-M4 startup exercise, not a radio firmware release.
//!
//! The only pre-RAM action is to mask configurable interrupts in assembly.
//! Post-RAM, Stage0 performs a read-only MCU/clock observation. No board clocks,
//! GPIOs, LCD, RF, storage or serial drivers are configured.
//! An inherited bootloader state is NOT proven safe by doing nothing: this
//! executable must not be flashed until board bring-up and recovery are qualified.
#![no_std]
#![no_main]

use at32f4xx_pac as _; // Supply AT32F423 interrupt vectors to cortex-m-rt.
use core::panic::PanicInfo;
use cortex_m_rt::entry;

mod clock_observe;

// cortex-m-rt calls __pre_init from Reset before .data/.bss initialization.
// Keep this hook assembly-only: no Rust, stack, RAM, constants or MMIO.
core::arch::global_asm!(include_str!("pre_init.s"));

#[entry]
fn main() -> ! {
    // Read-only identification and clock-profile observation after RAM init.
    // The result is deliberately not acted upon until a qualified output path exists.
    let _observation = unsafe { clock_observe::read_profile() };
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
