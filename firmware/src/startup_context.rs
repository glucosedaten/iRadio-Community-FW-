//! Read-only CPU execution-context check for Stage0.
//!
//! Confirms the minimum CPU-side assumptions before any later takeover work.
//! It does not inspect pending NVIC interrupts, peripheral state, DMA, watchdog,
//! GPIO output levels, bootloader ownership, or the physical board identity.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub ipsr: u32,
    pub control: u32,
    pub primask: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Context {
    PrivilegedThreadMspInterruptsMasked,
    HandlerMode,
    UnprivilegedOrPsp,
    InterruptsNotMasked,
}

/// Read IPSR, CONTROL and PRIMASK without changing processor state.
pub fn observe() -> Context {
    let snapshot = read();
    classify(snapshot)
}

fn classify(snapshot: Snapshot) -> Context {
    if snapshot.ipsr != 0 {
        Context::HandlerMode
    } else if snapshot.control & 0x3 != 0 {
        Context::UnprivilegedOrPsp
    } else if snapshot.primask & 1 == 0 {
        Context::InterruptsNotMasked
    } else {
        Context::PrivilegedThreadMspInterruptsMasked
    }
}

fn read() -> Snapshot {
    let ipsr: u32;
    let control: u32;
    let primask: u32;
    // SAFETY: MRS reads architecturally defined Cortex-M special registers.
    // No memory, stack, flags, or processor state is modified by these reads.
    unsafe {
        core::arch::asm!(
            "mrs {ipsr}, IPSR",
            "mrs {control}, CONTROL",
            "mrs {primask}, PRIMASK",
            ipsr = out(reg) ipsr,
            control = out(reg) control,
            primask = out(reg) primask,
            options(nomem, nostack, preserves_flags)
        );
    }
    Snapshot { ipsr, control, primask }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_privileged_thread_using_msp_with_irqs_masked() {
        assert_eq!(
            classify(Snapshot { ipsr: 0, control: 0, primask: 1 }),
            Context::PrivilegedThreadMspInterruptsMasked
        );
    }

    #[test]
    fn rejects_handler_mode() {
        assert_eq!(
            classify(Snapshot { ipsr: 3, control: 0, primask: 1 }),
            Context::HandlerMode
        );
    }

    #[test]
    fn rejects_unprivileged_or_process_stack_context() {
        for control in [1, 2, 3] {
            assert_eq!(
                classify(Snapshot { ipsr: 0, control, primask: 1 }),
                Context::UnprivilegedOrPsp
            );
        }
    }

    #[test]
    fn rejects_unmasked_interrupts() {
        assert_eq!(
            classify(Snapshot { ipsr: 0, control: 0, primask: 0 }),
            Context::InterruptsNotMasked
        );
    }
}
