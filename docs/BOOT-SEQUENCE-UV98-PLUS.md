# UV-98 Plus boot sequence

## Current Stage0 boundary

Stage0 is a build-only Cortex-M startup exercise, not a radio firmware release.
It must not be flashed until the exact board/MCU compatibility and recovery path
are qualified. The bootloader and calibration storage must remain untouched.

### Pre-RAM hook

`firmware/src/pre_init.s` is an assembly-only `__pre_init` hook.
It masks configurable interrupts with `cpsid i` and returns without using
RAM, stack, peripherals, clocks, GPIOs, or RF. The post-RAM entry keeps PRIMASK set.

### Read-only MCU and clock observation

`firmware/src/clock_observe.rs` performs a guarded, read-only observation
once Rust runtime memory initialization has completed:

- Checks the related AT32F423 product IDs, series/revision mask, and 256 KiB flash size.
- Reads CRM CTRL, PLLCFG, CFG, and MISC1 twice and rejects differing snapshots.
- Classifies only the two already-documented nominal profiles: stock 48 MHz or
  experimental runtime 150 MHz. Any other state is reported as unknown.
- Writes no registers. It does not configure clocks, GPIOs, LCD, RF, storage,
  watchdog, UART, SysTick, or NVIC; it does not enable interrupts.

These IDs and register addresses are inherited from the related diagnostic
implementation and still require confirmation against the exact UV-98 Plus MCU
and board revision. A matching digital clock profile is not a physical clock
measurement and does not prove PCB pin compatibility or RF safety.

## Not yet qualified

- Exact MCU/PCB revision and bootloader entry contract.
- Application flash boundary and recovery procedure on this physical unit.
- Clock source accuracy, oscillator tolerance, voltage/flash timing, and any
  clock transition sequence.
- LCD controller, wiring, reset/backlight polarity, and SPI timing.
- RF shutdown state, BK4819/SI4732 wiring, and TX interlocks.

No build, test, GitHub Actions run, hardware test, or flash operation is part of
this source change. Builds remain user-run to conserve Actions minutes.
