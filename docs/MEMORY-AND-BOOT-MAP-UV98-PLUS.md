# UV-98 Plus – Speicher- und Bootloader-Landkarte

**Status:** Recherche- und Schutzdokument, keine Freigabe zum Flashen.  
**Arbeitsbranch:** `development`  
**Grundregel:** Unbekannte oder nicht eindeutig zugeordnete Bereiche bleiben unangetastet.

## 1. Kurzfassung

Es gibt derzeit keine belastbare, vollständige Speicherkarte für genau dieses physische UV-98-Plus-Gerät. Wir können die Architektur des als Ziel angenommenen AT32F423 beschreiben und verwandte RT-880-Unterlagen auswerten. Daraus folgt aber noch keine sichere Anwendungs-Flash-Grenze für dieses konkrete Gerät.

Insbesondere sind drei Dinge auseinanderzuhalten:

1. Der im AT32F423 integrierte Hersteller-Bootloader im separaten Information-/Boot-Speicher.
2. Der vom Besitzer bestätigte PTT-beim-Einschalten-Recovery-/Flash-Modus. Dass dieser Modus funktioniert, ist am Gerät bestätigt; ob er direkt den internen AT32-ROM-Bootloader, einen vorgeschalteten Loader oder eine andere Bootauswahl nutzt, ist noch nicht nachgewiesen.
3. Der eigentliche Radio-Firmwarebereich sowie ein in verwandten RT-880-Unterlagen beschriebenes externes SPI-NOR. Die genaue Zuordnung von Firmware, Codeplug, Einstellungen und Kalibrierung ist noch nicht vollständig verifiziert.

## 2. Interner AT32F423-Speicher – Herstellerarchitektur

Laut AT32F423 Series Reference Manual Rev 2.03 besitzt die 256-KB-Variante folgende Bereiche:

| Bereich | Adresse | Größe | Bewertung für unser Projekt |
|---|---|---:|---|
| Main Flash, Bank 1 | `0x08000000–0x0803FFFF` | 256 KiB | Enthält ausführbaren Anwendungscode und/oder Loader-Daten; tatsächliche Belegung im Radio unbekannt |
| Boot memory | `0x1FFFA400–0x1FFFF3FF` | 20 KiB | Hersteller-Bootloader; niemals beschreiben oder löschen |
| User System Data (USD) | `0x1FFFF800–0x1FFFF9FF` | 512 B | Bootauswahl-/Schutz-/Systemkonfiguration; niemals verändern |
| Reservierter oberer Bereich | u. a. `0x1FFFFA00–0x1FFFFFFF` | – | Nicht verwenden |
| SRAM | `0x20000000–0x2000BFFF` | 48 KiB | Flüchtiger Arbeitsspeicher, kein Firmware-Speicher |

**Wichtige Einschränkung:** AT32F423-Familie gibt es mit unterschiedlichen Main-Flash-Größen. Die Tabelle gilt nur, wenn der konkrete Chip tatsächlich die 256-KB-Variante ist. Die bisherige Firmware-Identitätsprüfung erwartet 256 KiB, aber diese Annahme ist noch nicht durch einen ausgelesenen Chipaufdruck oder einen verifizierten Geräte-Dump bestätigt.

Der Hersteller beschreibt Bootauswahl über BOOT0 und nBOOT1 (im User System Data). Die interne Boot-ROM/Boot-memory-Funktion kann Flash-Programmierung über unterstützte serielle/USB-Schnittstellen bereitstellen. Das ist nicht automatisch identisch mit dem am Radio beobachteten PTT-Recovery-Verfahren.

## 3. Externer SPI-NOR – verwandte RT-880-Forschung

Die vorhandenen RT-880-Unterlagen und der Quellcode in `crates/nor-read` sprechen für einen separaten SPI-NOR-Baustein. Das verwandte Boardmaterial nennt einen W25Q32 mit 4 MiB.

Bekannte Forschungsdaten aus dem vorhandenen Code:

- angenommene Kapazität: 4 MiB (`0x000000–0x3FFFFF`)
- gewöhnlicher SPI-NOR-READ-Befehl: `0x03`
- im verwandten Firmwarebild beobachteter Lesehelfer: `0x08025D30`
- Kalibrierungsbereich im vorhandenen Profil: Startadresse `0x000000`, Länge 4096 Byte

**Nicht bestätigt am konkreten UV-98 Plus:** Hersteller/Typ des tatsächlich bestückten NOR, Kapazität, vollständige Adressbelegung, Firmware-Slots, Codeplug-Slots, Settings-Slots und Kalibrierungsformat/-umfang. Die 4-MiB-Grenze ist derzeit nur ein verwandtes Boardprofil. `crates/nor-read` ist ein begrenzter Nur-Lese-Treiber und kein vollständiges Backup-Werkzeug.

