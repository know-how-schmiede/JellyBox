# JellyBox · Timeline

Die Timeline dokumentiert Änderungen, Versionsstände, Prüfungen und tatsächliche Installationen. Neueste Einträge stehen oben. Derzeit gibt es ausschließlich Planung und Dokumentation; keine Softwareversion wurde erstellt oder auf einen Pi übertragen. Automatische Versionspflege wird mit M0 gemäß [Entwicklungsanleitung](docs/DEVELOPMENT.md#4-automatische-versionierung-und-timeline) umgesetzt.

## 19.12.2026 · Pi-Arbeitsplatz und Entwicklungsablauf · Planungsstand

- **Änderung und Grund:** Entwicklung und Anwendungstests ab M0 direkt auf einem Raspberry Pi 4 mit 2 GB RAM am Arbeitsplatz, eigenem Monitor und USB-Tastatur festgelegt. Windows/VS Code bleibt für Quelltext, Git und Steuerung nutzbar; LXC-Tests verschoben.
- **Zugang und Updates:** Funktionsfähiges SSH-Grundsystem und selbstständige Codex-Steuerung aus PowerShell über SSH/SCP vorgesehen. Zielidentität, getrennte Vorbereitung, Pi-Build, geordneter Dienstwechsel, Versionsprüfung und Rückkehr dokumentiert.
- **Versionen:** Zentrale Cargo-Version, automatische Versionsfortschreibung und gemeinsame Timeline-Pflege für M0 spezifiziert. Noch keine Version vergeben und keine Automatik implementiert.
- **Quellstand:** Dokumentationsfortschreibung auf Basis von `9b5c277`; neuer Git-Commit noch nicht erstellt.
- **Prüfungen:** Windows-Programme `ssh` und `scp` gefunden. 8 Markdown-Dateien, 75 lokale Verweise, 7 Mermaid-Diagramme sowie alle 3 TOML-Beispiele und das Timer-JSON erfolgreich geprüft; Git-Diff ohne Formatfehler. DEV01–DEV10 bleiben offen; siehe [Prüfplan](docs/TEST_PLAN.md#6-entwicklungszugang-updates-und-versionierung).
- **Installation:** Keine Verbindung, Übertragung oder Installation durchgeführt. Tatsächlicher Pi-Installationsstand unbekannt.
- **Offen:** Pi aufstellen, Zugang und Pfade bestätigen, SSH einschließlich Neustart prüfen, Versions-/Updatewerkzeuge in M0 umsetzen und DEV01–DEV10 auswerten. Monitorbild allein ist keine CEC-Abnahme.

## 19.12.2026 · PowerManager-Dokumentation · Planungsstand

- **Änderung:** README und Designguide ergänzt; Konzepte zu PowerManager, HDMI-CEC und Tasmota sowie Prüfplan vollständig angelegt.
- **Architektur:** Always On als JellyBox-Standard, hardwareunabhängiger Kern, gemeinsamer CEC-Adapter, externer Haltnachweis und unabhängiger Wiederanlauf für Full Shutdown.
- **Quellstand:** Commit `9b5c277` — `docs: add PowerManager concept, HDMI-CEC control and Tasmota integration`.
- **Prüfungen:** Damaliger Stand: 6 Markdown-Dateien, 58 lokale Verweise, 7 Mermaid-Diagramme, 3 TOML-Beispiele und 1 Timer-JSON geprüft. Details im [Abschlussprotokoll](docs/TEST_PLAN.md#2-dokumentationsprüfung).
- **Installation und offene Tests:** Kein Programmcode, kein Image und keine Übertragung; M0–M5, P1–P5 sowie Hardware- und Nutzerabnahmen offen. Kein Push durchgeführt.
