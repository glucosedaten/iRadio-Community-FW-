# UV-98 Plus – abgeleitete Boot-Sequenz

Status: Entwurfs- und Quellcodeabgleich auf `development`. Keine Hardwaremessung, kein Build, kein Flashvorgang.

## Ziel der ersten lauffähigen Stufe

Ein eigenständiger, möglichst kleiner Startpfad für das UV-98 Plus:

1. MCU-Laufzeitstart und sichere Übernahme des Startzustands.
2. Taktquelle und Bus-Takte kontrolliert initialisieren.
3. GPIO-/Busbesitz geordnet übernehmen; nicht benötigte Funk- und PA-Steuerungen bleiben unangetastet bzw. in einem nachweislich sicheren Zustand.
4. LCD-Bus initialisieren.
5. ST7789-Display initialisieren und einen einfachen blauen UV-98-PLUS-Startbildschirm anzeigen.
6. Danach erst Tastatur, Frequenzeingabe und VFO A ergänzen.

In dieser Stufe keine BK4819-Initialisierung, kein Senden, keine Speicher-/Scan-/Dual-Watch-Funktionen und keine zusätzlichen VFOs.

## Quellenvergleich

### Rust-Projekt

- `firmware/src/main.rs` ist derzeit nur ein Build-/Startup-Gerüst: Interrupts sperren und in `WFI` warten. Es konfiguriert weder Board-Takt noch GPIO, LCD oder Funk.
- `crates/diag-startup` enthält bereits einen wesentlich weitergehenden experimentellen Startpfad:
  - frühe Assembly-Übernahme vor RAM-Initialisierung;
  - nach RAM-Initialisierung erneute Prüfung des Startkontexts und der MCU-Identität;
  - begrenzte Registersequenzen zur Stilllegung geerbter Bus-/DMA-/IRQ-Zustände;
  - anschließende Taktinitialisierung mit Readback-Prüfungen.
- Dieser Diagnosepfad ist ausdrücklich kein fertiger Produktstart und darf nicht unverändert als Minimal-Firmware übernommen werden.
- `crates/lcd-at32/src/hardware.rs` bindet SPI3 an die LCD-Pins. Der Konstruktor ist `unsafe` und verlangt ausdrücklich eine qualifizierte Platine, passende LCD-Verdrahtung, Busruhe, Takt- und Pinbedingungen. Er führt selbst noch keine Display-Kommandosequenz aus.
- `crates/display` stellt die Display-Abstraktion bereit; die eigentliche Panel-Initialisierung muss als eigener, kontrollierter Schritt erfolgen.

### RT-880-Referenzanalyse im Rust-Repository

Die statische Analyse des verwandten RT-880-1.16-Images dokumentiert:

- Reset/Runtimestart ruft `SystemInit` auf.
- Die Anwendung konfiguriert danach den Systemtakt.
- Anschließend wird der Vektor-Tabellenzeiger auf den Anwendungsbereich gesetzt und eine kurze Verzögerung ausgeführt.
- Danach folgt die allgemeine Board-Initialisierung.
- NOR-SPI2 und LCD-Initialisierung sind getrennte spätere Schritte.

Die abgeleiteten 48 MHz Core-/12 MHz SPI2-Werte stammen aus der statischen Referenzanalyse und synthetischen Registertests. Sie sind keine physische Messung am UV-98 Plus und werden nicht ungeprüft als feste Sollwerte übernommen.

### Fagci RT-880-Firmware

Der eingesehene C++-Startpfad folgt ebenfalls dem üblichen Muster:

- MCU-/Board-Grundinitialisierung;
- Takt- und Zeitbasis;
- GPIO und Peripherie;
- Display-Initialisierung;
- Laden der Einstellungen und Start der Bedienoberfläche.

Die Reihenfolge ist damit auf hoher Ebene ähnlich. Die konkreten Board-Initialisierungen enthalten jedoch auch geräteabhängige Steuerleitungen. Sie werden nicht pauschal kopiert. Es wird kein Fagci-Quellcode übernommen; die Referenz dient nur zum Vergleich der Ablauflogik.

## Abgeleitete Minimal-Sequenz

Die erste eigene Rust-Bootsequenz soll aus klar getrennten Phasen bestehen:

### Phase A – MCU-Runtime

