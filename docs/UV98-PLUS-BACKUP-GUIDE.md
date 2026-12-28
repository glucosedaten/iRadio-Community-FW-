# Eigene UV-98 Plus Sicherung – vor dem ersten Custom-Flash

Stand 28.12.2026 · Keine Flashfreigabe. Dieses Verfahren liest den
**externen Storage** mit der bereits installierten NicFW. Es ist kein
MCU-/Bootloader-Readback und keine Anleitung zum Restore.

## Passende Software

Laut [NicSure aktuellem RT-880/UV-98 Release](https://www.patreon.com/nicsure/posts/nicfw880-v5-18-152577670)
ist Firmware 5.18.07 ein reines Firmware-Update. Zugehörige RMS-Version
ist [RMS880 5.18.05](https://github.com/nicsure/RMS880/releases/tag/5.18.05).
[Windows x64-Archiv](https://github.com/nicsure/RMS880/releases/download/5.18.05/win-x64.7z). Falls ein eingebetteter Browser den Download nicht öffnet, die [separate GitHub-Asset-Liste](https://github.com/nicsure/RMS880/releases/expanded_assets/5.18.05) im normalen Browser öffnen.
Das Archiv ist laut Release-Metadaten 12190488 Byte, SHA-256
`e2a346250ee948f272bb28ef7294a546f4feb3fac94c33288a410120754bc4f1`.
Bei einer älteren installierten NicFW die zugehörige RMS-Version wählen.
[Versionshinweise](https://github.com/nicsure/nicFW880_950_Docs/blob/main/RMS880.wiki/RMS-Operation.md).
Keine Firmware aktualisieren, nur um ein Backup zu erhalten. Vor späterem Schreiben muss das exakt auf diesem iRadio bereits erfolgreich verwendete Stock-Update separat vorliegen; eine fremde Stock-Referenz und ein Storage-Dump allein beweisen keinen Rückweg. Die Seriennummerngrenze 300 in der RMS-Anleitung betrifft die Modellauswahl früher Radtel-Exemplare, nicht den Nachweis der individuellen iRadio-Boardrevision.

## Leseschritte

1. Stabile Versorgung und bekanntes funktionierendes Programmierkabel
   verwenden. Gerät mit NicFW normal starten, **nicht** mit PTT/Recovery.
   Während des Lesens keine Bedienung und keine Einstellungen ändern.
2. In RMS COM-Port des Kabels wählen. Für Storage-Lesen empfiehlt der
   Autor circa 345600 Baud; bei Fehlern niedriger und einen neuen
   Leselauf versuchen.
3. Reiter Firmware: **Read Flash Image**; vollständigen Blockzähler
   bis Null abwarten. **Save Flash Image** unter eigenem neuen Dateinamen.
4. RMS komplett schließen und erneut starten. Zweiten unabhängigen
   Lesevorgang in eine **andere** Datei speichern. Nicht überschreiben.
5. Beide sollten jeweils 4194304 Bytes umfassen (4 MiB laut vorhandener
   UV98-Storage-Referenz). Dateigröße und SHA-256 lokal prüfen:
   `Get-FileHash *.880spi -Algorithm SHA256` im Backup-Ordner.
   Bei Abweichung beide unverändert behalten und Ursache abklären.
6. Als zusätzliche Exporte je `Read` und dann `Save` für Codeplug,
   Calibration und Power; keine Werte ändern, niemals Write anklicken.
   Codeplug allein schließt Power, Calibration, Fonts und UI aus.
   Storage-Dumps, Exporte und bekannte passende Stock-/nicFW-BINs
   zusätzlich auf einen zweiten Datenträger sichern; privat behalten.

[Originalanleitung Storage](https://github.com/nicsure/nicFW880_950_Docs/blob/main/RMS880.wiki/Firmware-Tab.md),
[Port/Baud](https://github.com/nicsure/nicFW880_950_Docs/blob/main/RMS880.wiki/RMS-Serial.md),
[Codeplug-Umfang](https://github.com/nicsure/nicFW880_950_Docs/blob/main/RMS880.wiki/Codeplug-Tab.md).

**Keine** Schaltflächen `Write Flash Image`, `Flash Firmware`, `Write`,
Factory Reset, Format, Migration oder Restore im Sicherungsschritt verwenden.
Ein eigener aktueller Dump schützt persönliche Einstellungen besser als
ein heruntergeladenes Referenzbackup. Identische Dumps belegen nur die
Übereinstimmung des ausgelesenen Storage, nicht alle physischen Speicher
oder eine erfolgreiche Wiederherstellung. Keine Sicherungsbytes,
Kanal-/Rufcodes oder individuelle Kalibrierung öffentlich teilen.

## Status

- [x] Passende RMS-Quelle, Leseanleitung und Vergleichsplan zugestellt.
- [x] Zwei eigene Storage-Dumps aus normal gestartetem NicFW mit RMS880 5.18.05 und iRadio-Profil gelesen; Besitzer bestätigt, dass dies nicht im Recovery funktioniert. Privates Foto 28.12.2026 zeigt beide als 4,00 MB und gleiche SHA-256 im lokalen PowerShell-Vergleich. Zweites privates Foto zeigt den exakten PowerShell-Längenvergleich: beide Dateien jeweils 4.194.304 Byte. Keine privaten Hashes, Dateipfade oder Inhalte veröffentlicht.
- [x] Persönliche Codeplug-, Kalibrierungs-, Powercal-, Kanal-, Gruppen-, Bandplan-, Scan-, Settings-, UI- und Tasten-Exporte sind laut privatem Explorer-Foto vom 28.12. vorhanden. Inhalte nicht eingesehen/veröffentlicht.
- [x] Vorhandene bekannte Stock-Upgrade-Datei anhand privatem Dateilistenfoto und Besitzerbestätigung identifiziert: `UV98plus V1_16 Upgrade Tool 250915__Slow.exe` und dazugehöriges ZIP (ursprünglicher Herstellerdownload). Unabhängige BIN-/SHA-256-Prüfung der eingebetteten Firmware und des Pakets noch offen. Das Archiv und die EXE bleiben privat; nicht ausgeführt.
- [x] Zusätzliche Kopie der Sicherungen auf Cloud-Speicher laut Besitzer bestätigt. Keine Inhalte der privaten Sicherung übertragen oder überprüft.
- [ ] Separate physische Offline-Kopie empfohlen; noch nicht bestätigt.
- [ ] Interne MCU-/Bootloader-/USD-Abdeckung und Loadergrenzen separat
  nachweisen. Kein automatischer Restore-Test.

## Ergänzung: Stock-Rückweg – Quellenabgleich 28.12.2026

Die bisherige Hersteller-EXE ist nicht freigegeben: Windows Defender meldete
`Trojan:Win32/Yomal!rfn`, Quarantäne; Zugriff auf bereitgestelltes ZIP vom
Cloud-Dienst verweigert. Keine Ausführung, kein Umgehen einer Schutzmaßnahme,
keine Freigabe zur Wiederherstellung. Ein [Erfahrungsbericht von 2025](https://ok1if.hamqth.com/Pellmell31/Neco%20o%20Iradio%20UV82.html)
beschreibt bereits Blockierungen des Original-Updaters, beweist aber keine
Unbedenklichkeit der konkreten Datei. Die EXE-BIN konnte nicht verglichen werden.

NicSure führt in seinem [Central Hub, Related Files](https://www.patreon.com/nicsure/posts/central-hub-150725357)
die Stock-BIN ausdrücklich gemeinsam für RT-880 und UV-98 auf; dieser Link
führt direkt zu [RT-880 Stock Firmware 1.16 Binary vom 15.09.2025](https://www.patreon.com/nicsure/posts/rt-880-stock-1-138964300).
Der Autor nennt seine Flash-Apps/RMS als unterstützten BIN-Pfad. Bekannte
Vergleichsdatei: `RT-880_Upgrade_V1_16_250915.bin`, 251904 Byte,
SHA-256 `eaef215cc7084dcd94281bbffb7ab6e2dd1e79ce135f01c90e3dbc691dd16bfc`
(frühere lokale Referenzanalyse, keine neue Prüfung der EXE). Damit ist eine
modellspezifisch dokumentierte Stock-Rückfalloption vorhanden. Keine
Gleichheit mit dem UV98plus-EXE-Payload oder erfolgreiche Rückkehr auf
konkreter Zielhardware nachgewiesen. Der Quarantänebefund bleibt offen.

- [x] Separate V1.16-BIN laut privatem Screenshot zusätzlich im Cloud-Speicher gespeichert. Der neue Upload wurde nicht byteweise geprüft.

## Beobachteter Stock-Rückweg 28.12.2026 (18:43 MEZ)

- [x] Besitzer führte eigenständig ein Update mit dem Originalprogramm „UV Radio V1.16 Upgrade Tool 250915“ durch. Private Fotos zeigen Fortschritt 22/246 und 104/246, dunkles Gerätedisplay und grüne LED, anschließend „Completed!“ und wieder gestartete Stock-Oberfläche mit gespeicherten Kanälen. MUT, CTCSS und DCS-Anzeigen sind sichtbar. Keine privaten Kanalbezeichnungen, Frequenzen, Codes oder Gerätekennzeichen veröffentlichen.
- [ ] Die genaue Payload-SHA, MCU-Programmspeicher-/Loader-Schreibgrenzen, MCU-Readback und der separate RT-880-BIN-Rückweg sind nicht bestätigt. Kein Nachweis der Unbedenklichkeit der EXE; PC-Sicherheitsprüfung empfohlen. Kein weiterer Flash durch den Projektassistenten, kein Test der eigenen Firmware.
