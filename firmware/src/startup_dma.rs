//! Read-only inventory of AT32F423 DMA channel state.
//!
//! Register layout is taken from the AT32F423 Series Reference Manual Rev 2.03.
//! Both controllers expose seven channels. This observer reads only DMA_STS,
//! channel CTRL and remaining-count registers; it never clears flags or writes
//! channel, request-mux, clock, or reset registers.

const CRM_AHBEN1: usize = 0x4002_3830;
const DMA1_BASE: usize = 0x4002_6000;
const DMA2_BASE: usize = 0x4002_6400;
const DMA1_CLOCK_ENABLE: u32 = 1 << 22;
const DMA2_CLOCK_ENABLE: u32 = 1 << 24;
const CHANNELS: usize = 7;
const CHANNEL_CONTROL_OFFSET: usize = 0x08;
const CHANNEL_STRIDE: usize = 0x14;
const CHANNEL_COUNT_OFFSET: usize = 0x0c;
const DMA_STATUS_OFFSET: usize = 0x00;
const CHANNEL_ENABLE: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControllerSnapshot {
    pub clock_enabled: bool,
    pub status: u32,
    pub channel_control: [u32; CHANNELS],
    pub remaining_count: [u32; CHANNELS],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub dma1: ControllerSnapshot,
    pub dma2: ControllerSnapshot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelState {
    ClockDisabled,
    NoChannelEnabled,
    ChannelEnabled,
}

impl ControllerSnapshot {
    pub fn state(&self) -> ChannelState {
        if !self.clock_enabled {
            ChannelState::ClockDisabled
        } else if self.channel_control.iter().any(|value| value & CHANNEL_ENABLE != 0) {
            ChannelState::ChannelEnabled
        } else {
            ChannelState::NoChannelEnabled
        }
    }

    pub fn enabled_channel_mask(&self) -> u8 {
        self.channel_control.iter().enumerate().fold(0, |mask, (index, value)| {
            mask | if value & CHANNEL_ENABLE != 0 { 1 << index } else { 0 }
        })
    }
}

#[inline]
unsafe fn read32(address: usize) -> u32 {
    // SAFETY: caller supplies aligned read-only AT32F423 DMA registers.
    unsafe { core::ptr::read_volatile(address as *const u32) }
}

unsafe fn observe_controller(base: usize, clock_enabled: bool) -> ControllerSnapshot {
    if !clock_enabled {
        return ControllerSnapshot {
            clock_enabled,
            status: 0,
            channel_control: [0; CHANNELS],
            remaining_count: [0; CHANNELS],
        };
    }

    let mut channel_control = [0; CHANNELS];
    let mut remaining_count = [0; CHANNELS];
    for index in 0..CHANNELS {
        let channel = base + CHANNEL_CONTROL_OFFSET + index * CHANNEL_STRIDE;
        channel_control[index] = unsafe { read32(channel) };
        remaining_count[index] = unsafe { read32(channel + CHANNEL_COUNT_OFFSET - CHANNEL_CONTROL_OFFSET) };
    }

    ControllerSnapshot {
        clock_enabled,
        status: unsafe { read32(base + DMA_STATUS_OFFSET) },
        channel_control,
        remaining_count,
    }
}

/// Read the two DMA controllers only when their AHB clock gates are enabled.
///
/// # Safety
/// Requires privileged execution on the AT32F423 memory map. The reference
/// manual layout does not prove that the physical radio contains this exact MCU.
pub unsafe fn observe() -> Snapshot {
    let clocks = unsafe { read32(CRM_AHBEN1) };
    Snapshot {
        dma1: unsafe { observe_controller(DMA1_BASE, clocks & DMA1_CLOCK_ENABLE != 0) },
        dma2: unsafe { observe_controller(DMA2_BASE, clocks & DMA2_CLOCK_ENABLE != 0) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty() -> ControllerSnapshot {
        ControllerSnapshot {
            clock_enabled: true,
            status: 0,
            channel_control: [0; CHANNELS],
            remaining_count: [0; CHANNELS],
        }
    }

    #[test]
    fn distinguishes_clock_disabled_from_idle_controller() {
        let mut state = empty();
        assert_eq!(state.state(), ChannelState::NoChannelEnabled);
        state.clock_enabled = false;
        assert_eq!(state.state(), ChannelState::ClockDisabled);
    }

    #[test]
    fn detects_enabled_channels_without_changing_them() {
        let mut state = empty();
        state.channel_control[0] = CHANNEL_ENABLE;
        state.channel_control[6] = CHANNEL_ENABLE;
        assert_eq!(state.state(), ChannelState::ChannelEnabled);
        assert_eq!(state.enabled_channel_mask(), 0b1000001);
    }

    #[test]
    fn ignores_non_enable_configuration_bits() {
        let mut state = empty();
        state.channel_control[2] = 0x7ffe;
        assert_eq!(state.state(), ChannelState::NoChannelEnabled);
        assert_eq!(state.enabled_channel_mask(), 0);
    }
}
