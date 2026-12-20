# JellyBox · Roadmap

Aktuelle Projektversion und Versionsregeln: [version.md](version.md). Arbeitsweise: [AGENTS.md](AGENTS.md). Nachweise und Historie: [Prüfplan](docs/TEST_PLAN.md) und [Timeline.md](Timeline.md).

Stand: 20.12.2026. Das Repository enthält Projektplanung, Grafiken und erste Image-Buildwerkzeuge. Lokale Startfolge, LAN-Adresse/Standardroute sowie Gerätediagnose und Buildmarker 0.0.9 sind belegt. Das aktuelle Konsolenbild ist vom Nutzer bei verbleibendem vertikalem Beschnitt akzeptiert; der öffentliche Host-Fingerprint ist gelesen. SSH-Dienststatus/Port, Authentisierung und bestätigte Arbeitsziele sind vor erster Verbindung und M0 noch zu klären. DNS/Internet, aktive Auflösung, vollständige Imager-Verifikation und GitHub-Ausführung bleiben offen. Die folgenden Statusangaben beschreiben nachgewiesene Arbeit; Termine und spätere Versionsnummern sind noch nicht zugesagt.

**Projektumfang:** MakerLab-InfoBox ist nur eine mögliche zukünftige Variante außerhalb dieses Projekts. Sie wird in JellyBox weder umgesetzt noch integriert und gehört zu keinem M- oder P-Meilenstein. Ihre möglichen Anforderungen dürfen bei sinnvollen Modulgrenzen mitbedacht werden; daraus entstehen keine zusätzlichen Implementierungen, Abhängigkeiten oder Abnahmekriterien.

## Status und Reihenfolge

- **Dokumentiert:** Konzept vorhanden und dokumentarisch geprüft; noch kein Funktionsnachweis.
- **Offen:** Umsetzung oder zugehörige Prüfung fehlt.
- **Abgenommen:** Abschlusskriterien mit Ergebnissen belegt; Geräte-/Nutzerabnahmen ausdrücklich erfasst.

Zuerst Entwicklungszugang und M0, anschließend M1 bis M5. P1 kann nach M0 parallel zur weiteren Client-Entwicklung bearbeitet werden; P2 benötigt M1/P1 und ein geeignetes CEC-Gerät. P3 folgt erst nach M3/M4 und P2. Die optionalen PowerManager-Erweiterungen blockieren den normalen Always-On-Client nicht.

## Projektgrundlagen

| Schritt | Ergebnis | Status und Abschluss |
| --- | --- | --- |
| Dokumentationsbasis | Codex-Arbeitsanweisung, zentrale Roadmap, Versionsquelle, Fachkonzepte und Prüfplan | Dokumentiert und gemäß DOC01–DOC05 geprüft; Funktions- und Geräteabnahmen offen |
| Anleitung für die MicroSD | Eigenständige Anfängeranleitung mit Original-Screenshots | Fünf Originalbilder visuell geprüft und in Modellwahl, Image-/Dateiauswahl, Schreiben und Fertigmeldung eingebunden; zusätzliche Aufnahmen optional |
| Pi-Arbeitsplatz | Gezeigte Diagnose: Pi 4 Model B Rev. 1.5, 1,8 GiB OS-sichtbares RAM, ARM64 und Buildmarker 0.0.9; Konsolenbild akzeptiert, Host-Fingerprint gelesen | Netzwerkvergleich des Fingerprints, SSH-Status/Port und Zugang, DNS/Internet, Rechte und bestätigte Arbeitsziele weiterhin offen; DEV01/DEV02 prüfen |
| Versionsbasis | Aktuellen Stand aus `version.md` in Dokumenten verwenden; Cargo/App später daraus ableiten | Dokumentationsbezug vorhanden; Versionswerkzeug und App-Abnahme in M0 offen |
| Frühe Image-Versuche | Im Branch `feature/raspi-image` Grundsystem-Testimage und Branch-Testworkflow entwickeln; Main-Release-Automatik anschließend ergänzen | Erster Boot bis zur Benutzereinrichtung belegt; Full-HD-Vorgabe sowie lokale Aufbewahrung von vier Images mit Quellarchiven für neue Builds implementiert und lokal getestet. Lesbarkeit am TV, neuer Image-Gerätetest, GitHub-Lauf und vollständige DEV10/REL01–REL08 offen. Merge erst nach dokumentiertem Testbetrieb; M5 bleibt separat |

