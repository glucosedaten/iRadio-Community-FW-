# UV-98 Plus – GPIO- und Baugruppen-Matrix (Forschungsstand)

Stand 28.12.2026 · Development-Ausgang `24248f79dd3f13a32ae62acf05bc4285f1fb302e`.
**Kein Schaltplan-Nachweis für genau das Besitzergerät. Keine Pin-
Initialisierung daraus ableiten.** Typenschild und Seriennummernklasse
sind privat visuell bestätigt, PCB-/MCU-Revision und reale Signalverläufe
nicht. Die Zuordnungen unten gelten als Referenz für verwandte RT-880 V2
und Stock 1.16. Der AT32F423-Pinname allein beweist keine Leiterbahn.

## Evidenzstufen

- **R+**: Referenzschaltplan/Stock-Disassembly und bestehende Rust-Module
  stimmen überein; teils unabhängiger Community-Abgleich. Stark für das
  Referenzboard, nicht automatisch für UV-98 Plus.
- **R**: aus einem Referenzpfad bzw. einem dokumentierten Treiber abgeleitet;
  konkrete Beschaltung / Betriebsart nicht abschließend belegt.
- **?**: Konflikt oder unvollständiger Nachweis. Nicht konfigurieren.
- **H**: erst nach eindeutiger physischer Bestätigung am Zielgerät.
  Derzeit wird keine Pinzeile als H markiert.

## 1. Pin-/Peripheriematrix

| Baugruppe / Funktion | Referenzpins | Peripherie / Besonderheit | Stand / Quelle |
|---|---|---|---|
| MCU | AT32F423 LQFP64 | Referenz 256 KiB Flash, 48 KiB SRAM, Cortex-M4F bis 150 MHz; Varianten existieren | R+, [S1], [S2]; realer Chip offen |
| Hintergrundbeleuchtung | PA4 | LCD-Enable; nicht als freier DAC1 behandeln | R+, [S2], [S3] |
| Tastaturbeleuchtung | PA9 | GPIO | R+, [S2], [S8] |
| Grüne/rote LED | PA13 / PA14 | mit SWDIO/SWCLK geteilt, Debugzugriff nicht durch Umschalten gefährden | R+, [S2], [S8] |
| LCD-CS/SCK/SDI | PA15 / PB3 / PB5 | **Stock SPI3 AF6**, anderer Community-Treiber SPI1 AF5 auf denselben Pins; Buswahl nicht blind mischen | R+, [S4], [S8] |
| LCD-D/C / Reset | PC13 / PC14 | getrennte GPIOs, PC14 auch LEXT-Funktion; Panelprobe fehlt | R+, [S4] |
| LCD-Panel | Referenz XMZ024B063A0, ST7789-Profil | RGB565, logisch 320×240 oder 240×320; tatsächlicher Controller, Farbfolge und Orientierung offen | R, [S4] |
| Externer NOR CS | PB12 | Software-CS, separates Storage | R+, [S3] |
| Externer NOR SCK/MISO/MOSI | PB13/PB14/PB15 | SPI2 AF5, Referenz W25Q32 4 MiB; konkreter Chip/Schreibbereiche offen | R+, [S3] |
| Key-Matrix Spalten | PB10/PB2/PB1/PB0 | vier KEYOUT | R+, [S5], [S8] |
| Key-Matrix Zeilen | PC10/PC11/PC12/PD2 | vier KEYIN | R+, [S5], [S8] |
| PTT/Haupttaste | PB6 | Eingang laut Stock; PTT-Recovery bleibt geschützt, nicht zur Ausgangsprobe benutzen | R+, [S5], [S8] |
| Seitentasten | PC2 | ADC1_IN12, Widerstandsleiter; Werte für exakte Revision offen | R+, [S5], [S7] |
| Batterie-Sense | PA7 | ADC1_IN7; individueller Teiler/Kalibrierung | R+, [S2], [S8] |
| Programmier-/Diagnose-UART | PA11 TX, PA12 RX | USART6 AF8, APB2; Pins teilen USB-Datenfunktionen, Kabeltyp/Routing am Ziel zu klären | R+, [S6], [S8] |
| BK4819 A (U201) | PA8 CS, PC9 bidirektionale Daten, PF6 SCK | separate 3-Draht-GPIO-Schnittstelle, kein NOR-SPI | R+, [S2], [S9] |
| BK4819 B (U400) | PC7 CS, PC6 Daten, PC8 SCK | zweite 3-Draht-Schnittstelle; usable B-RX-Pfad nicht bewiesen | R+, [S2], [S9] |
| AF Mute | PF8 | Analoger Audiopfad; **nicht PB11** (frühere Beschriftung korrigiert) | R+, [S2], [S9] |
| Antennenpfad | PF0 | Umschaltung über Referenzrelais, keine Umschaltprobe vor Qualifikation | R+, [S9], [S8] |
| HF-/RF-Power-Steuerung | PC15, PB11 | unterschiedliche Steuerfunktionen, nicht allgemeine GPIOs; PC15 auch LEXT | R+, [S9]; sichere Pegel/RF-Off nicht vollständig belegt |
| Audioquellenwahl | PC4, PC3 | RXTS-SW / ANC POWER-EN; analoge Auswahl und weitere Modempfade, nicht unbesehen setzen | R+, [S7], [S9] |
| SI4732 Power | PC5 | FM-POWER-EN; bestehendes Radio-Control-Ownership beachten | R+, [S7], [S8] |
| SI4732 Steuerbus | PC0 SCL, PC1 SDA | I2C1 AF7, beobachtete 7-Bit-Adresse 0x11; nicht sidekey GPIO | R+, [S5], [S7] |
| SI4732 Reset | **unbekannt** | PB9 steht in Fagci lediglich als anpassbarer Kandidat; gleiche Leitung hat GPS-Enable in referenzierter Stock-Routine | **?**, [S7], [S8]. Kein PB9-Ausgangstest. |
| GPS | PA3 USART2 RX AF7, PB9 Enable | auf referenzierten anderen Revisionen; Zielgerät ohne GPS laut Besitzer | R, [S7]; nicht initialisieren |
| Analoger Ton-/Audiozweig | PA5 | DAC2_OUT / ADC1_IN5; Referenz-TONE-Zweig als passiver RX-Abgriff untersucht, kein bestätigter PCM-Empfang am Ziel | R, [S7], [S10] |
| Modem-Referenz | PA0/PA1/PA2/PF1, PB4/PB7 | C-BUS und digitale Audiopfad-Auswahl; kein Beweis separater Nutzung aller Funktionen am Ziel | R, [S7] |
| Boot-/Debug-Pins | BOOT0, PA13/PA14 und nicht zugeordnete Pins | unverändert lassen. Keine eigene Bootauswahl, SWD-Umschaltung oder Recovery-Schaltung. | ? bis [START-GATES](UV98-PLUS-START-GATES.md) erfüllt |

