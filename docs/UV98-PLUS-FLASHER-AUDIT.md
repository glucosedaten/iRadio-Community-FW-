# FlasherX – statische Byte-/Protokollprüfung und eigener sicherer Flasher

Stand 28.12.2026 · Development-Ausgang `1012bc9e940fe1eae929827efb682435a688b053`.
**Kein Gerät verbunden, keine Befehle gesendet, kein Build oder Testlauf.**
Die Prüfung beschreibt vorhandenen Quellcode, nicht die tatsächlichen
Lösch- und Zieladressgrenzen des UV-98 Plus.

## 1. Geprüfte Quellen und Umfang

- [NicSure RT880-FlasherX, Commit 915545a](https://github.com/nicsure/RT880-FlasherX/tree/915545ae89f4a7547f6cea37408a5ba1d48e21f6).
  Alle textuellen App-Quellen, Projektdateien, Bedienoberfläche und README
  vollständig eingesehen. COM-/Firmware-Pfad in
  [MainWindow.axaml.cs](https://github.com/nicsure/RT880-FlasherX/blob/915545ae89f4a7547f6cea37408a5ba1d48e21f6/RT880-FlasherX/MainWindow.axaml.cs)
  (Blob `9a706e86128facd0d6c4f3f79c82b714df967017`, 8022 Byte).
  Die beiden enthaltenen Stock-BINs sind jeweils 251904 Byte laut Git-Baum;
  die früher analysierte V1.16-Referenz ist gesondert dokumentiert. Keine
  neuen Binärdateien geladen oder ausgeführt.
- [NicSure WebSerial-Variante, Commit c1ee7cf](https://github.com/nicsure/RT880-WebSerial-Firmware-Flasher/blob/c1ee7cf6a61303df4d417c6b01da6b125b05e8ea/flash880.html):
  Paketaufbau, Rundung, ACK-Folge und Modellwahl abgeglichen.
- Bestehende eigene/projektinterne Bausteine im aktuellen Fork:
  `research/flash-protocol/verify_image_wire.js`,
  `research/flash-protocol/proven-fixed-writer.py`,
  `apps/cps/src/firmware.rs`, `apps/cps/src/firmware_pane/setup.rs`,
  `crates/radio-read/src/lib.rs`. Kein vorhandenes Werkzeug ausgeführt.

FlasherX ist öffentlich als Quellcode einsehbar, im geprüften Git-Baum
wurde jedoch keine Lizenzdatei gefunden. Keine Quellcodeübernahme.
Die getrennte WebSerial-Referenz steht unter GPL-2.0; bestehende Notices
und Lizenz bleiben erhalten. Eigene Implementierung auf Grundlage
dokumentierter Schnittstellen, nicht Kopieren lizenzunklarer Dateien.

## 2. Datenfluss und exakte Felder

| Teil | Beobachtung im C#-Code |
|---|---|
| Datei | Beliebig ausgewählte Datei wird vollständig eingelesen (BIN-Filter plus All Files). Keine eigene Signatur-, SHA-256-, Vektortabellen-, Modell- oder Größenvalidierung. |
| Puffer | Länge wird auf 1024-Byte-Grenze aufgerundet; neu angelegter Puffer enthält Nullbytes im Tail. Keine Erhaltung unbekannter Programmdaten garantiert. |
| COM | 115200 baud, 8 Datenbits, keine Parität, 1 Stoppbit. ReadTimeout 5000 ms, übrige Parameter nicht ausdrücklich gesetzt. |
| Paket | Byte 0: Typ; Byte 1: oberes Byte des **16-Bit-Felds**; Byte 2: unteres Byte; ab Byte 3 unveränderte Nutzdaten; letztes Byte additive Prüfsumme modulo 256. |
| Modell | iRadio Seed 0x00, Radtel Seed 0x52; Summe über Header und Nutzdaten. Ändert das abschließende Paketprüfbyte, nicht die BIN. |
| Vorbereitung | Zwei gleichartige vorbereitende Pakete und ein drittes; jeweils Bestätigung verlangt. Der Host nennt diesen Abschnitt „Erasing Flash“. Eine harmlose Identitätsprobe findet vorher nicht statt. |
| Daten | 1024 Nutzbytes pro Paket, 1028 Byte zusätzlich mit Header und Prüfsumme. Es gibt keine Rückleseoperation. |
| Abschluss | ACK 0x06 nach jeder Übertragung, zusätzlich ein abschließendes ACK; anschließend Port geschlossen. Kein Readback, keine Bootprüfung. |

### Kontrollrechnung für eine normale, 251904 Byte große Referenz-BIN

- 246 Datenblöcke, drei vorbereitende Pakete à fünf Byte.
- Host sendet 252903 Byte (15 + 246 × 1028).
- Erwartet werden 250 einzelne ACK-Bytes (3 + 246 + 1).
- Rohes Datenfeld der BIN unverändert; die aus Modellseed und
  Paketbyte-Summe gebildete Prüfsumme ist lediglich ein einfacher
  Übertragungscheck. Zwei kompensierende Bytefehler können dieselbe
  Summe erzeugen; keine kryptografische Integritätsprüfung.

**Wichtigster neuer Detailbefund: 16-Bit-Offset.** Obwohl der
Schleifenzähler in C# ein `int` ist, schreibt `ConstructPacket` davon
nur zwei Bytes. Daraus folgen Wiederholungen des Feldes bei jeder
64-KiB-Grenze, in einem 246-Block-Image also nach 64, 128 und 192
Blöcken. Beispiel aus reiner Quellcode-Arithmetik:

| Block (nullbasiert) | Host-Offset | übertragenes 16-Bit-Feld |
|---:|---:|---:|
| 0 | 0x00000 | 0x0000 |
| 63 | 0x0FC00 | 0xFC00 |
| 64 | 0x10000 | 0x0000 |
| 128 | 0x20000 | 0x0000 |
| 192 | 0x30000 | 0x0000 |
| 245 | 0x3D400 | 0xD400 |

Die WebSerial-Variante verwendet dieselbe Maskierung, ebenso der vorhandene
Projektwriter. Der physische Loader muss die Zielzuordnung selbst verwalten;
wie er das tut, ist nicht aus diesen zwei Bytes belegbar. Es wäre falsch,
aus dem wiederholten Feld auf ein wiederholtes Überschreiben des ersten
64-KiB-Blocks zu schließen oder eigenmächtig ein drittes Adressbyte
einzuführen. Der bekannte Referenz-Anwendungsbereich bleibt Hypothese.
Die tatsächliche Löschgranularität und die Bootloader-Grenze müssen
unabhängig belegt werden. Keine Probe durch Schreibversuche.

## 3. Sicherheitslücken/Verbesserungschancen

| Beobachtung | Auswirkung auf ein neues Werkzeug |
|---|---|
| Modell/Port manuell, erster COM standardmäßig, Radtel-Vorauswahl | Keine automatische Auswahl als Sicherheitsentscheidung; bewusste Modell- und Portbestätigung, Gerätezuordnung separat nachweisen. |
| Keine Mindest-/Maximalgröße; leere oder fremde Datei kann bis zur Löschphase gelangen; kurzer BIN wird nullgefüllt | Festes qualifiziertes Anwendungsformat, Vektoren und SHA-256 prüfen, ohne stilles Auffüllen/Kürzen. |
| Erste serielle Transaktion gehört bereits zur Lösch-/Vorbereitungsfolge | Keine Erkennung des Modells durch Austesten dieser Kommandos. |
| Nur ACK (keine fortlaufende Blocknummer oder Rückleseprüfung in Antwort) | ACK-Folge protokollieren, unerwartete/alte Daten ablehnen; Hardwarestart und Byte-Readback getrennte Nachweise. |
| Keine dokumentierte feste WriteTimeout-Konfiguration (Microsoft dokumentiert [standardmäßig unendlichen WriteTimeout](https://learn.microsoft.com/en-us/dotnet/api/system.io.ports.serialport.writetimeout)); Fehlertexte sehr kurz | Begrenzte Lese-/Schreib-/Gesamtzeiten, genaue Phase, Fehlerkontext und tatsächliche Bytes im lokalen Journal. |
| Abort schließt Port; kein atomarer Rollback, kein dokumentierter Wiederanlauf | Vor Erase abbrechbar; danach Status „unvollständig/Recovery erforderlich“, kein automatisches Wiederholen oder Wechseln des Flashers. |
| Fortschritt basiert auf Offset/(Pufferlänge−1024), nicht auf bestätigten Blöcken; Einblock-Sonderfall | Zähler abgeschlossener Blöcke plus unabhängige Abschlussbestätigung, niemals 100 % mit „Boot verifiziert“ gleichsetzen. |
| GUI besitzt keine Backup-Funktion | Separate read-only Protokoll- und Geräteprüfung, nie ein Flasher-Backup versprechen, das nicht existiert. |

Kein Befund bedeutet, dass bekannte Stock/nicFW-Nutzung grundsätzlich
defekt ist. Bestehende erfolgreiche Wechsel des Besitzers sind wertvoll.
Diese Prüfung zeigt, warum wir eine zusätzliche Sicherheitsstufe wünschen.

## 4. Gute eigene Vorarbeit im vorhandenen Rust-CPS

**Kein neues Projekt und keine neue Flasher-Implementierung erforderlich,
um die vorhandenen Schutzmechanismen weiterzuprüfen.** Statischer Befund:

- `apps/cps/src/firmware.rs`: exakt 251904 Byte, strukturelle
  SP-/Reset-Prüfung, begrenztes Dateilesen, SHA-256 der BIN und des
  geplanten Datenstroms sowie erneute Dateiprüfung vor Übertragung.
  Der Stock-BIN-Hash ist fest hinterlegt. Unterstützte vorbereitete
  Images haben Katalog-/Profilprüfung; ein strukturell passendes,
  importiertes Image ist trotzdem kein Kompatibilitätsnachweis.
- Protokollgenerator hat festes iRadio-Profil (Seed 0), keine pauschale
  Unterstützung aller Radtel-Revisionen. Vollständiges privates
  TX/RX-Journal, Stopp bei Short Write/unerwarteten ACKs, keine
  automatischen Wiederholungen. Vor erster Löschtransaktion werden
  unerwartete serielle Eingangsdaten abgelehnt; Stille beweist nicht
  den richtigen Loader. Status unterscheidet letzte Bestätigung,
  Hardwarestart und MCU-Readback.
- `crates/radio-read/src/lib.rs`: aktuelles `ReadPlan::FullStorage`
  umfasst 4096 × 1024 Bytes = 4194304 Bytes (33.554.432 Bits) je Durchlauf.
  Header, Blockadresse, Länge und Prüfsumme sind verpflichtend.
  Zweiter unabhängig geöffneter Lesedurchlauf muss pro Block bytegleich
  sein. Kein Akzeptieren falscher Prüfsummen. Kein willkürlicher
  Adressbereich, keine Schreib-/Erase-Funktion.
- Die ältere Dokumentation `crates/radio-read/READ-PROTOCOL-EVIDENCE.txt`
  beschreibt noch die früheren kleineren CPS-Pläne; aktueller Quellcode
  hat inzwischen den vollständigen **Storage**-Plan. Beide sind keine
  MCU-/Bootloader-Readback-Schnittstelle. Der stockseitige END-Befehl kann
  bereits vorhandenen Dirty-State speichern; die eingeschränkte Liste
  gesendeter Befehle garantiert nicht physisch null Schreibvorgänge.
- `apps/cps/src/firmware_pane/setup.rs`: vorhandener Einrichtungsassistent
  einer Upstream-Version verlangt passende Stock-Referenz, zwei Storage-
  Reads, separate Sicherung und bindet Profil an Backup. Nur für seine
  dokumentierte Stock-Konfiguration gedacht; keinesfalls ohne Prüfung
  am laufenden NicFW einsetzen.

Diese Bausteine stammen aus der bestehenden Projektbasis, nicht aus
einem neu gestarteten Entwicklungs-/Geräteversuch. Die vorhandenen
Upstream-Tests sind nicht der Nachweis, dass sie mit dem konkreten
Gerät des Besitzers funktionieren.

## 5. Idee: Rocky-Sicherungs- und Flashwerkzeug (später)

| Stufe | Abdeckung / Akzeptanz | Status |
|---|---|---|
| A | Lokaler Vorabcheck (ELF/BIN, Hash, Imageprofil, erwartete Nutzlast und bekannte Referenzgrenzen), ohne seriellen Zugriff | bestehendes Offline-Audit, Tests offen |
| B | Qualifizierter **externer Storage**-Lesepfad vom ersten bis zum letzten Bit, zwei unabhängige identische Dumps, lokale SHA-256, unveränderte Kopie auf zweitem Datenträger, Kalibrierung/Codeplug getrennt kennzeichnen | vorhandener CPS-Code als Ausgangspunkt; eigener aktueller Backup-Read noch offen |
| C | Sicherung des **internen MCU Main Flash** sowie gesonderte Abdeckung von Bootmemory/USD/Bootloader-/Schutzstatus, soweit autorisierte und read-only Verfahren verfügbar | offen: Loader-Readback nicht nachgewiesen; keine Schutzaufhebung, Debug-Unlock, Mass-Erase oder Schreibprobe |
| D | Nur nach G0/G1 aus [START-GATES](UV98-PLUS-START-GATES.md): Schreibbereich und Recovery gesichert, explizite persönliche Freigabe, korrekter Modellseed, festes Format, Zeitlimits, keine stillen Änderungen, vollständiges lokales Journal und getrennte Hardwareprüfung | gesperrt |

„Full Backup“ muss stets die enthaltenen Speicherbereiche benennen.
Ein 4-MiB-Storage-Backup ist nicht das komplette Funkgerät. Geschützte
oder nicht zugängliche Bereiche als **nicht gesichert** kennzeichnen,
nicht mit Füllbytes ein vollständiges Backup vortäuschen. Sicherungen
und Gerätekennungen verbleiben privat beim Besitzer.

## 6. Neue Funktionswünsche

Ziel: Flexibilität und Bedienkomfort der nicFW mit der im Stock
verwendeten Tonruf-/Selektivruf-Funktionalität in **eigener** Firmware
vereinen (keine Übernahme proprietärer nicFW-Implementierung).
Der Besitzer nennt CTCSS, DCS und „Motorola-Mute-Code“; letzterer ist
besonders arbeitsrelevant. Keine echten beruflichen Kanal- oder Rufcodes
in öffentliches Repo aufnehmen.

- CTCSS und DCS (Normal/Invers): vorhandene Such-/Signalisierungsbausteine
  in `crates/radio-runtime/src/tone_search.rs` und Referenzanforderung
  R-03. Später RX-Ton-/Code-Sperre mit echten Testsignalen und tatsächlicher
  Audiofreigabe nachweisen; nicht allein aus Registerstatus ableiten.
- Motorola-Mute-Code: genaue Menübezeichnung/Variante und gewünschtes
  Muting-/Freigabeverhalten noch klären. Der verwandte [RT-880-Hersteller](https://www.radtels.com/products/radtel-rt-880-shortwave-antenna-10w-multi-band-ham-radio-hf-uhf-vhf-with-am-usb-lsb-cw-cb-lw-mw-sw-ssb-1024-channels-cross-band-repeaper)
  nennt MDC-Senden/Decodieren sowie CTCSS/DCS-Varianten; vorhandenes
  `crates/signaling/src/mdc1200.rs` implementiert MDC1200-PTT-ID,
  das ist nicht automatisch dieselbe Mute-Funktion. Kein Protokoll raten.
- Reihenfolge unverändert: sicherer Start, einfacher Empfang/Audio,
  danach erweiterte RX-Filter/Selektivruf, Bedienung und später
  qualifizierte und zulässige TX-Funktion. Für betrieblichen Einsatz
  darf eine Entwicklungsversion das bewährte Funkgerät erst ersetzen,
  wenn Funktion, Zuverlässigkeit und Zulässigkeit gesichert sind.

## 7. Abschluss

- [x] C#-Hostpfad byteweise statisch nachvollzogen und mit WebSerial abgeglichen.
- [x] Grenzen und Verbesserungen dokumentiert; bestehende robustere
  CPS-Bausteine identifiziert.
- [x] Funktionswünsche und zukünftiges Backup-Werkzeug als Anforderungen erfasst.
- [ ] Eigener verlässlicher aktueller Storage-Dump (RMS oder qualifizierter
  CPS-Lesepfad; kein unbestätigter alternativer Flasher).
- [ ] Tatsächliche Loader-/MCU-/Recovery-Abdeckung, exakte Boardrevision
  und Menüfunktion belegen.
- [ ] Hosttests erst nach Zustimmung; später Geräteprüfung ausschließlich
  durch Besitzer.

Keine Änderungen an ausführbarem Firmware-, Flasher- oder RF-Code; kein
Build, keine Actions, keine Tests, keine Flash-/Backup-Operation.


## Ergänzende Evidenz 28.12.2026: Stock-Mute-Code

Das [UV-98 PLUS Herstellerhandbuch, §5.4](https://device.report/m/b783ee82401b17d21c025f1683908bc91b1393fc3d741b3795a5368815d77c8d_optim.pdf#page=15) beschreibt den Menüpunkt Mute Code als Ersatz des normalen DCS durch einen nichtstandardisierten DCS-Code, der laut Handbuch auch erkannt werden kann. Die [Displaylegende](https://device.report/m/b783ee82401b17d21c025f1683908bc91b1393fc3d741b3795a5368815d77c8d_optim.pdf#page=5) unterscheidet MUT von CTC, DCS und ENC. Das stützt die Arbeitshypothese benutzerdefinierter DCS-Rauschsperre, nicht automatisch MDC1200 oder DTMF. Exakte Menübezeichnung/Version sowie gewünschtes Öffnen/Schließen des RX-Audiopfads am vorhandenen Stock-Gerät später bestätigen; dazu keine Betriebsfrequenzen, Rufcodes oder privaten Codeplug-Daten erfragen. Keine Änderung der Priorität: erst sicherer Grundempfang, dann qualifizierter Selektivruf. Kein neuer RF-Code.

## Stock-Menü und RX/TX-Abgrenzung (28.12.2026)

Private Besitzerfotos der laufenden Stock-Firmware zeigen im Kanalmenü
getrennte Einträge CTC/DCS, RX CTC/DCS, TX CTC/DCS, TX Freq, DCS Enrcypt
(Originalschreibweise) und Mute Code. Der Modusdialog zeigt die Auswahl
Standard, Encrypt 1/2 und Mute Code (weitere Option laut Handbuch Encrypt 3).
Mute Code ist hervorgehoben; zuvor war MUT im Hauptdisplay sichtbar. Das
separate Eingabefeld zeigt acht Zeichen mit hexadezimalen Zeichen. **Keine
persönlichen Codewerte, Frequenzen, Namen oder Fotos übernommen.**

[Herstellerhandbuch §5.4](https://device.report/m/b783ee82401b17d21c025f1683908bc91b1393fc3d741b3795a5368815d77c8d_optim.pdf#page=15)
beschreibt MUT als Ersatz des voreingestellten DCS, Encrypt 1/2/3 als Varianten
für Standard-DCS. Ein achtstelliges Textfeld belegt noch nicht die tatsächliche
Bitlänge, Phasenfolge, Polarität, On-Air-Codierung oder Position im Codeplug.
Das vorhandene `Tone`-Modell in `crates/codeplug/src/channels.rs` speichert
Standardtöne in getrennten 16-Bit-RX/TX-Feldern und bewahrt unbekannte Rawwerte.
Es ist kein Beweis für MUT-Speicherort oder -Format. `tone_search.rs` besitzt
104 Standard-DCS-Codes, Normal/Invers und unabhängige Bestätigung per Rearm;
MUT ist ein separat zu qualifizierender Fall. Bestehende Felder nicht umdeuten.

Besitzer meldet funktionierenden Empfang im Stock-MUT-Kontext, jedoch keinen
bestätigten Empfang seines Sendesignals beim Gegenüber. Dies ist ein Hinweis
auf mögliches RX/TX-Profilproblem, nicht dessen Nachweis. Keine Tests an
fremden Betriebsfunkkanälen veranlassen. Für spätere Interoperabilität nur
freigegebene eigene Testgeräte/Testprofile; RX-Erkennung und tatsächliche
Audiofreigabe getrennt von TX-Codierung und Gegenstellenempfang nachweisen,
TX erst nach eigener Hardware-/Rechts-/Sicherheitsfreigabe. Nichtstandard-
Signalisierung und Sprachverschlüsselung nicht gleichsetzen, keine
Entschlüsselung oder Umgehung fremder Zugangssperren. Kein RF-Code geändert.

## Empfangsdiagnose, manuell und später AUTO (28.12.2026)

Anforderung erweitert: nacheinander auswählbare Diagnosen für die oben
beschriebenen, unterstützten Ton-/Rufsignalisierungsverfahren an ausdrücklich
freigegebenen eigenen Testsignalen; später ressourcenschonender AUTO-Modus.
Geräteeigene Standard-DCS-/MUT-Erkennung laut Besitzer in der Stock-Firmware
beobachtet. MDC1200-PTT-ID, DTMF, CTCSS und DCS Normal/Invers sind unterschiedliche
Signalisierungsklassen, keine Sprachentschlüsselung. Der vorhandene reine
MDC1200-Payload-Decoder belegt keine Live-RX-Kompatibilität. Für später geplante
MUT-Kompatibilitätsprüfung nur eigene bekannte synthetische/vereinbarte Testprofile,
keine fremden Zugangscodes. Keine eigenen TX-/RF-Aktionen durch Scannerdiagnose.
Status: Idee/Quellenbestand, nicht implementiert; zuerst stabiler Grundempfang,
UI und die Einzelverfahren. Keine privaten Daten gespeichert oder publiziert.
