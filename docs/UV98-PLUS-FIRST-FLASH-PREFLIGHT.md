# Display-only Erstversuch: Updateumfang und Rückweg

**Offline-Vorabprüfung, keine Flashfreigabe.** Die korrekte ELF-Belegung
ist nicht die tatsächlich vom Loader gelöschte oder programmierte Fläche.

## Dokumentierter Rückweg

Der öffentlich von NicSure bereitgestellte Referenz-Stock-BIN
`RT-880_Upgrade_V1_16_250915.bin` (RT-880/UV-98, 251904 Byte)
hat exakt die SHA256-Prüfsumme:

```
eaef215cc7084dcd94281bbffb7ab6e2dd1e79ce135f01c90e3dbc691dd16bfc
```

[Quell-Commit der Referenz](https://github.com/nicsure/RT880-FlasherX/tree/915545ae89f4a7547f6cea37408a5ba1d48e21f6).
Die Datei wurde für diese Offline-Prüfung erneut aus der festgelegten
öffentlichen Quelle bezogen und gegen Länge, SHA256 und die bekannte
120-Wort-Vektortabellenform abgeglichen. Der Hash entspricht sowohl
`apps/cps/src/firmware.rs` als auch der historischen
[FIRST-LIVE-TEST-RU.txt](../FIRST-LIVE-TEST-RU.txt)-Wiederherstellung
eines anderen UV-98 Plus (Blob `222c43264fc800029c8d8f391ba8e65d949e79aa`).
Dort scheiterte 0.1.0 am schwarzen Bildschirm/Neustarts trotz 250 ACK,
der PTT-Loader blieb verfügbar, anschließend stellte exakt diese separate
Stock-BIN das normale Display und die gespeicherten Kanäle wieder her.
Kalibrierung, Kanäle, Zonen und FM-Bereiche wurden danach doppelt
übereinstimmend ausgelesen; ein Konfigurationsbyte unterschied sich.
Nicht alle NOR-Bereiche oder internen MCU-Flash-Bytes wurden gelesen.
Das ist ein praktischer Rückwegbeleg auf der anderen Station, keine
Garantie für jeden Bootloader oder diese konkrete Zielstation.

## Weshalb der kurze ELF nicht gleich dem Updatecontainer ist

- `tools/export_diagnostic_image.py` (Blob
  `94406b12a9e784d56fd97abbc97f15105e9dc498`) füllt ausdrücklich das
  ganze nominelle Anwendungsfenster mit FF und setzt die ELF-Loadbytes ein.
  Das ist eine Exportregel, keine Zusicherung über erhaltene Daten.
- `apps/cps/src/firmware.rs` (Blob
  `34f4e35cdf734b0309f992d555f89a324a1f655f`) und der historisch
  dokumentierte festformatige Writer (Blob
  `153c029f202d5a893242e9f024be0801d6976a5c`) verlangen
  exakt 251904 Byte = 246 Blöcke. Der CPS lehnt kürzere Dateien ab;
  er ergänzt oder kürzt nicht selbst. Die begrenzten relative
  Offset-/ACK-Informationen sind **kein MCU-Readback**.
- Die alte erfolgreiche Rückkehr nutzte den festen iRadio-Modus
  und die vollständige Stock-BIN. Eine Short-Image-Übertragung
  ist nicht durch diesen Versuch qualifiziert. Keine Änderung
  des Flasher-Protokolls, kein automatisches Wiederholen oder Unlock.
- Bereits verlinkte Programmteile und unbesetzte Zwischen-/Endbereiche
  getrennt betrachten. Keine alte Stock-Programmfragmente in einen
  neuen Image-Container mischen: Das wäre eine weitere ungetestete
  Firmwarezusammensetzung.

## Tatsächlicher Offline-Befund

Quellenbasis `ab85222ef11b01c1c2f1e761ce0c4ea19ad9b05a`, 1083
exportierte Git-Blobs bytegenau nach SHA/Modus/Länge abgeglichen.
Neuer lokaler ARM-Link mit Rust/Cargo 1.99.1, gleicher Quellstand.
ELF (Debugpfade im neuen Arbeitsordner) SHA256
`967d6d3ef750748bc5231cf491d1a73d3576a3695a0cd9c19ec14cb9fdb990b9`.
Der SHA256 der im RAM modellierten 24356-Byte-Loadspanne einschließlich
224 FF-Zwischenbytes ist erneut exakt
`053cf61d984c17aea95597daafc03f62cc5a3ba62c1601dfcdd6e7bb0d68073c`,
also wie der vorherige Buildnachweis. 120 Vektorworte, Reserved-Nullen
und ausführbare Handlerziele stimmen; Stock-MSP/Reset passen.
Statischer Abstand bis Initial-SP 39360 Byte, kein gemessener Peak-Stack.

| Größe / Modell | Wert |
|---|---:|
| ELF-file-backed Bytes | 24132 |
| Spanne bis Ende der letzten verlinkten Bytes | 24356 |
| Unbelegte Zwischenbytes davor, Stock-Referenz nicht FF | 224 / 219 |
| Unverlinkte Bytes insgesamt im vollständigen Fenster | 227772 |
| Referenzbytes nicht FF außerhalb aller verlinkten Bytes | 225128 |
| Insgesamt gegenüber Referenz unterschiedliche Bytes bei hypothetischem vollständigem FF-Fill | 248405 |
| Kurzes auf 1024-Byte-Blöcke gerundetes Modell | 24576 / 24 Blöcke |
| Durch kurzes Modell weggelassene Referenzbytes | 227328 |
| Letzte reservierte 4 KiB im Referenz-BIN | 4096 Nullbytes |

Das hypothetische Vollmodell würde auch die letzten 4096 Byte vollständig mit
FF abdecken, obwohl **kein ELF-Load** dort liegt. Der Linker-Reservebereich ist
somit nicht automatisch vor dem Schreiben durch einen externen Loader
geschützt. Ob, wo und mit welchen physischen Granularitäten der Loader löscht,
kann aus diesem Modell nicht abgeleitet werden. Die Nullen stammen aus der
öffentlichen Stock-Anwendungsdatei und sind **kein Auszug aus persönlichem
MCU-Flash**. Der Stock-BIN ist kein vollständiger Geräte-Dump.

Neue Prüfung `tools/audit_first_screen_package.py` vergleicht allein
die Dateibereiche mit dem definierten Referenz-BIN und gibt aggregierte
Zahlen aus. Kein Image wird geschrieben oder ausgegeben. Ein kurzes
Referenzfile, ungültiges Vektorprofil oder verlinkte Bytes im Journalbereich
werden abgelehnt; ein anderer Stock-Hash führt zu nicht erfolgreichem CLI-
Exit und keiner Behauptung über den dokumentierten Rückweg. Reproduzierbar:

```sh
python3 tools/audit_first_screen_package.py <first-screen.elf> <stock-v1.16.bin>
```

**35/35 lokale Pythonfälle**: 5 neue Paketprüfungen, 26 bisherige
ELF/Image/Vektor-Prüfungen und 4 bestehende Exportprüfungen. Kein Geräte-
oder COM-Zugriff. Das erfolgreiche numerische Ergebnis hat immer
`flash_authorized=false` und `hardware_qualified=false`.

## Checkliste vor einem benutzerseitigen Geräteversuch

- [x] Getrenntes Display-only ELF, logische Tests und verlinkte
  Pre-init-/Terminal-Emulation, korrekte Referenzvektoren.
- [x] Zusätzliche [Emulation des vollständigen verlinkten Display-Startpfads](UV98-PLUS-LINKED-START-EMULATION.md): Normalpfad und fünf gezielte Fehlerfälle; 76800 UI-Pixel stimmen mit dem Host-Entwurf überein. Kein physischer Gerätenachweis.
- [x] Das öffentlich dokumentierte Stock-1.16-Referenzfile bytegenau
  verifiziert, historische Wiederherstellung auf anderer UV98-Station
  mit demselben SHA256 belegt.
- [ ] Mit dem Besitzer, sobald der PC/das Funkgerät wieder verfügbar ist,
  die lokal vorhandene separate Stock-BIN anhand der obigen Länge und
  Prüfsumme abgleichen; hierfür muss er die Datei nicht übermitteln.
  Sicher verfügbare lokale Kopie und persönliche doppelte Storage-Backups
  sowie exportierte Einstellungen bestätigen. Keine als Trojaner
  quarantänisierte Hersteller-EXE erneut ausführen, Schutz nicht abschalten.
- [ ] Geräte-/Loader-Zuordnung und tatsächliche Schreib-/Erase-Grenzen
  sowie den passenden, verifizierten Benutzer-Flasher klären. Der
  reguläre PTT-Loader und ein Stock-Rückweg wurden durch den Besitzer
  bereits praktisch beobachtet; die separate BIN-Wiederherstellung
  auf genau dieser Station steht offen. Keine Garantie für einen
  gelöschten Loader, geschützte MCU-Bereiche oder nicht gelesene Daten.
- [ ] Erst gemeinsam entscheiden, ob mit den verbleibenden Unsicherheiten
  ein explizit experimenteller, nicht für den Betrieb bestimmter
  Geräteversuch vertretbar ist. Kein eigenständiger Flash und keine
  selbständige TX-Aktivierung. Erfolgreichen Anwendungsstart, Display,
  tatsächliche RF-Inaktivität und Rückkehr separat testen.

**Es wurde kein Updatecontainer und keine Flash-Datei erzeugt.**
