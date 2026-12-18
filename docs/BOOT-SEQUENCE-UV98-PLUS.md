# UV-98 Plus boot sequence

## Current Stage0 boundary

Stage0 is a build-only Cortex-M startup exercise, not a radio firmware release.
It must not be flashed until the exact board/MCU compatibility and recovery path
are qualified. The bootloader and calibration storage must remain untouched.

### Pre-RAM hook

`firmware/src/pre_init.s` is an assembly-only `__pre_init` hook.
It masks configurable interrupts with `cpsid i` and returns without using
RAM, stack, peripherals, clocks, GPIOs, or RF. The post-RAM entry keeps PRIMASK set.

### Read-only CPU-context check

`firmware/src/startup_context.rs` reads IPSR, CONTROL, and PRIMASK.
It accepts only privileged Thread mode using MSP with configurable interrupts
masked. It does not alter processor state and rejects handler mode, unprivileged
execution, PSP use, or an unmasked interrupt state. This is only a CPU-context
guard: it does not prove that peripheral or bootloader-owned resources are safe.

### Read-only NVIC/system-control inventory

`firmware/src/startup_nvic.rs` reads the Cortex-M ICTR, NVIC enable and
pending banks, SCB ICSR/VTOR/AIRCR/SHCSR, and SysTick LOAD/CURRENT. The number of
NVIC banks is bounded to the architectural 16-bank maximum. It does not write
NVIC/SCB registers, clear pending IRQs, or read SysTick CTRL because that read
clears COUNTFLAG. The snapshot reports whether external IRQ enable/pending bits
are present and exposes active/pending core exceptions.

This inventory is not proof of safe peripheral takeover. NVIC state does not
identify DMA channel ownership, watchdog state, peripheral bus activity, GPIO
levels, or external RF state. Those require exact AT32F423 register definitions
and board-specific evidence before any read or write is added.

### Read-only DMA channel inventory

`firmware/src/startup_dma.rs` observes both seven-channel DMA controllers
using the AT32F423 Series Reference Manual Rev 2.03 register map:
DMA1 at `0x4002_6000`, DMA2 at `0x4002_6400`, with clock gates in
`CRM_AHBEN1` bits 22 and 24. When a controller clock is enabled, it reads
the status register and each channel's control and remaining-count registers.
A disabled clock gate causes the channel registers to be skipped.

The observer only reads state. It does not clear DMA flags, stop channels,
change request multiplexing, or modify clock/reset registers. A set channel
enable bit is reported as active configuration, not proof that a transfer is
currently progressing. This reference-manual mapping still requires exact MCU
and board confirmation on the physical UV-98 Plus.

### Read-only peripheral clock and watchdog inventory

`firmware/src/startup_peripherals.rs` snapshots CRM AHBEN1/AHBEN2/APB1EN and the
related-profile independent/window watchdog registers. It distinguishes a
window-watchdog clock gate from its enable bit and reports independent-watchdog
status-busy and restricted-window conditions. The independent watchdog has no
reliable running bit in this inventory, so readable configuration is not
reported as proof that it is stopped or running. No command, reload, clock gate,
or reset register is written.

These addresses and masks are sourced from the related RT880 diagnostic-startup
register map, not verified against this physical UV-98 Plus board. DMA channel
registers are deliberately not read yet: their exact controller/channel map and
ownership still need confirmation.

### Read-only MCU and clock observation

`firmware/src/clock_observe.rs` performs a guarded, read-only observation
once Rust runtime memory initialization has completed:

- Checks the related AT32F423 product IDs, series/revision mask, and 256 KiB flash size.
- Reads CRM CTRL, PLLCFG, CFG, and MISC1 twice and rejects differing snapshots.
- Classifies only the two documented nominal profiles: stock 48 MHz or
  experimental runtime 150 MHz. Any other state is reported as unknown.
- Writes no registers and does not configure clocks, GPIOs, LCD, RF, storage,
  watchdog, UART, SysTick, or NVIC; it does not enable interrupts.

The MCU IDs/register addresses and clock profiles derive from related AT32F423
research and still require confirmation against this exact radio. A matching
register snapshot is not a physical clock measurement or proof of PCB identity.

## Not yet qualified

- Exact MCU/PCB revision and bootloader entry contract.
- Application flash boundary and recovery procedure on this physical unit.
- DMA channel ownership, watchdog state, inherited peripheral and GPIO ownership.
- Clock source accuracy, oscillator tolerance, voltage/flash timing, and any
  clock transition sequence.
- LCD controller, wiring, reset/backlight polarity, and SPI timing.
- RF shutdown state, BK4819/SI4732 wiring, and TX interlocks.

No build, test, GitHub Actions run, hardware test, or flash operation is part of
this source change. Builds remain user-run to conserve Actions minutes.
