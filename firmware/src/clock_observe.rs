//! Read-only MCU identity and clock-profile observation for Stage0.
//!
//! Addresses and identity guards are taken from the related AT32F423 diagnostic
//! implementation. This is not proof that the attached radio PCB is compatible.
//! No peripheral, clock, GPIO, flash-control or watchdog register is written.

use uv98_clock_profile::Snapshot;

const PID: usize = 0xe004_2000;
const SERIES_REVISION: usize = 0xe004_2020;
const FLASH_SIZE: usize = 0x1fff_f7e0;
const CRM: usize = 0x4002_3800;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockProfile {
    Stock48Mhz,
    Loader24Mhz,
    Runtime150Mhz,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Observation {
    UnsupportedMcu,
    UnstableRegisters,
    Profile(ClockProfile),
}

#[inline]
unsafe fn read32(address: usize) -> u32 {
    // SAFETY: caller guarantees the documented, aligned AT32F423 MMIO address.
    unsafe { core::ptr::read_volatile(address as *const u32) }
}

#[inline]
unsafe fn read16(address: usize) -> u16 {
    // SAFETY: caller guarantees the documented, aligned AT32F423 MMIO address.
    unsafe { core::ptr::read_volatile(address as *const u16) }
}

/// Observe chip identity and two stable CRM snapshots without changing hardware.
///
/// # Safety
/// Must run on a privileged AT32F423 Cortex-M target with the documented system
/// memory map. The read-only identity guard does not identify the radio PCB or
/// prove that its clock, bootloader, or peripheral state is safe to modify.
pub unsafe fn read_profile() -> Observation {
    // SAFETY: covered by this function's target/MMIO contract.
    let pid = unsafe { read32(PID) };
    if !matches!(pid, 0x700a_3243 | 0x700a_3246) {
        return Observation::UnsupportedMcu;
    }
    let series = unsafe { read32(SERIES_REVISION) };
    if series & 0xff07 != 0x1200 {
        return Observation::UnsupportedMcu;
    }
    let flash_kib = unsafe { read16(FLASH_SIZE) };
    if flash_kib != 256 {
        return Observation::UnsupportedMcu;
    }

    let first = unsafe { snapshot() };
    let second = unsafe { snapshot() };
    if first != second {
        return Observation::UnstableRegisters;
    }

    let profile = if first.stock_profile().is_ok() {
        ClockProfile::Stock48Mhz
    } else if first.loader24_profile().is_ok() {
        ClockProfile::Loader24Mhz
    } else if first.runtime_profile().is_ok() {
        ClockProfile::Runtime150Mhz
    } else {
        ClockProfile::Unknown
    };
    Observation::Profile(profile)
}

unsafe fn snapshot() -> Snapshot {
    // CRM CTRL, PLLCFG, CFG and MISC1 are read twice by the caller.
    Snapshot {
        ctrl: unsafe { read32(CRM) },
        pllcfg: unsafe { read32(CRM + 0x04) },
        cfg: unsafe { read32(CRM + 0x08) },
        misc1: unsafe { read32(CRM + 0xa0) },
    }
}
