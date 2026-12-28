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
levels, or external RF state. These remain separate qualification requirements.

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

These watchdog addresses and masks are sourced from the related RT880
diagnostic-startup register map, not verified against this physical UV-98 Plus
board. The DMA observer uses the AT32F423 reference-manual register map; its
compatibility with the physical radio still requires confirmation.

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

### Stage0 observation gate (28.12.2026)

The post-RAM entry now enforces the order implemented in
`firmware/src/startup_gate.rs`: CPU context → existing MCU/clock
observation → architectural interrupt inventory → DMA enable inventory →
watchdog inventory. Each mismatch returns immediately without calling a
later observer. PID, series and flash-size checks short-circuit in that
order. WWDT_CTRL is read only if its existing clock gate is enabled.
No register addresses, pre-RAM assembly, linker layout or clock/pin/
RF/storage writes were added or changed. Every terminal path goes to
the existing idle loop. The running independent watchdog remains unknown,
and inherited NMI/fault/DMA or RF state cannot be ruled out by software.
This is not a hardware-safe takeover or flash candidate.

A single named ordinary-RAM status word `UV98_STAGE0_STATUS` records the
current phase and terminal observation (lower 16 bits, enum `Status`).
Bits 16..23 are clock classification (0=unknown,1=stock48,2=runtime150).
It is not persistent, no GPIO/UART/LCD output is configured, and the RAM
symbol has not yet been linked or observed. Final code 17 means the
bounded observations completed, **not** hardware qualification.
A fault/reset may prevent the last record from being written.
The pure gate has fake-probe test cases for ordering and early rejection;
no host test, compilation or hardware test has been executed.

## Non-negotiable flash, data and recovery preservation rules

The owner has verified on this UV-98 Plus that switching between stock firmware
and nicFW/Nick firmware leaves each firmware's previously stored frequencies,
memory banks and settings available when switching back. Treat this as a
required compatibility behaviour, not as permission to assume the underlying
partition layout is already known.

The current evidence points to more than one storage domain:

- The AT32F423 has main internal Flash, a separate information block containing
  boot memory and user-system data, and SRAM. The exact device and its boot
  configuration still need confirmation on this radio.
- The related RT880/UV-98 firmware research identifies a separate SPI NOR
  storage chip. The existing `crates/nor-read` code is deliberately read-only
  and its 4 MiB capacity is a related-board profile, not a confirmed chip
  identification for this physical unit.
- nicFW documentation describes firmware flashing separately from full
  storage-chip backup/restore. This supports treating firmware image space and
  radio data storage as separate concerns, but does not by itself prove every
  firmware's exact write boundaries.

Until the complete memory map and flashing protocol are verified, the following
rules are mandatory:

1. Never erase, program, format, migrate, or initialize external SPI NOR from
   Stage0 or the new firmware. Read-only access only, and only after the chip,
   capacity, address map and ownership are confirmed.
2. Never overwrite the AT32 boot memory, user-system data, option/protection
   configuration, calibration data, or any unknown/reserved region.
3. Never change the existing linker/application boundary based only on the
   related-board research profile. Confirm the actual loader image and write
   ranges first.
4. Preserve firmware-specific settings and codeplug data exactly as found.
   No automatic defaults, conversion, cleanup, or migration may run during
   firmware startup. Any future migration must be explicit, backed up, and
   reversible.
5. Before the first flash of custom firmware, obtain and verify a complete
   backup of the external storage chip and preserve a known-good stock/nicFW
   recovery route. A backup is not considered verified until its size and
   integrity can be checked and restoration is understood.

### Recovery / bootloader must remain available

The existing hardware bootloader/recovery entry is a permanent requirement.
nicFW's published UV-98/RT-880 instructions describe entering flash mode by
powering on while holding PTT; the owner also confirms a physical button-held
startup recovery mode on this unit. The exact button, boot-mode signal and
loader write boundaries must be confirmed on the physical UV-98 Plus before
flashing custom code.

No custom firmware change may replace, patch, disable, relocate, or erase the
bootloader; alter boot-selection pins or user-system-data boot settings; or
make the recovery entry dependent on the custom application. The radio must
remain recoverable with the existing hardware procedure even if the custom
application is corrupt or absent. If that cannot be guaranteed, do not flash.

