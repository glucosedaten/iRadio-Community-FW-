# UV-98 Plus – abgeleitete Boot-Sequenz

Status: Implementierungsschritt 1 auf `development`. Kein Build, keine Actions, kein Hardwaretest und kein Flashvorgang.

## Ziel der ersten Stufe

Ein möglichst kleiner eigenständiger Startpfad:

1. MCU-Runtime und kontrollierte Startübernahme.
2. Taktquelle und Bus-Takte kontrolliert initialisieren.
3. Nur LCD-relevante GPIO-/Busressourcen übernehmen.
4. ST7789 initialisieren und einen blauen UV-98-PLUS-Startbildschirm anzeigen.
5. Danach in einer einfachen Schleife bleiben.

Tastatur, Frequenzeingabe und VFO A folgen als nächste Ausbaustufe. BK4819, Senden, NOR-Speicher, Scan, Dual Watch und weitere VFOs gehören ausdrücklich nicht in den ersten Display-Boot.

## Vergleich der Startabläufe

### Rust-Stage0

`firmware/src/main.rs` bindet jetzt `firmware/src/pre_init.s` über `global_asm!` ein. Der eigene `__pre_init`-Hook führt vor `.data`/`.bss` ausschließlich `cpsid i` aus und kehrt ohne Stack- oder RAM-Zugriff zurück. Nach dem Runtime-Start bleibt PRIMASK gesetzt; `main()` wartet weiterhin in `WFI`. Es werden noch keine Takte, GPIOs, LCD- oder Funkbausteine initialisiert.

### Rust-Diagnoseprogramm

`firmware-diagnostic/src/main.rs` (beim letzten Audit: `382264363fcc2fb33cbb683206481b754790805a`) besitzt bereits einen weitreichenden Ablauf:

- `startup::early_quiesce()` und `startup::initialize()`;
- Übernahme der PAC-Peripherie und DWT-Zeitbasis;
- Pin-Aufteilung und Übernahme der RF-Steuerungen;
- RF-Shutdown-Sequenz;
- NOR-SPI2, LCD-SPI3 und Tastatur;
- anschließend App, Speicher und weitere Diagnose-/Radiofunktionen.

**Entscheidung:** Diesen Einstieg nicht kopieren. Für unseren Minimalstart werden nur die nachweislich benötigten MCU-/Clock- und LCD-Bausteine isoliert. RF-, PA-, PTT-, NOR-, UART- und Tastaturpfade bleiben draußen.

### Rust-Startbausteine

- `crates/diag-startup`: enthält frühe Assembly-Übernahme, Identitäts-/Kontextprüfungen, begrenzte Registersequenzen und Taktinitialisierung. Der Hardwareadapter ist experimentell und darf nicht ohne Prüfung als Produktionsstart übernommen werden.
- `crates/clock-profile`: enthält Clock-Profilprüfungen und Takt-/Delay-Konstanten. Die Profilprüfung allein initialisiert keine Takte und misst keinen Oszillator.
- `crates/lcd-at32/src/hardware.rs`: experimenteller SPI3-Transport. Der Konstruktor ist `unsafe`, verlangt eine qualifizierte Platine, stabile Takte, ruhigen Bus und geklärte Pin-/Panelbedingungen. Er führt keine Panel-Kommandosequenz aus.
- `crates/display/src/lib.rs`: enthält eine getrennte ST7789-Panel-Initialisierung und Display-Abstraktion. Die Profilwerte und Timingannahmen stammen aus verwandter RT880-Referenzanalyse, nicht aus einer Messung am konkreten UV-98 Plus.
- `crates/board-pins`: stellt Besitztypen für den verwandten RT880-Pinplan bereit; die Dokumentation sagt ausdrücklich, dass dies keine physische Identifikation des UV-98 Plus ist.

### RT-880-Referenzanalyse

Die statische Analyse des verwandten RT-880-1.16-Images dokumentiert Reset/Runtimestart, Systemtakt, Vektor-Tabellenzeiger, kurze Verzögerung und danach Board-Initialisierung. NOR-SPI2 und LCD werden als getrennte spätere Schritte behandelt.

Die abgeleiteten 48-MHz-Core-/12-MHz-SPI2-Werte stammen aus statischer Analyse und synthetischen Registertests. Sie sind keine physische Messung am UV-98 Plus.

### Fagci RT-880

Der eingesehene C++-Startpfad folgt auf hoher Ebene ebenfalls dem üblichen Muster: MCU-/Board-Grundinitialisierung, Takt/Zeitbasis, GPIO/Peripherie, Display, Einstellungen und Bedienoberfläche. Das stützt die Reihenfolge, beweist aber keine identische Pinbelegung oder Platinenrevision. Fagci-Code wird nicht kopiert; die Quelle dient als Ablaufreferenz.

## Abgeleitete Minimal-Sequenz

### Phase A – MCU-Runtime

- Cortex-M-Runtime initialisiert RAM gemäß Runtime-/Linker-Vertrag.
- Keine Rust-Ausführung vor abgeschlossener RAM-Initialisierung.
- Interrupts bleiben bis zur kontrollierten Übergabe gesperrt.
- Geerbte DMA-, SPI- und Interruptzustände nicht als automatisch harmlos voraussetzen.

### Phase B – kontrollierte Startübernahme

