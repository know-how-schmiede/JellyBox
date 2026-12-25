# JellyBox · Prüfplan und Abschlussprotokoll

Aktuelle Projektversion: [version.md](../version.md) · Arbeitsweise: [AGENTS.md](../AGENTS.md) · Meilensteine: [ROADMAP.md](../ROADMAP.md)

**Stand: 20.12.2026.** Dieser Prüfplan unterscheidet Grundsystem, M0-Textdemo, Buildwerkzeuge und spätere Hardwareabnahmen. Entwicklungszugang einschließlich SSH nach Neustart sowie native M0-Prüfungen sind nachgewiesen; siehe Abschnitt 23. M0 ist als Terminaldemo abgenommen. M1–M5 und P1–P5 bleiben offen. Frühere Abschnitte behalten ihre damaligen Prüfstände.

## 1. Umfang des ursprünglichen Auftrags

Der damalige Auftrag erweiterte ausschließlich die deutsche Projektplanung um einen modularen PowerManager; Programmcode und Push waren ausgeschlossen. Bestehende Grafiken und Projektentscheidungen bleiben erhalten. Dieser frühere Auftrag führte die Roadmap noch in der README. Seit der Fortschreibung in Abschnitt 7 stehen die verbindliche Roadmap in [ROADMAP.md](../ROADMAP.md), die Arbeitsanweisung in [AGENTS.md](../AGENTS.md) und die zentrale Projektversion in [version.md](../version.md). Die übergebenen Fusion-Vorgaben betreffen dieses Projekt ohne Fusion-Add-in nicht.