## JellyBox-Client

| Phase | Ergebnis und Voraussetzung | Abschlusskriterien | Status |
| --- | --- | --- | --- |
| M0 · Entwicklungsbasis | Nach Pi-Einrichtung: ein Rust-Paket, portable Navigation, Textdemo mit fiktiven Daten; Versionswerkzeug aus `version.md` und Timeline-Pflege | DEV01–DEV03/DEV09 bestanden; Formatprüfung, Clippy, Tests und Demo auf dem Pi; `--version`/Startprotokoll stimmen mit der Versionsquelle überein. DEV04–DEV06 spätestens vor erstem Dienstupdate | Offen; Zielversion `0.1.0` |
| M1 · Hardware | Nach M0: lokales Video, Ton, CEC und minimales Menü am Arbeitsplatz-Pi | H1–H3 dokumentiert, Grafik-/Playerentscheidung getroffen; DEV04–DEV08 geprüft. Nicht unterstützte CEC-/Tonfälle bleiben ohne Freigabe; DEV10 im frühen Image-Branch nachweisen | Offen |
| M2 · Serverzugang | Nach M1: Discovery, manuelle URL, Anmeldung und Sitzung | Kein/ein/mehrere Server, Abbruch, abgelaufene Anmeldung, widerrufene Sitzung und Adressänderung geprüft | Offen |
| M3 · Streaming | Nach M2: echten Titel auswählen, abspielen und fortsetzen | H4/H5 bestanden, H7 je Profil ausgewertet; Positionssicherung und Serverfehler geprüft | Offen |
| M4 · Bedienung | Nach M3: Einrichtungsassistent, Filme, Serien, Fehlerbehandlung und Diagnose-/Infoansicht | H6 bestanden; vollständiger Ablauf per Fernbedienung, 1080p/720p-Fokusführung und zentrale Versionsanzeige am Gerät abgenommen | Offen |
| M5 · Verteilung | Nach M4: reproduzierbares SD-Image und Installationsanleitung; frühe Image-Arbeit weiterführen | Frische Karte ohne Entwicklungsrechner eingerichtet; Versions-/Buildnachweis, gerätespezifischer Zugang und Rückkehr-/Wiederherstellungsweg geprüft; automatischer Main-Release-Ablauf nachgewiesen | Offen |