## Not yet qualified

- Exact MCU/PCB revision and bootloader entry contract.
- Application flash boundary and recovery procedure on this physical unit.
- Physical DMA channel activity/ownership, watchdog state, inherited peripheral and GPIO ownership.
- Clock source accuracy, oscillator tolerance, voltage/flash timing, and any
  clock transition sequence.
- LCD controller, wiring, reset/backlight polarity, and SPI timing.
- RF shutdown state, BK4819/SI4732 wiring, and TX interlocks.

No build, test, GitHub Actions run, hardware test, or flash operation is part of
this source change. Builds remain user-run to conserve Actions minutes.

### Offline-Vektortabellenprüfung (28.12.2026)

[Speicherlandkarte, Abschnitt 18](MEMORY-AND-BOOT-MAP-UV98-PLUS.md#18-statische-dreifachprüfung-der-startvektoren-28122026)
dokumentiert drei unabhängige Stock-Referenzbilder mit exakt gleicher
120-Wort-Vektortabellenform und Reset 0x08002AC1, aber unterschiedlichen
MSP-Werten. Cortex-M-RT 0.7.7 für Stage0 enthält `set-sp` und `set-vtor`;
`__pre_init` ist ein Hook innerhalb der Runtime, kein Beweis, dass bereits
vor deren Ausführung Stack, VTOR, CPU-Kontext oder NMI/Fault-Eigentum bekannt
waren. Die aktuelle Stage0-Platzierung bleibt unverändert. Kein ungeprüfter
Wechsel auf einen der Stock-MSP-Werte, keine neue GPIO/UART/LCD-Routine.

`tools/audit_uv98_image.py` berichtet nun zusätzlich, ob eine Kandidaten-BIN
mit tatsächlicher ELF-Vektortabellenlänge von 480 Byte die SDK-Form besitzt:
reservierte Nullpositionen, alle aktiven Thumb-Ziele, Dateibereich und
file-backed executable ELF-Segmente. Für Referenz-BINs ohne ELF nur
Form/Adressplausibilität, keine Segment-Evidenz; Resetgleichheit separate
Beobachtung, kein zwingendes Loaderkriterium. Ein anderes Vektorprofil oder
Fehler werden ausdrücklich gemeldet; der frühere Exitcode bezieht sich
weiterhin nur auf ELF-/BIN-Loadbytegleichheit. Keine automatische
Flashfreigabe. Vier zusätzliche synthetische Hosttestfälle wurden vorbereitet,
aber nicht ausgeführt. G0/G1/G2 bleiben offen; kein Build gestartet.

### Host-Testnachweis (28.12.2026, 19:18 MEZ)

Getesteter Dev-Stand: `8dd2ccc1a1cb6642e8e40d17e30bf1365dfd0fc7`.
Die vier Python-Dateien aus diesem Commit wurden vor dem Test mit ihrer
Git-Blob-SHA bytegenau abgeglichen:

| Datei | Blob-SHA |
|---|---|
| tools/check_elf.py | `a572dd93f5f06bd1711a4bdd1a4924e6e44e3fee` |
| tools/test_check_elf.py | `7f93aaa7f9171eb6680f548f6b3deb6813c4ed12` |
| tools/audit_uv98_image.py | `0a46b201d42211a87618ac0b507e0fc4ffb5600d` |
| tools/test_audit_uv98_image.py | `03092353fae79ed3000260a183263bc6e2667940` |

Python 3.12.16; aus isolierter Kopie:
`PYTHONDONTWRITEBYTECODE=1 python3 -m unittest -v test_check_elf test_audit_uv98_image`.
**26/26 bestanden** (17 Layout-, 5 Image-Audit-, 4 Vektor-Fälle).
Zusätzlich die separate NicSure V1.16-BIN (251904 Byte, SHA-256
`eaef215cc7084dcd94281bbffb7ab6e2dd1e79ce135f01c90e3dbc691dd16bfc`,
Git-Blob `04e7f868beaa93a7ccfd196caa7c00017dcc938d`) als Referenz gelesen.
Vollständige Formprüfung: 480 Byte, MSP 0x200099C8, Reset 0x08002AC1,
keine ungültigen Zielbereiche, fehlenden aktiven Vektoren oder nichtnulligen
reservierten Wörter. Ohne ELF keine Aussage zur tatsächlichen ausführbaren
Segmentbelegung der Stock-BIN. Hardwarequalifikation/Flashfreigabe bleiben
false. Keine Firmware kompiliert/erzeugt, keine COM- oder Hardwarekommunikation.

### Reine Rust-Hosttests (28.12.2026, 19:48 MEZ)

Ausgangsstand `4fb8c5cf2137e60718751f06677609901a26630f`, unveränderte
Git-Blobs `d39fd627a147fa8fdc6564c4f2f19614c0b3cfff` (meter.rs) und
`2e50b3eb13a3504261cec6348259595774d21b6a` (startup_gate.rs) als isolierte
Hostdateien bytegenau überprüft. Rust 1.86.0 (05f9846f8, x86_64-unknown-linux-gnu),
offizielle Rust-Archive und SHA-256 abgeglichen; Compiler und Standardbibliothek
nur temporär genutzt. Je Datei `rustc --edition=2021 --test <datei> -o <host-test>`,
danach Hosttest ausgeführt. **8/8 bestanden.** Keine ARM-Crosskompilierung,
kein Firmware-Build, keine COM-Verbindung, keine RF-/Hardware-Operation.

Anschließend ausschließlich `#[cfg(test)]`-Abschnitte erweitert:
- `crates/handheld-ui/src/meter.rs` Blob `c33d18233d89c2d3b85d2a63890b8b7db3446ea4`:
  alle 512 × 512 gültigen Rohwert-/Rauschbodenpaare (262144) als tatsächliche
  Rust-Ausführung, Monotonie und Sättigung, fehlende/ungültige Messung; 4/4 Tests.
- `firmware/src/startup_gate.rs` Blob `805cce745a8a1f68f87d21019fdb9d22020b2702`:
  alle 4 × 5 × 2 × 2 × 4 Eingabekombinationen des Fake-Probe-Modells (320),
  exakt erwarteter Beobachteraufruf-Präfix, vollständiges Statusprotokoll und
  erste Abbruchbedingung; 5/5 Tests.

**Erweiterter Stand: 9/9 Host-Rust-Tests; 26/26 Python-Tests zuvor am
unveränderten Audit.** Die Rust-Tests bestätigen ausschließlich die Logik
an künstlichen Zuständen und die mathematische relative Zeigerposition.
Kein Nachweis von Registerwerten, physischem Resetpfad, MCU-Identität,
Loader-/Erasegrenzen, Anzeige/RF oder sicherem Anwendungsstart. Keine Flashfreigabe.

### Erster realer lokaler ARM-Link und Vektor-Fund (28.12.2026, 21:54 MEZ)

Quellenbasis `99c6723de364698630e3ec98561a08e77edb5935`: GitHub-Export
mit 1076 exportierten Blobs (SHA/Modus/Länge bytegenau abgeglichen; 15
in `.gitattributes` ausdrücklich ausgenommene historische Artefakte/Bilder).
Offizielle Rust-Archive jeweils gegen die offiziellen SHA256-Dateien geprüft:
rustc 1.86.0 05f9846f8, Cargo 1.86.0 adf9b6ad1, LLVM 19.1.7,
x86_64-Host und `thumbv7em-none-eabi`-Ziel-stdlib. Temporäre Toolchain;
kein COM-Gerät und keine Actions.

- Der erste unveränderte `cargo build --locked -p uv98-stage0 --release
  --target thumbv7em-none-eabi` scheiterte am veralteten Lock-Eintrag:
  `uv98-clock-profile` fehlte. Ein alleiniger lokaler Eintrag ermöglichte
  den ersten ARM-Link. ELF-Layout PASS (SHA256
  `bb40a504e2f60ead15d94c9925f6c1a7b373d50f501fafa8fc2a46cb7ac98247`).
  436 Vektorbytes/109 Worte, MSP 0x2000C000, Reset 0x080029B5.
  Die strengere vollständige Referenzformprüfung schlug fehl.
- Ursachenanalyse: AT32F423 PAC 0.4.0 liefert nur 93 externe Vektoren
  und eine abweichende Maske: nichtnullige Referenz-Reserved-Indizes
  64/107/108, fehlende Referenz-Handler an 59–61, 72–76, 84/85/97
  sowie fehlender Tabellenrest 109–119. Der verifizierte Artery-SDK-Blob
  `11ac3ab19606be76143f5a2507c86459c3ac0962` (Commit
  `535245f3b5155c18a4998cc7b1a33478604828a9`) hat 104 externe Slots;
  alle 120 Worte und 38 Reserved-Nullpositionen stimmen mit den drei
  dokumentierten Stock-Referenzformen überein.
- Stage0 allein verwendet nun den `device`-Modus von Cortex-M-RT und eine
  eigene, ausschließlich aus der belegten Slot-/Reserved-Maske abgeleitete
  externe Tabelle. Alle 71 aktiven externen Einträge verweisen auf den
  vorhandenen terminalen `DefaultHandler`; reservierte Einträge sind 0.
  Keine funktionalen IRQ-Handler, keine neue Peripherieinitialisierung.
  PAC-Runtime nur aus Stage0 entfernt, Lock an dessen Abhängigkeiten
  angepasst. Die übrigen Firmwareprofile/PAC-Verwendungen unverändert.
  `device.x` prüft nach der Linker-Sektionsdefinition die vollständige
  Tabellengröße mit ASSERT. Ein absichtlich auf 103 verkürzter lokaler
  Tabellenversuch scheiterte erwartungsgemäß am Linker; danach Original
  wiederhergestellt und erfolgreich neu gebaut.
- Korrigierter Build: `cargo build --locked --offline -p uv98-stage0
  --release --target thumbv7em-none-eabi`. ELF-Layout PASS und komplette
  Referenzform PASS inklusive file-backed executable targets; wiederholter
  Link lieferte denselben SHA256
  `4c3bb497b2f25e4c6c162b300e8c6c6184489343d20fd14a9a2e9599292053fc`
  (57992 Byte inkl. Debug-Informationen). Ein bereits vorhandener
  dead_code-Hinweis für `enabled_channel_mask` bleibt, keine Buildfehler.
  Die Audit-Bytes wurden nur in Python-RAM aus den verifizierten ELF-Load-
  Bereichen rekonstruiert, ohne speicherbares Flash-Image zu erzeugen:
  2204 file-backed Bytes, SHA256
  `7fee7c3517f3d37a827fb71676514d41277c1c5f1a37dfa150ea570269f90630`,
  keinerlei Mismatch, 4 Byte statisches RAM. Das ist weder ein
  vollständiger 251904-Byte-Container noch eine Erase-Grenzenprüfung.
- Vektortabelle 480 Byte bei 0x08002800; Reset 0x080029E1 ist gültig
  im verlinkten ausführbaren Bereich, unterscheidet sich aber nach wie vor
  vom Stock-Reset 0x08002AC1. MSP 0x2000C000; kein erzwungenes Kopieren
  eines Stock-MSP. `hardware_qualified=false`, `flash_authorized=false`.
- Regressionen am selben Stand lokal neu ausgeführt: 26/26 Python,
  5/5 Gate und 19/19 UI/Bridge-Hosttests, insgesamt 50.
  Kein Gerätetest. Stage0 bleibt reine Beobachtung mit RAM-Status und
  Idle-Ende, ohne Display/RF/TX; kein freigegebener Test-Flash.

### Historische UV98-Plus-Gerätebelege und zusätzlicher Loader-Takt (28.12.2026, 22:09 MEZ)

Die im Repository erhaltenen historischen Berichte nennen ein **UV-98 Plus**
und nicht nur ein verwandtes RT-880. Sie beschreiben ein anderes Gerät,
nicht den konkreten Ziel-Apparat dieses Entwicklungszweigs:

- `FIRST-LIVE-TEST-RU.txt` (`222c43264fc800029c8d8f391ba8e65d949e79aa`):
  0.1.0 über Loader akzeptiert, danach schwarzer Bildschirm/Resets. Stock
  wiederhergestellt; ACK ist kein Anwendungsstart.
- `THIRD-LIVE-TEST-RU.txt` (`eff1b9c80ba26fe566d39ccfe1f269db7ecb2b89`):
  der lokale UART-Beobachter 0.1.2 lieferte 13 vollständige Frames,
  CPUID 0x410FC241, PID 0x700A3246, Serie 0x1200, Flash 256 KiB und
  Loader-Eintritt mit MSP 0x200099C8, CONTROL 4/IPSR 0. Die beobachteten
  CRM-Wörter 0x03008983/0x00041801/0x4000100A/0x000F1000 ergeben nominal
  24 MHz Core, 12 MHz APB1, 24 MHz APB2. Es war zuvor irrtümlich nur ein
  48-MHz-Profil in einem Teil des frühen Diagnosepfads vorgesehen gewesen.
- `FOURTH-LIVE-TEST-RU.txt` (`33902129b3074519922218c21732c5168994526f`):
  0.1.3 erreichte Rust-Start über den zuvor erprobten HICK8/UART-Bootstrap
  mit Stock-ähnlichen Vektoren; 0.1.5 erreichte READY mit korrektem
  NOR-Kalibrierblock, aber weißem Bildschirm; 0.1.6 zeichnete nach Wechsel
  zu SPI3 Mode0/Div8 und einer gemeinsamen SPI-Initialisierungsfolge
  erfolgreich. Die Einzelursachen der gleichzeitig geänderten Parameter sind
  nicht isoliert.
- `FIFTH-LIVE-TEST-RU.txt` (`e005e1ee36535a2125242ccfb02a238778e291f8`):
  0.1.7-r2, portrait 240×320/MADCTL08, Menü und Tasten bestätigt; erneuter
  READY-Log. Keine gesonderte Messtechnik für Farben, Timings oder jede
  Platinenrevision. Vor einer eigenen Start-BIN sollten genau diese
  qualifizierten Quellpfade und die heutigen Unterschiede abgeglichen werden,
  nicht eine völlig neue Takt-/SPI-/RF-Sequenz geraten.

Die Stage0-Beobachtung kann nun den dokumentierten 24-MHz-Loader-Eintritt
separat klassifizieren. Pure `Snapshot::loader24_profile()` verwendet
dieselben strikten Taktfeldprüfungen wie die vorhandenen Profile, keine
Taktkonfiguration. Stage0 behandelt sie ausschließlich als Beobachtungstag 3
(bisherige Tags 1/2 und Statuscodes unverändert); keine Aktivierung von LCD,
RF, GPIO, IRQ, Flash oder Watchdog. Unbekannte/abweichende Taktfelder
bleiben abgewiesen. Host-Clockprofiltest anhand der echten dokumentierten
Registerwörter und einzelner Bitabweichungen; 7/7 Clocktests, alle 5/5 Gate-
Tests mit 384 Kombinationen, zusätzlich 19/19 UI und 26/26 Python erneut PASS.

Mit dem im Projekt dokumentierten rustc/cargo 1.99.1 (rustc 58cf8f9c3,
LLVM 23.1.1) erneut lokal ARM gebaut: 480 Vektorbytes, 2444
file-backed Flash-Bytes, 4 Byte statisches RAM. ELF SHA256
`1f4fe53699b024cb0a2a02c523a280560592686af5e44b5787900025833ad92a`
(55368 Byte inklusive Debugdaten); reine Audit-Bytes in RAM SHA256
`4d7cfdf1417280c0e641dcd722ba78ef55efc99231eebf38ef5093c920338233`.
ELF-Layout, Referenzform und executable targets PASS, keine BIN für
Geräteschreiben erstellt. Reset weiterhin 0x080029E1 statt Stock
0x08002AC1; MSP weiterhin 0x2000C000, nicht ungeprüft geändert. Hardware-
Qualifikation und Flashfreigabe bleiben false. Bestehende dead_code-Warnung
unverändert. Kein physischer Takt oder Board-Nachweis auf Zielgerät.