## 4. Aktuelle Linker-Grenze – ausdrücklich nicht freigegeben

`firmware/memory.x` verwendet derzeit:

- FLASH Start: `0x08002800`
- FLASH Ende exklusiv: `0x08040000`
- RAM: `0x20000000–0x2000BFFF`

Diese Grenze stammt aus verwandter RT-880-Forschung. Sie ist **nicht** als sichere UV-98-Plus-Anwendungsgrenze qualifiziert. Der Bereich `0x08000000–0x080027FF` darf nicht allein aufgrund der aktuellen Linkerdatei als vollständig verstandener Bootloaderbereich angesehen werden. Vor einer Freigabe müssen tatsächliches Loader-Image, Firmware-Image, Flasher-Schreibbereiche und mögliche Schutz-/Metadatenbereiche abgeglichen werden.

Bis dahin bleibt die aktuelle Linkerdatei ein Forschungsprofil. Kein Flash-Vorgang darf aus ihr abgeleitet werden.

## 5. PTT-Recovery – bestätigtes Geräteverhalten

Der Besitzer hat am konkreten Gerät bestätigt:

- Gerät ausschalten.
- PTT gedrückt halten.
- Gerät einschalten.
- Display bleibt dunkel.
- Der Recovery-/Flash-Modus wird dennoch erreicht und funktioniert.

Damit ist der physische Einstieg praktisch bestätigt. Die genaue interne Implementierung, das verwendete Bootziel, die Schnittstelle und die vom PC-Flasher beschriebenen Adressbereiche sind noch offen.

**Unveränderliche Anforderung:** PTT-Recovery muss nach jedem zukünftigen Firmwareversuch weiterhin erreichbar sein – auch wenn die eigene Anwendung beschädigt oder nicht vorhanden ist. Kein eigener Code darf Bootmemory, USD, BOOT-Konfiguration, Reset-/Bootpfad oder den bestehenden Loader verändern.

## 6. Firmware-spezifische Daten und Speicherbänke

Der Besitzer hat außerdem am Gerät beobachtet, dass Stock-Firmware und NicSure/Nick-Firmware nach dem Wechsel jeweils ihre zuvor gespeicherten Frequenzen, Speicherbänke und Einstellungen wieder vorfinden.

Das ist eine verbindliche Kompatibilitätsanforderung. Es beweist jedoch noch nicht, ob die Firmwarevarianten getrennte physische Adressbereiche, getrennte Dateisystem-/Slot-Strukturen, unterschiedliche externe Speicherchips oder eine andere Zuordnung verwenden.

Daher gilt:

- keine Formatierung oder Initialisierung des externen NOR
- keine Änderung unbekannter Datenblöcke
- keine automatischen Defaults oder Codeplug-Migrationen
- keine Lösch-/Schreibtests zur Ermittlung von Speichergrenzen
- Originaldaten und firmware-spezifische Speicherinhalte müssen erhalten bleiben

## 7. Schutzmatrix

| Speicher/Struktur | Aktueller Kenntnisstand | Regel |
|---|---|---|
| AT32F423 Boot memory | Herstelleradresse bekannt, physische Bestückung/Zuordnung noch abzugleichen | **Nie schreiben/löschen** |
| AT32F423 USD | Herstelleradresse bekannt; enthält boot-/schutzrelevante Systemdaten | **Nie verändern** |
| AT32 Main Flash | Familienkarte bekannt; genaue Belegung im Radio unbekannt | Erst nach Dump-/Flasher-Abgleich freigeben |
| Externes SPI-NOR | Auf verwandtem Board belegt; Chip und Kapazität im Gerät nicht bestätigt | Bis zur Identifikation nur unangetastet lassen |
| Kalibrierungsdaten | Verwandtes Profil: NOR ab Adresse 0, 4096 Byte | **Nicht verändern** |
| Stock-Codeplug/Settings | Verhalten am Gerät beobachtet; Adressbereiche unbekannt | Erhalten |
| NicSure-Codeplug/Settings | Verhalten am Gerät beobachtet; Adressbereiche unbekannt | Erhalten |
| PTT-Recovery | Einstieg am Gerät bestätigt; Implementierung unbekannt | Muss erhalten bleiben |

## 8. Was für eine belastbare Freigabe noch fehlt

Vor dem ersten Flash brauchen wir:

