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
- Reset Handler: `0x08002AC1` (Thumb-Bit gesetzt; Instruktionsadresse `0x08002AC0`; am 28.12. anhand des Checksummen-geprüften HEX-Datensatzes korrigiert)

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


## 14. Vom Besitzer bereitgestellte Originaldateien – Analyseprotokoll

Am 18.12.2026 wurden vier Dateien zur read-only Analyse bereitgestellt. Die folgenden Prüfsummen identifizieren exakt die untersuchten Dateien. Die Dateien wurden nicht verändert.

| Datei | Größe | SHA-256 |
|---|---:|---|
| `RT-880_CPS_V1_10_250806_1.zip` | 1.110.056 Byte | `d689bd8d70732d52d904de1c1c57764b944f2a02bd3aec0b33b5740581028b8d` |
| `stock_flashbackup_uv98plus.880spi` | 4.194.304 Byte | `f7ee44ade3f8e08c08ea6040f786f0d2fa9090cd1ac5f4aa6f7aaa4fb2c98091` |
| `RT-880_Upgrade_V1_16_250915 (1).bin` | 251.904 Byte | `eaef215cc7084dcd94281bbffb7ab6e2dd1e79ce135f01c90e3dbc691dd16bfc` |
| `RT880-FlasherX-master.zip` | 217.072 Byte | `2305e594c92d01d9502469fcc2bef56c8c5b310b99e1a9e15d126ce3b8cf7ea1` |

### 14.1 Firmware V1.16 – direkt hochgeladene BIN

Die Datei ist exakt 251.904 Byte groß (`0x3D800`). Die ersten acht 32-Bit-Wörter (Little Endian) lauten:

| Vektorindex | Wert | Interpretation |
|---|---:|---|
| 0 | `0x200099C8` | plausibler initialer Stack Pointer im SRAM |
| 1 | `0x08002AC1` | plausibler Thumb-Reset-Handler; Instruktionsadresse `0x08002AC0` |
| 2 | `0x0801B321` | weiterer Vektoreintrag |
| 3 | `0x080145C9` | weiterer Vektoreintrag |
| 4 | `0x080183B1` | weiterer Vektoreintrag |

Das stützt die Interpretation, dass die BIN ein Anwendungsimage und kein vollständiges Abbild des internen MCU-Flashs ist. Der Reset-Handler liegt nur 0x2C1 Byte nach der vermuteten Basis `0x08002800`. Zusammen mit dem Update-Tool-Befund aus Abschnitt 11 ist `0x08002800` als Image-/Update-Basis stark gestützt, aber noch nicht am konkreten Gerät durch einen internen Flash-Readback bestätigt.

### 14.2 FlasherX-Archiv – Inhalt und Implementierung

Das Archiv `RT880-FlasherX-master.zip` enthält:
- README mit Zweckbeschreibung: plattformübergreifender BIN-Flasher für Radtel RT-880 und iRadio UV-98;
- Avalonia/.NET-8-Projekt und den C#-Quellcode `MainWindow.axaml.cs`;
- `RT-880-V1.15_250612.bin` (251.904 Byte);
- `RT-880_Upgrade_V1_16_250915.bin` (251.904 Byte).

Die im Archiv enthaltene V1.16-Datei ist **bytegenau identisch** mit der separat hochgeladenen V1.16-BIN (gleiche Länge und SHA-256). V1.15 ist nicht identisch; ihre SHA-256 lautet `59f4e40989c8d28b8573a4f2a5b16defcb589a7dbb59adb1a3c628472b22696c`.

