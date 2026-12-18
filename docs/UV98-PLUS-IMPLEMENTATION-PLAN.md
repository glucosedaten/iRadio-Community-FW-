# UV-98 Plus: initial hardware and firmware audit

Status: research only; no radio connected, no firmware flashed, no build or GitHub Actions run.
Target: owner's iRadio UV-98 Plus, GPS module absent.
Working branch: development.

## Device profile

See [DEVICE-PROFILE-UV98-PLUS.md](DEVICE-PROFILE-UV98-PLUS.md) for the redacted label data.
The label identifies the model and nominal VHF/UHF ranges, but does not identify the PCB revision or prove firmware compatibility.

## Existing Rust implementation

The repository already contains substantial offline-derived building blocks:
- `crates/rf-bus`: bounded logical three-wire BK4819 transport; no MMIO or RF initialization by itself.
- `crates/rf-at32`: opt-in AT32F423 GPIO backend with explicit unsafe board/clock/ownership preconditions.
- `crates/rf-sequence`: bounded receive/transmit register plans derived from the related RT-880 1.16 image; plans are not proof of physical RF state.
- `crates/radio-runtime/src/shortwave.rs`: SI4732 AM/SSB command protocol, patch validation, tuning and status logic.
- `firmware-diagnostic/src/shortwave.rs`: I2C1 transport for the SI4732, currently in the experimental diagnostic executable.
- `firmware-diagnostic/src/main.rs`: explicitly experimental executable; it must not be described as a production-ready radio firmware.

Most existing evidence is derived from a related RT-880 1.16 firmware image and RT880 V2 schematic. The repository's own research repeatedly states that this is not a readback of this exact UV-98 Plus PCB.

## Cross-reference: Fagci RT-880 firmware

Reviewed reference files in `fagci/rt880-fw`:
- `src/driver/board_pins.h`
- `src/driver/board.cpp`
- `src/driver/bk4819.cpp`
- `src/driver/si473x.cpp`
- `src/radio.cpp`
- `src/radio.h`
- `src/modes/vfo.cpp`
- `src/main.cpp`

Useful design ideas to evaluate in an independent Rust implementation:
- central radio/VFO coordination rather than UI code directly programming RF devices;
- explicit selection between BK4819 and SI4732 by frequency and mode;
- bounded waits and error handling for SI4732 CTS/I2C;
- clear separation of board control, RF drivers, radio state and display;
- three-VFO data model and frequency-entry UI;
- defer nonessential flash/display work during time-critical RF activity.

The Fagci repository currently exposes no top-level license file or declared license in its repository metadata. Treat it as a technical reference; do not copy source code into this repository unless licensing/permission is clarified. Implement original Rust code against documented protocols and independently established hardware facts.

## Hardware findings and open risks

### BK4819
- Related RT880 V2 evidence maps BK4819 A/U201 to PA8 (CS), PC9 (DATA), PF6 (SCK).
- Related RT880 V2 evidence maps BK4819 B/U400 to PC7 (CS), PC6 (DATA), PC8 (SCK).
- The related schematic/disassembly does not establish a usable B receive path. Keep B receive marked unverified for this exact UV-98 Plus; do not advertise dual receive.
- The existing Rust RF transport is a logical transaction layer. Physical pin mux, clock, timing, power, and RF-off state require separate qualification.

### SI4732
- Related firmware evidence places SI4732 I2C1 on PC0/PC1, 7-bit address 0x11, with PC5 as the tuner power-enable request.
- Existing Rust code includes I2C transport and SI4732 protocol/patch handling.
- The reset pin is not yet established for this exact PCB. Fagci's source labels PB9 as an adjustable reset-pin candidate; this is not sufficient proof to use PB9 on the owner's radio.
- Confirm tuner reset/power sequencing and audio routing before treating shortwave receive as hardware-ready.

### Startup, transmit and calibration
- AT32F423 is the related-board MCU profile used by the current code, but the exact UV-98 Plus PCB/MCU marking still needs confirmation.
- Do not enable transmit merely because a TX sequence exists. PA gates, antenna switching, calibration, frequency legality, duty limits, PTT interlocks and recovery must be independently reviewed.
- Preserve the radio's factory calibration and external NOR contents. No calibration writes are in scope for the initial receiver foundation.

## Implementation order

1. Confirm exact PCB/MCU revision and reconcile all GPIO mappings, especially SI4732 reset, power and audio routing.
2. Build a minimal safe startup/diagnostic profile with RF transmit paths held disabled.
3. Integrate and validate BK4819 A receive: tune, FM/AM as supported, RSSI/squelch and actual audio.
4. Integrate SI4732 shortwave receive: AM first, then SSB/USB/LSB/CW with the correct patch and verified board control.
5. Add VFO A/B state and frequency entry; expose VFO C only if the UI and hardware architecture support it without implying a second physical receiver.
6. Add memories/channels and scan.
7. Add decoders and later spectrum/waterfall/SEEK after stable receive is established.

## Verification vocabulary

Keep these states distinct in all reports:
- source reviewed;
- host/model tests present or run;
- firmware image integration reviewed;
- hardware tested on a related RT-880;
- hardware tested on this exact UV-98 Plus.

No physical test, successful build, or firmware compatibility is claimed by this audit.
