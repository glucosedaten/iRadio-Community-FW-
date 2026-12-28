//! Minimal-probe interrupt table for the AT32F423 *reference profile*.
//! The published SDK and three stock reference vector tables have 104
//! external slots. PAC 0.4.0 has 93 slots and a different reserved mask.
//! This does not identify the physical board or establish a loader contract.
//! The minimal probes never enable IRQs or install functional peripheral handlers.
//! Cortex-M-RT still supplies initial MSP, Reset and the core exceptions.
//! Source: ArteryTek/sdk-csp-at32f4 commit
//! 535245f3b5155c18a4998cc7b1a33478604828a9,
//! libraries/f423/cmsis/cm4/device_support/startup/gcc/startup_at32f423.s.

const EXTERNAL_WORDS: usize = 104;

const fn reserved_irq(irq: usize) -> bool {
    matches!(irq, 46..=50 | 61..=62 | 70 | 74..=80 | 84..=93 | 95..=102)
}

#[repr(C)]
#[derive(Clone, Copy)]
union Vector {
    handler: unsafe extern "C" fn() -> !,
    reserved: u32,
}

extern "C" {
    // Provided by cortex-m-rt link.x; its default implementation does not
    // return or access board peripherals.
    fn DefaultHandler() -> !;
}

const fn vectors() -> [Vector; EXTERNAL_WORDS] {
    let mut result = [Vector { handler: DefaultHandler }; EXTERNAL_WORDS];
    let mut irq = 0;
    while irq < EXTERNAL_WORDS {
        if reserved_irq(irq) {
            result[irq] = Vector { reserved: 0 };
        }
        irq += 1;
    }
    result
}

// Each minimal probe is built individually with cortex-m-rt's device feature and
// no PAC rt feature. Do not mix with other binaries' interrupt tables.
const _: () = assert!(core::mem::size_of::<Vector>() == 4);

#[used]
#[no_mangle]
#[link_section = ".vector_table.interrupts"]
static __INTERRUPTS: [Vector; EXTERNAL_WORDS] = vectors();
