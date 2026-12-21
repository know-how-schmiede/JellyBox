# GUI-Verbesserungen

Aktuelle Projektversion: [version.md](../version.md). Gestaltung: [Designguide](../DESIGNGUIDE.md). Prüfungen: [Prüfplan](TEST_PLAN.md#36-gui-verbesserungen).

Der Nutzer beauftragt fünf getrennte Änderungen mit jeweils eigenem lokalen Commit. CEC wird ausdrücklich zurückgestellt. Alle fünf Punkte werden ohne Zwischenabnahme umgesetzt; die Sichtprüfung folgt am Ende. Die vorhandenen Grafiken bleiben erhalten. Die später ausdrücklich beauftragten [Bibliotheksansichten mit Postern und Karten](LIBRARY_VIEWS.md) sind ein eigenes Folgepaket.

| Version | Änderung | Stand |
| --- | --- | --- |
| 0.1.10 | Direkt nach der Anmeldung in die Bibliotheken | Nativ und am KMS-Menü geprüft; Nutzersichtprüfung am Ende |
| 0.1.11 | Einheitliche Kopfzeile und Navigationspfad | Nativ und am KMS-Menü geprüft; Nutzersichtprüfung am Ende |
| 0.1.12 | Übersichtlichere Titelliste | Nativ und am KMS-Menü geprüft; Nutzersichtprüfung am Ende |
| 0.1.13 | Strukturierte Detailansicht mit hervorgehobener Wiedergabe | Nativ und am KMS-Menü geprüft; Nutzersichtprüfung am Ende |
| 0.1.14 | Einheitliche Bedien-, Lade- und Fehlerhinweise | Gesamtstand aktiviert; native und Geräteprüfungen bestanden, Nutzersichtprüfung offen |

## Verhalten

### Direkt nach der Anmeldung in die Bibliotheken

Nach erfolgreicher Anmeldung oder Sitzungswiederherstellung direkt Bibliotheken; Verbindung und Konto bleiben per Zurück erreichbar.

### Einheitliche Kopfzeile und Navigationspfad

Gemeinsame Wortmarke, Logo und Abstände; verständlicher Pfad durch Bibliotheken, Ordner und Titeldetails.

### Übersichtlichere Titelliste

Sechs sichtbare Einträge, Auswahlposition und optisch getrennte weitere Aktionen; alle Einträge bleiben per Tastatur erreichbar.

### Strukturierte Detailansicht mit hervorgehobener Wiedergabe

Laufzeit, gespeicherte Position und Fortschritt getrennt anzeigen; Fortsetzen beziehungsweise Abspielen als primäre Aktion hervorheben.

### Einheitliche Bedien-, Lade- und Fehlerhinweise

Kurze einheitliche Bedienhinweise; verständliche Ladezustände und deutlich erkennbare Fehlermeldungen.

## Aktivierter Gesamtstand

Alle fünf Punkte sind separat implementiert und nativ geprüft. Der Gesamtstand ist auf dem bestätigten Entwicklungs-Pi aktiviert; Version aus [version.md](../version.md), konkrete Artefaktzuordnung und Messergebnisse im [Prüfplan](TEST_PLAN.md#36-gui-verbesserungen). Die vorherige Installation bleibt für eine Rückkehr erhalten. Die vorhandene private Jellyfin-Sitzung wurde beim Wechsel unverändert wiederverwendet. Der Nutzer prüft jetzt die Oberfläche; CEC bleibt zurückgestellt.

## Abnahme

Native Prüfungen und Geräteabläufe werden für jede Version getrennt erfasst. Software-Renderbilder bei 1080p und 720p ersetzen keine vollständige TV-/CEC-Abnahme. Alte installierte Version, geprüfte Kandidaten und zuletzt aktivierter Stand bleiben unterscheidbar. Die vorhandene Ausschaltberechtigung bleibt erhalten; ein Hardwaretest löst keinen Shutdown aus.