| Anforderung | Nachweis |
| --- | --- |
| JellyBox identifizieren, Always On als Standard | [README](PROJECT_STATUS.md#powermanager), [Betriebsmodi](POWER_MANAGER.md#1-funktionsumfang-und-betriebsmodi) |
| Drei Modi und modularer, simulierbarer Kern | [Architektur und Verträge](POWER_MANAGER.md#2-architektur-und-schnittstellen) |
| TV-Wake, HDMI-Quelle, Standby und Fernbedienung | [HDMI-CEC](HDMI_CEC.md) |
| HTTP/MQTT, Timer, Messung und spätere TasmotaFleet-Anbindung | [Tasmota-Integration](TASMOTA_INTEGRATION.md) |
| Sicherer Shutdown und externer Wiederanlauf | [Ausschaltablauf](POWER_MANAGER.md#5-ausschalten-und-sicherer-shutdown), [externe Freigabe](TASMOTA_INTEGRATION.md#3-externe-abschaltfreigabe) |
| Woche, Ausnahmen, Verlängerung, Wartung und Europe/Berlin | [Zeitregeln mit TOML-Beispielen](POWER_MANAGER.md#3-zeitsteuerung-und-lokale-konfiguration) |
| Position sichern, Jellyfin-Abgleich und Warnung | [Fortschrittssicherung](POWER_MANAGER.md#wiedergabeposition-und-serverausfall), [UI-Planung](../DESIGNGUIDE.md#10-powermanager--geplante-einstellungen-und-statusanzeigen) |
| InfoBox nur als möglicher Variantenentwurf, keine Umsetzung oder Integration in JellyBox | [Projektgrenze und Variantenideen](POWER_MANAGER.md#7-makerlab-infobox-als-möglicher-variantenentwurf); ursprüngliche Profilplanung durch Klarstellung in Abschnitt 8 ersetzt |
| Fehler, Hardware, offene Annahmen und Abnahmekriterien | [PowerManager](POWER_MANAGER.md#6-fehlerfälle-protokollierung-und-hardware), CEC01–CEC07, TA01–TA09, PM01–PM20 |
| Meilensteine und Reihenfolge | [P0–P5 in der Roadmap](../ROADMAP.md#powermanager); Ergänzungen zur Entwicklungsumgebung in Abschnitt 6 |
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

Empfohlene Reihenfolge: M0 → simulierter PowerManager → CEC-Hardwareprüfung → lokale Einstellungen und Jellyfin-Fortschritt → extern nachgewiesener Full Shutdown → Energiehistorie/Fleet. Die bestehenden M-Meilensteine behalten ihre Voraussetzungen; P3 benötigt M3/M4. InfoBox ist in keiner Phase enthalten: keine Umsetzung, Integration oder Abnahme in JellyBox. Eine mögliche spätere Variante müsste außerhalb dieses Projekts eigens geplant werden.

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
| DEV09 | Versions-/Timeline-Automatik einschließlich Fehler und Wiederholung | Eine zentrale Projektversion aus version.md; Cargo/Lockdatei daraus synchronisiert und vor Builds auf Abweichung geprüft; Versionsabfrage/Startprotokoll/Artefakte konsistent; abgeschlossene Änderung erhöht Version und ergänzt Timeline; unveränderte Wiederholung erhöht nicht erneut; fehlgeschlagene Übertragung gilt nicht als installiert |
| DEV10 | Früher Image-Test auf separater Testkarte; vor Übernahme des Image-Branches erforderlich | Boot am Pi, gerätespezifisch eingerichteter SSH-Zugang, richtige Version und kein eingebautes gemeinsames Zugangspasswort/privater Schlüssel; ursprüngliche Testinstallation erhalten |

Dokumentationsprüfung dieser Fortschreibung bestanden: 8 Markdown-Dateien ohne Lint-Befund mit den in Abschnitt 2 erläuterten Stilausnahmen, 75 lokale Verweise einschließlich Überschriftenankern aufgelöst, 7 Mermaid-Diagramme syntaktisch validiert, 3 TOML-Beispiele und 1 Timer-JSON erfolgreich geparst. DEV01–DEV10 sind vollständig als offene Prüffälle erfasst. `git diff --check` ohne Befund; ausschließlich Dokumentation geändert. Die Durchführung von DEV01–DEV10 und die automatische Versionierungsfunktion sind nicht Bestandteil dieser reinen Dokumentationsänderung.

## 7. Arbeitsanweisung, Roadmap und zentrale Projektversion

Prüfstand: Projektversion `0.0.1`, 19.12.2026; Arbeitsbaum auf Basis von `e08820f`. Dieser Folgeauftrag erstellt [AGENTS.md](../AGENTS.md), [ROADMAP.md](../ROADMAP.md) und [version.md](../version.md) und passt die bestehenden Dokumente an. Die frühere Planung einer zentralen Cargo-Version wird durch `version.md` als einzige redaktionelle Quelle ersetzt. Die Ergebnisse der früheren Abschnitte bleiben historische Prüfstände.

| ID | Prüfung | Ergebnis |
| --- | --- | --- |
| DOC01 | Arbeitsanweisung mit Projektgrenzen, Ablauf, Versionierung, Prüfungen und Gerätezugriff | AGENTS.md angelegt; bestehende Pi-, UI- und PowerManager-Entscheidungen berücksichtigt |
| DOC02 | Roadmap mit M0–M5, P0–P5, Abhängigkeiten und nachweisbaren Abschlusskriterien | ROADMAP.md angelegt; README verweist auf die zentrale Planung; keine offene Implementierung als fertig markiert |
| DOC03 | Eindeutige Versionsquelle und Referenz in allen lebenden Dokumenten | version.md angelegt; übrige Dokumente referenzieren sie; Timeline protokolliert die konkrete Ereignisversion und erhält ihre Historie |
| DOC04 | Markdown, lokale Links/Anker und Git-Diff | Bestanden: 11 Markdown-Dateien ohne Lint-Befund mit den Stilausnahmen aus Abschnitt 2; 150 lokale Verweise samt Ankern aufgelöst; 7 Mermaid-Diagramme, 3 TOML-Beispiele und 1 Timer-JSON validiert; eindeutiges Versionsfeld, Versionsverweise aller 10 übrigen Dokumente und unveränderte historische Timeline maschinell geprüft; Git-Diff ohne Formatfehler |
| DOC05 | Versionsvertrag für spätere App und Build | Synchronisierung nach Cargo/Lockdatei, Build-Abbruch bei Abweichung, eingebettete gemeinsame App-Konstante und Anzeige definiert; Implementierung und DEV09 offen |

Noch kein Versionswerkzeug, Cargo-Projekt oder App-Code vorhanden. Deshalb keine ausführbare Versionssynchronisierung, kein App-Test und keine Geräteabnahme in diesem Auftrag. DEV01–DEV10 bleiben offen; insbesondere DEV09 muss mit gültiger/ungültiger Quelle, absichtlicher Cargo-Abweichung, unveränderter Wiederholung und Fehler ohne Teiländerung nachgewiesen werden. Für die spätere UI-Version ist zusätzlich die Geräteabnahme aus dem [Designguide](../DESIGNGUIDE.md#8-visuelle-abnahme) erforderlich.

Vorhandene temporäre Prüfwerkzeuge aus Abschnitt 2 wiederverwendet; keine neuen Projektabhängigkeiten. Die erneute Beispiel-/Diagrammprüfung und die bestehenden 46 Testfall-Definitionen samt vier Zeitzonen-Prüfpunkten waren ohne Befund. Dies validiert weiterhin Dokumentation und Testdaten, keine Anwendung oder Gerätefunktion.

Es gab keine Verbindung, Übertragung, Installation, Rückkehr oder Veröffentlichung. Der tatsächliche Pi-Installationsstand bleibt unbekannt.

## 8. Projektgrenze zur möglichen InfoBox-Variante

Prüfstand: Projektversion `0.0.2`, 19.12.2026; Arbeitsbaum auf Basis von `e08820f`, einschließlich des vorausgehenden Dokumentationspakets. Diese Nutzerklarstellung ersetzt frühere Aussagen über ein in JellyBox umzusetzendes separates InfoBox-Profil. MakerLab-InfoBox ist ausschließlich ein möglicher zukünftiger Variantenentwurf außerhalb dieses Projekts. Keine InfoBox-Umsetzung, Integration oder Abnahme gehört zu M0–M5 oder P0–P5.

| ID | Prüfung | Ergebnis |
| --- | --- | --- |
| SCOPE01 | Codex-Anweisung gilt für sämtliche JellyBox-Meilensteine | Umsetzung/Integration von InfoBox-Profilen, Playlist-Controllern, Serveranbindungen, Verwaltungsoberflächen, Paketen, Images und variantenspezifischen Tests ausgeschlossen |
| SCOPE02 | Architekturhinweise ohne vorsorgliche Implementierung | Sinnvolle Modulgrenzen und neutrale Player-Ereignisse zulässig; keine zusätzlichen Variantenadapter, Abhängigkeiten oder Konfigurationsschalter ausschließlich für InfoBox |
| SCOPE03 | Roadmap, App-Abläufe und Abnahmekriterien auf JellyBox begrenzt | InfoBox aus P5, Startdiagramm, Wiedergabeanschluss und PM20 entfernt; verbleibende InfoBox-Ideen als unverbindlicher Ausblick ohne JellyBox-Abnahme gekennzeichnet |
| SCOPE04 | Markdown, lokale Links/Anker, geändertes Diagramm und Git-Diff | Bestanden: 11 Markdown-Dateien ohne Lint-Befund mit den bisherigen Stilausnahmen; 151 lokale Verweise samt Ankern aufgelöst; 7 Mermaid-Diagramme, 3 TOML-Beispiele und 1 Timer-JSON validiert; eindeutige Version 0.0.2, InfoBox-Ausschluss in P5/PowerManager-Diagrammen/PM20 und globale Codex-Projektgrenze maschinell geprüft; historische Timeline erhalten; Git-Diff ohne Formatfehler |

Bestehende IDs und historische Prüfergebnisse bleiben erhalten. Die InfoBox-Ideen sind keine offenen JellyBox-Prüffälle und erzeugen keine zusätzliche Testumgebung. Die bisherigen App- und Geräteprüfungen bleiben offen; kein Programmcode und keine Installation geändert.

## 9. Image-Branch und automatische Main-Releases

Prüfstand: Projektversion `0.0.3`, 19.12.2026. Aktueller lokaler Branch: `feature/raspi-image`, auf Basis von `e08820f`. Vorhandene Dokumentationsänderungen erhalten und noch nicht committiert. `main` und `origin/main` nicht verändert; kein Push oder Release. Der [Branch-/Release-Ablauf](DEVELOPMENT.md#7-branches-und-automatische-releases) ist als Nutzerentscheidung dokumentiert, noch nicht implementiert.

Fortschreibung mit Projektversion `0.0.4`: Reine Dokumentationsänderungen sind vom Release-Ablauf ausgenommen. Die folgenden weiterhin offenen Prüffälle berücksichtigen die neue Nutzerentscheidung; die Dokumentationsprüfung des ursprünglichen Abschnitts bleibt als historischer Prüfstand erhalten.

### Dokumentations- und Git-Prüfung

Branch lokal angelegt und Wechsel erfolgreich. `main`, `origin/main` und der Branch-Start zeigen lokal weiterhin auf `e08820f`; kein bestehender Commit verändert. Dokumentationsprüfung bestanden: 11 Markdown-Dateien ohne Lint-Befund mit den bisherigen Stilausnahmen, 160 lokale Verweise samt Ankern aufgelöst, 7 Mermaid-Diagramme, 3 TOML-Beispiele und 1 Timer-JSON validiert; Git-Diff ohne Formatfehler. Es gibt weiterhin weder Image-Rezept, GitHub-Workflow noch gebautes Testimage; deshalb keine CI-/Release- oder Pi-Abnahme in diesem Arbeitspaket.

### Geplante Abnahme der Image- und Release-Automatik

**Alle REL-Prüfungen sind offen.** Sie werden bei Implementierung im Image-Branch durchgeführt und dürfen nicht aus der Dokumentationsprüfung abgeleitet werden.

| ID | Versuch | Erfolgskriterium |
| --- | --- | --- |
| REL01 | Image-Build im Entwicklungsbranch | Version und auslösender Commit nachvollziehbar; herunterladbares Testartefakt samt Prüfsumme; kein reguläres Release und keine Main-Änderung |
| REL02 | Testimage auf separatem Medium am Referenz-Pi | DEV10, Boot, gerätespezifische Zugangseinrichtung, Netzwerk und SSH nach Neustart bestanden; Ressourcen/enthaltene Funktionen und Nutzerbeobachtungen erfasst; Grundsystem ohne App ausdrücklich gekennzeichnet |
| REL03 | Übernahme des geprüften Branches | Tatsächlicher Testbetrieb dokumentiert; Pull Request/Merge übernimmt geprüften Quellstand und Workflow; keine Ersetzung von main per Reset/Force-Push; offene App-/M5-Abnahmen bleiben erkennbar |
| REL04 | Main-Push durch Merge, reine Dokumentation und gemischte Änderungen | Code-/Build-/Image-Änderung löst nach erfolgreichen Prüfungen ein Release aus; reine Dokumentation einschließlich Version/Timeline erzeugt weder Image-Build noch Tag oder Release; gemischte Pushes veröffentlichen genau ein Release für den auslösenden Endcommit; alle Commits des Pushes berücksichtigt |
| REL05 | Neue Version und Release-Inhalt | version.md, abgeleitete Cargo-/App-Version soweit vorhanden, Tag `v<Projektversion>`, Commit, Image, Prüfsummen und Buildnachweis stimmen überein; keine gerätespezifischen Geheimnisse im Image; kein InfoBox-Inhalt |
| REL06 | Build-/Prüffehler, fehlendes Image, ungültige Version oder belegter Tag | Kein Release veröffentlicht; aktive Installation und bestehende Tags/Assets unverändert; konkreter Fehler statt Erfolgsmeldung |
| REL07 | Wiederholung, mehrere Main-Pushes und vertauschte Fertigstellung | Keine Doppel-Releases oder CI-Versions-Commits; jeder erfolgreiche release-relevante Main-Stand bleibt zugeordnet; Dokumentations-Pushes bleiben ohne Veröffentlichung; älterer Build verdrängt keinen neueren Stand; keine pauschale Abbruchregel unterschlägt release-relevante Zwischenstände |
| REL08 | Änderungsklassifikation mit neuen, gelöschten oder umbenannten Dateien | Markdown im Projektstamm/unter docs und reine PNG-/JPG-/JPEG-/WebP-Anleitungsbilder unter docs/screenshots bleiben ohne Release; Quelltext, Laufzeitressourcen, Werkzeuge und Workflows werden nicht ausgeschlossen; unbekannte Pfade bleiben release-relevant; Umbenennung von/zu Laufzeitdateien erkannt; fehlender Push-Vergleich führt zum Fehler, nicht zum stillen Überspringen |

Noch kein Workflow auf GitHub aktiviert und kein Branch veröffentlicht. Eine automatische Release-Erstellung wird erst nach Umsetzung und den zugehörigen Nachweisen als funktionsfähig markiert.

## 10. Dokumentationsänderungen ohne Release

Prüfstand: Projektversion `0.0.4`, 19.12.2026; Arbeitsbaum im Branch `feature/raspi-image` auf Basis von `e08820f`. Nutzerkorrektur: Reine Dokumentationsänderungen auf main erzeugen weder Release noch Tag und benötigen keinen Image-Build. Versionsfortschreibung und Timeline bleiben davon getrennt. Damit ersetzt diese Entscheidung die ursprüngliche Regel aus Abschnitt 9; dessen geplante REL-Prüfungen sind entsprechend angepasst und um REL08 ergänzt.

AGENTS.md, README, Roadmap, version.md und Entwicklungsanleitung auf diese Grenze abgestimmt. Gemischte Code-/Build-/Image- und Dokumentationsänderungen bleiben release-relevant. Die geplante Klassifikation darf keine Laufzeitressourcen, Werkzeuge oder Workflows als Dokumentation ausschließen und muss den gesamten Push bewerten.

Dokumentationsprüfung bestanden: 11 Markdown-Dateien ohne Lint-Befund mit den bisherigen Stilausnahmen, 161 lokale Verweise samt Ankern aufgelöst, 7 Diagramme sowie 3 TOML-Beispiele und 1 Timer-JSON validiert; Git-Diff ohne Formatfehler. Alte Aussagen zu Releases bei Dokumentations-Pushes verbleiben ausschließlich als ausdrücklich ersetzter historischer Timeline-Stand. Die ausführbare Klassifikation und die Wirkung auf GitHub sind nicht getestet, weil noch kein Workflow vorhanden ist; REL01–REL08 bleiben offen. Kein Image, Release, Tag, Push oder Installationsversuch erstellt.

## 11. Erster Grundsystem-Image-Build

Prüfstand: Projektversion `0.0.5`, 19.12.2026, Branch `feature/raspi-image`, Git-Basis `805c9a8`. Erster lokaler Build aus nicht committierten Quellen; das eingefrorene Quellmanifest des Artefakts ist in [IMAGE_BUILD.md](IMAGE_BUILD.md) beschrieben. Die anschließende Ergebnisdokumentation verändert das bereits gebaute Artefakt nicht.

Nutzerbestätigt: Pi am Arbeitsplatz, als Pi 4 mit Angabe „2018“ bezeichnet; 32-GB-MicroSD, LAN, HDMI-Monitor und USB-Tastatur. Tatsächliches Modell/Revision und RAM bleiben bis zum Boot offen. Die 2-GB-Referenz ist keine Hardwaremessung.

| Prüfung | Tatsächliches Ergebnis |
| --- | --- |
| Werkzeugtests unter Ubuntu-WSL | 6 unittest-Fälle bestanden, einschließlich temporärem echtem FAT-Image, falschen Versionsfeldern, ungültigen Partitionen/Prüfsummen, verweigerter vorhandener/unerlaubter Ausgabe und Git-Vergleich über mehrere Commits samt Umbenennung |
| Feste offizielle Basis | Download- und Rohimagegröße sowie beide SHA256 erfolgreich gegen image/base-image.json geprüft; Cloud-init-Bootlayout vorhanden |
| Reales Grundsystem-Testimage | Gebaut: 731.286.632 Byte komprimiert, 3.120.562.176 Byte entpackt; eingebetteter Buildmarker und Diagnose-Skript zurückgelesen und verglichen; keine JellyBox-App und kein InfoBox-Inhalt |
| Artefaktkontrolle | SHA256SUMS unabhängig mit sha256sum geprüft: Image, build-info.json und source-manifest.json jeweils OK. Komprimiertes Image anschließend vollständig lesend dekomprimiert: Rohgröße und SHA256 exakt gleich Buildnachweis; Werkzeug-/Workflow-/Image-Dateien passen weiterhin zum eingefrorenen Quellmanifest |
| Windows-Imager-Manifest | Am echten Artefakt erstellt; Windows-Datei-URI und cloudinit-rpi mit synthetischer Datei funktional geprüft; falsche Prüfsumme abgelehnt; Skriptsyntax gültig |
| Branch-Testworkflow | YAML gelesen/geprüft, feste offizielle Action-Commits, nur contents:read; Branch-/PR-/manueller Build, kein Release-Schritt. Kein tatsächlicher GitHub-Lauf |
| Diagnose-Skript | Shell-Syntax geprüft; noch nicht auf dem Pi ausgeführt |
| Dokumentation | 12 Markdown-Dateien ohne Lint-Befund mit den bisherigen Stilausnahmen; 177 lokale Verweise samt Ankern aufgelöst; 7 Diagramme, 3 TOML-Beispiele und 1 Timer-JSON validiert; Git-Diff ohne Formatfehler |

REL01 ist lokal teilweise nachgewiesen (Build/Artefakte); Branch-Upload bleibt offen. REL08 ist mit lokalen Vergleichs-/Klassifikationstests teilweise nachgewiesen, noch kein GitHub-Nachweis. Main-Release-Automatik sowie vollständige REL01–REL08 bleiben offen. DEV01–DEV10, insbesondere SSH, Neustart und Geräteboot, sind nicht bestanden. Kein Datenträger beschrieben, kein Pi-Login, kein Merge/Push/Release ausgeführt. Die SD-Karte darf erst nach konkreter Zielbestätigung und Löschfreigabe beschrieben werden.

Nach Nutzerbestätigung „Karte angeschlossen“ Windows-Datenträger/Partitionen nur gelesen. Eine vorhandene LibreELEC-Installation wurde erkannt. Konkrete Laufwerkskennungen bleiben gerätespezifisch und werden vor einem Schreibvorgang erneut geprüft; keine Löschfreigabe erteilt, Karte unverändert. Raspberry Pi Imager ist am Arbeitsplatz installiert; seine Eignung und die tatsächliche Einrichtung werden vor dem Schreiben geprüft.

## 12. Anleitung für das Schreiben der MicroSD

Prüfstand: Dokumentationsversion `0.0.6`, 20.12.2026, Branch `feature/raspi-image`, Arbeitsbaum auf Basis von `805c9a8`. Die [Anfängeranleitung](SD_KARTE_SCHREIBEN.md) erläutert Image/Manifest, Modellwahl, sichere Kartenidentifikation, Anpassung, Zusammenfassung, Löschbestätigung, Schreiben, vollständige Verifikation, sicheres Entfernen und typische Fehler. Bedienfolge mit offizieller Imager-Dokumentation abgeglichen; deutsche Oberfläche 2.0.3 aus Nutzer-Screenshot berücksichtigt.

| Prüfung | Ergebnis |
| --- | --- |
| Anfänger verständlich durch den vollständigen Ablauf führen | Eigenständige Textanleitung vorhanden; Fachbegriffe Image, Manifest und Verifikation erklärt, keine Buildkenntnisse vorausgesetzt |
| Original-Screenshots sinnvoll zuordnen | Bildplätze und Bildliste vorbereitet; 9-%-Screenshot Schritt 8 zugeordnet. Noch keine Original-Bilddatei im Repository, bebilderte Fassung offen; keine kaputten Bildverweise |
| Versions-/Installationsnachweise trennen | Dokumentation 0.0.6, unverändertes Image 0.0.5. Nutzerfreigabe erteilt und manuelles Schreiben begonnen; Erfolg von Verifikation/Boot nicht behauptet |
| Markdown und Verweise | Bestanden: alle 14 Markdown-Dateien einschließlich Bildliste ohne Lint-Befund mit den bisherigen Stilausnahmen; 189 lokale Verweise samt Ankern aufgelöst; 7 Diagramme, 3 TOML-Beispiele und 1 Timer-JSON weiterhin gültig; Git-Diff ohne Formatfehler |

Der frühere Installationsstand aus Abschnitt 11 ist historisch: Die Löschfreigabe wurde anschließend erteilt. Die Automatisierung wurde auf Nutzerwunsch gestoppt; der Nutzer zeigte danach den laufenden manuellen Schreibvorgang bei 9 %. Kein erfolgreicher Abschluss nachgewiesen. Dokumentationsarbeit schreibt die Karte nicht erneut und verändert das Image nicht.

Kein neuer Image-Build oder Release. Der ausführbare Änderungsfilter bleibt unverändert; eine eng begrenzte Ausnahme für spätere reine Anleitungsbilder ist vor deren Einbindung noch zu implementieren/testen. Keine zusätzliche Geräteprüfung durchgeführt. Fertigmeldung, Verifikation, Boot, Modell/RAM und SSH bleiben offen.

## 13. Weitere Nutzer-Screenshots und Dokumentationsbilder im Buildfilter

Prüfstand: Projektversion `0.0.7`, 20.12.2026, Branch `feature/raspi-image`, Arbeitsbaum auf Basis von `805c9a8`. Fünf Nutzerbilder zeigen Schreiben bei 9 %, Imager-Abschluss/automatischen Auswurf, Raspberry-Pi-4-Modellwahl, „Eigenes Image“ und Dateiauswahl des unveränderten Images 0.0.5. Der Nutzer hat die Originaldateien unter docs/screenshots abgelegt; alle wurden visuell geprüft und unverändert mit Alternativtext sowie erklärenden Bildunterschriften eingebunden. Der Abschluss ist ein Imager-Schreibnachweis, aber kein gesonderter Nachweis, dass die Verifikation nicht übersprungen wurde. Kein Pi-Boot/SSH nachgewiesen.

Der bisher offene Bildfilter ist implementiert: PNG, JPG/JPEG und WebP ausschließlich unter `docs/screenshots/` werden als Dokumentation behandelt. Bilder in `assets/` oder anderen Ordnern, ausführbare Dateien unter docs/screenshots und Pfade mit Elternverweisen bleiben relevant. Der zukünftige Main-Release-Ablauf muss denselben Filter verwenden.

Werkzeugtests: alle 6 unittest-Fälle erfolgreich, einschließlich echter temporärer FAT-Dateien und erweitertem Git-Vergleich für reine Markdown-/Bildänderungen gegenüber gemischten Code-/Dokumentationsänderungen. Dokumentationsprüfung bestanden: 14 Markdown-Dateien ohne Lint-Befund mit den bisherigen Stilausnahmen, 200 lokale Verweise samt Ankern aufgelöst, 7 Diagramme und TOML-/JSON-Beispiele weiterhin gültig; Git-Diff ohne Formatfehler. Alle fünf Original-PNGs visuell geprüft; Markdown-Bildfolge, Alternativtexte und PNG-Köpfe zusätzlich maschinell geprüft. Kein echtes Image neu gebaut und keine Karte beschrieben. Zusätzliche Aufnahmen zu Speicherwahl, Anpassung, Zusammenfassung und laufender Verifikation bleiben optional; sie werden nicht durch erfundene oder fremde Aufnahmen ersetzt.

## 14. Erster Start am Samsung-TV

Prüfstand: Dokumentationsversion `0.0.8`, 20.12.2026, Branch `feature/raspi-image`, Arbeitsbaum auf Basis von `7912594`. Nutzer meldet den erfolgreichen Image-Start direkt am vorgesehenen Samsung-TV und einen zu kleinen Textdialog. Als Image ist nach dem bisherigen Schreibverlauf 0.0.5 zugeordnet; der Buildmarker wurde am Pi noch nicht ausgelesen. Kein neuer Image-Build oder Installationslauf.

| Prüfung | Tatsächliches Ergebnis |
| --- | --- |
| DEV10 / REL02 · Boot und erste Bildausgabe | Teilnachweis durch Nutzerbericht und [Originalfoto IMG_1433.HEIC](screenshots/IMG_1433.HEIC): blaue Konsolenfläche, mittiger Dialog „Please enter new username“ mit Eingabefeld und OK/Cancel. Boot bis zur Benutzereinrichtung belegt |
| DEV10 / REL02 · Lesbarkeit und lokale Einrichtung | Nutzer meldet zu kleine Darstellung; Foto bestätigt sehr kleinen Dialog im Verhältnis zur Bildfläche. Lesbare Einrichtung und deren Abschluss offen |
| Auflösung und TV-Zuordnung | Samsung-TV laut Nutzer das spätere Zielgerät. Genaues Modell, Auflösung und belegter Pi-HDMI-Port nicht ermittelt; 4K als mögliche Ursache nicht nachgewiesen |
| Foto prüfen und erhalten | Original unverändert. HEIC lokal mit FFmpeg dekodiert, Farbbild aus den Bildkacheln zusammengesetzt und visuell gelesen; Vorschauen nur in .local. Der zuerst automatisch gewählte Hilfsbildkanal war schwarz und wurde nicht als TV-Befund verwendet |
| Hilfe für den nächsten Schritt | Dialog übersetzt und Vorgehen in der Anfängeranleitung ergänzt; KMS-Auflösung und Zuordnung HDMI0/HDMI1 gegen offizielle Raspberry-Pi-Dokumentation geprüft. Keine Bootdatei oder Schriftgröße geändert, Wirkung am TV nicht geprüft |
| DEV01 / DEV02 / DEV10 / REL02 · vollständige Abnahme | Offen: Anmeldung, OS-/Buildmarker, Modell/RAM, Netzwerk, bestätigte Identität/Host-Fingerprint, SSH und Neustart. Bildbeobachtung bestätigt weder Ton noch CEC noch App-Funktion |

Dokumentationsprüfung bestanden: 14 Markdown-Dateien ohne Lint-Befund mit den bisherigen Stilausnahmen; 210 lokale Verweise einschließlich Überschriftenankern aufgelöst, 7 Diagramme sowie 3 TOML- und 1 JSON-Beispiel erfolgreich validiert. Git-Diff ohne Formatfehler. Diagramme und ausführbare Werkzeuge unverändert. Keine Verbindung zum Pi, kein Kartenschreiben, kein Push/Merge/Release. Nächster Schritt hängt davon ab, ob der Einrichtungsdialog noch geöffnet oder die Anmeldung bereits möglich ist; Nutzerfrage gestellt.

## 15. Full-HD-Vorgabe im Image-Build

Prüfstand: Projektversion `0.0.9`, 20.12.2026, Branch `feature/raspi-image`, Arbeitsbaum auf Basis von `7912594`. Nutzer beauftragt die Auflösungsbegrenzung, während er zunächst an einem anderen Monitor testet. Das bereits geschriebene Image bleibt 0.0.5; kein neuer SD-Schreibvorgang oder Pi-Zugriff.

| Prüfung | Tatsächliches Ergebnis |
| --- | --- |
| REL01 · Werkzeugtests | 10 unittest-Fälle unter Ubuntu-WSL bestanden. Full-HD-Parameter für beide HDMI-Anschlüsse, Erhalt von Root-/Firstbootparametern und anderen Ausgängen, einzeiliges Ergebnis, wiederholte Anwendung ohne Dopplung, Ersatz alter Vorgaben sowie Ablehnung ungültiger Eingaben geprüft |
| REL01 · temporäres FAT-Image | Vollständiger Build mit komprimierter Testbasis und erneutem Entpacken erfolgreich; cmdline.txt und Buildmarker zurückgelesen, unveränderte Cloud-init-/config-Dateien verglichen. Basis unverändert. Fehlende cmdline.txt führt zum Abbruch ohne fertiges Artefakt |
| REL01 · reales Full-HD-Image | Lokal gebaut: jellybox-0.0.9-2ede1d01a5ce-arm64-bootstrap.img.xz, 731.278.224 Byte komprimiert. Bootparameter und Buildmarker im Build zurückgelesen; alle drei Artefaktprüfsummen unabhängig bestätigt. Vollständige lesende Dekomprimierung stimmt bei Rohgröße 3.120.562.176 Byte und SHA256 mit build-info.json überein |
| Lokales Imager-Manifest | New-ImagerManifest.ps1 am tatsächlichen Artefakt erfolgreich; Imagegröße/SHA256 geprüft, Manifest für 0.0.9 mit cloudinit-rpi erzeugt. Keine Karte beschrieben |
| Dokumentation | Full-HD-Vorgabe, beide Pi-Anschlüsse, erhaltene Bootparameter, Rückweg und Trennung von lokalem Image und installierter Karte beschrieben. 14 Markdown-Dateien ohne Lint-Befund, 213 lokale Verweise samt Ankern, 7 Diagramme sowie TOML-/JSON-Beispiele erfolgreich geprüft; Git-Diff ohne Formatfehler |
| DEV10 / REL02 · Geräteabnahme | Offen: neuen Stand tatsächlich installieren, Buildmarker und aktive Auflösung erfassen, Ersteinrichtung/Lesbarkeit am Samsung-TV und Monitor prüfen. Vorgabe ist kein nachgewiesener Hardwaremodus und kein Abschluss von M0/M5 |

Eingefrorener Quellfingerabdruck: `2ede1d01a5ce951c6fcdfc2c7f023f5c582019b43fdef197a0af763a7b3cd0ff`. Die nachträgliche Ergebnisdokumentation ist darin nicht enthalten; ausgeführter Buildcode und eingebettete Dateien unverändert. Das ältere Artefakt und die MicroSD mit 0.0.5 wurden nicht verändert.

Die Vorgabe gilt für die KMS-Bootkonsole bei 60 Hz. Sie ändert keine Konsolenschrift und garantiert keine unveränderbare Obergrenze für spätere Grafikanwendungen. Netzwerk, SSH/Neustart, Ton und CEC bleiben offen. Keine Veröffentlichung, kein Tag/Push/Merge.

## 16. Lokale Image-Aufbewahrung und Quellarchive

Prüfstand: Projektversion `0.0.10`, 20.12.2026, Branch `feature/raspi-image`, Arbeitsbaum auf Basis von `79783b3`. Nutzer beauftragt die lokale Begrenzung auf drei oder vier Testimages; umgesetzt mit vier. Frühere Pakete sind inzwischen im Git-Stand enthalten. Keine Änderung der MicroSD, kein neuer großer Image-Build.

| Prüfung | Tatsächliches Ergebnis |
| --- | --- |
| REL01 · Werkzeugtests | 18 unittest-Fälle unter Ubuntu-WSL bestanden; bestehende Full-HD-/Buildprüfungen weiterhin erfolgreich |
| Vorschau ohne Änderungen | Sieben temporäre Artefakte: vier jüngste erhalten, drei als Kandidaten; alle Dateiinhalte und Änderungszeiten unverändert |
| Begrenzung und Erhalt der Nachweise | Anwendung löscht nur drei alte Image-Dateien; alle Nachweise, Quellarchive, lokalen Imager-Manifeste und eine fremde Notiz bleiben erhalten. Wiederholung löscht nichts zusätzlich |
| Erfolg und Abbruch im vollständigen Build | Neues temporäres FAT-Image löst automatische Bereinigung aus und bleibt selbst erhalten; ein Buildabbruch wegen fehlender cmdline.txt erhält sämtliche alten Images |
| Pfade und beschädigte Bestände | Pfadausbruch, unbekannte Ordner, Bild-/Verzeichnisverknüpfungen, geänderte Image-Prüfsumme und fehlendes Quellarchiv führen zu Überspringen statt Löschen; neu erzeugtes Image auch bei älterem Zeitstempel geschützt |
| Quellarchiv | Archiv aus vollständigem temporärem Build gelesen; jede enthaltene Quelldatei mit dem eingefrorenen Manifest verglichen, einschließlich Versionsdatei. Keine Wiederherstellung oder byteidentische Neuerzeugung eines historischen großen Images durchgeführt |
| Tatsächlicher Bestand | Schreibfreie Vorschau: 0.0.9 und 0.0.5 erkannt, beide erhalten; null Kandidaten, null übersprungene Artefakte, null gelöschte Dateien |
| Dokumentation | Arbeitsanweisung, Version, Roadmap, Entwicklungs- und Image-Anleitung samt Wiederherstellungsgrenzen gepflegt. 14 Markdown-Dateien ohne Lint-Befund, 218 lokale Verweise samt Ankern, 7 Diagramme sowie TOML-/JSON-Beispiele erfolgreich geprüft; Git-Diff ohne Formatfehler |

Alte Images ohne Quellarchiv sind nicht allein aus ihren Fingerabdrücken rekonstruierbar. Neue Archive sichern die verwendeten Quellen, bleiben aber ohne gesonderten Nachweis keine Garantie für byteidentische Images. Bestehende Basisdownloads bleiben erhalten. Geräteabnahmen, Main-Release-Automatik und GitHub-Nachweise weiterhin offen; kein Push/Merge/Release oder Installationslauf.

## 17. Lokale Anmeldung und naechster Schritt Netzwerk

Prüfstand: Dokumentationsversion `0.0.11`, 20.12.2026, Branch `feature/raspi-image`, Arbeitsbaum auf Basis von `8a2c39a`. Nutzer bestätigt Benutzeranlage, Herunterfahren und erneutes Hochfahren und beauftragt die nächsten Schritte. Drei neue Fotos visuell geprüft; konkrete Gerätekennungen ausschließlich lokal erfasst. Kein Pi-Zugriff durch Codex.

| Prüfung | Tatsächliches Ergebnis |
| --- | --- |
| DEV10 / REL02 · lokale Benutzereinrichtung | Nutzer bestätigt Benutzeranlage; IMG_1434 und IMG_1436 zeigen erfolgreiche lokale Anmeldung und Shell. Dieser Teil bestanden |
| DEV02 / DEV10 · Herunterfahren und Hochfahren | Vom Nutzer als erfolgreich bestätigt; Fotos ergänzen die nutzbare Anmeldung. Kein durchgehendes Shutdown-Protokoll. DEV02 als vollständiger SSH-Rückkehrtest weiterhin offen, keine PowerManager-/Full-Shutdown-Abnahme |
| DEV01 · Netzwerk | IMG_1435 zeigt eth0 ohne Kabel-Link/LAN-Adresse, WLAN deaktiviert. IMG_1436 zeigt fehlgeschlagene Namensauflösung. Netzwerk im Fotozustand blockiert; kein reiner DNS-Fehler als Ursache nachgewiesen |
| Betriebssystem und Hardware | ARM64-Kernelanzeige im Foto sichtbar. Vollständige OS-Diagnose, tatsächliches Modell/Revision und RAM nicht ausgelesen; 2-GB-Referenz weiterhin kein Messwert |
| Installierter Stand und Bild | Nach bisherigem Schreibverlauf 0.0.5, Buildmarker nicht gelesen. Kein Nachweis einer Installation des Full-HD-Artefakts 0.0.9 oder gemessener Auflösung. Teilweise abgeschnittene Zeilenanfänge, Bildbeschnitt offen |
| Nächster Schritt | Nutzer um LAN-Kabel/Gegenstelle und aktuellen Status mit ip -br address gebeten. Danach vorhandene Diagnose ausführen, SSH-Identität/Fingerprint/Zugangsart sowie Pfade klären, DEV01/DEV02 prüfen und erst dann M0 nativ fortsetzen |
| Dokumentation | Beobachtungen und offene Abnahmen nachgeführt. 14 Markdown-Dateien ohne Lint-Befund, 221 lokale Verweise samt Ankern, 7 Diagramme sowie TOML-/JSON-Beispiele erfolgreich geprüft; Git-Diff ohne Formatfehler. Lokale Gerätekonfiguration gültiges JSON und durch Git-Ausschluss geschützt |

Die Befehle in der Entwicklungsanleitung sind vorbereitet, nicht auf dem Pi ausgeführt. SSH/SCP am Windows-Rechner erneut gefunden, noch keine Verbindung zum Pi. Keine Netzwerk-/SSH-Konfiguration verändert, keine Pakete installiert, kein Image neu gebaut oder geschrieben, kein Push/Merge/Release. Originalfotos erhalten und nicht durch Codex zu Git hinzugefügt.

## 18. LAN-Adresse und Standardroute nachgewiesen

Prüfstand: Dokumentationsversion `0.0.12`, 20.12.2026, Branch `feature/raspi-image`, Arbeitsbaum auf Basis von `022b0b2`. Weiterführung des Netzwerk-Schritts aus Abschnitt 17. Neues Nutzerfoto IMG_1438 unverändert visuell geprüft; reine Formatvorschau und konkrete Netzwerkwerte lokal außerhalb von Git.

| Prüfung | Tatsächliches Ergebnis |
| --- | --- |
| DEV01 · LAN-Link und Adresse | Ethernet im Foto UP mit IPv4-LAN-Adresse und Netzpräfix. Der vorherige NO-CARRIER-Befund ist für diesen neuen Zustand behoben |
| DEV01 · Route | Standardroute über eth0 mit Protokoll DHCP sowie lokale Netzroute sichtbar. Adressvergabe und Routingkonfiguration als Teilnachweis belegt; Erreichbarkeit anderer Geräte nicht getestet |
| DEV01 · DNS/Internet | Nicht erneut getestet. Kein erfolgreicher DNS-/Internetzugriff aus dem Vorhandensein einer Standardroute ableiten |
| Gerätediagnose und SSH | Vorhandenes Diagnosewerkzeug sowie lesender Aufruf des öffentlichen SSH-Host-Fingerprints angefordert. Modell/RAM, Buildmarker, SSH-Dienststatus, Fingerprint, Authentisierung, Port und Pfade noch offen; keine Verbindung durch Codex |
| Dokumentation | Aktuellen Status und nächste Schritte nachgeführt. 14 Markdown-Dateien ohne Lint-Befund, 223 lokale Verweise samt Ankern, 7 Diagramme sowie TOML-/JSON-Beispiele erfolgreich geprüft; Git-Diff ohne Formatfehler. Lokale Gerätekonfiguration als gültiges JSON und Git-Ausschluss geprüft |

Keine Netzwerk-/SSH-Konfiguration verändert, kein Schlüssel erzeugt, kein Image gebaut oder geschrieben, keine Pakete installiert und kein Push/Merge/Release. DEV01/DEV02/DEV10/REL02 noch nicht vollständig bestanden; M0 wartet auf den bestätigten Entwicklungszugang. Originalfoto unverändert und nicht durch Codex zu Git hinzugefügt.

## 19. Geraetediagnose, TV-Randbeschnitt und Host-Fingerprint

Prüfstand: Dokumentationsversion `0.0.13`, 20.12.2026, Branch `feature/raspi-image`, Git-Basis `022b0b2` einschließlich vorheriger Änderungen im Arbeitsbaum. Vier neue Nutzerfotos IMG_1440–IMG_1443 visuell geprüft; reine Format-/Drehvorschauen und konkrete Kontodaten lokal außerhalb von Git. Nutzer meldet Bildschirmrandbeschnitt und Zugriffsmeldung beim SSH-Schlüssel.

| Prüfung | Tatsächliches Ergebnis |
| --- | --- |
| DEV01 / DEV10 · Gerätediagnose | Gezeigte Diagnose: Raspberry Pi 4 Model B Rev. 1.5, aarch64, Kernel 6.18.65+rpt-rpi-v8, Debian GNU/Linux 13 (trixie). free -h zeigt 1,8 GiB OS-sichtbaren RAM; nominelle Kapazität und App-Verbrauch davon unterscheiden |
| DEV10 · Speicher und installierter Stand | Root-Dateisystem 29G mit 24G frei sichtbar. Buildmarker 0.0.9 mit Full-HD-Vorgaben und passendem Quellfingerabdruck im Foto gelesen; bisherige Zuordnung zu 0.0.5 ist damit historisch. Übertragungszeit und -verfahren des Nutzers nicht durch Codex beobachtet |
| DEV10 / REL02 · Bild | Deutlicher Randbeschnitt und fehlende Zeilenanfänge; vom Nutzer bestätigt. Samsung-Bildschirmanpassung als erster Schritt erläutert und angefragt. Noch keine Wirkung oder aktive Auflösung gemessen; Image-Vorgabe ist keine vollständige Bildabnahme |
| DEV01 · Host-Fingerprint und Fehlermeldung | Foto zeigt öffentlichen Hostschlüsselpfad allein als Befehl; Permission denied ist eine Ausführungsfehlermeldung der Shell, kein Nachweis verweigerter Leserechte oder SSH-Anmeldung. Vollständigen lesenden Aufruf mit -l und -f erläutert |
| DEV01 · Schlüssel und Dienst | Unvollständiger Aufruf führte zur lokalen Benutzerschlüsselerzeugung im Home-Verzeichnis; dessen Fingerabdruck nicht als Server-Host-Fingerprint verwenden. SSH-Dienststatus nur abgeschnittenes Wortende sichtbar, nicht als aktiv/inaktiv bewertet. Vollständigen Status und Host-Fingerprint erneut anfordern |
| Dokumentation und Quellen | Samsung-Anleitung zur Bildschirmanpassung, Linux-KMS-Ränder und OpenSSH-Handbuch für lesenden Fingerprint-Aufruf geprüft; aktuelle Projekttexte nachgeführt. 14 Markdown-Dateien ohne Lint-Befund, 228 lokale Verweise samt Ankern, 7 Diagramme sowie TOML-/JSON-Beispiele erfolgreich geprüft; Git-Diff ohne Formatfehler. Lokales Geräteprofil als gültiges JSON und Git-Ausschluss geprüft |

Keine Pi-Befehle, Schlüssel-/Rechte-/SSH-Änderung oder TV-Einstellung durch Codex ausgeführt. Vorhandene Schlüssel unverändert lassen. Keine private Schlüsseldatei gelesen oder angefordert. Kein neues Image gebaut/geschrieben, keine Pakete installiert und kein Push/Merge/Release. DNS/Internet, vollständiger SSH-Zugang samt Neustart, aktive Auflösung und weitere Geräteabnahmen offen. M0 nicht begonnen.

## 20. Konsolenbild akzeptiert und Host-Fingerprint gelesen

Prüfstand: Dokumentationsversion `0.0.14`, 20.12.2026, Branch `feature/raspi-image`, Git-Basis `022b0b2` einschließlich vorheriger Änderungen im Arbeitsbaum. Neue Nutzerfotos IMG_1445/IMG_1446 visuell geprüft, reine Format-/Drehvorschauen und konkrete Vergleichswerte lokal außerhalb von Git.

| Prüfung | Tatsächliches Ergebnis |
| --- | --- |
| DEV10 / REL02 · aktuelles Konsolenbild | Nutzer bestätigt links/rechts vollständige Anzeige und akzeptiert den verbleibenden oberen/unteren Beschnitt. Für diese Einrichtung keine weitere Korrektur angefordert; spätere UI-/Fokusprüfungen bleiben eigene Abnahmen |
| DEV01 · öffentlicher Host-Fingerprint | Letzter Aufruf in IMG_1446 erfolgreich, vollständige ED25519-Fingerprint-Zeile lesbar. Als lokaler Vergleichswert erfasst; noch kein Netzwerkvergleich und keine Anmeldung |
| DEV01 · Zugangsdaten und Ziele | Dienststatus und effektiven Port lesend angefordert. Vorschlag für Quell-/Versions-/Aktivierungspfad und späteren Dienst ausschließlich lokal vorbereitet und Nutzer zur Bestätigung vorgelegt. Nicht angelegt oder als freigegeben markiert |
| Verbleibende Voraussetzung | Authentisierung, vollständige SSH-Erreichbarkeit, strenger Vergleich des Server-Schlüssels und SSH-Rückkehr nach Neustart noch offen; DEV01/DEV02 nicht vollständig bestanden |
| Dokumentation | Nutzerakzeptanz, erfolgreicher Fingerprint-Aufruf und offene Bestätigungen nachgeführt. 14 Markdown-Dateien ohne Lint-Befund, 231 lokale Verweise samt Ankern, 7 Diagramme sowie TOML-/JSON-Beispiele erfolgreich geprüft; Git-Diff ohne Formatfehler. Lokales Geräteprofil, Fingerprint-Format und Git-Ausschluss geprüft |

Kein Netzwerkzugriff auf den Pi, keine Aktivierung oder Änderung des SSH-Dienstes, keine Erzeugung eines Windows-Zugangsschlüssels, kein Lesen privater Schlüsseldateien und keine Pfadanlage durch Codex. Keine Installation oder neues Image, kein Push/Merge/Release. M0 wartet auf den bestätigten Entwicklungszugang.

## 21. SSH-Port, Hostschluessel und Arbeitsziele

Prüfstand: Dokumentationsversion `0.0.15`, 20.12.2026, Branch `feature/raspi-image`, Arbeitsbaum auf Basis von `40f81e3`. Zielkennung development-pi-01; konkrete Verbindungsdaten und bestätigte Pfade ausschließlich lokal außerhalb von Git.

| Prüfung | Tatsächliches Ergebnis |
| --- | --- |
| DEV01 · Port und Erreichbarkeit | Nutzer bestätigt Port 22; öffentlicher SSH-Schlüsselabruf vom Windows-Rechner erfolgreich. Frühere Inaktivmeldung damit für den aktuellen Netzwerkzustand überholt; Neustartpersistenz offen |
| DEV01 · Hostschlüssel | Erste Fotoabschrift enthielt Zeichenfehler. IMG_1446 vergrößert erneut gelesen; korrigierter ED25519-Fingerprint stimmt exakt mit dem Netzwerk-Schlüssel überein. Vor Klärung kein Login versucht |
| DEV01 · Client | Windows-OpenSSH 9.5: öffentlicher Schlüsselabruf mit KEX-Kompatibilitätsfehler. Vorhandenes Git-OpenSSH 10.2: Abruf erfolgreich; keine Algorithmus- oder Serveränderung |
| DEV01 · Arbeitsziele | Nutzer bestätigt vorgeschlagene Quell-/Release-/Aktivierungspfade und späteren Dienst. Lokal gespeichert, noch nicht angelegt; M0 ohne Dienst |
| DEV01 / DEV02 · Authentisierung | Login mit BatchMode und strenger Hostprüfung versucht: Permission denied (publickey,password). Keine erfolgreiche Authentisierung, keine Remote-Befehle. Interaktive Anmeldung und Windows-Schlüsselzugang noch einzurichten |
| DEV01 · nachfolgender Nutzerlogin | Eingefügtes Terminalprotokoll belegt erfolgreiche Passwortanmeldung vom Windows-PC mit strenger Hostprüfung. Automatische Schlüsselanmeldung und Agent-Verfügbarkeit bleiben offen; noch kein JellyBox-Schlüssel erzeugt oder installiert |
| DEV01 · nachfolgende Schlüsselerstellung | Nutzer bestätigt eigenen Windows-JellyBox-Schlüssel; öffentliche ED25519-Datei mit ssh-keygen geprüft. Pfad/Fingerprint nur lokal gespeichert. Privater Schlüssel nicht ausgegeben; Eintrag am Pi, Agent-Verfügbarkeit und erfolgreiche Schlüsselanmeldung weiterhin offen |
| DEV01 · nachfolgender Schlüsseleintrag | Nutzerprotokoll bestätigt Eintrag. Windows-SSH mit strenger Hostprüfung meldet Server accepts key für die öffentliche JellyBox-Identität. Ohne Agent scheitert die Signatur; öffentliche Datei liefert beim privaten Ladeversuch erwartbar invalid format. Keine abgeschlossene Anmeldung oder Remote-Befehle |
| DEV01 · Windows-Agent | Vorhandener Dienst Disabled/Stopped. Versuch, auf Manual umzustellen und zu starten, bei Set-Service durch Windows mit Zugriff verweigert abgebrochen; Zustand unverändert. Erhöhter Start durch Nutzer und anschließendes ssh-add in normaler Nutzersitzung ausstehend |
| Verbleibende Nachweise | SSH nach Neustart, DNS/Internet, Rechte und spätere Build-/Updateprüfungen offen; DEV01/DEV02 nicht vollständig bestanden |
| Dokumentation | 14 Markdown-Dateien ohne Lint-Befund; 232 lokale Verweise samt Ankern, 7 Diagramme und TOML-/JSON-Beispiele erfolgreich geprüft. Git-Diff ohne Formatfehler; lokales JSON lesbar und Geräteprofil/öffentliche Schlüsseldatei von Git ausgeschlossen |

Keine privaten Schlüsseldateien gelesen oder angefordert, keine Schlüssel-/SSH-Konfiguration verändert und keine Verzeichnisse auf dem Pi angelegt. Kein Image-Build, keine Installation und kein Push/Merge/Release. M0 bleibt offen.

## 22. Nichtinteraktive Schluesselanmeldung und Pi-Vorbereitung

Prüfstand: Dokumentationsversion `0.0.15`, 20.12.2026, 15:51–15:53 CET, Fortsetzung desselben offenen Einrichtungspakets auf `feature/raspi-image`, Basis `40f81e3`. Zielkennung development-pi-01; konkrete Verbindungsdaten, Bootkennung und Pfade ausschließlich lokal außerhalb von Git.

| Prüfung | Tatsächliches Ergebnis |
| --- | --- |
| DEV01 · Agent und Schlüsselanmeldung | Windows-Agent Running/Automatic; ssh-add-Fingerprint stimmt mit öffentlichem JellyBox-Schlüssel überein. Nichtinteraktive SSH-Aufrufe mit BatchMode, strenger Hostprüfung und festgelegter öffentlicher Identität erfolgreich. Benutzer, Host und Home entsprechen bestätigtem Gerät; DEV01 nachgewiesen |
| DEV01 · Netzwerk und Dienst | SSH active/enabled; DNS-Auflösung des Debian-Paketservers und HTTPS-Antwort HTTP/2 200 erfolgreich |
| DEV01 · Arbeitsordner | Bestätigte Quell-/Releaseordner angelegt, Eigentümer Entwicklungsbenutzer und beschreibbar. Aktivierungspfad/Dienst nicht eingerichtet; keine App übertragen |
| DEV02 · Ausgangspunkt | Bootkennung und Buildmarker vor Neustart lokal erfasst. Remote-Marker bestätigt 0.0.9, bootstrap-only ohne App und bekannten Quellfingerabdruck. SSH nach Neustart noch nicht geprüft |
| DEV03 · Werkzeuge und Ressourcen | ARM64; 1,8 GiB OS-sichtbarer RAM, 169 MiB benutzt, 1,6 GiB verfügbar; Root-Dateisystem 29G mit 24G frei. Systemmessung vor App-Build. Build-essential installiert, Rust/Cargo/rustfmt/Clippy/Git fehlen |
| Einrichtung und Rechte | Paketinstallation mit apt-get -s --no-install-recommends erfolgreich simuliert: 16 neue Pakete, keine Entfernung oder Aktualisierung im geprüften Plan. Keine echte Paketinstallation. sudo -n true erfordert Passwort; Nutzer muss Installation/Neustart lokal ausführen. Keine sudo-Änderung |
| Dokumentation | 14 Markdown-Dateien ohne Lint-Befund; 233 lokale Verweise samt Ankern, 7 Diagramme sowie TOML-/JSON-Beispiele erfolgreich geprüft. Git-Diff ohne Formatfehler; Geräteprofil und Buildmarker-Vergleichsdatei von Git ausgeschlossen |

Keine App erstellt oder übertragen, kein neuer Image-Build, keine Release-Aktivierung und kein Push/Merge/Release. DEV02/DEV03 und M0 bleiben offen. Nach Nutzerneustart SSH ohne lokalen Login, Bootkennung, Buildmarker und tatsächliche Werkzeugversionen prüfen.

## 23. Neustartnachweis und native M0-Textdemo

Prüfstand: `0.1.0`, 20.12.2026, 15:58–16:14 CET, Branch `feature/raspi-image`, Basis `40f81e3` plus Arbeitsbaum. Zielkennung development-pi-01. Vollständiges SHA-256-Dateimanifest nach SCP geprüft; endgültiger Snapshot `m0-d03c5ce0f8376ed4`. Rust-/Werkzeugquellhash einschließlich Versionswert, ohne Dokumentationsinhalt: `3cbc7bfa9c862a34f0a0109d21e08073eea2ae74ff2b867d16e2fb74e19bf0b2`. Konkrete Zielpfade und Logs lokal erfasst. Abschließende Dokumentationsänderungen verändern diesen geprüften Code nicht.

| Prüfung | Tatsächliches Ergebnis |
| --- | --- |
| DEV01 / DEV02 · Neustart | Nutzer meldet Neustart nach Paketinstallation. Nichtinteraktives SSH mit strenger Hostprüfung erfolgreich, Bootkennung verschieden vom Ausgangspunkt, SSH active/enabled, Grundsystem-Buildmarker weiter 0.0.9 und gleicher Quellfingerabdruck. SSH ohne lokale Neuanmeldung nachgewiesen |
| DEV03 · native Werkzeuge | aarch64-unknown-linux-gnu; Rust/Cargo 1.85.1, rustfmt 1.8.0, Clippy 0.1.85, Git 2.47.3, Python 3.13.5. Windows dient Bearbeitung und SSH/SCP, keine Windows-/LXC-Rust-Ausführung |
| DEV03 · Format und Lint | Über tools/cargo.py vorab Versionsprüfung; cargo fmt --all -- --check und cargo clippy --all-targets --locked --offline -- -D warnings erfolgreich |
| DEV03 · Rust-Tests | cargo test --all-targets --locked --offline: 12 Bibliotheks- und 4 CLI-Integrationstests bestanden. Leere Listen, obere/untere Grenzen ohne Umlauf, Auswahl, Rückkehr mit erhaltenem Fokus, Playerleiste, Pause/Fortsetzen und verschiedene Stopp-/Endereignisse geprüft |
| DEV03 · Textdemo | Automatischer Durchlauf mit Auswahl, Details, Start, Pause, Fortsetzen, Stopp und regulärem Ende erfolgreich. Unbekannte Befehle, leere Mediathek, quit und EOF in CLI-Tests erfasst. Keine echten Server oder Grafik-/Videoabhängigkeiten |
| DEV09 · Versionspflege | 14 Python-Tests auf dem Pi bestanden: ungültige/fehlende/mehrfache Quelle, Cargo-Abweichungen, unveränderte Wiederholung, Änderung derselben offenen Etappe, Schutz älterer Einträge, explizite Synchronisierung und Rollback bei simuliertem Dateiersatzfehler |
| DEV09 · Buildschutz | Abweichende Lockdatei wird vor Cargo abgewiesen, Dateien bleiben unverändert und Cargo wird nicht ausgeführt. Cargo-Fehlerstatus wird weitergegeben. Der schreibfreie Check ist auch in build.rs eingebunden; automatische Versions-/Timeline-Fortschreibung nur durch ausdrücklichen prepare-Aufruf |
| DEV09 · eingebettete Version | --version und Demo-Start melden JellyBox – Version 0.1.0, gleich version.md/Cargo. Integrationstest startet Binärdatei außerhalb des Repositorys |
| Artefakt | Optimierter nativer Build erfolgreich, Binärdatei 552 KiB laut du. Separat im bestätigten Releasepfad als M0-Prüfartefakt abgelegt, mit Quellmanifest und Buildnachweis. Binärvergleich identisch; --version und Demo-Start auch dort erfolgreich. Binär-SHA-256: 30703ed95011c55566f25de4fbb2abc0dd64236ba5196a937c9ed4715408e12e |
| Ressourcen | Wartende Release-Textdemo in /proc gemessen: VmRSS 1668 KiB. Automatischer Kurzablauf ca. 0,012 s. System danach 1,8 GiB OS-RAM, 222 MiB belegt, 1,6 GiB verfügbar. Einzelmessung der kleinen Textdemo, keine Grafik-/Video- oder Dauermessung |
| Grenzen | Kein Dienst, Autostart oder Aktivierungspfad eingerichtet. DEV04–DEV08, vollständige DEV10-/Image-Abnahme, H1–H7 und Release-/Main-Workflow bleiben offen. Texttests belegen keine TV-Grafik, Decodierung, Ton oder CEC |
| Dokumentationsabschluss | 16 Markdown-Dateien ohne Lint-Befund; 249 lokale Verweise samt Ankern, 7 Diagramme sowie TOML-/JSON-Beispiele erfolgreich geprüft. Git-Diff ohne Formatfehler. Geräteprofil/Logs von Git ausgeschlossen; endgültiger lokaler Codehash identisch zum nativ geprüften Stand |

DEV01–DEV03 und DEV09 bestanden; M0 damit als Textdemo abgenommen. Anleitung und offene Hardwareversuche in [M0](M0.md) und [Hardwaretests](hardware-tests.md). Kein neues Image gebaut/geschrieben, kein Commit/Push/Merge/Tag/Release. Privilegierte Systemaktionen benötigen weiterhin die lokale sudo-Eingabe des Nutzers.

## 24. M0-Nutzerbestaetigung und H1-Bildvorbereitung

Prüfstand: unverändertes M0-Prüfartefakt `0.1.0`, 20.12.2026, 16:23–16:28 CET. Branch feature/raspi-image auf Basis von 40f81e3 plus bestehendem Arbeitsbaum. Beobachtung und Vorbereitung eines Hardwareversuchs, keine neue Softwareversion.

| Prüfung | Tatsächliches Ergebnis |
| --- | --- |
| M0 · Nutzerbedienung | Nutzer meldet funktionierende Textkommandos in der SSH-Konsole. Einzelne Befehlsfolgen nicht separat benannt; vorherige automatisierte 16 Rust-/14 Werkzeugtests bleiben eigenständige Nachweise |
| H1 / DEV08 · Gerät | Nutzer bestätigt Monitor ohne Lautsprecher, bereit für Bild. Hörbarer HDMI-Ton an diesem Arbeitsplatz nicht prüfbar; spätere Abnahme an geeignetem Gerät offen |
| H1 / DEV07 · Inventar | HDMI-A-1 connected/enabled, zweiter HDMI-Port disconnected. Video-/Render-/Audiogruppen vorhanden. BCM2835-Decodergerät und beide HDMI-Audiokarten lesend gefunden; tatsächliche Decodierung, DRM-Master-Zugriff und aktive Auflösung nicht nachgewiesen |
| H1 · Testclip | Gewählte private Quelldatei: HEVC Main 10, 1728×3072, bt709, ca. 29,97 fps, AAC-Stereo. Separater 15-Sekunden-Clip: H.264 High L3.1, 1280×720, 30 fps, 8 Bit 4:2:0, AAC-Stereo. Hochkantinhalt mit seitlichen Rändern; Originalhash vor/nach Konvertierung identisch |
| H1 · Datenschutz/Übertragung | Explizit nur primäre Video-/Audiospur übernommen; Datenstreams und Quellmetadaten entfernt, verbleibende Metadatenfelder geprüft. 4.898.792 Byte per SCP übertragen und Hash auf dem Pi verglichen. Pfade/Hashes/Originaldaten nur lokal gespeichert |
| H1 · Voraussetzungen | GStreamer-/DRM-Diagnoseprogramme noch nicht installiert. Vorhandenes ALSA-Werkzeug listet HDMI-Geräte. Installation von GStreamer tools/base/good/bad/alsa/libav und libdrm-tests mit no-install-recommends schreibfrei geprüft: 251 neue Pakete, keine Entfernung oder Aktualisierung im geprüften Plan. Nutzer muss sudo-Installation ausführen |
| Ergebnisgrenze | Noch kein Bildversuch gestartet und keine Beobachtung von Bild, hörbarem Ton, Bildverlusten oder Langzeitressourcen. H1/M1 bleiben offen; M0-Code und installiertes Grundsystem unverändert |
| Protokollprüfung | 16 Markdown-Dateien ohne Lint-Befund; 251 lokale Verweise samt Ankern, Diagramme und TOML-/JSON-Beispiele geprüft. Git-Diff ohne Formatfehler; Clip/Quellnachweis/Inventar-Logs von Git ausgeschlossen. Keine erneuten Rust-Builds für diese Testprotokollierung |

## 25. H1-Bildkurztests und Langzeitlauf

Prüfstand: bestehendes M0-Artefakt `0.1.0`, Grundsystem-Buildmarker `0.0.9` mit zusätzlich installierten Diagnosepaketen, 20.12.2026, ab 16:34 CET. Aktuelle Git-Basis 0a15e8c auf feature/raspi-image plus Testprotokolländerungen. Externe GStreamer-Versuche, unveränderte Rust-Anwendung. Private Quelldatei, konkrete Gerätedaten und Logs nur lokal.

| Prüfung | Tatsächliches Ergebnis |
| --- | --- |
| H1 · Pakete | Installationsmeldung des Nutzers durch dpkg und Elementprüfung bestätigt: GStreamer 1.26.2; tools/base/good/bad/alsa/libav und libdrm-tests installiert |
| H1 / DEV07 · aktive Kette | qtdemux → h264parse → v4l2h264dec am BCM2835-Decodergerät → fpsdisplaysink/kmssink auf erfasstem HDMI-A-1. Keine automatische Softwaredecoder-Auswahl. Sink-Caps DMA-BUF/DMA_DRM, YU12. Erfolgreicher KMS-Videoausgang aus SSH als Teilnachweis; grafische App und Dienstrechte separat offen |
| H1 · 720p30 | 15-Sekunden-Referenz H.264 High L3.1, 8 Bit 4:2:0. EOS/Exit 0, tatsächliche Pipeline-Ausführungszeit 15,0007 s. Letzter FPS-Durchschnitt 30,01, periodische Dropmeldungen 0. Max. abgetasteter RSS 14.908 KiB, CPU 0,670 s im gesamten 15,313-s-Prozesslauf (4,37 % eines Kerns). Nutzer bestätigt flüssiges korrektes Bild und Konsole danach |
| H1 · 1080p30 | Separater 15-Sekunden-Referenzclip H.264 High L4.1, 8 Bit 4:2:0; Quelloriginal unverändert und Transferhash geprüft. EOS/Exit 0, Pipeline 15,0006 s. Letzter FPS-Durchschnitt 30,00, periodische Dropmeldungen 0. Max. abgetasteter RSS 15.404 KiB, CPU 0,735 s im 15,332-s-Prozesslauf (4,80 % eines Kerns). Nutzer bestätigt ebenfalls flüssiges Bild und Rückkehr zur Konsole |
| H1 · Zählergrenze | Maximal gemeldete Renderzähler 426/428 sind Zwischenstände des regelmäßigen FPS-Reports, keine abschließende Gesamtzählung der jeweils 450 Eingabebilder. Drop-/Ressourcenangaben gelten nur für diese eigenständigen Testprozesse |
| DEV08 · Anzeige und Ton | KMS meldet Anzeigefläche 1920×1080; modetest liest aktiven CRTC-Modus 1920×1080 mit 60 Hz. Monitor laut Nutzer ohne Lautsprecher. Audiozweig in fakesink, kein Audioausgang geöffnet; hörbarer HDMI-Ton/A-V-Synchronität nicht geprüft |
| H1 · Langzeitvorbereitung | Nutzer gibt Monitor für 30 Minuten frei, Ton später. Temporäre 1080p30-Datei ohne Audiospur durch Wiederholung des geprüften Videostreams ohne neue Codierung erzeugt; FFprobe 1800 s/54.000 Bilder. 1.080.959.090 Byte per SCP übertragen und Hash geprüft. Originale unverändert; lange Arbeitsdateien nach Test entfernen |
| H1 · Langzeitlauf | 16:45:08–17:15:08 CET über dieselbe Hardwaredecoder-/KMS-Kette. 1800,0007 s Pipeline-Ausführungszeit, EOS/Exit 0, kein Timeout. Letzter FPS-Durchschnitt 30,00, alle periodischen Dropmeldungen 0. Periodischer Renderzwischenstand zuletzt 53.971; der gesicherte Abschlussgraph PLAYING→PAUSED meldet frames-rendered=54.000 und belegt damit die vollständige Eingabebildzahl |
| H1 · Langzeitressourcen | Sampling alle fünf Sekunden. Peak-Prozess-RSS 18.768 KiB; nach Warmup 18.448 bis 18.768 KiB, Zunahme 320 KiB. CPU 59,467 s im 1800,677-s-Prozesslauf, ca. 3,30 % eines Kerns. Höchste Sysfs-Temperatur 54,043 °C; get_throttled vor/nach jeweils 0x0. Messung des externen Testprozesses, keine vollständige GPU-/Kernel-/App-RAM-Messung |
| H1 · Logbefund | Vier Startwarnungen innerhalb der ersten 0,2 s zu KMS-FD/driver-name, V4L2-Compose und Streamparameter-Abfragen; danach keine weiteren WARN-/ERROR-Zeilen. Kein ERROR im ganzen Lauf, reguläres Ende. Rohprotokoll und Messreihe gesichert |
| H1 · Nutzersicht am Ende | Am 20.12.2026 um 18:24 CET mit ja alles ok auf die Frage nach korrekter Wiedergabe und Rückkehr zur Konsole bestätigt. Damit H1-Bildteil einschließlich Kurz- und Langzeitlauf abgenommen. Hörbarer HDMI-Ton/A-V-Synchronität bleiben am Monitor ohne Lautsprecher offen und werden laut Nutzer später getestet |
| Testdatenbereinigung | Nach gesicherter Diagnose und Hashvergleich ausschließlich die erzeugten langen Videodateien auf Windows und Pi entfernt, jeweils 1.080.959.090 Byte. Originaldatei, kurze Clips und Logs erhalten. Pi-Root danach ca. 23 GB frei, SSH aktiv |
| Abschlussprüfung | 16 Markdown-Dateien ohne Lint-Befund; 253 lokale Verweise/Anker, 7 Diagramme sowie TOML-/JSON-Beispiele geprüft. Git-Diff ohne Formatfehler. M0-Quellhash weiter identisch zum nativ geprüften Stand und Versionscheck 0.1.0 erfolgreich. Private Medien/Messlogs von Git ausgeschlossen; keine erneuten Rust-Builds für diese Hardwareprotokollierung |

H1/M1 nicht vollständig abgenommen. Hörbarer HDMI-Ton, A/V-Synchronität, CEC, Menü-/Videowechsel und übrige M1-/Updatekriterien bleiben unabhängig offen. SSH bleibt nach beiden Kurztests erreichbar. Kein neuer Rust-Build, kein Image-Schreiben und keine Veröffentlichung für diese Testdurchführung.

## 26. M1-Grafikkandidat mit lokalem Hardwareplayer

Prüfstand: Version `0.1.1`, 20.12.2026, Basis `0a15e8c` auf `feature/raspi-image` plus Arbeitsbaum. Getrennter nativer Entwicklungskandidat, keine Dienstaktivierung. Nutzer bestätigt Monitor ohne Lautsprecher, USB-Tastatur und installierte Entwicklungspakete. Anleitung und technische Grenzen: [M1](M1.md).

| Prüfung | Tatsächliches Ergebnis |
| --- | --- |
| Entwicklungsbasis | GStreamer 1.26.2, libinput 1.28.1, libudev 257, xkbcommon 1.13.1 und Fontconfig 2.15.0 über pkg-config erkannt. Slint-/Buildbibliothek 1.10.0, gstreamer-rs 0.24.5 und evdev 0.13.2 festgelegt; Lockdatei nativ mit Rust-1.85-Kompatibilitätsauswahl erzeugt |
| Kern ohne GUI | Native Formatprüfung und Clippy mit Warnungen als Fehler bestanden; 17 Bibliotheks- und 4 CLI-Tests bestanden. Textdemo mit Pause/Fortsetzen, Stopp, regulärem Ende und Rückkehr durchlaufen |
| DEV09 · Werkzeugregression | 14 native Python-Tests der Versions-/Timeline-Verwaltung bestanden |
| DEV04 · isolierter Fehlerbuild | Erste Prüffixture mangels Timeline vor Cargo blockiert. Vollständige zweite Fixture endet mit bewusst eingefügtem Compilerfehler, Exit 101. Getrenntes Target; M0-Artefakthash vorher/nachher unverändert und dessen Versionsabfrage erfolgreich. Kein aktiver Dienst vorhanden; Dienstupdate bleibt offen |
| Grafikbuild · erster Versuch | Rust 1.85.1 lehnt fontdue 0.9.5 wegen der noch instabilen integer_sign_cast-Methoden ab, Exit 101. Fehlende passende MSRV-Angabe dieser indirekten Abhängigkeit wird vom Resolver-Fallback nicht erkannt. Lockdatei gezielt auf fontdue 0.9.3 zurückgesetzt; Wiederholungsbuild anschließend bestanden. Toolchain und alter M0-Stand unverändert |
| Grafikbuild · Codeprüfung | Native GUI-Formatprüfung und Clippy über alle Targets mit Warnungen als Fehler bestanden, 19:10 CET. Optimierter Build und 20 Bibliotheks-/5 CLI-Tests bestanden, 19:33 CET. Versionsabfrage korrekt. Physische Nachweise im anschließenden Geräteversuch, siehe unten |
| Eingefrorener Kandidat | 24-Datei-Manifest geprüft, App-Dateien mit dem nativ getesteten Stand identisch. Quellkennung `4bb93acab74374b1f9e5a8ba08ab19c48b57d4553c3f026b24b3cbebf10f60cd`; aus dem Snapshot nativ gebaut. Binär-SHA256 `dfa3f968348594a2a79bbfaa6b93944d274dd8b7a325babb131fd331e1f79d0e`. Getrenntes Kandidatenartefakt, eingebettetes Logo, Versionsabfrage außerhalb des Quellordners und dynamische Bibliotheken geprüft. Zwei lokale Paketierungsskriptfehler vor Ablage korrigiert; kein App-Codewechsel oder Überschreiben des M0-Artefakts |
| DEV06 · Fehlstart/Rückfall | Kandidat mit absichtlich fehlendem Eingabegerät endet mit Exit 1 und verständlichem Tastaturfehler. Danach vorhandene M0-Textdemo mit unverändertem Hash erfolgreich gestartet und beendet; SSH weiterhin nutzbar. Separater Rückfallaufruf ohne Dienstaktivierung; vollständige DEV05/DEV06-Dienstprüfung bleibt offen |
| H3 · zehn reale Wechsel | Elf Slint-Menüstarts und zehn Hardwarevideo-Durchläufe in 36,007 s, Exit 0, kein Timeout oder verbliebener eigener Prozess. Je 49 gerenderte Bilder, 0 Drops, einmal reale Pause und Fortsetzen, anschließend Stopp. Auswahl durchgehend Index 1/Tiefblau. Nutzer bestätigt lesbares korrektes Menü, korrektes Video, sichtbare Rückkehr und abschließende Konsole |
| H3 · erste Ressourcenmessung | Sampling alle 250 ms, maximale aufsummierte Controller-/Menü-RSS 75.400 KiB (ca. 73,6 MiB; gemeinsame Seiten mehrfach enthalten, keine vollständige GPU-/Kernelmessung). Maximal 55,504 °C, get_throttled vor/nach 0x0. Menüprozess je ca. 54.244 KiB. Controller-Median im ersten Menü 5.712 KiB, nach erstem Video 17.096 KiB, nach zehntem 21.156 KiB. Dieser erste Anstieg erforderte den unten dokumentierten 30-fachen Folgelauf |
| H3 · Logbefund | 40 bekannte KMS-/V4L2-Startwarnungen, je vier pro Pipeline wie im externen H1-Versuch; kein ERROR. Kein warnungsfreier Lauf behauptet |
| DEV07 / USB / echtes Ende | Nutzer bestätigt alle manuellen Schritte einschließlich Auswahl, Pause/Fortsetzen, Escape/Stopp, Filmende, Fokus und Beenden. Tatsächlich drei Videos: Nordlicht und Tiefblau jeweils EOS mit 450 Bildern; Tiefblau viermal pausiert/fortgesetzt. Alpenflug manuell gestoppt nach 69 Bildern. Je 0 Drops; Rückkehr mit jeweiliger Auswahl protokolliert, abschließend Exit 0 und Konsole. Physischer Grafik-/USB-Nachweis am 1080p-Monitor, keine TV-/CEC-Abnahme |
| H3 · Speicher-Folgelauf | Wegen des ersten RSS-Anstiegs gezielt 30 weitere automatische Wechsel: 103,805 s, 30-mal je 49 Bilder/0 Drops, Pause/Fortsetzen und Fokus korrekt, Exit 0, kein eigener Prozess übrig. Controller-Median nach Wechsel 10: 20.824 KiB; nach Wechsel 20: 21.008 KiB; nach Wechsel 30: 21.032 KiB. Über die letzten zehn Rückkehrphasen 20.980–21.108 KiB, also 128 KiB Spannweite und kein fortlaufender Anstieg in dieser Beobachtung. Peak aufsummierter Prozess-RSS 75.352 KiB, 54,530 °C, Throttling vor/nach 0x0. 120 bekannte Startwarnungen, kein ERROR. Begrenztes Warmup im kurzen Wechseltest belegt; kein Langzeitnachweis der vollständigen App |
| Grenzen | HDMI-Ton/A-V-Synchronität, CEC, Playerleiste, vollständige visuelle Startseite und Dienst-/Updateabnahmen bleiben gesondert offen. Kein Image geschrieben oder veröffentlicht |

## 27. Dauerhafte Ausgabe, Playerleiste und Autostart

Prüfstand: Version `0.1.2`, 20.12.2026, Basis `6c7c62a` auf `feature/raspi-image` plus Arbeitsbaum. Nutzer beauftragt Playerleiste und Autostart und meldet das sichtbare Konsolenbild beim vorherigen Prozesswechsel. Der bestätigte Kandidat `0.1.1` bleibt erhalten. Anleitung: [M1](M1.md).

| Prüfung | Tatsächliches Ergebnis |
| --- | --- |
| KMS-Voraussetzungen | Aktiver 1080p60-Ausgang und mehrere freie Video-/Alphaebenen am Pi gelesen. Gemeinsamer externer DRM-Deskriptor von kmssink unterstützt; keine Installation eines zusätzlichen Displayservers |
| Umsetzung | Ein dauerhafter Slint-/Controllerprozess, eigener RGBA-Overlaypuffer und getrennte Hardwarevideoebene. Playerleiste mit Position, Fortschritt, Pause/Fortsetzen, fokussierbarem Stopp, Sprüngen und viersekündigem Ausblenden. SIGTERM stoppt geordnet und sichert lokale Titel-ID/Position; Kioskmodus ohne Beenden-Eintrag |
| Native Codeprüfungen | Format und Clippy ohne/mit GUI bestanden. 29 Rust-Tests ohne GUI, 33 mit GUI sowie 22 Python-Tests einschließlich Dienstvorschau, Zielschutz, atomarem Versionswechsel und Rückkehr nach Fehlstart bestanden. Ein früher überflüssiger Match-Zweig vor dem bestandenen Lauf entfernt |
| Früher Ebenenversuch | Zwei Wechsel mit gemeinsamem DRM-Master technisch erfolgreich, aber einzelne Decoder-QoS-Meldungen über verspätete verworfene Bilder trotz Sink-Dropzähler 0. Daher keine verlustfreie Abnahme. RGBA-Direktkopie optimiert und automatische Verspätungsverwerfung im Sink deaktiviert; vollständige Bildzahl und sichtbare Flüssigkeit separat prüfen |
| Erster eingefrorener Kandidat | Codekennung `d131363020e1a3728bb01afa83e90920069d39c0f11faf802364d7bdf17ef667`, Binär-SHA256 `9d47d65c89eb208f7447a5774d8efe2a0dca9a6948454c10b6aebd349b57b1ad`. Quellen identisch zur nativen Prüffassung; aus eingefrorenem Snapshot gebaut und außerhalb des Quellordners geprüft |
| H3 · zehn Übergänge | Ein Prozess über 49,120 s, neunmal Stopp mit je 49–51 Bildern und einem Rücksprung, zuletzt EOS mit allen 450 Bildern. Je eine reale Pause/Fortsetzen, Sink-Dropzähler jeweils 0; keine Decoder-QoS-Dropmeldung im neuen Lauf. Leiste mehrfach geschlossen/geöffnet, letzter Durchlauf durch Zeitablauf ausgeblendet. Fokus jeweils Tiefblau. Exit 0, kein eigener Prozess übrig |
| H3 · Ressourcen/Logs | Peak-RSS 76.328 KiB (ca. 74,5 MiB; keine vollständige GPU-/Kernelmessung), 54,043 °C, Throttling vor/nach 0x0. Drei bekannte V4L2-Startwarnungen je Pipeline, keine alte KMS-FD-Warnung oder ERROR. Native Zähler ersetzen keine Sichtprüfung |
| Sichtbeobachtung | Ersten Automatiklauf laut Nutzer nicht gesehen. Nach dem tatsächlichen Neustart bestätigt er automatisches Menü, korrekte Darstellung/Bedienung, Leiste mit Aus-/Einblenden, Pause/Fortsetzen, Sprung, Stopp und Übergänge ohne Konsolenbild. Beobachtung am Monitor, keine TV-/CEC-/Tonabnahme |
| Dienstvorschau | Geprüfte kurze Referenzdatei außerhalb der Versionen gesichert. Vorschau ohne Aktivierung; lokaler Versions-/Unitpfad und Projektroot erfasst, kein privater Quellpfad in Git |
| Erster Dienststart | Eigene Unit zunächst aktiviert, Start scheitert an drei als Tastaturen erkannten Eingabegeräten: USB plus HDMI-CEC-Geräte. Installer stellt vorherige Unit-/Versionszuordnung automatisch wieder her; kein aktiver Versionslink danach. Keine erfolgreiche Dienstinstallation daraus ableiten |
| USB-Korrektur | Automatische Wahl auf USB-Tastaturen begrenzt; ohne Tastatur bleibt das Menü sichtbar und späteres Einstecken wird erneut geprüft. Ausdrücklich angegebene fehlerhafte Eingabepfade bleiben Startfehler. Erneut Format, Clippy, 33 GUI-/29 Kern-Rusttests und 22 Python-Tests bestanden. Automatische USB-Auswahl im anschließend erfolgreichen Dienststart nachgewiesen; physisches Ab-/Einstecken noch nicht gesondert abgenommen |
| Endgültiger Kandidat | Code-SHA256 `0a28f16e6e719d9806dd0aeb0a3c7cbac4987348c40325c936dee79086e22897`, Binär-SHA256 `fcba618e5de018f64b8e8927e74d43892aedd1c267c857f2e1397284fb220553`. Quellen mit nativer Prüffassung verglichen, aus eingefrorenem Snapshot gebaut und Versionsabfrage außerhalb des Quellordners geprüft. Vorgänger-Artefakt `0.1.1` mit unverändertem Hash erhalten |
| DEV05 · Aktivierung/Stoppen | Bestätigten aktiven Versionslink atomar gesetzt. Benutzerdienst enabled/active mit Type=notify, tatsächlicher PID-Executable-Pfad und erst nach erstem gezeichneten Menü gemeldeter Bereitschaft geprüft. Kontrollierter Dienststopp während Wiedergabe: Prozess beendet, Titel Tiefblau und Position 3 s atomar gesichert; anschließender Start stellt die Titelauswahl wieder her. Kein Jellyfin-Sitzungs- oder echtes Versionsmigrationsupdate damit behauptet |
| DEV06 · reale Rückkehr | Absichtlich fehlerhafter isolierter Kandidat gibt seine Version aus, beendet den eigentlichen Start aber mit Code 23. Installer meldet Fehler, stellt vorherige Unit, aktiven Versionslink und laufenden geprüften Dienst wieder her. Unitinhalt und Positionsdatei vor/nach unverändert, tatsächliche Binary wieder der geprüfte Kandidat. Nur eigene kleine Fehlerfixture danach entfernt |
| Autostart/Neustart | Benutzerverwalter mit Linger=yes aktiviert und Unit an default.target gebunden. Nichtinteraktiver Reboot verlangt Administrator-Authentifizierung; Nutzer führt sudo reboot selbst aus. Danach neue Bootkennung, enabled/active/running und tatsächlicher aktiver Executable-Pfad mit Version 0.1.2 geprüft. Dienststart bei ca. 12,260 s nach Boot, bereits vor der SSH-Prüfung bei 38,83 s Uptime; NRestarts=0. Nutzer bestätigt automatisches Menü ohne eingegebenen Startbefehl |
| Aktive Geräteprobe | Journal nach Neustart belegt vollständige Dateiwiedergaben mit je 450 Bildern/0 Sink-Drops, zeitgesteuertes Ausblenden und Rückkehr zur jeweiligen Auswahl. Zusätzlich manueller Stopp nach 339 Bildern mit einer Pause/Fortsetzen und 0 Drops. Bedienabnahme des Nutzers separat oben erfasst. Letzter protokollierter Zustand wieder Menü, Benutzerdienst weiterhin active/enabled, NRestarts=0; Versions-/Binärnachweise und Vorgängerhash erneut geprüft |
| Grenzen | Neuer Komplett-App-Langzeitlauf, physischer USB-Hotplug, TV-Layout/720p, hörbarer HDMI-Ton/A-V und CEC bleiben gesonderte Nachweise. M1 insgesamt weiterhin offen. Kein Image geschrieben, kein GitHub-Release erstellt |

## 28. Branchablauf dev und main

Prüfstand `0.1.3`, 20.12.2026. Nutzer wünscht beim nächsten Commit die Übernahme des aktuellen Entwicklungsstands nach main, Umbenennung des Entwicklungsbranches in dev und anschließende Weiterarbeit auf dev. Bestehende ungecommitete App-/Dokumentationsänderungen des vorherigen Pakets bleiben erhalten; installierter Pi-Stand weiterhin `0.1.2`.

| Prüfung | Ergebnis |
| --- | --- |
| Iststand | Aktueller lokaler Branch feature/raspi-image auf 6c7c62a; main auf e08820f und dessen Commit ist Vorfahr von HEAD. Keine Branchumbenennung, kein Commit/Merge/Push in dieser Vorbereitung |
| Vereinbarter Ablauf | Nächsten Stand committen, Entwicklungsbranch in dev umbenennen, regulär nach main mergen, auf dev wechseln und diesen per Fast-forward an den integrierten Stand angleichen. Vorher tatsächlichen Arbeitsbaum und origin abgleichen; keine erzwungenen Branchzeiger oder Main-Ersetzung |
| Workflowvorbereitung | Testworkflow um dev als Push-Zweig ergänzt; bisheriger Zweig im Übergang erhalten. Pull Requests nach main und manuelle Läufe bleiben unterstützt; Main-Push weiterhin ohne Release-Automatik |
| Prüfungen | Workflow-YAML und Branchfilter einschließlich unverändertem Main-PR-/manuellem Trigger und Leserechten geprüft. Zentrale Version/Cargo-Ableitungen konsistent; 17 Markdown-Dateien ohne Lint-Befund, 291 lokale Verweise/Anker, 7 Diagramme und TOML-/JSON-Beispiele geprüft; Git-Diff ohne Formatfehler. Branch/HEAD/main unverändert. Kein neuer App-Build und kein Pi-Dienstwechsel |
| Offen | Tatsächlicher Commit, Remote-Abgleich, Umbenennung/Merge und Rückkehr nach dev. Keine GitHub-Ausführung oder Veröffentlichung daraus ableiten. Main-Release-Automatik und vollständige Image-/Hardwareabnahmen bleiben separate Aufgaben |

## 29. Drei auswählbare TV-Testvideos

Prüfstand `0.1.4`, 20.12.2026. Nutzer benennt zwei weitere private Videodateien für den TV-Test. Vorhandene ungecommitete Änderungen und vereinbarter späterer Branchablauf bleiben erhalten; kein Commit/Merge in diesem Paket. Ausgangsinstallation ist der geprüfte Autostartstand `0.1.2`.

| Prüfung | Ergebnis |
| --- | --- |
| Quellen | Beide primären Videospuren HEVC Main 10, bt709, ca. 29,97 fps, AAC-Stereo mit 48 kHz. Hochkant 1728×3072 und Querformat 3840×2160; zusätzliche Daten- und MJPEG-Vorschauspuren vorhanden. Originalpfade/Quellhashes ausschließlich lokal |
| Testkopien | Vollständige H.264-High-L4.1-Kopien mit 1920×1080, 30 fps, yuv420p; Seitenränder beim Hochkantinhalt. Zweite Datei 25,466667 s/764 Bilder/6.366.677 Byte, dritte 33,033008 s/991 Bilder/28.258.298 Byte. AAC-Stereospuren unverändert kopiert. Ausschließlich primäres Bild/Ton übernommen, Quellmetadaten und Zusatzstreams entfernt. Originalhash vor/nach jeweils gleich |
| Übertragung | Beide Dateien zunächst getrennt hochgeladen, Dateigröße und SHA256 am Pi verglichen, erst danach als eigene Medien freigegeben. Bisherige Referenzdatei und bisheriger Dienst unverändert. Private Medien und Prüfsummen von Git ausgeschlossen |
| Zuordnung | Wiederholtes --test-video ordnet bis zu drei Dateien getrennten Testtiteln zu; Titel-ID und tatsächlicher Dateipfad werden gemeinsam ausgewertet. Ein-Datei-Aufruf behält die bisherige Demo. Installer prüft jede Datei und erzeugt getrennte korrekt zitierte Dienstargumente; ungültige dritte Datei wird vor Aktivierung abgewiesen |
| Native Prüfungen | Format und Clippy ohne/mit GUI bestanden. 32 Rust-Tests ohne GUI, 36 mit GUI und 24 Python-Tests bestanden. Regressionen prüfen insbesondere echte Menü-/Dateizuordnung, gespeicherte Titel-ID, Ein-Datei-Kompatibilität, fehlende dritte Datei und korrekt zitierte getrennte Dienstargumente |
| Kandidat | Code-SHA256 `fe4d0686c1c515e2e994cc75087abf838f6b7a35bb9bd91279da568acd8dd5b9`, Binär-SHA256 `65e7a831cc85bfdd971c4a11a7ee306a035582f0eb33e9ff95da60513b65fcfb`. App-/Werkzeugdateien mit nativer Prüffassung verglichen und aus eingefrorenem Snapshot gebaut. Eine falsche Archiv-Zielbezeichnung im lokalen Übertragungsaufruf vor dem erfolgreichen Staging korrigiert; aktiven Dienst dabei nicht verändert |
| Vollständiger Gerätelauf | Bisherigen Dienst geordnet gestoppt; ein dauerhafter Prozess spielt die drei verschiedenen Dateien bis zum echten Ende, jeweils mit einer Pause/Fortsetzen und zeitgesteuertem Ausblenden der Leiste. Renderzähler genau 450/764/991, entsprechend den Eingabebildzahlen; je 0 Sink-Drops, keine Decoder-Drop-/ERROR-Meldung. Richtige Auswahlen 0/1/2 und Rückkehr protokolliert. 80,233 s, Exit 0, kein eigener Testprozess übrig; vorheriger Dienst anschließend wieder gestartet |
| Ressourcen/Beobachtung | Peak-Prozess-RSS 73.908 KiB (ca. 72,2 MiB; keine vollständige GPU-/Kernelmessung), maximal 53,556 °C, Throttling vor/nach 0x0. Neun bekannte V4L2-Startwarnungen. Nutzer bestätigt drei unterschiedliche korrekte Inhalte am Monitor; kein hörbarer Ton oder A/V damit abgenommen |
| Dienstupdate | Vorschau mit drei getrennten Argumenten geprüft. Danach Version 0.1.4 atomar über den bestätigten aktiven Versionslink aktiviert; tatsächliche PID-Executable und Versionsabfrage stimmen, Grafikbereitschaft gemeldet. Dienst active/running/enabled, Linger=yes und NRestarts=0; Vorgängerversion 0.1.2 samt Medienreferenz erhalten. Bestehender Autostart übernommen; kein zusätzlicher Neustart für diese Medienerweiterung durchgeführt |
| Grenzen | Vorbereitet sind H.264-Testkopien; dies belegt weder native HEVC-/4K-Wiedergabe noch hörbare Tonausgabe. Originale bleiben unverändert und außerhalb von Git. HDMI-Ton/A-V, CEC und tatsächliche Darstellung am Samsung-TV folgen gesondert |

## 30. HDMI-Stereoton am Samsung-TV

Prüfstand `0.1.5`, 20.12.2026, Basis `4ffcd73` plus Arbeitsbaum. Ausgangsinstallation `0.1.4`; Nutzer bestätigt Bild, Start/Pause und Escape am TV, meldet jedoch keinen Ton bei allen drei Dateien. Diese Beobachtung bestätigt die Bedienung am TV, keine Hör-/A/V-Abnahme.

| Prüfung | Ergebnis |
| --- | --- |
| Ursache / H1 | Bisheriger Audiozweig ausdrücklich queue/fakesink. TV-ELD meldet SAMSUNG, LPCM-Stereo mit 48 kHz; zweiter HDMI-Port nicht verbunden. Benutzer hat Audiozugriff; alsasink, AAC-Decoder/-Parser, Konverter und Resampler vorhanden. Keine Pakete oder Lautstärkeeinstellungen verändert |
| Implementierung | AAC → PCM mit 48 kHz/16 Bit/Stereo über ALSA-HDMI in derselben Pipeline wie Hardwarevideo. Ausgabe anhand gemeldeter HDMI-Empfänger und stabiler Kartenkennung; Kopfhörer ausgeschlossen, kein stilles Verwerfen bei Ausgangsfehler. Ohne geeigneten Empfänger weiterhin ausdrücklich angezeigter Bildtest; mehrdeutige Empfänger werden abgewiesen |
| Native Prüfungen | Format und Clippy ohne/mit GUI bestanden. 32 Rust-Tests ohne GUI, 38 mit GUI und 24 Python-Tests bestanden. Neue Fälle prüfen fehlende/inkompatible ELD-Daten, Stereo-LPCM/48 kHz, stabile Kartenkennung trotz wechselnder Nummern, Ausschluss von Kopfhörern und mehrdeutige Empfänger. Releasebuild und Versionsabfrage korrekt |
| Quell-/Binärnachweis | Eingefrorener Quellstand SHA256 `9b6996d1f747787bf8506e4da5ca897d496dbb03accc18799ea4aaa2088ddc5c`, Binärdatei SHA256 `19dd522cd5e138cacf47445681ad2ef5ccc5e3f434ac7a9126ad3668c3670ee7`; App-/Installationsquellen mit nativer Prüffassung verglichen |
| Drei Dateien / H1 | Reale gemeinsame A/V-Pipeline spielt alle Dateien vollständig bis EOS: 450/764/991 Videobilder, je 0 Sink-Drops, je eine Pause/Fortsetzen. Am ALSA-Eingang 720.001/1.221.632/1.585.152 Stereo-Sampleframes gezählt. HDMI-Gerät in 262 Abtastungen RUNNING, zwei Kanäle/48 kHz; ALSA-HDMI-Plugin verwendet IEC958_SUBFRAME_LE. Diese Datenflussmessung ersetzt keine Hörprüfung |
| Ressourcen / Logs | 80,674 s, Exit 0, kein eigener Testprozess übrig, Peak-RSS 113.192 KiB (ca. 110,5 MiB), maximal 51,121 °C, Throttling vor/nach 0x0. 18 WARN-Zeilen: neun bekannte V4L2-Startwarnungen und neun ALSA-Meldungen bei der nicht erfolgreichen zusätzlichen IEC958-Parameterprobe; tatsächliches PCM-Gerät erfolgreich geöffnet und laufend. Keine GStreamer-ERROR-/Decoder-Drop-Meldung |
| Bedienregression / H3 | Zusätzlich zwei Ein-Datei-Zyklen mit Ton: Pause/Fortsetzen, Sprung/Stopp und vollständiges Filmende mit erhaltener Auswahl. 22,099 s, Exit 0, keine Sink-Drops; Audio-Samples in beiden Zyklen vorhanden. Vorherigen Dienst nach jedem Test wiederhergestellt |
| Geräte-/Dienstnachweis | Version 0.1.5 über vorhandenen geschützten Installer mit allen drei Videos aktiviert; tatsächliche PID-Executable, Versionsabfrage und Grafikbereitschaft bestätigt. Dienst active/running/enabled, Linger=yes und NRestarts=0. Vorgängerversion 0.1.4 sowie ältere Rückfallversion erhalten, Medien unverändert; kein erneuter Pi-Neustart |
| Hörprüfung / Grenzen | Noch offen. Tatsächlich gehörten Ton und A/V-Synchronität getrennt von PCM-Datenfluss nachweisen. CEC, Surround, Passthrough und weitere Codecs nicht abgenommen |

Nachtrag zum installierten Stand `0.1.5`: Nutzer bestätigt „ja ton ist da“. Hörbarer HDMI-Ton damit belegt; eine detaillierte A/V-Synchronitätsprüfung wurde nicht ausdrücklich bestätigt und bleibt offen.

## 31. CEC-Fernbedienungseingabe

Prüfstand `0.1.6`, 20.12.2026, Basis `8327c17` plus Arbeitsbaum. Auftrag: nach bestätigtem HDMI-Ton mit dem nächsten Schritt fortfahren; H2/CEC03 der Roadmap. Ausgangsinstallation `0.1.5` bleibt bis zu bestandenen Kandidatenprüfungen erhalten.

| Prüfung | Ergebnis |
| --- | --- |
| Hardware / H2 | vc4-CEC-Adapter mit RC-Support, Zugriff ohne Root und Zuordnung zum aktiven DRM-Anschluss erfasst. Passendes Kernel-evdev-Gerät vorhanden; anderer HDMI-Anschluss ohne gültige physische Adresse. cec-ctl 1.30.1 vorhanden. Einmalige Wiedergabegeräte-Anmeldung mit OSD-Name JellyBox und RC-Passthrough erfolgreich; keine Wake-/Standby-/Active-Source-Kommandos |
| Gerätekontext / Rückmeldung | Nutzer klärt während der Diagnose: Pi hängt wieder direkt am Monitor. HDMI-Empfängerdaten weichen vom Samsung ab und enthalten keinen Namen. Begrenzte CEC-Abfragen für Powerstatus/OSD-Namen erhalten kein ACK/keine Antwort; dies ist keine fehlgeschlagene Samsung-Prüfung. Der Diagnose-Exitcode allein wäre irreführend; kein TV-Zustand und keine funktionierende Fernbedienung daraus abgeleitet |
| Implementierung | Hintergrund-Anmeldung mit begrenzter Laufzeit und Abbruch, Auswahl nach tatsächlichem DRM-Anschluss, exklusives CEC-Eingabegerät plus vorhandene USB-Tastatur. Kein zusätzlicher Rohpaket-Empfänger. Portable Codes für Richtungen, OK/Select, Back/Exit, Play/Pause mit Wiederholung nur für Richtungen |
| Native Prüfungen | Format und Clippy ohne/mit GUI bestanden. 34 Kern-/41 GUI-Rusttests und 24 Python-Tests erfolgreich, Releasebuild/Version korrekt. Neue Tests für Codes, Loslassen, doppelte Druckmeldungen, gehaltene Richtungen, ignorierte Power-/Lautstärketasten sowie passenden DRM-Anschluss/gültige Adresse. Erster Compilerlauf wies eine überlappende Geräteausleihe beim Trennen zurück; vor Aktivierung korrigiert. Clippy-Typdarstellung anschließend korrigiert. GUI nach angepasstem Hinweis bei fehlender USB-Tastatur erneut vollständig geprüft |
| Kandidat | Eingefrorener Code-SHA256 `d880fda90cd5f36a4c1b8fe104f34458bfa795c5743be7019555b44e9ec624ea`, Binär-SHA256 `8678ef6cafb238893b73fb42a1724846049e8db4ef94015fb5eaec4c635f2938`. Finale App-/Installationsquellen mit der nativen Prüffassung verglichen und separat gebaut |
| Monitor-Regression | Eigene CEC-Testanmeldung nach Besitzprüfung gelöscht; Kandidat meldet sich selbst an, öffnet das zugeordnete Eingabegerät und protokolliert gültige Wiedergabeadresse mit RC-Passthrough. Drei volle Videoläufe mit je einer Pause/Fortsetzen und Rückkehr: 450/764/991 Bilder, je 0 Sink-Drops; 80,322 s/Exit 0. Peak-RSS 74.068 KiB, maximal 52,582 °C, Throttling vor/nach 0x0, neun bekannte V4L2-Warnungen, keine ERROR-Meldung oder übriger Testprozess. Am namenlosen Monitor erwarteter Bildtest-Fallback, keine Audio-Samples; kein neuer Ton- oder TV-Fernbedienungsnachweis |
| H2 / CEC03 | Bis zum erneuten Anschluss an den TV offen: Pfeile, OK, Zurück je zehnmal sowie gehaltene Richtung und verfügbare Play/Pause-Taste. Genaue TV-Modell-/Firmwareangabe, möglicher Zwischenweg beim TV und Anynet+-Status noch nicht bestätigt |
| Geräte-/Dienstnachweis | Nach Monitor-Regression vorherige 0.1.5 wiederhergestellt, anschließend 0.1.6 über geschützten Installer mit allen drei Videos aktiviert. Dienst active/running/enabled, Linger=yes und NRestarts=0; tatsächliche PID-Binärdatei, Grafikbereitschaft und CEC-Eingabegerät bestätigt. 0.1.5 und Medien erhalten; kein erneuter Neustart oder OS-/Paket-/SSH-Eingriff |
| Grenzen | Keine vollständige CEC01–CEC07-/P2-Abnahme. TV-Wake/Standby, Quellensteuerung, Kabel-/Portwechsel, vollständiger App-Langzeitlauf und detaillierte A/V-Synchronität separat offen |

## 32. WLAN und Jellyfin-Serverzugang

Prüfstand `0.1.7`, 20.12.2026, Basis `8327c17` plus vorhandener CEC-Arbeitsbaum. Nutzer verschiebt CEC ausdrücklich, priorisiert WLAN für den TV-Standort und die Jellyfin-Anbindung. Ausgangsinstallation `0.1.6`; keine M1-Restprüfung als bestanden umgewertet.

| Prüfung | Ergebnis |
| --- | --- |
| WLAN-Voraussetzung | Adapter vorhanden, zunächst soft-blockiert und Land nicht gesetzt. NetworkManager/nmcli vorhanden, Einrichtung benötigt lokale sudo-Eingabe. Nutzer bestätigt Land DE und Ziel-SSID; Passwort ausschließlich in NetworkManager eingegeben, nicht ausgelesen |
| Einrichtung | Erster Versuch fand direkt nach Funkfreigabe noch keinen Scan-Eintrag. Helfer um begrenztes Warten auf Scanbereitschaft/Ziel-SSID korrigiert, Syntax und Verweigerung ohne sudo geprüft. Nutzer richtet Verbindung erfolgreich ein; Autoconnect und WLAN-Adresse nachgewiesen. LAN-Konfiguration erhalten |
| WLAN-Geräteversuch | SSH zur WLAN-Adresse mit strikt bekanntem Pi-Hostschlüssel und Interface-gebundener HTTP-Zugriff auf Jellyfin zunächst mit LAN aktiv erfolgreich. Erster Test nach LAN-Abzug: Windows-SSH/ARP nicht erreichbar; LAN zur Diagnose wieder angeschlossen. NetworkManager zeigt keinen Abbruch der Funkverbindung. Zweiter begrenzter Hintergrundlauf: neun Messpunkte mit eth0 DOWN, jeweils Gateway-Ping, Windows-PC-Ping und an wlan0 gebundener Jellyfin-Abruf erfolgreich. Damit WLAN-Paketweg ohne LAN belegt; Ursache des ersten SSH-Timeouts und erneuter SSH-Nachweis ohne LAN separat offen |
| Server ohne Anmeldung | Standard-Discovery findet einen Jellyfin-Server; öffentliche Serverkennung passt, Version 10.11.8, Quick Connect aktiv. Nutzer bestätigt die Adresse. HTTP-Transport vor Anmeldung erklärt. Öffentliches OpenAPI-Dokument liefert 500, ältere Swagger-Adresse 404; reguläre öffentliche Info-/Quick-Connect-Abfragen funktionieren |
| Implementierung / M2 | Discovery, manuelle URL, Quick Connect, Benutzer-/Bibliotheksnachweis und private Sitzung mit Wiederverwendung; begrenzter Hintergrundauftrag und Abbruch. Lokale Bildtests als Rückfall, CEC-Abnahme verschoben. Keine Servermedien-Wiedergabe daraus abgeleitet |
| Native API-Prüfungen | Format und Clippy mit Feature jellyfin bestanden; 40 Rust-Tests einschließlich HTTP-Dialog mit Reverse-Proxy-Pfad und älterer GET-Initiierung, authentisierter Bibliothek und Sitzungserneuerung. Tests verhindern Tokenversand vor Server-ID-Abgleich, folgen keiner Weiterleitung, behandeln deaktiviertes Quick Connect, kaputte Antworten, Codeablauf und 401; Speicherung 0600, Ersatz und stabile Gerätekennung sowie Discovery-Deduplizierung geprüft. Nur synthetische Laufzeitgeheimnisse in isolierten Loopback-Tests. Echte Diagnose mit neuem Rust-Client bestätigt öffentliche Info/Quick Connect und Discovery am vorhandenen Server |
| Native GUI-Prüfungen | Format und Clippy ohne/mit GUI bestanden. 48 Rust-Tests mit GUI, 34 für M0 und 26 Python-Tests erfolgreich, Releasebuild und Versionsabfrage korrekt. Zusätzliche Regression für dieselbe Serverkennung unter geänderter Adresse und modernen UserViews-Pfad. Clippy wies zunächst die Größe des Verbindungsevents zurück; vor Aktivierung durch Box korrigiert, keine Warnung unterdrückt |
| Kandidat | Code-SHA256 `72f02b9f227803597acaec6c887fceba9e188e9e11cc31a241d4b42d0670ba14`, Binär-SHA256 `edf5d3650a161d120b9bc159581955562b4fa44025f2f7f83d8e316222896343`. App-/Werkzeugdateien mit nativer Prüffassung verglichen und aus eingefrorenem Snapshot gebaut. HTTP-/TLS-Abhängigkeiten erstmalig im Release-Profil gebaut; keine OS-Paketinstallation |
| Monitor-Regression | Drei vollständige lokale Videos mit je Pause/Fortsetzen und Rückkehr: 450/764/991 Bilder, je 0 Sink-Drops; 80,565 s/Exit 0. Peak-RSS 81.516 KiB, maximal 59,887 °C, Throttling vor/nach 0x0, neun bekannte V4L2-Warnungen, keine ERROR-Meldung oder übriger Testprozess. Erwarteter Bildtest ohne Ton am Monitor. Bisherigen Dienst danach wiederhergestellt |
| Dienst | Vorschau/Unit mit drei Medien, Jellyfin-Modus und privatem Sitzungspfad geprüft. Version 0.1.7 aktiviert, richtige PID-Binärdatei und Quellnachweis verifiziert. Dienst active/running/enabled, Linger=yes und NRestarts=0; Vorgängerversion 0.1.6 samt Medien unverändert. Kein neuer Pi-Neustart, keine SSH-/OS-/Releaseaktion |
| Echte Anmeldung | Nutzer bestätigt „Jellyfin verbunden“ mit Benutzer und Bibliotheken nach Quick-Connect-Freigabe. App protokolliert vier echte Bibliotheken. Sitzungsdatei auf dem Pi: nur Besitzerzugriff, richtige Serverkennung und nicht leere Account-/Tokenfelder maschinell geprüft; keine Token oder Benutzerkennung ausgegeben/übertragen |
| Sitzungswiederverwendung | Benutzerdienst kontrolliert neu gestartet: neue PID verbindet sich ohne neue Quick-Connect-Freigabe automatisch und lädt erneut vier Bibliotheken. Token, Benutzer-/Server-/Gerätekennung bleiben identisch, Datei weiter nur für Besitzer lesbar. Dienstneustart belegt; kein zusätzlicher OS-Neustart |
| Grenzen | Erster Serverzugang mit vorhandener Adresse, Quick Connect und Sitzung abgenommen; vollständige TV-/Einrichtungsbedienung und weitere Fehlerszenarien nicht vollständig am echten Server geprüft. SSH ohne LAN nach erstem Timeout separat offen, WLAN-Serverzugriff ohne LAN belegt. CEC verschoben. Keine echten Servermedien abgespielt, kein M3-/Streamingnachweis |

## 33. Echte Jellyfin-Medien

Prüfstand `0.1.8`, Nacht 20./21.12.2026, Basis `e16b441` plus Arbeitsbaum. Auftrag: echte Servermedien auswählen und streamen. Pi weiterhin am normalen Monitor; CEC und TV-/Tonnachtests bleiben getrennt. Umsetzung und Einschränkungen stehen in [M3](M3.md).

| Prüfung | Ergebnis |
| --- | --- |
| Bestandsaufnahme | Authentifizierte, begrenzte Inventur: 250 von 5418 Einträgen untersucht, 34 MP4/H.264/AAC-Kandidaten innerhalb der zunächst geprüften Bildgrenzen; zusätzlich Quellen mit HEVC/10 Bit und anderen Audioformaten. Ein direkt geeigneter und ein umzuwandelnder Testtitel privat auf dem Pi ausgewählt. Keine Titel, Accountkennungen, Sitzungstoken oder Streamadressen in Git übernommen |
| Implementierung | Bibliotheken, Ordner/Serien/Staffeln, 40er-Seiten, Titeldetails, direkte MP4- und progressive TS-Wiedergabe, Pause/Stopp, Sprung durch erneute Aushandlung, Online-Fortschritt und Rückweg bei Streamfehlern. Stream-URLs/Token bleiben privat, Weiterleitungen gesperrt, Zugangsdaten aus URL-Parametern entfernt |
| Native Prüfungen | Format und Clippy ohne/mit GUI bestanden; 54 reguläre GUI-Rusttests, 34 M0-Rusttests und 26 Python-Tests erfolgreich, Releasebuild und Versionsabfrage korrekt. Ein echter Medientest ist im normalen Lauf ausdrücklich ignoriert und anschließend für zwei echte Profile gezielt ausgeführt. Neue Loopback-Prüfungen decken Seitengrenze, ungültige IDs, Geräteprofil, Startposition, sichere Streamadressen sowie geordnete Start-/Fortschritts-/Stoppmeldungen ab |
| Vorbefunde / Korrektur | Erster HTTP-Lauf scheiterte am numerisch gesetzten Soup-Enum; typgerecht korrigiert. Danach früher Streamabbruch: deaktivierte Wiederholungen und konkurrierende HEAD-/GET-Anfragen beim Puffer vor qtdemux eingegrenzt. Mit begrenzten Wiederholungen sowie Video-/Audiopuffern hinter dem Demultiplexer korrigiert und erneut vollständig geprüft. Keine dieser Prüffassungen aktiviert |
| Echter MP4-Decoderlauf | Direktes HTTP-MP4 mit v4l2h264dec: erstes Bild nach 201 ms, 160 Bilder ohne Sink-Drops, je eine Pause/Fortsetzen, 0 Pufferunterbrechungen; Prozess-CPU im Mittel ca. 4,9 %, Peak-RSS 44.392 KiB im Test ohne KMS-Oberfläche. Neuer Stream bei 30 s: weitere 80 Bilder ohne Drops, Position danach 32 s. Gesamtlauf 11,824 s/Exit 0; Serverposition unverändert |
| Echter Umwandlungslauf | HEVC-Quelle über Jellyfin als HTTP-TS/H.264: erstes Bild nach 1527 ms, 160 Bilder ohne Sink-Drops, je eine Pause/Fortsetzen, 1 registriertes Pufferereignis nach den ersten Frames; Prozess-CPU im Mittel ca. 4,6 %, Peak-RSS 32.636 KiB ohne KMS-Oberfläche. Neuer Stream bei 30 s: weitere 80 Bilder ohne Drops, Position danach 34 s. Gesamtlauf 22,223 s/Exit 0; Serverposition unverändert. Temperatur nach den beiden Profilen 56,965/55,017 °C, Throttling 0x0. Kein H4-Langzeit-/TV-Standortnachweis daraus abgeleitet |
| Quellkandidat | Code-SHA256 `5045b1066d6864714fe30990ec35b40b0a20f680ff38c7ec64fe6f71fd5b8f91`; Binär-SHA256 `e860451bfe6aeaa1ce1436a42443ddf393a40fea3954785612b4c7b989b75bfa`. Eingefrorene App-/Werkzeugdateien mit nativer Prüffassung verglichen; Build, Versionsabfrage und dynamische Bibliotheksauflösung bestanden. Dienst- und Nutzerabnahme folgen separat |
| Lokale Monitor-Regression | Eingefrorener Kandidat spielt drei vollständige lokale Videos mit 450/764/991 Bildern ohne Sink-Drops, jeweils Pause/Fortsetzen und Rückkehr. 80,442 s/Exit 0, Peak-RSS 81.332 KiB, maximal 58,426 °C, Throttling vor/nach 0x0, neun bekannte V4L2-Warnungen, keine ERROR-Meldung oder übrig gebliebener Testprozess. Erwarteter Bildtest ohne Ton |
| Aktivierung / Sitzung | Geschützter Installer aktiviert 0.1.8 im bestehenden Benutzerdienst; richtige PID-Binärdatei und Binärhash, enabled/active, Linger=yes und NRestarts=0 geprüft. 0.1.7 unverändert erhalten. Zusätzlicher kontrollierter Dienstneustart lädt dieselbe unveränderte private Sitzung (0600) und vier Bibliotheken ohne neuen Code. Kein OS-Neustart, keine Paket-/SSH-/Serverkonfigurationsänderung, kein Commit/Merge/Push oder Release |
| Serverrichtlinie für H5 | Tatsächlich nur lesend geprüft: MinResumePct=5, MaxResumePct=90, MinResumeDurationSeconds=300. Beim vom Nutzer gestarteten Film liegt die Mindestposition dadurch bei 252 s. Ein kurzer 15-s-Test kann die lokale Wiederaufnahme zeigen, aber keinen dauerhaften Serverfortsetzungspunkt oder Neustartabgleich nachweisen. Laufende Position/DirectPlay bereits über die echte Sessions-API beobachtet; Nutzerabnahme wird gesondert ergänzt |
| Laufender Nutzertest / offener Befund | Echte Sessions-API meldet DirectPlay, laufende Position und Pause. Erster Nutzerlauf: 4720 Bilder ohne Drops/Pufferunterbrechung, zwei Pausen/ein Fortsetzen, Stopp im pausierten Zustand. Ein folgender Wiederanlauf endet nach etwa 26 s mit 0 ausgegebenen Bildern; weiterer Start liefert 101 Bilder ohne Drops. Dieser Wiederanlauf ist vor der Sichtabnahme zu klären. Drei isolierte Demux-/Pufferproben bei 188 s ohne Hardwaredecoder laufen jeweils weiter; sie widerlegen keinen möglichen Hardware-/KMS-Zustandsfehler. Beobachtung ohne Eingriff in den laufenden Dienst; Nutzerantwort steht noch aus |
| Grenzen | H4 am TV-Standort mit Dashboard, H5 mit tatsächlichem Box-Neustart, dauerhafte Offline-Positionssicherung, H7 je Profil und Netzwerk, detaillierte A/V-/Layout-/Langzeitprüfung offen. CEC weiterhin ausdrücklich verschoben |

## 34. TV-Rückmeldung und blockierte CEC-Diagnose

21.12.2026, Fortsetzung der Nutzerprüfung des zuletzt installierten Stands `0.1.8`, Quellbasis `28d3b56`. Kein neuer App-Code oder Build; laufende Version in dieser Prüfung noch nicht erneut per SSH verifiziert. Historische Monitor-/Verschiebungsangaben in Abschnitt 31–33 bleiben ihrem damaligen Versuch zugeordnet.

| Prüfung | Ergebnis |
| --- | --- |
| TV-Bild / hörbarer Ton | Nutzer bestätigt: Videos mit Ton am TV abspielen klappt. Keine detaillierte A/V-Synchronität oder vollständige H4/H5/H7-Abnahme daraus abgeleitet |
| H2 / CEC03 | Nutzer meldet fehlende Bedienung per TV-Fernbedienung trotz aktivierter TV-Funktion. Pi laut Nutzer direkt per HDMI am TV. H2/CEC03 wieder in Prüfung, nicht bestanden; TV-Modell/Firmware und konkreter HDMI-Port weiterhin offen |
| SSH / Diagnosezugriff | Beide lokal gespeicherten LAN-/WLAN-Adressen mit BatchMode, begrenztem Verbindungsaufbau und strenger Hostprüfung versucht: jeweils Timeout vor Ausführung des lesenden Diagnoseskripts. Aktuelle Adresse angefragt; keine Aussage über CEC-Empfang oder Dienstgesundheit möglich |
| Codeprüfung | Bestehende Wiedergabegeräte-Anmeldung mit RC-Passthrough, Auswahl nach DRM-Anschluss und exklusiver evdev-Empfang nachvollzogen. Kein aktueller Bus-/Tastennachweis; noch keine Fehlerursache belegt |
| Nächste Prüfung / Grenzen | Kein Pi-Befehl ausgeführt, keine Installation oder Dienstunterbrechung. Nach wiederhergestelltem Zugriff zuerst Version/Dienst und Adapterstatus lesen, danach tatsächliche Tasteneingänge untersuchen. TV-Wake/Standby, Quellensteuerung und P2 separat offen; Wiederanlaufbefund aus Abschnitt 33 nicht durch allgemeine Wiedergabebestätigung geschlossen |

### Wieder erreichbarer Pi am Monitor

21.12.2026, 09:28 Uhr Europe/Berlin, weiterhin Prüfstand `0.1.8`. Nutzer hat den Pi wieder an Monitor und LAN angeschlossen. Zum vorherigen TV-Versuch bestätigt er HDMI3; die TV-Information zeigt laut Nutzer eine seit gestern eingeschaltete Funktion (als CEC verstanden, vom Nutzer „CSC“ genannt).

| Prüfung | Ergebnis |
| --- | --- |
| DEV01 / aktiver Stand | SSH mit bisheriger LAN-Adresse und strenger Hostprüfung erfolgreich. Aktive PID-Binärdatei zeigt auf den bekannten 0.1.8-M3-Kandidaten, Versionsabfrage und Buildnachweis stimmen mit Abschnitt 33 überein. Benutzerdienst active, NRestarts=0. LAN und WLAN UP, Adressen unverändert; gemessene MAC-Adressen ausschließlich lokal gespeichert |
| CEC-Einrichtung am Monitor | `/dev/cec0` gehört zum aktiven DRM-Anschluss 35, physische Adresse 1.0.0.0, logische Wiedergabeadresse 4, OSD-Name JellyBox und RC-Passthrough vorhanden. Dienst hält USB- und passendes CEC-Eingabegerät offen; Startprotokoll meldet CEC ready. Zweiter HDMI-Anschluss ohne gültige physische Adresse. Dies belegt die Einrichtung am Monitor, keinen TV-Tastenempfang |
| Historie / Grenze | Journal enthält nur den aktuellen Boot seit 09:19 Uhr Europe/Berlin. Vorheriger TV-Versuch nicht mehr auswertbar; im aktuellen Monitor-Boot keine protokollierte CEC-Tastenaktion. Daraus keine Aussage über den Tastenempfang am TV ableiten |
| Diagnoseablauf | Ausschließlich lesende Abfragen, kein Dienststopp oder manueller Eingabetest. Erster Diagnoseaufruf liefert die Ergebnisse, endet danach wegen einer übertragenen CR-Leerzeile mit Exit 1; Transport normalisiert und ergänzende Abfrage erfolgreich mit Exit 0. Keine Installation oder Geräte-/Systemänderung |
| Nächster Schritt | Live-Diagnose am direkt angeschlossenen TV mit erhaltener Netzwerkverbindung erforderlich. Verfügbarkeit von LAN am TV angefragt. H2/CEC03 und Fehlerursache weiter offen; eine neue Implementierung aus diesem Monitorbefund wäre nicht begründet |

### WLAN-Streaming und Zugriff ohne LAN

21.12.2026, weitere Nutzerbeobachtung zu `0.1.8`: Am TV wurde etwa 45 Minuten ausschließlich über WLAN gestreamt, ohne angeschlossenes LAN-Kabel. Anfangs kurze Aussetzer, später laut Nutzer störungsfrei. Dies ist ein H4-Teilnachweis am TV-Standort; Dashboard-/Wiedergabemodus, Messwerte, Ursache der anfänglichen Aussetzer und vollständige H4/H7-Abnahme bleiben offen.

| Prüfung | Ergebnis |
| --- | --- |
| Nutzerbericht zum Fernzugriff | Ping zur gespeicherten LAN-Adresse scheitert ohne LAN, funktioniert nach Wiederanschluss. Dies belegt keinen Fehler beim Zugriff auf die andere WLAN-Adresse; frühere eigene SSH-Timeouts auf beiden Adressen bleiben als gesonderter Befund bestehen |
| DEV01 / WLAN-Adresse bei angeschlossenem LAN | 09:33 Uhr Europe/Berlin: SSH-Verbindung gezielt zur gespeicherten WLAN-Adresse mit strenger Hostprüfung erfolgreich. LAN und WLAN UP, beide bisherigen Adressen unverändert, NetworkManager meldet WLAN verbunden. Dienst active, NRestarts=0 |
| Rückweg / Grenze | Routingabfrage zur tatsächlichen Windows-Gegenstelle mit WLAN-Quelladresse wählt bei angeschlossenem LAN trotzdem eth0. Erfolgreicher Zugriff auf die WLAN-Adresse ist daher noch kein Nachweis für SSH ausschließlich über WLAN |
| Nächster Schritt | Nutzer gebeten, nur das LAN-Kabel am eingeschalteten Pi am Monitor abzuziehen. Danach SSH zur WLAN-Adresse und tatsächliche Route erneut prüfen. Keine Remote-Netzwerkkonfiguration oder Dienständerung vorgenommen |
| DEV01 / WLAN ohne LAN | 09:34 Uhr Europe/Berlin, nach ausdrücklich bestätigtem Abziehen des LAN-Kabels: erneute SSH-Verbindung zur WLAN-Adresse mit strenger Hostprüfung erfolgreich. eth0 ohne IPv4-Adresse/Route, nur wlan0 mit IPv4 und Standardroute; Rückweg zur tatsächlichen Windows-Gegenstelle ausdrücklich über wlan0. NetworkManager verbunden, Dienst active, NRestarts=0. Fernzugriff ausschließlich über WLAN damit am Monitor nachgewiesen; keine Aussage über den früheren TV-Timeout oder andere Standorte |
| Fortsetzung am TV | Nutzer um direkten Anschluss an HDMI3 ohne LAN für die CEC-Live-Diagnose gebeten; WLAN-Adresse als verifizierten aktuellen Zugang nur lokal gespeichert. Bei erforderlichem Ausschalten geordnetes Herunterfahren angeleitet. Keine App-/OS-/Netzwerkänderung |

## 35. Menü: Ausschalten und Netzwerkadressen

Prüfstand `0.1.9`, 21.12.2026, Basis `28d3b56` plus Arbeitsbaum einschließlich der bisherigen Prüfprotokolle. Auftrag: manuelles Ausschalten im Menü und aktuelle LAN-/WLAN-IP-Adressen in der Versionszeile. Anleitung: [Menüfunktionen](MENU_SYSTEM.md).

| Prüfung | Ergebnis |
| --- | --- |
| Ausgangsstand | Pi per WLAN erreichbar, Dienst 0.1.8 active. Ausschaltfähigkeit ausschließlich lesend in einem kurzlebigen Benutzerdienst abgefragt: logind liefert `challenge`. Kein tatsächlicher Shutdown oder privilegierter Eingriff |
| Implementierung | Lokales und Jellyfin-Menü mit bestätigtem manuellem OS-Auftrag; Abbrechen vorausgewählt, keine mehrfachen Bestätigungsaktionen im beschäftigten Zustand. Systemabfragen im Hintergrund mit Fristen. Footer mit zentraler Version und regelmäßig neu ermittelten LAN-/WLAN-IPv4-Daten, getrennten Zuständen für getrennt/ohne IPv4/nicht verfügbar |
| Richtlinie / lokal | Konkrete generierte JavaScript-Regel mit synthetischen polkit-Subjekten ausgeführt: nur gewählter Benutzer in jellybox.service und genau zwei Power-off-Aktionen erlaubt. Andere Benutzer, andere Units, Systemdienst, ähnlich benannte Units, Neustart, Inhibitor-Umgehung und verschwundener Prozess nicht freigegeben. Keine Installation oder echter Shutdown durch diese Prüfung |
| Vorbefund / Darstellung und Transfer | Erster Software-Render zeigt beschnittene 720p-Ansicht und veraltete UI-Details nach reinem Slint-Dateiwechsel. Explizite Buildabhängigkeiten für Menüdatei und Laufzeitlogo ergänzt; feste Fensterabmessungen durch bevorzugte Maße mit frei skalierbarer Mindestgröße ersetzt. Nachtest zeigt außerdem Zeitstempel null im lokalen Quellarchiv: wiederverwendetes Cargo-Prüfverzeichnis erkennt dadurch Änderungen nicht zuverlässig. Archivzeiten und Aktualisierung der übertragenen Dateizeiten vor Cargo korrigiert, tatsächlichen Neuaufbau erneut gestartet. Kein betroffener Kandidat aktiviert |
| Native Prüfungen | Nach Korrektur des Archivzeitstempels: Formatprüfung aller Rust-Quellen, Clippy ohne und mit GUI, 36 M0-/58 reguläre GUI-Rusttests sowie Releasebuild und Versionsabfrage bestanden. Zusätzlicher Software-Render ausdrücklich ausgeführt: sechs Ansichten (lokal/Jellyfin/Bestätigung bei 1080p und 720p), vollständig geprüft, kein Beschnitt mehr. 48 Python-Tests: 45 bestanden, drei Image-Prüfungen wegen fehlendem mtools/xz übersprungen; vier Richtlinientests enthalten. Echter HTTP-Hardwaretest im regulären GUI-Lauf weiterhin ignoriert, da Playercode unverändert und in diesem Paket nicht erneut separat ausgeführt |
| Quellkandidat | Code-SHA256 `4314c896545e50c1e6e80788f8d1d401e8aa337c9dc8bcea932bf681cd6d0c52`, Binär-SHA256 `8ccf728a869074e4c1d6211985a3a8993c2191f63163a059fd66b29937af5830`. Genau das nativ geprüfte Artefakt kopiert; eingefrorene App-/Werkzeugquellen byteweise mit Prüffassung verglichen. Version 0.1.8 unverändert erhalten |
| H3-Teilprüfung / echter Menüpfad | Geordneter Stopp des bisherigen Diensts, Kandidat auf realem KMS-Ausgang mit künstlich geschriebenen evdev-Tastenereignissen: Default-Abbrechen und Zurück brechen ab, genau eine bewusste Bestätigung, logind-Verweigerung bleibt bedienbar, anschließende lokale Wiedergabe mit 74 Bildern ohne Sink-Drops, je Pause/Fortsetzen und regulärer App-Stopp (Exit 0). Kein echter Shutdown, keine physische USB-/CEC-Nutzerabnahme aus künstlicher Eingabe abgeleitet |
| Lokale Video-Regression | Drei volle Videos auf dem Monitor: 450/764/991 Bilder ohne Sink-Drops, je Pause/Fortsetzen und Rückkehr. 80,421 s, Exit 0, Peak-RSS 81.616 KiB, maximal 58,913 °C, Throttling vor/nach 0x0, neun bekannte V4L2-Warnungen, keine ERROR-Meldung oder übriger Testprozess. Erwarteter Bildtest ohne Ton. Vorherigen Dienst anschließend wiederhergestellt |
| DEV04 / Aktivierung | 10:16 Uhr Europe/Berlin: 0.1.9 über geschützten Installer im bestehenden Benutzerdienst aktiviert. Tatsächliche PID-Binärdatei, Versionsabfrage und Hash, enabled/active und NRestarts=0 geprüft. Unveränderte private Sitzung (0600) lädt dieselben vier Bibliotheken. Netzwerkzeile wird aktualisiert; nur WLAN mit IPv4, LAN abgezogen. Vorherige Version 0.1.8 samt Medien erhalten. Kein OS-Neustart, keine Paket-/SSH-/Netzwerkkonfiguration oder Veröffentlichung |
| Ausschaltfreigabe vor Nutzerinstallation | Am aktiven GUI-Prozess ausschließlich lesend geprüft: Power-off, Power-off-multiple-sessions und Ignore-inhibit jeweils nicht autorisiert. Konkrete geprüfte Regel vorbereitet; Nutzer um lokale Installation mit eigenem sudo gebeten. Keine Regel durch Codex installiert und kein echter Shutdown ausgelöst. Berechtigungsabfrage nach Nutzerausführung sowie Halt-/Wiederanlaufnachweis offen |
| Nutzerabnahme | Nutzer bestätigt für 0.1.9: Ausschalten funktioniert, Systemberechtigung eingetragen, IP-Adressen-Anzeige funktioniert. Manuelle Ausschaltfunktion und sichtbare IP-Zeile damit als beobachtet abgenommen; kein spezieller physischer LAN-Wechsel oder vollständiger 720p-/TV-/Fokusablauf aus der allgemeinen Bestätigung abgeleitet |
| DEV01 / DEV04 / neuer Boot | Anschließend per WLAN mit strenger Hostprüfung erreichbar. Andere Bootkennung als vor dem Ausschaltversuch; aktive PID-Binärdatei und Hash entsprechen weiterhin 0.1.9. Benutzerdienst enabled/active, NRestarts=0, UI bereit und Netzwerkzeile aktualisiert. Beginn und Art des manuellen Wiedereinschaltens nicht separat beobachtet; neuer OS-Boot und App-Autostart maschinell belegt |
| Nachprüfung der Ausschaltrechte | Am tatsächlich aktiven GUI-Prozess Power-off und Power-off-multiple-sessions autorisiert, Power-off-ignore-inhibit nicht autorisiert. Ausschaltfunktion vom Nutzer betätigt; Codex führt keinen weiteren Shutdown, Dienstwechsel oder privilegierten Eingriff aus |
| Folgebefund Jellyfin / Grenze | Erster Verbindungsauftrag nach dem neuen Boot fehlgeschlagen; später im selben Boot wieder vier Bibliotheken verbunden. Private Sitzungsdatei vorhanden und 0600, Hash unterscheidet sich vom Vergleich vor Aktivierung. Ursache der Änderung und eventuelle Nutzerinteraktion nicht ermittelt; weder identische Sitzung noch automatische fehlerfreie Wiederverbindung nach Boot oder H5-Abnahme daraus abgeleitet |
| Offene Geräteabnahme | Spezifischer physischer LAN-Wechsel, vollständiger Fokus-/TV-/720p-Ablauf und allgemeine M1-/M3-Abnahmen bleiben offen. CEC weiter eigenständig offen; kein externer Halt-/Relais-/P4-/Full-Shutdown-Nachweis |

## 36. GUI-Verbesserungen

Auftrag vom 21.12.2026: [fünf GUI-Punkte](GUI_IMPROVEMENTS.md), jeweils eigene Version und eigener lokaler Commit. Ausgangsinstallation 0.1.9 bleibt bis zum geprüften Gesamtstand erhalten. CEC ausdrücklich zurückgestellt; keine Zwischenabnahme angefordert.

| ID / Version | Änderung | Prüfstand |
| --- | --- | --- |
| GUI01 / 0.1.10 | Direkt nach der Anmeldung in die Bibliotheken | Format/Clippy ohne und mit GUI; 36 M0-/ 60 GUI-Rusttests, zusätzlicher Software-Render bei 1080p/720p, Releasebuild und Python-Prüfungen bestanden. Drei Image-Tests mangels mtools/xz übersprungen. Echter KMS-Menüablauf mit künstlicher evdev-Eingabe bestanden, Vorgängerdienst wiederhergestellt. Code `05723ee34113`, Binärhash `21080c80caac`. Kandidat noch nicht aktiviert; Nutzer prüft Gesamtstand am Ende |
| GUI02 / 0.1.11 | Einheitliche Kopfzeile und Navigationspfad | Format/Clippy ohne und mit GUI; 36 M0-/ 61 GUI-Rusttests, zusätzlicher Software-Render bei 1080p/720p, Releasebuild und Python-Prüfungen bestanden. Drei Image-Tests mangels mtools/xz übersprungen. Echter KMS-Menüablauf mit künstlicher evdev-Eingabe bestanden, Vorgängerdienst wiederhergestellt. Code `80da2de81e9e`, Binärhash `85d0e96ce9b5`. Kandidat noch nicht aktiviert; Nutzer prüft Gesamtstand am Ende |
| GUI03 / 0.1.12 | Übersichtlichere Titelliste | Format/Clippy ohne und mit GUI; 36 M0-/ 62 GUI-Rusttests, zusätzlicher Software-Render bei 1080p/720p, Releasebuild und Python-Prüfungen bestanden. Drei Image-Tests mangels mtools/xz übersprungen. Echter KMS-Menüablauf mit künstlicher evdev-Eingabe bestanden, Vorgängerdienst wiederhergestellt. Code `f6d4d2190439`, Binärhash `432939975080`. Kandidat noch nicht aktiviert; Nutzer prüft Gesamtstand am Ende |
| GUI04 / 0.1.13 | Strukturierte Detailansicht mit hervorgehobener Wiedergabe | Format/Clippy ohne und mit GUI; 36 M0-/ 63 GUI-Rusttests, zusätzlicher Software-Render bei 1080p/720p, Releasebuild und Python-Prüfungen bestanden. Drei Image-Tests mangels mtools/xz übersprungen. Echter KMS-Menüablauf mit künstlicher evdev-Eingabe bestanden, Vorgängerdienst wiederhergestellt. Code `6c1381a9c5e1`, Binärhash `c79f5092b514`. Kandidat noch nicht aktiviert; Nutzer prüft Gesamtstand am Ende |
| GUI05 / 0.1.14 | Einheitliche Bedien-, Lade- und Fehlerhinweise | Format/Clippy ohne und mit GUI; 36 M0-/ 64 GUI-Rusttests, zusätzlicher Software-Render bei 1080p/720p, Releasebuild und Python-Prüfungen bestanden. Drei Image-Tests mangels mtools/xz übersprungen. Echter KMS-Menüablauf mit künstlicher evdev-Eingabe bestanden, Vorgängerdienst wiederhergestellt. Code `db5afb94de93`, Binärhash `ad740905f2f9`. Optimierten Gesamtstand anschließend erneut am KMS-Menü und mit drei Videos geprüft und aktiviert; siehe Abschlussnachweis und Profilnachtrag unten |

### Aktivierung des GUI-Gesamtstands

Aktiviert: /home/rene/jellybox/releases/0.1.14-gui-db5afb94de93-release, Code db5afb94de93, Binaerhash ad740905f2f9. Tatsaechliche Prozessdatei und Hash, enabled/active, NRestarts=0, direkter Bibliotheksstart und Netzwerkzeile nachgewiesen. Vorherigen Stand 0.1.9 unveraendert erhalten; private Sitzung identisch und 0600. Vorhandene Power-off-Rechte fuer den Dienst bestaetigt, Ignore-inhibit bleibt gesperrt. Keine OS-/Paket-/SSH-/Berechtigungsaenderung, kein Shutdown, Push, Tag oder Release.

Drei volle lokale Hardwarevideos 450/764/991 Bilder ohne Drops, 80.361 s/Exit 0; Peak-RSS 82012 KiB, maximal 54.530 Grad C, throttled=0x0. Neun bekannte V4L2-Warnungen; Monitor-Bildtest ohne hoerbare Tonabnahme. Die letzte OS-Neustartabnahme gehört weiterhin zu 0.1.9; für den neuen GUI-Gesamtstand ist keine neue Nutzerabnahme behauptet. Alle fünf GUI-Punkte warten auf die gemeinsame Sichtprüfung. CEC ist zurückgestellt; bestehende H4/H5/H7-, A/V- und vollständige TV-/USB-Nachweise bleiben offen.

### Nachtrag zur Zuordnung der Buildprofile

Die abschließende Hashkontrolle zeigte, dass der nachgelagerte Cargo-Layouttest die Datei im Release-Buildordner durch das bereits gebaute Testprofil mit Projektcrate `opt-level=0` ersetzte. Deshalb waren die getrennten Zwischenkandidaten 0.1.10–0.1.13 und der erste 0.1.14-Kandidat trotz zuvor erfolgreichem optimiertem Build Testprofil-Artefakte. Die gegenteilige Profilzuordnung in ihren ursprünglichen BUILD-Metadaten und Timeline-Einträgen war falsch; Binärhashes, Quellstände und tatsächlich bestandene Funktionstests bleiben gültig. Diese Kandidaten wurden nicht aktiviert. Der finale 0.1.14-Releasebuild wurde nach allen Tests erneut mit regulärem `opt-level=1` erstellt, anhand seines abweichenden Hashes getrennt eingefroren und nochmals am KMS-Menü sowie mit allen drei Videos geprüft. Nur diese eindeutig zugeordnete Binärdatei ist aktiviert.

## 37. Video-Seitenverhältnis

Nutzerauftrag: verzogene Videos korrigieren, eigene Version 0.1.15. Ausgangsinstallation ist der aktivierte GUI-Gesamtstand 0.1.14; Nutzerabnahme des neuen Fixes und übrige TV-/CEC-/A/V-Nachtests bleiben getrennt.

| ID | Prüfung | Stand |
| --- | --- | --- |
| AR01 | Originales Pixel-Seitenverhältnis vor/nach dem bestätigten V4L2-Decoder vergleichen | Reproduziert: synthetisches PAL 720×576 mit 16:15 (4:3) beziehungsweise 64:45 (16:9) wird am Decoder zu 1:1. Hochkant und Breitbild mit 1:1 bleiben unverändert |
| AR02 | Metadatenkorrektur und Pufferlebensdauer | Vier native Regressionstests bestanden: PAR-Erhalt, fehlende/ungültige Angaben, unveränderter geteilter Pixelspeicher samt Parent-Referenz und erhaltener vorhandener Beschnitt. Format/Clippy ohne und mit GUI; 36 M0-/ 68 reguläre GUI-Rusttests bestanden |
| AR03 | Tatsächliche DRM-Quell- und Zielrechtecke | Fünf vollständige Hardwareclips bestanden, je 100 Bilder ohne Drops; Rechtecke siehe Tabelle. Ausgangsinstallation zeigte bei beiden PAL-Formaten fälschlich 1350×1080 (5:4) |
| AR04 | Releasebuild und bestehende Wiedergabewege | Software-Layouts 1080p/720p, KMS-Menünavigation, HTTP-MP4 und HTTP-TS einschließlich Pause/Wiederaufnahme bestanden. Bestehende drei lokalen Videos ohne Drops; Messwerte unten. Drei vorhandene Image-Tests mangels mtools/xz übersprungen |
| AR05 | Aktivierung und Nutzersichtprüfung | Aktive Prozessdatei und Hash, unveränderte private Sitzung (0600), vier Bibliotheken, Netzwerkzeile sowie vorhandene Ausschaltrechte bestätigt. Vorheriger Stand 0.1.14 erhalten. Nutzersichtprüfung der betroffenen Videos offen |

Die Testclips werden synthetisch außerhalb von Git erzeugt. DRM-Eigenschaften werden am laufenden Bild nur gelesen. Keine Quelldatei wird umcodiert; für die Darstellung bleiben Hardwaredecoder und KMS zuständig. Die Formaterhaltung nutzt die H.264-CAPS-Ereignisse und erhält insbesondere die Speicherfeatures. Hintergrund: [GStreamer-CAPS-Probes](https://gstreamer.freedesktop.org/documentation/additional/design/probes.html) und [KMS-Ausgabe der installierten 1.26.2-Version](https://github.com/GStreamer/gstreamer/blob/1.26.2/subprojects/gst-plugins-bad/sys/kms/gstkmssink.c).

### Gemessene Bildrechtecke

Full HD 1920×1080; Werte direkt von der DRM-Videoebene gelesen. Eine Pixelabweichung beim Zentrieren/Runden ist zugelassen. Die Crop-Quellrechtecke umfassen jeweils das vollständige decodierte Bild.

| Format | Ziel x/y/Breite/Höhe | Quellgröße | Bilder / Drops |
| --- | --- | --- | --- |
| pal-4x3 | 240 / 0 / 1440 / 1080 | 720 × 576 | 100 / 0 |
| pal-16x9 | 0 / 0 / 1920 / 1080 | 720 × 576 | 100 / 0 |
| portrait | 656 / 0 / 607 / 1080 | 360 × 640 | 100 / 0 |
| wide | 0 / 140 / 1920 / 800 | 960 × 400 | 100 / 0 |
| aligned-16x9 | 0 / 0 / 1920 / 1080 | 640 × 480 | 100 / 0 |

### Artefakt und Nachweise

Aktiviert auf bestaetigtem Entwicklungs-Pi: Version 0.1.15, Code 4332e169b34c, Binaerhash 345cb5e7d3f9. Tatsaechliche Prozessdatei, enabled/active, NRestarts=0, Bibliotheksstart und Netzwerkzeile geprueft. Vorherigen Stand 0.1.14 unveraendert erhalten; private Sitzung identisch und 0600. Vorhandene Ausschaltrechte unveraendert geprueft. Keine OS-/Paket-/SSH-/Netzwerkaenderung, kein Reboot oder Shutdown, keine Veroeffentlichung.

Pi nativ: Format/Clippy ohne und mit GUI; 36 M0-/ 68 regulaere GUI-Rusttests, zusaetzlicher 1080p-/720p-Layouttest und optimierter Releasebuild bestanden. Vier Metadaten-Regressionspruefungen einschliesslich geteilter Pixelmemory und erhaltener Crop-Angaben. Fuenf vollstaendige synthetische Hardwareclips mit richtigen DRM-Quell-/Zielrechtecken und je 100 Bildern ohne Drops. Bestehende HTTP-MP4-/HTTP-TS-Pruefung mit Pause und Wiederaufnahme bestanden; Serverpositionen unveraendert. Drei bestehende lokale Videos 450/764/991 Bilder ohne Drops, 80.627 s, Peak-RSS 81812 KiB, throttled=0x0. Python-Pruefungen bestanden; drei Image-Tests mangels mtools/xz uebersprungen. Testprofil Projektcrate opt-level=0, ausgelieferter und am KMS gepruefter Releasebuild opt-level=1. Maximaltemperatur 55.017 °C; neun bekannte V4L2-Warnungen. Monitor-Bildtest ohne hörbare Tonabnahme. Die HTTP-Prüfung verwendete die bereits vorher ausgewählten echten Testmedien und veränderte keine serverseitigen Wiedergabepositionen.

HTTP-Pufferereignisse: MP4 0, TS 1; beide Profile ohne verworfene Bilder.

### Vorversuche und Entwicklungsdateien

Der erste PAR-Ansatz wurde nicht aktiviert: Der KMS-Sink verwendete die entzerrte Darstellungsgröße zugleich als Quellgröße und wies die DRM-Plane zurück. Der ergänzte Crop-Metadatenpfad trennt Quellpixel und Zielgröße. Ein vorheriger Bindings-API-Prüffehler wurde im selben offenen Änderungspaket korrigiert. Die danach ergänzten GStreamer-Video-Bindings konnten zunächst wegen fehlender Entwicklungsmetadaten nicht gebaut werden. Passende GStreamer- und ORC-Entwicklungsarchive wurden versionsgleich zur vorhandenen Laufzeit ausschließlich in einer getrennten Benutzer-Buildablage entpackt; pkg-config-Prüfung und Link gegen die vorhandenen Systembibliotheken danach erfolgreich. Keine Systempakete installiert, keine Versionsprüfung umgangen. Der vollständige finale Stand wurde erneut nativ geprüft.

### Nutzerrückmeldung nach Aktivierung

Am 21.12.2026 berichtet der Nutzer für den installierten Stand 0.1.15 (Code `4332e169b34c`, Binärhash `345cb5e7d3f9`, Commit `8f1b9f1`), dass die bei früheren Tests auffälligen Videos nun richtig dargestellt erscheinen. AR05 hat damit einen positiven Sichtprüfungs-Teilnachweis für diese Videos; keine pauschale Abnahme aller Formate, H4/H5, A/V oder CEC.

## 38. Bibliotheksansichten und Einstellungen

Auftrag: Version 0.1.16, [drei Ansichten, Spalten-/Seitengrößen und eigene Hilfe](LIBRARY_VIEWS.md). Ausgangsinstallation 0.1.15 bleibt bis zum geprüften Kandidaten erhalten.

| ID | Prüfung | Stand |
| --- | --- | --- |
| VIEW01 | Liste, Hochformatposter und Querformatkarten; 2–10 Spalten, lange Titel, fehlende Bilder und leere Seite | Nativ und in 34 Softwarebildern mit 1080p/720p geprüft; drei Ansichten, 2/4/10 Spalten, lange Titel, fehlende Bilder, leerer Ordner und 200 Titel. Nutzersichtprüfung offen |
| VIEW02 | Echte Serverlimits 25/50/100/200, Vor/Zurück, Detailrückkehr und unvollständige letzte Rasterreihe | Native API-/Rastertests und echter KMS-Menüpfad bestanden. Erste Bibliothek 2596 Titel; genau 25/50/100/200 Einträge geladen, nächste und vorherige Seite sowie Detailrückkehr geprüft |
| VIEW03 | Speichern, Verwerfen, Hilfe/Zurück, dauerhafte Einstellungen nach App-Neustart; Fehler beim Schreiben erhalten bisherigen Stand | Speichern aller Ansichten und Seitengrößen, Verwerfen über Zurück, Hilfe/Zurück und App-Neustart mit gespeicherten Werten am KMS bestanden. Native Prüfungen für Schema/Werte, ungültige Dateien und Erhalt des letzten gültigen Stands bestanden; Datei 0600 |
| VIEW04 | Bilder nur sichtbarer Ausschnitt, begrenzte Abmessungen/Bytes/Cache, Abbruch beim Verlassen, Headerauth ohne Weiterleitung | Native Bilddecoder-/Headerauth-/Weiterleitungs- und Nullwerttests bestanden; echte PNG-Bilder vom vorhandenen Server geladen. Cache maximal 33 Bilder / 10141836 Bytes; Menü-Peak-RSS 92136 KiB. Keine 200 gleichzeitigen Bildanfragen |
| VIEW05 | Keine Tastenlegenden außerhalb der Hilfe; 1080p/720p, Fokus und untere Aktionen | 34 unabhängige Softwarebilder bei 1080p/720p geprüft; Tastenlegenden auf eigener Hilfeseite. Fußzeile in den neuen Ansichten sichtbar. Fokus, Hilfe und untere Aktionen mit künstlicher evdev-Eingabe geprüft; physische Sichtprüfung offen |
| VIEW06 | Regulärer Releasebuild, Playerübergänge, geschützte Aktivierung, private Sitzung und Rückkehr | Regulärer Releasebuild opt-level=1, drei volle lokale Hardwarevideos ohne Drops, geschützte Aktivierung und unveränderte private Sitzung bestanden. Code `fc638407c318`, Binärhash `a7625bc55769`. Nutzerabnahme des neuen GUI-Stands offen |

### Nachweise zum aktivierten Stand

Aktiviert auf bestätigtem Entwicklungs-Pi: Version 0.1.16, Code fc638407c318, Binärhash a7625bc55769. Tatsächliche Prozessdatei, enabled/active, NRestarts=0, Bibliotheksstart und Netzwerkzeile geprüft. Vorherigen Stand 0.1.15 unverändert erhalten; private Sitzung identisch und 0600. Vorhandene Ausschaltrechte unverändert geprüft. Keine OS-/Paket-/SSH-/Netzwerkänderung, kein Reboot oder Shutdown, keine Veröffentlichung.

Pi nativ: Format/Clippy ohne und mit GUI; 36 M0-/ 77 reguläre GUI-Rusttests bestanden. Zusätzlicher Software-Render mit 34 Ansichten bei 1080p/720p, lange/fehlende Titelbilder, 2/4/10 Spalten und 200 synthetische Titel geprüft. 48 Pythonprüfungen, davon drei vorhandene Image-Tests mangels mtools/xz übersprungen. Testprofil Projektcrate opt-level=0; ausgelieferte App regulär release opt-level=1. Echter KMS-Menüpfad: alle Ansichten, Seitengrößen 25/50/100/200, Hilfe/Verwerfen, Seitenwechsel, Detailrückkehr und gespeicherte Auswahl nach App-Neustart bestanden. Vorhandener Server: erste Bibliothek 2596 Titel, echte Bilder geladen. Bildcache maximal 33 Bilder / 10141836 Bytes, Menü-Peak-RSS 92136 KiB. Drei volle lokale Hardwarevideos 450/764/991 Bilder ohne Drops; 81.411 s, Peak-RSS 128192 KiB, throttled=0x0. Maximaltemperatur 51.121 °C. Monitor-Bildtest ohne hörbare Tonabnahme. Die schon vorhandene private Anmeldung wurde unverändert weiterverwendet.

Nutzersichtprüfung der neuen Ansichten auf Monitor/TV offen. Künstliche Eingabe und Softwarebilder ersetzen keine physische USB-/TV-/CEC-Abnahme; CEC zurückgestellt. Keine neue hörbare Ton- oder OS-Neustartabnahme; bestehende H4/H5/H7-/A/V-Nachtests bleiben offen. Nutzer bestätigt die zuvor auffälligen Videos für 0.1.15 als nun richtig dargestellt.

### Korrekturen innerhalb des offenen Pakets

Erste native Anläufe fanden fehlende Leerzeichen bei Slint-Subtraktionen und eine uneindeutige Ganzzahl in den synthetischen Testdaten. Beide Fehler wurden korrigiert. Die erste vollständige Renderprüfung zeigte eine zu knapp bemessene neue Fußzeile; deren Höhe wurde angepasst. Unabhängige Renderbilder verwenden einen frischen Bildpuffer, damit der Vergleich verschiedener Auflösungen und Seiten keine alten Teilbilder übernimmt. Die endgültigen Quellen wurden danach vollständig neu nativ geprüft und regulär gebaut. Kein Zwischenstand wurde als aktive Version installiert.

Der lokale Videolauf meldet zusätzlich neun bekannte V4L2-Warnungen und neun ALSA-Konfigurations-/Öffnungswarnungen, bei weiterlaufender Pipeline und gezählten Audiosamples. Daraus wird keine hörbare Tonabnahme abgeleitet; Audioeinstellungen wurden in diesem GUI-Paket nicht verändert.

Ein zusätzlicher Laufzeit-Renderer-Versuch wurde verworfen: Die tatsächlichen Bilddateien enthielten Kopfzeile und Aktionen vollständig; nur der Vorschauvergleich hatte unveränderte Bereiche ausgelassen. Die Bildinhaltsprüfung ist für alle Medienansichten bestanden. Der ursprüngliche Laufzeit-Renderer bleibt erhalten. Der wiederhergestellte Quellhash `3a10933adef22dafcae0f2bd4e9698af7868646041bb570e29b4fcb46764b881` stimmt exakt mit dem Eingang des bestandenen GUI-Prüflaufs überein; dessen Format-/Clippy-/77 Rusttests und Renderprüfung wurden zugeordnet, anschließend der reguläre Releasebuild sowie Core-/Pythonprüfungen ausgeführt. Zwischenbuilds wurden gezielt abgebrochen, keiner davon aktiviert.

### Nutzerabnahme der Bibliotheksansichten

Am 21.12.2026 bestätigt der Nutzer den aktivierten Stand 0.1.16 (Commit `575565f`, Code `fc638407c318`, Binärhash `a7625bc55769`) als funktionierend, auch nach Neustart. VIEW01/VIEW03/VIEW05/VIEW06 erhalten damit die positive Nutzer-Funktions-/Sichtprüfung einschließlich Neustart. Die anschließende WLAN-Abfrage zeigt denselben aktiven Stand im aktuellen Boot und NRestarts=0. Keine vollständige H4/H5/H7-/A/V- oder CEC-Abnahme daraus ableiten.

## 39. CEC-Fernbedienung am TV

Auftrag: Version 0.1.17, Pi direkt am TV an HDMI 1, CEC laut Nutzer eingeschaltet, WLAN erreichbar. Ausgangsinstallation 0.1.16 bleibt während der Diagnose erhalten. TV-Modell/Firmware noch nicht bestätigt; konkrete Netzwerk-/Geräteadressen ausschließlich lokal.

| ID | Prüfung | Stand |
| --- | --- | --- |
| CEC17-01 | Aktiver Anschluss, Besitz, RC-Eingabe und TV-Antworten | Passender DRM-Anschluss, gültige physische Adresse und JellyBox-Wiedergabeadresse mit RC-Passthrough vorhanden. App hält USB und CEC-evdev offen; TV bestätigt On und OSD-Namen |
| CEC17-02 | Echte Fernbedienung vor/nach Quellenanmeldung | Vorher: Nutzer meldet keine Reaktion, keine CEC-Tasten im App-Log. TV meldet sich selbst als aktive CEC-Quelle. Einmalige Quellenanmeldung nach frischer On-Prüfung gesendet; Nutzer bestätigt danach sofort die Funktion. Select (352), Right (106), Down (108) und Back (174) im App-Log beobachtet |
| CEC17-03 | Richtung, OK, Zurück, Play/Pause und gehaltene Richtung ohne Doppelaktionen | Nutzer bestätigt „Fernsteuerung funktioniert soweit“ und erklärt den jetzigen Stand als ausreichend. Einzelne Zehnerserien, Haltezeit und jede Transporttaste nicht separat aufgeschlüsselt; keine weitergehende Detailabnahme daraus abgeleitet |
| CEC17-04 | Dienstneustart, TV-Quellenwechsel und erneute Verbindung ohne Übernahmeschleife | Echter Kandidat am TV: je eine Quellenanmeldung beim Start und bei expliziter Menü-Neuverbindung; nach zwölf Sekunden kein periodisches Zurückholen. Neues App-Starten ist eine neue Aktivierung. Physischer TV-Quellenwechsel, Hotplug und vollständige CEC04-Serie bleiben offen |
| CEC17-05 | Native Regression, geschützte Aktivierung und unveränderte Sitzung/Einstellungen | Native Format-/Clippy-Prüfungen, 36 Core-/ 80 GUI-Rusttests, 36 Softwarebilder und regulärer Releasebuild bestanden. KMS-Menü-/CEC-Anmeldung und drei volle Videos ohne Drops bestanden. Code `985d4b6df6c3`, Binärhash `4419f8a5d95b` aktiviert; Vorgänger, Sitzung und GUI-Einstellungen erhalten |

Monitor-Modus ist ohne CAP_NET_ADMIN am Gerät nicht erlaubt; dafür keine Rechte erweitert. Normaler Follower-Empfang mit cec-ctl funktioniert ohne Root und wird nur zur Diagnose verwendet. Der produktive Tasteneingabepfad bleibt zunächst Kernel-RC/evdev. Reine Helper-Exitcodes gelten nicht als TV-/Tastennachweis.

Die Bestätigung der Fernsteuerung erfolgte mit der aktiven Ausgangsversion 0.1.16 nach genau einer diagnostischen Quellenanmeldung. Version 0.1.17 übernimmt diesen Handshake in die App; Geräte-/Aktivierungsnachweis des neuen Artefakts folgt separat. Die bestehende Tastenzuordnung bleibt auf Nutzerwunsch unverändert.

### Nachweise zum aktivierten CEC-Stand

Aktiviert auf bestätigtem Entwicklungs-Pi am TV: Version 0.1.17, Code 985d4b6df6c3, Binärhash 4419f8a5d95b. Tatsächliche Prozessdatei, enabled/active, NRestarts=0, Bibliotheksstart, Netzwerkzeile und automatische CEC-Quellenanmeldung nachgewiesen. Vorherigen Stand 0.1.16 unverändert erhalten; private Sitzung identisch und 0600. Vorhandene Ausschaltrechte unverändert geprüft. Kein OS-/Paket-/SSH-/Netzwerkeingriff, Reboot oder Shutdown und keine Veröffentlichung.

Pi nativ: Format/Clippy ohne und mit GUI; 36 Core-/ 80 reguläre GUI-Rusttests bestanden. Neue Prüfungen für gültige eigene Adressen, frische TV-On-Antworten, explizite Neuverbindung und getrennte CEC-/Ausschaltaktion. 36 Softwarebilder bei 1080p/720p einschließlich fokussierter CEC-Einstellung geprüft. 48 Pythonprüfungen, davon drei vorhandene Image-Tests mangels mtools/xz übersprungen. Testprofil Projektcrate opt-level=0; ausgelieferte App regulär release opt-level=1. Echter KMS-Test: automatische Quellenanmeldung beim Start und exakt eine weitere nach Menüaktion; nach zwölf Sekunden keine weitere Quellenmeldung. Sitzung und Anzeigeeinstellungen unverändert. Drei volle lokale Hardwarevideos 450/764/991 Bilder ohne Drops; 81.345 s, Peak-RSS 127776 KiB, maximal 52.582 °C, throttled=0x0.

Nutzer bestätigt grundlegende Fernsteuerung nach einmaliger Quellenanmeldung bereits am Ausgangsstand 0.1.16; diese Tastenzuordnung bleibt erhalten. Neue App-Anmeldung und Menü-Neuverbindung des 0.1.17-Artefakts maschinell am TV geprüft, keine neue physische Detail-Tastenserie oder OS-Neustartabnahme behauptet. Vollständige CEC01–CEC07/P2-, TV-Wake-/Standby-, Quellenwechsel-/Hotplug- und A/V-Nachtests bleiben getrennt offen; weitere Bedienverbesserungen auf Nutzerwunsch später.

## 39. GitHub-Client-Image

Auftrag vom 21.12.2026, eigenständiger Prüfstand 0.1.18: vollständiges SD-Image
aus `main`, herunterladbar am Release, vor weiterer App-Entwicklung. Manueller
Action-Start ausdrücklich zugelassen. Getesteter Anwendungsstand 0.1.17 bleibt
am ersten Pi unverändert aktiv; Anwendungscode im neuen Paket unverändert.

Dauerhafte Nachweise zum Abschluss dieses Pakets: [Pull Request 3](https://github.com/know-how-schmiede/JellyBox/pull/3),
[Image-Workflow und seine Läufe](https://github.com/know-how-schmiede/JellyBox/actions/workflows/release-image.yml)
und [Release v0.1.18 mit Downloads](https://github.com/know-how-schmiede/JellyBox/releases/tag/v0.1.18).
Die folgenden Ergebnisse beschreiben den Stand vor der abschließenden Veröffentlichung;
der Release-Build hält seinen Main-Commit zusätzlich in `build-info.json` fest.

| Prüfung | Stand |
| --- | --- |
| REL01 / Quelle und Version | Version/Cargo/Timeline gemeinsam vorbereitet; Main-/Tag-Validierung und feste Commitweitergabe implementiert. Tatsächlicher PR/Merge und Main-Build noch offen |
| REL02 / Image | Vollständiger Client statt Bootstrap, feste verifizierte OS-Basis, native ARM64-Prüfungen und Chroot-Prüfung implementiert; echter Image-Lauf noch offen |
| REL03 / Veröffentlichung | Release-published und manueller Main-Start implementiert; Veröffentlichung nach erfolgreichen Jobs, ohne Tag-/Assetersatz. Tatsächlicher Download noch offen |
| DEV10 / Neues Gerät | Imager-Benutzer/Netzwerk, neuer privater Jellyfin-Zustand und einmaliger Benutzer-Autostart vorbereitet. Zweiter Pi, Boot, Neustart, Bild, Ton und CEC noch offen |
| Lokale Werkzeugtests | 62 Linux-Pythonfälle einschließlich echter FAT-Images bestanden. Windows-Gesamtlauf an bestehenden Unix-Rechte-/Symlinkfällen gescheitert; Linux ohne Überspringen erfolgreich. Bash-Syntax und systemd-Einheiten geprüft (NTFS-Rechtehinweise, installierte Modi explizit 0644). Neue Fälle: Erstkonfiguration, fremde Dienste erhalten, gemischte Image-Aufbewahrung, Wiederholung, abweichende Assets, gesperrter OS-Platzhalter, unterbrochenes Draft-Release und externe Prüfsummenprüfung |
| Grenzen | Kein SD-Schreiben, kein Reboot oder Dienstwechsel des vorhandenen Pi. Keine neue H1/H2/H4/H5/H7-, M4-/M5- oder Full-Shutdown-Abnahme |

Native Prüfung des isolierten 0.1.18-Quellstands `6e683b6`: Format und Clippy ohne/mit
GUI bestanden; 36 Core- und 80 reguläre GUI-Tests erfolgreich, zwei explizite
Hardware-/Sichttests wie vorgesehen nicht ausgeführt. Versionsabfrage 0.1.18.
Aktiver Dienst danach weiterhin 0.1.17, tatsächliche Prozessdatei unverändert.
Kein Menü-/Videostart des neuen Builds, kein Gerätestopp und kein Installationswechsel.
Erste Archiveinlesung begann vor Ende des SCP-Transfers und scheiterte; nach Ende
des Transfers SHA256 geprüft und dieselben Quellen erfolgreich vollständig entpackt.

CI-Nachbesserung im selben offenen Paket: Release-Profil für Core und GUI gemeinsam
verwenden, Cargo-Abhängigkeiten zwischenspeichern, Debian-Container zusätzlich per
Registry-Digest festlegen. Vorläufigen Lauf 50821184903 dafür abgebrochen; dies ist
kein fehlgeschlagener Funktionstest. Erster Lauf bleibt zur Auswertung erhalten.

Der Diagnoseversuch im Monitor-Modus scheiterte an den dafür benötigten zusätzlichen Rechten; normaler Follower-Empfang funktionierte ohne Rechteänderung. Ein erster noch nicht aktivierter nativer Prüflauf wurde für die endgültige Statusbeschriftung gezielt beendet; der endgültige Stand wurde vollständig neu geprüft. Erfolgreicher Source-Sendeaufruf, vorhandenes Eingabegerät und echte empfangene Tasten sind getrennte Nachweise. Beim Videolauf bleiben die bekannten V4L2-/ALSA-Startwarnungen von einer hörbaren Tonabnahme getrennt; die Audiokonfiguration wurde nicht verändert.

Erste GitHub-Ausführung vor Merge: [Grundsystemlauf 50819737959](https://github.com/know-how-schmiede/JellyBox/actions/runs/50819737959)
erfolgreich (55 damalige Pythonfälle, Image und Prüfsummen). Der neue vollständige
[ARM64-Lauf 50819737968](https://github.com/know-how-schmiede/JellyBox/actions/runs/50819737968)
läuft noch; daraus noch keinen Client-Image- oder Downloadnachweis ableiten.

Auswertung des ersten vollständigen Laufs 50819737968: Client erfolgreich (36 Core-,
80 GUI-Rusttests, 55 damalige Pythonfälle, regulärer Releasebuild mit korrekter Version).
Image-Datei erfolgreich geladen, geprüft, partitioniert, erweitert und eingehängt;
Abbruch vor APT/Veröffentlichung wegen `EXDEV` beim Sichern von `resolv.conf` außerhalb
des Image-Dateisystems. Alle Mounts und das eigene Loopgerät geordnet gelöst. Korrektur:
temporäre Sicherung auf demselben Image-Dateisystem, danach unveränderte Rückkehr.

Lauf 50823698342 (`e3559ca`, PR-Mergequellen): Client einschließlich 61 damaliger
Pythonfälle erfolgreich. Vollständiges 6-GiB-Image gebaut; APT-Laufzeitpakete,
systemd-Einheiten im Zielsystem, App-Version, Binärhash, auflösbare Bibliotheken,
fünf GStreamer-Plugins und ext4-Konsistenz bestanden. Anschließendes `sha256sum --check`
brach wegen einer fälschlich aufgenommenen Eigenprüfsumme von `SHA256SUMS` ab;
Image und übrige Dateien stimmten. Keine Veröffentlichung. Gemeinsamer Schreiber
für Bootstrap und Client sowie externer Prüfsummen-/Manipulationsfall ergänzen die Korrektur.

Release-API vorab mit kleinem temporärem Draft-Asset geprüft: Größe und von GitHub
gelieferter SHA256-Digest stimmten. Tag-Abfrage findet Drafts tatsächlich nicht;
Fallback über Release-Liste ist implementiert und getestet. Entwurf 491352478
im selben Versuch gelöscht; kein Probe-Tag und kein veröffentlichtes Probe-Release.

Direkte schreibgeschützte Prüfung der festen OS-Basis: offizieller gesperrter
`pi`-Platzhalter UID 1000 mit `nologin`, ausschließlich drei Shell-Skelettdateien und
keine persönliche Konfiguration. Dieser verifizierte Platzhalter darf im Image bleiben;
ein personalisierter Benutzer oder zusätzliche Heimdaten führen zum Abbruch. Erststart
verlangt nach Imager-Einrichtung eine normale Shell. `cloud-final.service` ist nach
`multi-user.target` geordnet; JellyBox-Setup daher über einen Boot-Timer statt als
abhängiger Dienst vor diesem Target einplanen. Damit kein zyklisches Warten auf Cloud-Init.

## 40. Image-Erststart-Bugfix

Prüfstand 0.1.19, Auftrag vom 21.12.2026: neues korrigiertes Release-Image erstellen;
der Nutzer schreibt und testet die zweite Karte erneut und liefert später Imager-
Screenshots. Bestehende Pi-Installationen werden nicht repariert oder aktualisiert.

| ID / Bereich | Befund und Korrektur |
| --- | --- |
| REL02 / 0.1.18-Gerätebefund | Nutzerfotos zeigen erfolgreichen OS-Boot, WLAN und Internet; SSH scheitert mit `no hostkeys available`, JellyBox-Setup mit UID-1000-Platzhalter und `nologin`. Kein vollständiger erfolgreicher Client-Erststart |
| DEV10 / Erststartkennung | Builder hatte die native Kennzeichnung `uninitialized` durch eine leere `machine-id` ersetzt. systemd wertet die leere Datei nicht als Erststart; Pi-OS-Schlüsseldienst mit `ConditionFirstBoot=yes` wurde übersprungen. Kennzeichnung und aktivierter nativer Dienst werden jetzt geprüft und erhalten |
| DEV10 / Benutzer | Ein normaler Benutzer ist weiterhin erforderlich; Root-GUI bleibt ausgeschlossen. Fehlende Einrichtung wird verständlich auf der Konsole gemeldet, ohne dauernde Traceback-Neustarts. Anleitung nennt normalen Benutzer und aktiviertes SSH ausdrücklich |
| REL02 / Startregression | Neuer Container-Test auf wegwerfbarer Overlay-Kopie: echtes systemd, native Schlüsselerzeugung, SSH-Banner, echtes Benutzer-Setup und Launcher mit Test-Spieler, zweiter Boot mit stabilen Schlüsseln. Imager/Cloud-Init und Pi-Hardware sind dabei nicht abgenommen |
| REL03 / Imager | Standalone-Helfer liefert Pi-4-Gerätedaten, kompatiblen OS-Tag und vorausgewählten JellyBox-Eintrag. Version stammt aus dem heruntergeladenen Image. Tatsächlicher PowerShell-Test unter Windows bestanden |
| Werkzeugprüfungen | 65 Pythonfälle im Linux-CI vollständig bestanden, einschließlich PowerShell-Manifest mit Leerzeichen und `#` im lokalen Dateipfad; derselbe PowerShell-Fall unter Windows bestanden. Lokaler WSL-Lauf: 64 bestanden, PowerShell-Fall dort mangels PowerShell übersprungen |
| Native Prüfung | Entwicklungs-Pi, getrennte Quellen 56903e1: Format, Clippy, 36 Core-Tests und Versionsabfrage 0.1.19 bestanden. Tatsächlicher aktiver Prozess bleibt unverändert 0.1.17; kein Dienstwechsel oder Eingriff in das Grundsystem |
| GitHub / Kandidat | Quellstand 30527d5, PR-Mergequellen ae219f3: [vollständiger ARM64-Client-/Image-Lauf 50865614205](https://github.com/know-how-schmiede/JellyBox/actions/runs/50865614205) erfolgreich, einschließlich Format/Clippy, 36 Core-/80 regulärer GUI-Tests, zwei Container-Boots, ext4-/Laufzeitprüfung und SHA256SUMS. [Bootstrap-Lauf 50865614200](https://github.com/know-how-schmiede/JellyBox/actions/runs/50865614200) mit 65 Werkzeugfällen ebenfalls erfolgreich |
| Vorversuche | Erste CI-Läufe 50864456220/50864456233 brachen im neuen Container-Test wegen eines falschen nspawn-Optionsnamens beziehungsweise im PowerShell-Test wegen einer Unix-Datei-URL ab. `--private-network` und portable UriBuilder-URL korrigiert; erfolgreiche Folgeläufe oben. Keine Veröffentlichung dieser fehlgeschlagenen Versuche |
| Offen | Abschließender PR-/Main-Release-Lauf, Downloadprüfung und erneuter echter Pi-Erststart durch den Nutzer. Veröffentlichungsnachweise stehen nach Abschluss am unveränderlichen Release und im lokalen Download-Prüfbericht |

Quelle zur Erststart-Unterscheidung: [systemd machine-id](https://www.freedesktop.org/software/systemd/man/latest/machine-id.html#First%20Boot%20Semantics).
Geräteadressen und Fotoabschriften bleiben lokal außerhalb von Git; bereitgestellte
Originalfotos bleiben unverändert und werden nicht ungeprüft veröffentlicht.

## 41. Serververwaltung und Kopfzeile

Prüfstand 0.1.20. Der Nutzer bestätigt für das zuvor geschriebene Image den Start
der Oberfläche, Serverzugriff nach manueller Adresskonfiguration und manuelles
Ausschalten nach lokaler Freigabe. SSH-Anmeldung als normaler Benutzer ist vom
Nutzer belegt. Nach erneutem Boot startet die App, meldet aber zunächst einen
Verbindungsfehler. Keine daraus abgeleitete vollständige Bild-/Ton-/CEC-Abnahme.

| ID | Änderung und Prüfung |
| --- | --- |
| NET20-01 | Begrenzte Startwiederholung bei Netzwerkfehlern; verzögert gestarteter lokaler Testserver und Abbruch prüfen. Anmeldung bei transientem Fehler erhalten |
| NET20-02 | Serververwaltung in Einstellungen: Suche, Adresse, Quick Connect, Abmelden und bestätigtes Entfernen. Adresse ohne Geheimnisse atomar speichern; entfernte Adresse nicht aus Image/Startargument neu übernehmen |
| NET20-03 | Adresse per Bildschirmtastatur mit Pfeilen/OK sowie USB-Text, Rücktaste, Enter und Escape. Protokoll, Port, Unterpfad, ungültige Eingaben und begrenzte Länge prüfen |
| NAV20-01 | Sieben Kopfzeilenaktionen, aktive Seite und Fokus getrennt, kein Fokus auf Logo/Uhr. Hoch zur Menüzeile, Runter/Zurück zum Inhaltsfokus. Ausschalten weiterhin nur über vorhandene Bestätigung |
| NAV20-02 | Echte Movie-/Series-/BoxSet-Abfragen und Suche, begrenzte Seitengröße und kodierte Suchbegriffe; Ordner, Details und Rückweg erhalten |
| UI20-01 | 1080p-/720p-Softwarebilder für Kopfzeile, Serververwaltung, Adresse, Suche, Entfernen und Warteanzeige; Pfad unter Menüzeile und lokale Uhr |
| DEV09 / H1 | Nativ bestanden: Format/Clippy ohne und mit GUI, 36 Core-/88 reguläre GUI-Tests, 48 Softwareansichten, Releasebuild und echter KMS-Menütest mit injizierten CEC-Kernelereignissen. Tatsächlicher Prozess und Hash nach Aktivierung geprüft |

Implementierung und Grenzen: [Serververwaltung und Kopfzeile](SERVER_NAVIGATION.md).
Geräteadressen und lokale Testzugänge bleiben außerhalb von Git. Vorhandene
Diagnosefotos werden erhalten. Aktiver Pi-Stand und neue Kandidaten sind getrennt
zu dokumentieren; noch keine Installation oder neue Release-Veröffentlichung
allein aus der Implementierung ableiten.

### Ergebnis am 22.12.2026

Quellbasis `d6400d4` plus Arbeitsbaum, Code `b02870edf6cd`, Binärhash `435b4c912e9f`.
Zehn KMS-Prüfpunkte bestanden: Sitzungswiederherstellung, Filme, Sammlungen,
Serien, echte Suche, manuelle Adresse über Bildschirmtastatur mit Speichern,
Abbrechen des Entfernens, Entfernen über einen App-Neustart, Wiederherstellung
einer Adresse und Abbrechen des Ausschaltdialogs. Die Kategorien und Suche nutzten
echte Serverdaten. Die ursprüngliche Sitzung blieb unverändert. Höchster
beobachteter Menü-RSS-Messwert 92872 KiB; kein vollständiges Video-/Grafikbudget.

Die 88 regulären GUI-Tests umfassen einen deterministisch zunächst mit HTTP 503
antwortenden Testserver, begrenzte Wiederholung, Abbruch, URL-/Dateiprüfungen,
dauerhaftes Entfernen und Rückkehr vom Aktionsbereich bei einem kurzen Raster.
Zusätzlich 36 Core-Tests, Format/Clippy ohne und mit GUI sowie 48 gerenderte
Ansichten bei 1080p und 720p bestanden. Die Kopfzeile wurde nach Sichtprüfung
verbreitert, bis alle sieben Beschriftungen vollständig lesbar waren. Tests im
Release-Cfg mit Paket-Optimierung 0; ausgelieferte App regulär mit Optimierung 1.

Vorläufe: Slint-Subtraktionen benötigten explizite Abstände. Ein zuerst zeitabhängig
angelegter Verzögerungstest fand den Testserver zu früh bereit; durch die gezielte
HTTP-503-Antwort deterministisch ersetzt und transiente HTTP-Fehler einbezogen.
Überholte Zwischenbuilds wurden gezielt beendet, ohne ihre Kandidaten zu aktivieren.
Die abschließenden Prüfungen beziehen sich auf den oben genannten Code.

Aktiviert als `releases/0.1.20-gui-b02870edf6cd` auf dem bestätigten
Entwicklungs-Pi. Prozessdatei, Binärhash, Version, enabled/active und NRestarts=0
geprüft. Vier Bibliotheken geladen, kein Startfehler im aktuellen Prozessjournal,
gespeicherte Serveradresse mit Modus 0600. Sitzung und Anzeigeeinstellungen per
Hash unverändert; Vorgänger 0.1.17 unverändert erhalten. Nach dem isolierten
Menütest war dessen Dienst vor der regulären Aktivierung erfolgreich zurückgekehrt.
Journalnachweis über `journalctl -b _PID=<aktueller MainPID>`; der Benutzerjournal-
Filter liefert auf diesem Gerät keine Einträge. Keine Journal-/SSH-Systemänderung.

Der zweite Pi bleibt auf dem zuletzt vom Nutzer bestätigten Image 0.1.19.
Keine neue Veröffentlichung, kein neues SD-Image und kein OS-Neustart. Die
physische USB-/Fernbedienungsprüfung, Nutzersichtprüfung und der echte Boot mit
verzögertem Netzwerk bleiben für diesen neuen Stand offen. Quick Connect ist in
der Serververwaltung gebündelt; keine neue physische Konto-Freigabe behauptet.

## 42. Spulen und Jellyfin-Kapitel

Auftrag und Quellstand: Version `0.1.21`, Basis `02f53f1` plus Arbeitsbaum auf `dev`.
[Bedienung und Grenzen](PLAYBACK_SEEKING.md).

**Späterer Nutzernachweis unter 0.1.23:** Nach Pi-Neustart funktionieren TV-Steuerung,
Vor-/Zurückspulen sowie Kapitel vor/zurück. Die Rückmeldung gilt für diesen
installierten Stand; sie benennt zugleich eine hakelige Pfeilbedienung. Der neue
Auftrag und seine eigene Abnahme stehen in [Abschnitt 46](#46-playerpfeile-und-kapitelmarkierungen).

**Nutzerkorrektur vom 22.12.2026 zum Ausgangsstand:** Erst nach Umbau und Einspielen
von 0.1.20 funktionierte die Fernsteuerung von allein; zuvor funktionierte sie nicht.
Frühere Zuordnungen einer physischen Nutzerabnahme zu 0.1.16/0.1.17 in Abschnitt 38
und historischen Timeline-Einträgen sind damit berichtigt. Maschinelle Adapter- und
Quellenmeldungen bleiben historische Teilnachweise. Keine neue Medientasten- oder
CEC-Powerabnahme daraus ableiten.

| ID | Prüfung | Tatsächlicher Stand |
| --- | --- | --- |
| SEEK21-01 | Vorschau, Wiederholung/Beschleunigung, Richtungswechsel, Grenzen, Übernehmen und Verwerfen | Native Rust-Regressionen bestanden |
| SEEK21-02 | Fehlende/null/leere/unsortierte/doppelte/ungültige Kapitel; vorheriges/nächstes Kapitel ohne Umlauf | Native Rust-Regressionen bestanden |
| SEEK21-03 | USB-/CEC-Normalisierung: Spulen darf wiederholen, Kapitel/OK/Zurück nicht; Menüaktionen unbeeinflusst | Native Rust-Regressionen bestanden |
| SEEK21-04 | Format aller Rust-Quellen, Clippy/Tests ohne und mit GUI, Versionsabfrage und Build | Format aller Quellen, Clippy und Tests ohne/mit GUI sowie regulärer Releasebuild und Versionsabfrage nativ bestanden: 40 Core-/96 reguläre GUI-Prüfungen |
| SEEK21-05 | Leiste ohne/mit Kapiteln, Zielzeit, Pause und Fokus bei 1080p/720p | 54 Softwareansichten erzeugt; neue Playerleisten ohne/mit Kapiteln und bei Pause bei beiden Auflösungen sowie Hilfeseite ohne Beschnitt geprüft |
| SEEK21-06 | Reale lokale und HTTP-Wiedergabe: beide Richtungen, Kapitel, Vorschau abbrechen, Pausenerhalt, Fortschritt und Stopp | Echter KMS-/CEC-Adapter mit injizierten Tasten: Vorschau verwerfen, Ziele 0/14/4 Sekunden bei Pause, Fortsetzen/Stopp bestanden. MP4/TS: je 160 Bilder plus 80 nach Zielsprung, keine Drops und Serverposition unverändert. HTTP-Spulen bei Pause und reale Kapitel-/Fernbedienungsserie weiter physisch zu prüfen |
| SEEK21-07 | Tatsächlicher Installationsstand, geschützte Aktivierung, Sitzungserhalt und Rückkehr | Geschützt aktiviert: Code 320dfc39cacf, Binärhash a33b3791dbb2. Prozessdatei, enabled/active, NRestarts=0, Sitzung/Anzeige-/Servereinstellungen unverändert; Vorgänger 0.1.20 erhalten und Rückkehr nach isoliertem Gerätetest nachgewiesen |
| SEEK21-08 | Physische Fernbedienung am TV, gehaltene Spultaste, Kapitelaktionen, verständliche Anzeige | Offen; frühere grundlegende Bedienabnahme gilt erst für 0.1.20 |

Lokal: Versionswerkzeug konsistent, 14 Python-Versionsprüfungen ausgeführt
(12 bestanden, zwei plattformbedingt übersprungen). Dies ersetzt keine Rust-/Pi-Prüfung.
Vollständige A/V-, CEC-/P2-, TV-Power-, Image- und M5-Abnahmen bleiben getrennt.

## 43. CEC-Tastenausfall nach TV-Standby

Installierter Prüfstand `0.1.20`, 22.12.2026. Der vorbereitete Quellkandidat
`0.1.21` ist nicht installiert. Bestehende Spuländerungen bleiben erhalten;
Fehlerklärung wird vorgezogen.

**Erneute Nutzermeldung vom 22.12.2026:** Auf der laufenden Version 0.1.20
kommt nach TV-Standby, Einschalten und manueller Auswahl von HDMI1 keine Taste
mehr an. JellyBox zeigt die Sammlung Serien; auch Zurück zur Startseite ist
nicht bedienbar. Die vorherige positive Beobachtung ist kein Nachweis einer
zuverlässigen Wiederverbindung nach Standby. Diese Fehlerklärung hat vor der
weiteren Spulabnahme Vorrang.

| ID | Prüfung | Tatsächlicher Stand |
| --- | --- | --- |
| CEC21-01 | Aktive Version und Dienst nach gemeldetem Ausfall | Per SSH 0.1.20 am bisherigen Release, active/running und NRestarts=0 bestätigt |
| CEC21-02 | HDMI-/CEC-Zuordnung und Kernel-RC-Gerät | HDMI verbunden, gültige eigene CEC-Registrierung als JellyBox mit RC-Passthrough und Kernel-Eingabegerät vorhanden; konkrete Geräteadressen nur lokal |
| CEC21-03 | Eingabegerät tatsächlich vom Prozess geöffnet, aktuelle CEC-/Tastenlogs, frischer TV-On-/Quellenstatus | Nach anfänglich blockierten Folgeabfragen nachgewiesen: Prozess öffnet CEC-Eingabe; Startanmeldung wegen fehlendem On übersprungen; spätere Abfrage erhält frisches On. Unter aktivierter 0.1.21 genau eine Quellenmeldung und CEC-Tastenempfang protokolliert |
| CEC21-04 | Begrenzte Wiederherstellung am ausdrücklich ausgewählten HDMI-Anschluss | Erster ausdrücklich freigegebener Aufruf vor Quellenmeldung wegen fehlendem On abgebrochen. Später derselbe freigegebene Schritt nach frischem On und erneuter Zuordnung erfolgreich gesendet; Nutzer bestätigt danach Tastenfunktion unter 0.1.20. Neue 0.1.21 danach separat geprüft und aktiviert; Details im Nachtrag |
| CEC21-05 | Tatsächliche Tasten und erneute Standby-/HDMI1-Rückkehr ohne manuelle App-Neuverbindung | Fehlgeschlagen laut Nutzer unter 0.1.20; Nachtest nach Korrektur offen. Keine vollständige CEC-/P2-/Powerabnahme |

Quellbefund am Ausgangsstand: Die vorhandene Quellenanmeldung hat ein einmaliges Gate pro
App-Aktivierung beziehungsweise expliziter Menü-Neuverbindung. Ein weiter
geöffnetes evdev-Gerät führt nach TV-Standby nicht automatisch zu einer neuen
Anmeldung. Dies ist eine mögliche Ursache, bis aktuelle Logs und TV-Antworten
vorliegen. Keine periodische Quellenübernahme oder TV-Wake-/Standby-Aktion
aus dem Fehlerbericht ableiten.

Nach dem Abbruch bestätigt der Nutzer ausdrücklich: Der TV ist eingeschaltet,
JellyBox auf HDMI1 sichtbar. Die fehlende erkannte CEC-On-Antwort ist deshalb
kein Beleg für einen ausgeschalteten Bildschirm. Rohantwort beziehungsweise
CEC-Erreichbarkeit und Parserergebnis bleiben zu unterscheiden; die Prüfung
wird nicht durch die sichtbare HDMI-Ausgabe ersetzt.

Historischer Zwischenstand vor erfolgreicher Wiederherstellung: Die anschließende Rohantwort-/Logabfrage einschließlich einmaliger Wiederholung
und eine engere direkte SSH-Abfrage ausschließlich des TV-Powerstatus wurden
jeweils durch Zeitüberschreitung der automatischen Freigabeprüfung blockiert.
Die bereits erteilte Zustimmung zur einmaligen Neuanmeldung gilt weiter;
es wurde weiterhin keine Quellenmeldung gesendet. Als nächster lesender
Diagnoseschritt wird die Ausgabe von `cec-ctl -d /dev/cec0 --to 0
--give-device-power-status` aus der vorhandenen Nutzer-SSH-Konsole benötigt.

### Nachtrag: Wiederherstellung nach erneuter Startdiagnose

Am 22.12.2026 meldet der Nutzer nach einem JellyBox-Neustart weiterhin keinen
Tastenempfang im Hauptmenü. Die lesende Diagnose zeigt ein vom Prozess geöffnetes
CEC-evdev-Gerät und beim Start übersprungene Quellenanmeldung wegen fehlender
frischer TV-On-Antwort. Jetzt antwortet der TV frisch mit On. Der bereits
ausdrücklich freigegebene einzelne Quellenanmeldeaufruf prüft On und Zuordnung
erneut und sendet erfolgreich. Der Nutzer bestätigt danach Hoch/Runter und Zurück
als funktionierend. CEC21-03 und CEC21-04 sind für diesen Lauf damit nachgewiesen;
CEC21-05 bleibt hinsichtlich zuverlässiger Standby-Rückkehr offen. Die ursprüngliche
Anmeldung wurde nicht etwa durch den Neustart oder das sichtbare Hauptmenü
nachgewiesen. Installiert weiterhin 0.1.20; offener Kandidat auf Basis 68839f4.

Der offene Kandidat erweitert den einmaligen Start-/Neuverbindungsablauf um ein
30-Sekunden-Wartefenster für TV-On mit 500 ms Abstand zwischen erfolglosen
Statusabfragen. Höchstens eine Quellenmeldung nach frischem On und erneuter
Zuordnung; keine periodische spätere Übernahme. Neue Regressionen für verspätetes
On, Ende des Wiederholungsbudgets und geänderte Zuordnung ergänzt. Native
Ausführung und tatsächliche Start-/Standby-Abnahme werden separat nachgeführt.

### Geprüfter Kandidat mit Startwartephase und Spulen

Version `0.1.21`, Basis `68839f4` plus Arbeitsbaum; Code `320dfc39cacf`, Binärhash
`a33b3791dbb2`. Das ist der reguläre Releasebuild mit opt-level=1; GUI-Tests
verwenden den bewährten Release-Testaufbau mit Projektcrate opt-level=0.

- Alle Rust-Quellen formatgeprüft, Clippy ohne und mit GUI ohne Warnungen.
  40 Core- und 96 reguläre GUI-Prüfungen bestanden. Drei neue CEC-Prüfungen
  belegen verspätetes On mit genau einer Meldung, Ende des Wiederholungsbudgets
  ohne Meldung und verhinderte Meldung bei geänderter Zuordnung.
- Erster Prüflauf scheiterte an large_enum_variant nach erweiterten Mediendaten;
  Prepare nutzt nun Box<Item>. Vollständige Wiederholung erfolgreich.
- 54 Softwareansichten bei 1080p/720p erzeugt; sechs neue Playerleisten und
  die erweiterte Hilfeseite visuell ohne Beschnitt geprüft. Kein Ersatz der TV-Abnahme.
- Echter KMS-/CEC-Adapter: Spulvorschau abgebrochen, danach Ziele 0/14/4 Sekunden
  bei Pause, anschließend Fortsetzen und Stopp; drei echte GStreamer-Sprünge,
  geordneter Testprozess-Exit 0. Nach zehn weiteren Sekunden weiter genau eine
  Quellenmeldung. Automatische Kernelereignisse, keine neue physische Abnahme.
- Vorhandene freigegebene reale MP4-/TS-Testmedien: je 160 Bilder, echte
  Pause/Fortsetzen und weitere 80 Bilder nach Ziel 30 Sekunden. Keine Drops;
  gespeicherte Serverpositionen nachweislich unverändert. Diese Prüfungen
  belegen keinen vollständigen HTTP-Spul-/Kapitelablauf im angehaltenen Player.
- Anschließend bisherigen Dienst wieder gestartet und aktive 0.1.20 geprüft.
  Schreibfreie Vorschau und geschützter Wechsel auf das separate neue Artefakt.
  Tatsächlich laufende 0.1.21 mit passendem Hash, enabled/active, NRestarts=0,
  erhaltene Sitzung/Anzeige-/Servereinstellungen und Vorgänger geprüft. Genau
  eine Quellenmeldung sowie CEC-Tastenempfang im neuen Prozess protokolliert.

CEC21-06: Die begrenzte Startwartephase ist implementiert und nativ geprüft.
Echte verspätete TV-On-Antwort nach Neustart, zuverlässige spätere Standby-Rückkehr,
neue physische Spul-/Kapitelbedienung und vollständige CEC-/P2-/A/V-Abnahmen bleiben
offen. Ein nach Ablauf des einmaligen Startfensters geweckter TV löst keine
periodische Quellenübernahme aus; explizite Neuverbindung bleibt verfügbar.

## 44. Zuverlässigkeit und Wiederherstellung

Verbindliche Nutzeranforderung vom 22.12.2026, ausgehend von `d744d6f` auf `dev`.
[Kriterien und Grenzen](RELIABILITY.md). Version 0.1.22 hat zunächst die Anforderungen
gesichert; 0.1.23 setzt die folgenden Verfahren um. Der aktive Nachweis steht in
[Abschnitt 45](#45-fortsetzbare-updates-und-cec-wiederherstellung).

| ID | Fehler-/Wiederherstellungsfall | Stand |
| --- | --- | --- |
| ROB01 | TV antwortet erst nach Ende des ersten Wartefensters | Portable Regression bestanden: nach abgelaufenen 30 Sekunden wartet der Auftrag; erst neue TV-Auswahl nach simulierter Stunde erneuert ihn. Physischer Spätstart offen |
| ROB02 | TV-Standby und spätere manuelle Rückkehr zu JellyBox | Nutzer bestätigt unter 0.1.23 nach mindestens 45 Sekunden Standby, Einschalten und HDMI1-Wahl funktionierende Hoch-/Runter-/Zurück-Tasten ohne App-Neustart. Ein echter Zyklus bestanden; Wiederholungs-/Langzeitserie offen |
| ROB03 | Andere Quelle, danach späte alte On-Antwort | Generation entwertet alte Ergebnisse; Regression und Routingdecoder bestanden. Echte Quellenwechselserie offen |
| ROB04 | Eingabe während wartender Quellenanmeldung | Echter KMS-/CEC-Adapterlauf: bei vier Sekunden verzögertem Helfer injizierte Taste spätestens nach 121 ms verarbeitet; Helfer danach beendet. Keine physische Fernbedienungsabnahme daraus |
| ROB05 | Helferabbruch, fehlender Adapter, Kabelwechsel und geänderte Zuordnung | Abbruch, Zuordnung, Ausgabeflut und vererbte offene Pipe nativ bestanden; ABI gegen Pi-Kernelheader geprüft. Kabel-/Adapterwiederkehr physisch offen |
| ROB06 | Möglicherweise gesendete Quellenmeldung ohne Bestätigung | Native Regression bestanden: unbestätigtes Senden nicht automatisch wiederholen; neue ausdrückliche Anforderung bleibt möglich |
| ROB07 | Wiederholte Aufträge und dauerhaft fehlender TV | Ein Worker, generationsgebundener Abbruch, begrenzte Ausgabe und wachsende Lese-/Gerätesuchabstände implementiert; Zustands-/Helferregressionen bestanden. Dauerlauf offen |
| ROB08 | Unterbrochene Übertragung oder fehlgeschlagener Build | Sieben native Quellvorbereitungstests bestanden, darunter abgeschnittenes Archiv und Abbruch vor Veröffentlichung. Vollständiger echter Quellstand zweimal geprüft wiederverwendet; aktiver Dienst blieb beim Build erhalten |
| ROB09 | Gleichzeitige oder wiederholte Updates | Native Sperr-/Wiederholungsregressionen bestanden. Tatsächlicher wiederholter --apply unverändert: gleicher Prozess und Journalauftrag, ursprünglicher Vorgänger erhalten |
| ROB10 | Prozess-/SSH-Abbruch nach Versionslink- oder Unit-Änderung | Native Unterbrechungsregressionen bestanden; zusätzlich echter systemd-Wechsel nach Unit-/Link-Änderung kontrolliert unterbrochen und tatsächliche 0.1.21-Rückkehr mit Prozess/hash bestätigt |
| ROB11 | Zeitüberschreitung bei Start/Stopp, Ausgang unklar | Native gesteuerte Diensttests bestanden: nach tatsächlicher Ausführung ausgelöste Timeouts durch Istzustand abgeglichen, Start/Stopp je nur einmal gesendet. Echter Journal-/Prozessabgleich bei Aktivierung bestanden |
| ROB12 | Rückkehr scheitert oder wird unterbrochen | Native Fehler-/Fortsetzungstests bestanden: rollback_pending erhalten, kein Linktausch bei unbestätigtem Stopp, bestehender Stopp nicht doppelt, veränderter Vorgänger nicht gestartet. Reale reguläre Rückkehr nach Aktivierungsabbruch bestanden; Stromausfall offen |
| ROB13 | Sitzung/Einstellungen bei Abbruch und Wiederaufnahme | Sitzung, Anzeige- und Servereinstellungen vor/nach realem Abbruch, Rückkehr und finaler Aktivierung hashgleich. Vollständige Stromausfall-/SD-Defektserie offen |
| ROB14 | Externe Freigabezeitüberschreitung vs. gestarteter Remoteauftrag | Ablauf trennt Freigabe, Transfer, Vorbereitung und Aktivierung; nach unklarem Remoteausgang --status/--recover statt blindem --apply. Externe Freigabesysteme bleiben außerhalb der App und werden nicht umgangen |

Automatisierte Zustandsprüfungen, reale Prozesse und physische Bedienbeobachtung
sind unterschiedliche Nachweise. Wiederholte Standby-Zyklen, Kabelwiederkehr,
Quellenwechsel und Langzeit-/Stromausfallfälle bleiben separat offen.

## 45. Fortsetzbare Updates und CEC-Wiederherstellung

22.12.2026 · Version **0.1.23**. Basis `67ed18b` plus zugehöriger Arbeitsbaum
auf `dev`. Code-SHA-256
`3557e80cc8cff268f15dac863eab7ae394a38f03b264fcbd9d5f7a5b499b272d`,
Binär-SHA-256
`45688d5e2fee6465e802e0fa5e5b10a8eb42d1e9ba42f196d471155f914b6e7b`.
Codekennung umfasst die eingefrorenen Nicht-Markdown-Dateien; der Quellbeleg
führt jede Datei auf. Dokumentation im archivierten Snapshot beschreibt den
Vorbereitungsstand; dieses Protokoll ergänzt anschließend die tatsächliche Installation.
Lokale Rohlogs und Geräte-/Sitzungsdaten bleiben außerhalb von Git.

| Prüfung | Tatsächliches Ergebnis |
| --- | --- |
| Native Rust-Prüfungen | Format aller Rust-Quellen; Clippy ohne und mit GUI; 44 Kernprüfungen sowie 101 reguläre GUI-Prüfungen bestanden. Zwei echte HTTP-Tests zunächst absichtlich ignoriert und später ausdrücklich am Gerät ausgeführt |
| Korrekturlauf | Erster GUI-Clippy-Lauf wegen single_match und large_enum_variant fehlgeschlagen; nach Korrektur vollständig erfolgreich wiederholt. Native Formatierung zurück in den Arbeitsbaum übernommen |
| Native Python-Prüfungen | 87 ausgeführt: 83 bestanden, vier übersprungen; darunter 17 neue Recovery- und sieben neue Quellvorbereitungstests. Systemctl/Prozesszustände der isolierten Recovery-Tests sind gesteuert; Link, Dateien, Sperren und Journal sind echte temporäre Linux-Dateien |
| CEC-UAPI | Größen und ioctl-Werte gegen installierte Linux-Header kompiliert: cec_msg 56 Byte, cec_event 80 Byte. Nicht exklusiver Follower am echten Adapter geöffnet |
| Wartender CEC-Helfer | Echter KMS-Lauf mit privatem Ersatz ausschließlich für die Statusabfrage: vier Sekunden Verzögerung, injizierte Up-Taste spätestens nach 121 ms verarbeitet, abgebrochener Helfer danach nicht mehr vorhanden. Keine Quellenmeldung in diesem Test |
| Lokales Spulen | Echter Decoder/KMS: Vorschau verwerfen ohne Sprung, drei Sprünge bei Pause auf 0/14/4 Sekunden, Fortsetzen und Stopp. Sauberer Exit 0, private Sitzung unverändert. Eingaben injiziert, keine physische neue Spulabnahme |
| Echtes HTTP-MP4/TS | Je 160 Bilder, Pause/Fortsetzen und weitere 80 Bilder nach Ziel 30 Sekunden; null Drops und keine Pufferunterbrechung. Erste Bilder nach 544/1528 ms; gespeicherte Serverpositionen unverändert |
| Getrennte Quellvorbereitung | Archivhash vor Entpacken, sämtliche Manifestdateien und Gleichheit des getesteten Codes geprüft. Atomaren vollständigen Snapshot veröffentlicht; derselbe Auftrag beim zweiten Aufruf ohne Überschreiben wiederverwendet. Binärversion und dynamische Bibliotheken geprüft |
| Reale Unterbrechung/Rückkehr | Echter Kandidatenwechsel nach Link-/Unit-Änderung und daemon-reload kontrolliert mit KeyboardInterrupt unterbrochen. Journal applying/reload erhalten. --recover stellt ursprüngliche Unit, Link und tatsächlichen Prozess/Hash der 0.1.21 nachgeprüft wieder her; Journal rolled_back, Sitzung/Einstellungen unverändert |
| Finale Aktivierung | Nach Vorschau geschützter Wechsel auf 0.1.23. Tatsächliche Prozessdatei, Binärhash/-version, enabled/active, NRestarts=0, unveränderte Sitzung/Anzeige-/Servereinstellungen und erhaltener Vorgänger geprüft |
| Wiederholung und Status | Wiederholtes unverändertes --apply verändert weder Prozess noch Journal-ID/Vorgängernachweis; --recover bestätigt den abgeschlossenen aktuellen Stand ohne Neustart. Journal committed; mit richtigem Systemjournalfilter Startbereitschaft, Bibliotheksmenü, geöffnete CEC-Eingabe, verfügbare Routingbeobachtung, genau eine Startquellenmeldung und eingehende CEC-Tasten nachgewiesen |
| Physische Standby-Rückkehr | Nutzer bestätigt nach angefragten mindestens 45 Sekunden TV-Standby, Einschalten und HDMI1-Wahl: Hoch/Runter und Zurück funktionieren ohne JellyBox-Neustart. Nachprüfung: derselbe verifizierte Prozess, NRestarts=0, Journal committed, zwei beobachtete TV-Auswahlereignisse und insgesamt zwei Quellenmeldungen einschließlich Start, CEC-Tasten protokolliert. Vorgänger weiter erhalten |

Aktivierung und Nachprüfung am 22.12.2026 gegen 19:35 MEZ. Keine OS-/SSH-/Netzwerk-
oder sudo-Änderung, kein Pi-Reboot oder Shutdown und keine Release-/Tag-Erzeugung.
Nutzer bestätigt den eingeschalteten TV mit sichtbarer JellyBox auf HDMI1.
Anschließenden Test mit mindestens 45 Sekunden TV-Standby, Einschalten und
HDMI1-Wahl bestätigt der Nutzer positiv. Das ist ein bestandener echter Zyklus,
keine vollständige Standby-/Langzeitserie. Weitere physische Spul-/Kapitel-,
Quellenwechsel-, Kabel- und vollständige P2-/A/V-Abnahmen bleiben offen.

## 46. Playerpfeile und Kapitelmarkierungen

Version **0.1.24**, Basis `e55cffd` plus Arbeitsbaum auf `dev`. Nutzer bestätigt
zuvor unter 0.1.23 TV-Steuerung nach Pi-Neustart, Spulen und beide Kapitelrichtungen.
Neue Anforderung: erster Pfeildruck zeigt und fokussiert die Leiste ohne Sprung,
Hoch/Runter für Kapitel und sichtbare Kapitelpositionen auf der Zeitleiste.
[Bedienvertrag](PLAYBACK_SEEKING.md).

**Nachfolgende Nutzerrückmeldung zum installierten Stand 0.1.24:** Funktioniert
grundsätzlich. Gewünscht wird Hoch = nächstes Kapitel; bei Spul-/Kapitelsprüngen
stört das sichtbare Umschalten zum Hintergrund. Diese Einschränkungen werden
mit dem neuen Auftrag in Abschnitt 47 behandelt; keine vollständige Abnahme
des Bildwechsels aus der allgemeinen Bestätigung ableiten.

| ID | Prüfung | Stand |
| --- | --- | --- |
| NAV24-01 | Ausgeblendete Leiste: alle vier Pfeile zeigen passende Aktion, ohne Sprung | Native Regression für alle vier Pfeile bestanden. Echter KMS-/CEC-Adapterlauf: erster Links-/Rechtsdruck fokussiert 2/3, auch nach 1,2 Sekunden kein Sprung; Eingaben injiziert |
| NAV24-02 | Links/Rechts wählen Buttons, OK aktiviert; Navigation verwirft alte Vorschau | Native Regression und echter KMS-Lauf bestanden: OK startet/übernimmt den Sprung; Navigation verwirft die Vorschau ohne späteren Sprung |
| NAV24-03 | Hoch/Runter wählen voriges/nächstes Kapitel, ohne Kapitel keine Aktion | Native Regression bestanden: Hoch/Runter vorheriges/nächstes Kapitel, passende Fokusbuttons; ohne Kapitel keine Aktion. Neue physische Kapitelprüfung bleibt NAV24-09 |
| NAV24-04 | Halten von Hoch/Runter löst keine Kapitelserie aus; Menüpfeile wiederholen weiter | Gemeinsame kontextabhängige Kernel-Tastenlogik für USB und CEC; native Regression für wiederholtes Press/Repeat/Release und Menürückkehr bestanden |
| NAV24-05 | Kapitelstriche maßstabsgerecht bei 1080p und 720p, normale/dichte/fehlende Marken | 58 Softwareansichten erzeugt; Playerleiste/Kapitelstriche und Hilfe bei 1080p/720p gezielt geprüft. Im ersten 1000-Kapitel-Fall verdeckten Striche den Fortschritt; über 200 Marken nun verkürzt. GUI-Prüfungen/Render nach Korrektur wiederholt und Fortschritt sichtbar |
| NAV24-06 | Unbekannte Dauer, doppelte/ungültige Positionen und Randmarken | Portable Regression bestanden: unbekannte Dauer, leere Liste, Sortierung, Duplikate und ungültiges Ende. Softwarefall ohne Dauer zeigt keine Marken, normale Randmarken innerhalb der Leiste |
| NAV24-07 | Native Format-/Clippy-/Core-/GUI-Prüfungen, Version und Build | Native Formatprüfung aller Rust-Quellen, Clippy ohne/mit GUI, 48 Core- und 105 reguläre GUI-Tests bestanden. Zwei explizite Prüfungen in der regulären GUI-Suite ignoriert; Render separat ausdrücklich ausgeführt, HTTP-Decodertest für diesen UI-Auftrag nicht wiederholt |
| NAV24-08 | Geschützte Aktivierung, tatsächlicher Prozess/Hash, Sitzung/Einstellungen erhalten | Nach Vorschau geschützt aktiviert: tatsächliche Binärversion/-hash, enabled/active, NRestarts=0, unveränderte Sitzung/Anzeige-/Servereinstellungen und erhaltener Vorgänger 0.1.23 geprüft |
| NAV24-09 | Nutzerprüfung der neuen Pfeilbedienung und Kapitelmarken am TV | Offen; bisherige positive Spul-/Kapitelprobe nicht auf die neue Bedienung übertragen |

Quell-/Installationsnachweis: Code-SHA-256 `52406a735c19b184c1149de8d1be32af82aff13d78ce4b364a480378cd8feb36`, Binär-SHA-256 `c9f50703fc6684e70ed551219d4ce8fa929b50557a83e0ca318a1b8e477df666`.
Codekennung umfasst die eingefrorenen Nicht-Markdown-Dateien; alle Dateien stehen
im Quellmanifest. Erstes vollständiges Archiv atomar geprüft vorbereitet,
native Rust-Formatierung zurückgeholt. Anschließende kleine Slint-Korrektur zur
dichten Darstellung separat hashgeprüft in den Buildstand übernommen; danach
Formatprüfung, GUI-Clippy/-Tests, Render und Artefaktbuild wiederholt. Abschließend
den gesamten tatsächlichen Code mit dem finalen eingefrorenen Quellstand verglichen.

Echter KMS-Test mit injizierten Kernelereignissen: ausgeblendete Leiste zuerst
mit Links/Rechts öffnen, Fokus und ausbleibenden Sprung nach jeweils 1,2 Sekunden
prüfen; OK aktiviert, offene Vorschau bei Fokuswechsel verworfen. Ohne Kapitel
erzeugen Hoch/Runter keinen Sprung. Pausensprünge auf 0/14/4 Sekunden,
Fortsetzen/Stopp und Prozess-Exit 0 bestätigt; bisheriger Dienst danach wieder aktiv.
Diese Prüfung ersetzt weder physische USB-Eingabe noch die Nutzerabnahme am TV.
Erster Geräteversuch an der Pauseprüfung abgebrochen: CEC-Eingabe protokolliert,
aber kein Player-Zustandswechsel. Bisherige 0.1.23 danach wieder mit tatsächlichem
Prozess/hash nachgeprüft. Test anschließend auf abgeschlossene CEC-Anmeldephase
und zwei Sekunden laufendes Video synchronisiert und vollständig bestanden;
dafür kein App-Code geändert.
Kein erneuter echter HTTP-Decodertest, keine vollständige A/V-/P2-Abnahme daraus.

Vor Aktivierung bisherige 0.1.23 mit tatsächlichem Prozess/hash bestätigt;
geschützter Wechsel über den journalisierten Installer. Private Sitzung sowie
Anzeige-/Servereinstellungen unverändert; Vorgänger erhalten. Wiederholte
unveränderte Aktivierung verändert den Prozess nicht, --recover bestätigt den
aktuellen Journalabschluss. CEC-Eingabe, Routingbeobachtung und Bibliotheksstart
nach dem Wechsel nachgewiesen. Keine OS-/SSH-/Netzwerk-/Berechtigungsänderung,
kein Pi-Neustart/Shutdown, kein Image/Release/Tag. Nutzerprüfung der neuen
Playerbedienung und Kapitelstriche bleibt offen.

## 47. Loslassen und stabiles Bild beim Sprung

22.12.2026 · Version **0.1.25**, Basis `e2a5cb6` plus Arbeitsbaum auf `dev`.
Nutzerauftrag: Hoch = nächstes Kapitel, Runter = vorheriges Kapitel, animierte
Zielwahl während des Haltens und ein Sprung beim Loslassen. Bild während der
Vorbereitung und des Decoderwechsels erhalten, kein Wechsel zum Menühintergrund.
[Bedienvertrag](PLAYBACK_SEEKING.md).

| ID | Prüfung | Tatsächliches Ergebnis |
| --- | --- | --- |
| SEEK25-01 | Hoch vorwärts, Runter rückwärts; erster Pfeil zeigt nur die Leiste | Native Zustandsregression bestanden. Echter KMS-/CEC-Adapterlauf bestätigt Kapitelziele 5/0 Sekunden; erster horizontaler Pfeil ohne Sprung |
| SEEK25-02 | Gedrückt/Wiederholt/Losgelassen über gemeinsame USB-/CEC-Logik | Portable Regressionen und echter Kernel-Ereignislauf bestanden: 1,3 Sekunden halten ohne Sprung, Loslassen übernimmt genau einmal |
| SEEK25-03 | Falsche Loslasstaste, kurze RC-Lücke, fehlendes Loslassen, Zurück und Gerätewechsel | Native Zuordnungs-, RC-Lücken- und Watchdog-Regressionen bestanden; echte gehaltene Vorschau mit Zurück verworfen, ohne nachträglichen Sprung. Gerätewechsel liefert Abbruch; physischer Kabeltest bleibt offen |
| SEEK25-04 | Zielbalken bei Halten und einzelne Kapitelmarke | Zeitbasierte Zielwahl und private Slint-Animation implementiert. Native Hold-/Kapitelregressionen bestanden, Fokus und Hilfe in 1080p/720p sichtbar. Bewegungswirkung am TV bleibt SEEK25-11 |
| SEEK25-05 | Ein Standbild, Crop/PAR und schwarze Ränder | Zwei neue GStreamer-/Geometrieregressionen bestanden. Reale KMS-/DMABuf-Bilder bei lokalen und HTTP-Sprüngen erfasst und erst bei neuem Videobild freigegeben; keine dauernde CPU-Videokopie |
| SEEK25-06 | Verzögerte Vorbereitung, angehaltener MP4-Start und schnelle Folgesprünge | Echter Controller mit Loopback-Jellyfin-Testserver: gehaltenes Bild während Vorbereitung und Decoderwechsel, kein normaler Menü-/Abschlusspfad bei Sprüngen. Nächster Decoderwechsel wartet auf erstes neues Bild |
| SEEK25-07 | Serverfehler, echte Anfrage-Zeitüberschreitung und Abbruch | 503 und absichtlich über sechs Sekunden verzögerte Antwort geprüft: alter Player bleibt erhalten, erneuter Sprung möglich. Zurück bricht laufende Vorbereitung ab; verspätete Antwort startet keinen Ersatzstream |
| SEEK25-08 | Pause/Fokus und Reihenfolge der Meldesitzungen | Pausierte und laufende Sprünge bestanden. Fokus übernommen, echte Testservermeldungen bestätigen Stop der alten Sitzung vor Start der nächsten. Neue Vorschau läuft unabhängig von wartender Übergabe |
| SEEK25-09 | Native Prüfungen, echtes HTTP, Version und Quellgleichheit | Format aller Rust-Quellen, Core-/GUI-Clippy, 51 Core- und 110 reguläre GUI-Tests bestanden. Zwei explizite GUI-Prüfungen regulär ignoriert; Render und HTTP-Decodertest separat ausgeführt. 58 Ansichten, gezielte Sichtprüfung bei 1080p/720p; regulärer Artefaktbuild opt-level=1 |
| SEEK25-10 | Geschützte Aktivierung und Rückkehr | Nach Vorschau aktiviert: tatsächliche Binärdatei/hash/-version, enabled/active, NRestarts=0, unveränderte Sitzung/Anzeige-/Servereinstellungen und Vorgänger 0.1.24 geprüft. Unveränderte Wiederholung ohne Prozesswechsel, --recover bestätigt committed |
| SEEK25-11 | Physische Fernbedienung, Zielanimation und Bildwechsel am TV | Nutzer bestätigt nachfolgend die Navigation unter 0.1.25 grundsätzlich; weitere Verbesserungen werden verschoben. Detaillierte Bild-/A/V-Nachtests bleiben offen, aus der allgemeinen Bestätigung keine vollständige Abnahme ableiten |

Code-SHA-256 `c67666aaf1a0136df29e79fdc02d171d6ea2c753ca1b22463d9a7d67e76ca9b5`,
Binär-SHA-256 `609885d8c65005a18d4a2675d938a34a9c44f13d2d6815c3b703950089e186a4`.
Codekennung umfasst die eingefrorenen Nicht-Markdown-Dateien; alle Dateien sind
im Quellmanifest enthalten. Finale Quellen mit dem tatsächlich nativ geprüften
Buildstand verglichen, zweimalige atomare Quellvorbereitung unverändert geprüft.
Dokumentation im Snapshot beschreibt die Vorbereitung; dieses Protokoll ergänzt
die tatsächliche Installation. Lokale Rohlogs und Gerätedaten bleiben außerhalb Git.

Erste native API-Prüfung wegen Animation einer Slint-Eingabeeigenschaft
fehlgeschlagen; auf private Anzeigeeigenschaft verlegt und erfolgreich wiederholt.
Erster Controller-Testserver wegen falscher Produktkennung zurückgewiesen;
Fixture korrigiert, ohne die App-Validierung zu lockern. Danach fand die
Standbildprüfung einen schnellen zweiten Kapitelsprung vor dem ersten neuen Bild.
Zusätzliche Bildbereitschaft und MP4-Startbarriere implementiert; native Prüfungen,
Render, Artefaktbuild und gesamte KMS-/Controller-Serie erfolgreich wiederholt.
Nach isolierten Gerätetests bisherige 0.1.24 jeweils wieder gestartet.

Echtes Jellyfin-HTTP: MP4 und TS jeweils 160 Hardwarebilder, Pause/Fortsetzen und
weitere 80 Bilder nach Ziel 30 Sekunden, null Drops; gespeicherte Serverpositionen
unverändert. Erste Bilder nach 1872/1677 ms, Folgepositionen 33/34 Sekunden.
MP4 ohne Pufferunterbrechung, TS eine Unterbrechung; Prüfung parallel zum nativen
Artefaktbuild, keine A/V- oder Langzeitabnahme daraus. Controller-Fehlerfälle nutzen
ausschließlich eine private Loopback-Sitzung, keine echten Fortschrittsmeldungen.

Tatsächliche Aktivierung über den journalisierten Installer, unveränderte
Wiederholung und --recover-Abschluss nachgeprüft. CEC-Eingabe, verfügbare
Routingbeobachtung und Bibliotheksstart nachgewiesen. Keine OS-/SSH-/Netzwerk-
oder Kontenänderung, kein Pi-Neustart/Shutdown und keine Release-/Tag-Erzeugung.
Weitere physische CEC-/P2-, Kabel-, Standby-, A/V- und Langzeitprüfungen bleiben offen.

Nach Aktivierung zunächst Fehlerseite bei der Serverprüfung und wartende
CEC-Quellenauswahl. Lesende API-Prüfung danach: Serverkennung und Nutzer passen,
Sitzung/Dateirechte gültig, alle vier Bibliotheken erreichbar. Anschließend
TV-Auswahl, eine Quellenmeldung und eingehende CEC-Tasten beobachtet; derselbe
App-Prozess verbindet vier Bibliotheken und öffnet Inhalte/Details. Eine
vorsorglich vorbereitete Wiederholung brach vor jeder Tasteneinspeisung ab,
weil die Verbindung bereits bestand. Startfehler damit als vorübergehender
Befund dokumentiert; keine neue automatische Fehlerursache behauptet.
Aktivierung gegen 21:39 MEZ, Nachprüfung gegen 21:42 MEZ; NRestarts=0.

Spätere lesende Nachprüfung während der TV-Bedienung: derselbe verifizierte
App-Stand, zehn Sprünge am echten Server, zehn erfasste Standbilder, keine
fehlgeschlagene Standbildübernahme und kein Playerfehler; insgesamt 13
Streamstarts. CEC-Tasten, zwei TV-Auswahlereignisse und eine Quellenmeldung
protokolliert. Dienst weiterhin enabled/active, NRestarts=0, Journal committed,
Vorgänger erhalten. Daraus keine Aussage über sichtbares Flackern ableiten;
SEEK25-11 bleibt bis zur konkreten Rückmeldung offen.

## 48. Bewertung eines festen Image-Nutzers

Version **0.1.25** · [Bewertung und Folgeschritte](IMAGE_USER.md).

| ID | Prüfung | Ergebnis |
| --- | --- | --- |
| IMGUSR25-01 | Image- und Erststartvertrag lesen | Gesperrtes offizielles pi-Skelett wird geprüft; Erststart erfordert eingerichteten UID-1000-Nutzer mit passendem Home und gültiger Shell |
| IMGUSR25-02 | Fester Anwendungsnutzer vs. gemeinsames Passwort | Fester Name jellybox ist sinnvoll. Für öffentlichen Download gesperrte Passwortanmeldung und optionalen persönlichen Wartungszugang empfohlen; gemeinsames bekanntes Passwort bei aktivierter SSH-Passwortanmeldung eröffnet denselben Zugang im LAN |
| IMGUSR25-03 | Tatsächliche Umsetzung unterscheiden | Bewertungsauftrag dokumentiert; kein Konto, Passwort, SSH-Dienst oder Image geändert. Autostart ohne Benutzereingabe verlangt eine eigene Änderung und frische Image-Abnahme |
| IMGUSR25-04 | Nachfolgender Nutzerauftrag | Fester Nutzer jellybox und gewünschte Testpasswort-Vorgabe als nächster Umsetzungsschritt auf dev beauftragt, nach der aktuellen Main-Übernahme und dem Image. Erststart-/Imager-Anpassung und frische Kartenprüfung dazugehören; noch nicht im aktuellen Image umgesetzt |

## 49. Main-Image nach Navigationsprobe

22.12.2026 · Version **0.1.25**. Nutzer bestätigt die Navigation grundsätzlich;
weitere Verbesserungen werden verschoben. Auftrag: geprüften Entwicklungsstand
regulär nach `main` übernehmen und ein neues vollständiges Client-Image erstellen.
Basis `73da00e` auf `dev`; der auf dem Pi getestete Anwendungscode bleibt erhalten.
Die Rückmeldung bestätigt nicht ausdrücklich jeden Bildwechsel oder die gesamte
A/V-/CEC-/P2-Serie. Fester Nutzer und Testpasswort sind beauftragte Dev-Folgearbeit,
noch kein Bestandteil dieses Images.

| ID | Prüfung | Stand |
| --- | --- | --- |
| REL25-01 | Nutzerprobe und künftigen Dev-Auftrag dokumentieren | Navigation grundsätzlich bestätigt; feste Benutzer-/Passwortvorgabe für nächsten Dev-Schritt festgehalten |
| REL25-02 | Main-Historie erhalten, reguläre Übernahme mit eindeutigem Quellstand | PR 5 erfolgreich geprüft und regulär gemergt: 0530c0d197e3. Beide Eltern d6400d4 und 1692425 erhalten, kein Reset/Force-Push |
| REL25-03 | Nativer ARM64-Clientbau, Format/Clippy/Core-/GUI-/Werkzeugtests | PR und Main erfolgreich: Format, Clippy Core/GUI, 51 Core- und 110 reguläre GUI-Tests. 87 Pythonfälle ausgeführt: 86 bestanden, ein PowerShell-Fall unter Linux übersprungen; zwei explizite GUI-Prüfungen regulär ignoriert |
| REL25-04 | Image-Bau, Dateisystem, Bibliotheken, Erststart-/Neustart-Containerprüfung | PR und Main erfolgreich. 6-GiB-Client-Image, feste OS-Basis, Laufzeitbibliotheken/Plugins, ext4 und Prüfsummen geprüft; zwei Containerstarts mit SSH-Banner, UID-1000-Launcher und stabilen Hostschlüsseln. Imager-Nutzer/Player simuliert, keine neue Pi-Abnahme |
| REL25-05 | Version/Commit/Assets und Prüfsummen zum veröffentlichten Download | v0.1.25 als Vorabrelease veröffentlicht. Main, Tag und Buildnachweis stimmen überein; alle 8 Downloads lokal geprüft, Quellmanifest mit 128 Git-Dateien abgeglichen. Image-SHA-256 nach Download bestätigt |
| REL25-06 | Rückkehr auf dev und Main-Abgleich, Folgearbeit vorgemerkt | Main und Dev nach Merge per Fast-forward angeglichen und Dev gepusht; abschließendes Prüfprotokoll auf Dev ergänzt. Fester Nutzer/Testpasswort als nächster Umsetzungsschritt dokumentiert. Keine Konten-/Passwort-/SSH-Änderung auf bestehendem Pi |

Der auf Linux übersprungene PowerShell-Manifesttest wurde zusätzlich unter Windows
mit dem echten Hilfsskript an temporären Testdateien erfolgreich ausgeführt.

Nachweise: [PR 5](https://github.com/know-how-schmiede/JellyBox/pull/5),
[PR-Client-/Image-Lauf](https://github.com/know-how-schmiede/JellyBox/actions/runs/51166885570),
[PR-Grundsystemlauf](https://github.com/know-how-schmiede/JellyBox/actions/runs/51166885950),
[Main-Build 51168893967](https://github.com/know-how-schmiede/JellyBox/actions/runs/51168893967)
und [Release mit Downloads](https://github.com/know-how-schmiede/JellyBox/releases/tag/v0.1.25).

Release-Commit und Tag: `0530c0d197e3c0c2a2abab404e2e7557f6a66ad6`. Downloadname:
`jellybox-0.1.25-ee464b68f441-arm64-client.img.xz`, komprimiert 1080624304 Byte,
entpackt 6442450944 Byte. Image-SHA-256:
`f1e3f5fc29f778b28af5f8709d0b472d7dc306a7eaebcc8001373a8e38aff433`.
Der neu gebaute Client hat Binär-SHA-256 `ac965a7cf813de897afe0a313a0c2a9dee7bef912552a1a85931590384543c0f`;
das ist ein gesonderter CI-Build, kein neuer Installationsnachweis auf dem Pi.
Der Codevergleich der Nicht-Markdown-Dateien ohne Dokumentationsscreenshots
entspricht weiterhin c67666aaf1a0 aus Abschnitt 47.

Alle Release-Dateien einschließlich SHA256SUMS lokal heruntergeladen und gegen
die Prüfsummen sowie die von GitHub aufgezeichneten Upload-Digests geprüft.
Quellmanifest zusätzlich Datei für Datei mit dem festgehaltenen Git-Commit
abgeglichen. Gemäß Aufbewahrungsregel danach vier erfolgreiche lokale Images
behalten; 1 ältere gültige Image-Datei(en) entfernt,
Quellarchive und kleine Nachweise erhalten. Keine SD-Karte beschrieben, kein
Pi neu gestartet oder aktualisiert. Die zwischenzeitlich lokal erschienene
BUGFIXIG.md bleibt als separate Nutzeränderung unberührt und uncommittet.

## 50. Oberflächenkorrekturen und Systeminfos

Auftrag: [BUGFIXIG.md](../BUGFIXIG.md). Je Punkt eigene Version und eigener Commit auf dev.
Die folgenden Umsetzungen sind bis zur nativen Prüfung Kandidaten. Bestehende Geräteabnahmen
werden nicht übertragen. TV-Sichtprüfung, neues Image und frische SD-Karte folgen getrennt.

| ID | Version | Änderung | Prüfung und offener Nachweis |
| --- | --- | --- | --- |
| BUG01 | 0.1.26 | Mintfarbener Fokus mit dunkler Schrift und weißem Rahmen | Native ARM64-Formatprüfung, Clippy und Tests ohne/mit gui bestanden (47 Basis- und 105 GUI-Tests, CLI-Tests); Layoutlauf bestanden (58 Bilder in 1080p/720p), Version geprüft. Quellmanifest 7b44a8e3d294. TV-Abnahme offen. |
| BUG02 | 0.1.27 | Abgerundete Vorschaubilder mit 20-Pixel-Kartenradius | Native ARM64-Formatprüfung, Clippy und Tests ohne/mit gui bestanden (47 Basis- und 105 GUI-Tests, CLI-Tests); Layoutlauf bestanden (58 Bilder in 1080p/720p), Version geprüft. Quellmanifest 9c5eeaf8fd87. TV-Abnahme offen. |
| BUG03 | 0.1.28 | Ausgewählter Titel mit Metadaten, Abspielen, Fortsetzen und Details | Native ARM64-Formatprüfung, Clippy und Tests ohne/mit gui bestanden (47 Basis- und 107 GUI-Tests, CLI-Tests); Layoutlauf bestanden (62 Bilder in 1080p/720p), Version geprüft. Quellmanifest 28b0678456ce, formatierter Code 0c810f458f7f. TV-Abnahme offen. |
| BUG04 | 0.1.29 | Titeldetails mit Poster, Metadaten und seitenweiser Beschreibung | Native ARM64-Formatprüfung, Clippy und Tests ohne/mit gui bestanden (47 Basis- und 108 GUI-Tests, CLI-Tests); Layoutlauf bestanden (64 Bilder in 1080p/720p), Version geprüft. Quellmanifest 7a55d7abf408, formatierter Code 06257690ad16. TV-Abnahme offen. |
| BUG05 | 0.1.30 | Sichtbare Bilder zuerst, anschließend eine vollständige nächste Rasterzeile vorladen | Native ARM64-Formatprüfung, Clippy und Tests ohne/mit gui bestanden (47 Basis- und 109 GUI-Tests, CLI-Tests); Layoutlauf bestanden (64 Bilder in 1080p/720p), Version geprüft. Quellmanifest df2f1087d0c7, formatierter Code 0b0a540c35b3. TV-Abnahme offen. |
| BUG06 | 0.1.31 | Pi-Modell, System, Temperatur, RAM, SD-/Laufwerksplatz und Betriebszeit | Native ARM64-Formatprüfung, Clippy und Tests ohne/mit gui bestanden (47 Basis- und 113 GUI-Tests, CLI-Tests); Layoutlauf bestanden (68 Bilder in 1080p/720p), Version geprüft. Quellmanifest a249f00479a8, formatierter Code ba64e7b66af4. TV-Abnahme offen. |

### Geplanter TV-Prüfumfang und Detailfälle

| Fall | Nutzerbeobachtung am tatsächlich aktivierten Stand |
| --- | --- |
| BUG01 | Menüs, Einstellungen, Bestätigung und Player: Mint, dunkle Schrift und genau ein weißer Fokusrahmen |
| BUG02 | Poster und Karten: vier runde Bildecken, kein Bildausschnitt oder Fokusrahmen abgeschnitten; auch fehlende Bilder prüfen |
| BUG03 | Ausgewählter Titel und Metadaten wechseln mit; langer Titel lässt den Seitenzähler frei. Abspielen beginnt vorn, Fortsetzen nutzt die gespeicherte Position. Hoch/Runter zwischen Karte, Titelaktionen und Kopfzeile prüfen |
| BUG04 | Poster links, Metadaten/Beschreibung rechts; Beschreibung vollständig durchblättern. Zurück erhält Karte und Seite, nach Wiedergabe stimmt der Fortschritt. Fehlendes Poster/Beschreibung prüfen |
| BUG05 | Über mehrere Zeilen mit echten Bildern scrollen, anschließend Seitenwechsel und Listenansicht prüfen. Flüssigkeit, Netzwerkfehler und Speicherverbrauch beobachten |
| BUG06 | Einstellungen → Pi und System: aktuelle Werte plausibel, Änderungen innerhalb etwa fünf Sekunden sichtbar, Aktualisieren und Zurück funktionieren; ungespeicherte Anzeigeauswahl bleibt erhalten |

Bisherige offene Bild-/A/V-, Player- und CEC-Serien bleiben unabhängig bestehen;
insbesondere [Loslassen und Bildwechsel](#47-loslassen-und-stabiles-bild-beim-sprung)
und [CEC-Wiederherstellung](#45-fortsetzbare-updates-und-cec-wiederherstellung).
Ein Dienststart oder Softwarebild ersetzt keine Nutzerbeobachtung am Fernseher.
Danach folgt der ausdrücklich gesonderte neue Image-/SD-Kartentest einschließlich
des [festen Image-Nutzers](IMAGE_USER.md#beauftragter-nächster-schritt-auf-dev).

### Aktivierung des Gesamtstands

Abschlussabgleich 2026-12-23T14:57:39+01:00: Version **0.1.31**, Code **ba64e7b66af4**,
optimierte ARM64-Binärdatei **385a9bc0d0a7**. Alle sechs Punkte sind
in diesem Gesamtstand auf dem bestätigten Entwicklungs-Pi aktiviert. Der Installer
hat geordnet von 0.1.25 umgeschaltet und Grafikbereitschaft geprüft; der Vorgänger
ist erhalten. Das Journal ist mit committed/verified_target abgeschlossen und der
laufende Zielprozess erneut verifiziert. Benutzerdienst aktiv/aktiviert, keine
automatischen Neustarts; tatsächliche Prozessdatei, Binärhash, Versionsabfrage und
GUI-Startprotokoll stimmen überein. Private Sitzung sowie Anzeige- und
Servereinstellungen sind unverändert.

Die erste nachgelagerte Startlog-Prüfung las ein leeres Benutzerjournal. Der
lesende Abgleich mit dem Systemjournal und _SYSTEMD_USER_UNIT/Prozess-ID bestätigte
die Startmeldung; die Installation war bereits erfolgreich abgeschlossen.
Native Tests: 47 Basis- und 113 GUI-Tests sowie 4/5 CLI-Tests bestanden. Der
explizite Software-Layoutlauf erzeugte 68 Bilder in 1080p/720p; neue Systeminfos
und ihr Menüeintrag wurden visuell geprüft. Lokale Dokumentationsprüfung:
Links/Anker und Codeblock-Paare geprüft, Git-Diff ohne Formatfehler.
Die physische Menü-/Bild-/Ton-/CEC- und Nutzersichtprüfung bleibt beim gemeinsamen
TV-Durchgang offen. Neues Image, frische Karte und fester Image-Nutzer folgen danach.

### Nutzerbestätigung des Gesamtstands

23.12.2026: Der Nutzer bestätigt, dass die einzelnen sechs umgesetzten Punkte auf
dem Pi laufen, und gibt die Fortsetzung mit dem Image frei. Bezug ist der oben
nachgewiesene aktive Gesamtstand **0.1.31**, Code **ba64e7b66af4**. Die neu im
Bugfixdokument ergänzten offenen Wünsche gehören nicht zu dieser Bestätigung.
Die Rückmeldung schließt den grundlegenden Funktionsdurchgang von BUG01–BUG06 ab;
sie belegt keine einzeln protokollierten Fehlbild-, Speicher-, A/V- oder CEC-Serientests.

## 51. Fester Image-Nutzer und neues Testimage

Auftrag: [Image-Nutzer](IMAGE_USER.md). Neue Version **0.1.32** auf `dev`;
Entwicklungs-Pi unverändert mit bestätigter 0.1.31. Der öffentliche ARM64-Build
enthält das feste, zunächst passwortgesperrte App-Konto. Die beauftragte
Testpasswort-Vorgabe wird ausschließlich in einer lokalen Imagekopie ergänzt.

| ID | Prüfung | Ergebnis |
| --- | --- | --- |
| IMGUSER01 | Fester Nutzer jellybox/UID 1000, eigenes Home, Grafik-/Ton-/Eingabegruppen, kein sudo und kein SSH-Login | Bestanden im ARM64-Imagebau und unabhängig in der lokalen Imagekopie geprüft; reale Gerätebedienung offen |
| IMGUSER02 | Ohne Imager-Konto sowie mit optionalem Wartungskonto: reale Cloud-init-Nutzerbehandlung, kein Umbenennen/Überschreiben von jellybox, Wartungs-sudo nur mit eigenem Passwort | Bestanden mit tatsächlichem Cloud-init-Nutzermodul in getrennten Overlays; reservierter App-Name abgewiesen, keine NOPASSWD-Regel |
| IMGUSER03 | Je zwei Systemd-Testboots, Autostart ohne Login, eigene und rebootstabile SSH-Hostschlüssel, produktives Image ungestartet | Vier Boots bestanden: ohne Anpassung SSH inaktiv, mit aktivierter Wartung SSH aktiv und App-Login ausgeschlossen; Hostschlüssel je Variante rebootstabil. Keine Hardwareabnahme |
| IMGUSER04 | Lokale Passwortvorgabe: nur gesperrtes App-Konto verändern, Rechte/andere Konten erhalten, App unverändert, neue vollständige Prüfsummen | Bestanden: Standard-libcrypt bestätigt lokal die hinterlegte Vorgabe, Rechte/andere Konten geschützt, App unverändert, komprimierte und entpackte Prüfsummen unabhängig geprüft. Reale Anmeldung bleibt IMGUSER05 |
| IMGUSER05 | Frische Karte ohne Imager-Benutzereingabe: LAN, Autostart, App-Nutzer, lokale Anmeldung, TV-Menü/Bild/Ton/CEC und Neustart | Offen; tatsächlicher Pi-/Nutzertest erforderlich |
| IMGUSER06 | Frische Karte mit optionalem Wartungsnutzer und WLAN/SSH: getrennte Konten, eigene Anmeldung, App bleibt jellybox, Neustart | Offen; tatsächlicher Imager-/Pi-/Nutzertest erforderlich |

Die vollständige Cloud-init-Bootreihenfolge und Raspberry-Pi-Hardware werden vom
Container nicht abgenommen. Die begrenzte Ausschaltregel bleibt ein gesonderter
lokaler Einrichtungsschritt. Kein Neuschreiben einer Karte und keine Änderung
am vorhandenen Pi-Konto aus dem Image-Build ableiten.

### Erzeugtes und lokal geprüftes Testimage

23.12.2026: Version **0.1.32**, Buildcommit **ef9d40fc195f3ebfc3022538a5a43821262d80b4**.
[Abschließender ARM64-Lauf 51371373741](https://github.com/know-how-schmiede/JellyBox/actions/runs/51371373741) erfolgreich:
90 Python-Tests (eine fehlende PowerShell-Umgebung ausgenommen), Rust-Formatprüfung,
Clippy ohne/mit GUI, 47 Basis- und 113 GUI-Tests sowie 4/5 CLI-Tests bestanden;
zwei weitere GUI-Prüfungen sind regulär ignoriert. Die unveränderte Oberfläche
war im vorherigen Pi-Durchgang einschließlich des expliziten Layoutlaufs geprüft.
Der PowerShell-Imager-Test ist zusätzlich auf Windows bestanden. Native Pi-Prüfung
am vorbereiteten Stand: 89 Werkzeugtests mit vier umgebungsbedingten Ausnahmen,
Formatprüfung, Clippy, 47 Basistests, vier CLI-Tests, Versionsabfrage und Textdemo.
Die Pi-OS-Kennung des neuen Cloud-init-Adapters und die Ablehnung reservierter
Konten sind zusätzlich mit der tatsächlichen Pi-Installation lesend geprüft.

Quellmanifest **e454c0fb08388388fce8663532ebe4544dd9d7e59a9b3272406cae99391b18aa**; ARM64-Binärdatei
**7a37d6cdf27ce34198c9ef66565d9ff8a97f586049e67e04c9f5bb8a0b7b1c67**. Das heruntergeladene öffentliche Artefakt
ist vollständig geprüft, einschließlich des exakten Git-Baums und Quellarchivs.
Es enthält das feste Konto mit gesperrtem Passwort. Keine Veröffentlichung und
kein Tag erzeugt; das Main-Release bleibt unverändert.

Lokale Testkopie: `.build/test-0.1.32-ef9d40fc195f/`.
Datei: `jellybox-0.1.32-e454c0fb0838-arm64-client.img.xz`, komprimiert **1056386588 Byte**,
entpackt **6442450944 Byte**. Image-SHA256:
`d41fe8f961fd6623a4469dd02772f2f9fba172214d422881285b0c3ce1657eb4`. Das passende lokale Imager-Manifest sowie Anleitung,
Prüfsummen und Quellnachweise liegen im selben Ordner. Das lokale Passwort wird
nicht dokumentiert; nur sein Übereinstimmungsergebnis ist lokal festgehalten.
Die Testkopie ist ausdrücklich nicht zur öffentlichen Verteilung vorgesehen.

Unabhängige lokale Rückleseprüfung: XZ-Daten und sämtliche Artefaktprüfsummen,
vollständiger entpackter Hash, Bootmarker, festes Konto, Standard-libcrypt-
Passwortprüfung, unveränderte App sowie noch uninitialisierte Geräteidentität
ohne Hostschlüssel bestanden. Nur Image-Dateien wurden geöffnet; keine Karte
beschrieben. Entwicklungs-Pi weiterhin mit bestätigter 0.1.31, keine Konto-,
SSH- oder Dienständerung. Vier erfolgreiche lokale Images werden beibehalten;
erkannte ältere Images nur nach erfolgreichem Abschluss bereinigt.

Offen bleiben IMGUSER05/06: neue Karte tatsächlich schreiben, vollständiger
Imager-/Cloud-init-Boot, lokale Anmeldung, Netzwerk, TV-/CEC-/A/V-Prüfung und
Neustart. Die begrenzte Ausschaltfreigabe auf der neuen Karte separat einrichten.

## 52. Ausschalten direkt im frischen Image

Nutzerrückmeldung zum neuen Image: grundsätzlich funktionsfähig, aber Jetzt
ausschalten funktioniert weiterhin erst nach SSH-Nacharbeit. Die Rückmeldung
ersetzt keine detaillierten IMGUSER-/A/V-/CEC- oder Halt-/Wiederanlaufnachweise.

Korrektur **0.1.33**: Die bestehende Regel für den festen App-Nutzer wird beim
Image-Bau installiert. Keine Regeländerung oder Shutdown auf dem Entwicklungs-Pi.

| ID | Prüfung | Ergebnis |
| --- | --- | --- |
| IMGPWR01 | Root-eigene Regel nur für jellybox und dessen Benutzerdienst im Image; keine sudo-Änderung | Bestanden: Regel root-eigen, 0644 und bytegleich zur begrenzten Vorlage im fertigen Testimage; App ohne sudo |
| IMGPWR02 | Echte Polkit-Abfrage aus dem Dienst: power-off und power-off-multiple-sessions erlaubt, reboot und power-off-ignore-inhibit nicht zusätzlich erlaubt | Bestanden: tatsächliche Polkit-Antworten auf allen vier Containerstarts, ohne PowerOff-Aufruf |
| IMGPWR03 | Gleicher Nutzer außerhalb des Diensts und anderer Nutzer ohne Freigabe durch die Image-Regel | Bestanden: gleiche UID außerhalb der Dienst-Cgroup und nobody verweigert; tatsächliche Polkit-Abfragen |
| IMGPWR04 | CanPowerOff aus dem Benutzerdienst bestätigt yes auf beiden Boots ohne Anpassung und mit Wartungskonto | Bestanden: tatsächliche logind-Antwort yes auf beiden Boots je Konto-Variante; echter Pi-Halt nicht geprüft |
| IMGPWR05 | Neue Karte ohne SSH-Nacharbeit: Abbrechen vorausgewählt, Jetzt ausschalten beendet die App geordnet und Pi hält; danach manueller Wiederanlauf und Autostart | Teilbestanden: Nutzer bestätigt Abschalten direkt nach Hochfahren des neuen Images 0.1.33; anschließender manueller Wiederanlauf und Autostart noch nicht bestätigt |

Der normale automatische Full-Shutdown-Modus bleibt gesperrt. Die Imagekorrektur
betrifft ausschließlich den ausdrücklich bestätigten manuellen Menüauftrag.

### Fertiges Testimage und offene Geräteprobe

23.12.2026: **0.1.33**, Buildcommit **17b5aca214931f72f5c4ec899590d04a8d8d013a**;
[erfolgreicher ARM64-Lauf 51422679633](https://github.com/know-how-schmiede/JellyBox/actions/runs/51422679633).
92 Python-Tests (eine fehlende PowerShell-Umgebung ausgenommen), Formatprüfung,
Clippy ohne/mit GUI, 47 Basis- und 113 GUI-Tests sowie 4/5 CLI-Tests bestanden;
zwei weitere GUI-Prüfungen regulär ignoriert. Der unveränderte GUI-Funktionscode
war zuvor auf dem Pi einschließlich explizitem Layoutlauf geprüft. Nativ auf dem
Pi für diese Version: 92 Werkzeugtests (vier Umgebungs-Ausnahmen), Formatprüfung,
Clippy, 47 Basistests, vier CLI-Tests, Versionsabfrage und Textdemo bestanden.

Vier Containerstarts mit echten Polkit-/logind-Diensten bestätigen die
Menüberechtigung ohne nachträgliche Einrichtung. Die beiden Ausschaltaktionen
sind innerhalb von jellybox.service erlaubt; Neustart und Inhibitor-Umgehung
sowie Aufrufer außerhalb der Dienst-Cgroup und nobody nicht durch die neue Regel
freigegeben. Der Test ruft keinen tatsächlichen Shutdown auf. Das Image bleibt
vor Erststart ohne Gerätekennung und Hostschlüssel.

Lokale Testkopie mit der bereits vereinbarten Passwortvorgabe:
`.build/test-0.1.33-17b5aca21493/`, Datei `jellybox-0.1.33-949ca391818b-arm64-client.img.xz`.
Komprimiert **1079774752 Byte**, entpackt **6442450944 Byte**;
SHA256 `2b4180f9ddfd41e0917b6c4c794a4c94e223e8ac93db16da857c34e7e69b6f5e`. Passendes Imager-Manifest liegt daneben.
Quelle **949ca391818b70233135f0584935e64161dccc99c1d7f3e6d2afc6db27828835**, Binärdatei **15a09aa89a6e24e146b5167c424db7831dbf7d08882b24e17860bb8c238ad10d**.
Öffentliches Actions-Artefakt, vollständiges Quellarchiv und Git-Baum geprüft;
die lokale Passwortkopie bleibt außerhalb öffentlicher Downloads.

Unabhängige Rückleseprüfung der fertigen Testkopie: alle Artefaktprüfsummen,
komprimierte/entpackte Daten, App, Regelinhalt und Rechte, Bootmarker, unveränderte
Geräteidentität sowie Übereinstimmung der hinterlegten Passwortvorgabe bestanden.
Keine SD-Karte beschrieben, keine neue Regel auf dem bestehenden Pi installiert,
kein Release oder Tag. Entwicklungs-Pi weiterhin mit bestätigter 0.1.31;
Nutzerrückmeldung zum zuvor vorbereiteten Image 0.1.32 grundsätzlich positiv,
Ausschalten darin vor dieser Korrektur nur mit Nacharbeit.

**Offen bleibt IMGPWR05:** Karte mit dem korrigierten Image neu schreiben,
Version kontrollieren, ohne SSH-Nacharbeit Jetzt ausschalten am TV bestätigen,
vollen Pi-Halt beobachten und den manuellen Wiederanlauf prüfen. Die bestehende
Karte erhält durch den Dateibuild keine Änderung. Kein automatischer Full-Shutdown
oder vollständiger P2-/CEC-/A/V-Nachweis aus dieser Korrektur.

### Nutzerbestätigung nach dem neuen Kartenstart

23.12.2026: Nutzer bestätigt: „Abschalten funktioniert jetzt direkt nach dem
Hochfahren mit den neuen Image.“ Zuordnung zum zuletzt bereitgestellten Testimage
**0.1.33**, Buildcommit **17b5aca214931f72f5c4ec899590d04a8d8d013a**,
Quelle **949ca391818b**. Der grundlegende manuelle Ausschaltablauf nach dem
Image-Start ist damit am Gerät bestätigt; die frühere SSH-Nacharbeit ist für
diesen geprüften Ablauf entfallen.

Die Rückmeldung enthält keine Bestätigung des anschließenden manuellen
Wiederanlaufs und Autostarts nach diesem Halt. Weitere Wiederholungen,
Abbruch-/Fehlerfälle und vollständige P2-/CEC-/A/V-Abnahmen bleiben getrennt.
Der automatische Full-Shutdown-Modus bleibt gesperrt.

Dokumentationsstand **0.1.34**; getestetes Image unverändert **0.1.33**.
Keine neue Image-Datei, Installation, Veröffentlichung oder Geräteaktion.

## 53. Startseite mit Filmrubriken

BUG08 · Implementierung 0.1.35. Reihenfolge: Angefangene Filme, Neu auf dem Server,
Favoriten. Standard jeweils 8, getrennt speicherbar von 1 bis 20. Zwei Rubriken
und bis zu fünf Karten je Zeile sichtbar; weitere Titel horizontal erreichbar.

| ID | Prüfung | Ergebnis |
| --- | --- | --- |
| HOME01 | Nutzerbezogene Resume-/Neu-/Favoritenabfragen, Sortierung, Grenzen | Bestanden, native Tests |
| HOME02 | Alte Einstellungsdatei erhält Standardzahlen; neue Werte gültig und dauerhaft | Bestanden, native Tests |
| HOME03 | Rubrikenwechsel, leere Rubriken, Details zurück mit gleicher Auswahl, Einstellungen | Bestanden, native Tests |
| HOME04 | Native Format-, Clippy-, Standard- und GUI-Tests; Softwarebilder bei 1080p/720p | Bestanden: Format/Clippy, 47 Basis-/119 GUI-Tests, 4/5 CLI-Tests, 76 Bilder |
| HOME05 | Echter Server am TV: Zuordnung, Titelzahlen, CEC-/USB-Bedienung, Wiedergabe und Rückkehr | Offen, Nutzerabnahme erforderlich |

Keine neue Image-/P2-/A/V-Abnahme. Aktive Installation während der getrennten
Buildprüfung unverändert. Quelle: Quellmanifest 7fa8dee9d76e, formatierter Code 8c43383dc00a. Dienst weiterhin aktiv mit 0.1.31. Softwarebilder mit fehlenden Bildern geprüft; der linksbündige Fortschrittsanker wird im folgenden Indikator-Schritt korrigiert.

## 54. Bildlaufleisten

BUG09 · Umsetzung 0.1.36 nach ausdrücklicher Nutzerfreigabe des gezeigten
[Konzepts](concepts/scrollbar-concept.md). Passive Anzeige rechts am Inhalt,
mintfarbener Schieber auf dunkler Spur; weißer Fokus bleibt beim Eintrag.

| ID | Prüfung | Ergebnis |
| --- | --- | --- |
| SCROLL01 | Native Format-, Clippy-, Standard- und GUI-Tests | Bestanden: 47 Basis-/119 GUI-Tests, 4/5 CLI-Tests; Format/Clippy |
| SCROLL02 | Lange Karten-/Poster-/Textlisten am Anfang und Ende; kurze und leere Liste ohne Leiste | Bestanden: 82 Bilder bei 1080p/720p |
| SCROLL03 | Lokale lange Liste mit nachfolgender Auswahl, Startseite mit Rubrikenwechsel, Einstellungen | Bestanden: 82 Bilder bei 1080p/720p |
| SCROLL04 | TV: Leiste sichtbar, Abstand zum Inhalt, Fokus und Navigation unverändert, Seitenwechsel | Offen |

Die Leiste im Raster zeigt ausschließlich den Ausschnitt der geladenen Seite.
Der links beginnende Startseiten-Fortschritt wird in diesem Indikator-Schritt
mitkorrigiert. Geräteabnahme bleibt getrennt; keine Image-Erstellung.

Quelle BUG09: Manifest 5cdd21520eed, formatierter Code 436f3a6a597b. Sichtkontrolle umfasst Listenende, kurze und leere Listen, lokale lange Liste sowie Startseiten-Fortschritt mit linkem Anker. App weiterhin 0.1.31, keine Aktivierung dieses Zwischenstands.

## 55. Gegliederte Einstellungen

BUG10 · 0.1.37. [Konzept](concepts/settings-concept.md) am 23.12.2026 gezeigt
und ausdrücklich freigegeben. Sechs Kategorien mit › öffnen eigene Seiten;
die rechte Box bleibt eine Vorschau ohne zweiten Fokus.

| ID | Prüfung | Ergebnis |
| --- | --- | --- |
| SETTINGS01 | Kategorien, klare Namen, Zurück auf richtige Kategorie und ursprünglichen Inhalt | Bestanden, native Regressionstests |
| SETTINGS02 | Speichern nur der Kategorie, Verwerfen, Schreibfehler, dauerhaft geladene Werte und neuer Startseitenabruf | Bestanden, native Regressionstests |
| SETTINGS03 | CEC-Neuverbindung, Serververwaltung, Hilfe und Systeminfos bleiben getrennt erreichbar | Bestanden, native Regressionstests |
| SETTINGS04 | Native Format-/Clippy-/Standard-/GUI-Tests und Softwarebilder bei 1080p/720p | Bestanden: 47 Basis-/124 GUI-Tests, 4/5 CLI-Tests; Format/Clippy und 84 Bilder |
| SETTINGS05 | Echter TV-Durchgang durch alle Kategorien, Werte speichern/verwerfen, Bibliotheks-/Startseitenrückkehr | Offen |

Keine neue Image-Erstellung. Geschützte Aktivierung und Quellkennung siehe unten. Ältere App-Versionen vor der Startseitenerweiterung
kennen das neue Feld home_counts nicht; beim Zurückwechseln kann deren
Standardansicht erscheinen. Eine unveränderte Einstellungsdatei bleibt erhalten.

Quelle BUG10: Manifest 2ea0fdb86601, formatierter Code 6f8c76d2631b. Tatsächliche 0.1.31-/0.1.37-Einstellungsleser nativ mit synthetischer Datei geprüft: alte Anzeigeauswahl beim Upgrade erhalten; älterer Leser lehnt neues Feld ab, verändert die Datei nicht; erneute neue Version liest Titelzahlen unverändert. Kein Eingriff in die echte Einstellungsdatei durch diesen Migrationstest.

### Aktivierter Gesamtstand nach BUG08–BUG10

Geschützter Wechsel am 2026-12-23T23:52:22+01:00 auf dem bestätigten Entwicklungs-Pi: regulärer ARM64-Release-Build opt-level=1; Version 0.1.37, Code 6f8c76d2631b, Binärdatei f98f01346530. Tatsächlicher Prozess/Hash und Grafik-Bereitschaft, enabled/active, NRestarts=0 und abgeschlossenes Journal geprüft. Sitzung, Anzeige- und Servereinstellungen hashgleich; Vorgänger 0.1.31 erhalten. Neue Startseite nach Anmeldung am echten Server erreicht; keine TV-/CEC-/A/V-Abnahme daraus abgeleitet.

Die Startseite wurde im Startprotokoll nach vier Bibliotheken und erfolgreichen
Rubrikenabfragen erreicht (24 geladene Filme über drei Rubriken, einschließlich
möglicher Mehrfachzuordnung). Das belegt den echten Serverabruf, keine visuelle
Zuordnung der Filme oder Fernbedienungsabnahme. Regulärer GUI-Testlauf:
124 bestanden, zwei Tests regulär ignoriert; Layout separat ausgeführt, der
zusätzliche Hardware-Zyklustest bleibt offen. Der nächste Nutzerdurchgang am TV
prüft gemeinsam HOME05, SCROLL04 und SETTINGS05. Danach folgt das gesonderte
neue Image mit SD-Karten-/Erststarttest.

## 56. Main-Release mit aktuellem dev-Stand

24.12.2026: Nutzer beauftragt ausdrücklich ein neues vollständiges Image,
regulären Merge von dev nach main und ein neues Release. Vorbereitung 0.1.38
auf Basis 000692f; Pi-Funktionsstand 0.1.37 bleibt unverändert. Enthalten sind
BUG01–BUG06, fester Image-Nutzer samt optionalem Wartungskonto, manuelles
Ausschalten im Image und BUG08–BUG10. Öffentliche Downloads erhalten kein
Testpasswort. Die drei mitgelieferten Testbild-Clips sind stumm; Tonprüfungen
benötigen eigene freigegebene Medien.

| ID | Prüfung | Ergebnis |
| --- | --- | --- |
| MAIN01 | Version/Cargo, Python-Werkzeugtests, Dokumentationslinks, Diff | Bestanden nativ in ARM64-CI; lokale Versions-/Link-/Diff-Prüfung bestanden. Erster Windows-Werkzeuglauf umgebungsbedingt nicht bestanden, siehe Timeline |
| MAIN02 | PR: ARM64-Format/Clippy/Core-/GUI-Tests und vollständiger Image-Bau einschließlich Boot-/Berechtigungsprüfungen | Bestanden: [PR-Lauf](https://github.com/know-how-schmiede/JellyBox/actions/runs/51594356179) |
| MAIN03 | Regulärer PR-Merge; Main-Lauf, Tag und Release an denselben Commit gebunden | Bestanden: [PR 6](https://github.com/know-how-schmiede/JellyBox/pull/6), [Main-Lauf](https://github.com/know-how-schmiede/JellyBox/actions/runs/51595859600), [Release](https://github.com/know-how-schmiede/JellyBox/releases/tag/v0.1.38); Commit 761823689233 |
| MAIN04 | Öffentliche Assets lokal herunterladen, SHA256/Quellarchiv/Git-Baum und Imager-Manifest prüfen | Bestanden: acht Assets, vollständige XZ-/Rohimageprüfung und Quellarchiv/Git-Baum; Manifest erzeugt und gegen Image geprüft |
| MAIN05 | Neue Karte, Erststart und Wiederanlauf; HOME05, SCROLL04, SETTINGS05 und TV-/CEC-/A/V-Nachtests | Offen, keine neue Nutzerabnahme |

Kein Kartenschreiben, keine Konten-/SSH-Änderung und keine Aktivierung auf dem
Entwicklungs-Pi im Rahmen dieser Veröffentlichung. Automatischer Full Shutdown
bleibt gesperrt. Frühere Gerätebeobachtungen behalten ihre konkrete Version.

### Veröffentlichungs- und Downloadnachweis

Release **0.1.38**, Main-/Tag-Commit **761823689233937ffdab7c93cbadfb602f7a3562**.
Veröffentlicht am **2026-12-24T13:45:13Z** (UTC).
Vollständiger Main-Lauf [51595859600](https://github.com/know-how-schmiede/JellyBox/actions/runs/51595859600); source, client, image und publish
erfolgreich. PR-Lauf [51594356179](https://github.com/know-how-schmiede/JellyBox/actions/runs/51594356179)
ebenfalls erfolgreich. Der zusätzliche Bootstrap-PR-Workflow ist erfolgreich;
nach der letzten reinen README-Korrektur waren seine Buildschritte übersprungen.
Native PR-Prüfung: 92 Python-Werkzeugtests (eine umgebungsbedingte Ausnahme),
47 Basis- und 124 GUI-Tests bestanden, 4 CLI-Tests ohne GUI und 5 mit GUI bestanden; zwei gesonderte
GUI-/Hardwaretests regulär ignoriert. Formatierung und Clippy ohne/mit GUI bestanden.
Überholte Läufe für d5a4a36 wurden beendet; maßgeblich sind die genannten finalen
PR-/Main-Läufe. Eine unterbrochene lokale Statusabfrage wurde lesend fortgesetzt,
ohne Merge oder Workflow-Start unbestätigt zu wiederholen.

Lokaler Downloadordner: `.build/release-0.1.38-761823689233/`.
Image: `jellybox-0.1.38-dbcf20a88a34-arm64-client.img.xz`, komprimiert **1090552820 Byte**,
entpackt **6442450944 Byte**. Image-SHA256:
`d37d7a1be9b9552d8e56a6618111aa63562ce4f69fd3232f2e44029e8d426375`. Rohimage-SHA256:
`93e710f991c9254b05ac815a9820c06c21fc7f6fdbcd8fa5501486904a030d39`. Quelle **dbcf20a88a3487e481920167221a29afedf7ee41cac05a3ca647cb40be633d41**,
ARM64-Binärdatei **066a13f5aa868226b90353bbfd3b1a9206ce720114486e90f3501199e30e7f1b**.

Alle acht öffentlichen Asset-Digests und Größen sowie SHA256SUMS unabhängig
geprüft, 149 Quellarchivdateien bytegenau mit dem
Main-Git-Baum verglichen. 43 App-/UI-/Grafikdateien
stimmen mit dem nativ geprüften Pi-Funktionsstand 0.1.37 überein; eingebettete
Projektversion des neuen Builds ist 0.1.38. Vier Systemd-Startnachweise prüfen
Cloud-init-Nutzerbehandlung, stabile SSH-Hostschlüssel, getrennten Wartungszugang
sowie tatsächliche Polkit-/logind-Antworten für berechtigte und fremde Aufrufer.
Der Player ist darin simuliert; kein tatsächlicher Shutdown oder Pi-Hardwaretest.
Öffentliches App-Passwort gesperrt, App-SSH gesperrt und SSH standardmäßig aus.
Kein lokales Testpasswort veröffentlicht. Imager-Manifest am tatsächlichen
Downloadort erzeugt. Lokale Aufbewahrung auf vier erfolgreiche Images angewendet;
Quellarchive und Buildnachweise erhalten.

Kein Kartenschreiben, kein Pi-Update und keine zusätzliche Geräteabnahme.
Ergebnisdokumentation im selben Release-Arbeitspaket auf dev; das veröffentlichte
Release und sein Quellcommit werden dadurch nicht ersetzt.

## 57. Einsteiger-Dokumentation und Installationsrückmeldung

24.12.2026 · Dokumentationspaket 0.1.39. Nutzer bestätigt: Installation des
veröffentlichten Images 0.1.38 hat gut geklappt. Grundsätzliche Installation
damit bestätigt; keine zusätzlichen Detailangaben zu TV-/CEC-/A/V-Funktionen,
Wiederanlauf oder zu HOME05/SCROLL04/SETTINGS05 ableiten.

| ID | Prüfung | Ergebnis |
| --- | --- | --- |
| DOC39-01 | README enthält Funktionen, echte UI-Aufnahmen, Voraussetzungen und Installationskurzfassung | Bestanden: Inhalt geprüft, 3 unveränderte native UI-Aufnahmen mit Beispieldaten |
| DOC39-02 | Bisherige technische README-Inhalte erhalten, Links und Anker umgezogen | Bestanden: vollständige frühere Übersicht in PROJECT_STATUS.md, eingehende Anker angepasst |
| DOC39-03 | Aktuelle Anleitung: Release-Dateien, Manifest, LAN/WLAN, fester Nutzer, Quick Connect, Bedienung | Anhand vorhandener Werkzeuge und Menütexte überarbeitet; Quellen Imager/Jellyfin geprüft |
| DOC39-04 | Originale UI-Aufnahmen und Versions-/Cargo-Konsistenz, lokale Links, Markdown und Diff | Bestanden: 35 Markdown-Dateien, 587 lokale Links/Anker und Codeblock-Paare; Version/Cargo und Diff; Nutzerergänzungen unverändert |
| DOC39-05 | Neue Image-/Pi-Installation oder App-Laufzeitprüfung | Nicht ausgeführt; reiner Dokumentationsauftrag |

Die README verwendet drei unveränderte Aufnahmen des nativen Slint-Layouttests
von 0.1.37. Die entsprechende App-/UI-Funktion ist in 0.1.38 enthalten; keine
neuen GUI-Entwürfe als Screenshots ausgegeben. Synthetische Inhalte und
Dokumentationsadresse sind gekennzeichnet; [Herkunft im damaligen Dokumentationsstand](https://github.com/know-how-schmiede/JellyBox/blob/917ffc6f3c3c47f43796c854e0a65913b9ca8aff/docs/screenshots/ui/README.md).
Die historische SD-Schreibprobe bleibt mit Originalbildern erhalten und weist
auf die aktuelle Installationsanleitung hin. Kein neues Release, Image oder
Pi-Update; öffentliche Image-Dateien bleiben unverändert.

## 58. Designkonzepte für neun neue GUI-Punkte

24.12.2026 · Konzeptpaket 0.1.40, auf Basis des Dokumentationscommits 917ffc6.
Vier KI-Designentwürfe mit eingebautem Imagegen auf Grundlage tatsächlicher
nativer UI-Aufnahmen erstellt, in einem gezielten zweiten Durchgang vereinheitlicht
und visuell geprüft. [Bilder und verbindlicher Bedienplan](concepts/gui-round2/README.md).
Keine Umsetzung der neuen neun App-Punkte, keine Pi-Installation oder neue
Image-/Release-Erstellung. Die vorherige Installationsbestätigung zu 0.1.38
und Dokumentationsprüfung 0.1.39 bleiben getrennte Nachweise.

| ID | Prüfung | Ergebnis |
| --- | --- | --- |
| CONCEPT01 | Vier vollständige Bilder, lesbare Beschriftung, Karten-/Fokus-/Symbolkonzept, Abstände und Zweiteilung | Visuell geprüft; vier gewünschte Header-Icons vereinheitlicht; endgültige PNGs im Projekt gespeichert |
| CONCEPT02 | Alle neun Nutzerpunkte vollständig erhalten und eindeutig zugeordnet; Bedienung und Migration vor Umsetzung beschrieben | Bestanden: BUG11–BUG19 zu A–D zugeordnet; ursprüngliche Nutzerformulierungen vollständig abgeglichen; alle Checkboxen weiter offen |
| CONCEPT03 | PNG-Metadaten/Prüfsummen, Prompt-JSONs, Version/Cargo, lokale Markdown-Verweise und Diff | Bestanden: 4 PNGs samt SHA256/Abmessungen, 2 Prompt-JSONs, 36 Markdown-Dateien mit 603 lokalen Links/Ankern und Codeblock-Paaren; Version/Cargo und git diff --check |
| CONCEPT04 | Ausdrückliche Freigabe der Konzepte A–D durch den Nutzer | Am 24.12.2026 freigegeben; zusätzlich Icons für alle sieben Hauptmenüpunkte beauftragt. Keine Funktions-/TV-Abnahme daraus ableiten |
| CONCEPT05 | Native Rust-/GUI-/Hardwareprüfungen der neun Änderungen | Nicht ausgeführt; App-Anpassungen erst nach Konzeptfreigabe |

Nach der Freigabe jede Einzelumsetzung mit eigener neuer Projektversion,
eigenem Commit auf dev und Push zu GitHub führen. Pro Paket native Formatierung,
Clippy und Tests ohne/mit GUI sowie den betroffenen Ablauf nachweisen; Layouts
bei 1080p/720p getrennt prüfen. Vorgesehene Einzelkriterien stehen in der
Zuordnungstabelle des Bedienplans. TV-Abnahme und tatsächliche Aktivierung bleiben
eigene Nachweise; Konzeptfreigabe erfüllt sie nicht.

## 59. Neun freigegebene GUI-Verbesserungen

24.12.2026: Konzepte A–D ausdrücklich freigegeben. Der Nutzer erweitert BUG18
auf Icons für alle sieben Einträge der oberen Navigationsleiste. Die Prüfung
erfolgt pro eigenem Versions-/Commitpaket nativ auf dem bestätigten Entwicklungs-Pi.
Aktivierung und TV-Abnahme bleiben getrennte Nachweise; kein neues veröffentlichtes
Image und kein Main-Merge im Rahmen dieser Umsetzung.

| ID | Einzelpunkt | Version und tatsächliche Prüfung |
| --- | --- | --- |
| BUG11 | Untere Startseitenaktionen entfernen und Header-Fokus erhalten | 0.1.41: nativ bestanden; 47 Basis-/ 124 GUI-Tests, 84 Layoutbilder; TV offen |
| BUG12 | Zufällig entdecken mit eigener Titelzahl ergänzen | 0.1.42: nativ bestanden; 47 Basis-/ 127 GUI-Tests, 86 Layoutbilder; TV offen |
| BUG13 | Alle Anzeigen und vollständige Rubrikseiten ergänzen | 0.1.43: nativ bestanden; 47 Basis-/ 132 GUI-Tests, 90 Layoutbilder; TV offen |
| BUG14 | Rubrikenzähler an der Kartenkante ausrichten | 0.1.44: nativ bestanden; 47 Basis-/ 132 GUI-Tests, 92 Layoutbilder; TV offen |
| BUG15 | Serienübersicht in Staffeln und Informationen teilen | 0.1.45: nativ bestanden; 47 Basis-/ 135 GUI-Tests, 98 Layoutbilder; TV offen |
| BUG16 | Eigene Ansichten für Filme, Sammlungen und Serien speichern | 0.1.46: nativ bestanden; 47 Basis-/ 138 GUI-Tests, 98 Layoutbilder; TV offen |
| BUG17 | Abstand vor Menüaktionen ergänzen | 0.1.47: nativ bestanden; 47 Basis-/ 138 GUI-Tests, 100 Layoutbilder; TV offen |
| BUG18 | Einheitliche Icons für alle sieben Hauptmenüpunkte ergänzen | 0.1.48: nativ bestanden; 47 Basis-/ 138 GUI-Tests, 102 Layoutbilder; TV offen |
| BUG19 | Zusätzliches Ausschalten aus Einstellungsseiten entfernen | 0.1.49: nativ bestanden; 47 Basis-/ 139 GUI-Tests, 102 Layoutbilder; TV offen |

### BUG11 · Version 0.1.41

Native ARM64-Formatprüfung, Clippy und Tests ohne/mit GUI bestanden: 47 Basis-, 124 GUI-, 4/5 CLI-Tests; separater Software-Layoutlauf mit 84 Bildern bei 1080p/720p bestanden und betroffene Ansichten gesichtet. Zwei Hardware-/Layouttests im regulären GUI-Lauf ignoriert; Layout separat ausgeführt. Code dc2e27c75926, Quellarchiv 2508845d97ff. Keine TV-Abnahme.

Quellkennung `2508845d97ffa50ae277de0785c0de0d701d076b2121a46becff5d86e85f92fe`, Codekennung `dc2e27c7592621ec21ee1baa60c0954b91bc351e1199cf77f4e2372d23fb8662`. Testprofile: Core debug; GUI release mit opt-level=0 für das eigene Paket. Binärversion und Textdemo 0.1.41 bestätigt; keine neue Produktionsaktivierung daraus ableiten. Einzelkriterien aus dem [freigegebenen Bedienplan](concepts/gui-round2/README.md) und zugehörige Regressionen geprüft.

### BUG12 · Version 0.1.42

Native ARM64-Formatprüfung, Clippy und Tests ohne/mit GUI bestanden: 47 Basis-, 127 GUI-, 4/5 CLI-Tests; separater Software-Layoutlauf mit 86 Bildern bei 1080p/720p bestanden und betroffene Ansichten gesichtet. Zwei Hardware-/Layouttests im regulären GUI-Lauf ignoriert; Layout separat ausgeführt. Code 8beb77aec5be, Quellarchiv 858b6179b5e5. Keine TV-Abnahme.

Quellkennung `858b6179b5e5ad5c2573efc6a8939c7b22db76c28dd11a634569690b20d92bac`, Codekennung `8beb77aec5be0b376d2163f6d10c6613c514ad8d518d5eb2928ee433974771af`. Testprofile: Core debug; GUI release mit opt-level=0 für das eigene Paket. Binärversion und Textdemo 0.1.42 bestätigt; keine neue Produktionsaktivierung daraus ableiten. Einzelkriterien aus dem [freigegebenen Bedienplan](concepts/gui-round2/README.md) und zugehörige Regressionen geprüft.

### BUG13 · Version 0.1.43

Native ARM64-Formatprüfung, Clippy und Tests ohne/mit GUI bestanden: 47 Basis-, 132 GUI-, 4/5 CLI-Tests; separater Software-Layoutlauf mit 90 Bildern bei 1080p/720p bestanden und betroffene Ansichten gesichtet. Zwei Hardware-/Layouttests im regulären GUI-Lauf ignoriert; Layout separat ausgeführt. Code f166864b5dc5, Quellarchiv fd47fd855d61. Keine TV-Abnahme.

Quellkennung `fd47fd855d61b3b0d732bbceb89b5acca9ec92d3dae27ebf769558eb4bc0e68f`, Codekennung `f166864b5dc5442a9186bf4cb5ec0dddda26dde6da3ac1e4f3c77ba13d460c3d`. Testprofile: Core debug; GUI release mit opt-level=0 für das eigene Paket. Binärversion und Textdemo 0.1.43 bestätigt; keine neue Produktionsaktivierung daraus ableiten. Einzelkriterien aus dem [freigegebenen Bedienplan](concepts/gui-round2/README.md) und zugehörige Regressionen geprüft.

### BUG14 · Version 0.1.44

Native ARM64-Formatprüfung, Clippy und Tests ohne/mit GUI bestanden: 47 Basis-, 132 GUI-, 4/5 CLI-Tests; separater Software-Layoutlauf mit 92 Bildern bei 1080p/720p bestanden und betroffene Ansichten gesichtet. Zwei Hardware-/Layouttests im regulären GUI-Lauf ignoriert; Layout separat ausgeführt. Code d38d4a2faf0a, Quellarchiv 048ee749519a. Keine TV-Abnahme.

Quellkennung `048ee749519a2d05205a910e1fe06fe656c3a10c583e272befe8cd33e7c0977d`, Codekennung `d38d4a2faf0a44069879b65287011558f42c244fc767f9df97685b44b0db28b6`. Testprofile: Core debug; GUI release mit opt-level=0 für das eigene Paket. Binärversion und Textdemo 0.1.44 bestätigt; keine neue Produktionsaktivierung daraus ableiten. Einzelkriterien aus dem [freigegebenen Bedienplan](concepts/gui-round2/README.md) und zugehörige Regressionen geprüft.

### BUG15 · Version 0.1.45

Native ARM64-Formatprüfung, Clippy und Tests ohne/mit GUI bestanden: 47 Basis-, 135 GUI-, 4/5 CLI-Tests; separater Software-Layoutlauf mit 98 Bildern bei 1080p/720p bestanden und betroffene Ansichten gesichtet. Zwei Hardware-/Layouttests im regulären GUI-Lauf ignoriert; Layout separat ausgeführt. Code 42acb8dc5bdf, Quellarchiv 7d3256dbec48. Keine TV-Abnahme.

Quellkennung `7d3256dbec489c4b2694eb023892aa7d09563bc1de3f21b44e8198e0d7951be3`, Codekennung `42acb8dc5bdf681ca82a6dc8cd5cccc89be49d91c39641b92f733d8ee778d26f`. Testprofile: Core debug; GUI release mit opt-level=0 für das eigene Paket. Binärversion und Textdemo 0.1.45 bestätigt; keine neue Produktionsaktivierung daraus ableiten. Einzelkriterien aus dem [freigegebenen Bedienplan](concepts/gui-round2/README.md) und zugehörige Regressionen geprüft.

Vorprüfung `f5273c93cb24`: GUI-Build 101: Slint interpretierte Minuszeichen ohne Leerzeichen als Bestandteil eines Bezeichners. Betroffene Layoutausdrücke korrigiert; vollständige Prüfung anschließend erneut gestartet. Keine Aktivierung des fehlgeschlagenen Stands.

### BUG16 · Version 0.1.46

Native ARM64-Formatprüfung, Clippy und Tests ohne/mit GUI bestanden: 47 Basis-, 138 GUI-, 4/5 CLI-Tests; separater Software-Layoutlauf mit 98 Bildern bei 1080p/720p bestanden und betroffene Ansichten gesichtet. Zwei Hardware-/Layouttests im regulären GUI-Lauf ignoriert; Layout separat ausgeführt. Code 844e8040dfff, Quellarchiv e32202a1fce8. Keine TV-Abnahme.

Quellkennung `e32202a1fce8ceb094500f1326ab8c97eacf484172a01aab9bdbf31ed3b7598c`, Codekennung `844e8040dfff6642e121009e2340bfdc8542ed9ddab037b616a1d3b0426621d0`. Testprofile: Core debug; GUI release mit opt-level=0 für das eigene Paket. Binärversion und Textdemo 0.1.46 bestätigt; keine neue Produktionsaktivierung daraus ableiten. Einzelkriterien aus dem [freigegebenen Bedienplan](concepts/gui-round2/README.md) und zugehörige Regressionen geprüft.

### BUG17 · Version 0.1.47

Native ARM64-Formatprüfung, Clippy und Tests ohne/mit GUI bestanden: 47 Basis-, 138 GUI-, 4/5 CLI-Tests; separater Software-Layoutlauf mit 100 Bildern bei 1080p/720p bestanden und betroffene Ansichten gesichtet. Zwei Hardware-/Layouttests im regulären GUI-Lauf ignoriert; Layout separat ausgeführt. Code 6b96c7a5162d, Quellarchiv 4813f80fb248. Keine TV-Abnahme.

Quellkennung `4813f80fb2487f2934e34949803c445ff9bc107c5b96cfa7aaffcfa33ec09a9f`, Codekennung `6b96c7a5162d48af0d0ea65b5b74b23e335183277101430aeb7ac610b4d59383`. Testprofile: Core debug; GUI release mit opt-level=0 für das eigene Paket. Binärversion und Textdemo 0.1.47 bestätigt; keine neue Produktionsaktivierung daraus ableiten. Einzelkriterien aus dem [freigegebenen Bedienplan](concepts/gui-round2/README.md) und zugehörige Regressionen geprüft.


Artefaktpflege während BUG17: Die unkomprimierten PPM-Rohaufnahmen der sechs
abgeschlossenen Einzelprüfungen wurden nach vollständigem SHA256-Vergleich mit
lokalen Kopien und behaltenen komprimierten Archiven vom Pi entfernt. Nur direkt
unter dem bestätigten Projektpfad liegende, anhand des Laufnachweises erkannte
Prüfbildordner wurden bearbeitet; Archive, Quellstände und Prüfprotokolle erhalten.
Damit standen wieder rund 3,4 GiB für die verbleibenden Builds bereit. Keine
SD-Images, Installation, Sitzung oder Nutzereinstellungen dadurch verändert.

### BUG18 · Version 0.1.48

Native ARM64-Formatprüfung, Clippy und Tests ohne/mit GUI bestanden: 47 Basis-, 138 GUI-, 4/5 CLI-Tests; separater Software-Layoutlauf mit 102 Bildern bei 1080p/720p bestanden und betroffene Ansichten gesichtet. Zwei Hardware-/Layouttests im regulären GUI-Lauf ignoriert; Layout separat ausgeführt. Code 107d43bcb670, Quellarchiv ae95d5271ec6. Keine TV-Abnahme.

Quellkennung `ae95d5271ec63af749d591aaf9d2bae6a69bfc291d2cfa5ce2e00b1faea612a7`, Codekennung `107d43bcb670b1419d71298934bd366fdf1e3b9f84a74d169d15a257df78ab94`. Testprofile: Core debug; GUI release mit opt-level=0 für das eigene Paket. Binärversion und Textdemo 0.1.48 bestätigt; keine neue Produktionsaktivierung daraus ableiten. Einzelkriterien aus dem [freigegebenen Bedienplan](concepts/gui-round2/README.md) und zugehörige Regressionen geprüft.

Vorprüfung `03ce4b5732fa`: GUI-Build 101: Slint verlangt im gesamten Fenster eindeutige Element-IDs, auch in getrennten Wiederholungsblöcken. Die sieben Symbol-Instanzen erhalten eindeutige IDs; gemeinsame SVG-Ressourcen bleiben identisch. Anschließend vollständige Prüfung erneut gestartet; keine Aktivierung des fehlgeschlagenen Stands.

Vorprüfung `e67c3cd0d0c9`: Native Format-/Clippy-/Funktionstests bestanden, manuelle Softwarebildprüfung beanstandet vertikale Iconposition in der Kopfzeile: Symbole standen oben statt mittig zur Schrift. Zentrierte Symbolcontainer ergänzt und vollständige native Prüfung erneut gestartet. Keine Aktivierung dieses Zwischenstands.

### BUG19 · Version 0.1.49

Native ARM64-Formatprüfung, Clippy und Tests ohne/mit GUI bestanden: 47 Basis-, 139 GUI-, 4/5 CLI-Tests; separater Software-Layoutlauf mit 102 Bildern bei 1080p/720p bestanden und betroffene Ansichten gesichtet. Zwei Hardware-/Layouttests im regulären GUI-Lauf ignoriert; Layout separat ausgeführt. Code 2cc1bbeb8e5f, Quellarchiv 55a958b290c6. Keine TV-Abnahme.

Quellkennung `55a958b290c61b632b387fa6b3b23a9c23589f7dafc7ce228da2b4acf8bc6ff1`, Codekennung `2cc1bbeb8e5f98b27fa2e43e21c4863e6694e482ab27ee876da20d7a1755dd0d`. Testprofile: Core debug; GUI release mit opt-level=0 für das eigene Paket. Binärversion und Textdemo 0.1.49 bestätigt; keine neue Produktionsaktivierung daraus ableiten. Einzelkriterien aus dem [freigegebenen Bedienplan](concepts/gui-round2/README.md) und zugehörige Regressionen geprüft.

Vorprüfung `b9e10112eb9c`: Native Funktionstests bestanden; Softwarebildprüfung zeigt einen veralteten Aktionszähler in der Serververwaltung (acht statt sieben nach Footerentfernung). Zähler an sichtbare Aktionen gebunden und Regression ergänzt; vollständige Prüfung anschließend erneut gestartet. Keine Aktivierung des Zwischenstands.


## 60. CEC-Ausfall nach Pi-Neustart

24.12.2026: Nutzer meldet unter der tatsächlich laufenden 0.1.37 einen erneuten
Ausfall nach Pi-Neustart. Dev-GUI-Versionen bis 0.1.49 waren auf diesem Gerät
noch nicht aktiviert. Prüfungen und Geräteadressen ausschließlich lokal erfasst.

| ID | Prüfung | Tatsächlicher Stand |
| --- | --- | --- |
| CEC50-01 | Fehlerzustand vor Wiederherstellung sichern | Dienst active, kein automatischer Neustart; passende CEC-/evdev-Deskriptoren geöffnet, RC-Protokoll aktiv, App-Schleife läuft. Startanmeldung gesendet, keine Tasteneingaben im Journal. Nutzer bestätigt fehlende Reaktion |
| CEC50-02 | Passive Busbeobachtung und Abgrenzung | TV antwortet On; frische eigene TV-Auswahl sowie Gerätestatusabfragen beobachtet, beim erfolglosen Tastenversuch keine Tastenframes. Begrenzter Antwortversuch anschließend ohne neue Anfrage und ohne Sendung beendet; kein Beleg einer dadurch behobenen Ursache |
| CEC50-03 | Unveränderten Stand wieder bedienbar machen | App geordnet neu gestartet, tatsächliche Version 0.1.37 und identische Binärhashes geprüft. Danach sieben Press-/Release-Paare beobachtet; Nutzer bestätigt wieder funktionierende Bedienung. Kein OS-Neustart und keine neue App aktiviert |
| CEC50-04 | Erste echte TV-Auswahl nach gesendeter Startmeldung | Altstand mit neuer Regression nativ fehlgeschlagen; korrigierter Stand bestanden. Erster beobachteter TV-Auswahlauftrag wird angenommen, Wiederholungen zusammengefasst |
| CEC50-05 | Keine Wiederholungen oder veralteten Freigaben | Native Regressionen für doppelte Auswahl, funktionierende Tasten, alte Antworten, fremde Quelle und unbestätigtes Senden bestanden. Keine periodische Quellenmeldung, keine TV-Wake-/Standby-Erweiterung |
| CEC50-06 | Neuer Stand und echter Pi-Neustart | 0.1.50 geschützt aktiviert und maschinell verifiziert; Binary `19b8a8fbfda9`, Sitzung/Einstellungen und Vorgänger erhalten. Nutzer bestätigt sichtbare 0.1.50 und Bedienung einschließlich Pi-Neustart; technischer Bootnachweis getrennt offen, siehe Rückmeldung unten |

Die Diagnose grenzt einen konkreten Zustandsfehler ein: `Outcome::Sent` setzte
die Auswahlbestätigung, obwohl noch keine TV-Auswahl oder Taste beobachtet war.
Damit wurde die erste echte Auswahl wie ein wiederholtes Routingpaket behandelt.
Der App-Neustart ist eine Wiederherstellung, kein Nachweis dauerhaft zuverlässiger
Pi-Starts. CEC-/P2- und allgemeine A/V-Abnahmen bleiben offen.

Nach Aktivierung von 0.1.50 sind geöffnete CEC-Eingabe, empfangene Tasten und
Menüwechsel im tatsächlichen App-Journal nachgewiesen; bislang genau eine
Quellenmeldung dieses App-Starts. Die anschließend eingegangenen Nutzerbestätigungen
sind unten mit ihrer technischen Nachweisgrenze erfasst.

### Native Korrekturprüfung 0.1.50

Altstand mit neuer Regression nativ nachweislich fehlgeschlagen; korrigierter Stand: Format, Clippy, 49 Basis-, 141 GUI- und 4/5 CLI-Tests bestanden. Separater Softwarelayoutlauf mit 102 Bildern bei 1080p/720p bestanden. Hardware-/Layouttest im regulären GUI-Lauf ignoriert, Layout separat ausgeführt. Code 85afc2d11d26, Quellarchiv 23e8bae83bd0.

Quellkennung `23e8bae83bd0c22af571f670d9dffcf5e123a50f1daa139e81887aeb361b29d8`, Codekennung `85afc2d11d26732ab71d44b505a057b2880211d6f593822c94b36dbd14faf045`. Testprofile: Core debug; GUI release mit opt-level=0 für das eigene Paket. Kein Geräte-Bootnachweis aus Softwaretests ableiten.

### Aktivierung der Korrektur

0.1.50 geschützt auf bestätigtem Entwicklungs-Pi aktiviert; Produktionsprofil opt-level=1, Binärhash 19b8a8fbfda9. Tatsächlicher Prozess/Version, Grafikbereitschaft, active/enabled, NRestarts=0, unveränderte Sitzung/Einstellungen sowie erhaltener Vorgänger 0.1.37 geprüft. Physische Tastenprüfung und erneuter Pi-Start getrennt.

### Nutzerrückmeldung vom 25.12.2026

Der Nutzer bestätigt ausdrücklich die sichtbare Version 0.1.50 und funktionierende
TV-Fernbedienung. Auf die gesonderte Frage zum Pi-Neustart bei eingeschaltetem TV
auf HDMI1 bestätigt er danach funktionierende Fernbedienung unter 0.1.50 ohne
zusätzlichen JellyBox-Neustart. Diese Rückmeldung ist als Nutzerabnahme erfasst.

Die anschließende SSH-Abfrage bestätigt dieselbe Produktionsbinärdatei
`19b8a8fbfda9eef10cdca1f407799eccf5371129aea049ea2c254a41e9a44033`,
Grafik-/CEC-Bereitschaft und reale CEC-Tastenereignisse. Sie zeigt allerdings
weiterhin dieselbe App-PID und Startzeit wie bei der Aktivierung; ein neuer
OS-Boot ist darüber nicht unabhängig belegt. Nutzerbericht und technische
Beobachtung bleiben daher getrennt. Es wurde kein weiterer Geräte-Neustart
ausgelöst. Boot-/Gerätekennungen und Rohprotokolle bleiben ausschließlich lokal.

Der [GitHub-Testworkflow für den Fix-Commit 1cb8d60](https://github.com/know-how-schmiede/JellyBox/actions/runs/51683694735)
ist erfolgreich. Dieser Bootstrap-Prüflauf ist kein neues vollständiges
Client-Image oder Release. Dokumentationsversion 0.1.51 ändert die installierte
App-Version 0.1.50 nicht; native App-Prüfungen oben gehören weiterhin zu 0.1.50.
Weitere Standby-, Quellenwechsel- und Kabelserien sowie vollständige CEC-/P2-/A/V-
und detaillierte GUI-Abnahmen bleiben offen.

## 61. Main-Image nach GUI und CEC-Bestätigung

25.12.2026: Nutzer bestätigt funktionierende Anpassungen bis 0.1.51 und
beauftragt regulären Merge von dev nach main samt Release für eine neue
SD-Kartenabnahme. Basis: dev `01eb78adc77cc59e9a34eb1ba71fb4ef850a1703`;
Release-Vorbereitung 0.1.52. Tatsächlich aktiviert bleibt App 0.1.50;
0.1.51 war Abnahmedokumentation. Die allgemeine Bestätigung wird übernommen,
ersetzt jedoch keinen detaillierten Einzelprüfdurchgang.

Enthalten: BUG11–BUG19, sieben Hauptmenü-Icons, CEC-Korrektur BUG20 sowie
der bestehende feste App-Nutzer, optionale Wartungsanmeldung und manuelle
Ausschaltberechtigung. Öffentliche Images enthalten ein gesperrtes App-Passwort,
keine privaten Zugangsdaten und keinen App-SSH-Zugang. Testbild-Clips sind stumm.

| ID | Prüfung | Ergebnis |
| --- | --- | --- |
| MAIN52-01 | Versionskonsistenz, Dokumentationslinks/Anker und Diff | Bestanden; vollständige lokale Dokumentationsprüfung und Versionsabgleich |
| MAIN52-02 | PR: native ARM64-Formatprüfung, Clippy, Core-/GUI-Tests und vollständiger Image-Bau einschließlich Erststart-/Berechtigungsprüfungen | Bestanden: [PR-Lauf](https://github.com/know-how-schmiede/JellyBox/actions/runs/51766323540); separater Bootstrap-Prüflauf ebenfalls erfolgreich |
| MAIN52-03 | Regulärer PR-Merge, Main-Workflow und Release/Tag am selben Commit | Bestanden: [PR 7](https://github.com/know-how-schmiede/JellyBox/pull/7), [Main-Lauf](https://github.com/know-how-schmiede/JellyBox/actions/runs/51767507857), [Release](https://github.com/know-how-schmiede/JellyBox/releases/tag/v0.1.52); Commit d0fc2255b83c |
| MAIN52-04 | Acht öffentliche Downloads, SHA256, exakte Git-Quellen, vollständiges XZ/Rohimage und Imager-Manifest lokal prüfen | Bestanden; Downloadgrößen und GitHub-/SHA256SUMS-Digests, Quellen gegen Git, vollständiges Rohimage und lokales Imager-Manifest geprüft |
| MAIN52-05 | Neue SD-Karte: Erststart, Wiederanlauf, GUI, TV/CEC und A/V | Offen; keine Karte beschrieben und keine neue Geräteabnahme |

Bestehenden Entwicklungs-Pi, Konten und SSH-Konfiguration unverändert lassen.
Unabhängiger Bootnachweis aus Abschnitt 60 und weitere CEC-Serien bleiben offen.
Automatischer Full Shutdown bleibt gesperrt.

### Veröffentlichungs- und Downloadnachweis

Release **0.1.52**, Main-/Tag-Commit **d0fc2255b83cc3010742ae0c131cbe8235ce55d7**.
Veröffentlicht am **2026-12-25T10:14:56Z** (UTC).
[PR-Prüfung](https://github.com/know-how-schmiede/JellyBox/actions/runs/51766323540) und [Main-Lauf](https://github.com/know-how-schmiede/JellyBox/actions/runs/51767507857) erfolgreich;
source, client, image und publish im Main-Lauf bestanden. Formatierung,
Clippy und Core-/GUI-/Werkzeugtests nativ in Debian Trixie auf ARM64 geprüft.
Python-Werkzeugtests: 91 bestanden, einer übersprungen (PowerShell fehlt im
ARM64-Container). 49 Basis-, 141 GUI- und 4/5 CLI-Tests bestanden. Zwei
gesonderte Layout-/Hardwaretests sind im regulären GUI-Lauf ausgenommen;
die bisherigen separaten Pi-/Softwarelayoutnachweise stehen in Abschnitt 59/60.
Der ausgelieferte PowerShell-Manifesthelfer ist lokal am tatsächlichen Download
ausgeführt und sein Ergebnis gegen das Image geprüft.

Lokaler Downloadordner: `.build/release-0.1.52-d0fc2255b83c/`.
Image: `jellybox-0.1.52-efda5a9a38bc-arm64-client.img.xz`, komprimiert **1053275148 Byte**,
entpackt **6442450944 Byte**. Image-SHA256:
`565dc44936d0ce286bd919fd303c8343d24b386036db95c4f61e9da1d7652f15`. Rohimage-SHA256:
`3327b2fedc8cdce8a0fe054d0b7a0a26f4e881508be93bf15b9bfe742c926f78`. Quelle **efda5a9a38bc3eb29a4d3936a8472d29ec0dfe3e09ee1e2da4c18568bfddbd9c**,
ARM64-Binärdatei **b3f7b5b9ca6490f38f72822212d9620d184c98320d580b7d60a7e301571e2b1e**.

Alle acht öffentlichen Asset-Digests und Größen sowie SHA256SUMS geprüft;
170 Quellarchivdateien bytegenau mit dem Main-Git-Baum
verglichen. 50 App-/UI-/Grafikdateien stimmen mit
dem nativ geprüften und aktivierten Pi-Funktionsstand 0.1.50 überein; eingebettete
Projektversion des neuen Builds ist 0.1.52. Vollständige XZ-Dekomprimierung,
Rohimage-Größe, Partitionende und Rohimage-SHA256 bestanden.
Vier Systemd-Startnachweise prüfen Nutzerbehandlung, stabile SSH-Hostschlüssel
sowie tatsächliche Polkit-/logind-Antworten für berechtigte und fremde Aufrufer.
Der Player ist darin simuliert; kein tatsächlicher Shutdown oder Pi-Hardwaretest.
Öffentliches App-Passwort gesperrt, App-SSH gesperrt und SSH standardmäßig aus;
kein lokales Testpasswort veröffentlicht. Imager-Manifest am tatsächlichen
Downloadort erzeugt und gegen das Image geprüft. Lokale Aufbewahrung auf vier
erfolgreiche Images angewendet; Quellenarchive und kleine Nachweise erhalten.

Kein Kartenschreiben, kein Pi-Update und keine zusätzliche Geräteabnahme.
Ergebnisdokumentation im selben Release-Arbeitspaket auf dev; der veröffentlichte
Release-Quellcommit und seine Assets bleiben unverändert.
