//! Read-only inventory of architectural Cortex-M4 interrupt-controller state.
//!
//! This deliberately reads only the core system-control space and NVIC ISER/ISPR.
//! It does not clear pending bits, disable IRQs, alter priorities, or touch SysTick
//! CTRL (reading CTRL clears COUNTFLAG). Peripheral DMA/watchdog ownership is
//! intentionally not inferred from NVIC state.

const SCS: usize = 0xe000_e000;
const ICTR: usize = SCS + 0x004;
const NVIC_ISER: usize = SCS + 0x100;
const NVIC_ISPR: usize = SCS + 0x200;
const SCB_ICSR: usize = SCS + 0xd04;
const SCB_VTOR: usize = SCS + 0xd08;
const SCB_AIRCR: usize = SCS + 0xd0c;
const SCB_SHCSR: usize = SCS + 0xd24;
const SYSTICK_LOAD: usize = SCS + 0x014;
const SYSTICK_VAL: usize = SCS + 0x018;
const MAX_NVIC_BANKS: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub interrupt_line_banks: u8,
    pub enabled: [u32; MAX_NVIC_BANKS],
    pub pending: [u32; MAX_NVIC_BANKS],
    pub icsr: u32,
    pub vtor: u32,
    pub aircr: u32,
    pub shcsr: u32,
    pub systick_load: u32,
    pub systick_value: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InventoryStatus {
    NoExternalIrqsEnabledOrPending,
    ExternalIrqStatePresent,
}

impl Snapshot {
    pub fn status(&self) -> InventoryStatus {
        let count = usize::from(self.interrupt_line_banks).min(MAX_NVIC_BANKS);
        if self.enabled[..count].iter().any(|bits| *bits != 0)
            || self.pending[..count].iter().any(|bits| *bits != 0)
        {
            InventoryStatus::ExternalIrqStatePresent
        } else {
            InventoryStatus::NoExternalIrqsEnabledOrPending
        }
    }

    pub const fn active_exception(&self) -> u16 {
        (self.icsr & 0x1ff) as u16
    }

    pub const fn pending_exception(&self) -> u16 {
        ((self.icsr >> 12) & 0x1ff) as u16
    }

    pub const fn systick_pending(&self) -> bool {
        self.icsr & (1 << 26) != 0
    }
}

#[inline]
unsafe fn read32(address: usize) -> u32 {
    // SAFETY: only aligned architecturally defined Cortex-M system registers
    // and NVIC read-only register banks are passed by this module.
    unsafe { core::ptr::read_volatile(address as *const u32) }
}

/// Capture NVIC enable/pending state and selected SCB/SysTick registers.
///
/// # Safety
/// Must execute privileged on the supported Cortex-M4 core. The read-only
/// inventory does not establish peripheral ownership or make takeover safe.
pub unsafe fn observe() -> Snapshot {
    // ICTR.INTLINESNUM encodes the number of 32-interrupt banks minus one.
    // Cortex-M4 defines at most 16 banks; clamp defensively before MMIO reads.
    let banks = (((unsafe { read32(ICTR) }) & 0x0f) as usize + 1).min(MAX_NVIC_BANKS);
    let mut enabled = [0u32; MAX_NVIC_BANKS];
    let mut pending = [0u32; MAX_NVIC_BANKS];
    for index in 0..banks {
        enabled[index] = unsafe { read32(NVIC_ISER + index * 4) };
        pending[index] = unsafe { read32(NVIC_ISPR + index * 4) };
    }

    Snapshot {
        interrupt_line_banks: banks as u8,
        enabled,
        pending,
        icsr: unsafe { read32(SCB_ICSR) },
        vtor: unsafe { read32(SCB_VTOR) },
        aircr: unsafe { read32(SCB_AIRCR) },
        shcsr: unsafe { read32(SCB_SHCSR) },
        // Do not read SysTick CTRL: COUNTFLAG is cleared by that read.
        systick_load: unsafe { read32(SYSTICK_LOAD) },
        systick_value: unsafe { read32(SYSTICK_VAL) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty() -> Snapshot {
        Snapshot {
            interrupt_line_banks: 2,
            enabled: [0; MAX_NVIC_BANKS],
            pending: [0; MAX_NVIC_BANKS],
            icsr: 0,
            vtor: 0x0800_2800,
            aircr: 0,
            shcsr: 0,
            systick_load: 0,
            systick_value: 0,
        }
    }

    #[test]
    fn reports_empty_external_irq_state() {
        assert_eq!(empty().status(), InventoryStatus::NoExternalIrqsEnabledOrPending);
    }

    #[test]
    fn reports_enabled_or_pending_external_irqs() {
        let mut snapshot = empty();
        snapshot.enabled[1] = 1 << 7;
        assert_eq!(snapshot.status(), InventoryStatus::ExternalIrqStatePresent);
        snapshot.enabled[1] = 0;
        snapshot.pending[0] = 1;
        assert_eq!(snapshot.status(), InventoryStatus::ExternalIrqStatePresent);
    }

    #[test]
    fn exposes_core_exception_state_without_clearing_it() {
        let mut snapshot = empty();
        snapshot.icsr = 3 | (14 << 12) | (1 << 26);
        assert_eq!(snapshot.active_exception(), 3);
        assert_eq!(snapshot.pending_exception(), 14);
        assert!(snapshot.systick_pending());
    }

    #[test]
    fn ignores_unused_banks_in_the_fixed_capacity_array() {
        let mut snapshot = empty();
        snapshot.enabled[15] = 1;
        assert_eq!(snapshot.status(), InventoryStatus::NoExternalIrqsEnabledOrPending);
    }
}