Der sichtbare FlasherX-Quellcode zeigt:
- serielle Verbindung mit 115200 Baud, ohne Parität, 8 Datenbits, 1 Stoppbit;
- Lese-Timeout 5000 ms;
- zwei identische Handshake-Pakete mit Typ `0x39`, Kennung `0x3305`, Nutzbyte `0x10`; nach jedem Paket wird ACK `0x06` erwartet;
- anschließend ein Paket mit Typ `0x39`, Kennung `0x3305`, Nutzbyte `0x55`, ebenfalls mit ACK;
- Firmware wird auf das nächste Vielfache von 1024 Byte aufgerundet; der neu angelegte Puffer ist nullinitialisiert und die BIN wird an den Anfang kopiert;
- Datenblöcke werden als Pakettyp `0x57` gesendet. Das Adressfeld enthält den aktuellen Pufferindex `i` (in 1024er Schritten), gefolgt von 1024 Datenbytes;
- nach jedem Datenpaket wird ACK erwartet; nach dem letzten Block wird ein weiteres ACK gelesen;
- Paketprüfsumme: Startwert `0x00`, wenn die UV-98-Auswahl (ComboBox-Index 1) aktiv ist, andernfalls `0x52`; anschließend werden alle vorherigen Paketbytes modulo 256 addiert;
- die Oberfläche bietet die Modellauswahl „Radtel RT-800“ und „iRadio UV-98“. Die Bezeichnung RT-800 in der UI ist auffällig und darf nicht stillschweigend in RT-880 geändert werden.

**Wichtige Abgrenzung:** FlasherX zeigt den PC-seitigen Paketaufbau und den übertragenen relativen Blockindex. Der Quellcode enthält keine absolute MCU-Flash-Adresse und beweist nicht selbst, auf welche physische Adresse der Radio-Bootloader die Blöcke schreibt. Er zeigt auch keinen PTT-Tastendruck oder die interne Boot-ROM-Implementierung. Die Radio-Seite und die Zuordnung des relativen Index zur Flash-Adresse bleiben separat zu verifizieren. Der Status-Text „Erasing Flash“ ist eine UI-Meldung; aus dem Hostcode allein lässt sich nicht ableiten, welche Sektoren oder Speicherbereiche der Bootloader tatsächlich löscht.

### 14.3 4-MiB-Stock-Backup – bestätigte Muster und Grenzen

Die Backup-Datei ist exakt 4 MiB groß. Das ist mit einem 4-MiB-SPI-NOR-Dump vereinbar und passt zum verwandten W25Q32-Profil aus Abschnitt 3. Die Dateiendung und Dateigröße allein beweisen aber weder den tatsächlich ausgelesenen Chip noch, dass das Backup ausschließlich oder vollständig den externen SPI-NOR enthält.

