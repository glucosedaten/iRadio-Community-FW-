//! Stage0 observation order; deliberately independent of MMIO and Cortex-M.
//! This is an observation gate, never authorization to configure a radio.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextCheck {
    Accepted,
    HandlerMode,
    UnprivilegedOrPsp,
    InterruptsUnmasked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockCheck {
    Stock48,
    Loader24,
    Runtime150,
    UnsupportedMcu,
    UnstableRegisters,
    UnknownProfile,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WatchdogCheck {
    WindowEnabled,
    IndependentBusy,
    IndependentWindowRestricted,
    ReadableRunningUnknown,
}

/// Stable research diagnostic codes for the low half of the RAM status word.
/// No code indicates hardware qualification or a safe physical RF state.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    CheckingContext = 1,
    ContextHandler = 2,
    ContextUnprivilegedOrPsp = 3,
    ContextInterruptsUnmasked = 4,
    CheckingIdentityAndClock = 5,
    UnsupportedMcu = 6,
    UnstableClockRegisters = 7,
    UnknownClockProfile = 8,
    CheckingInterrupts = 9,
    InheritedInterrupts = 10,
    CheckingDma = 11,
    InheritedDmaConfiguration = 12,
    CheckingWatchdogs = 13,
    WindowWatchdogEnabled = 14,
    IndependentWatchdogBusy = 15,
    IndependentWatchdogWindowRestricted = 16,
    ObservationCompleteNotQualified = 17,
}

pub trait Probe {
    fn record(&mut self, status: Status);
    fn context(&mut self) -> ContextCheck;
    fn clock(&mut self) -> ClockCheck;
    fn inherited_interrupts(&mut self) -> bool;
    fn dma_channel_enabled(&mut self) -> bool;
    fn watchdogs(&mut self) -> WatchdogCheck;
}

fn finish(probe: &mut impl Probe, result: Status) -> Status {
    probe.record(result);
    result
}

