# UV-98 Plus: Prüfmatrix und erste sichere Entwicklungsbasis

Stand: 28.12.2026 · Branch `development` · Ausgangsstand `3b733f76278cd338856953b4ef04d6db29144da3`.
**Kein Flash-Kandidat, keine Hardwarefreigabe.** Alle nachfolgenden Adressen sind
ein Forschungsprofil, nicht die tatsächlichen Schreibgrenzen des Besitzergeräts.

## 1. Bestandsaufnahme und Quellen

| Gegenstand | Evidenz | Bewertung / noch offen |
|---|---|---|
| Zielgerät | Geräteprofil und Besitzerangaben: UV-98 Plus, kein GPS | **Gerätemodell bestätigt**, genaue PCB-/MCU-Revision und Flashgröße offen |
| Modellwahl | [RMS880 Firmware-Tab](https://github.com/nicsure/nicFW880_950_Docs/blob/main/RMS880.wiki/Firmware-Tab.md) und [NicSure Beta 01](https://www.patreon.com/nicsure/posts/nicfw-880-beta-138927583) | Unterschiedliche Modellprofile trotz verwandter Firmware; ältere RT-880 unter Seriennummerngrenze 300 benutzen UV-98-Profil. Der Autor testete Geräte oberhalb dieser Grenze, dies ist kein Nachweis für unser Board. |
| Host-Flasher | Frühere dokumentierte Originalpaketprüfung, [FlasherX](https://github.com/nicsure/RT880-FlasherX) | Referenzcode unterscheidet Prüfsummenoffset (UV-98 0, Radtel 82), sendet relative 1024-Byte-Blöcke. **Kein Beleg anderer absoluter Flashadressen oder identischer Löschbereiche.** |
| MCU | [Artery AT32F423 Datenblatt](https://www.arterychip.com/download/DS/DS_AT32F423_V2.02_EN.pdf), [Referenzhandbuch](https://www.arterychip.com/download/RM/RM_AT32F423_EN_V2.03.pdf) | Cortex-M4F, bis 256 KiB Flash, 48 KiB SRAM, 20 KiB separate Bootmemory. Varianten mit 64/128 KiB existieren; konkreter Chip unbestätigt. |
| Anwendungsabbild | RT-880 V1.16-Referenz-BIN 251904 Byte und verwandte RT880/UV98 HEX-Records, [frühere Analyse](MEMORY-AND-BOOT-MAP-UV98-PLUS.md) | Forschungsbasis 0x08002800, Ende exklusiv 0x08040000. Linker-, Paket-, Nutzdaten- und physische Erase-Grenzen separat behandeln. |
| Bootloader/Recovery | PTT-Einstieg und Rückkehr Stock/nicFW vom Besitzer beobachtet | Praktischer Recovery-Einstieg bekannt. Der absolute Zieladressbereich des Loaders und vollständiges internes Backup sind nicht nachgewiesen. |
| Speicher/Settings | Besitzer bestätigte wiederholte erfolgreiche Wechsel mit erhaltenen Kanälen, Settings und Bootlogo. Dokumentiertes 4-MiB-Storage-Image hat denselben Dateinamen wie das [modellbezogene Referenzbackup von NicSure](https://www.patreon.com/nicsure/posts/rt-880-g-uv98-rt-141763099). | Gute praktische Recovery-Evidenz für bisherige Images. Fremdgeräte-Referenz ist keine individuelle Sicherung der eigenen Einstellungen/Kalibrierung und kein MCU-/Loader-/USD-Backup. |
| Hinterer Programmspeicher | [NicSure Fehlerbericht](https://www.patreon.com/nicsure/posts/rms-firmware-173380427) über überlappende Hersteller-/Kanaldaten und separaten Flasherfehler | Bericht betrifft RT-950-Pro-Kontext: Warnsignal, **nicht** Adressnachweis für UV-98 Plus. Kein unbekannter Bereich darf als frei vorausgesetzt werden. |
| Anzeige | `crates/display/src/lib.rs`: RGB565, 320×240 bzw. 240×320 logisch | Aus verwandtem Profil abgeleitet. Controller, Orientierung, Backlight-/Reset-Polarität und tatsächliche Panelgröße am Ziel offen. |
| Empfang | Rust-Module RF-Bus, RF-AT32, RF-Sequenz, SI4732; related RT-880 Hardwareberichte in `FEATURES-NEXT-RU.txt` | Vorarbeit umfangreich; keine qualifizierte A-/B-Empfangs- oder SI4732-Verbindung am Besitzergerät. Kein Dual-RX versprechen. |
| Upstream | [R65 / CPS 0.15.0](https://github.com/YaziAranea/RT880-UV98-Rust-Firmware/releases/tag/r65), 14.12.2026 | Der aktuellste Release nennt ausdrücklich Pre-Alpha, nur PC-/ARM-Emulation, keine Funkgerätprüfung dieser Version, personalisierte Images statt unveränderter Vorlage. Keine automatische Übernahme; die eigene Basis bleibt erhalten. |

Die bestehenden `LICENSE` und `THIRD-PARTY-NOTICES.md` wurden gelesen.
MIT gilt für die Originalteile; GPL-Referenz, Fonts und Abhängigkeiten behalten
ihre eigenen Lizenzen. Keine fremden Firmwarebytes oder lizenzunklaren Fagci-
Quellen übernommen. Keine privaten Gerätekennzeichen oder Backups neu veröffentlicht.

## 2. Statische Startprüfung des ursprünglichen Stage0 (Vorbereitung)

`firmware/` ist der kleine Stage0, nicht `firmware-diagnostic/` (umfangreicher
experimenteller Upstream-Code mit unter anderem TX-Features). Stage0 maskiert
konfigurierbare Interrupts im Assembly-Hook, initialisiert danach über
cortex-m-rt seinen RAM und beobachtet CPU-Kontext, NVIC/SCB, DMA, Watchdogs
und Taktzustand, bevor er in WFI wartet. Relevante Einschränkungen:

- **Keine sichtbare Bestätigung:** Die Rückgaben der Beobachter werden bisher
  in `main.rs` nur verworfen. Ein dunkles Display wäre daher weder ein
  nachgewiesener Start noch ein Defekt. Ein späterer qualifizierter
  Diagnoseausgang muss echte Zustände erkennbar machen.
- **Kein wirksames Abbruch-Gate:** Der CPU-Kontext wird zwar klassifiziert,
  sein Resultat steuert den Ablauf nicht. AT32-spezifische DMA-/Watchdog-
  MMIO-Lesezugriffe liegen vor dem späteren MCU-Identitätscheck. Außerdem
  liest der Watchdog-Beobachter WWDT_CTRL vor der Auswertung des Clock-Gates.
  Auch read-only Zugriffe setzen gültiges Registerlayout und Zugriffsbedingungen
  voraus. Vor Hardwarefreigabe Reihenfolge und Abbruchpfad separat prüfen.
- **PRIMASK ist keine RF-Sicherheit:** Inherited DMA, NMI/Faults, Watchdog,
  Resetpfad und GPIO-/PA-Zustände bleiben separate Nachweise. Kein aktives
  Ausschalten von Hardware auf Basis bloßer RT-880-Pinannahmen.
- `cortex-m-rt` verwendet set-sp/set-vtor; der erwartete Stage0-Stack
  (oberes SRAM-Ende) unterscheidet sich vom verwandten stock-Diagnostikprofil.
  Loader-Vertrag, tatsächliche Linkergrenzen und Laufzeit-Stack müssen vor
  Ausführung abgeglichen werden. `check_elf.py` unterscheidet diese Profile
  bereits und liefert lediglich einen Strukturcheck.

Diese ursprüngliche Untersuchung änderte keine Startup-, Register-, Speicher-, Takt-, RF- oder TX-Routine. Danach wurde die reine Beobachtungsreihenfolge in Stage0 im Quellcode abgesichert (siehe [Bootfolge](BOOT-SEQUENCE-UV98-PLUS.md#stage0-observation-gate-28122026)). Die tatsächliche Hardwarefreigabe bleibt offen. Ein neuer BIN-Export wäre verfrüht.

## 3. Konkretes Vorbereitungspaket (hostseitig)

Neues Werkzeug [audit_uv98_image.py](../tools/audit_uv98_image.py)
und synthetische Tests [test_audit_uv98_image.py](../tools/test_audit_uv98_image.py).

Das Werkzeug nutzt den vorhandenen `check_elf.check_layout`. Es prüft lokal,
ob ein bereits vorhandener Kandidaten-BIN sämtliche im ELF file-backed Loads
einschließlich RAM-Initialisierungsdaten vollständig und unverändert enthält.
Es meldet die tatsächlich belegten Bytes, unzugeordnete Füllbytes, fehlenden
Tail und modellierte 1024-Byte-Paket-Rundung. Bei einem optional mitgegebenen
die komplette provisorische Anwendungsspanne abdeckenden **Stock-Anwendungs-BIN** zählt es Unterschiede außerhalb
der ELF-Loads. Es erzeugt kein neues BIN, keinen Flashbefehl und keinen
seriellen Datenverkehr. Der Exitcode 0 bezeichnet ausschließlich identische
ELF-Loadbytes eines strukturell passenden Bildes, niemals Flashfreigabe.
Das JSON enthält immer `flash_authorized: false`.

Warum: Der existierende `export_diagnostic_image.py` füllt die gesamte
provisorische 246-KiB-Spanne mit FF, auch wenn der eigentliche Code viel kleiner
ist. Selbst ein minimaler Code kann mit dem Vollfenster-Hostpaket Bereiche
erfassen, deren Inhalt nicht verstanden ist. FF oder 00 sind nicht
automatisch ungefährlich. Ein kurzer Kandidat belegt ebenfalls keine sichere
Erasure-Grenze. Das Werkzeug vergleicht nur Dateien und gibt keine
privaten Referenzbytes oder -hashes aus. Vergleichsreports lokal behalten.
Ein 4-MiB-Storage-Dump ist **keine** passende Referenzdatei.

**Verifikation:** statische Prüfung gegen die vorhandenen ELF-Layout-
Schnittstellen und synthetischen Testfixtures. Testfälle für kurzen und
voll gepaddeten Kandidaten, potenziellen Datenverlust, unvollständiges Bild,
abweichende Loadbytes und falschen Backup-Typ sind vorbereitet. Kein Test-,
Kompilier-, CI-, Flash- oder Hardwarelauf gestartet; Ergebnisse offen.

## 4. Gate-Liste vor dem ersten realen Empfang

| Gate | Erforderliche Evidenz | Stand |
|---|---|---|
| G0 Modell/Board | Exaktes non-sensitives Modell-/Revisionsmerkmal oder zugängliche Herstellerangabe, Chip/Flash-Identität belegt; Seriennummer privat | teilweise: Typenschildfoto privat visuell bestätigt, Modell und Seriennummernklasse stimmen; PCB-/MCU/Flash-Revision offen |
| G1 Wiederherstellung | Vorhandene bekannte funktionsfähige Stock-/nicFW-Version + passendes Modellprofil/Versionsstand; eigenes Storage-Backup, Integrität und Abdeckung separat; reale Loader- und Erasegrenzen inklusive unbekannter Herstellerbereiche geklärt | teilweise: Stock/nicFW-Wechsel mehrfach erfolgreich laut Besitzer; zwei eigene RMS-Storage-Dumps zeigen gleiche SHA-256 und je 4.194.304 Byte. zusätzliche Codeplug-/Kalibrierungs-/Power-Exporte vorhanden; bekanntes eigenes Stock-Upgrade V1.16 (Slow-EXE und ZIP) vorhanden, Cloud-Zweitkopie bestätigt; Hersteller-EXE in Quarantäne, ZIP-Zugriff blockiert. NicSures Central Hub verlinkt V1.16 ausdrücklich als Stock-BIN für RT-880/UV-98 (siehe Backup-Guide); Original-Updater-Rückkehr am Zielgerät durch Besitzerfoto mit Completed und gestarteter Stock-UI beobachtet; separater BIN-Rückweg, Paketgleichheit, Loadergrenzen und interne MCU-Abdeckung offen |
| G2 Minimalstart | Sicherer Loader-Vertrag; zulässige RAM-/Flash-Nutzung; CPU/MCU-Identität als wirkliche Gate-Bedingung; dokumentierter harmloser Statusausgang; kein TX, keine persistente Initialisierung | offen |
| G3 Anzeige | Panel/Ansteuerung belegt; kleine lesbare UI ohne unbelegte Messwerte; Renderer erst auf bestätigte Geometrie/Farbtiefe zuschneiden | offen |
| G4 Empfang | A-RF-Pfad, Audio, Versorgung und Kalibrierung qualifiziert; Frequenz vom Besitzer bestimmt, echter Empfang per zweitem Funkgerät; RAM-only Einstellungen | offen |
| G5 spätere Sendefunktion | Ausschließlich nach eigener RF-/PA-/Kalibrier-/Rechts- und Hardwarefreigabe; kein Teil dieses Pakets | gesperrt |

Am 28.12. bestätigt: Stock-/nicFW-Dateien, ein Modell-Notfall-Storage-Image,
zwei eigene übereinstimmende Storage-Dumps, zusätzliche Exporte und die
Cloud-Zweitkopie liegen vor. Der eigene Storage-Readback ist dokumentiert,
aber kein interner MCU-/Bootloader-Readback. Die separate Stock-BIN V1.16
ist als Rückfalloption vom NicFW-Autor für RT-880/UV-98 verlinkt; eine
Wiederherstellung auf diesem Gerät wurde damit nicht durchgeführt.
Nicht sofort öffnen oder flashen. Falls für G0/G1 externe
Messungen oder Herstellerinformationen notwendig sind, zunächst konkrete
risikoarme Belege identifizieren. G2–G5 bleiben gesperrt bis dahin.

## 5. Arbeitsplan

- [x] Aktuellen Dev-Head, Lizenz, vorhandene Dokumente und Stage0-/Hostpfad geprüft.
- [x] Upstream und RMS-Modellwahl als getrennte Evidenz verifiziert.
- [x] Offline-Audit-Quellcode mit synthetischen Testfällen vorbereitet.
- [x] Lokale Python-Hosttests ausgeführt: 26/26 und echte Stock-Referenzform bestanden; [Testnachweis](BOOT-SEQUENCE-UV98-PLUS.md). Rust-/ELF-Build und physische Prüfungen bleiben offen.
- [ ] G0/G1 schließen, danach minimalen Stage0 mit tatsächlichem
  Diagnose-/Statusausgang spezifizieren und statisch prüfen.
- [ ] Erst sichere Hardwarequalifikation, danach Empfang; TX separat.
- [ ] UI-Ideen aus [Rocky-Handoff](UV98-PLUS-ROCKY-HANDOFF.md) später umsetzen.
  Displaymodell bietet 320×240 und 240×320 als logische Profile, nicht als
  physische Bestätigung. Volles RGB565-Bild wäre 153600 Byte, größer als die
  gesamte Referenz-SRAM-Kapazität. Daher später zeilen-/blockweise Ausgabe
  und getrennter dynamischer Text statt vollem RAM-Framebuffer.
- [ ] RT-860 bleibt zweites, unabhängiges Vorhaben.

Keine Änderungen am Flashlayout, an Firmware-/Board-/RF-/TX-Steuerung,
an Upstream-Assets, an Main oder am älteren Fork. Kein Build gestartet.

## 6. Startvektor-Gegenprobe (28.12.2026)
- [x] Drei Stock-Referenzen mit exakt 120 AT32F423-Vektorwörtern und identischem Reset, aber unterschiedlichen MSP-Werten überprüft. Siehe [Speicherlandkarte §18](MEMORY-AND-BOOT-MAP-UV98-PLUS.md#18-statische-dreifachprüfung-der-startvektoren-28122026).
- [x] Offline-Audit um Kandidaten-Vektorform und ELF-Handler-Zielprüfung ergänzt; Referenz-BIN ohne ELF ausdrücklich nur Form/Adressbereich. Synthetische Tests vorbereitet, nicht ausgeführt.
- [ ] Physischer Loader-Vertrag, Pre-init/Runtime-Übergabe, Flash-Löschgrenzen und sichere Statusschnittstelle weiter offen. Keine Hardwarefreigabe. Stage0- und RF-Code unverändert.

- [x] Host-Testnachweis vom 28.12.2026, 19:18: 26/26 synthetische Python-Tests erfolgreich, zusätzlich die echte V1.16-Referenz unverändert mit SHA-256 und Blob-SHA verifiziert. Kein Firmware-Build oder Gerätezugriff. G0/G1/G2 bleiben teilweise/offen.

- [x] 19:48 MEZ: 9/9 isolierte Rust-Hosttests erfolgreich (4 Zeiger, 5 Start-Gate; 262144 Rohwertpaare und 320 Fake-Probe-Kombinationen inklusive vollständigem Abbruch-/Statusprotokoll). [Testnachweis](BOOT-SEQUENCE-UV98-PLUS.md#reine-rust-hosttests-28122026-1948-mez). Keine ARM-Firmware kompiliert. G0/G1/G2 bleiben teilweise/offen.