- Cortex-M-Runtime übernimmt Reset und initialisiert RAM gemäß Linker-/Runtime-Vertrag.
- Interrupts bleiben bis zur kontrollierten Übergabe gesperrt.
- Keine Rust-Ausführung vor abgeschlossener RAM-Initialisierung.
- Keine Annahme, dass geerbte DMA-, SPI- oder Interruptzustände automatisch harmlos sind.

### Phase B – kontrollierte Startübernahme

- Nur die bereits vorhandenen, begrenzten und getesteten Startprüfungen wiederverwenden, soweit sie für den Minimalpfad erforderlich sind.
- MCU-/Flash-Identitätsprüfungen und Fehlerpfad beibehalten.
- Keine Diagnose-UART-, RF-Probe-, NOR- oder Watchdog-Funktionen in den ersten Bildschirmstart hineinziehen, sofern sie dafür nicht zwingend benötigt werden.
- Unbekannte oder nicht geprüfte Board-Steuerleitungen nicht verändern.

### Phase C – Takt

- Taktinitialisierung als eigenständige Funktion mit begrenzten Wartezeiten und Readback.
- Bei Timeout oder unerwartetem Registerzustand kontrolliert anhalten.
- Bus-Taktwerte aus dem gewählten Clock-Profil ableiten, nicht als verstreute Konstanten duplizieren.
- Keine Frequenz-/Timingannahme als physisch bestätigt bezeichnen, bevor sie am Gerät gemessen wurde.

### Phase D – LCD

- GPIO-/CRM-Besitz exklusiv und ohne konkurrierende Register-RMW-Operationen übernehmen.
- LCD-CS inaktiv halten und Reset-/D/C-Leitungen erst nach geklärter Pin- und Pegelzuordnung steuern.
- SPI3 erst bei ruhigem Bus und bestätigtem Takt konfigurieren.
- ST7789-Reset, Wartezeiten, Pixel-Format, Orientierung und Display-On in einer separaten Panel-Init-Funktion kapseln.
- Zunächst nur einen statischen Vollbild-Hintergrund und wenige Text-/Grafikelemente ausgeben.
- Backlight separat behandeln; PA4 wird vom vorhandenen LCD-SPI-Konstruktor ausdrücklich nicht übernommen.

### Phase E – Übergang zur Anwendung

- Nach erfolgreicher Anzeige in eine einfache Hauptschleife wechseln.
- Tastatur/Frequenzeingabe und VFO A kommen erst in einem folgenden, getrennten Schritt hinzu.
- Funkchips und TX bleiben in dieser ersten Boot-Stufe vollständig außen vor.

## Bewusst nicht übernommen

- Keine komplette Fagci-Board-Init.
- Keine ungeprüfte Übernahme von RF-/PA-/PTT-Pinpegeln.
- Keine ungeprüfte Annahme, dass RT-880- und UV-98-Plus-Platinen in jeder Revision identisch sind.
- Keine Änderung am Bootloader, an der NOR-Kalibrierung oder am externen Speicher.
- Kein Flash-Image für das Gerät aus diesem Dokument ableiten.

## Offene Freigabepunkte vor Hardwarecode

1. Die für das konkrete UV-98-Plus verwendete MCU-/Flash- und Linker-Konfiguration muss gegen die vorhandene Wiederherstellungs-/Installationsdokumentation konsistent sein.
2. LCD-Pinbelegung, SPI-Instanz, SPI-Modus, Panel-Reset und Backlight müssen anhand der vorhandenen Referenzen nochmals gemeinsam geprüft werden. Der vorhandene SPI3-Pfad ist ein Kandidat, keine physische Bestätigung.
3. Der genaue Panel-Init-Befehlssatz und die Timingwerte müssen von der passenden Referenz abgeleitet und als nicht gemessen gekennzeichnet werden.
4. Erst nach dieser Prüfung wird der Minimalpfad in `firmware/src/main.rs` integriert. Der Diagnose-Einstieg bleibt getrennt.

## Verifikationsstatus

- Quellcode gelesen: ja.
- Ablaufvergleich Rust / RT-880-Analyse / Fagci: ja, auf konzeptioneller Ebene.
- Hosttests: nicht ausgeführt.
- Cross-Build: nicht ausgeführt.
- GitHub Actions: nicht gestartet.
- UV-98-Plus-Hardwaretest: nicht ausgeführt.
- Flashfreigabe: ausdrücklich nein.
