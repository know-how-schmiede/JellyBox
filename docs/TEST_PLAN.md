# PowerManager · Prüfplan und Abschlussprotokoll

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
| Meilensteine und Reihenfolge | [P0–P5 in der README](../README.md#powermanager-meilensteine-geplant), M0–M5 unverändert |
| Deutsche Dokumentation, keine Zugangsdaten und kein Programmcode | Dokumentationsprüfung und Git-Änderungsumfang |

## 2. Dokumentationsprüfung

Die Abschlussprüfung umfasst README.md, DESIGNGUIDE.md sowie alle Markdown-Dateien unter docs/. Lokale Links einschließlich Bilder und Überschriftenanker, Markdown-Struktur, Mermaid-Syntax, TOML-/JSON-Beispiele und Git-Diff werden geprüft. Externe Primärquellen für CEC, Tasmota und den GPIO-Prüfkandidaten wurden gelesen; sie ersetzen keine Geräteabnahme.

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
| M0–M5 | Bisherige Desktop-Prüfungen und H1–H7 aus der README | Offen; außerhalb dieses Dokumentationsauftrags |
| P0 | Dokumentationsabdeckung und Konsistenz | Dokumentationsprüfung bestanden; Nutzer-/Hardwareabnahme separat offen |
| P1 | PM01–PM05, PM10, PM16/PM17 im simulierten Kern | Offen |
| P2 | PM06–PM08 und CEC01–CEC07 am Pi/TV | Offen |
| P3 | PM09–PM12/PM18 und TV-UI-Abnahme | Offen |
| P4 | PM13–PM17/PM20 sowie TA02–TA07/TA09 | Offen; Full Shutdown bleibt gesperrt |
| P5 | PM19, TA01/TA08 und definierte spätere Integrationen | Offen |

Empfohlene Reihenfolge: M0 → simulierter PowerManager → CEC-Hardwareprüfung → lokale Einstellungen und Jellyfin-Fortschritt → extern nachgewiesener Full Shutdown → Energiehistorie/Fleet. Die bestehenden M-Meilensteine behalten ihre Voraussetzungen; P3 benötigt M3/M4. Das InfoBox-Projekt bekommt eine eigene Umsetzung und Abnahme.

## 4. Vorlage für spätere Testprotokolle

Für jeden Versuch erfassen: Test-ID und Datum, Git-Commit, Umgebung/Adapterversion, Pi/RAM, OS/Kernel, TV/HDMI-Pfad, Tasmota-Modell/Firmware/Relais, Supervisor/Haltkanal, Modus/Planrevision, Uhrqualität/Zeitzone, Vorbereitung, Schritte, Soll-/Istzustand, zeitliche Messung, bereinigte Logs, Ergebnis und offene Nachtests. Für UI-Abnahmen Auflösung und Nutzerbestätigung ergänzen.

Ein fehlender Test ist **offen**, kein Erfolg. Full Shutdown erfordert die positive Hardwareabnahme von Haltkanal, Fehlerverhalten und unabhängigem Wiederanlauf. Keine Tests an echter Installation oder Geräten wurden in diesem Auftrag durchgeführt.

## 5. Timeline

| Datum | Arbeit und tatsächlicher Stand |
| --- | --- |
| 19.12.2026 · vorheriger JellyBox-Arbeitsstand | README und Designguide um PowerManager erweitert, POWER_MANAGER.md angelegt. HDMI_CEC.md und TASMOTA_INTEGRATION.md wurden bereits verlinkt, fehlten aber. Kein Abschlusscommit vorhanden. |
| 19.12.2026 · Abschluss dieses Auftrags | Ursprünglichen Auftrag mit dem JellyBox-Dateistand abgeglichen; fehlende CEC-/Tasmota-Dokumente und dieses Prüfprotokoll ergänzt. Anforderungen, Links, Beispiele und Diagramme geprüft; Ergebnisse in Abschnitt 2. Kein Programmcode, keine Installation und kein Push. |

Vorgesehene Commit-Nachricht: `docs: add PowerManager concept, HDMI-CEC control and Tasmota integration`. Der Git-Commit selbst liefert nach Erstellung seinen endgültigen Hash; Hardware- und Nutzerabnahmen bleiben offen.