Nicht gelistete GPIOs sind reserviert/unbekannt, nicht frei. Es gibt keine
Freigabe für pauschale Portinitialisierung, GPIO-Reset, Pin-Scanning,
TX-Gate-Ausgänge oder RF-Routing-Experimente. Der MCU-Portname bezeichnet
einen logischen Pin; Gehäuse-Pinnummer und Leiterbahn hängen von der
bestätigten Bestückung ab.

## 2. Quellen und Abgleich

- [S1] [Artery AT32F423 Datenblatt V2.02](https://www.arterychip.com/download/DS/DS_AT32F423_V2.02_EN.pdf), [Referenzhandbuch V2.03](https://www.arterychip.com/download/RM/RM_AT32F423_EN_V2.03.pdf), [Herstellerübersicht](https://www.arterychip.com/en/product/AT32F423.jsp).
- [S2] [Rust Board-Pin-Ownership](../crates/board-pins/src/lib.rs) und [verwandte Schaltplan-Provenienz](../research/rf-startup/UPSTREAM-DIAGRAMS.md). Keine Veröffentlichung privater Schaltplanbilder neu vorgenommen.
- [S3] [Stock SPI2/NOR-Analyse](../research/board/SPI2-EVIDENCE.txt) und [Oracle](../research/board/oracle-summary.json).
- [S4] [Stock SPI3/LCD-Analyse](../research/lcd-hardware/EVIDENCE-RU.txt), [LCD-Oracle](../research/lcd-hardware/oracle.json), [Displayprofil](../crates/display/src/lib.rs).
- [S5] [Stock-Tastatur-/PTT-Analyse](../research/keys/EVIDENCE-RU.txt) und [Side-Key ADC](../research/radio018/ADC-SIDEKEYS-RU.txt).
- [S6] [USART6-Diagnosepfad](../research/boot-log/UART-EVIDENCE-RU.txt).
- [S7] [GPS/SI4732/Modem/ANC-Analyse](../research/radio018/GPS-SI4732-APRS-ANC-EVIDENCE-RU.txt).
- [S8] [Fagci RT880 Board-Pins, 1ad12da](https://github.com/fagci/rt880-fw/blob/1ad12daf838c6e57f9a829d47be1c066324e9fec/src/driver/board_pins.h),
  [Board-Implementierung](https://github.com/fagci/rt880-fw/blob/1ad12daf838c6e57f9a829d47be1c066324e9fec/src/driver/board.cpp),
  [SI473x-Pfad](https://github.com/fagci/rt880-fw/blob/1ad12daf838c6e57f9a829d47be1c066324e9fec/src/driver/si473x.cpp).
  Keine Lizenz für diesen Gesamtcode festgestellt: nur Referenzfakten verglichen, nichts kopiert.
- [S9] [RF-Startup-Analyse](../research/rf-startup/EVIDENCE-RU.txt), [PB11/PF8-Korrektur](../research/rf-startup/PIN-LABEL-CORRECTION.txt).
- [S10] [PA5/DSP-Referenzanalyse](../research/audio-dsp/DSP-01-EVIDENCE-RU.txt), [bisheriger PA5-Diagnoseplan](../research/r54/PA5-TEST-RU.txt),
  [SI4732-A10 Herstellerdatenblatt](https://www.skyworksinc.com/-/media/Skyworks/SL/documents/public/data-shorts/Si4732-A10-short.pdf).

Die ursprünglichen geteilten Referenzbilder/Stockanalysen sind bereits in
der Projektbasis dokumentiert. Die Herstellerunterlagen bestätigen
Pinmux-Möglichkeiten und MCU-Ressourcen, nicht die tatsächliche
Geräteverdrahtung. Die Fremdquellen liefern keine pauschale kompatible
Firmware. **Insbesondere PB9 und SPI1/SPI3 sind konkrete Konfliktpunkte;
Pinbelegung/Board-Revision entscheidet, nicht Quellenmehrheit.**

## 3. Zukunftsidee: CW und FT8-Empfang (nicht im Startpaket)

CW/Morse ist als vergleichsweise kleiner, streamingfähiger
Audio-Decoder eine mögliche erste Erweiterung. FT8 benötigt eine
deutlich komplexere Echtzeit-/FEC-Auswertung und hinreichend genaue
Zeit/Frequenzreferenzen. [FT8-Protokollbeschreibung](https://wsjt.sourceforge.io/FT4_FT8_QEX.pdf)
gibt 79 Symbole bei 6,25 Baud, 12,64 s Signaldauer an. Schon 4 kHz
16-Bit-Mono für diese Dauer ergäben 101120 Byte (~99 KiB), mehr als die
48 KiB SRAM des Referenz-MCU (zusätzlich braucht Firmware Stack und UI).
Das ist nur eine Größenrechnung, keine Festlegung der späteren Abtastrate.
Ein [analysierter Streamingansatz](https://github.com/kgoba/ft8_lib/issues/11)
speichert reduzierte FFT-Magnituden statt eines ganzen PCM-Slots;
mögliche eingeschränkte Bandbreite, Quantisierung und Decodierqualität
müssten separat evaluiert werden. Kein Versprechen eines FT8-Ports.

Der SI4732 liefert Empfängersignale; digitales Audio laut Chipdatenblatt
beweist keine solche Verdrahtung am UV-98. PA5 ist ein passiver Analog-
Abgriffskandidat aus der verwandten Schaltung, auch DAC-/Tone-Funktion.
Kein tatsächlicher Audio-ADC-Pfad im Besitzergerät qualifiziert,
kein zweiter ADC-Besitzer parallel zu Tasten/Batterie. Ohne ausreichend
brauchbare Audioabtastung keine On-device-Decoder. Externer Empfangs-
Audioausgang zum Smartphone/PC ist ein möglicher separat zu prüfender
Weg. Kein GPS am Ziel, daher später Zeitquelle separat klären.

Reihenfolge: erst stabiler sicherer Start, Display, normale Empfangs-
und Audioqualität, Bedienung und CTCSS/DCS/Selektivruf; danach mögliche
Decoder und Vergleich sinnvoller nicFW-Funktionen. Keine Funk- oder
Hardwareänderung und kein Build Teil dieser Bestandsaufnahme.


Ergänzende Zukunftsreferenz: [PocketFox für den Radtel RT-950 Pro](https://github.com/lycanananas/PocketFox-RT950Pro) beschreibt echten FT8-HF-Empfang mit Si4732 auf einer anderen MCU-/Boardplattform (AT32F403A, 240 MHz, 224 KiB SRAM). Der Autor verwendet dort eine modellspezifische Speicheroption; diese ist **für unser AT32F423-Referenzprofil nicht übertragbar**. Keine Option-Bytes oder Schutz-/Speicherkonfiguration für Decoder verändern. Projekt als Empfangsarchitektur-Referenz speichern, keine fremden Firmwaredateien verwenden. Die 48-KiB-SRAM- und Audio-Gates bleiben unverändert.