Ein klar regelmäßiger Datensatzbereich wurde gefunden:
- erster erkennbarer Zonendatensatz bei Datei-Offset `0x01C000`;
- Datensatzabstand `0x200` (512 Byte);
- 256 fortlaufende Namensmuster von `Zone-001` bis `Zone-256`;
- letzter Datensatz beginnt bei `0x03BE00`;
- der Zonenname steht jeweils ab Datensatzoffset `+0x04`;
- die ersten vier Bytes des ersten Datensatzes sind `0F 0F FF FF`; bei den folgenden untersuchten Datensätzen `00 00 FF FF`;
- ab Datensatzoffset `+0x14` sind beim ersten Datensatz Little-Endian-16-Bit-Werte zu sehen (z. B. 0 bis 13 sowie `0x008E)), gefolgt von `0xFFFF`-Füllwerten.

Diese Muster sprechen für eine Zone-Tabelle mit Metadaten und Kanal-/Eintragsverweisen. Die genaue Feldbedeutung, der Sonderwert `0x008E`, die maximale Anzahl tatsächlicher Kanaleinträge und die Verknüpfung zu Kanalrecords sind **noch nicht** entschlüsselt. Die übrigen Backup-Bereiche wurden noch nicht zuverlässig als Kanäle, Einstellungen, Kalibrierung, FM-/NOAA-Daten oder firmware-spezifische Slots klassifiziert.

Bytehäufigkeiten des gesamten Dumps: etwa 34,47 % `0xFF`, 14,46 % `0x00`. Das ist eine grobe Strukturbeobachtung, keine Speicherbelegungs- oder Partitionsanalyse.

### 14.4 CPS V1.10 – sichtbare Programmressourcen

Das ZIP enthält eine Windows-EXE `RT-880 CPS_V1_10_250806.exe` mit 1.677.824 Byte. Eine erste statische Ressourcen-/String-Sichtung findet unter anderem:
- `UV98P Comm`, `Comm Port`, `Communication Error!`;
- `ReadForm`, `WriteForm`;
- `listChannel`, `listZone`, `ListZoneChecked`, `ListZoneUnChecked`;
- `numZoneOfA`, `numZoneOfB`, `numZoneOfC`;
- `SaveAllChannel`, `SaveAllFMChannel`;
- `addrFlash`, `WriteStep`, `WriteAddr`;
- UI-Begriffe für Kanal, Zone, NOAA, FM Radio Channel, Zone Selection und Channel Free.

Das sind Hinweise auf Programmstruktur und Funktionsbereiche, aber noch keine entschlüsselten Kommunikationsbefehle oder belastbaren Flash-Adressen. Die Methoden/Assemblies wurden noch nicht vollständig dekompiliert oder dynamisch untersucht. Insbesondere dürfen die CPS-Codeplug-Adressen nicht aus dem Firmware-Updater abgeleitet werden.

### 14.5 Konsequenzen und nächste read-only Untersuchungen

1. Zone-Datensatz vollständig feldweise analysieren und Kanalreferenzen mit möglichen Kanalrecords korrelieren.
2. CPS-Methoden für Read/Write, insbesondere `addrFlash`, `WriteStep` und `WriteAddr`, dekompilieren und Kommunikationsprotokoll dokumentieren.
3. FlasherX-Hostprotokoll mit dem älteren RT-880-Updater vergleichen; Unterschiede bei Paketformat, Prüfsummenmodell und Modellkennung festhalten.
4. V1.15/V1.16 byteweise vergleichen und Änderungen den Image-Adressen zuordnen.
5. Herkunft und Umfang des 4-MiB-Backups durch Dokumentation des Backup-Werkzeugs klären; es nicht als vollständiges Gerätebackup behandeln, bevor MCU-Flash/Bootmemory-Abdeckung ausdrücklich nachgewiesen ist.

**Sicherheitsstatus bleibt unverändert:** alle Befunde sind read-only. Kein Build, keine GitHub Action, kein Flashen, kein Löschen und kein Schreibtest. Die PTT-Recovery, Bootmemory, USD und unbekannten Speicherbereiche bleiben ausdrücklich geschützt.


## 15. NicSure-Dokumentation und separater SPI-Backup-Pfad – UV-98-spezifische Klarstellung

Die offizielle NicSure/nicFW-Dokumentation trennt ausdrücklich den Vorgang **Firmware Flashing** vom Vorgang **Storage Backup / Restore**. Das ist für die Interpretation der vom Besitzer bereitgestellten Datei `stock_flashbackup_uv98plus.880spi` entscheidend.

### 15.1 Modellprofile und Flash-Modus laut NicSure

Die NicFW-Firmware-Tab-Dokumentation nennt zwei getrennte Profile:
- Radtel RT-880
- iRadio UV-98

Zusatzregel: Bei Radtel-Geräten mit Seriennummer unter 300 soll beim Flashen das Profil iRadio UV-98 ausgewählt werden. Die Anleitung beschreibt den Flash-Einstieg durch Ausschalten und Einschalten bei gedrückter PTT; Display bleibt dunkel und die grüne LED leuchtet. Die Baudrateneinstellung in der Oberfläche wird laut Dokumentation beim Firmware-Flash nicht verwendet.

NicSure beschreibt außerdem unterschiedliche Abschlussabläufe:
- Beim Flashen von nicFW kann der Fortschritt 100 % erreichen und danach in einen Timeout laufen; laut Anleitung ist das erwartetes Verhalten und das Radio soll aus- und wieder eingeschaltet werden.
- Beim Stock-Firmware-Flash soll das Radio nach Abschluss automatisch neu starten.

Quelle: https://github.com/nicsure/nicFW880_950_Docs/blob/main/RMS880.wiki/Firmware-Tab.md

### 15.2 NicSure bezeichnet den separaten Sicherungsvorgang als Storage-Backup

Die gleiche Dokumentation beschreibt die Sicherung getrennt vom Firmware-Flash:
- NicSure empfiehlt, direkt nach dem ersten Start von nicFW und vor jeder Bedienung des Funkgeräts ein vollständiges Backup des **storage chip** zu erstellen.
- Der Dialog verwendet die Funktionen `Read Flash Image`, `Save Flash Image`, `Load Flash Image` und `Write Flash Image`.
- Die Wiederherstellung wird laut Anleitung durchgeführt, während das Funkgerät läuft und nicFW gestartet ist; anschließend wird das Gerät ausgeschaltet und bei Bedarf Stock-Firmware erneut geflasht.
- NicSure stellt außerdem eigene Images für UV98 Plus, RT-880, RT-880G und RT-950 Pro bereit.

Quelle: https://www.patreon.com/nicsure/posts/rt-880-g-uv98-rt-141763099

**Schlussfolgerung für unser konkretes 4-MiB-File:** Die Größe von 4.194.304 Byte und der Dateityp `.880spi` passen zu einem externen 4-MiB-SPI-Storage-Image. NicSure beschreibt diesen Sicherungspfad ausdrücklich als Storage-Chip-Backup. Damit ist die Datei eine wertvolle Sicherung dieses Storage-Inhalts, aber **kein nachgewiesenes Backup des internen AT32-MCU-Main-Flashs, des Bootmemorys oder der USD**. Sie darf nicht als alleinige Rettungssicherung für einen beschädigten MCU-Bootloader oder eine beschädigte interne Firmware behandelt werden.

### 15.3 Unabhängige Drittanbieter-Implementierung des SPI-Lesewegs

Im öffentlichen Projekt https://github.com/rampa069/RT880-flasher/blob/main/spi-tool.go ist ein eigener SPI-Backup-/Restore-Pfad dokumentiert:
- angenommene SPI-Kapazität: 4 MiB;
- Blockgröße: 1.024 Byte;
- 4.096 Lesevorgänge für ein vollständiges 4-MiB-Image;
- Lese-Befehl `0x52`;
- Antwortformat laut Code: 3 Byte Header, 1.024 Datenbytes, 1 Byte Prüfsumme;
- der Code bietet zusätzlich einen Schreibpfad mit Befehl `0x57`.

Das ist eine unabhängige Reverse-Engineering-Implementierung und nicht der Quellcode von NicSure RMS. Sie stützt die Interpretation eines separaten SPI-Storage-Kanals, beweist aber nicht, dass NicSure exakt dasselbe Protokoll oder dieselbe Adressierung verwendet. Die dortige 4-MiB-Annahme ist ebenfalls keine Identifikation des real bestückten Flash-Chips im konkreten UV-98 Plus.

### 15.4 Firmware-Flasher und SPI-Storage sind zwei verschiedene Pfade

Der rampa-Flasher `main.go` verwendet für den MCU-Firmware-Transfer einen eigenen seriellen Updatepfad:
- 115200 Baud, 8N1;
- 251.904 Byte Firmwarepuffer;
- 246 Blöcke zu je 1.024 Byte;
- Firmwaredatenpakete mit Typ `0x57`;
- Modellprofil iRadio oder Radtel verändert die Protokoll-Prüfsummen.

Im ausgeführten Code sind für iRadio die Connect-/Update-/End-Prüfsummen `0x81`, `0xC6`, `0x5F`; für RT-880 `0xD3`, `0x18`, `0xB1`. Der Code setzt den zusätzlichen Daten-Prüfsummenoffset für iRadio auf 0 und für RT-880 auf 82. Ein Kommentar im iRadio-Zweig widerspricht dieser Zuweisung; maßgeblich ist hier die tatsächlich ausgeführte Zuweisung und Berechnung. Die Modellwahl ändert in diesem Hostcode die Protokollparameter, während Puffergröße und Blockzahl gleich bleiben.

Quelle: https://github.com/rampa069/RT880-flasher/blob/main/main.go

Auch dieser Hostcode enthält keine absolute MCU-Flash-Adresse im Datenpaket. Die tatsächliche physische Zieladresse und Löschstrategie liegen auf der Radio-/Bootloader-Seite und sind weiterhin nicht abschließend verifiziert.

### 15.5 Konsequenzen für unsere Backup- und Recovery-Strategie

Ab sofort führen wir zwei getrennte Sicherungskategorien:
1. **Externes SPI-Storage-Image:** die vorhandene 4-MiB-Datei `stock_flashbackup_uv98plus.880spi`; wertvoll für Storage-/Codeplug-/Einstellungsdaten, genauer Inhalt noch nicht vollständig dekodiert.
2. **Interner MCU-Firmware-/Bootpfad:** weiterhin nicht durch diese Datei gesichert oder nachgewiesen. Die PTT-Recovery funktioniert am Gerät, aber Bootloader-Image, interne Flash-Lesbarkeit und vollständige Wiederherstellbarkeit sind getrennt zu klären.

Vor einem ersten eigenen Firmware-Flash brauchen wir deshalb zusätzlich eine belastbare Aussage darüber, wie die originale iRadio-Upgrade-Software den internen MCU-Bereich beschreibt und welche Bereiche sie löscht/schreibt. Die externe 4-MiB-SPI-Sicherung allein genügt dafür nicht.

**Sicherheitsstatus:** Keine Flash-Aktion, kein Restore, kein Schreibtest, kein Build und keine GitHub Actions. Diese Ergänzung ist ausschließlich Dokumentation von Quellcode und offizieller NicSure-Anleitung.


## 16. NicSure RMS-Flashing-Fehler: unbekannte Daten in der hinteren Hälfte des Programmspeichers

Ein NicSure-Beitrag mit dem Titel **„RMS Firmware Flashing Issue Recovery“** beschreibt einen schwerwiegenden Fehler beim Schreiben permanenter Kanäle in den Programmspeicher. NicSure erklärt, dass Radtel Daten in der hinteren Hälfte des Programmspeichers abgelegt hatte. Die RMS-Funktion für permanente Kanäle schrieb in denselben Bereich und überschrieb dadurch vorhandene Inhalte.

Quelle: https://www.patreon.com/nicsure/posts/rms-firmware-173380427

### 16.1 Gesicherte Aussagen aus dem Fehlerbericht

- Radtel hatte zusätzliche Daten in der hinteren Hälfte des Programmspeichers abgelegt.
- NicSure hatte den Bereich zunächst für permanente Kanäle verwendet und kannte die vorhandenen Radtel-Daten nicht.
- Das Schreiben permanenter Kanäle überschrieb diese Daten.
- Zusätzlich gab es einen separaten Fehler im RMS-Firmware-Flasher, durch den ein teilweise beschädigtes Firmware-Image geschrieben werden konnte.
- NicSure erklärte, beide Fehler identifiziert zu haben; die Korrektur des RMS-Flasher-Fehlers sollte in RMS-Version 17b enthalten sein.
- Für betroffene Geräte mit permanenten Kanälen beschreibt NicSure einen Recovery-Weg über `recovery.btf`, anschließend den Radtel Flashing Tool/Web Flasher und danach erneutes Flashen der gewünschten Firmware.
- Für Geräte ohne permanente Kanäle nennt der Beitrag erneutes Flashen über Radtel Flashing Tool oder Web Flasher als Korrektur.
- Der Beitrag weist ausdrücklich an, bis zur korrigierten RMS-Version keine Firmware mit dem RMS zu flashen, sondern Radtel Flashing Tool oder Web Flasher zu verwenden.

### 16.2 Exakte Adressen sind im Bericht nicht genannt

Der Bericht nennt **keine konkrete Startadresse, Endadresse, Sektorgröße oder Byte-Länge** für die Radtel-Daten in der hinteren Hälfte des Programmspeichers. Die Formulierung „latter half of the program memory“ darf deshalb nicht eigenmächtig in einen exakten Bereich wie `0x08020000–0x0803FFFF` übersetzt werden.

Für unser Projekt ist der Befund trotzdem entscheidend: Der gesamte obere/hintere Teil des MCU-Main-Flash muss als **belegt oder zumindest potenziell belegt** gelten, bis wir die Datenstruktur und alle Firmware-/Bootloader-Referenzen nachvollzogen haben. Insbesondere dürfen wir keine eigene permanente Konfiguration, Kanalliste, Settings oder sonstige Daten in diesen Bereich legen.

### 16.3 Übertragbarkeit auf das konkrete iRadio UV-98 Plus

Der gefundene Recovery-Beitrag steht im NicSure-Kontext der RMS-/nicFW950-Veröffentlichungen. Er beschreibt Radtel-Programmspeicher und einen RMS-Flasher-Fehler, nennt aber nicht ausdrücklich die konkrete Hardware-Revision des Besitzergeräts iRadio UV-98 Plus.

Daher gilt:
- Der Befund ist eine starke Warnung für die verwandte RT-880/UV-98/RMS-Firmwarefamilie.
- Er ist **kein eigenständiger Nachweis**, dass exakt dieselbe Datenstruktur an exakt denselben Adressen in jeder UV-98-Plus-Revision liegt.
- Die konkrete UV-98-Plus-Adresse muss über Original-iRadio-Images, deren Linker-/HEX-Adressen, Readback oder dokumentierte Bootloader-/Updater-Operationen ermittelt werden.
- Die bisherige Update-Image-Spanne `0x08002800–0x0803FFFF` bedeutet nicht, dass jeder Bytebereich darin freier Anwendungscode ist. Ein Update-Puffer kann auch reservierte Daten-/Metadatenbereiche enthalten oder beim Update überschreiben.

### 16.4 Neue Schutzregel für unser Firmwareprojekt

Bis zur vollständigen Kartierung gilt:
1. Kein eigener Datenspeicher im oberen/hinteren MCU-Flash.
2. Keine permanenten Kanäle oder Konfigurationsdaten im MCU-Flash.
3. Keine Annahme, dass die zweite Hälfte des Main-Flash frei ist, auch wenn sie im Update-Image-Puffer enthalten ist.
4. Firmware-Linkerbereich und Firmware-Update-Schreibbereich müssen getrennt dokumentiert werden.
5. Die Originaldaten des Herstellers müssen erhalten bleiben; ein Firmware-Image mit Füllbytes darf nicht als Beleg für ungenutzten Flash interpretiert werden.
6. Die fehlerhafte RMS-Flashing-Funktion wird nicht als Referenz für unser eigenes Flashverfahren verwendet.

**Sicherheitsstatus:** Reine Quellcode-/Dokumentationsrecherche. Keine Übernahme von NicSure-Code, keine Änderung an Flash- oder Linkergrenzen, kein Build, keine GitHub Actions, kein Flashen und kein Schreibtest.


## 17. Präzisierung der Backup-Herkunft (28.12.2026)

Der Besitzer bestätigt wiederholt erfolgreiches Flashen zwischen vorhandener Stock- und nicFW-Firmware; eigene Kanäle, Einstellungen und Bootlogo bleiben beim Wechsel erhalten. Die als Notfallreserve gesicherte Storage-Datei wurde nach aktueller Aussage heruntergeladen, nicht selbst aus dem Gerät gelesen. NicSure stellt unter https://www.patreon.com/nicsure/posts/rt-880-g-uv98-rt-141763099 getrennte, von seinen eigenen Neugeräten erstellte Storage-Images bereit, darunter exakt den Dateinamen des in Abschnitt 14 analysierten UV-98-Plus-Images. Die Übereinstimmung des Namens stützt die Herkunft; ohne erneuten Hashabgleich keine Behauptung bytegenauer Identität. Die früher in Abschnitt 14 protokollierte Dateigröße und Prüfsumme bleiben unverändert gültig.

Die fremde Modellreferenz ist kein individuelles Backup des Besitzergeräts. Sie kann weder persönliche Kanäle noch individuelle Kalibrierwerte garantieren. Ein eigener lesender Backup-Vorgang (Storage und separate Kalibrierungs-/Konfigurationsdaten, soweit das unterstützte Werkzeug sie zuverlässig exportiert) und seine lokale Integritätsprüfung bleiben vor dem Custom-Flash erforderlich. Keine Verwendung der Referenz zum Überschreiben des eigenen Storage im aktuellen Arbeitsschritt. Die beobachtete Datenerhaltung durch bekannte Firmware-Updates belegt nicht die absolute Löschgrenze eines neuen Images. Kein Build, Flash, Hardwarezugriff oder Restore durchgeführt.


## 18. Modellabhängige Paketprüfsumme und Backup-Werkzeugwahl (28.12.2026)

Erneute Sichtung der Originalquellen: [FlasherX UI](https://github.com/nicsure/RT880-FlasherX/blob/master/RT880-FlasherX/MainWindow.axaml) und [ConstructPacket](https://github.com/nicsure/RT880-FlasherX/blob/master/RT880-FlasherX/MainWindow.axaml.cs#L233-L247). Das Modellprofil verändert den Startwert der additiven 8-Bit-Paketprüfsumme (UV-98: 0; Radtel: 82). Header inklusive relativem Blockoffset und Nutzbytes werden addiert; die Firmwaredatei selbst bleibt unverändert. Die SHA-256 der BIN und die Kommunikationsprüfsumme sind verschiedene Dinge. Modellwahl ist bereits im bestehenden Flasher implementiert; keine Veränderung der BIN, kein eigener Flasher erforderlich. Daraus folgt keine Gleichheit aller Boardrevisionen oder physischer Flashgrenzen.

FlasherX V1 bietet Firmware-Schreiben, keinen SPI-/MCU-Readback. Das [RMS880 Firmware-Tab](https://github.com/nicsure/nicFW880_950_Docs/blob/main/RMS880.wiki/Firmware-Tab.md) dokumentiert einen getrennten Storage-Lesepfad; diesen bevorzugen wir für die eigene frische Sicherung, die der Besitzer zugesagt hat. Die [alternative SPI-Sicherung in rampa069/RT880-flasher](https://github.com/rampa069/RT880-flasher/blob/main/spi-tool.go#L130-L169) kann bei weiterhin falscher Paketprüfsumme einen Block allein aufgrund seines Headers akzeptieren. Deshalb nicht als primäre Rettungssicherung einsetzen. Ein 4-MiB-SPI-Backup ist nicht das interne MCU-/Bootloader-Backup. Zwei unabhängige eigene Lesevorgänge mit gleicher Länge und SHA-256 sind wünschenswert; Abweichungen vor einer Freigabe klären. Keine Hardwarezugriffe, Ausführung oder Flasheränderung durchgeführt.


## 19. Aktuelle offizielle Sicherungsanleitung und zusätzliche Storage-Evidenz (28.12.2026)

[Backup-Anleitung](UV98-PLUS-BACKUP-GUIDE.md) mit RMS880-Version, getrennten Leseläufen und lokalem SHA-256-Vergleich für den Besitzer vorbereitet. Keine Ausführung durch den Projektassistenten. Die öffentliche [NicSure Storage-Layout-Tabelle](https://github.com/nicsure/nicFW880_950_Docs/blob/main/RMS880.wiki/Storage-Layout.md) dokumentiert einen nicFW-spezifischen Bereich (u. a. Fonts ab 0x49000, Channels ab 0x50200, Settings ab 0x5F600, Calibration ab 0x5FA00, Logo ab 0x60600, Powercal ab 0x85F00). Das ergänzt die früher protokollierte Stock-Zonenreferenz ab 0x01C000: Die Datenstrukturen sind unterschiedlich angeordnet, was die beobachtete getrennte Persistenz plausibel macht. Die öffentliche Tabelle ist kein Abbild des individuellen Geräts und keine Freigabe zur Nutzung vermeintlich freier Bereiche. Eigene Settings bleiben RAM-only; kein Schreiben oder Restore ausgeführt.

## 18. Statische Dreifachprüfung der Startvektoren, 28.12.2026

| Referenz | Vektor an Imagebeginn | Initialer MSP | Reset (Thumb) | Struktur |
|---|---|---|---|---|
| NicSure RT-880 V1.16 (251904 Byte) | 0x08002800 (Referenzprofil) | 0x200099C8 | 0x08002AC1 | 120 Einträge, 38 reservierte Nullwörter |
| RT-880 V1.06 HEX-Rekonstruktion | 0x08002800 | 0x20009290 | 0x08002AC1 | gleiches Reservierungsmuster |
| UV-98 Plus V1.06 HEX-Rekonstruktion | 0x08002800 | 0x2000ADC8 | 0x08002AC1 | gleiches Reservierungsmuster |

Die ersten 480 Byte (16 Kern-/104 IRQ-Einträge) wurden mit dem
[Artery AT32F423 GCC-Startup](https://github.com/ArteryTek/sdk-csp-at32f4/blob/535245f3b5155c18a4998cc7b1a33478604828a9/libraries/f423/cmsis/cm4/device_support/startup/gcc/startup_at32f423.s)
verglichen. In allen drei Referenzen exakt dieselben 38 reservierten
Nullpositionen; jeder der 81 übrigen Handler ist ungerade (Thumb) und
sein Instruktionsziel liegt im vorläufigen Anwendungsbereich nach der
Vektortabelle. Angesichts verschiedener MSPs ist die alte Annahme eines
zwingend festen Stock-MSPs nicht belegt. Auch ein gemeinsamer Resetwert
beweist noch nicht, dass der Loader diesen fest erwartet.

Quellenstände:
- [NicSure V1.16-BIN](https://github.com/nicsure/RT880-FlasherX/blob/915545ae89f4a7547f6cea37408a5ba1d48e21f6/RT-880_Upgrade_V1_16_250915.bin), Blob `04e7f868beaa93a7ccfd196caa7c00017dcc938d`, 251904 dekodierte Bytes.
- [RT880-misc ausgelesene HEX-Daten](https://github.com/rampa069/RT880-misc/tree/3fe4796aa4a8fb3e563f13817118341e9ce998f4/RT-880_V1.06_Upgrade_Tool_250417), Blobs `edf2b3908a890443419f0ecf1f13a20ff686f332` (RT) und `d4fb271e1b91dd3571bf1dfbf8fb911ae2449173` (UV). Rein statisch die Länge und Modulo-256-Prüfsumme sämtlicher 10408 bzw. 7605 Intel-HEX-Records, Adressen und fehlende Überlappungen geprüft; Start-Linear-Address-Metadaten beider HEX sind 0x080029E1 und nicht der Reset-Vektor.
- SDK-Blob `11ac3ab19606be76143f5a2507c86459c3ac0962`, statisch 120 .word-Einträge gezählt.

Kein fremder Programmcode oder BIN-Inhalt ins Projekt kopiert. Aus dieser
Dateistruktur ergibt sich weder die Bootloader-Schreiblogik noch die exakte
PCB-Identität. PTT-/Stock-Rückkehr am Zielgerät bereits beobachtet, aber
keine interne MCU-/Loader-Lesung. Kein Firmware-Build oder Hardwaretest.
