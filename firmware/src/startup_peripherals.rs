//! Read-only snapshot of inherited AT32F423 clock gates and watchdog state.
//!
//! Register addresses and status masks are cross-checked against the related
//! RT880 diagnostic-startup register map. This is not yet physical-board proof.
//! No watchdog command, clock gate, reset, or peripheral register is written.

const CRM: usize = 0x4002_3800;
const CRM_AHBEN1: usize = CRM + 0x30;
const CRM_AHBEN2: usize = CRM + 0x34;
const CRM_APB1EN: usize = CRM + 0x40;
const WDT_CMD: usize = 0x4000_3000;
const WDT_DIV: usize = WDT_CMD + 0x04;
const WDT_RELOAD: usize = WDT_CMD + 0x08;
const WDT_STATUS: usize = WDT_CMD + 0x0c;
const WDT_WINDOW: usize = WDT_CMD + 0x10;
const WWDT_CTRL: usize = 0x4000_2c00;
const WWDT_CLOCK_ENABLE: u32 = 1 << 11;
const WWDT_ENABLE: u32 = 1 << 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub ahben1: u32,
    pub ahben2: u32,
    pub apb1en: u32,
    pub independent_wdt_status: u32,
    pub independent_wdt_divider: u32,
    pub independent_wdt_reload: u32,
    pub independent_wdt_window: u32,
    pub window_wdt_clock_enabled: bool,
    pub window_wdt_enabled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowWatchdogState {
    ClockDisabled,
    ClockEnabledButNotRunning,
    Enabled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndependentWatchdogState {
    ConfigurationBusy,
    WindowRestrictsReload,
    ConfigurationReadable,
}

impl Snapshot {
    pub const fn window_watchdog_state(&self) -> WindowWatchdogState {
        if !self.window_wdt_clock_enabled {
            WindowWatchdogState::ClockDisabled
        } else if self.window_wdt_enabled {
            WindowWatchdogState::Enabled
        } else {
            WindowWatchdogState::ClockEnabledButNotRunning
        }
    }

    pub const fn independent_watchdog_state(&self) -> IndependentWatchdogState {
        if self.independent_wdt_status & 7 != 0 {
            IndependentWatchdogState::ConfigurationBusy
        } else if self.independent_wdt_window & 0x0fff != 0x0fff {
            IndependentWatchdogState::WindowRestrictsReload
        } else {
            IndependentWatchdogState::ConfigurationReadable
        }
    }
}

#[inline]
unsafe fn read32(address: usize) -> u32 {
    // SAFETY: callers provide aligned AT32F423 CRM/watchdog register addresses.
    unsafe { core::ptr::read_volatile(address as *const u32) }
}

/// Capture clock-gate and watchdog registers without changing their state.
///
/// # Safety
/// Requires privileged execution on the related AT32F423 register map. Exact
/// MCU/board compatibility is not established by this observer.
pub unsafe fn observe() -> Snapshot {
    let apb1en = unsafe { read32(CRM_APB1EN) };
    let window_wdt_clock_enabled = apb1en & WWDT_CLOCK_ENABLE != 0;
    // Do not access the clock-gated window watchdog registers.
    let wwdt_ctrl = if window_wdt_clock_enabled {
        unsafe { read32(WWDT_CTRL) }
    } else {
        0
    };
    Snapshot {
        ahben1: unsafe { read32(CRM_AHBEN1) },
        ahben2: unsafe { read32(CRM_AHBEN2) },
        apb1en,
        independent_wdt_status: unsafe { read32(WDT_STATUS) },
        independent_wdt_divider: unsafe { read32(WDT_DIV) },
        independent_wdt_reload: unsafe { read32(WDT_RELOAD) },
        independent_wdt_window: unsafe { read32(WDT_WINDOW) },
        window_wdt_clock_enabled,
        window_wdt_enabled: wwdt_ctrl & WWDT_ENABLE != 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot() -> Snapshot {
        Snapshot {
            ahben1: 0,
            ahben2: 0,
            apb1en: 0,
            independent_wdt_status: 0,
            independent_wdt_divider: 3,
            independent_wdt_reload: 2499,
            independent_wdt_window: 0x0fff,
            window_wdt_clock_enabled: false,
            window_wdt_enabled: false,
        }
    }

    #[test]
    fn distinguishes_window_watchdog_clock_and_enable() {
        let mut state = snapshot();
        assert_eq!(state.window_watchdog_state(), WindowWatchdogState::ClockDisabled);
        state.window_wdt_clock_enabled = true;
        assert_eq!(state.window_watchdog_state(), WindowWatchdogState::ClockEnabledButNotRunning);
        state.window_wdt_enabled = true;
        assert_eq!(state.window_watchdog_state(), WindowWatchdogState::Enabled);
    }

    #[test]
    fn flags_independent_watchdog_configuration_busy_state() {
        let mut state = snapshot();
        state.independent_wdt_status = 1;
        assert_eq!(state.independent_watchdog_state(), IndependentWatchdogState::ConfigurationBusy);
    }

    #[test]
    fn flags_restricted_independent_watchdog_window() {
        let mut state = snapshot();
        state.independent_wdt_window = 0x07ff;
        assert_eq!(state.independent_watchdog_state(), IndependentWatchdogState::WindowRestrictsReload);
    }

    #[test]
    fn readable_watchdog_configuration_is_not_claimed_to_be_running() {
        assert_eq!(snapshot().independent_watchdog_state(), IndependentWatchdogState::ConfigurationReadable);
    }
}