- Nur benötigte Startprüfungen wiederverwenden.
- MCU-/Flash-Identitäts- und Kontextprüfungen sowie begrenzte Fehlerpfade beibehalten, soweit sie mit Stage0-Linker- und Loader-Vertrag vereinbar sind.
- Keine Diagnose-UART-, RF-Probe-, NOR- oder Watchdog-Funktionen in den Displaystart hineinziehen, sofern sie dafür nicht zwingend benötigt werden.
- Unbekannte oder nicht geprüfte Board-Steuerleitungen nicht verändern.

### Phase C – Takt

- Taktinitialisierung als eigenständige Funktion mit begrenzten Wartezeiten und Register-Readback.
- Bei Timeout oder unerwartetem Zustand kontrolliert anhalten.
- APB-/SPI-Takte aus einem einzigen Clock-Profil ableiten.
- Keine Takt- oder Timingannahme als physisch bestätigt bezeichnen, bevor sie am Gerät gemessen wurde.

### Phase D – LCD

- GPIO-/CRM-Besitz exklusiv und ohne konkurrierende Register-RMW-Operationen übernehmen.
- LCD-CS inaktiv halten; Reset-/D/C-Leitungen erst nach geklärter Pin- und Pegelzuordnung steuern.
- SPI3 erst bei ruhigem Bus und bestätigtem Takt konfigurieren.
- ST7789-Reset, Wartezeiten, Pixel-Format, Orientierung und Display-On in separater Panel-Init kapseln.
- Zunächst nur einen statischen Vollbild-Hintergrund und wenige Text-/Grafikelemente ausgeben.
- Backlight separat behandeln. PA4 wird vom vorhandenen LCD-SPI-Konstruktor ausdrücklich nicht übernommen.

### Phase E – Minimaler Hauptlauf

- Nach erfolgreicher Anzeige in eine einfache Hauptschleife wechseln.
- Keine Radio-/RF-Initialisierung in dieser Stufe.
- Tastatur, Frequenzeingabe und VFO A erst danach als separaten Schritt ergänzen.

## Bereits umgesetzter erster Code-Schritt

- `firmware/src/pre_init.s`: stackloser Assembly-Hook `__pre_init`; maskiert konfigurierbare Interrupts vor RAM-Initialisierung und kehrt zurück.
- `firmware/src/main.rs`: bindet den Hook ein und hält Interrupts bis zu einer späteren, geprüften Übergabe gesperrt.
- Bewusst keine MMIO-Zugriffe, keine Clock-Umschaltung, keine GPIO-Pegeländerung, kein LCD und keine RF-Initialisierung.
- Das ist nur eine kontrollierte frühe CPU-Zustandsmaßnahme, keine Aussage über einen sicheren geerbten Hardwarezustand.

## Konkrete Integrationsentscheidung

- `firmware/Cargo.toml` enthält aktuell nur Cortex-M-Runtime, AT32-PAC und Kalibrierungsbibliothek. Die Display- und Startup-Crates sind dort noch nicht als Abhängigkeiten integriert.
- Der Stage0-Einstieg soll nicht direkt von `firmware-diagnostic` abhängen.
- Vor einer Codeintegration müssen die Feature-Abhängigkeiten der Hardwareadapter, die tatsächliche `__pre_init`-Einbindung und der Linker-/Vektorvertrag geprüft werden. Ein bloßes Aufrufen von `startup::early_quiesce()` aus `main()` wäre nicht gleichwertig mit dem Diagnoseprogramm, weil dessen frühe Assembly-Übernahme vor der Rust-Runtime erfolgt.
- Ebenso darf der LCD-Konstruktor nicht aufgerufen werden, bevor Clock-, GPIO- und Busbesitz tatsächlich hergestellt wurden.
- Die Kandidaten PA15 CS, PB3 SCK, PB5 MOSI, PC13 D/C, PC14 RESET sowie SPI3/AF6 stammen aus verwandter RT880-Analyse. Sie sind keine physische Bestätigung für jede UV-98-Plus-Revision. PA4 Backlight bleibt separat und zunächst unangetastet.

## Bewusst nicht übernommen

- Keine komplette Fagci-Board-Init.
- Keine komplette Diagnose-Main-Funktion.
- Keine ungeprüfte Übernahme von RF-/PA-/PTT-Pinpegeln.
- Keine Annahme, dass RT-880 und UV-98 Plus in jeder Revision identisch sind.
- Keine Änderung am Bootloader, an NOR-Kalibrierung oder externem Speicher.
- Kein Flash-Image aus diesem Dokument ableiten.

## Nächste konkrete Codearbeit

1. Minimalen Stage0-Abhängigkeitsgraphen für Startup/Clock/LCD festlegen.
2. Die vor-RAM Assembly-Übernahme und den Rust-Einstieg als getrennte, nachvollziehbare Stufen integrieren.
3. Clock-Readback und terminalen Fehlerpfad isolieren.
4. Erst danach den SPI3-LCD-Adapter unter expliziten Vorbedingungen anbinden.
5. Einen statischen blauen Startbildschirm zeichnen; noch keine Funkinitialisierung.

## Verifikationsstatus

- Erster Assembly-Pre-RAM-Hook committed: ja.
- Quellcode gelesen: ja.
- Ablaufvergleich Rust / RT-880-Analyse / Fagci: ja, konzeptionell und auf Dateiebene.
- Codeänderung an Firmware: erster minimaler Pre-RAM-Hook; keine Peripherieinitialisierung.
- Hosttests: nicht ausgeführt.
- Cross-Build: nicht ausgeführt.
- GitHub Actions: nicht gestartet.
- UV-98-Plus-Hardwaretest: nicht ausgeführt.
- Flashfreigabe: ausdrücklich nein.
