# Vollständig verlinkter Display-only-Start: ARM-Emulation

28.12.2026, 23:40 MEZ · **Offline-Nachweis, keine Flashfreigabe.**

## Reproduzierbarer Stand

- Ausgangscommit `0de8b40746cf54bbea971bb6c7de1c858bea34f5`, 1086 exportierte Git-Blobs gegen Git-Objekt-SHA und Länge abgeglichen. Der Firmware-Quellcode wurde nicht geändert.
- Rust/Cargo 1.99.1, thumbv7em-none-eabi, locked Release-Link erneut erfolgreich.
- ELF-SHA256 `c188076ea002c8c00c108f2027a8f018a8e5d2f3322b4a46384978213a75f47f` (Debugpfade können abweichen).
- Der erneute read-only Paket-Audit bestätigt die identische 24356-Byte-Loadspanne einschließlich FF-Lücken, SHA256 `053cf61d984c17aea95597daafc03f62cc5a3ba62c1601dfcdd6e7bb0d68073c`; 24132 File-backed-Bytes. Alle 35 Python-Paket-/ELF-Regressionen erneut PASS.
- Unicorn 2.1.4 und Capstone 5.0.6. Neues Skript `tools/check_first_screen_linked.py` beginnt beim tatsächlichen Resetvektor, führt ARM-Instruktionen einschließlich RAM-Initialisierung, Rust-Startup, RF-Off-Readback und realem SPI3-Treiber aus. Keine Ersetzung oder Überspringung von Firmware-Funktionen. Synthetische MMIO-Register, sofortige Ready-Bits, simulierte RF-Registerantworten. Nur dynamische MMIO-Reads werden gehookt, da breite Read-Hooks in diesem Unicorn-Stand bei IT-Block-Loads einen Emulatorartefakt erzeugten. Der tatsächliche 79-Fall Pre-init-/Terminal-Nachweis aus dem vorherigen Paket bleibt separat.

## Sechs neue vollständige Startpfade

| Modell | Status nach Reset | LCD-Pixelbytes gesehen | Backlight-Anforderung |
|---|---|---:|---|
| Normal | 210, 211, 212, 213, 214 | 307200 | erst nach 41 vollständigen Fenstern |
| PLL lockt nicht | 210, E503 | 0 | keine |
| RF-Readback widerspricht | 210, 211, E507 | 0 | keine |
| SPI-Fehler bei Initialisierung | 210, 211, 212, E508 | 0 | keine |
| SPI-Fehler mitten im ersten UI-Fenster | 210, 211, 212, 213, E50B | 153616 | keine |
| RF-Readback widerspricht nach letzter Pixelzeile | 210, 211, 212, 213, E50A | 307200 | keine |

Alle sechs PASS; gestoppt nach dem vollständigen jeweiligen Status-UART-Frame, nicht als Dauerlauf oder vollständige Terminalroutine. Die normalen ersten zehn Pre-init-Wire-Frames und die anschließenden Statusframes wurden mit Checksumme geprüft. 346 simulierte RF-Register-Lesevorgänge im Erfolgsfall, ausschließlich Off-Registerwörter beim Schreiben, keine RF-/Audio-Gate-HIGH-Anforderung, keine NOR-CS-Auswahl. Beschränkte MMIO-Write-Liste, GPIO-Feld-/Latchmasken, WDT nur Reload, Flash im Emulator schreibgeschützt. Flash-PSR-Latenz ist als zulässiges Register separat behandelt, **kein** physischer Flash-Nachweis.

Im Normalfall schwarzes 240x320-Fenster (153600 Byte), anschließend exakt 40 Fenster mit je acht vollständigen Zeilen (weitere 153600 Byte). Alle 76800 UI-Pixel entsprechen bytegenau dem unabhängig lokal auf dem Host kompilierten Row-Painter:
`f25642d30313c815f38f6032dd9379a12ac66a86c88f6cd6f0882a8b87813385`.
Der Host-Code `tools/render_first_screen_reference.rs` gibt nur Big-Endian-RGB565-Pixel aus, keine Firmware.

```sh
cargo build --locked -p uv98-first-screen --release --target thumbv7em-none-eabi
rustc --edition=2021 -D warnings tools/render_first_screen_reference.rs -o /tmp/first-screen-reference
/tmp/first-screen-reference | sha256sum
python3 tools/check_first_screen_linked.py target/thumbv7em-none-eabi/release/uv98-first-screen
```

## Verbleibende Grenzen

- [x] In diesem Modell vollständiger verlinkter Normalpfad und fünf gezielte Fehlerpfade ohne unbeabsichtigte Beleuchtung bestanden.
- [x] Paketumfang erneut offline beurteilt; öffentliche Wiederherstellungsreferenz unverändert.
- [ ] Keine reale MCU, GPIO-Spannung, HF-Leistung, PLL-/SPI-/WDT-Zeit, Displayfarbe, Taktmessung oder Loader-Erase-Grenze qualifiziert. Der Emulator modelliert perifere Antworten; er ist keine elektrische Board-Simulation und kein Nachweis für jedes Fehlerszenario. Der letzte RF-Fehler ist nach den Pixelbytes, vor der Backlight-Anforderung, nicht nach Hardwareanzeige.
- [ ] Unveränderte Entscheidungspunkte aus [FIRST-FLASH-PREFLIGHT](UV98-PLUS-FIRST-FLASH-PREFLIGHT.md): konkrete Loader-Schreib-/Erase-Grenzen, separate Rückkehr auf Zielstation, geeigneter Flasher und expliziter experimenteller Geräteversuch. Keine Flash-Datei erzeugt, kein COM, kein Gerätezugriff, kein TX.
