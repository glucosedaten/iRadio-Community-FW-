//! Build-only Cortex-M4 startup exercise, not a radio firmware release.
//!
//! The only pre-RAM action is to mask configurable interrupts in assembly.
//! No board clocks, GPIOs, LCD, RF, storage or serial drivers are configured.
//! An inherited bootloader state is NOT proven safe by doing nothing: this
//! executable must not be flashed until board bring-up and recovery are qualified.
#![no_std]
#![no_main]

use at32f4xx_pac as _; // Supply AT32F423 interrupt vectors to cortex-m-rt.
use core::panic::PanicInfo;
use cortex_m_rt::entry;

// cortex-m-rt calls __pre_init from Reset before .data/.bss initialization.
// Keep this hook assembly-only: no Rust, stack, RAM, constants or MMIO.
core::arch::global_asm!(include_str!("pre_init.s"));

#[entry]
fn main() -> ! {
    // PRIMASK remains set from __pre_init. Keep it set until a later, reviewed
    // startup stage explicitly owns and configures the interrupt environment.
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