1. Vollständiges NicSure/Nick-Full-Backup mit dokumentierter Dateigröße und Prüfsumme.
2. Nach Möglichkeit einen zweiten unabhängigen Lesevorgang und Vergleich der Dumps.
3. Klärung, welche Speicher der Full-Backup-Dialog tatsächlich ausliest: nur externes NOR, MCU Main Flash, Bootmemory/USD oder mehrere Bausteine.
4. Dokumentation der Flasher-Operationen: Chip-Auswahl, Startadresse, Länge und ob Erase/Write außerhalb des Anwendungsbereichs erfolgt.
5. Bestätigung von MCU-Typ und Flash-Größe anhand des realen Chips bzw. eines verlässlichen Geräte-Readbacks.
6. Abgleich des vollständigen Original-Dumps mit den Firmware-Images und der aktuellen Linkergrenze.
7. Praktisch nachvollziehbarer Rückweg zur funktionierenden NicSure-/Stock-Version.

Ein als „Full Backup“ bezeichnetes Image ist erst dann ein vollständiges Geräte-Backup, wenn klar ist, welche Chips und Adressräume enthalten sind. Ein einzelner externer NOR-Dump sichert nicht automatisch den internen MCU-Flash oder dessen Boot-/Systemdaten.

## 9. Quellen und Evidenz

- Artery, **AT32F423 Series Reference Manual Rev 2.03**, insbesondere Kapitel 2 (Memory resources, Boot modes) und Kapitel 5 (Flash memory architecture, USD):
  - https://www.arterychip.com/download/RM/RM_AT32F423_EN_V2.03.pdf
- Artery, **AT32F423 Series Datasheet**, Boot modes und Bootloader-Schnittstellen:
  - https://www.arterychip.com/download/DS/DS_AT32F423_V2.02_EN.pdf
- Projektdatei `firmware/memory.x`: aktuelle, ausdrücklich nicht hardwarequalifizierte Linker-Forschungsgrenze.
- Projektdatei `crates/nor-read/src/lib.rs`: read-only 03h-Leseprofil, 4-MiB-Annahme und Kalibrierungsbereich aus verwandter RT-880-Forschung.
- Projektdatei `docs/BOOT-SEQUENCE-UV98-PLUS.md`: Start-/Recovery-Schutzregeln und bisherige Qualifikationslücken.
- NicFW-Dokumentation zum Firmware-Flash und separaten Storage-Backup/Restore: Hinweis auf getrennte Vorgänge, aber kein vollständiger Nachweis der physischen Adressbelegung dieses Geräts.

## 10. Arbeitsstatus

Dieses Dokument ist eine Recherchekarte und Schutzvorgabe, keine Flash-Freigabe. Es wurden für diese Dokumentation keine Firmware geflasht, keine Speicherbereiche beschrieben oder gelöscht, keine Builds gestartet und keine GitHub Actions ausgelöst.


## 11. Radtel-Original-Firmware und Update-Tool – zusätzlicher Reverse-Engineering-Befund

Eine öffentlich zugängliche Drittanbieter-Reverse-Engineering-Sammlung für den RT-880 enthält sowohl ein RT-880-Firmware-Update-Tool als auch zwei Intel-HEX-Datensätze: einen allgemeinen RT-880-Datensatz und einen ausdrücklich als UV-98-Plus bezeichneten Datensatz. Das ist besonders wertvoll, weil wir damit nicht nur eine vermutete Linkergrenze, sondern die vom Update-Paket verwendete Firmware-Adressierung sehen.

### 11.1 Vom Update-Paket verwendeter Anwendungsbereich

Die analysierte Update-Implementierung:

- legt einen Firmware-Puffer von 251.904 Byte an;
- sendet ihn in 1.024-Byte-Blöcken;
- sendet insgesamt 246 Blöcke;
- verwendet beim HEX-Import den Offset `0x2800` als Beginn des Puffers;
- sendet die PTT-beim-Einschalten-Prozedur als Update-Vorbereitung über die serielle Verbindung mit 115200 Baud.

251.904 Byte entsprechen exakt `0x3D800`. Wenn der Bootloader den ersten übertragenen Pufferbyte – wie vom HEX-Import vorausgesetzt – auf Main-Flash-Adresse `0x08002800` abbildet, ergibt sich der zusammenhängende Update-Schreibbereich:

- Start inklusive: `0x08002800`
- Länge: `0x3D800` Byte
- Ende exklusiv: `0x08040000`

Das stimmt mit der bisherigen `firmware/memory.x`-Grenze überein. Damit ist diese Grenze nun durch einen konkreten RT-880/UV-98-Update-Paket-Quellcodepfad zusätzlich gestützt – aber noch nicht durch eine Messung am Besitzergerät oder durch einen Mitschnitt des Bootloaders bestätigt. Es ist daher eine **starke Referenz-Evidenz, keine Flash-Freigabe**.

