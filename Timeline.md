# JellyBox · Timeline

Die Timeline dokumentiert Änderungen, Versionsstände, Prüfungen und tatsächliche Installationen. Neueste Einträge stehen oben. Aktuelle Projektversion: [version.md](version.md). Arbeitsweise und Meilensteine stehen in [AGENTS.md](AGENTS.md) und [ROADMAP.md](ROADMAP.md). Derzeit gibt es ausschließlich versionierte Planung und Dokumentation; keine App wurde erstellt oder auf einen Pi übertragen. Historische Einträge behalten ihre damalige Versionsangabe beziehungsweise Kennzeichnung als unversionierter Planungsstand. Automatische Versionspflege wird mit M0 gemäß [Entwicklungsanleitung](docs/DEVELOPMENT.md#4-automatische-versionierung-und-timeline) umgesetzt.

## 19.12.2026 · 23:23 CET (UTC+01:00) · Version 0.0.4 · Dokumentationsänderungen ohne Release

- **Änderung und Grund:** Nutzerentscheidung präzisiert: Reine Dokumentationsänderungen auf `main` erzeugen kein Release, keinen Tag und keinen Image-Build. Die frühere Regel für jeden Main-Push ist damit ersetzt. Dokumentationsprüfungen dürfen weiterhin laufen.
- **Release-Umfang:** Änderungen an Anwendung, Laufzeitressourcen, Abhängigkeiten oder Build-/Image-/Release-Verfahren sowie damit gemischte Dokumentationsänderungen bleiben release-relevant. Geplante Klassifikation berücksichtigt den gesamten Push, neue/gelöschte/umbenannte Dateien und behandelt unbekannte Pfade nicht als Dokumentationsausnahme.
- **Versionen und Dokumentation:** Projektversion auf 0.0.4 fortgeschrieben. Versionszuordnung und Timeline-Pflege bleiben auch für Dokumentation bestehen, lösen allein aber keine Veröffentlichung aus. AGENTS.md, README, Roadmap, Versionsregeln, Entwicklungsanleitung und Prüfplan angepasst; REL04/REL07 korrigiert und REL08 ergänzt.
- **Quellstand und Prüfungen:** Weiterhin Arbeitsbaum auf `feature/raspi-image`, Basis `e08820f`, einschließlich vorheriger Dokumentationspakete. Ergebnisse in [Abschnitt 10 des Prüfplans](docs/TEST_PLAN.md#10-dokumentationsänderungen-ohne-release). Historische Timeline-Einträge behalten die damaligen Entscheidungen.
- **Installation und offen:** Kein Workflow implementiert oder auf GitHub aktiviert; keine Image-Erstellung, Verbindung, Installation, Veröffentlichung oder Änderung an main. Image-/Release-Automatik und REL01–REL08 bleiben offen.

## 19.12.2026 · 23:20 CET (UTC+01:00) · Version 0.0.3 · Image-Branch und automatischer Main-Release-Ablauf

- **Änderung und Grund:** Nutzerwunsch für erste Raspberry-Pi-Image-Versuche in einem eigenen Branch festgehalten. Nach nachgewiesenem Testbetrieb soll der geprüfte Stand per Merge nach `main` übernommen werden. Jeder Main-Push soll anschließend nach erfolgreichen Builds/Prüfungen ein automatisches Release auslösen, einschließlich reiner Dokumentationsänderungen.
- **Git-Stand:** Lokalen Branch `feature/raspi-image` auf Basis von `e08820f` angelegt und dorthin gewechselt. Vorhandene Dokumentationsänderungen im Arbeitsbaum erhalten; weiterhin nicht committiert. `main` nicht verschoben; kein Push, Merge, Tag oder Release ausgeführt.
- **Versionen und Dokumentation:** Projektversion auf 0.0.3 fortgeschrieben. AGENTS.md, README, Roadmap, Entwicklungsanleitung und Versionsregeln um Branch-Ablauf, Testbetrieb, eindeutige Versionen/Tags, Artefakte und Fehler-/Wiederholungsverhalten ergänzt. Historische Protokolle bleiben unverändert.
- **Prüfungen:** 11 Markdown-Dateien ohne Lint-Befund, 160 lokale Verweise samt Ankern sowie 7 Diagramme und TOML-/JSON-Beispiele erfolgreich geprüft; Git-Diff ohne Formatfehler. Lokale Branch-Zeiger geprüft: main/origin/main und neuer Branch-Start auf `e08820f`. Geplante REL01–REL07 in [Abschnitt 9 des Prüfplans](docs/TEST_PLAN.md#9-image-branch-und-automatische-main-releases). Keine ausführbare Image-/Release-Automatik vorhanden oder getestet.
- **Installation und offen:** Keine Verbindung, Image-Erstellung, SD-Übertragung, Installation oder Rückkehr durchgeführt; tatsächlicher Pi-Installationsstand unbekannt. Image-Rezept, Build-/Release-Workflows, GitHub-Nachweise und Testbetrieb am Pi noch umzusetzen. M5 und bisherige App-/Geräteabnahmen bleiben offen.

## 19.12.2026 · 23:15 CET (UTC+01:00) · Version 0.0.2 · InfoBox als unverbindlicher Variantenentwurf

- **Änderung und Grund:** Nutzergrenze präzisiert: MakerLab-InfoBox ist ausschließlich eine mögliche zukünftige Variante außerhalb dieses Projekts. In JellyBox erfolgt weder Umsetzung noch Integration, auch nicht in späteren Meilensteinen.
- **Arbeitsanweisung und Planung:** AGENTS.md entsprechend verbindlich ergänzt; InfoBox-Profil aus P5 entfernt. Sinnvolle Modulgrenzen und neutrale Player-Ereignisse dürfen Wiederverwendung erleichtern; keine vorsorgliche Varianteninfrastruktur. Bestehende InfoBox-Ideen bleiben ausdrücklich unverbindlicher Ausblick ohne JellyBox-Aufgaben oder Abnahmekriterien.
- **Dokumentation:** README, Designguide, PowerManager-, Entwicklungs- und Tasmota-Dokumentation sowie Prüfplan angepasst. JellyBox-Startdiagramm, Wiedergabeanschluss und PM20 auf JellyBox beschränkt; zentrale Projektversion auf 0.0.2 fortgeschrieben. Frühere Timeline-Einträge bleiben historische Stände.
- **Quellstand:** Änderungen im Arbeitsbaum auf Basis von `e08820f`, einschließlich des vorausgehenden Dokumentationspakets; noch kein neuer Commit.
- **Prüfungen:** 11 Markdown-Dateien ohne Lint-Befund, 151 lokale Verweise samt Ankern und alle 7 Diagramme erfolgreich geprüft; TOML-/JSON-Beispiele weiterhin gültig. Versionsfeld und Ausschluss aus P5/PowerManager-Diagrammen/PM20 maschinell geprüft; historische Timeline erhalten; Git-Diff ohne Formatfehler. Details in [Abschnitt 8 des Prüfplans](docs/TEST_PLAN.md#8-projektgrenze-zur-möglichen-infobox-variante).
- **Installation und offen:** Keine Verbindung, Übertragung, Installation oder Rückkehr durchgeführt; tatsächlicher Pi-Installationsstand unbekannt. M0 und sämtliche offenen App-/Geräteabnahmen bleiben offen. InfoBox ist keine offene JellyBox-Aufgabe.

## 19.12.2026 · 23:05 CET (UTC+01:00) · Version 0.0.1 · Arbeitsanweisung, Roadmap und Versionsquelle

- **Änderung und Grund:** AGENTS.md als Codex-Arbeitsanweisung und ROADMAP.md als verbindliche Planung für M0–M5/P0–P5 angelegt. Meilensteintabellen aus der README zentralisiert, Verweise und bestehende Arbeitsaufträge angepasst.
- **Versionen:** version.md ist ab diesem Dokumentationsstand die einzige redaktionelle Versionsquelle. Sie ersetzt die frühere Planung einer zentralen Cargo-Version. Fortschreibung, historische Protokolle und die spätere Ableitung für Cargo, App, Pakete und Images sind verbindlich beschrieben. Die Nummer bezeichnet einen Dokumentationsstand, keinen Software-Release.
- **Quellstand:** Änderungen im Arbeitsbaum auf Basis von `e08820f`; noch kein Commit dieses Änderungspakets.
- **Prüfungen:** 11 Markdown-Dateien ohne Lint-Befund, 150 lokale Verweise samt Ankern, 7 Diagramme, 3 TOML-Beispiele und 1 Timer-JSON erfolgreich geprüft. Eindeutiges Versionsfeld, Verweise aller übrigen Dokumente und unveränderte historische Timeline maschinell bestätigt; Git-Diff ohne Formatfehler. Ergebnisse und offene App-Prüfungen in [Abschnitt 7 des Prüfplans](docs/TEST_PLAN.md#7-arbeitsanweisung-roadmap-und-zentrale-projektversion).
- **Installation:** Keine Verbindung, Übertragung oder Installation durchgeführt. Tatsächlicher Pi-Installationsstand weiterhin unbekannt; Rückkehrversuch nicht durchgeführt.
- **Offen:** M0 samt Versionswerkzeug, Cargo-/App-Anbindung und DEV09; Pi-Einrichtung und übrige Geräte-/Nutzerabnahmen. Die spätere Versionsanzeige in der Diagnose-/Infoansicht wird zusätzlich am Gerät geprüft.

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