H1–H7 sind in der [README](README.md#hardwaretests) definiert, DEV01–DEV10 im [Prüfplan](docs/TEST_PLAN.md#6-entwicklungszugang-updates-und-versionierung). Der konkrete M0-Auftrag steht in der [README](README.md#erster-arbeitsauftrag-für-codex); der [Designguide](DESIGNGUIDE.md) regelt die spätere grafische Umsetzung.

## PowerManager

| Phase | Ergebnis und Voraussetzung | Abschlusskriterien | Status |
| --- | --- | --- | --- |
| P0 · Konzept | Modi, Schnittstellen, Zeitregeln, CEC-/Tasmota-Verträge und Prüfplan | Dokumentationsprüfung protokolliert; Geräte- und Nutzerabnahmen separat | Dokumentiert |
| P1 · Simulierter Kern | Nach M0: PowerManager, ScheduleManager, simulierte Uhr und Adapter auf dem Pi | PM01–PM05, PM10, PM16/PM17 im simulierten Kern bestanden | Offen |
| P2 · CEC und TV Standby | Nach M1/P1: TV ein, HDMI-Auswahl, Standby und gemeinsamer CEC-Eingabepfad | PM06–PM08 und CEC01–CEC07 am Referenzgerät bestanden | Offen |
| P3 · JellyBox-Bedienung | Nach M3/M4 und P2: Einstellungen, Warnung, Verlängerung und Jellyfin-Abgleich | PM09–PM12/PM18 und Fernbedienungsabnahme bestanden | Offen |
| P4 · Optionaler Full Shutdown | Nach P3: externer Supervisor, bestätigter Halt, HTTP/MQTT und unabhängiger Wiederanlauf | PM13–PM17/PM20 und TA02–TA07/TA09 bestanden; bis dahin Modus gesperrt | Offen |
| P5 · Optionale Erweiterungen | Nach P4: Energiehistorie und später definierte TasmotaFleet-Anbindung für JellyBox | PM19, TA01/TA08 und jeweils betroffene JellyBox-Integrationsprüfungen bestanden | Offen |

Fachliche Details und Test-IDs stehen in [PowerManager](docs/POWER_MANAGER.md), [HDMI-CEC](docs/HDMI_CEC.md) und [Tasmota](docs/TASMOTA_INTEGRATION.md). Always On bleibt Standard; ein Monitorbild oder ein erfolgreicher Dienststart ersetzt weder CEC- noch Shutdown-Abnahme.

## Nächste Schritte und spätere Vorhaben

Die Image-Experimente laufen zunächst im eigenen Branch `feature/raspi-image`. Ein erstes lokales Artefakt und die Einrichtungsschritte stehen in [IMAGE_BUILD.md](docs/IMAGE_BUILD.md); GitHub-Lauf und Geräteabnahme bleiben offen. Nach erfolgreichem Testbetrieb erfolgt die Übernahme per Merge nach `main`. Automatische Releases sind danach für release-relevante Main-Pushes nach erfolgreichen Builds/Prüfungen vorgesehen; reine Dokumentationsänderungen bleiben ohne Release, Tag und Image-Build. Gemischte Pushes mit Code-/Build-/Image-Änderungen werden veröffentlicht. Einzelheiten und Nachweise stehen in der [Entwicklungsanleitung](docs/DEVELOPMENT.md#7-branches-und-automatische-releases) und im [Prüfplan](docs/TEST_PLAN.md#9-image-branch-und-automatische-main-releases). Branch-Testworkflow lokal vorhanden; Main-Release-Workflow noch nicht implementiert.

1. Akzeptiertes Konsolenbild beibehalten; SSH-Dienststatus und konfigurierten Port am Pi lesen, DNS/Internet separat prüfen. Der öffentliche Host-Fingerprint ist lokal aus dem Foto erfasst und vor Anmeldung mit dem Server-Schlüssel zu vergleichen. Installierter Buildmarker 0.0.9 belegt, aktive Auflösung noch nicht gemessen. Vor erneutem Kartenschreiben weiterhin konkretes Image, Ziel und gesonderte Freigabe klären.
2. Zugang, Host-Fingerprint, Projekt-/Installationspfade und notwendige Rechte bestätigen und lokal außerhalb von Git speichern.
3. DEV01/DEV02 prüfen; danach mit der angeforderten Fortsetzung M0 beginnen. Ohne bestätigten Entwicklungszugang und native Pi-Prüfungen noch keine M0-Abnahme behaupten.
4. Mit M0 Versionswerkzeug, Cargo-Anbindung, Versionsabfrage und Startprotokoll nach [version.md](version.md) umsetzen und DEV09 belegen.

Suche, Favoriten, Benutzerwechsel, automatische nächste Episode, Smartphone-Steuerung, eigene Fernbedienung, Gehäuse und Netzwerkupdates bleiben spätere Erweiterungen. LXC-/Windows-Laufzeittests sind verschoben. Der nun vorgesehene frühe Image-Test DEV10 ersetzt M5 nicht. MakerLab-InfoBox ist keine spätere JellyBox-Erweiterung; eine mögliche Umsetzung müsste außerhalb dieses Projekts eigens geplant werden.

Nach jedem abgeschlossenen Arbeitspaket Status anhand tatsächlicher Ergebnisse aktualisieren und die zugehörige Version in der Timeline erfassen. Aktuelle Versionsnummern werden ausschließlich in `version.md` gepflegt.