### 11.2 Tatsächliche Intel-HEX-Datenbereiche

Die beiden in der Sammlung enthaltenen HEX-Dateien wurden hinsichtlich ihrer Datenrecords ausgewertet:

| Datensatz | Erste Datenadresse | Letzte Datenadresse | Datenbytes in HEX-Records |
|---|---:|---:|---:|
| RT-880 allgemein | `0x08002800` | `0x0802B22B` | 166.444 |
| UV-98 Plus | `0x08002800` | `0x080202FB` | 121.596 |

Beide Datensätze verwenden Extended Linear Address Records für die Flash-Regionen ab `0x08000000`, `0x08010000` und `0x08020000`. Die HEX-Datenrecords sind deutlich kleiner als der vom Update-Tool übertragene 251.904-Byte-Puffer. Das Tool initialisiert den Puffer vor dem Einlesen mit Nullen und überträgt anschließend den gesamten Puffer. Deshalb darf man die letzte belegte HEX-Datenadresse **nicht** mit dem Ende des Update-Schreibbereichs verwechseln.

### 11.3 Vektortabelle und Reset-Einstieg

Der UV-98-HEX-Datensatz beginnt bei `0x08002800`. Die ersten Vektortabellenwörter enthalten laut Datensatz:

- Initial Stack Pointer: `0x2000ADC8`
- Reset Handler: `0x08012AC1` (Thumb-Bit gesetzt; Instruktionsadresse `0x08012AC0`)

Das ist ein plausibler Cortex-M-Anwendungsvektor am Anfang des übertragenen Images. Der Reset-Vektor liegt innerhalb des oben beschriebenen Anwendungsbereichs.

### 11.4 Was dieser Befund nicht beweist

- Die öffentlich verfügbare Sammlung ist eine Drittanbieter-Rekonstruktion, nicht der offizielle Quellcode des Radtel-CPS oder des Bootloaders.
- Der Update-Hostcode zeigt den Puffer und das Blockprotokoll; die endgültige Flash-Zieladresse wird vom Radio-Bootloader interpretiert.
- Der Befund beschreibt den internen MCU-Firmware-Updatepfad. Er beschreibt **nicht** die externe SPI-NOR-Belegung, Codeplug-Speicherbänke oder den vollständigen Full-Backup-Umfang.
- Er beweist nicht, dass jede Hardware-/Seriennummernrevision des UV-98 Plus denselben Bootloader und dieselbe Flash-Geometrie verwendet.
- Wir werden die Adresse `0x08002800` erst nach Abgleich mit dem Full Backup und dem tatsächlich verwendeten Updatepaket als möglichen Anwendungsbereich behandeln. Vorher keine Schreibfreigabe.

## 12. CPS-Software – derzeitiger Kenntnisstand

Radtel veröffentlicht eine gemeinsame RT-880/RT-880G-CPS-Reihe und getrennte Firmwarepakete für frühe RT-880-Seriennummern sowie spätere RT-880-/RT-880G-Geräte. Die Versionshistorie nennt unter anderem Korrekturen zu Datenverlust beim Start. Das ist ein weiterer Hinweis, dass CPS-Codeplug-Daten und Firmware-Updatepakete getrennte Untersuchungsgegenstände sind.

Die CPS-Programmdatei selbst wurde in dieser Analyse noch nicht disassembliert. Deshalb liegen noch keine belastbaren CPS-Lese-/Schreibadressen für Kanäle, Zonen, Einstellungen oder Speicherbänke vor. Als Nächstes wäre die Analyse der konkreten CPS-Version und ihrer Kommunikationsbefehle sinnvoll; wir dürfen die CPS-Codeplug-Adressierung nicht aus dem Firmware-Updater ableiten.

## 13. Zusätzliche Quellen

- Drittanbieter-Analyse und RT-880/UV-98-HEX-Datensätze: https://github.com/rampa069/RT880-misc
- Update-Implementierung: https://github.com/rampa069/RT880-misc/blob/main/RT-880_V1.06_Upgrade_Tool_250417/update.py
- UV-98-Plus HEX-Datensatz: https://github.com/rampa069/RT880-misc/blob/main/RT-880_V1.06_Upgrade_Tool_250417/firmware_data_uv.py
- Radtel offizielle Software-/Firmware-Downloadseite (RT-880/RT-880G CPS und Firmwarepakete): https://www.radtels.com/pages/software-download