/// Only later observers are admitted after earlier reference assumptions match.
/// A rejected observation never proceeds to the next hardware observer.
/// Even the final state retains unknown watchdog/board/RF ownership.
pub fn observe(probe: &mut impl Probe) -> Status {
    probe.record(Status::CheckingContext);
    match probe.context() {
        ContextCheck::Accepted => {}
        ContextCheck::HandlerMode => return finish(probe, Status::ContextHandler),
        ContextCheck::UnprivilegedOrPsp => return finish(probe, Status::ContextUnprivilegedOrPsp),
        ContextCheck::InterruptsUnmasked => return finish(probe, Status::ContextInterruptsUnmasked),
    }
    probe.record(Status::CheckingIdentityAndClock);
    match probe.clock() {
        ClockCheck::Stock48 | ClockCheck::Loader24 | ClockCheck::Runtime150 => {}
        ClockCheck::UnsupportedMcu => return finish(probe, Status::UnsupportedMcu),
        ClockCheck::UnstableRegisters => return finish(probe, Status::UnstableClockRegisters),
        ClockCheck::UnknownProfile => return finish(probe, Status::UnknownClockProfile),
    }
    probe.record(Status::CheckingInterrupts);
    if probe.inherited_interrupts() {
        return finish(probe, Status::InheritedInterrupts);
    }
    probe.record(Status::CheckingDma);
    if probe.dma_channel_enabled() {
        return finish(probe, Status::InheritedDmaConfiguration);
    }
    probe.record(Status::CheckingWatchdogs);
    let status = match probe.watchdogs() {
        WatchdogCheck::WindowEnabled => Status::WindowWatchdogEnabled,
        WatchdogCheck::IndependentBusy => Status::IndependentWatchdogBusy,
        WatchdogCheck::IndependentWindowRestricted => Status::IndependentWatchdogWindowRestricted,
        WatchdogCheck::ReadableRunningUnknown => Status::ObservationCompleteNotQualified,
    };
    finish(probe, status)
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use self::std::vec::Vec;

    struct Fake {
        context: ContextCheck,
        clock: ClockCheck,
        irq: bool,
        dma: bool,
        watchdog: WatchdogCheck,
        calls: Vec<&'static str>,
        status: Vec<Status>,
    }

    impl Fake {
        fn nominal() -> Self {
            Self {
                context: ContextCheck::Accepted,
                clock: ClockCheck::Stock48,
                irq: false,
                dma: false,
                watchdog: WatchdogCheck::ReadableRunningUnknown,
                calls: Vec::new(),
                status: Vec::new(),
            }
        }
        fn check(&mut self, expected: Status, calls: &[&str]) {
            assert_eq!(observe(self), expected);
            assert_eq!(self.calls.as_slice(), calls);
            assert_eq!(self.status.last(), Some(&expected));
        }
    }

    impl Probe for Fake {
        fn record(&mut self, status: Status) { self.status.push(status); }
        fn context(&mut self) -> ContextCheck { self.calls.push("context"); self.context }
        fn clock(&mut self) -> ClockCheck { self.calls.push("clock"); self.clock }
        fn inherited_interrupts(&mut self) -> bool { self.calls.push("irq"); self.irq }
        fn dma_channel_enabled(&mut self) -> bool { self.calls.push("dma"); self.dma }
        fn watchdogs(&mut self) -> WatchdogCheck { self.calls.push("wdt"); self.watchdog }
    }

    #[test]
    fn unexpected_context_never_touches_other_observers() {
        for (context, status) in [
            (ContextCheck::HandlerMode, Status::ContextHandler),
            (ContextCheck::UnprivilegedOrPsp, Status::ContextUnprivilegedOrPsp),
            (ContextCheck::InterruptsUnmasked, Status::ContextInterruptsUnmasked),
        ] {
            let mut probe = Fake::nominal();
            probe.context = context;
            probe.check(status, &["context"]);
        }
    }

    #[test]
    fn unknown_identity_or_clock_never_reaches_peripheral_inventory() {
        for (clock, status) in [
            (ClockCheck::UnsupportedMcu, Status::UnsupportedMcu),
            (ClockCheck::UnstableRegisters, Status::UnstableClockRegisters),
            (ClockCheck::UnknownProfile, Status::UnknownClockProfile),
        ] {
            let mut probe = Fake::nominal();
            probe.clock = clock;
            probe.check(status, &["context", "clock"]);
        }
    }

    #[test]
    fn inherited_irq_or_dma_state_stops_later_observers() {
        let mut probe = Fake::nominal();
        probe.irq = true;
        probe.check(Status::InheritedInterrupts, &["context", "clock", "irq"]);
        let mut probe = Fake::nominal();
        probe.dma = true;
        probe.check(Status::InheritedDmaConfiguration, &["context", "clock", "irq", "dma"]);
    }

    #[test]
    fn all_probe_combinations_stop_at_the_first_disqualifying_observation() {
        let contexts = [
            (ContextCheck::Accepted, None),
            (ContextCheck::HandlerMode, Some(Status::ContextHandler)),
            (ContextCheck::UnprivilegedOrPsp, Some(Status::ContextUnprivilegedOrPsp)),
            (ContextCheck::InterruptsUnmasked, Some(Status::ContextInterruptsUnmasked)),
        ];
        let clocks = [
            (ClockCheck::Stock48, None),
            (ClockCheck::Loader24, None),
            (ClockCheck::Runtime150, None),
            (ClockCheck::UnsupportedMcu, Some(Status::UnsupportedMcu)),
            (ClockCheck::UnstableRegisters, Some(Status::UnstableClockRegisters)),
            (ClockCheck::UnknownProfile, Some(Status::UnknownClockProfile)),
        ];
        let watchdogs = [
            (WatchdogCheck::WindowEnabled, Status::WindowWatchdogEnabled),
            (WatchdogCheck::IndependentBusy, Status::IndependentWatchdogBusy),
            (WatchdogCheck::IndependentWindowRestricted, Status::IndependentWatchdogWindowRestricted),
            (WatchdogCheck::ReadableRunningUnknown, Status::ObservationCompleteNotQualified),
        ];
        let phases = [
            Status::CheckingContext, Status::CheckingIdentityAndClock,
            Status::CheckingInterrupts, Status::CheckingDma, Status::CheckingWatchdogs,
        ];
        let calls = ["context", "clock", "irq", "dma", "wdt"];
        let mut combinations = 0;
        for (context, context_stop) in contexts {
            for (clock, clock_stop) in clocks {
                for irq in [false, true] {
                    for dma in [false, true] {
                        for (watchdog, watchdog_stop) in watchdogs {
                            let stops = [
                                context_stop, clock_stop,
                                irq.then_some(Status::InheritedInterrupts),
                                dma.then_some(Status::InheritedDmaConfiguration),
                                Some(watchdog_stop),
                            ];
                            let (index, expected) = stops.iter().enumerate()
                                .find_map(|(i, s)| s.map(|status| (i, status)))
                                .unwrap();
                            let mut probe = Fake {
                                context, clock, irq, dma, watchdog,
                                calls: Vec::new(), status: Vec::new(),
                            };
                            probe.check(expected, &calls[..=index]);
                            let mut expected_log = phases[..=index].to_vec();
                            expected_log.push(expected);
                            assert_eq!(probe.status, expected_log);
                            combinations += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(combinations, 384);
    }

    #[test]
    fn records_watchdog_limits_without_claiming_qualification() {
        for (watchdog, status) in [
            (WatchdogCheck::WindowEnabled, Status::WindowWatchdogEnabled),
            (WatchdogCheck::IndependentBusy, Status::IndependentWatchdogBusy),
            (WatchdogCheck::IndependentWindowRestricted, Status::IndependentWatchdogWindowRestricted),
            (WatchdogCheck::ReadableRunningUnknown, Status::ObservationCompleteNotQualified),
        ] {
            for clock in [ClockCheck::Stock48, ClockCheck::Loader24, ClockCheck::Runtime150] {
                let mut probe = Fake::nominal();
                probe.clock = clock;
                probe.watchdog = watchdog;
                probe.check(status, &["context", "clock", "irq", "dma", "wdt"]);
                assert_eq!(
                    &probe.status[..5],
                    &[Status::CheckingContext, Status::CheckingIdentityAndClock,
                      Status::CheckingInterrupts, Status::CheckingDma, Status::CheckingWatchdogs]
                );
            }
        }
    }
}
