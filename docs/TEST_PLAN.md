# JellyBox · Prüfplan und Abschlussprotokoll

**Stand: 19.12.2026.** Dieser Prüfplan unterscheidet den Abschluss des Dokumentationsauftrags von späteren Software-, Hardware- und Nutzerabnahmen. Es gibt noch keinen Programmcode und kein installierbares Image. M0–M5 und P1–P5 sind offen.

## 1. Umfang des ursprünglichen Auftrags

Der Auftrag erweitert ausschließlich die deutsche Projektplanung um einen modularen PowerManager; Programmcode und Push sind ausgeschlossen. Bestehende Grafiken und Projektentscheidungen bleiben erhalten. Die Roadmap steht in der README; eine zusätzliche ROADMAP.md ist nicht erforderlich. Die übergebenen Fusion-Vorgaben betreffen dieses Projekt ohne Fusion-Add-in nicht.

| Anforderung | Nachweis |
| --- | --- |
| JellyBox identifizieren, Always On als Standard | [README](../README.md#powermanager), [Betriebsmodi](POWER_MANAGER.md#1-funktionsumfang-und-betriebsmodi) |
| Drei Modi und modularer, simulierbarer Kern | [Architektur und Verträge](POWER_MANAGER.md#2-architektur-und-schnittstellen) |
| TV-Wake, HDMI-Quelle, Standby und Fernbedienung | [HDMI-CEC](HDMI_CEC.md) |
| HTTP/MQTT, Timer, Messung und spätere TasmotaFleet-Anbindung | [Tasmota-Integration](TASMOTA_INTEGRATION.md) |
| Sicherer Shutdown und externer Wiederanlauf | [Ausschaltablauf](POWER_MANAGER.md#5-ausschalten-und-sicherer-shutdown), [externe Freigabe](TASMOTA_INTEGRATION.md#3-externe-abschaltfreigabe) |
| Woche, Ausnahmen, Verlängerung, Wartung und Europe/Berlin | [Zeitregeln mit TOML-Beispielen](POWER_MANAGER.md#3-zeitsteuerung-und-lokale-konfiguration) |
| Position sichern, Jellyfin-Abgleich und Warnung | [Fortschrittssicherung](POWER_MANAGER.md#wiedergabeposition-und-serverausfall), [UI-Planung](../DESIGNGUIDE.md#10-powermanager--geplante-einstellungen-und-statusanzeigen) |
| Separates späteres InfoBox-Profil, keine Laufzeitkopplung | [MakerLab-InfoBox](POWER_MANAGER.md#7-separates-profil-für-makerlab-infobox) |
| Fehler, Hardware, offene Annahmen und Abnahmekriterien | [PowerManager](POWER_MANAGER.md#6-fehlerfälle-protokollierung-und-hardware), CEC01–CEC07, TA01–TA09, PM01–PM20 |
| Meilensteine und Reihenfolge | [P0–P5 in der README](../README.md#powermanager-meilensteine-geplant); aktuelle Ergänzungen zur Entwicklungsumgebung in Abschnitt 6 |
| Deutsche Dokumentation, keine Zugangsdaten und kein Programmcode | Dokumentationsprüfung und Git-Änderungsumfang |

## 2. Dokumentationsprüfung

Die folgende Tabelle dokumentiert die ursprüngliche PowerManager-Abschlussprüfung für Commit `9b5c277`. Die spätere Dokumentationsfortschreibung einschließlich Timeline.md wird gesondert in Abschnitt 6 geprüft. Lokale Links einschließlich Bilder und Überschriftenanker, Markdown-Struktur, Mermaid-Syntax, TOML-/JSON-Beispiele und Git-Diff werden geprüft. Externe Primärquellen für CEC, Tasmota und den GPIO-Prüfkandidaten wurden gelesen; sie ersetzen keine Geräteabnahme.

| Prüfung | Ergebnis |
| --- | --- |
| Markdown-Struktur und geschlossene Codeblöcke | 6 Dateien geprüft; markdownlint ohne Befund mit den unten erläuterten Stilausnahmen |
| Lokale Dateien, Bilder und Überschriftenanker | 58 lokale Verweise einschließlich aller Überschriftenanker erfolgreich aufgelöst |
| Mermaid-Diagramme | Alle 7 Diagramme mit Mermaid 11 syntaktisch validiert; Abläufe fachlich gelesen. Keine visuelle Browserabnahme durchgeführt. |
| TOML-/JSON-Beispiele | 3 TOML-Beispiele und 1 Timer-JSON erfolgreich geparst; Timer entspricht Montag–Freitag 07:25 Uhr, ausschließlich ON |
| Modusgrenzen, Sicherheit und Anforderungsabdeckung | Gegen ursprünglichen Auftrag gelesen; 20 PM-, 7 CEC- und 9 Tasmota-Prüffälle vorhanden; 4 Zeitpunkte an den Europe/Berlin-Zeitwechseln 2026 mit Intl geprüft |
| Git-Diff und unveränderte Projektgrafiken | `git diff --check` ohne Befund; ausschließlich 6 Markdown-Dateien im Änderungsumfang; Grafiken unverändert |

Prüfwerkzeuge wurden ausschließlich in einem temporären Verzeichnis installiert; keine neuen Projektabhängigkeiten. Verwendet wurden markdownlint-cli2 0.25.0, Mermaid 11, github-slugger und smol-toml. Für markdownlint wurden Zeilenlänge und Tabellenspaltenstil (MD013/MD060) sowie die bestehenden README-Gestaltungen „Banner vor H1“ und „fette Unterzeile“ (MD041/MD036) ausgenommen. Anwendungs- oder Hardwaretests werden durch diese Dokumentationsprüfung nicht als bestanden gewertet.

## 3. Spätere Umsetzung und Freigaben

| Phase | Prüfungen | Status |
| --- | --- | --- |
| M0–M5 | Anwendungsprüfungen nativ auf dem Entwicklungs-Pi, DEV01–DEV10 und H1–H7 aus der README | Offen; außerhalb dieses Dokumentationsauftrags |
| P0 | Dokumentationsabdeckung und Konsistenz | Dokumentationsprüfung bestanden; Nutzer-/Hardwareabnahme separat offen |
| P1 | PM01–PM05, PM10, PM16/PM17 im simulierten Kern | Offen |
| P2 | PM06–PM08 und CEC01–CEC07 am Pi/TV | Offen |
| P3 | PM09–PM12/PM18 und TV-UI-Abnahme | Offen |
| P4 | PM13–PM17/PM20 sowie TA02–TA07/TA09 | Offen; Full Shutdown bleibt gesperrt |
| P5 | PM19, TA01/TA08 und definierte spätere Integrationen | Offen |

Empfohlene Reihenfolge: M0 → simulierter PowerManager → CEC-Hardwareprüfung → lokale Einstellungen und Jellyfin-Fortschritt → extern nachgewiesener Full Shutdown → Energiehistorie/Fleet. Die bestehenden M-Meilensteine behalten ihre Voraussetzungen; P3 benötigt M3/M4. Das InfoBox-Projekt bekommt eine eigene Umsetzung und Abnahme.

## 4. Vorlage für spätere Testprotokolle

Für jeden Versuch erfassen: Test-ID und Datum/Uhrzeit mit Zeitzone, Projektversion, Git-/Quellstand, tatsächlich installierten Stand, unkritische Zielkennung, Umgebung/Adapterversion, Pi/RAM, OS/Kernel, Monitor/TV/HDMI-Pfad, Tasmota-Modell/Firmware/Relais, Supervisor/Haltkanal, Modus/Planrevision, Uhrqualität/Zeitzone, Vorbereitung, Schritte, Soll-/Istzustand, zeitliche Messung, bereinigte Logs, Ergebnis und offene Nachtests. Für UI-Abnahmen Auflösung und Nutzerbestätigung ergänzen; Änderung und Übertragung in [Timeline.md](../Timeline.md) referenzieren.

Ein fehlender Test ist **offen**, kein Erfolg. Full Shutdown erfordert die positive Hardwareabnahme von Haltkanal, Fehlerverhalten und unabhängigem Wiederanlauf. Keine Tests an echter Installation oder Geräten wurden in diesem Auftrag durchgeführt.

## 5. Historie des PowerManager-Dokumentationsauftrags

Die fortlaufende Projekthistorie wird ab jetzt zentral in [Timeline.md](../Timeline.md) gepflegt. Die folgende Tabelle bleibt als historisches Abschlussprotokoll erhalten.

| Datum | Arbeit und tatsächlicher Stand |
| --- | --- |
| 19.12.2026 · vorheriger JellyBox-Arbeitsstand | README und Designguide um PowerManager erweitert, POWER_MANAGER.md angelegt. HDMI_CEC.md und TASMOTA_INTEGRATION.md wurden bereits verlinkt, fehlten aber. Kein Abschlusscommit vorhanden. |
| 19.12.2026 · Abschluss dieses Auftrags | Ursprünglichen Auftrag mit dem JellyBox-Dateistand abgeglichen; fehlende CEC-/Tasmota-Dokumente und dieses Prüfprotokoll ergänzt. Anforderungen, Links, Beispiele und Diagramme geprüft; Ergebnisse in Abschnitt 2. Kein Programmcode, keine Installation und kein Push. |

Abgeschlossen mit Commit `9b5c277`: `docs: add PowerManager concept, HDMI-CEC control and Tasmota integration`. Hardware- und Nutzerabnahmen bleiben offen.

## 6. Entwicklungszugang, Updates und Versionierung

Die [Entwicklungsanleitung](DEVELOPMENT.md) und die README legen den Arbeitsplatz-Pi mit SSH als aktuelle Build-/Testumgebung fest. LXC-/Windows-Laufzeittests sind verschoben. Das ändert die Entwicklungsbasis M0 und ergänzt M1 um den Updateweg; die fachlichen Ziele M0–M5 und P1–P5 bleiben bestehen.

**Alle folgenden Gerätetests sind offen.** SSH/SCP sind am Windows-Rechner vorhanden; kein SSH-Login, Pi-Build oder Update wurde durchgeführt. Ein eigener Monitor bestätigt nicht automatisch CEC-Fähigkeit.

| ID | Test und Umgebung | Erfolgskriterium |
| --- | --- | --- |
| DEV01 | Grundsystem, Netzwerk, bestätigte Identität und SSH | Richtiger Pi/Benutzer, verifizierter Host-Fingerprint und nichtinteraktive Anmeldung mit verfügbarem Schlüssel; keine Geheimnisse in Git |
| DEV02 | Kontrollierter Neustart des Pi | SSH kommt ohne lokalen Login zurück; Zugang unabhängig vom JellyBox-Dienst; aktive Version erneut ermittelt |
| DEV03 | M0-Build, rustfmt, Clippy, Tests und Demo auf dem Pi | Native ARM64-Ausführung belegt, Ergebnisse und Ressourcen erfasst; kein erforderlicher Windows-/LXC-Anwendungsbuild |
| DEV04 | Übertragung und absichtlich fehlerhafter Kandidatenbuild | Quelle/Version/Ziel eindeutig; aktive Installation unverändert; Fehler in Timeline, keine Erfolgsmeldung |
| DEV05 | Dienstupdate, ab vorhandenem Player zusätzlich während der Wiedergabe | Vollständiger Dienstwechsel; Konfiguration/Sitzung erhalten; tatsächliche neue Version und Logs geprüft. Mit vorhandenem Player zusätzlich geordnetes Ende und Positionssicherung nachweisen; bis dahin diesen Teil offen halten. |
| DEV06 | Rückkehr nach fehlgeschlagenem Start | Vorherige kompatible Version wieder aktiv, Daten erhalten, SSH erreichbar und Rückkehr protokolliert |
| DEV07 | SSH-gestarteter Grafikbetrieb am Arbeitsplatzmonitor | Physische Bildausgabe/DRM-Rechte und Eingabe geprüft; Nutzer bestätigt Sichtprüfung, Dienststatus allein genügt nicht |
| DEV08 | Monitor/TV, Audio und CEC getrennt aufnehmen | Fähigkeiten nachgewiesen; ohne geeignete Hardware bleiben H2/CEC oder Tontests offen |
| DEV09 | Versions-/Timeline-Automatik einschließlich Fehler und Wiederholung | Eine zentrale Cargo-Version; konsistente Lockdatei/Anzeige/Artefakte; abgeschlossene Änderung erhöht Version und ergänzt Timeline; unveränderte Wiederholung erhöht nicht erneut; fehlgeschlagene Übertragung gilt nicht als installiert |
| DEV10 | Optionaler früher Image-Test auf separater Testkarte | Boot am Pi, gerätespezifisch eingerichteter SSH-Zugang, richtige Version und kein eingebautes gemeinsames Zugangspasswort/privater Schlüssel; ursprüngliche Testinstallation erhalten |

Dokumentationsprüfung dieser Fortschreibung bestanden: 8 Markdown-Dateien ohne Lint-Befund mit den in Abschnitt 2 erläuterten Stilausnahmen, 75 lokale Verweise einschließlich Überschriftenankern aufgelöst, 7 Mermaid-Diagramme syntaktisch validiert, 3 TOML-Beispiele und 1 Timer-JSON erfolgreich geparst. DEV01–DEV10 sind vollständig als offene Prüffälle erfasst. `git diff --check` ohne Befund; ausschließlich Dokumentation geändert. Die Durchführung von DEV01–DEV10 und die automatische Versionierungsfunktion sind nicht Bestandteil dieser reinen Dokumentationsänderung.
