# iRadio UV-98 Plus – Rocky-Projektübergabe

**Stand:** 28.12.2026  
**Arbeitsbranch:** `development` (Main unangetastet)  
**Status:** Planung / statische Bestandsaufnahme. Kein Build, keine Ausführung am Funkgerät, keine Flash-Freigabe.

## Projektbasis
- [x] Richtigen, neueren Fork identifiziert: `glucosedaten/iRadio-Community-FW-`, Ausgangspunkt `01f74a4c491cf369776ee178660cee2645b6c2a7`, Upstream [RT880-UV98-Rust-Firmware](https://github.com/YaziAranea/RT880-UV98-Rust-Firmware).
- [x] Ältere Übergabe im [ersten Repository](https://github.com/glucosedaten/iRadio-Community-FW/tree/development) lokalisiert; dieses alte Submodul-Repository bleibt unverändert.
- [x] Frühere Recherche ist im neueren Fork erhalten: [Geräteprofil](DEVICE-PROFILE-UV98-PLUS.md), [Implementierungsplan](UV98-PLUS-IMPLEMENTATION-PLAN.md), [Bootfolge](BOOT-SEQUENCE-UV98-PLUS.md), [Speicher-/Bootlandkarte](MEMORY-AND-BOOT-MAP-UV98-PLUS.md). Die neue Übergabe ergänzt sie, ersetzt keine der Evidenzgrenzen.
- [x] Der Besitzer hat das UV-98 Plus als erstes Projekt gewählt; RT-860 folgt erst später. Die Modellzuordnung im Original-/nicFW-Updateverfahren muss weiterhin separat geprüft werden. Keine Seriennummer oder privaten Backups in diese Dokumentation aufnehmen.
- [ ] Vor Änderungen an den eigentlichen MCU-/Board-Routinen: exakte Hardware-Revision, Recovery- und Speichergrenzen mit belastbaren Belegen klären. Der bestehende Stage0 ist ein nicht hardwarequalifizierter Startentwurf.
- [ ] Upstream-Stand und Drittanbieterhinweise prüfen; MIT-Lizenz des Rust-Projekts gilt für seine Originalanteile, separate Rechte bleiben bestehen. Keine Übernahme lizenzunklarer Fagci-Quellen.

## Sicherheitsorientierter erster Meilenstein
Erst eine kleine, überschaubare eigene Firmware, dann die Bedienoberfläche und weiteren Funktionen schrittweise aufbauen.

| Stufe | Akzeptanzkriterium | Status |
|---|---|---|
| 0 – Identität und Recovery | Exaktes Board/MCU, originaler Loader, passende Stock-/nicFW-Wiederherstellung und originalgetreue Backup-Integrität sowie Erhalt der Kalibrierung/Settings belegt | offen |
| 1 – sicherer Start | Minimaler Start ohne Speicherinitialisierung außerhalb des eigenen RAM, ohne unerlaubte Änderungen an Flash/Bootloader/Recovery/NOR; RF-Sendeweg bleibt gesperrt, Display/Bedienung erst nach überprüfter Schnittstellenzuordnung | geplant |
| 2 – feste Empfangsfrequenz | Anwender wählt eine geeignete Testfrequenz; stabile Anzeige, tatsächlich empfangenes Audio von einem zweiten passenden Funkgerät, keine unbewiesenen Messwerte | geplant, Gerätetest nur Besitzer |
| 3 – kontrollierter TX/RX | Erst nach eigenständiger Qualifikation der RF-Abschaltung, Kalibrierung, zulässigen Testumgebung und expliziter Freigabe; kontrollierter Funkgerätetest ausschließlich durch Besitzer | gesperrt bis Stufen 0–2 verifiziert |
| 4 – Ausbau | Einzelne weitere Empfangs-/Bedienfunktionen in prüfbaren, reversiblen Paketen | geplant |

Das dokumentierte Anwendungsfenster der verwandten RT-880- und UV-98-Referenzbilder ist keine nachgewiesene Schreibfreigabe am konkreten Gerät. Das 4-MiB-Storage-Referenzimage stammt laut neuer Besitzerangabe aus dem heruntergeladenen Notfallangebot; es ist keine nachgewiesene individuelle Gerätesicherung und kein vollständiges MCU-/Bootloader-Backup. Mehrfach erfolgreiche Wechsel Stock/nicFW mit erhaltenen eigenen Kanälen, Settings und Bootlogo sind bestätigt. Zwei eigene übereinstimmende Storage-Dumps, Kalibrierungs-/Codeplug-Exporte und Cloud-Zweitkopie sind inzwischen bestätigt; interner MCU-Readback und Wiederherstellung bleiben offen. Keine Änderung der Linkergrenzen, Recovery oder geschützten Speicherbereiche im ersten Arbeitspaket. Keine Flash-Experimente auf Basis von Modellnamen und Seriennummern.

## Gestaltungsideen (später)
- [ ] Eigener Robo-Rocky-Startbildschirm; Design und Farbauswahl dem Projektassistenten überlassen. Goldgelber kleiner Roboter mit leuchtenden blauen Augen auf tiefschwarzem Hintergrund, kontrastreich und gut lesbar auf dem kleinen Display. Fertiges Erscheinungsbild erst auf dem Funkgerät zeigen (Überraschung für Besitzer).
- [ ] An Galaxy OS angelehnte Hauptansicht mit großem analogem S-Meter und gut lesbarer aktiver Frequenz. Haupt-/Neben-VFOs nur nach tatsächlicher unterstützter Hardware-/VFO-Funktion; keine erfundene parallele Empfangsleistung.
- [ ] UI-Asset später auf **bestätigte** native Panelauflösung und Farbtiefe optimieren, Speicherbedarf/Bildladezeit prüfen; keine fest gerasterten dynamischen Bedienwerte. Bild und Text getrennt, falls sinnvoll.
- [ ] Das Handoff ist keine Freigabe zum Starten von GitHub Actions, Kompilieren, Flashen oder Hardwaretests. Solche Schritte bleiben beim Besitzer bzw. nach gesonderter Freigabe.

## Zweites Gerät – RT-860 (zurückgestellt)
Der RT-860 hat eine technisch interessante [C-Alpha-Referenz](https://github.com/fagci/rt860-fw) mit getrennten Start-/LCD-/Empfangsdemos und dokumentierten Hardware-/Recovery-Befunden. Die Referenz nennt PY32F040, 120 KiB Anwendungsspeicher, 16 KiB SRAM und ein 128×64-Monochromdisplay. Die UV-98-/RT-880-Rust-Referenz hat größere Ressourcen (246 KiB App-Flash, 48 KiB RAM im verwandten AT32F423-Profil) und erlaubt damit eher die vorgesehene Farbdarstellung. Die genauen Modell-/Platinenrevisionen müssen in beiden Fällen überprüft werden. Im RT-860-Referenzbaum wurde keine ausreichende Lizenz zur Quellcodeübernahme festgestellt; kein Fork, keine Portierung, kein Build dieses Projekts im aktuellen Auftrag.

## Nächster Schritt
- [x] [Kompatibilitätsmatrix, Stage0-Prüfung und nur lesendes Offline-Audit](UV98-PLUS-START-GATES.md) vorbereitet. Zuerst nur Bestandsaufnahme; danach Stage0-Beobachtungsreihenfolge im Quellcode abgesichert. Echte Gate-/Host-/Geräteprüfungen bleiben offen.
- [ ] Benutzer beim nächsten geeigneten Gerätetest nur nach den konkret benötigten, nicht sensitiven Hardwareinformationen fragen. Erst danach weitere Häkchen setzen.


## Ergänzungen 28.12.2026 nach der Bestandsaufnahme
- [x] [FlasherX-Byteprüfung und vorhandene CPS-Sicherheitsbausteine](UV98-PLUS-FLASHER-AUDIT.md) statisch dokumentiert. Geprüfter iRadio-Paketmodus, Adressfeld-Wiederholung, kein physischer Readback belegt. Eigene Flasher-Erweiterung vorerst Idee; zuerst verlässliche eigene Sicherung, kein blindes Schreiben.
- [ ] CTCSS, normal/invers DCS und vom Besitzer als „Motorola-Mute-Code“ bezeichnete Funktion später priorisieren. Exakte Menüfunktion und Empfangsverhalten separat klären; vorhandener MDC1200-PTT-ID-Decoder ist nicht automatisch Mute-Code. Keine echten betrieblichen Ruf-/Kanaldaten veröffentlichen. Erst nach stabilem sicheren Start und Empfang.

## Erstes Entwicklungsarbeitspaket 28.12.2026
- [x] Stage0-Gate: CPU-Kontext und MCU-/Taktprüfung vor späteren MMIO-Beobachtungen, geordnete Abbruchpfade, Statuswort im Anwendungs-RAM. Siehe [Bootfolge](BOOT-SEQUENCE-UV98-PLUS.md); Quellcode vorbereitet, noch nicht kompiliert.
- [x] [GPIO-/Baugruppenmatrix](UV98-PLUS-PIN-MATRIX.md) aus mehreren Quellen abgeglichen. PB9-Reset-Konflikt und SPI3/SPI1-Profile getrennt; keine GPIO-/RF-Konfiguration vorgenommen.
- [ ] Neue Zukunftsideen CW/Morse und experimenteller FT8-Empfang; Audio-, RAM-/CPU- und Zeitpfad erst nach stabilem Grundempfang prüfen. Kein Decoder in diesem Paket.

## Stock-Rückweg – Stand 28.12.2026, abends
- [x] Zwei eigene Storage-Dumps (je 4.194.304 Byte, gleicher SHA-256), zusätzliche Exporte und Cloud-Zweitkopie bestätigt.
- [x] NicSure verlinkt im Central Hub die V1.16-BIN ausdrücklich für RT-880/UV-98. [Quellen und Referenzhash](UV98-PLUS-BACKUP-GUIDE.md#ergänzung-stock-rückweg--quellenabgleich-28122026).
- [ ] Quarantäne der Hersteller-EXE und blockierter ZIP-Zugriff: keine Ausführung, kein BIN-Vergleich möglich. Konkrete Hardware-Wiederherstellung und interne Loadergrenzen offen. G0/G1 bleiben teilweise erfüllt. Keine Flash- oder Buildfreigabe.

- [x] 18:43 MEZ: eigenständig durchgeführter Rückweg über den Original-Updater erfolgreich bis Stock-Oberfläche beobachtet. 246er Blockzähler, Completed und sichtbare gespeicherte Kanäle; MUT/CTCSS/DCS-Status vorhanden. Kein Beweis gleicher BIN oder vollständiger Flash-/Kalibrierungsintegrität. Keine privaten Kanaldaten veröffentlicht. Siehe Backup-Guide. Antivirus-Befund bleibt offen.

## Zweites Arbeitspaket (28.12.2026)
- [x] Drei Stock-Referenzen und AT32-SDK stimmen bei Vektorform, reservierten Positionen und Reset-Vektor überein; MSP ist firmwareabhängig. Früheren UV-HEX-Reset-Schreibfehler korrigiert.
- [x] Offline-Audit um vollständige Vektor-/Handler-Prüfung mit separater ELF-Evidenz ergänzt; vier neue synthetische Tests nur im Quellcode. [Startfolge](BOOT-SEQUENCE-UV98-PLUS.md), [Evidenz](MEMORY-AND-BOOT-MAP-UV98-PLUS.md#18-statische-dreifachprüfung-der-startvektoren-28122026).
- [ ] Hardware-/Loadervertrag, Ausführung der Hosttests, echter harmloser Status und späterer Empfang offen. Kein Build, kein Flash, keine Änderung an Startup/RF/GPIO.

## Host-Nachweis und Prioritäten (28.12.2026, 19:18 MEZ)
- [x] Rein lokale Python-Prüfung: 26/26 Tests erfolgreich; separate Stock-Referenz V1.16 mit bekannter SHA erneut geprüft, Vektorform gültig. [Testnachweis](BOOT-SEQUENCE-UV98-PLUS.md#host-testnachweis-28122026-1918-mez). Keine Firmware gebaut/geflasht. Lokale Offline-Prüfschritte können eigenständig fortgeführt werden; ein erster Flash erfordert gesonderte Absprache.
- [ ] **Erste Funktionspriorität nach sicherem Start und Empfang:** gut lesbare Grundbedienung mit großem analogem Zeiger-S-Meter, Galaxy-OS-App-inspiriert. Nur echten gemessenen Empfangspegel darstellen, keine erfundenen Skalen oder VFO-Aktivität. Weiterhin Panel und Signalkette qualifizieren.
- [ ] **Zweite Funktionspriorität:** nachweislich kompatibler Stock-MUT-Modus, anschließend universeller bzw. möglichst breit unterstützter Ton-/Signalisierungsdetektor, CTCSS und DCS normal/invers als Kern. Weitere tatsächlich unterstützte Ruf-/Tonformate am eigenen Testgerät erst nach Protokoll-/Hardwareprüfung aufnehmen. Benutzer will später Screenshots vom MUT-Menü liefern; private Kanal-, Ruf- und Betriebsdaten nicht dokumentieren. Unklare Abkürzungen erst anhand echter Menüs auflösen. Squelch/Rufsignalisierung nicht mit Verschlüsselung verwechseln; keine Umgehung fremder Zugangssperren, keine Entschlüsselungsversprechen. Decoder erst nach den Grundfunktionen.

## Ein-VFO-Start und ressourcenschonender Zeiger (28.12.2026, 19:23 MEZ)
- [ ] Grundsystem zunächst **ein** aktiver VFO bzw. ein Kanal. Danach optional A/B, höchstens zwei VFOs; kein Triple-VFO. Eine zweite gespeicherte Abstimmung ist nicht gleichzeitiger Dual-Empfang. Keine bereits vorhandenen Upstream-A/B-Profile, Codeplug-Formate oder Sicherheitslogik entfernen. Im neuen Grundprofil nur Auswahl/Anzeige des tatsächlich aktiven Kontexts; Dual Watch erst separate Erweiterung.
- [x] Statische Bestandsaufnahme: `crates/handheld-ui-state/src/controller.rs` kennt bereits nur `Slot::A/B`, zwei volatile Kontexte. `crates/handheld-ui/src/render.rs` besitzt A/B-Karten und Peer-Ansicht als gespeicherten Kontext ohne zweiten Empfangsnachweis. Kein dritter VFO in diesem Pfad, daher daraus allein keine RAM-Einsparung versprechen. Bei einer späteren Layoutmessung Typgrößen und Stack/Flash separat vergleichen; größere optionale Puffer (Scope/Scan/APRS) für das Grundprofil nur nach nachgewiesenen Abhängigkeiten auslassen.
- [x] Reiner Zeigerwert in `crates/handheld-ui/src/meter.rs` vorbereitet: 0..255, begrenzt, fehlende/ungültige Rohmessung = None, vorhandene relative 4-Count-Rauschschwelle/56-Count-Spanne, weder kalibrierte S-Einheiten noch dBm. Kein Heap, keine neue persistente Datenstruktur, kein RF-Zugriff. Bestehende Balkenlogik bleibt unverändert. Mathematisches Python-Modell mit 262144 Rohwert/Rauschboden-Paaren geprüft (Bereich/Monotonie/Sättigung/16-Bit-Arithmetik); Rust-Quelltest vorbereitet, nicht kompiliert/ausgeführt. Die echte Skala und Aktualisierungsrate später am betriebsfähigen Gerät qualifizieren.
- [ ] Zeiger zeichnen: bestehender zeilenweiser 240×320-RGB565-Renderer hat 480 Byte pro Pixelzeile, ein volles Bild würde 153600 Byte belegen. Teilfenster der alten/neuen Zeigerposition, feste Ganzzahl-Geometrie, keine neue Vollbildkopie. Speichersparnis und Anzeigeleistung erst mit tatsächlichem Build belegen. Designvorschau bleibt Überraschung.
- [x] Stock-Menüfotos zeigen getrennte RX/TX CTC/DCS, „DCS Enrcypt“ mit auswählbarem MUT und eigenes achtstelliges hexadezimal wirkendes Eingabefeld. Besitzer meldet Empfang mit Stock, aber keine bestätigte gegenseitige Sprachverbindung; Ursache offen, kein Beweis fehlerhafter TX-Codierung. Keine privaten Codes/Frequenzen dokumentiert. [Evidenz](UV98-PLUS-FLASHER-AUDIT.md#stock-menü-und-rxtx-abgrenzung-28122026).

## Erweiterte Empfangs-Scanner-Idee (28.12.2026, 19:31 MEZ)

- [ ] Nach stabiler Basis und analogen Grundfunktionen eine separate, manuell auswählbare **Signalisierungsdiagnose** für eigene bzw. ausdrücklich freigegebene Testsignale: CTCSS, Standard-DCS normal/invers, DTMF, MDC1200-PTT-ID, sowie der anhand eigener Testprofile zu qualifizierende MUT-Modus. Kein Schreiben an den Codeplug durch Erkennung, keine automatische Freigabe fremder Kanäle. Keine Sprachentschlüsselung, kein Schlüsselraten und keine Umgehung fremder Zugangssperren.
- [ ] Einen optionalen AUTO-Modus erst nach einzeln bestandenen Tests vorsehen. Pro Zeitpunkt nur ein qualifizierter Empfangs-/Detektorpfad, klarer Abbruch, keine parallelen Vollspektren oder großen Puffer. Ergebnis nur bei bestätigtem Verfahren, sonst „unbekannt/kein bestätigter Treffer“. Empfangsprofil bleibt bei Verlassen unverändert.
- [x] Statische Bestandsaufnahme: `radio-runtime/tone_search.rs` enthält bereits CTCSS und 104 Standard-DCS-Codes (Normal/Invers); `radio-runtime/dtmf_rx.rs` ist ein primärer FM-DTMF-RX-Pfad. `signaling/mdc1200.rs` enthält einen Payload-Decoder für PTT-ID; daraus folgt kein qualifizierter Live-MDC1200-RX-Pfad am Zielgerät. Der modulare Aufbau erleichtert spätere getrennte Aufnahme. Der vorhandene Stock-MUT-Scanner ist Besitzerbeobachtung, die genaue eigene Kompatibilität bleibt offen. Kein neuer Scanner-/RF-Code in diesem Paket.

## Erweiterte lokale Logiktests (28.12.2026, 19:48 MEZ)
- [x] 8/8 Rust-Hosttests des bestehenden Standes, danach 9/9 mit erweiterten Testfällen bestanden. Zeiger: 262144 gültige Rohwert-/Rauschbodenpaare in tatsächlichem Rust-Code. Start-Gate: sämtliche 320 Fake-Probe-Kombinationen, erste Abbruchbedingung und exakte Statusfolge. Nur Tests verändert, kein ausführbarer Firmware-/RF-Code. 26/26 Python-Tests bleiben bisheriger Audit-Nachweis. [Testnachweis](BOOT-SEQUENCE-UV98-PLUS.md#reine-rust-hosttests-28122026-1948-mez).
- [ ] Keine ARM-Firmware-/Geräteprüfung, keine Flashfreigabe. G0/G1/G2 und tatsächliche Anzeige/Empfang weiterhin offen.

## Erste Ein-VFO-Startansicht (28.12.2026, 19:55 MEZ)

- [x] Eigenständiges, hardwarefreies Modell/Scanline-Painter in `crates/handheld-ui/src/single_vfo.rs`, als separates UI-Modul exportiert. Logisches 240×320-RGB565-Format, 480 Byte Aufrufer-Zeilenpuffer, keine Vollbildkopie/Heap/FPU. Ganzzahl-Geometrie der analogen relativen Nadel; Frequenzanzeige mit fünf Nachkommastellen. Beispiel `144.50000 MHz` ausschließlich als noch unbestätigter Anzeige-Preset (keine Abstimmung, kein Bandplan-/TX-Nachweis). Optik später am qualifizierten Display zeigen; Vorschau bleibt intern.
- [x] Empfangsmodell trennt Pending, Unavailable und bestätigte tatsächliche Frequenz; Zeiger nur bei gültigem Messwert desselben bestätigten RX-Kontexts. Abweichende Frequenz/ausbleibende Messung löscht alten Messwert. Dauerhafter UI-Hinweis auf nicht freigegebene TX-Funktion; **keine physische PA-Sperre daraus ableiten**. Kein RF-, PTT-, MMIO-, GPIO-, LCD-, Recovery- oder Speicherzugriff. Bestehende A/B-Ansicht und Stage0 bleiben unverändert, noch nicht in den Firmware-Start eingebunden.
- [x] Lokale Hosttests in isoliertem `no_std`, `forbid(unsafe_code)`-Wrapper: `rustc --edition=2021 -D warnings --test tools/test_single_vfo_host.rs -o host-test`, danach Ausführung auf x86_64, Rust 1.86.0. **10/10** ohne Warnungen (4 bestehende Meter- und 6 neue UI-Fälle), einschließlich aller 256 Zeigerpositionen, 16-Byte-Grenze des View-Modells auf Host, 480-Byte-Row, vollständiger Preview ohne gefälschte Nadel, altes/ungültiges RX-Sample verworfen, Anzeigeänderungen nur im Meterbereich bei Pegelwechsel und out-of-pixel-row unverändert. Eingabeblobs: meter `c33d18233d89c2d3b85d2a63890b8b7db3446ea4`, UI `5eca69d124b44043cbf48b91b59421e003d66e8a`, Host-Harness `34419ca64ce2f432b7bd80be774d018317b29435`. Zusätzlich bleiben 5 Start-Gate-Hosttests und 26 Python-Tests erfolgreich am jeweils dokumentierten Stand. Keine ARM-Firmware kompiliert oder geflasht.
- [ ] Erst physische MCU/Loader-/Erase-Grenzen, sichere Initialisierung/Statusausgabe, Display-Pins und Farb-/Panelprofil prüfen, dann minimaler Start und Empfangsfrequenz durch qualifizierten Backendpfad. Ein TX-Versuch ist nicht Bestandteil des Erststarts. Das Zeigermodell ist unkalibriert, keine erfundenen S-Einheiten. Kein Hardwaretest bis gesonderter Freigabe.

## Treiberbrücke für die erste Ansicht (28.12.2026, 20:10 MEZ)

- [x] `single_vfo_bridge.rs` verwendet direkt den vorhandenen generischen `uv98_display::Display`-Treiber ausschließlich für bereits initialisierte 240×320-Portrait-Displays. Neutrales RGB565 bzw. explizites BGR565, keine automatische Panel-/MADCTL-Annahme. Pro Aufruf höchstens 8 Zeilen, ein 480-Byte-Puffer, Fenstergröße/Geometrie vor Buszugriff prüfen, exakt deklarierte Pixel und Flush. Fehler weiterreichen; kein automatischer Reset, Treiberinit oder Retry. Bestehende Geräte-/A/B-Routine nicht verändert; kein Aufruf aus Stage0.
- [x] RX-Adapter für vorhandene Runtime-Reports vorbereitet: aus `firmware-diagnostic/src/main.rs` ergeben sich `current` als angewandtes Profil, Zustand `Receiving` erst nach Laufzeitsequenz, `last_signal`/Zeitstempel und getrennte vorübergehende Such-/Watch-/Scope-Kontexte. Adapter verlangt explizit gewöhnlichen VFO, angewandte übereinstimmende RX-Frequenz und nur Sample desselben Kontexts mit Alter <100 ms. Bei Tuning, anderer Route, Fehler oder altem Wert Zeiger löschen. Ein Runtime-Report ist kein PLL- oder physischer Nachweis; kein RF-Aufruf oder TX-Request in der Brücke. Der konkrete Hardware-Caller muss den Kontextstempel korrekt liefern; noch nicht aufgerufen.
- [x] Isolierte Hosttests mit dem **echten** logischen Display-Treiber und rein simuliertem Bus: Rust 1.86.0, Host-`rlib` aus `crates/display/src/lib.rs`, dann `rustc --edition=2021 -D warnings --test tools/test_single_vfo_bridge_host.rs --extern uv98_display=libuv98_display.rlib -o host-test`. **16/16** (4 Meter, 6 UI, 6 Adapter), ohne Warnungen. Mock-Tests: fehlende Initialisierung, falsche Geometrie, ungültige Zeilen, 8-Zeilen-Fenster exakt, explizite RGB/BGR-Umsetzung, Busfehler ohne Neuversuch, alter/fremder Sample- oder Tune-Status. Kein physischer Bus, kein ARM-Build, keine Flashfreigabe.
- [ ] Hardware-Anbindungspfad bleibt separat: tatsächlicher Boardadapter, sichere Startup-Reihenfolge, LCD-Signale/Panelreihenfolge, konkreter RX-Backend-Kontext, physische Loader-/Erase-Grenzen. Ein erster Flash erfolgt erst nach gesonderter Freigabe und qualifiziertem Testkandidaten; noch keine Test-BIN vorhanden. TX-Funktion bleibt außerhalb des ersten Startversuchs.

Quellenstand vor Paket: `540a9cf92fe922938166bfd9764f95995daa2de5`. Diagnostic-Blob `382264363fcc2fb33cbb683206481b754790805a`; Display-Blob `5cc03918a40a4a202253613e138e71faf0fdc8de`; neue Bridge `8c81ae7af43e9fb051694f1c8b91267299541868`, Host-Harness `f130c7031bbf223de1c90cdedf210640a9ecff39`. Alle Tests beziehen sich auf die dokumentierten Dateien; die ARM-Integration wurde nicht getestet.

## Vollständiger erster Bildschirm als begrenzter Ablauf (28.12.2026, 21:46 MEZ)

- [x] `FirstFrame` kapselt die unveränderte erste Pending-Ansicht und einen einzigen exklusiven Display-Borrow mit fest ausgewählter Farbwortreihenfolge. Kein Buszugriff im Konstruktor. `step` überträgt maximal acht Zeilen je Aufruf, gibt die Kontrolle zurück und meldet erst nach erfolgreichem letztem Fenster Complete. Ein Fehler bleibt terminal; Wiederholungsaufrufe nach Erfolg oder Fehler übertragen nichts. Kein automatischer Reset, kein Retry, keine Display-Initialisierung, kein erfundener RSSI und kein Zugriff auf RF oder Speicher.
- [x] Isolierter Rust-Hosttest mit bestehendem Display-Crate, rustc 1.86.0 x86_64 ohne Warnungen: **19/19** (4 Meter, 6 UI, 9 Brücke). Drei neue Fälle: sämtliche 76800 Pixel gegen den tatsächlichen Painter verglichen, 320 Zeilen in exakt 40 Fenstern; Fehler in Zeile 17 stoppt dauerhaft nach zwei erfolgreich abgeschlossenen Fenstern; nicht initialisierter/falscher Displaytyp verworfen ohne Bus-I/O. Kein physischer LCD-Nachweis. Vorherige fünf Gate- und 26 Python-Tests bleiben an ihren dokumentierten Quellständen.
- [ ] Der spätere Boot-Caller muss tatsächliche Hardwarequalifikation, Initialisierung, Takt-/Panelprofil und sichere RF-Ausgangslage nachweisen. `Complete` bedeutet nur, dass die logische Übertragung beendet ist. Stage0 und vorhandene Diagnosefirmware wurden nicht verändert; kein ARM-Build, keine Test-BIN, keine Flashfreigabe.
- [ ] Individuelle Cartoon-Startgrafik als separater persönlicher Asset-Entwurf erstellt; vor Einbindung Zielauflösung und kompaktes Format passend zur nachgewiesenen Speicherreserve auswählen. Keine privaten Personenfotos, privaten Kanal-/Rufdaten oder persönlichen Grafikdateien im öffentlichen Repository ablegen. Das persönliche Asset bleibt getrennt von einer allgemein nutzbaren Grafik.

Quellenstand vor Paket: `946b18f492e7cc9c7938b3ea28b1e761681ed374`; getesteter Bridge-Blob `28a6d5b574792c0b515f0cb7854a0c5ba0cac0aa`; Display `5cc03918a40a4a202253613e138e71faf0fdc8de`; unveränderte Host-Harness `f130c7031bbf223de1c90cdedf210640a9ecff39`.

## Erster ARM-Link: Interrupttabelle korrigiert (28.12.2026, 21:54 MEZ)

- [x] Lokalen ARM-Stage0-Build ausgeführt; Lock-Eintrag zunächst veraltet.
  Der erste Link fand einen echten Fehler im Referenzprofil: PAC-Tabelle
  109 statt 120 Einträge und abweichende reservierte Slots.
- [x] Stage0-only Vektormaske aus SDK und Stock-Form abgeleitet;
  vollständiger korrigierter ARM-Link erfolgreich, 480 Vektorbytes,
  alle 38 Reserved-Nullen und ausführbare Ziele geprüft. Linker lehnt
  absichtlich falsche Länge ab. 2204 Byte belegte Flash-Loadbereiche,
  4 Byte statische RAM-Daten; eine bestehende dead_code-Warnung.
  Alle 50 PC-Regressionsfälle erneut grün. [Details und Hashes](BOOT-SEQUENCE-UV98-PLUS.md#erster-realer-lokaler-arm-link-und-vektor-fund-28122026-2154-mez).
- [ ] Reset-Adresse weicht weiterhin von der Stock-Beobachtung ab; die
  tatsächliche Loader-Übergabe, physische Erase-Grenzen, MCU/Board,
  Watchdog, sichere RF-Ausgangslage sowie beobachtbarer Display-/RX-Start
  sind nicht nachgewiesen. Keine Flash-Datei erzeugt/freigegeben;
  keine Hardware-, COM- oder RF-Operation.

## ARM-Displaytreiber und dokumentierter UV98-Loader-Eintritt (28.12.2026, 22:09 MEZ)

- [x] Projekt-Build mit official rustc/cargo 1.99.1 (58cf8f9c3,
  x86_64 Host, thumbv7em-none-eabi). Die vorherige 1.86.0-Version konnte
  die zusätzliche UI-Abhängigkeit wegen der inzwischen stabilisierten
  slice_as_chunks-API nicht bauen. Keine Änderung an APRS oder anderer
  Firmwarelogik hierfür; Wechsel zum dokumentierten Werkzeugstand.
  Offizielle Archiv-SHA256: rustc
  `2ff05ff9c08a90861e7f6e4065b40a8b87463b4576186fd613871c3e37f2091f`,
  Cargo `53f3521949404d595efb06a55c12c5658d4ed1c75566f33d3d514eaebe70bd8a`,
  Host-stdlib `109b074225bf5b9ea3820890876bfdf4ed161adbfaf94b2b4b5984c85ee5d958`,
  ARM-stdlib `dbe6561e6a655e9866a8502961fe7089bffd438195945d03a190ee59a9568a02`.
- [x] `cargo build --locked --offline -p uv98-handheld-ui -p uv98-lcd-at32 --release --target thumbv7em-none-eabi --features uv98-handheld-ui/locale-de,uv98-lcd-at32/hardware` erfolgreich, keine Fehler. Zusätzlich `tools/check_single_vfo_arm.rs` mit rustc `--target thumbv7em-none-eabi --crate-type=lib --emit=obj -C opt-level=2 -C panic=abort -D warnings` gegen die dabei gebauten drei Rlibs (`uv98_display`, `uv98_handheld_ui`, `uv98_lcd_at32`) kompiliert. Der erzeugte REL-Objektcode enthält nachweislich `write_rows<Spi3Lcd<CallerTiming>,CallerDelay>` und realen SPI3-Transferpfad, aber keinen ausführbaren Einstiegspunkt. SHA256 `3543aeffb1d34a3a389c5ecdde2608aa35fe2e1b5d0d9cbcbf43a30ed7c1caa3`, object text 2064 B (nicht gesamte Firmwaregröße/Stack). Keine Instanziierung eines physischen Treibers; die Timingcallbacks müssen vom späteren qualifizierten Caller stammen.
- [x] Historische Protokolle enthalten tatsächlich erfolgreich auf einem anderen UV98 Plus getesteten Boot-/UART-/LCD-Pfad. Taktprofil am Loader 24 MHz zusätzlich in reine Stage0-Read-only-Erkennung aufgenommen, ohne Takt-/Peripherieänderung. 7 Clock-, 5 Start-Gate-, 19 UI/Bridge-Rust- und 26 Python-Tests bestanden (57); ARM-Stage0 und 120-Wort-Vektortabelle erneut erfolgreich verifiziert. [Hardwarehistorie und Grenzen](BOOT-SEQUENCE-UV98-PLUS.md#historische-uv98-plus-gerätebelege-und-zusätzlicher-loader-takt-28122026-2209-mez).
- [ ] Die echte erste Anzeige benötigt weiterhin exakt nachgewiesenen, qualifizierten Initialisierungspfad und sichere RF-Ausgangslage. Der historische Erfolg auf einer anderen Station ist eine wesentlich stärkere Referenz, kein Test an diesem Zielgerät. Zuerst bekannte erfolgreiche Startup-Sequenz und heutige Änderungen abgleichen; kein TX, Codeplug-/Kalibrier-/NOR-Schreiben oder Geräteversuch als Teil dieses Pakets.

Quellenbasis `569aecfc3a2392cccf2289a412721dbc1734ccaa`; 1077 exportierte Git-Blobs vollständig vor lokaler Arbeit abgeglichen. Neuer Probe-Blob `c53514de177879e9f7e722138a1db40104f4b284`, Clock `048e6ff8319fc619fb0f3b0a16367c78a32ca946`, Clock-Observer `f7bab563630c8eb662f7f9cefa331b47ea9fac97`, Stage0-Main `02d5b34c71f77d3d80b2b830b039dad9e95ec83f`, Gate `c40fb7f2dc47a5e0394323c522594a85e2392b4b`. Kein COM, kein Flash und keine ausführbare Display-Firmware erstellt.

## Eigenständiger Display-only ARM-Prüfkandidat (28.12.2026, 22:36 MEZ)

- [x] Neues, separates `uv98-first-screen` mit unverändertem
  Referenz-Startup/Shutdown, echtem logical LCD- und SPI3-Treiber,
  ausdrücklich nur Pending-Anzeige. Keine RX-Abstimmung/TX,
  kein NOR-/Settings-Schreiber, keine LCD-DMA oder WDT-Aktivierung.
  Backlight ausschließlich nach komplettem Frame und erneutem RF-Off-Readback.
- [x] Realer ARM-Link mit Rust 1.99.1 und Referenz-MSP/Reset (0x200099C8 /
  0x08002AC1), 120 Vektoren und linkerbelegte Speichergrenzen PASS.
  24132 Load-Bytes, 8 B static RAM. **130 PC-Tests und 79 verlinkte
  Startup-/Terminal-Emulationsfälle bestanden**, keine Hardwareprüfung.
  [Ausführlicher Nachweis](UV98-PLUS-FIRST-SCREEN.md).
- [ ] Keine BIN für den Geräteversuch erzeugt: konkrete Loader-/Erase-Grenzen,
  physische Board-Kompatibilität/PA-Off, vollständiger sicherer Update-
  Container und Rückkehrschritte sind noch getrennt zu klären. Der
  erstmalige Geräte-Flash bleibt eine eigene, benutzerseitige Entscheidung.

## Offline-Flash-Verpackung und Stock-Rückweg (28.12.2026, 23:07 MEZ)

- [x] Erneuter lokaler ARM-Link; 24356-Byte modellierte Loadspanne
  mit derselben SHA-256 wie zuvor. Die historisch erfolgreiche
  Wiederherstellung einer anderen UV98-Plus-Station verwendete genau
  die separat öffentlich verfügbare Stock-V1.16-BIN (SHA
  `eaef215cc7084dcd94281bbffb7ab6e2dd1e79ce135f01c90e3dbc691dd16bfc`).
  Kein neuer Zielgerätetest.
- [x] Neue read-only Paketprüfung mit 35/35 Pythonfällen (5 neue).
  246-KiB-Vollmodell würde 227772 unverlinkte Bytes FF füllen;
  225128 davon sind in der Stock-Referenz nicht FF, die 4 KiB
  Journal-Reserve würden ebenfalls überdeckt. 24-Blöcke-Kurzmodell
  wird vom festformatigen CPS nicht akzeptiert. Keine Aussage über
  physische Erase-Grenzen oder Daten des konkreten Geräts.
- [ ] Nächster Schritt am verfügbaren Zielgerät: lokale Original-BIN
  anhand Länge/Hash und geeigneten Rückweg bestätigen, konkrete
  Hardware-/Loader-Schranken klären und gemeinsamen experimentellen
  ersten Versuch entscheiden. [Vollständiger Prüfbericht und Checkliste](UV98-PLUS-FIRST-FLASH-PREFLIGHT.md).
  Kein Flash-Image erstellt oder freigegeben.

## Vollständiger verlinkter Startpfad im Modell (28.12.2026, 23:40 MEZ)

- [x] Neuer ARM-Emulator-Nachweis ab echten Resetvektor bis Status 0x214: Initialisierung und 307200 Pixelbytes (Clear und UI), 41 Fenster, 76800 UI-Pixel exakt wie der unabhängige Host-Row-Painter. Fünf weitere Fehlerpfade (PLL, RF-Readback, SPI-Initialisierung, SPI während Frame, RF-Readback nach letzter Zeile) verwerfen Backlight; alle sechs PASS. 35 Paket-/ELF-Python-Regressionen erneut grün und Loadspanne bytegleich. [Prüfbericht](UV98-PLUS-LINKED-START-EMULATION.md).
- [ ] Elektrische Qualifikation, tatsächliche Loader-Grenzen und separater Stock-Rückweg auf Zielstation weiterhin offen. Kein Firmware-Quellcode geändert, kein Updatecontainer und keine Flashfreigabe.
