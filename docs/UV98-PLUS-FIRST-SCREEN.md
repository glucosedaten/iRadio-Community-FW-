# Display-only Erststart – lokaler Prüfkandidat, nicht zum Flashen freigegeben

## Ziel und Abgrenzung

Separates Workspace-Paket `uv98-first-screen` (kein Default-Member). Ein
beobachtbarer Start mit verkabeltem UART-Status, abgeschalteten RF-Pfaden
entsprechend der verwandten Referenz und zunächst nur der Ein-VFO-Ansicht.
Keine Abstimmung, kein PTT/RX-Betrieb, kein Audio, kein NOR-/Codeplug-/
Kalibrierobjekt, kein Settings-Journal-Schreiber, kein eigener
Watchdog-Start und kein LCD-DMA. Die Beispielfrequenz im Pending-Screen
ist nur ein Anzeige-Preset. Keine Anzeige eines erfundenen Empfangswertes.

## Zusammensetzung

- Verwendet die vorhandenen `uv98-diag-startup`-Assembly- und Runtime-
  Startpfade unverändert, inklusive deren terminaler Fehlerbehandlung.
  Diese sind aus den in [BOOT-SEQUENCE](BOOT-SEQUENCE-UV98-PLUS.md#historische-uv98-plus-gerätebelege-und-zusätzlicher-loader-takt-28122026-2209-mez)
  beschriebenen historischen Tests abgeleitet, nicht an diesem konkreten
  Zielgerät qualifiziert. Der Runtime-Takt ist der bestehende nominelle
  Diagnose-Takt; die physische Frequenz und die 150-MHz-Betriebsgrenze
  sind separat zu prüfen.
- Übernimmt ausschließlich das Referenz-Linkerlayout
  `firmware-diagnostic/memory.x`: Anwendung 0x08002800, linkerbelegte
  Bereiche unter 0x0803F000, 4 KiB Journal-Tail nicht verlinkt; MSP
  0x200099C8, Reset 0x08002AC1 wie dokumentierter Stock-/UART-Test. Keine
  Änderung von Stage0-Linkerlayout oder bestehender Diagnosefirmware.
  Die separat geteilte 120-Wort-Vektortabelle bleibt unverändert in ihrer
  Logik; der Linker prüft exakt 480 Byte.
- Bestehendes `Shutdown::run_once` mit Guard und Registerreadback vor
  Displaykonstruktion; keinerlei RF-Betriebsanforderungen. GPIO-/RF-request
  readback beweist keine elektrische PA-Inaktivität. Bei Fehler terminale
  bestehende Low-/RF-Off-Anforderungen, keine normale Rückkehr.
- Konservatives SPI3 Mode0/Div8 ohne DMA, gleiche Treibersequenz und
  explizite logische RGB565-Wortreihenfolge wie Referenz; tatsächliche
  physische Farbe, Reset, Backlight und Bus-Timing nicht gemessen.
  Backlight bleibt aus bis nach vollständigem FirstFrame und erneutem
  Shutdown-Readback. `present::present` erzwingt exakte Fortschrittswerte
  in maximal 8-Zeilen-Schritten; bei Fehler kein Retry und kein späteres
  Unblank. Vor jeder Portion erneute Readback-Prüfung; terminaler
  Stillstand ohne operative Funktionen und mit begrenzter Watchdogpflege.
  Die beständige Schleife überprüft die Abschaltanforderungen weiter.
- UART-Status 0x210/0x211 (Start/Clocks), 0x212 (RF-Abschaltreadback),
  0x213 (LCD-Initialisierung), 0x214 (vollständige logische Ausgabe und
  Backlight-Anforderung) bzw. E5xx bei Fehler. Status ist Diagnoseevidenz,
  nicht physischer Erfolgsbeweis. Wired UART, kein Funk-TX.

## Lokale Prüfung (28.12.2026, 22:36 MEZ)

Quellenbasis `f8ffdae2d423b724ee3e9d9af685442d3fd1af58`: 1078
exportierte Git-Blobs vollständig nach SHA, Länge und Dateimodus verifiziert.
In isolierter Kopie Rust/Cargo 1.99.1 (58cf8f9c3), Linux x86_64,
`thumbv7em-none-eabi`, Archivprüfsummen wie im Handoff.
Nur explizit neues Paket lokal kompiliert:

```sh
cargo build --locked --offline -p uv98-first-screen --release --target thumbv7em-none-eabi
python3 tools/check_elf.py target/thumbv7em-none-eabi/release/uv98-first-screen --profile diagnostic-0.1.8
python3 tools/check_diag_preinit.py target/thumbv7em-none-eabi/release/uv98-first-screen
```

Der Name des Layoutprofils bezeichnet hier ausschließlich die
historische Referenzplatzierung, nicht die Anwendungsversionsnummer.

- ARM-Link erfolgreich, ohne Buildwarnung. ELF 779528 Byte inklusive
  Debugdaten, SHA256
  `1c5d5ed9d8cf25ffb96e86b8a97195f2e5139754e6291065ea2a5a6276e09623`.
  File-backed Flash 24132 Byte (480 + 22624 + 1028), 224 Byte
  unbelegter Zwischenraum, letztes Loadbyte bei 0x08008723; 8 Byte
  statische RAM-Daten. Der Linker fordert mindestens 8 KiB Abstand zwischen
  statischem RAM und Initial-SP; kein dynamischer maximaler Stackverbrauch
  gemessen. Keine verlinkten Bytes im Settings-Journal oder Loaderpräfix.
- Alle 120 Vektorworte, 38 Reserved-Nullen, ausführbare Handlerziele,
  Stock-Referenz-Reset und Stackprofil korrekt. Offline-Audit-Bytes nur
  temporär im RAM, 24356 B, SHA256
  `053cf61d984c17aea95597daafc03f62cc5a3ba62c1601dfcdd6e7bb0d68073c`,
  alle file-backed Bytes identisch, 224 Zwischenbytes FF. Kein
  vollständiger, freigegebener Updatecontainer.
- `check_diag_preinit.py` mit Capstone 5.0.6/Unicorn 2.1.4:
  **79/79 emulierte Fälle** (53 Startup-, 18 Terminal-, 2 Exception-,
  6 UART-Divisor-Fälle) auf dem obigen exakten ELF bestanden. Prüft
  verlinkten Maschinen-/ASM-Code und modellierte MMIO-Operationen, keine
  gesamte reale LCD-/RF-Ausführung, physischen Takt oder Hardware.
- **130/130 PC-Tests**: 26 Python Layout/Audit, 5 Stage0-Gate, 7 Clock,
  19 UI/Bridge, 19 bestehende Startup-Mockfälle, 15 Shutdown-Mockfälle,
  19 LCD-SPI-Mockfälle, 16 Display-Bus-Integrationstests, 4 neue
  Ablauf-Tests inkl. aller 121 Fehlerpräfixe und exakt 40 Chunks. Eine
  bereits vorhandene dead-code-Warnung beim Shutdown-Hosttest. Kein
  tatsächliches Funkgerät/COM. Stichprobe der verlinkten Symbole ohne
  RadioRuntime-/NOR-/operativen TX-/Settings-Schreibpfad; das ist keine
  allgemeine formale Beweisführung über beliebigen ARM-Code.

Getestete Hauptblobs: Main `a1a0c2fdde39fab5571f1a6441d3553731f0a4a9`;
Present `b0654c7f56791d8ab22ba085b3f18cdebee3e9f5`;
Cargo.lock `6baeafe1d72992f5d02b1e1a447a43f5aae68034`.
Bestehende Startup-Assembly `d12c3be73c9753a562213ab287e6767e122f2796`,
Shutdown `99952e3d5989ec40cf125d5a8d59d4d49425753c` und
LCD-Hardware `1e455ebdcea722f9d34b9edcd1e66302f95c5c76` unverändert.

## Offene Schranken vor einem ersten Geräteversuch

- [x] Getrenntes Display-only ELF, logische Ablauf-/Hosttest- und
  verlinkte Pre-init-Emulationsnachweise, numerisches Layout passend zur
  historischen Referenz.
- [ ] Physische PCB-/Loader-Zuordnung und tatsächliche
  Erase-/Programmiergrenzen der konkreten UV98-Variante. Weder ACK noch
  eine korrekt gelinkte Adresse beweisen, dass der Bootloader erhalten
  bleibt. Keine automatische Komplettauffüllung eines 251904-B
  Updatecontainers: außerhalb der Loadbytes ggf. weitere Daten.
- [ ] Saubere Rückkehrstrategie mit unveränderter Stock-Firmware,
  persönlichem, privat aufbewahrtem NOR-Backup und geprüftem Loader.
- [ ] Displayfarben/Helligkeit und tatsächliche PA-Inaktivität anhand
  geeigneter Geräteprüfung. Erster Flash nur als ausdrücklicher
  gemeinsamer, benutzerseitiger Versuch nach diesen Voraussetzungen.

**Keine Flash-BIN erzeugt oder veröffentlicht. `hardware_qualified=false`,
`flash_authorized=false`.**
