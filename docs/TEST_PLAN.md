# JellyBox · Prüfplan und Abschlussprotokoll

Aktuelle Projektversion: [version.md](../version.md) · Arbeitsweise: [AGENTS.md](../AGENTS.md) · Meilensteine: [ROADMAP.md](../ROADMAP.md)

**Stand: 19.12.2026.** Dieser Prüfplan unterscheidet den Abschluss des Dokumentationsauftrags von späteren Software-, Hardware- und Nutzerabnahmen. Es gibt noch keinen Programmcode und kein installierbares Image. M0–M5 und P1–P5 sind offen.

## 1. Umfang des ursprünglichen Auftrags

Der damalige Auftrag erweiterte ausschließlich die deutsche Projektplanung um einen modularen PowerManager; Programmcode und Push waren ausgeschlossen. Bestehende Grafiken und Projektentscheidungen bleiben erhalten. Dieser frühere Auftrag führte die Roadmap noch in der README. Seit der Fortschreibung in Abschnitt 7 stehen die verbindliche Roadmap in [ROADMAP.md](../ROADMAP.md), die Arbeitsanweisung in [AGENTS.md](../AGENTS.md) und die zentrale Projektversion in [version.md](../version.md). Die übergebenen Fusion-Vorgaben betreffen dieses Projekt ohne Fusion-Add-in nicht.

| Anforderung | Nachweis |
| --- | --- |
| JellyBox identifizieren, Always On als Standard | [README](../README.md#powermanager), [Betriebsmodi](POWER_MANAGER.md#1-funktionsumfang-und-betriebsmodi) |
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
| REL08 | Änderungsklassifikation mit neuen, gelöschten oder umbenannten Dateien | Markdown im Projektstamm/unter docs bleibt ohne Release; Quelltext, Laufzeitressourcen, Werkzeuge und Workflows werden nicht ausgeschlossen; unbekannte Pfade bleiben release-relevant; Umbenennung von/zu Laufzeitdateien erkannt; fehlender Push-Vergleich führt zum Fehler, nicht zum stillen Überspringen |

Noch kein Workflow auf GitHub aktiviert und kein Branch veröffentlicht. Eine automatische Release-Erstellung wird erst nach Umsetzung und den zugehörigen Nachweisen als funktionsfähig markiert.

## 10. Dokumentationsänderungen ohne Release

Prüfstand: Projektversion `0.0.4`, 19.12.2026; Arbeitsbaum im Branch `feature/raspi-image` auf Basis von `e08820f`. Nutzerkorrektur: Reine Dokumentationsänderungen auf main erzeugen weder Release noch Tag und benötigen keinen Image-Build. Versionsfortschreibung und Timeline bleiben davon getrennt. Damit ersetzt diese Entscheidung die ursprüngliche Regel aus Abschnitt 9; dessen geplante REL-Prüfungen sind entsprechend angepasst und um REL08 ergänzt.

AGENTS.md, README, Roadmap, version.md und Entwicklungsanleitung auf diese Grenze abgestimmt. Gemischte Code-/Build-/Image- und Dokumentationsänderungen bleiben release-relevant. Die geplante Klassifikation darf keine Laufzeitressourcen, Werkzeuge oder Workflows als Dokumentation ausschließen und muss den gesamten Push bewerten.

Dokumentationsprüfung bestanden: 11 Markdown-Dateien ohne Lint-Befund mit den bisherigen Stilausnahmen, 161 lokale Verweise samt Ankern aufgelöst, 7 Diagramme sowie 3 TOML-Beispiele und 1 Timer-JSON validiert; Git-Diff ohne Formatfehler. Alte Aussagen zu Releases bei Dokumentations-Pushes verbleiben ausschließlich als ausdrücklich ersetzter historischer Timeline-Stand. Die ausführbare Klassifikation und die Wirkung auf GitHub sind nicht getestet, weil noch kein Workflow vorhanden ist; REL01–REL08 bleiben offen. Kein Image, Release, Tag, Push oder Installationsversuch erstellt.
