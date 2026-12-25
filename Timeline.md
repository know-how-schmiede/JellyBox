# JellyBox · Timeline

Die Timeline dokumentiert Änderungen, Versionsstände, Prüfungen und tatsächliche Installationen. Neueste Einträge stehen oben. Aktuelle Projektversion: [version.md](version.md). Arbeitsweise und Meilensteine stehen in [AGENTS.md](AGENTS.md) und [ROADMAP.md](ROADMAP.md). M0 ist als Rust-Textdemo auf dem Pi gebaut und geprüft; vorhandenes Grundsystem, separat abgelegtes Terminalprogramm und spätere Dienst-/Hardwareabnahmen bleiben getrennt. Historische Einträge behalten ihre damalige Version. Die lokale Versions-/Timeline-Pflege erfolgt nach [Entwicklungsanleitung](docs/DEVELOPMENT.md#4-automatische-versionierung-und-timeline).

<!-- jellybox-change:main-image-gui-cec-promotion version=0.1.52 -->
## 2026-12-25T10:54:03+01:00 · Version 0.1.52 · Bestätigten dev-Stand mit GUI-Verbesserungen und CEC-Korrektur als Main-Image veröffentlichen

- **Änderung:** Bestätigten dev-Stand mit GUI-Verbesserungen und CEC-Korrektur als Main-Image veröffentlichen
- **Quellstand:** dev 43d59dc über PR 7 regulär nach main gemergt; Main-/Tag-Commit d0fc2255b83cc3010742ae0c131cbe8235ce55d7; v0.1.52
- **Prüfungen:** PR- und Main-ARM64-Prüfungen bestanden: Formatierung, Clippy, Core-/GUI-/Werkzeugtests, vollständiges Image und vier Erststart-/Berechtigungsprüfungen. Main-Lauf 51767507857. Acht Downloads, 170 Quellen gegen Git, vollständiges 6-GiB-XZ/Rohimage und Imager-Manifest lokal geprüft. Versions-/Link-/Diff-Prüfung bestanden.
- **Übertragung/Installation:** Release v0.1.52 veröffentlicht; lokal .build/release-0.1.52-d0fc2255b83c, SHA256 565dc44936d0ce286bd919fd303c8343d24b386036db95c4f61e9da1d7652f15; vier erfolgreiche Images aufbewahrt. Bestehende Pi-App unverändert 0.1.50; keine SD-Karte beschrieben und keine privaten Zugangsdaten veröffentlicht.
- **Offene Nachtests:** MAIN52-05: neuer SD-Erststart und Wiederanlauf sowie detaillierte GUI-/TV-/CEC-/A/V-Abnahmen bleiben getrennt; unabhängiger Bootnachweis aus Abschnitt 60 offen, automatischer Full Shutdown gesperrt.

<!-- /jellybox-change:main-image-gui-cec-promotion -->

<!-- jellybox-change:cec50-user-reboot-acceptance version=0.1.51 -->
## 2026-12-25T00:13:38+01:00 · Version 0.1.51 · Nutzerabnahme der CEC-Bedienung unter 0.1.50 einschließlich Neustartrückmeldung dokumentieren

- **Änderung:** Nutzerabnahme der CEC-Bedienung unter 0.1.50 einschließlich Neustartrückmeldung dokumentieren
- **Quellstand:** dev auf 1cb8d60999e483e27437e7bbee0922619dbc1eb8; reine Abnahmedokumentation
- **Prüfungen:** Nutzer bestätigt sichtbare Version 0.1.50, funktionierende Fernbedienung und erfolgreiche Bedienung nach Pi-Neustart. SSH bestätigt unveränderten Binärhash 19b8a8fbfda9, Grafik-/CEC-Bereitschaft und reale Tastenereignisse; weiterhin dieselbe App-PID wie bei Aktivierung, daher kein unabhängiger Bootnachweis. GitHub-Prüflauf 51683694735 für Fix-Commit 1cb8d60 erfolgreich. Dokumentation: Versionskonsistenz, 36 Markdown-Dateien mit 636 lokalen Links/Ankern und Codeblock-Paaren sowie git diff --check bestanden. Keine erneuten App-Tests für diese reine Abnahmedokumentation.
- **Übertragung/Installation:** Tatsächlich installiert bleibt 0.1.50 mit CEC-Fix und allen sieben Menü-Icons. Keine neue App-Aktivierung, kein Image, Release oder Main-Merge durch Dokumentationsversion 0.1.51.
- **Offene Nachtests:** Unabhängiger technischer Bootnachweis wegen unveränderter App-Instanz offen; weitere Standby-/Quellenwechsel-/Kabelserien, vollständige CEC-/P2-/A/V- und detaillierte GUI-Abnahmen offen

<!-- /jellybox-change:cec50-user-reboot-acceptance -->

<!-- jellybox-change:cec-first-selection-after-boot version=0.1.50 -->
## 2026-12-24T23:46:02+01:00 · Version 0.1.50 · CEC: erste tatsächliche TV-Auswahl nach Startmeldung als eigenen Auftrag behandeln

- **Änderung:** CEC: erste tatsächliche TV-Auswahl nach Startmeldung als eigenen Auftrag behandeln
- **Quellstand:** dev auf 0699232; Ausfall nach Pi-Neustart unter 0.1.37; Quell- und Codekennung in Prüfplan 60
- **Prüfungen:** Altstand mit neuer Regression nativ nachweislich fehlgeschlagen; korrigierter Stand: Format, Clippy, 49 Basis-, 141 GUI- und 4/5 CLI-Tests bestanden. Separater Softwarelayoutlauf mit 102 Bildern bei 1080p/720p bestanden. Hardware-/Layouttest im regulären GUI-Lauf ignoriert, Layout separat ausgeführt. Code 85afc2d11d26, Quellarchiv 23e8bae83bd0.
- **Übertragung/Installation:** 0.1.50 geschützt auf bestätigtem Entwicklungs-Pi aktiviert; Produktionsprofil opt-level=1, Binärhash 19b8a8fbfda9. Tatsächlicher Prozess/Version, Grafikbereitschaft, active/enabled, NRestarts=0, unveränderte Sitzung/Einstellungen sowie erhaltener Vorgänger 0.1.37 geprüft. Physische Tastenprüfung und erneuter Pi-Start getrennt.
- **Offene Nachtests:** Echter Pi-Neustart mit Korrektur sowie weitere Standby-/Quellenwechsel und vollständige CEC-/P2-Abnahmen gesondert nachweisen

<!-- /jellybox-change:cec-first-selection-after-boot -->

<!-- jellybox-change:gui2-bug19 version=0.1.49 -->
## 2026-12-24T23:09:44+01:00 · Version 0.1.49 · BUG19: Zusätzliches Ausschalten aus Einstellungsseiten entfernen

- **Änderung:** BUG19: Zusätzliches Ausschalten aus Einstellungsseiten entfernen
- **Quellstand:** dev auf 032000c; eigener freigegebener Einzelpunkt, Quell- und Codekennung im Prüfprotokoll
- **Prüfungen:** Native ARM64-Formatprüfung, Clippy und Tests ohne/mit GUI bestanden: 47 Basis-, 139 GUI-, 4/5 CLI-Tests; separater Software-Layoutlauf mit 102 Bildern bei 1080p/720p bestanden und betroffene Ansichten gesichtet. Zwei Hardware-/Layouttests im regulären GUI-Lauf ignoriert; Layout separat ausgeführt. Code 2cc1bbeb8e5f, Quellarchiv 55a958b290c6. Keine TV-Abnahme.
- **Übertragung/Installation:** Getrennt auf dem bestätigten Entwicklungs-Pi geprüft; aktive Installation durch dieses Paket nicht gewechselt. Binärversion und Textdemo geprüft; kein veröffentlichtes Image oder Main-Merge.
- **Offene Nachtests:** Tatsächliche Aktivierung und TV-/CEC-/A/V-Abnahmen getrennt; verbleibende Einzelpunkte in BUGFIXIG.md

<!-- /jellybox-change:gui2-bug19 -->

<!-- jellybox-change:gui2-bug18 version=0.1.48 -->
## 2026-12-24T22:48:57+01:00 · Version 0.1.48 · BUG18: Einheitliche Icons für alle sieben Hauptmenüpunkte ergänzen

- **Änderung:** BUG18: Einheitliche Icons für alle sieben Hauptmenüpunkte ergänzen
- **Quellstand:** dev auf f7585a9; eigener freigegebener Einzelpunkt, Quell- und Codekennung im Prüfprotokoll
- **Prüfungen:** Native ARM64-Formatprüfung, Clippy und Tests ohne/mit GUI bestanden: 47 Basis-, 138 GUI-, 4/5 CLI-Tests; separater Software-Layoutlauf mit 102 Bildern bei 1080p/720p bestanden und betroffene Ansichten gesichtet. Zwei Hardware-/Layouttests im regulären GUI-Lauf ignoriert; Layout separat ausgeführt. Code 107d43bcb670, Quellarchiv ae95d5271ec6. Keine TV-Abnahme.
- **Übertragung/Installation:** Getrennt auf dem bestätigten Entwicklungs-Pi geprüft; aktive Installation durch dieses Paket nicht gewechselt. Binärversion und Textdemo geprüft; kein veröffentlichtes Image oder Main-Merge.
- **Offene Nachtests:** Tatsächliche Aktivierung und TV-/CEC-/A/V-Abnahmen getrennt; verbleibende Einzelpunkte in BUGFIXIG.md

<!-- /jellybox-change:gui2-bug18 -->

<!-- jellybox-change:gui2-bug17 version=0.1.47 -->
## 2026-12-24T22:39:28+01:00 · Version 0.1.47 · BUG17: Abstand vor Menüaktionen ergänzen

- **Änderung:** BUG17: Abstand vor Menüaktionen ergänzen
- **Quellstand:** dev auf b434bd1; eigener freigegebener Einzelpunkt, Quell- und Codekennung im Prüfprotokoll
- **Prüfungen:** Native ARM64-Formatprüfung, Clippy und Tests ohne/mit GUI bestanden: 47 Basis-, 138 GUI-, 4/5 CLI-Tests; separater Software-Layoutlauf mit 100 Bildern bei 1080p/720p bestanden und betroffene Ansichten gesichtet. Zwei Hardware-/Layouttests im regulären GUI-Lauf ignoriert; Layout separat ausgeführt. Code 6b96c7a5162d, Quellarchiv 4813f80fb248. Keine TV-Abnahme.
- **Übertragung/Installation:** Getrennt auf dem bestätigten Entwicklungs-Pi geprüft; aktive Installation durch dieses Paket nicht gewechselt. Binärversion und Textdemo geprüft; kein veröffentlichtes Image oder Main-Merge.
- **Offene Nachtests:** Tatsächliche Aktivierung und TV-/CEC-/A/V-Abnahmen getrennt; verbleibende Einzelpunkte in BUGFIXIG.md

<!-- /jellybox-change:gui2-bug17 -->

<!-- jellybox-change:gui2-bug16 version=0.1.46 -->
## 2026-12-24T22:30:04+01:00 · Version 0.1.46 · BUG16: Eigene Ansichten für Filme, Sammlungen und Serien speichern

- **Änderung:** BUG16: Eigene Ansichten für Filme, Sammlungen und Serien speichern
- **Quellstand:** dev auf a0d1310; eigener freigegebener Einzelpunkt, Quell- und Codekennung im Prüfprotokoll
- **Prüfungen:** Native ARM64-Formatprüfung, Clippy und Tests ohne/mit GUI bestanden: 47 Basis-, 138 GUI-, 4/5 CLI-Tests; separater Software-Layoutlauf mit 98 Bildern bei 1080p/720p bestanden und betroffene Ansichten gesichtet. Zwei Hardware-/Layouttests im regulären GUI-Lauf ignoriert; Layout separat ausgeführt. Code 844e8040dfff, Quellarchiv e32202a1fce8. Keine TV-Abnahme.
- **Übertragung/Installation:** Getrennt auf dem bestätigten Entwicklungs-Pi geprüft; aktive Installation durch dieses Paket nicht gewechselt. Binärversion und Textdemo geprüft; kein veröffentlichtes Image oder Main-Merge.
- **Offene Nachtests:** Tatsächliche Aktivierung und TV-/CEC-/A/V-Abnahmen getrennt; verbleibende Einzelpunkte in BUGFIXIG.md

<!-- /jellybox-change:gui2-bug16 -->

<!-- jellybox-change:gui2-bug15 version=0.1.45 -->
## 2026-12-24T22:18:57+01:00 · Version 0.1.45 · BUG15: Serienübersicht in Staffeln und Informationen teilen

- **Änderung:** BUG15: Serienübersicht in Staffeln und Informationen teilen
- **Quellstand:** dev auf 5e1b539; eigener freigegebener Einzelpunkt, Quell- und Codekennung im Prüfprotokoll
- **Prüfungen:** Native ARM64-Formatprüfung, Clippy und Tests ohne/mit GUI bestanden: 47 Basis-, 135 GUI-, 4/5 CLI-Tests; separater Software-Layoutlauf mit 98 Bildern bei 1080p/720p bestanden und betroffene Ansichten gesichtet. Zwei Hardware-/Layouttests im regulären GUI-Lauf ignoriert; Layout separat ausgeführt. Code 42acb8dc5bdf, Quellarchiv 7d3256dbec48. Keine TV-Abnahme.
- **Übertragung/Installation:** Getrennt auf dem bestätigten Entwicklungs-Pi geprüft; aktive Installation durch dieses Paket nicht gewechselt. Binärversion und Textdemo geprüft; kein veröffentlichtes Image oder Main-Merge.
- **Offene Nachtests:** Tatsächliche Aktivierung und TV-/CEC-/A/V-Abnahmen getrennt; verbleibende Einzelpunkte in BUGFIXIG.md

<!-- /jellybox-change:gui2-bug15 -->

<!-- jellybox-change:gui2-bug14 version=0.1.44 -->
## 2026-12-24T22:10:32+01:00 · Version 0.1.44 · BUG14: Rubrikenzähler an der Kartenkante ausrichten

- **Änderung:** BUG14: Rubrikenzähler an der Kartenkante ausrichten
- **Quellstand:** dev auf 120b72d; eigener freigegebener Einzelpunkt, Quell- und Codekennung im Prüfprotokoll
- **Prüfungen:** Native ARM64-Formatprüfung, Clippy und Tests ohne/mit GUI bestanden: 47 Basis-, 132 GUI-, 4/5 CLI-Tests; separater Software-Layoutlauf mit 92 Bildern bei 1080p/720p bestanden und betroffene Ansichten gesichtet. Zwei Hardware-/Layouttests im regulären GUI-Lauf ignoriert; Layout separat ausgeführt. Code d38d4a2faf0a, Quellarchiv 048ee749519a. Keine TV-Abnahme.
- **Übertragung/Installation:** Getrennt auf dem bestätigten Entwicklungs-Pi geprüft; aktive Installation durch dieses Paket nicht gewechselt. Binärversion und Textdemo geprüft; kein veröffentlichtes Image oder Main-Merge.
- **Offene Nachtests:** Tatsächliche Aktivierung und TV-/CEC-/A/V-Abnahmen getrennt; verbleibende Einzelpunkte in BUGFIXIG.md

<!-- /jellybox-change:gui2-bug14 -->

<!-- jellybox-change:gui2-bug13 version=0.1.43 -->
## 2026-12-24T21:59:30+01:00 · Version 0.1.43 · BUG13: Alle Anzeigen und vollständige Rubrikseiten ergänzen

- **Änderung:** BUG13: Alle Anzeigen und vollständige Rubrikseiten ergänzen
- **Quellstand:** dev auf 3da0d7f; eigener freigegebener Einzelpunkt, Quell- und Codekennung im Prüfprotokoll
- **Prüfungen:** Native ARM64-Formatprüfung, Clippy und Tests ohne/mit GUI bestanden: 47 Basis-, 132 GUI-, 4/5 CLI-Tests; separater Software-Layoutlauf mit 90 Bildern bei 1080p/720p bestanden und betroffene Ansichten gesichtet. Zwei Hardware-/Layouttests im regulären GUI-Lauf ignoriert; Layout separat ausgeführt. Code f166864b5dc5, Quellarchiv fd47fd855d61. Keine TV-Abnahme.
- **Übertragung/Installation:** Getrennt auf dem bestätigten Entwicklungs-Pi geprüft; aktive Installation durch dieses Paket nicht gewechselt. Binärversion und Textdemo geprüft; kein veröffentlichtes Image oder Main-Merge.
- **Offene Nachtests:** Tatsächliche Aktivierung und TV-/CEC-/A/V-Abnahmen getrennt; verbleibende Einzelpunkte in BUGFIXIG.md

<!-- /jellybox-change:gui2-bug13 -->

<!-- jellybox-change:gui2-bug12 version=0.1.42 -->
## 2026-12-24T21:48:19+01:00 · Version 0.1.42 · BUG12: Zufällig entdecken mit eigener Titelzahl ergänzen

- **Änderung:** BUG12: Zufällig entdecken mit eigener Titelzahl ergänzen
- **Quellstand:** dev auf 1fd8bd2; eigener freigegebener Einzelpunkt, Quell- und Codekennung im Prüfprotokoll
- **Prüfungen:** Native ARM64-Formatprüfung, Clippy und Tests ohne/mit GUI bestanden: 47 Basis-, 127 GUI-, 4/5 CLI-Tests; separater Software-Layoutlauf mit 86 Bildern bei 1080p/720p bestanden und betroffene Ansichten gesichtet. Zwei Hardware-/Layouttests im regulären GUI-Lauf ignoriert; Layout separat ausgeführt. Code 8beb77aec5be, Quellarchiv 858b6179b5e5. Keine TV-Abnahme.
- **Übertragung/Installation:** Getrennt auf dem bestätigten Entwicklungs-Pi geprüft; aktive Installation durch dieses Paket nicht gewechselt. Binärversion und Textdemo geprüft; kein veröffentlichtes Image oder Main-Merge.
- **Offene Nachtests:** Tatsächliche Aktivierung und TV-/CEC-/A/V-Abnahmen getrennt; verbleibende Einzelpunkte in BUGFIXIG.md

<!-- /jellybox-change:gui2-bug12 -->

<!-- jellybox-change:home-header-actions version=0.1.41 -->
## 2026-12-24T21:33:44+01:00 · Version 0.1.41 · BUG11: Untere Startseitenaktionen entfernen und Header-Fokus erhalten

- **Änderung:** BUG11: Untere Startseitenaktionen entfernen und Header-Fokus erhalten
- **Quellstand:** dev auf 7a8a5fa; eigener freigegebener Einzelpunkt, Quell- und Codekennung im Prüfprotokoll
- **Prüfungen:** Native ARM64-Formatprüfung, Clippy und Tests ohne/mit GUI bestanden: 47 Basis-, 124 GUI-, 4/5 CLI-Tests; separater Software-Layoutlauf mit 84 Bildern bei 1080p/720p bestanden und betroffene Ansichten gesichtet. Zwei Hardware-/Layouttests im regulären GUI-Lauf ignoriert; Layout separat ausgeführt. Code dc2e27c75926, Quellarchiv 2508845d97ff. Keine TV-Abnahme.
- **Übertragung/Installation:** Getrennt auf dem bestätigten Entwicklungs-Pi geprüft; aktive Installation durch dieses Paket nicht gewechselt. Binärversion und Textdemo geprüft; kein veröffentlichtes Image oder Main-Merge.
- **Offene Nachtests:** Tatsächliche Aktivierung und TV-/CEC-/A/V-Abnahmen getrennt; verbleibende Einzelpunkte in BUGFIXIG.md

<!-- /jellybox-change:home-header-actions -->

<!-- jellybox-change:gui-round2-concepts version=0.1.40 -->
## 2026-12-24T21:15:42+01:00 · Version 0.1.40 · Vier Designkonzepte für neun neue GUI-Punkte zur Nutzerfreigabe vorbereiten

- **Änderung:** Vier Designkonzepte für neun neue GUI-Punkte zur Nutzerfreigabe vorbereiten
- **Quellstand:** dev auf 917ffc6; neun neue Nutzerpunkte in BUGFIXIG.md vollständig erhalten und als BUG11 bis BUG19 zugeordnet
- **Prüfungen:** Vier endgültige PNG-Konzepte mit eingebautem Imagegen erzeugt, gezielt vereinheitlicht und visuell geprüft. PNG-SHA256/Abmessungen und zwei Prompt-JSONs, 36 Markdown-Dateien mit 603 lokalen Links/Ankern und Codeblock-Paaren, Version/Cargo und git diff --check bestanden. Nutzerformulierungen abgeglichen, Checkboxen offen. App-/Build-Code unverändert; keine native App-Laufzeitprüfung in diesem Konzeptpaket.
- **Übertragung/Installation:** Keine App-Implementierung, kein Pi-Update, kein neues Image oder Release; reines Konzept-/Dokumentationspaket ohne CI-Imagebau
- **Offene Nachtests:** Ausdrückliche Nutzerfreigabe der Konzepte A bis D steht aus. Danach BUG11 bis BUG19 in Reihenfolge autonom mit je eigener neuer Version, nativen Prüfungen, eigenem Commit und Push auf dev umsetzen; tatsächliche Aktivierung und TV-Abnahme getrennt führen

<!-- /jellybox-change:gui-round2-concepts -->

<!-- jellybox-change:beginner-documentation version=0.1.39 -->
## 2026-12-24T21:10:12+01:00 · Version 0.1.39 · README und Installation für Einsteiger neu aufbauen und technische Übersicht auslagern

- **Änderung:** README und Installation für Einsteiger neu aufbauen und technische Übersicht auslagern
- **Quellstand:** dev auf c60566a; neue Nutzerpunkte in BUGFIXIG.md unverändert erhalten
- **Prüfungen:** 35 Markdown-Dateien mit 587 lokalen Links/Ankern und Codeblock-Paaren, 3 unveränderte native UI-Aufnahmen, Version/Cargo und git diff --check bestanden. Nutzerergänzungen bytegleich erhalten; App-/Build-Code unverändert. Imager-/Quick-Connect-Anleitung mit offiziellen Quellen und vorhandenen Menütexten abgeglichen. Dokumentationscommit ohne CI-Imagebau; keine neue App-Laufzeitprüfung.
- **Übertragung/Installation:** Nutzer bestätigt erfolgreiche Installation des veröffentlichten Images 0.1.38; keine eigene Geräteaktion, kein neues Image oder Release
- **Offene Nachtests:** Neun neue GUI-Punkte erhalten zunächst Konzepte zur Nutzerfreigabe; detaillierte Karten-/TV-/CEC-/A/V-Abnahmen bleiben getrennt

<!-- /jellybox-change:beginner-documentation -->

<!-- jellybox-change:main-image-promotion version=0.1.38 -->
## 2026-12-24T14:21:14+01:00 · Version 0.1.38 · Aktuellen dev-Stand mit festem Image-Nutzer und GUI-Erweiterungen als Main-Release veröffentlichen

- **Änderung:** Aktuellen dev-Stand mit festem Image-Nutzer und GUI-Erweiterungen als Main-Release veröffentlichen
- **Quellstand:** dev 01bb9ef über PR 6 regulär nach main gemergt; Main-/Tag-Commit 761823689233937ffdab7c93cbadfb602f7a3562; v0.1.38
- **Prüfungen:** PR-Lauf 51594356179 und Main-Lauf 51595859600 erfolgreich: native ARM64-Format/Clippy/Core-/GUI-/Werkzeugtests, vollständiges Image und vier Boot-/Berechtigungsprüfungen. Acht Assets, 149 Quellen gegen Git, vollständiges XZ/Rohimage und Imager-Manifest lokal geprüft. Erster Windows-Werkzeuglauf umgebungsbedingt fehlgeschlagen (77 Fälle, 34 übersprungen, 2 Fehler, 1 Fehlschlag); native Prüfung bestanden. Überholte Vorläufe beendet; unterbrochene Statusabfrage lesend fortgesetzt.
- **Übertragung/Installation:** Release v0.1.38 veröffentlicht; lokal .build/release-0.1.38-761823689233, SHA256 d37d7a1be9b9552d8e56a6618111aa63562ce4f69fd3232f2e44029e8d426375; vier erfolgreiche Images aufbewahrt. Entwicklungs-Pi unverändert 0.1.37, keine Karte beschrieben und keine privaten Testpasswörter veröffentlicht.
- **Offene Nachtests:** HOME05, SCROLL04, SETTINGS05 sowie neuer SD-Erststart, Wiederanlauf und vollständige TV-/CEC-/A/V-Abnahmen bleiben offen; automatischer Full Shutdown gesperrt.

<!-- /jellybox-change:main-image-promotion -->

<!-- jellybox-change:grouped-settings version=0.1.37 -->
## 2026-12-23T23:24:53+01:00 · Version 0.1.37 · Freigegebene Kategorien und eigene Einstellungsseiten

- **Änderung:** Freigegebene Kategorien und eigene Einstellungsseiten
- **Quellstand:** dev auf 0a3e6b8, eigener Menue-Schritt
- **Prüfungen:** Native ARM64-Formatprüfung, Clippy und Tests ohne/mit gui bestanden: 47 Basis-, 124 GUI-, 4/5 CLI-Tests; separater Layoutlauf mit 84 Bildern bei 1080p/720p bestanden. Kategorieübersicht und Unterseiten visuell kontrolliert. Migration mit tatsächlichen 0.1.31-/0.1.37-Einstellungsmodulen an synthetischer Datei bestanden. Drei überholte isolierte Prüfläufe zugunsten ergänzter Rückwegfälle und Layoutverankerung beendet; aktive App blieb erhalten. Quellmanifest 2ea0fdb86601, formatierter Code 6f8c76d2631b. TV-Abnahme offen.
- **Übertragung/Installation:** Geschützter Wechsel am 2026-12-23T23:52:22+01:00 auf dem bestätigten Entwicklungs-Pi: regulärer ARM64-Release-Build opt-level=1; Version 0.1.37, Code 6f8c76d2631b, Binärdatei f98f01346530. Tatsächlicher Prozess/Hash und Grafik-Bereitschaft, enabled/active, NRestarts=0 und abgeschlossenes Journal geprüft. Sitzung, Anzeige- und Servereinstellungen hashgleich; Vorgänger 0.1.31 erhalten. Neue Startseite nach Anmeldung am echten Server erreicht; keine TV-/CEC-/A/V-Abnahme daraus abgeleitet.
- **Offene Nachtests:** Alle Kategorien, Rueckwege und Speichern am TV pruefen

<!-- /jellybox-change:grouped-settings -->

<!-- jellybox-change:passive-scrollbars version=0.1.36 -->
## 2026-12-23T23:13:43+01:00 · Version 0.1.36 · Freigegebene Bildlaufleisten fuer lange Listen und Raster

- **Änderung:** Freigegebene Bildlaufleisten fuer lange Listen und Raster
- **Quellstand:** dev auf 812b28e, eigener Indikator-Schritt
- **Prüfungen:** Native ARM64-Formatprüfung, Clippy und Tests ohne/mit gui bestanden: 47 Basis-, 119 GUI-, 4/5 CLI-Tests; separater Layoutlauf mit 82 Bildern bei 1080p/720p bestanden. Leisten und Abstände visuell kontrolliert. Version/Demo und aktive Vorgänger-App geprüft. Erster Slint-Syntaxfehler korrigiert, vollständiger Wiederholungslauf bestanden. Quellmanifest 5cdd21520eed, formatierter Code 436f3a6a597b. TV-Abnahme offen.
- **Übertragung/Installation:** Getrennte Vorbereitung; aktive Version bleibt erhalten
- **Offene Nachtests:** Bildlaufleisten und Navigation am TV pruefen

<!-- /jellybox-change:passive-scrollbars -->

<!-- jellybox-change:home-movie-rows version=0.1.35 -->
## 2026-12-23T22:56:43+01:00 · Version 0.1.35 · Startseite mit drei Filmrubriken und eigenen Titelzahlen

- **Änderung:** Startseite mit drei Filmrubriken und eigenen Titelzahlen
- **Quellstand:** dev auf 56ce730, neues Arbeitspaket
- **Prüfungen:** Native ARM64-Formatprüfung, Clippy und Tests ohne/mit gui bestanden: 47 Basis-, 119 GUI- und 4/5 CLI-Tests; zwei gesonderte Hardware-/Layouttests regulär ignoriert, Layouttest separat bestanden (76 Bilder bei 1080p/720p). Startseite, Favoriten, Leerzustand und Titelzahleinstellungen visuell kontrolliert. Version und Demo geprüft. Quellmanifest 7fa8dee9d76e, formatierter Code 8c43383dc00a. TV-Abnahme offen.
- **Übertragung/Installation:** Getrennte Vorbereitung; aktive Version bleibt erhalten
- **Offene Nachtests:** TV-Bedienung und echte Jellyfin-Rubriken pruefen

<!-- /jellybox-change:home-movie-rows -->

<!-- jellybox-change:image-poweroff-user-confirmation version=0.1.34 -->
## 2026-12-23T22:43:33+01:00 · Version 0.1.34 · Nutzer bestätigt Ausschalten direkt nach dem Image-Start

- **Änderung:** Nutzer bestätigt Ausschalten direkt nach dem Image-Start
- **Quellstand:** dev auf Basis 9b230cd; Gerätebeobachtung zum bereitgestellten Testimage 0.1.33, Build 17b5aca
- **Prüfungen:** Nutzer bestätigt manuelles Abschalten unmittelbar nach Hochfahren des neuen Images. Sieben Markdown-Dateien mit 210 lokalen Links/Ankern und Codeblock-Paaren, Versions-/Cargo-Konsistenz und git diff --check bestanden. Keine App-Code-Änderung und keine neue App-/Image-Abnahme für den reinen Dokumentationsstand.
- **Übertragung/Installation:** Nur Abnahmedokumentation; geprüftes Image bleibt 0.1.33, keine neue Installation oder neues Image
- **Offene Nachtests:** Manueller Wiederanlauf und Autostart nach diesem Ausschalten noch nicht bestätigt; vollständige P2-/CEC-/A/V-Prüfungen getrennt

<!-- /jellybox-change:image-poweroff-user-confirmation -->

<!-- jellybox-change:image-manual-poweroff version=0.1.33 -->
## 2026-12-23T20:33:53+01:00 · Version 0.1.33 · Manuelles Ausschalten im frischen Image ohne SSH-Nacharbeit einrichten

- **Änderung:** Manuelles Ausschalten im frischen Image ohne SSH-Nacharbeit einrichten
- **Quellstand:** dev auf Basis 9f7b6ee; Nutzer bestätigt Image 0.1.32 grundsätzlich und meldet fehlende Ausschaltfreigabe
- **Prüfungen:** Nativ auf dem bestätigten Entwicklungs-Pi: 90 Python-Werkzeugtests (4 umgebungsbedingte Ausnahmen), Formatprüfung, Clippy, 47 Basistests und 4 CLI-Tests sowie Versionsabfrage und Textdemo 0.1.33 bestanden. Quellmanifest 0c57d9771814. Die tatsächlichen Polkit-/logind-Prüfungen folgen im ARM64-Image; keine Regeländerung oder Abschaltung auf dem Pi.
- **Übertragung/Installation:** Keine Änderung am bestehenden Pi; neues Image in Vorbereitung
- **Offene Nachtests:** Jetzt ausschalten nach frischem Kartenstart, Pi-Halt und manueller Wiederanlauf

- **Erster Image-Prüflauf:** Lauf 51421078108 für 3c18b02: ARM64-Client erfolgreich; Image im Berechtigungs-Gegentest gestoppt. pkcheck meldet eine erforderliche Authentifizierung ohne Interaktion als Status 2, nicht als technischen Fehler. Prüfauswertung auf die dokumentierten Ablehnungs-/Challenge-Status 1–3 korrigiert; Status 126/127 bleiben harte Fehler. Gezielt durch Regressionstests abgesichert. Die Image-Regel wird dabei nicht erweitert. Referenz: [Debian-Trixie-Handbuch](https://manpages.debian.org/trixie/polkitd/pkcheck.1.en.html). Noch kein neues Image ausgeliefert.

- **Abschluss desselben Pakets:** Vollständiger ARM64-Lauf [51422679633](https://github.com/know-how-schmiede/JellyBox/actions/runs/51422679633) für 17b5aca214931f72f5c4ec899590d04a8d8d013a erfolgreich: Core-/GUI-Prüfungen, vier Bootprüfungen mit tatsächlicher Polkit-/logind-Antwort, positive Ausschaltaktionen nur in der App-Cgroup sowie negative Prüfungen für fremde Aufrufer, Neustart und Inhibitor-Umgehung. Kein Shutdown ausgelöst. Artefakt und exakter Git-Quellbaum lokal geprüft, Testpasswort ausschließlich in lokaler Kopie ergänzt. Unabhängige Image-/Regelrechte-/App-/Passwort-/Prüfsummenprüfung bestanden. Quelle 949ca391818b, Binärdatei 15a09aa89a6e, lokales Testimage 2b4180f9ddfd. Imager-Manifest erzeugt und mit tatsächlichem Image abgeglichen. Eigene Version committiert; kein Release/Tag oder SD-Schreiben und keine Berechtigungsänderung am bestehenden Pi. Echte neue Kartenprobe, vollständiger Halt und manueller Wiederanlauf bleiben [IMGPWR05](docs/TEST_PLAN.md#52-ausschalten-direkt-im-frischen-image).

<!-- /jellybox-change:image-manual-poweroff -->

<!-- jellybox-change:fixed-image-user version=0.1.32 -->
## 2026-12-23T16:09:34+01:00 · Version 0.1.32 · Festen Image-Nutzer und getrennten optionalen Wartungszugang vorbereiten

- **Änderung:** Festen Image-Nutzer und getrennten optionalen Wartungszugang vorbereiten
- **Quellstand:** dev auf Basis e4cb0c9; Nutzer bestätigt BUG01 bis BUG06 auf Pi
- **Prüfungen:** Auf dem bestätigten Pi: 89 Python-Werkzeugtests (4 umgebungsbedingte Ausnahmen), Rust-Formatprüfung, Clippy, 47 Basistests und 4 CLI-Tests bestanden; Versionsabfrage und Textdemo 0.1.32 geprüft. Quellmanifest c88487efa16b. PowerShell-Imager-Test sowie lokale Shadow-Dateirechte/-Abbruchtests bestanden. ARM64-Gesamtbuild und Imageprüfung folgen.
- **Übertragung/Installation:** Entwicklungs-Pi unverändert auf bestätigter 0.1.31; neues Testimage in Vorbereitung
- **Offene Nachtests:** Frische SD-Karte, Erststart und Neustart am TV mit Nutzer

- **Nachprüfung desselben Pakets:** Ein belegter temporärer Shadow-Dateiname führt zum Abbruch, ohne die fremde Datei oder das bisherige Passwortfeld zu ändern. Mit Einweg-Testdaten geprüft. Die Erststart-Dienstbeschreibung benennt jetzt das feste App-Konto. Erster ARM64-Clientlauf für 6b59170 erfolgreich; vollständiger Image-/Erststartnachweis folgt am abschließenden Quellstand.

- **Erster vollständiger Imagebau:** Lauf 51367512785 für 6b59170 erfolgreich, einschließlich beider Konto-Overlays und je zweier Systemd-Boots. Noch kein ausgeliefertes Image. Abschließende Nachschärfung: offizielle Pi-Benutzerfertigstellung entfernt auch den vorübergehenden SSH-Umbenennungsbefehl und aktiviert die normale Konsole; Cloud-init behält seine Pi-OS-Kennung. Letzteres und die Ablehnung reservierter Konten sind mit der tatsächlichen Cloud-init-Installation auf dem Pi ohne Kontoänderung geprüft. Abschließender Imagebau prüft außerdem SSH standardmäßig inaktiv und bei optionaler Aktivierung mit gesperrtem App-SSH-Login.

- **SSH-Voreinstellung berichtigt:** Kandidat b59c610, Lauf 51369688545: Clientprüfungen erfolgreich, Imageausgabe durch die neue SSH-Standardprüfung verhindert. Systemds Erststart-Presets aktivierten bisher nicht ausdrücklich ausgeschlossene SSH-Dienste/Sockets. Das Image-Preset schließt nun ssh.service und ssh.socket aus; spätere ausdrückliche Imager-/sshswitch-Aktivierung bleibt möglich. Beide Bootvarianten prüfen Socketzustand und ohne Anpassung zusätzlich den geschlossenen TCP-Port 22. Kein Kandidat dieses fehlgeschlagenen Laufs ausgeliefert.

- **Abschluss desselben Pakets:** Vollständiger ARM64-Lauf [51371373741](https://github.com/know-how-schmiede/JellyBox/actions/runs/51371373741) für ef9d40fc195f3ebfc3022538a5a43821262d80b4 erfolgreich; 90 Python-Tests (1 Ausnahme), Formatprüfung, Clippy, 47 Basis-/113 GUI- und 4/5 CLI-Tests; 2 weitere GUI-Prüfungen regulär ignoriert. Vier Systemd-Testboots prüfen beide Konto-Varianten und die getrennten SSH-Vorgaben. Öffentliches Artefakt samt exaktem Git-Quellarchiv lokal verifiziert. Lokale Testkopie mit beauftragter Passwortvorgabe erstellt; unabhängige Rücklese-, Standard-libcrypt- und Kompressions-/Prüfsummenprüfung bestanden. Quelle e454c0fb0838, Binärdatei 7a37d6cdf27c, Testimage d41fe8f961fd. Imager-Manifest am tatsächlichen Speicherort erstellt. Entwicklungs-Pi unverändert auf 0.1.31, keine SD-Karte beschrieben, kein Release/Tag. Neue Karte, reale Anmeldung und TV-/Netzwerk-/Neustarttests einschließlich separater Ausschaltfreigabe offen. Ausführliche Nachweise: [IMGUSER01–06](docs/TEST_PLAN.md#51-fester-image-nutzer-und-neues-testimage).

<!-- /jellybox-change:fixed-image-user -->

<!-- jellybox-change:bugfix-system-info version=0.1.31 -->
## 2026-12-23T14:33:07+01:00 · Version 0.1.31 · Lesende Pi- und Systeminfos in Einstellungen ergänzen

- **Änderung:** Lesende Pi- und Systeminfos in Einstellungen ergänzen
- **Quellstand:** dev auf Basis 82b0025; BUG06
- **Prüfungen:** Native ARM64-Formatprüfung, Clippy und Tests ohne/mit gui bestanden (47 Basis- und 113 GUI-Tests, CLI-Tests); Layoutlauf bestanden (68 Bilder in 1080p/720p), Version geprüft. Quellmanifest a249f00479a8, formatierter Code ba64e7b66af4. TV-Abnahme offen.
- **Übertragung/Installation:** Gesamtstand 0.1.31 auf dem bestätigten Entwicklungs-Pi über den journalisierten Installer aktiviert; Vorgänger 0.1.25 erhalten. Code ba64e7b66af4, optimierte Binärdatei 385a9bc0d0a7. Journal committed/verified_target, tatsächliche Prozessdatei und Hash, --version, GUI-Startmeldung sowie aktiver/aktivierter Benutzerdienst ohne automatische Neustarts bestätigt. Jellyfin-Sitzung, Anzeige- und Servereinstellungen bytegleich erhalten.
- **Offene Nachtests:** BUG06 und gemeinsamer TV-Durchgang; danach neues Image und SD-Kartentest

- **Abschlussabgleich 2026-12-23T14:57:39+01:00:** Optimierter ARM64-Build und Laufzeitbibliotheken geprüft; Systeminfoseite und Menüeintrag in 1080p/720p visuell geprüft. Der erste Nachtest verwendete ein hier leeres Benutzerjournal; mit Systemjournal, Benutzerdienst und Prozess-ID ist die Startzeile nachgewiesen. Der bereits erfolgreich abgeschlossene Wechsel wurde lesend abgeglichen. Gemeinsame TV-Abnahme sowie neuer Image-/SD-Kartentest bleiben offen.

<!-- /jellybox-change:bugfix-system-info -->

<!-- jellybox-change:bugfix-prefetch-row version=0.1.30 -->
## 2026-12-23T14:25:06+01:00 · Version 0.1.30 · Nächste Bilderzeile nach den sichtbaren Bibliotheksbildern vorladen

- **Änderung:** Nächste Bilderzeile nach den sichtbaren Bibliotheksbildern vorladen
- **Quellstand:** dev auf Basis 0176e86; BUG05
- **Prüfungen:** Native ARM64-Formatprüfung, Clippy und Tests ohne/mit gui bestanden (47 Basis- und 109 GUI-Tests, CLI-Tests); Layoutlauf bestanden (64 Bilder in 1080p/720p), Version geprüft. Quellmanifest df2f1087d0c7, formatierter Code 0b0a540c35b3. TV-Abnahme offen.
- **Übertragung/Installation:** Keine Aktivierung; bisherige Pi-Installation erhalten
- **Offene Nachtests:** BUG05: Scrollen mit echten Serverbildern und Speicherverbrauch am TV

<!-- /jellybox-change:bugfix-prefetch-row -->

<!-- jellybox-change:bugfix-poster-details version=0.1.29 -->
## 2026-12-23T14:06:34+01:00 · Version 0.1.29 · Eigene Titeldetailseite mit Poster und vollständiger Beschreibung

- **Änderung:** Eigene Titeldetailseite mit Poster und vollständiger Beschreibung
- **Quellstand:** dev auf Basis 4abe165; BUG04
- **Prüfungen:** Native ARM64-Formatprüfung, Clippy und Tests ohne/mit gui bestanden (47 Basis- und 108 GUI-Tests, CLI-Tests); Layoutlauf bestanden (64 Bilder in 1080p/720p), Version geprüft. Quellmanifest 7a55d7abf408, formatierter Code 06257690ad16. TV-Abnahme offen.
- **Übertragung/Installation:** Keine Aktivierung; bisherige Pi-Installation erhalten
- **Offene Nachtests:** BUG04: Poster, Beschreibungsseiten, Fortsetzen und Rückkehr am TV

- **Korrekturen im selben Paket:** Clippy-Befund zur Größe des erweiterten Detailevents durch Box-Übergabe behoben. Layout für lange Titel angepasst. Die erste Sichtprüfung zeigte eine zentrierte Balkenfüllung; links verankert und alle nativen Prüfungen wiederholt. Abschließender Pixeltest in 1080p/720p bestätigt die links beginnende 5-Prozent-Füllung.

<!-- /jellybox-change:bugfix-poster-details -->

<!-- jellybox-change:bugfix-media-hero version=0.1.28 -->
## 2026-12-23T13:58:45+01:00 · Version 0.1.28 · Ausgewählter Titel mit Metadaten und direkten Wiedergabeaktionen

- **Änderung:** Ausgewählter Titel mit Metadaten und direkten Wiedergabeaktionen
- **Quellstand:** dev auf Basis 4bb2ed8; BUG03
- **Prüfungen:** Native ARM64-Formatprüfung, Clippy und Tests ohne/mit gui bestanden (47 Basis- und 107 GUI-Tests, CLI-Tests); Layoutlauf bestanden (62 Bilder in 1080p/720p), Version geprüft. Quellmanifest 28b0678456ce, formatierter Code 0c810f458f7f. TV-Abnahme offen.
- **Übertragung/Installation:** Keine Aktivierung; bisherige Pi-Installation erhalten
- **Offene Nachtests:** BUG03: Titelwechsel, Abspielen, Fortsetzen und Fokusführung am TV

<!-- /jellybox-change:bugfix-media-hero -->

<!-- jellybox-change:bugfix-rounded-artwork version=0.1.27 -->
## 2026-12-23T13:37:15+01:00 · Version 0.1.27 · Abgerundete Vorschaubilder im Software-Renderer

- **Änderung:** Abgerundete Vorschaubilder im Software-Renderer
- **Quellstand:** dev auf Basis 0294266; BUG02
- **Prüfungen:** Native ARM64-Formatprüfung, Clippy und Tests ohne/mit gui bestanden (47 Basis- und 105 GUI-Tests, CLI-Tests); Layoutlauf bestanden (58 Bilder in 1080p/720p), Version geprüft. Quellmanifest 9c5eeaf8fd87. TV-Abnahme offen.
- **Übertragung/Installation:** Keine Aktivierung; bisherige Pi-Installation erhalten
- **Offene Nachtests:** BUG02: Poster und Karten in 1080p/720p am TV prüfen

- **Korrekturen im selben Paket:** Erster Build wegen Slint-Subtraktionssyntax abgebrochen; korrigiert. Die erste Sichtprüfung zeigte automatisch zentrierte Eckmasken; Positionen explizit gesetzt und alle nativen Prüfungen wiederholt. Abschließender Pixelvergleich: Bildinneres in 1080p/720p unverändert, alle 16 geprüften Außenecken ausgespart.

<!-- /jellybox-change:bugfix-rounded-artwork -->

<!-- jellybox-change:bugfix-focus version=0.1.26 -->
## 2026-12-23T13:34:29+01:00 · Version 0.1.26 · Mintfarbener Fokus mit dunkler Schrift und weißem Rahmen

- **Änderung:** Mintfarbener Fokus mit dunkler Schrift und weißem Rahmen
- **Quellstand:** dev auf Basis 6fa2ce0; BUG01
- **Prüfungen:** Native ARM64-Formatprüfung, Clippy und Tests ohne/mit gui bestanden (47 Basis- und 105 GUI-Tests, CLI-Tests); Layoutlauf bestanden (58 Bilder in 1080p/720p), Version geprüft. Quellmanifest 7b44a8e3d294. TV-Abnahme offen.
- **Übertragung/Installation:** Keine Aktivierung; bisherige Pi-Installation erhalten
- **Offene Nachtests:** BUG01: TV-Fokus in Menüs, Dialog, Player und Bibliothek prüfen

<!-- /jellybox-change:bugfix-focus -->

## 2026-12-22T22:15:47+01:00 · Version 0.1.25 · Main-Übernahme und neues Client-Image abgeschlossen

- **Auftrag und Quellstand:** Grundsätzliche Navigation vom Nutzer bestätigt, weitere Verbesserungen später. PR 5 nach erfolgreichen Prüfungen regulär gemergt; Main-Commit 0530c0d197e3c0c2a2abab404e2e7557f6a66ad6, Eltern d6400d4 und 1692425 erhalten. Anschließend lokale Main-/Dev-Zeiger per Fast-forward angeglichen und Dev gepusht. Kein Reset, Force-Push oder Branch-Ersatz.
- **GitHub-Prüfungen:** PR-Läufe 51166885570 und 51166885950 erfolgreich. Manueller Main-Lauf 51168893967 erfolgreich: native ARM64-Format-/Clippy-/Core-/GUI-Prüfungen, 51 Core- und 110 reguläre GUI-Tests; 87 Pythonfälle, 86 bestanden und ein plattformbedingt übersprungen. Zwei explizite GUI-Prüfungen regulär ignoriert; frühere echte Pi-/MP4-/TS-/KMS-Nachweise bleiben getrennt.
- **Image und Veröffentlichung:** Vollständiges 6-GiB-Image mit App und Laufzeitpaketen, ext4-/Bibliotheks-/Plugin-/Versions-/Hashprüfung und zwei Containerstarts mit SSH-Banner, UID-1000-Launcher und stabilen Hostschlüsseln bestanden. Imager-Nutzer und Player simuliert, keine neue physische Pi-Abnahme. Main-Commit, Tag v0.1.25 und Buildnachweis stimmen überein. [Release mit Downloads](https://github.com/know-how-schmiede/JellyBox/releases/tag/v0.1.25), [Main-Lauf](https://github.com/know-how-schmiede/JellyBox/actions/runs/51168893967).
- **Downloadprüfung:** 8 Release-Dateien lokal heruntergeladen und SHA256-/Upload-Digests geprüft; 128 Quelldateien gegen Git-Commit abgeglichen. Image 1080624304 Byte komprimiert, SHA256 f1e3f5fc29f778b28af5f8709d0b472d7dc306a7eaebcc8001373a8e38aff433. Anwendungscode weiter c67666aaf1a0; CI-Binärhash ac965a7cf813 ist vom installierten Pi-Build zu unterscheiden. Vier erfolgreiche lokale Images behalten, 1 ältere geprüfte Image-Datei(en) gemäß Regel entfernt; Quellarchive/Nachweise erhalten.
- **Dev-Folgearbeit und Grenzen:** Fester Nutzer jellybox und gewünschte Testpasswort-Vorgabe verbindlich für nächsten Dev-Schritt dokumentiert. Aktuelles Image enthält noch den bisherigen Imager-Benutzerablauf. Vorhandener Pi, Konten, Sitzung, SSH und SD-Karte unverändert; frische Karten-/Boot-/TV-/A/V-/P2-Prüfungen bleiben offen. Separate lokale BUGFIXIG.md unberührt und uncommittet erhalten. Dieses abschließende Prüfprotokoll folgt auf dev, der veröffentlichte Main-Commit bleibt fest.
- **Abschlussdokumentation:** Elf Markdown-Dateien mit 316 lokalen Links/Ankern und Codeblock-Paaren sowie Versions-/Cargo-Konsistenz und git diff --check bestanden. Finaler Nicht-Markdown-Code weiterhin identisch mit dem nativ geprüften Quellmanifest c67666aaf1a0; keine zusätzliche App- oder Installationsänderung für dieses Protokoll.

## 2026-12-22 · Version 0.1.25 · Navigationsprobe und Auftrag für Main-Image

- **Nutzerbefund und Umfang:** Navigation funktioniert grundsätzlich; weitere Verbesserungen werden verschoben. Geprüften aktuellen Stand nach main übernehmen und neues vollständiges Image bauen. Fester Image-Nutzer jellybox und gewünschte Testpasswort-Vorgabe sind als nächster Umsetzungsschritt auf dev beauftragt und vorgemerkt; nicht in das jetzt beauftragte Main-Image aufnehmen.
- **Quellstand:** Dev 73da00e, tatsächlicher origin/main d6400d4 nach Remote-Abgleich. App-Code und auf dem Pi installierte 0.1.25 bleiben unverändert; Code c67666aaf1a0 und Binärhash 609885d8c650. Keine neue App-Version für Abnahme/Verteilung desselben Stands; noch kein neuer Konto-/Image-Funktionsstand.
- **Prüfungen und Veröffentlichung:** Dokumentationsabgleich und reguläre Main-Übernahme in Vorbereitung. Native ARM64-/Image-Prüfungen und Release-Downloads werden anhand der tatsächlichen GitHub-Läufe ergänzt: [Prüfstand](docs/TEST_PLAN.md#49-main-image-nach-navigationsprobe). Physische Bildwechsel-/A/V-/P2- und frische Kartenabnahmen bleiben getrennt.

<!-- jellybox-change:release-seeking-stable-picture version=0.1.25 -->
## 2026-12-22T20:39:41+01:00 · Version 0.1.25 · Spulvorschau bis zum Loslassen und Bild beim Streamwechsel halten

- **Änderung und Grund:** Nutzer bestätigt 0.1.24 grundsätzlich, beanstandet Kapitelrichtung und sichtbaren Hintergrund bei Sprüngen. Hoch wählt jetzt das nächste, Runter das vorige Kapitel. Gedrückt/Wiederholt/Losgelassen bleibt durch die gemeinsame USB-/CEC-Logik erhalten; animierte Zielwahl während Halten, ein Sprung erst nach passendem Loslassen. Kein 0,9-Sekunden-Auto-Sprung, verlorene Freigabe verwirft statt zu springen. Zurück und horizontale Navigation verwerfen die Vorschau.
- **Bild und Übergabe:** Altes Video bleibt während Vorbereitung erhalten; ein begrenztes BGRA-Standbild mit Crop/PAR liegt beim Decoderwechsel hinter der Videoebene. MP4 sucht vor Start im angehaltenen Decoder; neue Sprünge warten auf ein neues Bild. Vorbereitung bei Fehler, Zeitüberschreitung oder Zurück abbrechbar, alte Antworten entwertet. Pause/Fokus erhalten, Stop-/Startmeldungen im Hintergrund geordnet und Vorschau unabhängig weitergeführt.
- **Quellstand:** Basis e2a5cb6 plus Arbeitsbaum auf dev. Code c67666aaf1a0, Binärhash 609885d8c650. Native Formatierung zurückgeholt; eingefrorene Einzeldateien mit tatsächlich geprüftem Buildstand verglichen. GUI-Prüfungen mit Projektcrate opt-level=0, regulärer Artefaktbuild opt-level=1.
- **Prüfungen:** Native Formatprüfung, Clippy ohne/mit GUI, 51 Core- und 110 reguläre GUI-Tests bestanden. 58 Softwareansichten erzeugt, Hilfe/Fokus/Playerleiste bei 1080p/720p gesichtet. Echter lokaler KMS-/DMABuf-Lauf mit 1,3 Sekunden gehaltenem Spulen ohne vorzeitigen Sprung, Loslassen genau einmal, Abbruch, Pause/Fortsetzen/Stopp und sauberem Exit. Echter Controller mit privatem Loopback-Jellyfin bestätigt Kapitel 5/0 Sekunden, Standbilder, erfolgreiche Wechsel ohne Menüpfad, Pause/Fokus, 503 und echte Anfrage-Zeitüberschreitung mit erhaltenem Player, Abbruch und ignorierte späte Antwort sowie Meldereihenfolge. Eingaben injiziert, keine physische neue Abnahme daraus.
- **Korrekturläufe:** Unzulässige Slint-Eingangsanimation auf private Anzeigeeigenschaft verlegt. Falsche Produktkennung des Testservers korrigiert, App-Validierung erhalten. Schneller zweiter Kapitelsprung zeigte ein noch fehlendes neues Bild; Bildbereitschaft und MP4-Startbarriere ergänzt und gesamte native/Controller-Serie erfolgreich wiederholt. Jeder isolierte Gerätetest endete mit Wiederstart der bisherigen 0.1.24.
- **Echtes HTTP:** MP4/TS je 160+80 Hardwarebilder, Pause/Fortsetzen, Ziel 30 Sekunden und null Drops; gespeicherte Serverpositionen unverändert. Erste Bilder 1872/1677 ms, Folgepositionen 33/34 Sekunden. TS einmalige Pufferunterbrechung, MP4 keine; Lauf parallel zum Artefaktbuild. Keine A/V-/Langzeitabnahme daraus. [Einzelnachweise](docs/TEST_PLAN.md#47-loslassen-und-stabiles-bild-beim-sprung).
- **Übertragung/Installation:** Zweimalige atomare Quellvorbereitung und Codegleichheit geprüft. Nach Vorschau geschützt auf 0.1.25 aktiviert; tatsächlicher Prozess, Version/hash, enabled/active, NRestarts=0, unveränderte Sitzung/Anzeige-/Servereinstellungen und Vorgänger 0.1.24 nachgewiesen. Unveränderte Wiederholung ohne Prozesswechsel, --recover bestätigt committed; CEC-Eingabe/Routingbeobachtung und Bibliotheksstart vorhanden. Keine OS-/SSH-/Netzwerk-/Kontenänderung, kein Pi-Reboot/Shutdown oder Release/Tag.
- **Image-Nutzer:** Vorhandenen Image-/Erststartvertrag und offizielle Raspberry-Pi-Vorgaben geprüft. Fester Anwendungsnutzer jellybox sinnvoll; gesperrtes Passwort und optionaler persönlicher Wartungszugang empfohlen. Bekanntes gemeinsames Passwort bei aktivierter SSH-Passwortanmeldung eröffnet denselben LAN-Zugang. Nur [Bewertung](docs/IMAGE_USER.md), kein Konto/Passwort/SSH-Dienst oder Image geändert; eigene spätere Image-Implementierung und frische SD-Prüfung erforderlich.
- **Abschlussprüfung:** Versions-/Cargo-Konsistenz, zehn Markdown-Dateien mit 274 lokalen Links/Ankern und Codeblock-Paaren sowie git diff --check bestanden. Finaler Nicht-Markdown-Code identisch mit nativ geprüftem und aktiviertem Quellmanifest. Versionswerkzeugtests: 14 ausgeführt, zwölf bestanden, zwei plattformbedingt übersprungen. Git-Arbeit auf dev im zuvor autorisierten Commit-/Push-Umfang, kein Main-Merge.
- **Offene Nachtests:** Physische TV-Fernbedienung, Zielanimation und Bildwirkung bei Spul-/Kapitelsprüngen unter 0.1.25. Weitere Standby-/Kabel-/A/V-/Langzeitfälle bleiben getrennt.
- **Anlauf nach Aktivierung:** Gegen 21:39 MEZ zunächst Serverfehlerseite und wartende CEC-Auswahl. Nachfolgende lesende API-Prüfung bestätigt gültige Sitzung, passende Server-/Nutzerkennung und vier erreichbare Bibliotheken. Danach TV-Auswahl, eine Quellenmeldung, CEC-Tasten und Verbindung mit vier Bibliotheken samt Inhalte-/Detailansicht im selben Prozess beobachtet; gegen 21:42 MEZ weiterhin NRestarts=0, Journal committed und Vorgänger erhalten. Vorsorglich vorbereitete Retry-Taste vor dem Senden abgebrochen, weil die App bereits wieder verbunden war. Neue konkrete TV-Probe angefragt; keine automatische Ursachenbehauptung aus diesem vorübergehenden Startbefund.
- **GitHub und spätere Nachprüfung:** Implementierungscommit 12d9d34 auf origin/dev gepusht und tatsächlichen GitHub-Ref abgeglichen; Arbeitsbaum danach sauber. Lesende Geräteprüfung während der TV-Bedienung bestätigt verifizierte aktive/aktivierte 0.1.25, NRestarts=0, Journal committed und Vorgänger 0.1.24. Zehn echte Serversprünge mit zehn verfügbaren Standbildern, null Standbildfehler und null Playerfehler, insgesamt 13 Streamstarts. Zwei TV-Auswahlereignisse, eine Quellenmeldung und CEC-Tasten protokolliert. Konkrete physische Rückmeldung weiterhin getrennt; diese Ergänzung ändert weder App-Code noch Dienst.

<!-- /jellybox-change:release-seeking-stable-picture -->

<!-- jellybox-change:player-arrow-chapter-markers version=0.1.24 -->
## 2026-12-22T19:55:49+01:00 · Version 0.1.24 · Playerleiste vor Aktion und Kapitelmarken in der Zeitleiste

- **Änderung und Grund:** Nutzer bestätigt unter installierter 0.1.23 TV-Steuerung nach Pi-Neustart, Vor-/Zurückspulen und Kapitel vor/zurück, meldet jedoch hakelige Pfeilbedienung. Neuer Auftrag: erster Pfeildruck zeigt Playerleiste und passende Aktion ohne Sprung; Links/Rechts wählen Buttons, OK führt aus. Hoch/Runter wählen Kapitel einmal je Druck. Navigation verwirft eine offene Spulvorschau. Kapitelpositionen als kurze Striche, bei hoher Dichte verkürzt; Fokus auch bei dedizierten Medienaktionen sichtbar. Gemeinsame kontextabhängige Kernel-Tastenlogik für CEC und USB, kein zweiter CEC-Pfad.
- **Quellstand:** Basis e55cffd plus Arbeitsbaum auf dev. Code 52406a735c19, Binärhash c9f50703fc66. Native Formatierung übernommen. Finaler vollständiger Quell-/Einzeldateibeleg mit dem getesteten Buildstand verglichen; regulärer Artefaktbuild opt-level=1, GUI-Prüfungen mit Projektcrate opt-level=0.
- **Prüfungen:** Native Formatprüfung, Clippy ohne/mit GUI, 48 Core- und 105 reguläre GUI-Tests bestanden. 58 Softwareansichten; normale/dichte/fehlende Kapitel, Fokus und Hilfe bei 1080p/720p gezielt geprüft. Erste Sichtprüfung bei 1000 Kapiteln verdeckt Fortschritt; Striche über 200 Marken verkürzt und GUI-Prüfungen/Render/Build erfolgreich wiederholt. Erster KMS-Versuch bei Pause abgebrochen, bisherige 0.1.23 nachgeprüft wieder aktiv; Prüfhelfer auf abgeschlossene CEC-Phase und laufendes Video synchronisiert. Vollständiger Wiederholungslauf bestanden: erster Links-/Rechtsdruck ohne Sprung auch nach 1,2 Sekunden, richtige Fokusbuttons, OK aktiviert, Fokuswechsel verwirft Vorschau, ohne Kapitel keine Hoch-/Runter-Sprünge; Pausensprünge 0/14/4 Sekunden, Fortsetzen/Stopp und Exit 0. Eingaben injiziert; neue physische Bedienabnahme getrennt. [Einzelnachweise](docs/TEST_PLAN.md#46-playerpfeile-und-kapitelmarkierungen).
- **Übertragung/Installation:** Quellarchiv getrennt und atomar hashgeprüft vorbereitet; bestehende 0.1.23 während Build erhalten und nach isoliertem Gerätetest wieder gestartet. Nach Vorschau geschützte Aktivierung der 0.1.24; tatsächliche Prozessdatei, Binärversion/hash, enabled/active, NRestarts=0, unveränderte Sitzung/Anzeige-/Servereinstellungen und erhaltener Vorgänger 0.1.23 geprüft. Wiederholung ohne Prozesswechsel und --recover-Abschluss bestätigt; CEC-Eingabe/Routingbeobachtung und Bibliotheksmenü nachgewiesen. Keine OS-/SSH-/Netzwerk-/Berechtigungsänderung, kein Pi-Reboot/Shutdown oder Image/Release/Tag.
- **Abschlussprüfung:** Version, Cargo und Start-/Binäranzeige stimmen überein. Neun Markdown-Dateien, 260 lokale Links/Anker und Codeblock-Paare sowie git diff --check bestanden. Finaler Nicht-Markdown-Code mit dem getesteten und aktivierten Quellmanifest identisch. Aktivierung und Nachprüfung am 22.12.2026 gegen 20:25 MEZ.
- **GitHub und letzte Prozessprüfung:** Implementierungscommit 6141f80 erfolgreich auf origin/dev gepusht; tatsächlicher GitHub-Ref unabhängig abgeglichen. Anschließend weiterhin verifizierte aktive/aktivierte 0.1.24, NRestarts=0, Journal committed und Vorgänger 0.1.23 erhalten. Eine Quellenmeldung, zwei beobachtete TV-Auswahlereignisse und eingehende CEC-Down-Taste protokolliert. Keine weitere Dienständerung für dieses ergänzte Protokoll.
- **Offene Nachtests:** Neue Pfeilbedienung, Hoch-/Runter-Kapitelsprünge und Kapitelstriche vom Nutzer am TV prüfen; konkrete Nutzerprobe angefragt. Bestätigte Neustart-/Spul-/Kapitelprobe der 0.1.23 bleibt eigener Nachweis; weitere Standby-/Quellenwechsel-, Kabel- und vollständige P2-/A/V-/Langzeitprüfungen bleiben offen.

<!-- /jellybox-change:player-arrow-chapter-markers -->

<!-- jellybox-change:robust-recovery version=0.1.23 -->
## 2026-12-22T19:02:20+01:00 · Version 0.1.23 · Fortsetzbare Updates und CEC-Wiederherstellung

- **Änderung und Grund:** Nutzerauftrag zur robusten Umsetzung einschließlich nötiger GitHub-Commits. CEC-Eingabe sofort nach Zuordnung bereitstellen, Quellenanmeldung getrennt und nicht blockierend; neue TV-Auswahl oder Menü-Neuverbindung kann nach Ablauf erneut autorisieren. Andere Quellen/Zuordnung und funktionierende Tasten entwerten alte Aufträge; keine blinde Wiederholung unbestätigter Sendungen. Atomare Quellvorbereitung und Update-Transaktion mit Sperre, dauerhaftem Journal, Istzustandsabgleich und fortsetzbarer geprüfter Rückkehr implementiert.
- **Quellstand:** Basis 67ed18b plus Arbeitsbaum auf dev. Code 3557e80cc8cf, Binärhash 45688d5e2fee. Eingefrorene Quellen mit Einzeldateibeleg, regulärer Artefaktbuild opt-level=1; GUI-Tests mit Projektcrate opt-level=0. Neue Geräte-/Rohdaten ausschließlich lokal.
- **Prüfungen:** Native Formatprüfung, Clippy ohne/mit GUI, 44 Core- und 101 reguläre GUI-Tests bestanden. Erster GUI-Clippy-Lauf nach zwei Befunden korrigiert und vollständig erfolgreich wiederholt. Finale 87 Python-Prüfungen: 83 bestanden, vier übersprungen, darunter 17 Recovery- und sieben Quellvorbereitungsfälle. CEC-ABI gegen Pi-Header geprüft. Echter KMS-Test: Eingabe spätestens nach 121 ms während vier Sekunden wartender Statusabfrage; Helfer beendet, keine Quellenmeldung; Spulvorschau abbrechen, drei Pausensprünge 0/14/4 Sekunden, Fortsetzen/Stopp und Exit 0. MP4/TS jeweils 160+80 Hardwarebilder ohne Drops, Serverpositionen unverändert. Echter Aktivierungsabbruch nach Link-/Unit-Änderung: --recover stellt ursprüngliche 0.1.21 mit tatsächlichem Prozess/Hash nachgeprüft wieder her. [Einzelnachweise](docs/TEST_PLAN.md#45-fortsetzbare-updates-und-cec-wiederherstellung).
- **Übertragung/Installation:** Vollständiges Archiv vor Entpacken geprüft, atomarer Snapshot zweimal unverändert wiederverwendet und getesteten Code verglichen. Nach erfolgreicher realer Rückkehrprüfung und Vorschau 0.1.23 am bestätigten Entwicklungs-Pi aktiviert; Nachprüfung gegen 19:35 MEZ mit Version/Hash, enabled/active und NRestarts=0. Sitzung, Anzeige- und Servereinstellungen unverändert, Vorgänger 0.1.21 erhalten. Wiederholtes --apply unverändert ohne Neustart; Journal committed und --recover prüft tatsächlichen Stand nach. CEC-Eingabe/Routingbeobachtung, Bibliotheksmenü, genau eine Startmeldung und eingehende CEC-Tasten protokolliert. Keine OS-/SSH-/Netzwerk-/Berechtigungsänderung, kein Pi-Reboot/Shutdown oder Release/Tag.
- **Dokumentation und Abschlussprüfung:** Arbeitsanweisung, zentrale Version, Zuverlässigkeitsvertrag, Entwicklungs-/CEC-Anleitung, Roadmap und Prüfplan aktualisiert. Zehn Markdown-Dateien mit 277 lokalen Links/Ankern und Codeblock-Paaren sowie Versionskonsistenz und git diff --check bestanden. Finaler Nicht-Markdown-Code mit dem nativ geprüften und aktivierten Quellmanifest abgeglichen.
- **Nutzerabnahme und GitHub:** Nutzer bestätigt unter 0.1.23 nach angefragten mindestens 45 Sekunden TV-Standby, Einschalten und HDMI1-Wahl funktionierende Hoch-/Runter-/Zurück-Tasten ohne App-Neustart. Anschließende lesende Nachprüfung: derselbe verifizierte Prozess, NRestarts=0 und Journal committed; zwei beobachtete TV-Auswahlereignisse, insgesamt zwei Quellenmeldungen einschließlich Start sowie CEC-Tasten protokolliert, Vorgänger erhalten. Implementierungscommit 7c6b10d einschließlich der vorhandenen Vorgängercommits erfolgreich auf origin/dev gepusht; dieses ergänzte Abnahmeprotokoll folgt als Dokumentationscommit desselben unveränderten Prüflaufs. Ergänzte Dokumentation: acht Markdown-Dateien, 248 lokale Links/Anker und Codeblock-Paare, Versionskonsistenz und Git-Diff erneut bestanden; kein neuer App-Code oder weiterer Dienstwechsel.
- **Offene Nachtests:** Ein echter Standby-Zyklus bestanden. Weitere Standby-/Quellenwechsel-, physische Spul-/Kapitel-, Kabelwiederkehr- und vollständige P2-/A/V-/Langzeit-/Stromausfallabnahmen bleiben getrennt.

<!-- /jellybox-change:robust-recovery -->

<!-- jellybox-change:reliability-requirements version=0.1.22 -->
## 2026-12-22T17:53:43+01:00 · Version 0.1.22 · Verbindliche Zuverlaessigkeits- und Wiederherstellungskriterien

- **Änderung:** Verbindliche Zuverlaessigkeits- und Wiederherstellungskriterien
- **Quellstand:** Basis d744d6f auf dev; Dokumentationsauftrag, kein neuer Laufzeitstand
- **Prüfungen:** CEC- und Installer-Quellpfade geprueft; fehlende Fortsetzung und Transaktionsabsicherung als offen erfasst. Versionskonsistenz, 14 Python-Versionspruefungen (12 bestanden, zwei plattformbedingt uebersprungen), zehn Markdown-Dateien mit 268 lokalen Links/Ankern und Codeblock-Paaren sowie git diff --check bestanden
- **Übertragung/Installation:** Unveraendert installiert: 0.1.21, Code 320dfc39cacf, Binaerhash a33b3791dbb2. Keine App-/Dienst-/TV-Aktion fuer diese Anforderung
- **Offene Nachtests:** ROB01 bis ROB14: Implementierung und gezielte Fehler-/Wiederaufnahmepruefungen offen; keine vollstaendige Robustheitsabnahme

<!-- /jellybox-change:reliability-requirements -->

## 2026-12-22T17:45:33+01:00 · Version 0.1.21 · Spulen und begrenzte CEC-Startanmeldung geprüft und aktiviert

- **Änderung und Grund:** Nach bestätigter Wiederherstellung der alten Fernsteuerung ergänzt der offene Kandidat ein einmaliges 30-Sekunden-Startfenster für TV-On mit 500 ms Abstand. Frisches On und erneute Zuordnung bleiben Voraussetzung; höchstens eine Quellenmeldung, keine spätere periodische Übernahme. Spulvorschau/Kapitel bleiben enthalten; durch erweiterte Mediendaten vergrößertes Prepare-Paket auf Box<Item> umgestellt. Native Formatierung übernommen.
- **Quellstand:** Basis 68839f4 plus Arbeitsbaum auf dev. Code 320dfc39cacf, Binärhash a33b3791dbb2; regulärer Artefaktbuild opt-level=1, GUI-Prüfungen mit Projektcrate opt-level=0.
- **Prüfungen:** Format aller Rust-Quellen, Clippy ohne/mit GUI, 40 Core-/96 reguläre GUI-Prüfungen bestanden. 54 Softwareansichten erzeugt; sechs neue Playerleisten und Hilfeseite bei 1080p/720p geprüft. Erster Clippy-Lauf wegen large_enum_variant fehlgeschlagen, nach Box<Item>-Korrektur vollständige Wiederholung erfolgreich. Echter KMS-Lauf mit injizierten Kernelereignissen: Vorschau verwerfen, drei Pausensprünge 0/14/4 Sekunden, Fortsetzen/Stopp, Prozess-Exit 0 und genau eine Quellenmeldung nach weiterer Wartezeit. MP4/TS je 160+80 Hardwarebilder, Pause/Fortsetzen, Ziel 30 Sekunden und null Drops; Serverposition unverändert. Keine physische neue Spul-/Kapitelabnahme daraus ableiten.
- **Installation:** Bisherige 0.1.20 nach isolierter Geräteprüfung wiederhergestellt und nachgewiesen. Anschließend Vorschau und geschützte Aktivierung der 0.1.21 am bestätigten Entwicklungs-Pi. Tatsächliche Prozessdatei/Version/Hash, enabled/active, NRestarts=0, unveränderte Sitzung/Anzeige-/Servereinstellungen und erhaltener Vorgänger geprüft. Genau eine CEC-Quellenmeldung und eingehende CEC-Tasten im neuen Prozess protokolliert. Keine OS-/SSH-/Netzwerk-/Berechtigungsänderung, kein OS-Reboot/Shutdown oder Image/Release/Push.
- **Offen:** Nutzerprüfung der neuen Spul-/Kapitelbedienung, HTTP-Spulen bei Pause und zuverlässige Standby-/Start-Rückkehr. Vollständige CEC-/P2-/A/V-/M5-Abnahmen bleiben getrennt. Bestehender dev-Zwischencommit 68839f4 bleibt erhalten; Folgeänderung gehört zum selben nun aktivierten Änderungspaket.

## 2026-12-22T17:27:10+01:00 · Installierte Version 0.1.20 · CEC nach erneuter Startdiagnose wieder bedienbar

- **Befund:** Nutzer meldet JellyBox nach Neustart im Hauptmenü weiterhin ohne Fernbedienung. Aktueller Prozess öffnet das CEC-evdev-Gerät. Das Startprotokoll nennt source_announcement=skipped wegen fehlender frischer TV-On-Antwort; anschließend Bibliotheksmenü. Die jetzige Statusabfrage erhält eine frische TV-On-Antwort.
- **Freigegebene Wiederherstellung:** Die bereits ausdrücklich freigegebene einmalige Active-Source-Meldung nach erneuter TV-On- und Zuordnungsprüfung erfolgreich gesendet. Nutzer bestätigt anschließend funktionierende Hoch-/Runter-/Zurück-Tasten. Keine neue Installation, kein von Codex ausgelöster App-/Pi-Neustart. Geräteadressen und Rohdiagnose bleiben lokal.
- **Folgearbeit:** Offenen v0.1.21-Kandidaten auf Basis 68839f4 um eine begrenzte Startwartephase ergänzen und nativ prüfen. Weiterhin höchstens eine Quellenmeldung je Aktivierung/ausdrücklicher Neuverbindung; keine periodische Quellenübernahme. Neue Standby-/Start- und Spul-/Kapitelabnahmen bleiben getrennt offen.

## 2026-12-22T12:10:01+01:00 · Version 0.1.21 · Lokaler Entwicklungszwischenstand auf dev

- **Auftrag und Umfang:** Auf ausdrücklichen Nutzerwunsch den vorbereiteten Stand auf dev als lokalen Entwicklungszwischenstand sichern. Enthalten: Spulvorschau, Jellyfin-Kapitel, Pausezustand beim Streamwechsel, ergänzte Regressionen und Hilfetexte sowie korrigierter Fernbedienungsnachweis und dokumentierter CEC-Ausfall nach TV-Standby. Kein Abschluss des offenen Änderungspakets daraus ableiten.
- **Quellstand:** Basis 02f53f1; dieser Commit enthält den bisherigen Arbeitsbaum einschließlich neuer Spulanleitung. Lokale Geräte-, Zugangs- und Diagnosekonfiguration bleibt von Git ausgeschlossen. Keine weitere Versionserhöhung für denselben offenen Kandidaten.
- **Prüfungen:** Versionskonsistenz und Git-Diff-Prüfung bestanden. 14 Python-Versionsprüfungen ausgeführt: 12 bestanden, zwei plattformbedingt übersprungen. 12 Markdown-Dateien, 286 lokale Links/Anker und Codeblock-Paare geprüft. Native Rust-Format-/Clippy-/Core-/GUI-/Buildprüfungen und Softwareansichten weiterhin nicht ausgeführt; Pi-Zugriff für die weiteren Prüfungen durch Zeitüberschreitungen der automatischen Freigabeprüfung blockiert.
- **Installation und offen:** Entwicklungs-Pi zuletzt nachweislich 0.1.20, keine neue Installation. Freigegebene einmalige CEC-Neuanmeldung vor einer Quellenmeldung an fehlender erkannter TV-On-Antwort abgebrochen; sichtbare JellyBox auf HDMI1 vom Nutzer bestätigt, Rohantwort noch offen. Reale Wiedergabe, physische Spul-/Kapitelbedienung und zuverlässige Fernsteuerung nach Standby weiter zu prüfen. Lokaler Commit-Auftrag umfasst keinen Push oder Release.

## 2026-12-22T12:04:02+01:00 · Installierte Version 0.1.20 · Freigegebene CEC-Neuanmeldung vor Quellenmeldung abgebrochen

Der Nutzer hat die einmalige CEC-Neuanmeldung ausdrücklich freigegeben. Der Aufruf bestätigte die laufende 0.1.20 und die erwartete eigene CEC-/HDMI-Zuordnung, brach jedoch an der Prüfung auf eine frische TV-On-Antwort ab. Keine Active-Source-Meldung gesendet, keine Dienständerung, kein App-/Pi-Neustart und keine Installation. Der Nutzer bestätigt anschließend den eingeschalteten TV mit sichtbarer JellyBox auf HDMI1. Damit ist eine fehlende erkannte CEC-On-Antwort kein Beleg für einen ausgeschalteten Bildschirm; Rohantwort und Parserergebnis bleiben zu klären. Die Folgeabfrage, einmalige Wiederholung und engere direkte SSH-Statusabfrage wurden durch Zeitüberschreitung der automatischen Freigabeprüfung blockiert; lesende TV-Statusausgabe aus vorhandener Nutzer-SSH-Konsole angefragt. Die konkrete Zustimmung gilt weiter, da keine Quellenmeldung gesendet wurde. Keine erfolgreiche Wiederherstellung oder physische Tastenabnahme behauptet. Der unveröffentlichte Arbeitskandidat bleibt 0.1.21; laufende Spuländerungen erhalten.

## 2026-12-22T11:29:09+01:00 · Installierte Version 0.1.20 · Fernbedienung nach TV-Standby erneut ohne Funktion

- **Nutzerbefund:** TV aus Standby eingeschaltet und Quelle manuell auf HDMI1 gesetzt. JellyBox zeigt Sammlung Serien; keine Fernbedienungstaste wirkt, auch Zurück zur Startseite nicht. Vorherige positive Bedienbeobachtung gilt nicht als Standby-Wiederverbindungsabnahme.
- **Quell-/Installationsstand:** Aktiver Prozess per SSH tatsächlich als 0.1.20 am bisherigen Release nachgewiesen; NRestarts=0, Dienst active/running. 0.1.21 weiterhin nur lokaler Arbeitskandidat einschließlich Spulerweiterung, nicht kopiert oder aktiviert.
- **Diagnose:** Erste lesende Abfrage bestätigt verbundenen HDMI-Anschluss, gültige eigene CEC-Registrierung mit RC-Passthrough und vorhandenes Kernel-Eingabegerät. Protokollfilter konnte im ersten Versuch wegen fehlendem `rg` auf dem Pi nicht laufen; auf Python umgestellt. Folgeabfrage von App-Eingaben und frischem TV-/Quellenstatus steht aus. Der Code meldet die Quelle bislang nur einmal je App-Aktivierung beziehungsweise expliziter Neuverbindung an; daraus allein keine bestätigte Fehlerursache ableiten.
- **Aktionen/Offen:** Keine Dienständerung, Quellenübernahme, Installation, OS-/Netzwerk-/SSH-Änderung oder Veröffentlichung. Folgeabfrage, einmalige Wiederholung und engerer reiner Log-/Dateideskriptor-Leseaufruf durch Zeitüberschreitung der automatischen Freigabeprüfung blockiert. Einmalige CEC-Neuanmeldung mit frischer TV-On-Prüfung und erneuter Gerätezuordnung vorbereitet, konkrete Zustimmung beim Nutzer angefragt. [Fehlerklärung](docs/TEST_PLAN.md#43-cec-tastenausfall-nach-tv-standby) vor weiteren Spultests; echte Tasten nach Wiederherstellung und Standby-Rückkehr separat abnehmen. Kein periodisches Zurückholen der TV-Quelle. Dokumentation mit 12 Markdown-Dateien/286 lokalen Verweisen sowie Versionskonsistenz und Git-Diff geprüft.

<!-- jellybox-change:playback-seeking-chapters version=0.1.21 -->
## 2026-12-22T10:39:43+01:00 · Version 0.1.21 · Schnelles Spulen und Jellyfin-Kapitel

- **Änderung:** Schnelles Spulen mit beschleunigter Zielvorschau, Verwerfen/Übernehmen und Jellyfin-Kapitelaktionen. Pausezustand beim Stream-Neuaufbau erhalten. Nutzerkorrektur: Die Fernsteuerung funktionierte erst nach Umbau und Einspielen von 0.1.20 von allein; zuvor nicht. Frühere Zuordnungen zu 0.1.16/0.1.17 sind damit berichtigt.
- **Quellstand:** Basis 02f53f1 plus Arbeitsbaum auf dev
- **Prüfungen:** Versionskonsistenz bestanden; 14 Python-Versionsprüfungen ausgeführt (12 bestanden, zwei plattformbedingt übersprungen). 12 geänderte/neue Markdown-Dateien, 281 lokale Links/Anker und Codeblock-Paare geprüft; Git-Diff ohne Formatfehler. Rust-Regressionen für Spulvorschau, Mediengrenzen, Kapitel und Tastenwiederholung sowie Software-Renderfälle ergänzt, noch nicht ausgeführt. Native Rust-Format-/Clippy-/Core-/GUI-/Build- und Wiedergabeprüfung blockiert: SSH-Schlüssel/Netzwerk in Sandbox gesperrt; automatische Freigabeprüfung mit Zeitüberschreitung beendet, konkreter Pi-Zugriff beim Nutzer angefragt.
- **Übertragung/Installation:** Keine Übertragung oder Aktivierung; zuletzt bestätigter aktiver Entwicklungsstand 0.1.20. Lokaler Quellkandidat vorbereitet, vorherige Installation unverändert; kein Commit, Push, Release oder Image.
- **Offene Nachtests:** Freigabe für bestätigten SSH-Zugang, anschließend native Rust-Prüfungen und getrennte reale lokale/HTTP-Wiedergabe mit Rückkehr zum bisherigen Dienst. Softwareansichten und physische Fernbedienungsabnahme einschließlich Spulen/Kapiteln offen. Vollständige CEC-/P2-/A/V-/M5-Abnahmen bleiben getrennt.

<!-- /jellybox-change:playback-seeking-chapters -->

<!-- jellybox-change:server-management-navigation version=0.1.20 -->
## 2026-12-21T23:45:13+01:00 · Version 0.1.20 · Serververwaltung, Startwiederholung und obere Navigation

- **Änderung:** Serververwaltung, Startwiederholung und obere Navigation
- **Quellstand:** Basis d6400d4 plus Arbeitsbaum; Code b02870edf6cd, Binaerhash 435b4c912e9f
- **Prüfungen:** Pi nativ: Formatpruefung, Clippy ohne und mit GUI; 36 Core-/88 regulaere GUI-Tests sowie 48 Softwareansichten bei 1080p/720p bestanden. Optimierter Releasebuild opt-level=1; GUI-Tests release-Cfg mit Projektcrate opt-level=0. Echter KMS-/CEC-Adapter mit injizierten Kernelereignissen: Kategorien, Suche, manuelle Adresse, Speichern, Loeschabbruch, Entfernen ueber App-Neustart, Wiederverbindung und Shutdown-Abbruch bestanden. Originale Sitzung und Anzeigeeinstellungen unveraendert. Aktiver Prozess, Version, Hash, enabled/active, NRestarts=0, vier Bibliotheken und Serverdatei 0600 geprueft
- **Übertragung/Installation:** Aktiviert auf bestaetigtem Entwicklungs-Pi: 0.1.20, Code b02870edf6cd, Binaerhash 435b4c912e9f. Vorgaenger 0.1.17 erhalten und Rueckkehr nach isoliertem KMS-Test nachgewiesen. Zweiter Pi bleibt beim zuletzt bestaetigten Image 0.1.19. Keine OS-/SSH-/Paket-/Ausschaltrechteaenderung, kein OS-Reboot oder Shutdown, keine Veroeffentlichung
- **Offene Nachtests:** Nutzersichtpruefung der Kopfzeile und neuen Serververwaltung, physische USB-/TV-Fernbedienung und echter OS-Neustart mit verzoegertem Netzwerk offen. Bestehende A/V-, CEC-Power- und M5-Abnahmen bleiben getrennt. Kein neues SD-Image aus dieser Bearbeitung

<!-- /jellybox-change:server-management-navigation -->

## 2026-12-22 · Version 0.1.19 · Zweites Image gestartet und Einrichtung bestätigt

Das Vorabrelease [v0.1.19](https://github.com/know-how-schmiede/JellyBox/releases/tag/v0.1.19)
stammt aus Main `d6400d4`; [Main-Lauf 50868610497](https://github.com/know-how-schmiede/JellyBox/actions/runs/50868610497)
erfolgreich. Alle acht Downloads, das vollständig entpackte 6-GiB-Image und 111
Quelldateien unabhängig geprüft; lokales Imager-Manifest mit dem ausgelieferten
Helfer erstellt. Vier erfolgreiche lokale Images erhalten, keine Bereinigung nötig.
Der Nutzer hat das Image auf die zweite Karte geschrieben und bestätigt den Start
von JellyBox sowie SSH als normaler Benutzer. Nach direkter Serveradresse und
lokaler Ausschaltfreigabe sind Serverzugriff und manuelles Ausschalten bestätigt.
Beim erneuten Start erscheint zunächst ein Verbindungsfehler; dieser Befund ist
Teil des beauftragten Folgepakets. Keine vollständige Bild-/Ton-/CEC-/M5-Abnahme.

<!-- jellybox-change:image-first-boot-fix version=0.1.19 -->
## 2026-12-21T18:51:14+01:00 · Version 0.1.19 · Erststart-Bugfix fuer SSH und Imager-Einrichtung

- **Änderung:** Erststart-Bugfix fuer SSH und Imager-Einrichtung
- **Quellstand:** Basis f9aa891; Kandidat 30527d5, PR-Mergequellen ae219f3; Fehler im Image 0.1.18 an Nutzerfotos bestaetigt
- **Prüfungen:** 65 Linux-CI-Pythonfaelle bestanden; PowerShell-Manifest unter Windows und Linux geprueft. Pi nativ Format/Clippy und 36 Core-Tests sowie Version 0.1.19 bestanden. GitHub-Lauf 50865614205: ARM64-Format/Clippy, 36 Core-/80 GUI-Tests, vollstaendiges Image, doppelte Container-Bootpruefung mit SSH-Banner und stabilen Hostschluesseln, ext4/Laufzeit/SHA256SUMS erfolgreich; Bootstrap 50865614200 ebenfalls erfolgreich. Vorversuche und Korrekturen im Pruefplan
- **Übertragung/Installation:** Keine Reparatur, keine SSH- oder Kontenaenderung an vorhandenen Pi-Installationen. Aktiver Pi-Prozess unveraendert 0.1.17. Neues Image fuer erneutes Schreiben durch den Nutzer
- **Offene Nachtests:** Abschliessender PR-/Main-Release-Lauf und unabhaengige Downloadpruefung folgen; echter Pi-Erststart/Neustart mit normalem Imager-Benutzer und Hardwareabnahme bleiben offen

<!-- /jellybox-change:image-first-boot-fix -->

<!-- jellybox-change:github-client-image version=0.1.18 -->
## 2026-12-21T15:04:19+01:00 · Version 0.1.18 · Vollstaendiges SD-Image und GitHub-Release-Build

- **Änderung:** Vollstaendiges SD-Image und GitHub-Release-Build
- **Quellstand:** Basis 327e7ca; regulaerer PR 3 mit Image-Commits 6e683b6 bis e3559ca und Korrekturen im selben offenen Paket
- **Prüfungen:** 62 Linux-Pythonpruefungen und native Pi-Pruefungen bestanden. GitHub-ARM64-Client mehrfach erfolgreich; vollstaendiges Image mit Rootfs/App/Bibliotheken/Plugins geprueft. EXDEV-DNS-Sicherung korrigiert; Eigenpruefsumme aus SHA256SUMS entfernt und externen Regressionstest ergaenzt. Release-API-Draft-Upload samt Digest erfolgreich
- **Übertragung/Installation:** Aktiver Pi weiterhin unveraenderte 0.1.17. Probe-Draft wieder entfernt, keine Probe-Tags. Noch kein Client-Release und keine Speicherkarte beschrieben
- **Offene Nachtests:** Korrigierter GitHub-Gesamtlauf, Main-Merge, Release/Download/Wiederholung und erster Start auf zweitem Pi

<!-- /jellybox-change:github-client-image -->

<!-- jellybox-change:cec-tv-routing version=0.1.17 -->
## 2026-12-21T14:24:06+01:00 · Version 0.1.17 · CEC-Fernbedienung am aktiven TV-Anschluss anbinden

- **Änderung:** CEC-Fernbedienung am aktiven TV-Anschluss anbinden
- **Quellstand:** Basis 575565f plus Arbeitsbaum; Code 985d4b6df6c3, Binärhash 4419f8a5d95b
- **Prüfungen:** Pi nativ: Format/Clippy ohne und mit GUI; 36 Core-/ 80 reguläre GUI-Rusttests bestanden. Neue Prüfungen für gültige eigene Adressen, frische TV-On-Antworten, explizite Neuverbindung und getrennte CEC-/Ausschaltaktion. 36 Softwarebilder bei 1080p/720p einschließlich fokussierter CEC-Einstellung geprüft. 48 Pythonprüfungen, davon drei vorhandene Image-Tests mangels mtools/xz übersprungen. Testprofil Projektcrate opt-level=0; ausgelieferte App regulär release opt-level=1. Echter KMS-Test: automatische Quellenanmeldung beim Start und exakt eine weitere nach Menüaktion; nach zwölf Sekunden keine weitere Quellenmeldung. Sitzung und Anzeigeeinstellungen unverändert. Drei volle lokale Hardwarevideos 450/764/991 Bilder ohne Drops; 81.345 s, Peak-RSS 127776 KiB, maximal 52.582 °C, throttled=0x0.
- **Übertragung/Installation:** Aktiviert auf bestätigtem Entwicklungs-Pi am TV: Version 0.1.17, Code 985d4b6df6c3, Binärhash 4419f8a5d95b. Tatsächliche Prozessdatei, enabled/active, NRestarts=0, Bibliotheksstart, Netzwerkzeile und automatische CEC-Quellenanmeldung nachgewiesen. Vorherigen Stand 0.1.16 unverändert erhalten; private Sitzung identisch und 0600. Vorhandene Ausschaltrechte unverändert geprüft. Kein OS-/Paket-/SSH-/Netzwerkeingriff, Reboot oder Shutdown und keine Veröffentlichung.
- **Offene Nachtests:** Nutzer bestätigt grundlegende Fernsteuerung nach einmaliger Quellenanmeldung bereits am Ausgangsstand 0.1.16; diese Tastenzuordnung bleibt erhalten. Neue App-Anmeldung und Menü-Neuverbindung des 0.1.17-Artefakts maschinell am TV geprüft, keine neue physische Detail-Tastenserie oder OS-Neustartabnahme behauptet. Vollständige CEC01–CEC07/P2-, TV-Wake-/Standby-, Quellenwechsel-/Hotplug- und A/V-Nachtests bleiben getrennt offen; weitere Bedienverbesserungen auf Nutzerwunsch später.

<!-- /jellybox-change:cec-tv-routing -->

## 2026-12-21 · Version 0.1.16 · GUI einschließlich Neustart vom Nutzer bestätigt

Der Nutzer bestätigt die neuen Bibliotheksansichten und Einstellungen als funktionierend, auch nach Neustart. Bezug: Commit `575565f`, aktivierter Code `fc638407c318`, Binärhash `a7625bc55769`. Der anschließende WLAN-Zugriff bestätigt dieselbe aktive Version mit vier Bibliotheken und NRestarts=0 im aktuellen Boot. Damit ist die beauftragte GUI-Sicht-/Funktionsprüfung einschließlich Neustart positiv bestätigt; keine Übertragung auf CEC oder vollständige H4/H5/H7-/A/V-Abnahmen. Neuer Auftrag: TV-Fernbedienung an direkt angeschlossenem HDMI 1 bei aktiviertem CEC anbinden.

<!-- jellybox-change:library-views-settings version=0.1.16 -->
## 2026-12-21T13:25:58+01:00 · Version 0.1.16 · Wählbare Bibliotheksansichten, Seitengrößen und eigene Hilfe

- **Änderung:** Wählbare Bibliotheksansichten, Seitengrößen und eigene Hilfe
- **Quellstand:** Basis 8f1b9f1 plus Arbeitsbaum; Code fc638407c318, Binärhash a7625bc55769
- **Prüfungen:** Pi nativ: Format/Clippy ohne und mit GUI; 36 M0-/ 77 reguläre GUI-Rusttests bestanden. Zusätzlicher Software-Render mit 34 Ansichten bei 1080p/720p, lange/fehlende Titelbilder, 2/4/10 Spalten und 200 synthetische Titel geprüft. 48 Pythonprüfungen, davon drei vorhandene Image-Tests mangels mtools/xz übersprungen. Testprofil Projektcrate opt-level=0; ausgelieferte App regulär release opt-level=1. Echter KMS-Menüpfad: alle Ansichten, Seitengrößen 25/50/100/200, Hilfe/Verwerfen, Seitenwechsel, Detailrückkehr und gespeicherte Auswahl nach App-Neustart bestanden. Vorhandener Server: erste Bibliothek 2596 Titel, echte Bilder geladen. Bildcache maximal 33 Bilder / 10141836 Bytes, Menü-Peak-RSS 92136 KiB. Drei volle lokale Hardwarevideos 450/764/991 Bilder ohne Drops; 81.411 s, Peak-RSS 128192 KiB, throttled=0x0.
- **Übertragung/Installation:** Aktiviert auf bestätigtem Entwicklungs-Pi: Version 0.1.16, Code fc638407c318, Binärhash a7625bc55769. Tatsächliche Prozessdatei, enabled/active, NRestarts=0, Bibliotheksstart und Netzwerkzeile geprüft. Vorherigen Stand 0.1.15 unverändert erhalten; private Sitzung identisch und 0600. Vorhandene Ausschaltrechte unverändert geprüft. Keine OS-/Paket-/SSH-/Netzwerkänderung, kein Reboot oder Shutdown, keine Veröffentlichung.
- **Offene Nachtests:** Nutzersichtprüfung der neuen Ansichten auf Monitor/TV offen. Künstliche Eingabe und Softwarebilder ersetzen keine physische USB-/TV-/CEC-Abnahme; CEC zurückgestellt. Keine neue hörbare Ton- oder OS-Neustartabnahme; bestehende H4/H5/H7-/A/V-Nachtests bleiben offen. Nutzer bestätigt die zuvor auffälligen Videos für 0.1.15 als nun richtig dargestellt.

<!-- /jellybox-change:library-views-settings -->

## 2026-12-21 · Version 0.1.15 · Nutzerrückmeldung zum Videoformat

Der Nutzer berichtet, dass die bei früheren Tests auffälligen Videos nun richtig dargestellt erscheinen. Bezug: installierter Stand, Code `4332e169b34c`, Binärhash `345cb5e7d3f9`, Basiscommit `8f1b9f1`. Damit liegt eine positive Sichtprüfung dieser Videos vor; keine vollständige Format-, A/V-, TV- oder CEC-Abnahme. Kein neuer Build oder Gerätewechsel für diese Rückmeldung.

<!-- jellybox-change:video-pixel-aspect version=0.1.15 -->
## 2026-12-21T12:04:31+01:00 · Version 0.1.15 · Seitenverhältnis anamorpher Videos nach Hardwaredecodierung erhalten

- **Änderung:** Seitenverhältnis anamorpher Videos nach Hardwaredecodierung erhalten
- **Quellstand:** Basis 1d5fe1a plus Arbeitsbaum; Code 4332e169b34c, Binaerhash 345cb5e7d3f9
- **Prüfungen:** Pi nativ: Format/Clippy ohne und mit GUI; 36 M0-/ 68 regulaere GUI-Rusttests, zusaetzlicher 1080p-/720p-Layouttest und optimierter Releasebuild bestanden. Vier Metadaten-Regressionspruefungen einschliesslich geteilter Pixelmemory und erhaltener Crop-Angaben. Fuenf vollstaendige synthetische Hardwareclips mit richtigen DRM-Quell-/Zielrechtecken und je 100 Bildern ohne Drops. Bestehende HTTP-MP4-/HTTP-TS-Pruefung mit Pause und Wiederaufnahme bestanden; Serverpositionen unveraendert. Drei bestehende lokale Videos 450/764/991 Bilder ohne Drops, 80.627 s, Peak-RSS 81812 KiB, throttled=0x0. Python-Pruefungen bestanden; drei Image-Tests mangels mtools/xz uebersprungen. Testprofil Projektcrate opt-level=0, ausgelieferter und am KMS gepruefter Releasebuild opt-level=1.
- **Übertragung/Installation:** Aktiviert auf bestaetigtem Entwicklungs-Pi: Version 0.1.15, Code 4332e169b34c, Binaerhash 345cb5e7d3f9. Tatsaechliche Prozessdatei, enabled/active, NRestarts=0, Bibliotheksstart und Netzwerkzeile geprueft. Vorherigen Stand 0.1.14 unveraendert erhalten; private Sitzung identisch und 0600. Vorhandene Ausschaltrechte unveraendert geprueft. Keine OS-/Paket-/SSH-/Netzwerkaenderung, kein Reboot oder Shutdown, keine Veroeffentlichung.
- **Offene Nachtests:** Sichtpruefung der betroffenen Nutzervideos offen. Fehlerhafte Quelldaten, reine Rotationsmetadaten und TV-Zoom nicht durch diesen Fix abgedeckt. CEC bleibt zurueckgestellt; bestehende H4/H5/H7-, A-V-, GUI-Gesamt- und Neustartabnahmen unveraendert offen. Vorversuche und Build-Metadatenbereitstellung im Pruefplan Abschnitt 37 dokumentiert.

<!-- /jellybox-change:video-pixel-aspect -->

<!-- jellybox-change:gui-navigation-help version=0.1.14 -->
## 2026-12-21T11:32:25+01:00 · Version 0.1.14 · Einheitliche Bedien-, Lade- und Fehlerhinweise

- **Änderung:** Einheitliche Bedien-, Lade- und Fehlerhinweise
- **Quellstand:** Basis 0b423e6 plus Arbeitsbaum; Code db5afb94de93, Binaerhash ad740905f2f9
- **Prüfungen:** Pi nativ: Format/Clippy ohne und mit GUI, 36 M0-/ 64 regulaere GUI-Rusttests, zusaetzlicher 1080p-/720p-Layouttest und optimierter Releasebuild bestanden. GUI-Tests im Release-Cfg mit Projektcrate opt-level=0; ausgelieferte App mit unveraenderter Releaseoptimierung opt-level=1. Python-Pruefungen bestanden; drei bestehende Image-Tests mangels mtools/xz uebersprungen. Software-Renderbilder und echter KMS-Menuepfad mit kuenstlichen evdev-Ereignissen bestanden. Profilzuordnung der nicht aktivierten Zwischenkandidaten 0.1.10–0.1.13 und des ersten 0.1.14-Artefakts bei finaler Hashkontrolle berichtigt; urspruengliche Metadaten nennen dort faelschlich opt-level=1, tatsaechlich opt-level=0. Ergaenzende PROFILE_CORRECTION.json erhalten die Originale. Details im Pruefplan Abschnitt 36. Drei volle lokale Hardwarevideos 450/764/991 Bilder ohne Drops, 80.361 s/Exit 0; Peak-RSS 82012 KiB, maximal 54.530 Grad C, throttled=0x0. Neun bekannte V4L2-Warnungen; Monitor-Bildtest ohne hoerbare Tonabnahme.
- **Übertragung/Installation:** Aktiviert: /home/rene/jellybox/releases/0.1.14-gui-db5afb94de93-release, Code db5afb94de93, Binaerhash ad740905f2f9. Tatsaechliche Prozessdatei und Hash, enabled/active, NRestarts=0, direkter Bibliotheksstart und Netzwerkzeile nachgewiesen. Vorherigen Stand 0.1.9 unveraendert erhalten; private Sitzung identisch und 0600. Vorhandene Power-off-Rechte fuer den Dienst bestaetigt, Ignore-inhibit bleibt gesperrt. Keine OS-/Paket-/SSH-/Berechtigungsaenderung, kein Shutdown, Push, Tag oder Release.
- **Offene Nachtests:** Nutzersichtpruefung aller fuenf GUI-Punkte offen. Kein neuer OS-Reboot- oder hoerbarer Tonnachweis. Software-Render und kuenstliche Eingabe ersetzen keine vollstaendige physische USB-/TV-/CEC-Abnahme; CEC ausdruecklich zurueckgestellt. Bestehende M3-/A-V-/H5-Nachtests unveraendert offen.

<!-- /jellybox-change:gui-navigation-help -->

<!-- jellybox-change:gui-title-details version=0.1.13 -->
## 2026-12-21T11:17:14+01:00 · Version 0.1.13 · Strukturierte Detailansicht mit hervorgehobener Wiedergabe

- **Änderung:** Strukturierte Detailansicht mit hervorgehobener Wiedergabe
- **Quellstand:** Basis 95a6eb0 plus Arbeitsbaum; Code 6c1381a9c5e1, Binaerhash c79f5092b514
- **Prüfungen:** Pi nativ: alle Rust-Quellen formatgeprueft, Clippy und Tests ohne/mit GUI bestanden (36 M0-/ 63 regulaere GUI-Rusttests), zusaetzlicher 1080p-/720p-Layouttest und optimierter Releasebuild. GUI-Tests im Release-Cfg mit Projektcrate opt-level=0; ausgelieferter Kandidat mit unveraenderter Releaseoptimierung opt-level=1. Python-Pruefungen bestanden, drei bestehende Image-Tests mangels mtools/xz uebersprungen. Software-Renderbilder geprueft. Echter KMS-Menuepfad mit kuenstlichen evdev-Ereignissen und privater vorhandener Sitzung bestanden; vorherigen Dienst danach wiederhergestellt
- **Übertragung/Installation:** Kandidat 0.1.13 getrennt vorbereitet, Code 6c1381a9c5e1, Binaerhash c79f5092b514. Nicht aktiviert; aktiver Pi-Stand bleibt 0.1.9 bis zum Abschluss der fuenf Punkte. Kein OS-/Paket-/SSH-/Berechtigungseingriff, keine Veroeffentlichung
- **Offene Nachtests:** Nutzersichtpruefung des Gesamtstands nach 0.1.14 offen. Software-Render und kuenstliche Eingabe sind keine vollstaendige physische USB-/TV-/CEC-Abnahme. CEC ausdruecklich zurueckgestellt; bestehende M3-/A-V-/H5-Nachtests bleiben offen

<!-- /jellybox-change:gui-title-details -->

<!-- jellybox-change:gui-library-list version=0.1.12 -->
## 2026-12-21T11:10:35+01:00 · Version 0.1.12 · Übersichtlichere Titelliste

- **Änderung:** Übersichtlichere Titelliste
- **Quellstand:** Basis 5bebf39 plus Arbeitsbaum; Code f6d4d2190439, Binaerhash 432939975080
- **Prüfungen:** Pi nativ: alle Rust-Quellen formatgeprueft, Clippy und Tests ohne/mit GUI bestanden (36 M0-/ 62 regulaere GUI-Rusttests), zusaetzlicher 1080p-/720p-Layouttest und optimierter Releasebuild. GUI-Tests im Release-Cfg mit Projektcrate opt-level=0; ausgelieferter Kandidat mit unveraenderter Releaseoptimierung opt-level=1. Python-Pruefungen bestanden, drei bestehende Image-Tests mangels mtools/xz uebersprungen. Software-Renderbilder geprueft. Echter KMS-Menuepfad mit kuenstlichen evdev-Ereignissen und privater vorhandener Sitzung bestanden; vorherigen Dienst danach wiederhergestellt
- **Übertragung/Installation:** Kandidat 0.1.12 getrennt vorbereitet, Code f6d4d2190439, Binaerhash 432939975080. Nicht aktiviert; aktiver Pi-Stand bleibt 0.1.9 bis zum Abschluss der fuenf Punkte. Kein OS-/Paket-/SSH-/Berechtigungseingriff, keine Veroeffentlichung
- **Offene Nachtests:** Nutzersichtpruefung des Gesamtstands nach 0.1.14 offen. Software-Render und kuenstliche Eingabe sind keine vollstaendige physische USB-/TV-/CEC-Abnahme. CEC ausdruecklich zurueckgestellt; bestehende M3-/A-V-/H5-Nachtests bleiben offen

<!-- /jellybox-change:gui-library-list -->

<!-- jellybox-change:gui-header-navigation version=0.1.11 -->
## 2026-12-21T10:58:08+01:00 · Version 0.1.11 · Einheitliche Kopfzeile und Navigationspfad

- **Änderung:** Einheitliche Kopfzeile und Navigationspfad
- **Quellstand:** Basis 7821e44 plus Arbeitsbaum; Code 80da2de81e9e, Binaerhash 85d0e96ce9b5
- **Prüfungen:** Pi nativ: alle Rust-Quellen formatgeprueft, Clippy und Tests ohne/mit GUI bestanden (36 M0-/ 61 regulaere GUI-Rusttests), zusaetzlicher 1080p-/720p-Layouttest und optimierter Releasebuild. GUI-Tests im Release-Cfg mit Projektcrate opt-level=0; ausgelieferter Kandidat mit unveraenderter Releaseoptimierung opt-level=1. Python-Pruefungen bestanden, drei bestehende Image-Tests mangels mtools/xz uebersprungen. Software-Renderbilder geprueft. Echter KMS-Menuepfad mit kuenstlichen evdev-Ereignissen und privater vorhandener Sitzung bestanden; vorherigen Dienst danach wiederhergestellt
- **Übertragung/Installation:** Kandidat 0.1.11 getrennt vorbereitet, Code 80da2de81e9e, Binaerhash 85d0e96ce9b5. Nicht aktiviert; aktiver Pi-Stand bleibt 0.1.9 bis zum Abschluss der fuenf Punkte. Kein OS-/Paket-/SSH-/Berechtigungseingriff, keine Veroeffentlichung
- **Offene Nachtests:** Nutzersichtpruefung des Gesamtstands nach 0.1.14 offen. Software-Render und kuenstliche Eingabe sind keine vollstaendige physische USB-/TV-/CEC-Abnahme. CEC ausdruecklich zurueckgestellt; bestehende M3-/A-V-/H5-Nachtests bleiben offen

<!-- /jellybox-change:gui-header-navigation -->

## 2026-12-21T10:56:25+01:00 · Prüfstand 0.1.10 · Vereinbarter lokaler Wechsel auf dev ausgeführt

- **Git-Ablauf:** Erster GUI-Punkt separat als `2418587` committet; mit origin abgeglichen. Branch `feature/raspi-image` in `dev` umbenannt, Main-Stand an origin/main angeglichen und per regulärem Merge mit erhaltener Historie integriert. Merge `7821e44`, anschließend Rückkehr auf `dev` und Fast-forward an den integrierten Stand. Geerbte alte Upstream-Zuordnung entfernt.
- **Grenzen:** Kein Reset, Force-Push, Löschen fremder Änderungen, Remote-Push, Tag oder Release. Auf `dev` folgen die vier weiteren separat beauftragten GUI-Commits. Aktive Pi-Installation weiterhin unverändert 0.1.9; Kandidat 0.1.10 separat geprüft.

<!-- jellybox-change:gui-library-start version=0.1.10 -->
## 2026-12-21T10:47:10+01:00 · Version 0.1.10 · Direkt nach der Anmeldung in die Bibliotheken

- **Änderung:** Direkt nach der Anmeldung in die Bibliotheken
- **Quellstand:** Basis 6d1726e plus Arbeitsbaum; Code 05723ee34113, Binaerhash 21080c80caac
- **Prüfungen:** Pi nativ: alle Rust-Quellen formatgeprueft, Clippy und Tests ohne/mit GUI bestanden (36 M0-/ 60 regulaere GUI-Rusttests), zusaetzlicher 1080p-/720p-Layouttest und optimierter Releasebuild. GUI-Tests im Release-Cfg mit Projektcrate opt-level=0; ausgelieferter Kandidat mit unveraenderter Releaseoptimierung opt-level=1. Python-Pruefungen bestanden, drei bestehende Image-Tests mangels mtools/xz uebersprungen. Software-Renderbilder geprueft. Echter KMS-Menuepfad mit kuenstlichen evdev-Ereignissen und privater vorhandener Sitzung bestanden; vorherigen Dienst danach wiederhergestellt
- **Übertragung/Installation:** Kandidat 0.1.10 getrennt vorbereitet, Code 05723ee34113, Binaerhash 21080c80caac. Nicht aktiviert; aktiver Pi-Stand bleibt 0.1.9 bis zum Abschluss der fuenf Punkte. Kein OS-/Paket-/SSH-/Berechtigungseingriff, keine Veroeffentlichung
- **Offene Nachtests:** Nutzersichtpruefung des Gesamtstands nach 0.1.14 offen. Software-Render und kuenstliche Eingabe sind keine vollstaendige physische USB-/TV-/CEC-Abnahme. CEC ausdruecklich zurueckgestellt; bestehende M3-/A-V-/H5-Nachtests bleiben offen

<!-- /jellybox-change:gui-library-start -->

## 2026-12-21T10:32:46+01:00 · Prüfstand 0.1.9 · Nutzer bestätigt Ausschalten und IP-Anzeige

- **Nutzerabnahme:** Ausschalten funktioniert, Systemberechtigung eingetragen, IP-Adressen-Anzeige funktioniert. Bestätigung dem zuvor aktivierten Kandidaten mit Code `4314c896545e` und Binärhash `8ccf728a8690` zugeordnet; kein neuer App-Code oder Build.
- **Nachprüfung:** SSH über bestätigten WLAN-Zugang mit strenger Hostprüfung erfolgreich. Neue Bootkennung gegenüber dem Installationslauf, tatsächliche PID-Binärdatei und Hash weiterhin 0.1.9; enabled/active, NRestarts=0, UI bereit und Netzwerkzeile aktualisiert. Beide benötigten Power-off-Rechte am GUI-Prozess autorisiert, Ignore-inhibit nicht autorisiert. Keine erneute Abschaltung oder Dienste-/Systemänderung durch Codex.
- **Jellyfin / Grenzen:** Erster Serverauftrag nach Boot fehlgeschlagen, später wieder vier Bibliotheken verbunden. Private Sitzung vorhanden und 0600; Hash weicht vom Installationsvergleich ab. Ursache und mögliche Nutzerinteraktion nicht ermittelt, keine identische Sitzung oder vollständige H5-Abnahme behauptet. Nutzerbestätigung und maschineller neuer Boot ersetzen keinen externen P4-/Relaisnachweis.
- **Fortsetzung:** Menüfunktion und sichtbare IP-Zeile abgenommen. Spezifischer LAN-Wechsel, vollständige TV-/Fokusprüfung, CEC-Live-Diagnose und übrige M1-/M3-Nachweise offen. [Prüfplan](docs/TEST_PLAN.md#35-menü-ausschalten-und-netzwerkadressen). Fortsetzung derselben Geräteprüfung ohne neue Projektversion, Installation oder Veröffentlichung.

<!-- jellybox-change:menu-poweroff-network-status version=0.1.9 -->
## 2026-12-21T09:44:14+01:00 · Version 0.1.9 · Manuelles Ausschalten im Menü und aktuelle LAN-/WLAN-Adressen neben der Version

- **Änderung:** Manuelles Ausschalten im Menü und aktuelle LAN-/WLAN-Adressen neben der Version
- **Quellstand:** Basis 28d3b56 plus Arbeitsbaum; Code 4314c896545e, Binaerhash 8ccf728a8690; Nachweise im Pruefplan Abschnitt 35
- **Prüfungen:** Pi nativ: Format/Clippy ohne und mit GUI, 36 M0-/58 regulaere GUI-Rusttests, zusaetzlicher Layouttest und Releasebuild bestanden. 48 Python-Tests: 45 bestanden, drei Image-Pruefungen mangels mtools/xz uebersprungen. Sechs 1080p-/720p-Menueansichten nach Korrektur von Archivzeitstempeln, UI-Buildabhaengigkeiten und Fenstermassen geprueft. Polkit-Regel lokal mit synthetischen Subjekten getestet. Realer KMS-Menuepfad mit kuenstlichen evdev-Ereignissen: Default-Abbrechen/Zurueck, einmalige Bestaetigung, sichere Rechteverweigerung und danach Video mit 74 Bildern ohne Drops. Drei volle Videos 450/764/991 Bilder ohne Drops, 80,421 s/Exit 0, Peak-RSS 81616 KiB, 58,913 Grad C, Throttling 0x0; neun bekannte V4L2-Warnungen. Nutzerabnahme fuer manuelles Ausschalten und sichtbare IP-Anzeige erhalten; erneuter Boot mit App-Autostart geprueft
- **Übertragung/Installation:** 0.1.9 um 10:16 Europe/Berlin im bestehenden Benutzerdienst aktiviert; richtige PID-Binaerdatei und Hash, enabled/active, NRestarts=0, erhaltene private Sitzung 0600 und vier Bibliotheken verifiziert. WLAN-Zugriff und Statusaktualisierung bestaetigt. 0.1.8 erhalten. Kein OS-Neustart, keine Paket-/SSH-/Netzwerkaenderung, Commit/Push oder Release. Anschliessend Nutzer bestaetigt eingetragene Systemberechtigung, funktionierendes Ausschalten und IP-Anzeige. Neuer Boot mit aktiver identischer App und benoetigten Ausschaltrechten nachgewiesen; Ignore-inhibit bleibt nicht autorisiert
- **Offene Nachtests:** Spezifischer physischer LAN-Wechsel und vollstaendiger TV-/Fokus-/720p-Ablauf offen. Nach neuem Boot zunaechst Jellyfin-Anfrage fehlgeschlagen, spaeter vier Bibliotheken verbunden; private Sitzung 0600, Hash gegenueber Installationsvergleich geaendert. Ursache und eventuelle Nutzerinteraktion offen, keine identische Sitzung oder H5-Abnahme behauptet. CEC-Live-Diagnose am TV, detaillierte A/V-, M3-Wiederanlauf- und uebrige Meilensteinabnahmen separat offen. Kein externer Halt-/Relais-/P4-Nachweis

<!-- /jellybox-change:menu-poweroff-network-status -->

## 2026-12-21T09:34:22+01:00 · Prüfstand 0.1.8 · SSH ausschließlich über WLAN nachgewiesen

- **Durchführung:** Nutzer bestätigt physisch abgezogenes LAN-Kabel am laufenden Pi am Monitor. Anschließendes SSH zur bekannten WLAN-Adresse mit strenger Hostprüfung erfolgreich; eth0 ohne IPv4-Adresse/Route, Rückweg zur Windows-Gegenstelle über wlan0, einzige Standardroute ebenfalls wlan0. NetworkManager verbunden; JellyBox-Benutzerdienst weiterhin active, NRestarts=0.
- **Zuordnung:** HEAD `28d3b56` mit laufender Prüfprotokoll-Ergänzung, installierter Prüfstand 0.1.8. DEV01/Fernzugriff ohne LAN am Monitor nachgewiesen; aktuelles bevorzugtes SSH-Ziel und tatsächliche Verkabelung nur lokal gespeichert. Keine Erklärung für den früheren WLAN-Timeout am TV allein daraus abgeleitet. [Prüfung](docs/TEST_PLAN.md#wlan-streaming-und-zugriff-ohne-lan).
- **Fortsetzung / Änderungen:** Nutzer um erneuten direkten TV-Anschluss an HDMI3 ohne LAN für CEC-Live-Diagnose gebeten. Keine Netzwerkkonfiguration, App-Änderung, Installation oder Dienstunterbrechung; keine neue Projektversion. H2/CEC03 und frühere Streaming-Aussetzer offen.

## 2026-12-21T09:33:19+01:00 · Prüfstand 0.1.8 · 45 Minuten WLAN-Streaming und gezielte WLAN-Adressprüfung

- **Nutzerbeobachtung:** Am TV etwa 45 Minuten ohne LAN-Kabel über WLAN gestreamt; anfangs kurze Aussetzer, später ohne Probleme. Ping zur LAN-Adresse erst nach Wiederanschluss des LAN-Kabels erfolgreich. WLAN-Zugriff von Windows ohne LAN dadurch noch nicht beurteilt.
- **Prüfung / Stand:** HEAD `28d3b56` mit laufenden Testprotokoll-Ergänzungen, installierter Prüfstand weiterhin 0.1.8. SSH gezielt zur gespeicherten WLAN-Adresse mit strenger Hostprüfung erfolgreich; Rückweg zur tatsächlichen Windows-Gegenstelle laut Route dennoch über angeschlossenes eth0. WLAN laut NetworkManager verbunden, Dienst active, NRestarts=0. [Nachweise](docs/TEST_PLAN.md#wlan-streaming-und-zugriff-ohne-lan).
- **Offen / nächster Schritt:** Nutzer um Abziehen nur des LAN-Kabels am eingeschalteten Monitor-Pi gebeten; danach WLAN-SSH und Rückweg erneut prüfen. H4-Teilbeobachtung erfasst, kein vollständiger H4/H7-Nachweis oder Nachweis zur Aussetzerursache. CEC-Live-Diagnose weiterhin am TV erforderlich; frühere Timeouts auf beiden Adressen nicht allein durch den Ping zur LAN-Adresse erklärt.
- **Änderungen:** Nur lesende Netzwerk-/Dienstprüfung, keine Netzwerkkonfiguration, App-Änderung, Installation oder Dienstunterbrechung. Fortsetzung derselben Geräteprüfung ohne neue Projektversion.

## 2026-12-21T09:28:30+01:00 · Prüfstand 0.1.8 · Pi wieder am Monitor und LAN erreichbar

- **Rückmeldung:** Nutzer hat den Pi wieder an Monitor und LAN angeschlossen. Vorheriger direkter TV-Anschluss war HDMI3; TV-Information meldet laut Nutzer die Aktivierung der als CEC verstandenen Funktion seit gestern.
- **Stand / Prüfungen:** HEAD `28d3b56` mit laufender Prüfprotokoll-Ergänzung. SSH über bestätigten LAN-Zugang erfolgreich; laufende PID-Binärdatei, Versionsabfrage 0.1.8 und Buildnachweis entsprechen dem bekannten M3-Kandidaten. Benutzerdienst active, NRestarts=0. CEC als JellyBox-Wiedergabegerät mit RC-Passthrough eingerichtet, USB-/CEC-Eingabegeräte offen. Netzwerk-/MAC-Daten lokal erfasst. [Details](docs/TEST_PLAN.md#wieder-erreichbarer-pi-am-monitor).
- **Grenzen / offen:** Journal enthält nur aktuellen Monitor-Boot, keine Protokolle des TV-Versuchs und keine aktuelle CEC-Tastenaktion. Ursache deshalb weiter offen; TV-Eingang HDMI3 bestätigt, Modell/Firmware offen. Netzwerkverbindung für erneute Live-Diagnose am TV angefragt. H2/CEC03, detaillierte A/V- und übrige Abnahmen weiter offen.
- **Übertragung / Installation:** Nur lesende Diagnose. Transport-CR am Ende des ersten Aufrufs vor ergänzender erfolgreicher Abfrage korrigiert; kein App-Code, Build, Dienststopp, Installation oder Systemeingriff. Fortsetzung derselben Geräteprüfung ohne neue Projektversion.

## 2026-12-21T07:51:36+01:00 · Prüfstand 0.1.8 · TV-Bild und Ton bestätigt, Fernbedienung ohne Funktion

- **Rückmeldung:** Nutzer bestätigt Videowiedergabe mit Ton am TV; TV-Fernbedienung bedient JellyBox nicht, CEC-Funktion laut Nutzer am TV aktiviert. Pi direkt per HDMI am TV. H2/CEC03 werden wieder aufgenommen.
- **Quellstand / Version:** HEAD `28d3b56`, Arbeitsbaum zu Beginn sauber. Fortsetzung der Geräteprüfung des zuletzt installierten Stands 0.1.8; kein neuer App-Code oder Build, keine Versionsfortschreibung. Laufenden Stand wegen fehlender SSH-Verbindung nicht erneut verifiziert.
- **Diagnose:** Bestehenden Kernel-RC-/evdev-Pfad gelesen. SSH-Diagnose über beide lokal gespeicherten LAN-/WLAN-Adressen mit strenger Hostprüfung versucht; jeweils Timeout vor Ausführung eines Pi-Befehls. Keine aktuellen CEC-Adressen, Empfangsereignisse oder Dienstlogs verfügbar; Ursache nicht eingegrenzt. [Prüfbefund](docs/TEST_PLAN.md#34-tv-rückmeldung-und-blockierte-cec-diagnose).
- **Installation / offen:** Keine Übertragung, Installation, Dienständerung oder TV-Steuerkommandos. Aktuelle Pi-Adresse angefragt. Danach tatsächlichen Dienst-/Versionsstand, CEC-Anmeldung und Tasteneingang prüfen; H2/CEC03 nicht bestanden. TV-Modell/Firmware, HDMI-Port, detaillierte A/V-Synchronität, Wiederanlaufbefund aus Prüfplan Abschnitt 33 und vollständige M1-/M3-Abnahmen bleiben offen.

<!-- jellybox-change:jellyfin-media-streaming version=0.1.8 -->
## 2026-12-20T23:45:44+01:00 · Version 0.1.8 · Echte Jellyfin-Bibliotheken und Medienwiedergabe

- **Änderung:** Echte Jellyfin-Bibliotheken und Medienwiedergabe
- **Quellstand:** Basis e16b441 plus Arbeitsbaum; eingefrorener Code 5045b1066d68, Binaerhash e860451bfe6a; vollstaendige Nachweise im Pruefplan Abschnitt 33
- **Prüfungen:** Pi nativ: Format/Clippy ohne und mit GUI, 54 regulaere GUI-/34 M0-Rusttests, 26 Python-Tests und Releasebuild bestanden. Live-Test separat zweimal: direktes MP4 und HEVC ueber HTTP-TS/H.264 mit v4l2h264dec, je 160 Bilder plus 80 Bilder nach Neustart bei 30 s, keine Sink-Drops; je Pause/Fortsetzen. Erstbild 201/1527 ms, TS ein Pufferereignis, Wiederaufnahmeposition 32/34 s; Serverposition dabei unveraendert. Soup-Enum sowie HEAD/GET-Startkonflikt vor Aktivierung korrigiert und erneut geprueft. Eingefrorene Quellen mit Prueffassung verglichen. Drei volle lokale Videos: 450/764/991 Bilder ohne Sink-Drops, 80,442 s/Exit 0, Peak-RSS 81332 KiB, maximal 58,426 Grad C, Throttling 0x0, neun bekannte V4L2-Warnungen. Aktivierte App meldet echte DirectPlay-Wiedergabe und laufende Position ueber Sessions-API; sichtbarer Nutzertest laeuft noch
- **Übertragung/Installation:** 0.1.8 getrennt unter Codekennung gebaut und mit geschuetztem Installer im bestehenden Benutzerdienst aktiviert; enabled/active, Linger=yes, richtige PID-Binaerdatei und 0 automatische Neustarts geprueft. Kontrollierter Dienstneustart erhaelt dieselbe private Sitzung 0600 und vier Bibliotheken ohne neuen Code. 0.1.7 unveraendert erhalten. Keine OS-/Paket-/SSH-/Serverkonfigurationsaenderung, kein OS-Neustart, Commit/Merge/Push oder Release
- **Offene Nachtests:** Nutzerabnahme am Monitor noch ausstehend. Ein echter Wiederanlauf nach Stopp im pausierten Zustand meldete 0 Bilder; weiterer Start erfolgreich. Hardware-/KMS-Zustandswechsel vor Abnahme klaeren. H4 am TV-Standort/Dashboard, H5 mit tatsaechlichem Box-Neustart, dauerhafte Offline-Positionssicherung/Konfliktaufloesung und H7 je Profil/Netzwerk offen. Server-Wiederaufnahme beginnt hier erst nach 5 Prozent der Laufzeit; kurzer Test belegt nur lokale Fortsetzung innerhalb derselben Sitzung. Ton/A-V, CEC und Langzeit-/vollstaendige TV-Oberflaechenpruefung separat offen

<!-- /jellybox-change:jellyfin-media-streaming -->

<!-- jellybox-change:wlan-jellyfin-connection version=0.1.7 -->
## 2026-12-20T22:34:55+01:00 · Version 0.1.7 · WLAN-Vorbereitung und Jellyfin-Serverzugang vor CEC-Abnahme

- **Änderung:** WLAN-Vorbereitung und Jellyfin-Serverzugang vor CEC-Abnahme
- **Quellstand:** Basis 8327c17 plus vorhandener CEC-Arbeitsbaum; eingefrorener Code 72f02b9f2278, Binärhash edf5d3650a16; vollständige Nachweise im Prüfplan Abschnitt 32
- **Prüfungen:** Nutzer priorisiert WLAN/Jellyfin, CEC verschoben. Land DE/WLAN-Profil lokal mit NetworkManager eingerichtet; frühen Scanbefund im Helfer korrigiert. Erste SSH-only-Prüfung ohne LAN lief in Timeout, separat dokumentiert; zweiter begrenzter Lauf bei eth0 DOWN: je 9/9 erfolgreiche Gateway-/Windows-Pings und an wlan0 gebundene Jellyfin-Abrufe. Standard-Discovery/öffentliche Serverkennung, Jellyfin 10.11.8 und Quick Connect bestätigt. Pi nativ: Format/Clippy ohne und mit GUI, 34 M0-/48 GUI-Rusttests, 26 Python-Tests und Releasebuild bestanden. 40 API-Tests zuvor separat erfolgreich; Clippy-Ereignisgröße vor Aktivierung korrigiert. Drei volle lokale Videos: 450/764/991 Bilder ohne Sink-Drops, je Pause/Fortsetzen und Rückkehr; 80,565 s/Exit 0, Peak-RSS 81516 KiB, maximal 59,887 °C, Throttling 0x0, neun bekannte V4L2-Warnungen, keine ERROR-Meldung. Nutzer bestätigt echte Anmeldung und vier Bibliotheken. Privater Sitzungsspeicher und dieselbe Sitzung nach kontrolliertem Dienstneustart ohne neuen Code nachgewiesen. 18 Markdown-Dateien, 318 lokale Links/Anker, 7 Diagramme sowie Beispiele und Git-Diff geprüft
- **Übertragung/Installation:** 0.1.7 getrennt gebaut und mit Jellyfin-Modus, bestätigter Serveradresse, drei lokalen Rückfalldateien und privatem Sitzungspfad im bestehenden Benutzerdienst aktiviert; enabled/active, Linger=yes, richtige PID-Binärdatei, Grafikbereitschaft und 0 automatische Dienstneustarts geprüft. Sitzung nur auf dem Pi mit Besitzerrechten; keine Geheimnisse in Git/Windows kopiert. Vorgängerversion 0.1.6 und Medien unverändert erhalten. WLAN-Einrichtung vom Nutzer mit lokalem sudo ausgeführt, keine OS-Neuinstallation, SSH-Serveränderung, Pi-Neustart, Commit/Merge/Push oder Veröffentlichung
- **Offene Nachtests:** Echte Servermedien-Wiedergabe und Fortschrittsabgleich folgen in M3. Vollständige M2-Einrichtungs-/Fehlerbedienung am echten Gerät, erneuter SSH-Nachweis ohne LAN nach erstem Timeout, detaillierte A/V-/Layout-/App-Langzeitprüfung weiterhin offen. CEC-Gerätetests ausdrücklich auf später verschoben; M1 damit nicht vollständig abgeschlossen

<!-- /jellybox-change:wlan-jellyfin-connection -->

<!-- jellybox-change:cec-remote-input version=0.1.6 -->
## 2026-12-20T22:14:34+01:00 · Version 0.1.6 · TV-Fernbedienung über Kernel-CEC-Eingabepfad

- **Änderung:** TV-Fernbedienung über Kernel-CEC-Eingabepfad
- **Quellstand:** Basis 8327c17 plus Arbeitsbaum; eingefrorener Code d880fda90cd5, Binärhash 8678ef6cafb2; vollständige Nachweise im Prüfplan Abschnitt 31
- **Prüfungen:** Nutzer bestätigt hörbaren HDMI-Ton mit 0.1.5; detaillierte A/V-Prüfung offen. Pi nativ: Format/Clippy ohne und mit GUI, 34 Kern-/41 GUI-Rusttests, 24 Python-Tests und Releasebuild bestanden. Frühen Borrow-/Clippy-Befund vor Aktivierung korrigiert; GUI nach USB-Hinweiskorrektur erneut geprüft. Kandidat meldet sich aus zuvor unkonfiguriertem CEC-Zustand selbst an und öffnet passendes RC-Eingabegerät. Drei vollständige Monitor-Videos mit Pause/Rückkehr: 450/764/991 Bilder ohne Sink-Drops, 80,322 s/Exit 0, Peak-RSS 74068 KiB, maximal 52,582 °C, Throttling 0x0, neun bekannte V4L2-Warnungen, keine ERROR-Meldung. Nutzer klärt Rückwechsel zum Monitor; deshalb stummer Bildtest-Fallback, keine TV-CEC-Abnahme aus fehlenden Antworten. 17 Markdown-Dateien, 304 lokale Links/Anker, 7 Diagramme sowie Beispiele und Git-Diff geprüft
- **Übertragung/Installation:** Version 0.1.6 getrennt gebaut und mit drei Medien über vorhandenen geschützten Installer als Benutzerdienst aktiviert; enabled/active, Linger=yes, richtige PID-Binärdatei, Grafikbereitschaft, geöffnete USB-/CEC-Geräte und 0 Dienstneustarts geprüft. Vorherigen Dienst nach Hardwaretest wiederhergestellt, Vorgängerversion 0.1.5 samt Medien unverändert erhalten. Keine TV-Power-/Quellenkommandos, kein Neustart, Paket-/SSH-Eingriff, Commit/Merge/Push oder Image-Schreiben
- **Offene Nachtests:** H2/CEC03 mit echter Samsung-Fernbedienung bis zum erneuten TV-Anschluss offen: Pfeile/OK/Zurück je zehnmal, gehaltene Richtung und verfügbare Play/Pause-Taste. Anynet+-Status, TV-Modell/Firmware und TV-Zwischenweg noch klären. Detaillierte A/V-Prüfung, CEC01–CEC07/P2, vollständiges Layout und App-Langzeitlauf weiterhin offen

<!-- /jellybox-change:cec-remote-input -->

<!-- jellybox-change:hdmi-stereo-audio version=0.1.5 -->
## 2026-12-20T21:15:14+01:00 · Version 0.1.5 · AAC-Stereoton über den angeschlossenen HDMI-TV

- **Änderung:** AAC-Stereoton über den angeschlossenen HDMI-TV
- **Quellstand:** Basis 4ffcd73 plus Arbeitsbaum; eingefrorener Code 9b6996d1f747, Binärhash 19dd522cd5e1; vollständige Nachweise im Prüfplan Abschnitt 30
- **Prüfungen:** Nutzer bestätigt mit 0.1.4 Bild, Start/Pause und Escape am TV, aber keinen Ton: bisher ausdrücklich fakesink. Samsung meldet Stereo-LPCM/48 kHz. Pi nativ: Format/Clippy ohne und mit GUI, 32 Kern-/38 GUI-Rusttests, 24 Python-Tests und Releasebuild bestanden. Drei volle A/V-Wiedergaben mit Pause: 450/764/991 Bilder, je 0 Sink-Drops; PCM-Sampleframes 720001/1221632/1585152, HDMI-Gerät RUNNING bei 48 kHz/Stereo. 80,674 s/Exit 0, Peak-RSS 113192 KiB, maximal 51,121 °C, Throttling 0x0. Neun ALSA-Parameterprobe- und neun bekannte V4L2-Startwarnungen, keine GStreamer-ERROR-Meldung. Zusätzlicher Sprung-/Stopp-/EOS-Lauf 22,099 s bestanden. 17 Markdown-Dateien, 296 lokale Links/Anker, 7 Diagramme sowie Beispiele und Git-Diff geprüft
- **Übertragung/Installation:** Version 0.1.5 getrennt gebaut und mit allen drei Videos über den bestätigten aktiven Versionslink als Benutzerdienst aktiviert; enabled/active, Linger=yes, richtige PID-Binärdatei, Grafikbereitschaft und 0 Dienstneustarts geprüft. Vorherigen Dienst nach jedem Hardwaretest wiederhergestellt, Version 0.1.4 und Medien erhalten. Keine Paket-/Lautstärkeänderung, kein erneuter Pi-Neustart, Commit/Merge/Push oder Image-Schreiben
- **Offene Nachtests:** Hörbarer HDMI-Ton und subjektive A/V-Synchronität bis zur Nutzerantwort offen; PCM-Datenfluss ist keine Hörabnahme. CEC, vollständiges TV-Layout, kompletter App-Langzeitlauf, Surround/Passthrough und weitere Codecs nicht abgenommen

<!-- /jellybox-change:hdmi-stereo-audio -->

<!-- jellybox-change:tv-test-three-videos version=0.1.4 -->
## 2026-12-20T20:45:42+01:00 · Version 0.1.4 · Drei getrennt auswählbare lokale TV-Testvideos

- **Änderung:** Drei getrennt auswählbare lokale TV-Testvideos
- **Quellstand:** feature/raspi-image; Basis 6c7c62a plus vorhandener Arbeitsbaum; eingefrorener Code fe4d0686c1c5, Binärhash 65e7a831cc85; private Quellen/Medien außerhalb von Git
- **Prüfungen:** Pi nativ: Format und Clippy ohne/mit GUI, 32 Kern-/36 GUI-Rusttests, 24 Python-Tests und Releasebuild bestanden. Drei verschiedene Dateien vollständig bis EOS: 450/764/991 Bilder, jeweils 0 Drops, Pause/Fortsetzen und Rückkehr; 80,233 s, Peak-RSS 73.908 KiB, maximal 53,556 °C, throttled=0x0. Neun bekannte V4L2-Startwarnungen, keine ERROR-Meldung. Nutzer bestätigt alle drei Inhalte verschieden und korrekt. Originale unverändert; Testkopien/Transfer und eingefrorener Quellstand per Hash geprüft. 17 Markdown-Dateien ohne Lint-Befund, 294 lokale Links/Anker, 7 Diagramme sowie Beispiele und Git-Diff geprüft
- **Übertragung/Installation:** Version 0.1.4 getrennt gebaut und als Benutzerdienst jellybox.service mit drei Mediendateien aktiviert; enabled/active, Linger=yes, richtige aktive Binärdatei, Bereitschaftsmeldung und 0 Dienstneustarts abschließend geprüft. Vorherige Version 0.1.2 unverändert erhalten. Kein erneuter Geräte-Neustart, Commit/Merge/Push oder Image-Schreiben
- **Offene Nachtests:** Hörbarer HDMI-Ton/A-V und CEC am Samsung-TV offen; AAC-Spuren vorbereitet, aktuelle Bildtest-Ausgabe weiterhin ohne Ton. Native HEVC-Main10-/4K-Wiedergabe nicht nachgewiesen. Letzter echter Bootnachweis mit Version 0.1.2; vollständige M1-/Layout-/Langzeitabnahme bleibt offen

<!-- /jellybox-change:tv-test-three-videos -->

<!-- jellybox-change:dev-main-branch-workflow version=0.1.3 -->
## 2026-12-20T20:39:14+01:00 · Version 0.1.3 · Entwicklung auf dev und Übernahme nach main beim nächsten Commit

- **Änderung:** Entwicklung auf dev und Übernahme nach main beim nächsten Commit
- **Quellstand:** feature/raspi-image; HEAD 6c7c62a, main e08820f; vorhandene ungecommitete M1-Änderungen erhalten, Branchzeiger unverändert
- **Prüfungen:** Workflow-YAML und Übergangsfilter feature/raspi-image plus dev, Main-PR/manueller Trigger und Leserechte geprüft. 17 Markdown-Dateien ohne Lint-Befund, 291 lokale Verweise/Anker, 7 Diagramme und TOML-/JSON-Beispiele sowie Git-Diff geprüft. Zentrale Version und Cargo-Ableitungen konsistent. Lokal main als Vorfahr von HEAD bestätigt; kein neuer App-Build
- **Übertragung/Installation:** Vorbereitung abgeschlossen: Commit, Umbenennung in dev, regulärer Merge nach main und Rückkehr nach dev beim nächsten Commit festgehalten. Kein Commit/Merge/Push/Branchwechsel in diesem Paket; installierter Pi-Stand bleibt 0.1.2
- **Offene Nachtests:** Konkreter Commit, Abgleich mit origin, Umbenennung/Merge, Rückkehr und Abgleich von dev; bei späterem Push origin/dev als Upstream setzen. GitHub-Lauf, Main-Release-Automatik und vollständige Image-/Hardwareabnahmen separat offen

<!-- /jellybox-change:dev-main-branch-workflow -->

<!-- jellybox-change:m1-overlay-autostart version=0.1.2 -->
## 2026-12-20T19:51:58+01:00 · Version 0.1.2 · Dauerhafte KMS-Ausgabe, Playerleiste und geprüfter Autostart

- **Änderung:** Dauerhafte KMS-Ausgabe, Playerleiste und geprüfter Autostart
- **Quellstand:** feature/raspi-image; Basis 6c7c62a plus Arbeitsbaum; endgültiger Code 0a28f16e6e71, Binärhash fcba618e5de0; vollständige Nachweise in Prüfplan Abschnitt 27
- **Prüfungen:** Pi nativ: Format/Clippy ohne und mit GUI, 29 Kern-/33 GUI-Rusttests, 22 Python-Tests und Releasebuild bestanden. Zehn persistente Übergänge mit realer Leistenbedienung/Sprung, zuletzt EOS mit 450 Bildern; keine Sink- oder Decoder-QoS-Drops im korrigierten Lauf. Finaler Benutzer-Dienst mit Bereitschaftsmeldung, Positionssicherung bei SIGTERM und tatsächlicher Fehlstart/Rückkehr geprüft. Neue Bootkennung: Autostart nach ca. 12,26 s, richtige Version und kein Dienstneustart. Nutzer bestätigt Autostart, Bedienung und Übergänge ohne Konsole. 17 Markdown-Dateien, 285 Links/Anker, 7 Diagramme und Beispiele sowie Git-Diff geprüft
- **Übertragung/Installation:** Version 0.1.2 über bestätigten current-Link als Benutzerdienst jellybox.service enabled/active, Linger=yes; Neustart vom Nutzer ausgeführt und erneut per SSH geprüft. Aktive Binärdatei verifiziert, ursprüngliches 0.1.1-Artefakt unverändert erhalten. Früher Dienststart wegen CEC-/USB-Mehrdeutigkeit automatisch zurückgenommen; USB-Auswahl korrigiert und erneut geprüft. Menü im Kioskmodus weiter gestartet; kein Image-Schreiben oder GitHub-Release
- **Offene Nachtests:** Am Samsung-TV Darstellung, HDMI-Ton/A-V und CEC prüfen; vollständiges 1080p/720p-Layout, kompletter App-Langzeitlauf und physischer USB-Hotplug offen. Echte spätere Versions-/Jellyfin-Sitzungsupdates separat nachweisen; M1 insgesamt noch offen

<!-- /jellybox-change:m1-overlay-autostart -->

<!-- jellybox-change:m1-gui-local-playback version=0.1.1 -->
## 2026-12-20T18:44:03+01:00 · Version 0.1.1 · M1-Grafikmenü mit lokaler Hardwarewiedergabe und erhaltener Auswahl

- **Änderung:** M1-Grafikmenü mit lokaler Hardwarewiedergabe und erhaltener Auswahl
- **Quellstand:** feature/raspi-image; Basis 0a15e8c plus Arbeitsbaum; eingefrorener App-Quellstand 4bb93acab743, vollständige Quell-/Binärnachweise in Prüfplan Abschnitt 26
- **Prüfungen:** Pi nativ: Format, Clippy ohne/mit GUI, 21 Rust-Tests ohne GUI, 25 mit GUI, 14 Python-Tests und Releasebuild bestanden. 10 plus 30 reale Automatikwechsel ohne ERROR/Drops, Fokus erhalten; Speicherplateau nach Warmup, Peak-RSS-Summe ca. 73,6 MiB. Nutzer bestätigt Sicht und USB-Bedienung mit Pause/Fortsetzen, Stopp, Filmende und Beenden. Fehlerbuild/Fehlstart und M0-Rückfallaufruf geprüft. 17 Markdown-Dateien, 276 lokale Links/Anker, 7 Diagramme und Beispiele sowie Git-Diff geprüft
- **Übertragung/Installation:** Getrennter Kandidat 0.1.1-m1-4bb93acab743 auf bestätigtem Pi gebaut und getestet; Binärhash dfa3f9683485. Nach Tests Konsole, keine eigenen Prozesse übrig. M0-Artefakt 0.1.0 unverändert; kein aktiver Versionslink oder Dienstwechsel, kein Image-Schreiben und keine Veröffentlichung
- **Offene Nachtests:** H3-Playerleiste, HDMI-Ton/A-V, CEC am Samsung-TV, vollständiges TV-Layout bei 1080p/720p, App-Langzeitlauf sowie vollständige Dienst-/Update- und Image-/Release-Abnahmen. Minimaler Menü-/Playerauftrag geprüft

<!-- /jellybox-change:m1-gui-local-playback -->

## 20.12.2026 · 18:24 CET (UTC+01:00) · Version 0.1.0 · H1-Bildteil durch Nutzer bestätigt

- **Abnahme:** Nutzer bestätigt korrekte Bildwiedergabe und Rückkehr zur Konsole auch nach dem 30-Minuten-Full-HD-Bildlauf. Zusammen mit den bereits bestätigten Kurztests ist der H1-Bildteil für die getesteten H.264-Profile abgenommen.
- **Grenzen und Stand:** Hörbarer HDMI-Ton und A/V-Synchronität bleiben wie vereinbart für später offen; vollständige H1-/M1-Abnahme, CEC und grafische App unverändert offen. Bestehendes M0-Artefakt 0.1.0, keine Quell-/Build-/Installationsänderung, lediglich Nutzerbeobachtung zum vorhandenen Test ergänzt. Keine Versionsfortschreibung oder erneuten Hardwaretests für diese Bestätigung. Prüfplan, Roadmap und Hardwareprotokoll nachgeführt; frühere Ereignisse bleiben historisch erhalten.
- **Protokollprüfung:** 16 Markdown-Dateien ohne Lint-Befund, 253 lokale Verweise/Anker und Diagramme/Beispiele geprüft. Git-Diff ohne Formatfehler. Nutzerabnahme zusätzlich im lokalen Geräteprofil und der Ergebniszusammenfassung erfasst.

## 20.12.2026 · 17:16 CET (UTC+01:00) · Version 0.1.0 · H1-Bildlangzeitlauf technisch abgeschlossen

- **Durchführung:** Freigegebener Full-HD-Bildtest am Monitor ohne Lautsprecher von 16:45:08 bis 17:15:08 CET. 1800,0007 s Pipeline-Ausführungszeit, EOS/Exit 0, kein Timeout. Expliziter V4L2-Hardwaredecoder und KMS, keine Audiospur/-ausgabe.
- **Messwerte:** Letzter FPS-Durchschnitt 30,00, periodische Dropmeldungen durchgehend 0. Peak-Prozess-RSS 18.768 KiB, nach Warmup Anstieg 18.448→18.768 KiB (320 KiB). CPU 59,467 s bzw. ca. 3,30 % eines Kerns; höchstens 54,043 °C. get_throttled vor/nach jeweils 0x0. Vier Startwarnungen zu KMS/V4L2-Abfragen, keine weiteren WARN-/ERROR-Zeilen; Rohprotokolle erhalten. Periodischer Renderzwischenstand 53.971; nachgelesener Abschlussgraph PLAYING→PAUSED zählt alle 54.000 Bilder als gerendert. Graph als Nachweis lokal gesichert.
- **Bereinigung:** Messreihe, Ergebnis und Pipelineprotokoll gesichert. Nur eigene temporäre Langdateien auf Pi und Windows nach Hashvergleich gelöscht; Original, Kurzclips und Logs erhalten. Jeweils ca. 1,08 GB freigegeben; Pi danach ca. 23 GB frei und SSH aktiv.
- **Stand und offen:** Unverändertes M0-Artefakt 0.1.0, Hardware-/Testprotokollfortsetzung auf feature/raspi-image, Git-Basis 0a15e8c. Keine neue App-Version, kein neuer Rust-Build, kein Image/Commit/Push/Release. Endbeobachtung des Nutzers angefragt; hörbarer HDMI-Ton/A-V-Synchronität laut Nutzer später. Vollständige H1-/M1-Abnahme und grafische App/CEC bleiben offen. [Ergebnisse](docs/TEST_PLAN.md#25-h1-bildkurztests-und-langzeitlauf).
- **Abschlussprüfung:** 16 Markdown-Dateien ohne Lint-Befund, 253 lokale Verweise/Anker sowie Diagramme/Beispiele geprüft. Git-Diff ohne Formatfehler; Medien/Logs von Git ausgeschlossen. M0-Code weiter identisch zum nativen Prüfsnapshot, Versionscheck unverändert 0.1.0.

## 20.12.2026 · 16:45 CET (UTC+01:00) · Version 0.1.0 · H1-Kurzbildtests bestanden, Langzeitlauf gestartet

- **Installationsnachweis:** Nutzer meldet Abschluss der Multimedia-Installation. GStreamer 1.26.2, V4L2-H.264-Decoder, Parser, KMS/FPS-Elemente und DRM-Werkzeuge vorhanden; alle sieben angeforderten Pakete als installiert gelesen. Rust-Programm unverändert; Diagnosepakete ergänzen das bestehende Grundsystem mit Buildmarker 0.0.9.
- **720p und Full HD:** Je 15 Sekunden H.264 High L3.1/720p30 und High L4.1/1080p30 über explizites BCM2835-V4L2-Decodergerät und kmssink. Beide Läufe EOS/Exit 0; Nutzer bestätigt jeweils flüssiges korrektes Video und Rückkehr zur Konsole. Periodische FPS-Meldungen ca. 30 fps, jeweils 0 Drops. Maximal abgetasteter Prozess-RSS 14.908/15.404 KiB, CPU im Prozesslauf 0,670/0,735 s. KMS meldet 1920×1080; modetest liest aktiven CRTC-Modus 60 Hz. Kein hörbarer Ton geprüft.
- **30-Minuten-Lauf:** Monitor vom Nutzer ausdrücklich freigegeben, Ton später. Temporäre Full-HD-Videodatei ohne Audiospur aus geprüftem Kurzclip ohne neue Videocodierung erzeugt: 1800 Sekunden, 54.000 Bilder. Transferhash geprüft. Lauf seit 16:45:08 CET mit periodischen FPS-/Drop-/Speicher-/CPU-/Temperaturmessungen. Abschluss noch offen; temporäre lange Dateien werden danach entfernt, kurze Clips und Logs bleiben.
- **Quellstand und Grenzen:** Bestehendes M0-Artefakt 0.1.0, aktuelle Git-Basis 0a15e8c plus Testprotokolländerungen; keine neue App-Version oder erneuter Rust-Build für diese Hardwareversuche. Keine Grafikadapter, Dienst- oder Imageinstallation und keine Veröffentlichung. H1/M1 bleiben bis zu vollständigen Langzeit-/Audio- und weiteren Meilensteinnachweisen offen. Details in [Abschnitt 25](docs/TEST_PLAN.md#25-h1-bildkurztests-und-langzeitlauf).

## 20.12.2026 · 16:28 CET (UTC+01:00) · Version 0.1.0 · Nutzerbedienung bestätigt und H1 vorbereitet

- **Nutzerbeobachtung:** Textkommandos funktionieren laut Nutzer in der SSH-Konsole. Bestätigung am unveränderten M0-Prüfartefakt; keine neue App-Version oder erneuter Build. Die zuvor automatisiert geprüften Einzelfälle nicht als jeweils manuell bestätigt ausgeben.
- **H1-Ausgangslage:** Nutzer bestätigt bildbereiten Monitor ohne Lautsprecher und benennt eigene MP4. HDMI-A-1 connected/enabled, Video-/Render-/Audiogruppen sowie Decoder- und Audiogeräte lesend erfasst. Gemeldete Modi sind mögliche Modi, keine gemessene aktive Auflösung. Noch keine aktive Decodierung oder Bild-/Tonbeobachtung.
- **Testdatei und Paketplan:** Aus der gewählten HEVC-Main-10-Hochkantdatei separat 15 Sekunden H.264 High L3.1, 1280×720, 30 fps, yuv420p mit AAC-Stereo vorbereitet; seitliche Ränder erhalten das Hochkantbild. Original per Hashvergleich unverändert, Datenstreams/Quellmetadaten entfernt. Clip per SCP in separaten Testdatenordner übertragen und Prüfsumme bestätigt. Quellpfad, Hashes und Gerätedaten nur lokal. Multimedia-Paketinstallation schreibfrei simuliert: 251 neue Pakete, keine Entfernung/Aktualisierung im geprüften Plan; nicht ausgeführt.
- **Quellstand und offen:** Branch feature/raspi-image, Basis 40f81e3 plus unveränderter M0-Code; neue Testbeobachtung zum bestehenden Stand, keine Versionsfortschreibung. GStreamer/DRM-Werkzeuge fehlen; sudo-Installation durch Nutzer erforderlich. Danach Decoder/KMS prüfen und Bildversuch starten. Hörbarer Ton bleibt am Monitor ohne Lautsprecher offen; H1 und M1 nicht abgenommen. Details im [Prüfplan](docs/TEST_PLAN.md#24-m0-nutzerbestaetigung-und-h1-bildvorbereitung).
- **Protokollprüfung:** 16 Markdown-Dateien ohne Lint-Befund, 251 lokale Verweise/Anker und Diagramme/Beispiele geprüft; Git-Diff ohne Formatfehler. Clip und Quelldaten/Logs von Git ausgeschlossen. M0-Code unverändert; keine erneuten App-Builds oder Installationsbehauptungen.

<!-- jellybox-change:m0-development-base version=0.1.0 -->
## 2026-12-20T16:07:38+01:00 · Version 0.1.0 · M0-Textdemo und zentrale Versionspflege

- **Änderung:** M0-Textdemo und zentrale Versionspflege
- **Quellstand:** feature/raspi-image; Basis 40f81e3 plus Arbeitsbaum; Snapshot m0-d03c5ce0f8376ed4; Code-SHA256 3cbc7bfa9c862a34f0a0109d21e08073eea2ae74ff2b867d16e2fb74e19bf0b2; Dokumentationsabschluss danach ohne Codeaenderung
- **Prüfungen:** DEV01-DEV03/DEV09 bestanden: SSH nach Neustart, ARM64-Werkzeuge, fmt, Clippy, 16 Rust- und 14 Python-Tests, Offline-Releasebuild und Demo; Version/Startprotokoll konsistent; 16 Markdown-Dateien, 249 lokale Verweise, Diagramme und Beispiele geprueft; Git-Diff ohne Formatfehler; Pruefplan Abschnitt 23
- **Übertragung/Installation:** Separates M0-Pruefartefakt im bestaetigten Releasepfad, Quellmanifest/Binaervergleich/Start geprueft; Grundsystem 0.0.9 unveraendert; kein Dienst/Autostart/aktueller Aktivierungspfad; kein Commit oder Release
- **Offene Nachtests:** DEV04-DEV08 und vollstaendige DEV10-/Image-Abnahme; H1-H7 und grafische UI; Main-Release-Automatik. Naechster Versuch: Decoder/DRM und eigene kurze 720p-H.264/AAC-Datei am Monitor

<!-- /jellybox-change:m0-development-base -->

## 20.12.2026 · 15:36 CET (UTC+01:00) · Version 0.0.15 · SSH erreichbar, Hostschlüssel und Arbeitsziele bestätigt

- **Nachweis:** Nutzer bestätigt Port 22. Öffentlicher ED25519-Schlüssel über das Netzwerk abgerufen und mit IMG_1446 verglichen. Zeichenfehler der ersten Fotoabschrift durch vergrößerten Ausschnitt korrigiert; anschließend exakte Übereinstimmung. Git-OpenSSH 10.2 verwendet, nachdem der öffentliche Schlüsselabruf mit Windows-OpenSSH 9.5 an einem KEX-Kompatibilitätsfehler scheiterte. Keine Kryptografie- oder Servereinstellungen verändert.
- **Arbeitsziele und Anmeldung:** Nutzer bestätigt vorgeschlagene Quell-/Release-/Aktivierungspfade und späteren Dienst ausdrücklich. Konkrete Werte ausschließlich lokal erfasst. Nichtinteraktiver Login mit strenger Hostprüfung scheitert an fehlender Authentisierung; keine Remote-Befehle ausgeführt. Interaktive Anmeldung und anschließende Windows-Schlüsseleinrichtung bleiben nächster Schritt.
- **Version und Quellstand:** Dokumentation 0.0.15 im Arbeitsbaum auf `feature/raspi-image`, Basis `40f81e3`. Installierter Buildmarker bleibt 0.0.9. Prüfungen und offene DEV01/DEV02-Nachweise in [Abschnitt 21 des Prüfplans](docs/TEST_PLAN.md#21-ssh-port-hostschluessel-und-arbeitsziele). Keine Pfadanlage, Installation, Schlüsseländerung, neues Image oder Veröffentlichung; M0 nicht begonnen.
- **Dokumentationsprüfung:** 14 Markdown-Dateien ohne Lint-Befund, 232 lokale Verweise samt Ankern, 7 Diagramme sowie TOML-/JSON-Beispiele erfolgreich geprüft; Git-Diff ohne Formatfehler. Geräteprofil als JSON lesbar, lokale Konfiguration und geprüfte öffentliche Schlüsseldatei von Git ausgeschlossen.
- **Fortsetzung 15:42 CET:** Vom Nutzer eingefügtes Terminalprotokoll belegt erfolgreiche interaktive Passwortanmeldung mit strenger Hostprüfung. Automatischer Codex-Zugang weiterhin offen. Öffentliche Windows-Schlüssel für andere Zwecke vorhanden, kein JellyBox-Schlüssel und kein verfügbarer SSH-Agent gefunden. Eigene passphrasegeschützte Schlüsselerzeugung als nächster Nutzerschritt vorbereitet; noch kein Schlüssel erzeugt oder installiert. Fortsetzung desselben offenen Einrichtungspakets, keine weitere Versionsfortschreibung.
- **Fortsetzung 15:44 CET:** Nutzer bestätigt Erstellung des eigenen Windows-JellyBox-Schlüssels. Öffentliche ED25519-Datei erfolgreich mit ssh-keygen geprüft; Pfad und Fingerprint ausschließlich lokal erfasst. Private Datei nicht ausgegeben. Eintrag des öffentlichen Schlüssels am Pi über die vorhandene Nutzersitzung vorbereitet; noch keine Installation oder erfolgreiche Schlüsselanmeldung belegt. Agent-Einrichtung bleibt offen.
- **Fortsetzung 15:47 CET:** Nutzerprotokoll belegt erfolgreichen Schlüsseleintrag am Pi. Leseversuch mit Windows-OpenSSH, strenger Hostprüfung und ausschließlich öffentlicher Identitätsdatei bestätigt Server accepts key; Protokollverbindung dieses Clients funktioniert. Ohne geladenen Agent keine Signatur und keine abgeschlossene Anmeldung; erwarteter Folgefehler beim Laden der öffentlichen Datei als private Identität. Windows-Agent weiterhin Disabled/Stopped: Set-Service trotz Sandboxfreigabe durch Windows-Administratorrechte verweigert, keine Dienständerung. Nutzer muss Agent erhöht starten und Schlüssel in seiner normalen Windows-Sitzung selbst entsperren. Computer-Use-Regeln gelesen; keine Terminal- oder Authentisierungsoberfläche automatisiert.
- **Fortsetzung 15:51–15:53 CET:** Windows-Agent Running/Automatic, JellyBox-Fingerprint stimmt. Nichtinteraktive Anmeldung mit strenger Hostprüfung erfolgreich; Benutzer, Host, ARM64 und Benutzer-Home geprüft. Pi-SSH active/enabled, DNS und HTTPS erfolgreich. Vorab bestätigte Quell-/Releaseordner angelegt und auf Schreibbarkeit geprüft; Buildmarker 0.0.9 samt Quellfingerabdruck remote gelesen. Noch keine App übertragen. Build-essential vorhanden, Rust/Cargo/Formatierer/Clippy/Git fehlen; Installation ohne Empfehlungen schreibfrei simuliert. Sudo benötigt lokale Nutzereingabe: Paketinstallation und Neustart vorbereitet, nicht ausgeführt. DEV01 nachgewiesen, DEV02 noch offen; Einzelheiten in [Abschnitt 22](docs/TEST_PLAN.md#22-nichtinteraktive-schluesselanmeldung-und-pi-vorbereitung).
- **Erneute Dokumentationsprüfung:** 14 Markdown-Dateien ohne Lint-Befund, 233 lokale Verweise samt Ankern sowie Diagramme/Beispiele erfolgreich geprüft. Git-Diff ohne Formatfehler; lokale Gerätekonfiguration und Buildmarker-Vergleich von Git ausgeschlossen.
- **Abschluss der Einrichtung 15:58 CET:** Nach vom Nutzer ausgelöstem Neustart erfolgreiche nichtinteraktive SSH-Rückkehr, neue Bootkennung und unveränderter Buildmarker 0.0.9 nachgewiesen. ARM64-Rust/Cargo 1.85.1, rustfmt 1.8.0, Clippy 0.1.85 und Git 2.47.3 verfügbar. DEV01/DEV02 erfüllt; anschließend Beginn des eigenständigen M0-Pakets.

## 20.12.2026 · 14:08 CET (UTC+01:00) · Version 0.0.14 · Konsolenbild akzeptiert und Host-Fingerprint erfasst

- **Nutzerentscheidung und Nachweis:** Links/rechts ist alles sichtbar; verbleibenden Beschnitt oben/unten akzeptiert der Nutzer. Für die aktuelle Einrichtung keine weitere Bildkorrektur anfordern. Neue Fotos unverändert geprüft; letzte Zeile in IMG_1446 zeigt den erfolgreichen öffentlichen ED25519-Host-Fingerprint. Vergleichswert und Geräteprofil nur lokal außerhalb von Git erfasst, kein Netzwerkvergleich oder Login.
- **Nächster Schritt:** Dienststatus und effektiven Port am Pi lesend angefordert. Konkrete Arbeitsziele und späteren Dienstnamen lokal vorgeschlagen und zur Nutzerbestätigung vorgelegt, wie vor erstem Pi-Zugriff vorgeschrieben. Authentisierung weiterhin zu klären. Keine Verzeichnisse angelegt und keine vorgeschlagenen Angaben als bestätigt ausgegeben.
- **Version und Quellstand:** Dokumentation 0.0.14 im Arbeitsbaum auf `feature/raspi-image`, Basis `022b0b2`, vorherige Änderungen erhalten. Installierter Buildmarker bleibt 0.0.9; kein Image-Build oder Installationslauf. 14 Markdown-Dateien ohne Lint-Befund, 231 lokale Verweise samt Ankern, Diagramme und Beispiele erfolgreich geprüft; Git-Diff ohne Formatfehler. Lokales Geräteprofil, Fingerprint-Format und Git-Ausschluss geprüft. Details in [Abschnitt 20 des Prüfplans](docs/TEST_PLAN.md#20-konsolenbild-akzeptiert-und-host-fingerprint-gelesen).
- **Offen:** SSH-Dienststatus/Port, Anmeldeart, bestätigte Arbeitsziele und strenger Netzwerkvergleich vor Anmeldung; vollständige DEV01/DEV02, DNS/Internet und spätere Hardware-/App-Abnahmen. Keine private Schlüsseldatei gelesen, kein Schlüssel durch Codex erzeugt, keine SSH-Änderung, kein Push/Merge/Release. M0 nicht begonnen.

## 20.12.2026 · 13:48 CET (UTC+01:00) · Version 0.0.13 · Gerätediagnose, TV-Randbeschnitt und Fingerprint-Aufruf

- **Gerätenachweis:** Vier neue Nutzerfotos zeigen erfolgreiche Diagnose: Pi 4 Model B Rev. 1.5, ARM64, 1,8 GiB OS-sichtbares RAM, Debian 13 (trixie), Root-Dateisystem 29G und 24G frei. Buildmarker 0.0.9 samt Full-HD-Vorgaben und zum lokalen Artefakt passendem Quellfingerabdruck belegt. Frühere Zuordnung zum Schreibstand 0.0.5 bleibt historische Angabe; keine neue Übertragung durch Codex.
- **Bild und SSH-Befund:** Nutzer bestätigt abgeschnittene TV-Ränder. Samsung-Bildschirmanpassung am aktiven HDMI-Eingang empfohlen und Ergebnis angefragt; Wirkung offen. Permission denied entstand beim Ausführungsversuch der öffentlichen Hostschlüsseldatei. Vollständigen lesenden Fingerprint-Aufruf erläutert. Im Foto erzeugter Benutzerschlüssel ist kein bestätigter Server-Hostschlüssel; SSH-Dienststatus wegen Beschnitt unvollständig, erneut lesen.
- **Quellstand und Dokumentation:** Arbeitsbaum auf `feature/raspi-image`, Git-Basis `022b0b2`, einschließlich vorheriger Dokumentationsänderungen. Dokumentation 0.0.13; Geräteprofil lokal nachgeführt, Originale erhalten und nicht durch Codex zu Git hinzugefügt. 14 Markdown-Dateien ohne Lint-Befund, 228 lokale Verweise samt Ankern, Diagramme und Beispiele erfolgreich geprüft; Git-Diff ohne Formatfehler. Lokales Geräteprofil als gültiges JSON und Git-Ausschluss geprüft. Quellen und offene Nachtests in [Abschnitt 19 des Prüfplans](docs/TEST_PLAN.md#19-geraetediagnose-tv-randbeschnitt-und-host-fingerprint).
- **Installation und offen:** Keine Pi-/TV-Änderung durch Codex, kein Schlüssel erzeugt oder gelesen, keine Dateirechte verändert, kein neues Image, Kartenschreiben, Paketinstallation oder Push/Merge/Release. Host-Fingerprint/Zugang, vollständiger SSH-Status, DNS/Internet, aktive Auflösung und TV-Bildabnahme bleiben offen; M0 nicht begonnen.

## 20.12.2026 · 13:29 CET (UTC+01:00) · Version 0.0.12 · LAN-Adresse und Standardroute vorhanden

- **Neuer Nachweis:** Nutzerfoto IMG_1438 zeigt Ethernet UP mit LAN-Adresse sowie DHCP-Standardroute und lokaler Netzroute. Der frühere Kabel-Link-Blocker ist behoben. WLAN weiterhin deaktiviert; DNS/Internet durch dieses Foto nicht erneut geprüft. Konkrete Netzwerkwerte ausschließlich lokal gespeichert, Original unverändert und nicht durch Codex zu Git hinzugefügt.
- **Fortsetzung:** Vorhandene lesende Gerätediagnose für Modell/RAM, OS, Speicher, Image-Buildmarker und SSH-Status sowie lesenden öffentlichen SSH-Host-Fingerprint angefordert. Vor erster Verbindung Zugang, Identität, Port und Pfade bestätigen; bisher keine Pi-Verbindung oder SSH-Änderung.
- **Version und Quellstand:** Dokumentation 0.0.12 im Arbeitsbaum auf `feature/raspi-image`, Git-Basis `022b0b2`; kein neuer Image-Build. Bisheriger Schreibstand 0.0.5 noch nicht per Buildmarker gelesen, Full-HD-Artefakt 0.0.9 lokal vorhanden. 14 Markdown-Dateien ohne Lint-Befund, 223 lokale Verweise samt Ankern, Diagramme und Beispiele erfolgreich geprüft; Git-Diff ohne Formatfehler. Lokale Gerätekonfiguration als gültiges JSON und Git-Ausschluss geprüft. Details in [Abschnitt 18 des Prüfplans](docs/TEST_PLAN.md#18-lan-adresse-und-standardroute-nachgewiesen).
- **Offen:** DNS/Internet, vollständige Gerätediagnose, SSH/Neustart und native Entwicklungsbasis/M0. Kein Schlüssel erzeugt, kein Kartenschreiben, keine Paketinstallation und kein Push/Merge/Release.

## 20.12.2026 · 12:37 CET (UTC+01:00) · Version 0.0.11 · Lokale Einrichtung bestätigt, Netzwerk als nächster Schritt

- **Nutzerabnahme:** Benutzeranlage, Herunterfahren und erneutes Hochfahren funktionieren laut Nutzer. Drei neue Fotos unverändert geprüft: lokale Anmeldung/Shell, ARM64-Kernelanzeige, Netzwerkschnittstellen und fehlgeschlagene Namensauflösung. Der Shutdown-Verlauf ist nicht im Bild; lokale Rückkehr bestätigt weder SSH nach Neustart noch Full Shutdown des PowerManagers.
- **Befund und Fortsetzung:** Ethernet ohne Kabel-Link/LAN-Adresse, WLAN deaktiviert. Zuerst LAN-Kabel und Gegenstelle prüfen, dann aktuellen Status mit ip -br address erfassen; Nutzerfrage gestellt. Vorhandenes Diagnosewerkzeug, anschließend bestätigter SSH-Zugang und native Entwicklungsbasis/M0 als nächste Schritte vorbereitet. Teilweise abgeschnittene Zeilenanfänge sowie aktive Auflösung bleiben separat offen.
- **Quellstand und Dokumentation:** Arbeitsbaum auf `feature/raspi-image`, Git-Basis `8a2c39a`. Dokumentationsversion 0.0.11; Bildbefunde und Gerätekennungen getrennt dokumentiert, konkrete Kennungen nur lokal außerhalb von Git. Originalfotos nicht durch Codex zu Git hinzugefügt. 14 Markdown-Dateien ohne Lint-Befund, 221 lokale Verweise samt Ankern, Diagramme und Beispiele erfolgreich geprüft; Git-Diff ohne Formatfehler. Lokale Gerätekonfiguration als gültiges JSON und Git-Ausschluss geprüft. Details in [Abschnitt 17 des Prüfplans](docs/TEST_PLAN.md#17-lokale-anmeldung-und-naechster-schritt-netzwerk).
- **Installation und offen:** Kein Codex-Pi-Zugriff, keine Netzwerk-/SSH-Änderung, Paketinstallation, Image-Erstellung oder erneutes Kartenschreiben, kein Push/Merge/Release. Bisheriger Schreibstand 0.0.5 nicht per Buildmarker geprüft; Full-HD-Artefakt 0.0.9 weiterhin lokal vorhanden. Modell/RAM, Netzwerk/SSH/Neustart, Ton und CEC sowie vollständige DEV01/DEV02/DEV10/REL02 offen.

## 20.12.2026 · 10:03 CET (UTC+01:00) · Version 0.0.10 · Vier lokale Testimages behalten

- **Auftrag und Regel:** Nutzer möchte alte lokale Testimages automatisch entfernen und drei oder vier behalten. Vier festgelegt; nach erfolgreichem Neubau die älteren verwalteten Image-Dateien löschen, neue Ausgabe schützen. Unbekannte, beschädigte oder verlinkte Bestände überspringen, keine pauschale Verzeichnislöschung. Quellenarchive und Buildnachweise bleiben erhalten.
- **Umsetzung und Wiederherstellung:** Eigenes Aufräumwerkzeug mit schreibfreier Standardvorschau und Anwendung über --apply; automatischer Aufruf nach erfolgreichem Build direkt unter .build. Neue Builds liefern zusätzlich source.tar.gz samt Prüfsumme, damit auch nicht committierte Quellen erhalten bleiben. Frühere Fingerabdrücke enthalten keine Quelltexte; exakte Rekonstruktion alter Images und byteidentische Builds nicht versprechen.
- **Quellstand und Prüfungen:** Arbeitsbaum auf `feature/raspi-image`, Git-Basis `79783b3`. 18 Werkzeugtests bestanden, einschließlich temporärer Lösch-/Pfad-/Abbruchtests und vollständigem FAT-Testbuild mit Archivkontrolle. Tatsächlicher Bestand nur als Vorschau gelesen: zwei Images (0.0.5/0.0.9), keine Kandidaten, keine Datei gelöscht. 14 Markdown-Dateien ohne Lint-Befund, 218 lokale Verweise samt Ankern sowie Diagramme/Beispiele erfolgreich geprüft; Git-Diff ohne Formatfehler. Details in [Abschnitt 16 des Prüfplans](docs/TEST_PLAN.md#16-lokale-image-aufbewahrung-und-quellarchive).
- **Installation und offen:** Kein neues großes Image gebaut; bestehendes Full-HD-Artefakt 0.0.9 und MicroSD-Stand 0.0.5 unverändert. Kein Pi-Zugriff, Kartenschreiben, Push/Merge/Release. TV-/Monitorlesbarkeit, Einrichtung, Modell/RAM, SSH/Neustart und weitere Geräteabnahmen bleiben offen.

## 20.12.2026 · 09:52 CET (UTC+01:00) · Version 0.0.9 · Full-HD-Vorgabe für neue Grundsystem-Images

- **Auftrag:** Nutzer testet zunächst mit einem anderen Monitor; Auflösungsbegrenzung soll bereits eingebaut werden. Vorhandenes Image auf der MicroSD bleibt 0.0.5.
- **Umsetzung:** Buildwerkzeug setzt die KMS-Bootkonsole für HDMI0/HDMI1 auf 1920 × 1080 bei 60 Hz. Bestehende Vorgaben dieser Anschlüsse werden ersetzt, andere Bootparameter und Ausgänge erhalten. Einzeilige cmdline.txt prüfen, im Image zurücklesen und Full-HD-Vorgaben im Buildmarker dokumentieren. Keine Root-Dateisystem- oder Schriftänderung.
- **Quellstand und Artefakt:** Arbeitsbaum auf `feature/raspi-image`, Git-Basis `7912594`; neues Image in `.build/bootstrap-0.0.9/`, 731.278.224 Byte komprimiert. Eingefrorener Quellfingerabdruck `2ede1d01a5ce…`; nachträgliche Ergebnisdokumentation nicht darin enthalten. Buildcode und eingebettete Dateien unverändert. Image 0.0.5 erhalten.
- **Prüfungen:** 10 Werkzeugtests einschließlich echtem temporärem FAT-Image bestanden. Reales Image gebaut, Bootparameter/Buildmarker zurückgelesen, alle Artefaktprüfsummen unabhängig bestätigt und vollständig lesend dekomprimiert: Rohgröße und SHA256 stimmen mit dem Buildnachweis überein. Lokales Imager-Manifest erfolgreich erstellt. 14 Markdown-Dateien ohne Lint-Befund, 213 lokale Verweise samt Ankern sowie Diagramme/Beispiele geprüft; Git-Diff ohne Formatfehler. Details in [Abschnitt 15 des Prüfplans](docs/TEST_PLAN.md#15-full-hd-vorgabe-im-image-build).
- **Installation und offen:** Kein Kartenschreiben, Pi-Zugriff, Push/Merge/Release. Aktive Auflösung und Lesbarkeit am Zielgerät sind noch nicht geprüft; vollständige Einrichtung, Modell/RAM, Netzwerk, SSH/Neustart, Ton und CEC bleiben offen.

## 20.12.2026 · 09:29 CET (UTC+01:00) · Version 0.0.8 · Erster Boot am Samsung-TV, Text zu klein

- **Nutzerbeobachtung und Bild:** Pi direkt am vorgesehenen Samsung-TV gestartet. Originalfoto `docs/screenshots/IMG_1433.HEIC` unverändert erhalten und nach lokaler Formatumwandlung visuell geprüft. Es zeigt die Benutzereinrichtung „Please enter new username“ auf blauer Fläche; Dialog und Schrift sind laut Nutzer zu klein. Boot bis zu diesem Dialog belegt, lesbare Einrichtung noch offen. Tatsächliche Auflösung, TV-Modell und Pi-HDMI-Port unbekannt; 4K nicht als Messwert ausgeben.
- **Dokumentation:** Ersten Gerätebefund und offene Nachtests in README, Roadmap, Arbeitsanweisung, Entwicklungs-/Image-Anleitung und Prüfplan nachgeführt. Anfängeranleitung erklärt den Dialog und den möglichen KMS-Auflösungsweg anhand offizieller Raspberry-Pi-Dokumentation. Vor konkreter Anpassung aktuellen Einrichtungsstand klären; Nutzerfrage gestellt. Keine Bootparameter oder Konsolenschrift geändert.
- **Versionen und Quellstand:** Dokumentation 0.0.8 im Arbeitsbaum auf `feature/raspi-image`, Git-Basis `7912594`. Bisher geschriebenes Image 0.0.5 unverändert; Buildmarker am Pi noch nicht gelesen. Keine App, kein neuer Image-Build, keine erneute SD-Übertragung, kein Pi-Zugriff und kein Push/Merge/Release.
- **Prüfungen und offen:** Gerätebefund als Teilnachweis für DEV10/REL02 erfasst; lesbare Einrichtung sowie DEV01/DEV02 offen. 14 Markdown-Dateien ohne Lint-Befund, 210 lokale Verweise samt Ankern, 7 Diagramme und TOML-/JSON-Beispiele erfolgreich geprüft; Git-Diff ohne Formatfehler. Details in [Abschnitt 14 des Prüfplans](docs/TEST_PLAN.md#14-erster-start-am-samsung-tv). Vollständige Einrichtung, Modell/RAM, OS-/Versionsdiagnose, Netzwerk, SSH/Neustart, Ton und CEC bleiben offen; M0/M5 nicht abgeschlossen.

## 20.12.2026 · 00:07 CET (UTC+01:00) · Version 0.0.7 · Weitere Anleitungsbilder und Imager-Abschluss

- **Nutzerbeobachtung:** Vier Screenshots zeigen „Schreibvorgang beendet!“ mit automatischem Auswurf, Pi-4-Modellwahl, „Eigenes Image“ und die konkrete Image-Dateiauswahl. Der Imager-Abschluss für das unveränderte Image 0.0.5 ist damit sichtbar. Ein vollständig durchlaufener Verifikationslauf sowie Pi-Boot/SSH sind nicht separat bestätigt.
- **Dokumentation:** Nutzer hat fünf Original-PNGs unter docs/screenshots abgelegt. Alle visuell geprüft, unverändert und in passender Reihenfolge mit Alternativtext/Bildunterschriften in die Anleitung eingebunden: Modellwahl, „Eigenes Image“, Dateiauswahl, Schreiben bei 9 % und Fertigmeldung. Bildliste aktualisiert, grüne Hinweispfeile beibehalten; keine Bilder aus anderen Anwendungen als Ersatz eingebunden.
- **Buildfilter und Prüfungen:** Dokumentationsausnahme für PNG-/JPG-/JPEG-/WebP-Anleitungsbilder unter docs/screenshots implementiert. Andere Bilder und ausführbare Dateien bleiben relevant. 6 Werkzeugtests einschließlich erweitertem Git-Vergleich erfolgreich; 14 Markdown-Dateien ohne Lint-Befund, 200 lokale Verweise samt Ankern sowie Bildfolge/Alternativtexte/PNG-Köpfe geprüft; Git-Diff ohne Formatfehler. Details in [Abschnitt 13 des Prüfplans](docs/TEST_PLAN.md#13-weitere-nutzer-screenshots-und-dokumentationsbilder-im-buildfilter).
- **Quellstand und offen:** Arbeitsbaum auf `feature/raspi-image`, Git-Basis `805c9a8`. Kein neues Grundsystem-Image, Release, Tag, Push, Merge oder automatisierter Schreibvorgang. Zusätzliche Bilder zu Einrichtung/Verifikation können später ergänzt werden; Geräteabnahmen unverändert offen. Schreibfreigabe lokal als nicht wiederverwendbar markiert, nachdem die Automatisierung beendet und der manuelle Abschluss gemeldet wurde.

## 20.12.2026 · 00:00 CET (UTC+01:00) · Version 0.0.6 · Anfängeranleitung zum Schreiben der MicroSD

- **Auftrag und Änderung:** Eigenständige Anleitung von Image-Auswahl über Modell, Speicherkarte, Anpassung und Löschbestätigung bis Schreiben, vollständiger Verifikation und sicherem Entfernen erstellt. In README, Arbeitsanweisung, Roadmap sowie technischer Dokumentation verlinkt; kein Buildcode geändert.
- **Bilder:** Plätze für Original-Screenshots und Bildliste angelegt. Der vom Nutzer gepostete Dialog „Schreibe… 9 %“ ist Schritt 8 zugeordnet; die Originaldatei ist noch nicht im Repository gespeichert. Weitere Nutzer-Screenshots werden schrittweise eingebunden, ohne fehlende Bilder oder erfundene Erfolgsnachweise vorzutäuschen.
- **Tatsächlicher Schreibstand:** Nutzer hatte das Überschreiben des identifizierten Ziels mit Image 0.0.5 freigegeben. Nach Problemen mit dem automatisierten Imager-Start und der erhöhten Oberfläche wurde die Automatisierung auf Nutzerwunsch beendet. Kein autonomes Datenträgerschreiben ausgeführt; der Nutzer schreibt selbst. Der Fortschritts-Screenshot belegt einen laufenden Schreibvorgang, noch keine erfolgreiche Verifikation oder Pi-Installation.
- **Versionen und Quellstand:** Dokumentationsstand 0.0.6 im Arbeitsbaum auf `feature/raspi-image`, Git-Basis `805c9a8`. Bereits gebautes Image 0.0.5 bleibt unverändert. Kein neues Image, Release, Tag, Push oder Merge erstellt; auch der manuelle Schreibvorgang wird durch diese Arbeit nicht erneut gestartet.
- **Prüfungen und offen:** 14 Markdown-Dateien ohne Lint-Befund, 189 lokale Verweise samt Ankern und bestehende Diagramme/Beispiele erfolgreich geprüft; Git-Diff ohne Formatfehler. Details in [Abschnitt 12 des Prüfplans](docs/TEST_PLAN.md#12-anleitung-für-das-schreiben-der-microsd). Original-Bilddateien, Fertig-/Prüfmeldung, erster Boot, tatsächliches Modell/RAM und SSH bleiben offen. Vor späterer Bildintegration die noch fehlende Dokumentationsausnahme für reine Anleitungsbilder im Buildfilter ergänzen und prüfen.

## 19.12.2026 · 23:39 CET (UTC+01:00) · Version 0.0.5 · Erstes Grundsystem-Testimage lokal gebaut

- **Auftrag und Hardware:** Erste Image-Schritte freigegeben. Nutzer bestätigt Pi am Arbeitsplatz (als Pi 4 mit Angabe „2018“ bezeichnet), 32-GB-MicroSD, LAN, HDMI-Monitor und USB-Tastatur. Tatsächliches Modell/Revision und RAM werden erst nach Boot ausgelesen; die 2-GB-Referenz ist kein Messwert.
- **Umsetzung:** Feste Raspberry-Pi-OS-Lite-ARM64-Basis vom 18.12.2026 mit Download-/Rohimageprüfsummen, Buildwerkzeug für reine Image-Dateibearbeitung, Buildmarker und lesendes Diagnose-Skript, Windows-Imager-Manifest, Änderungsklassifikation und Branch-Testworkflow angelegt. .build/.cache/.local und Entwicklungs-Caches von Git ausgeschlossen. Keine JellyBox-App oder InfoBox integriert.
- **Quellstand und Artefakt:** Branch `feature/raspi-image`, Git-Basis `805c9a8`, nicht committierter Quellstand. Image mit eingefrorenem Quellfingerabdruck `c4940cddaef6…` in `.build/bootstrap-0.0.5/`, rund 697 MiB komprimiert. Das vollständige Quellmanifest gehört zum Artefakt; die anschließend ergänzte Ergebnisdokumentation und LF-Regeln sind darin noch nicht enthalten. Eingebettete Dateien unverändert. Details in [Image-Build und Einrichtung](docs/IMAGE_BUILD.md).
- **Prüfungen:** 6 Werkzeugtests erfolgreich, reale Basisprüfsummen und Bootlayout geprüft, eingebettete Dateien zurückgelesen, Artefaktprüfsummen unabhängig bestätigt. Vollständige lesende XZ-Rückprüfung stimmt bei Rohgröße/SHA256 mit dem Buildnachweis überein. Windows-Manifest positiv/negativ funktional geprüft, Shell-/PowerShell-Syntax und Workflow-YAML geprüft. 12 Markdown-Dateien, 177 lokale Verweise, Diagramme und Beispiele ohne Befund. Ergebnis und offene Nachweise in [Abschnitt 11 des Prüfplans](docs/TEST_PLAN.md#11-erster-grundsystem-image-build).
- **Installation und offen:** Nutzer bestätigt angeschlossene MicroSD; rein lesende Windows-Inventur erkennt vorhandene LibreELEC-Installation. Karte unverändert, Löschfreigabe noch nicht erteilt; konkrete Laufwerkskennung vor Schreiben erneut prüfen. Kein Pi-Boot/SSH-Zugriff, kein GitHub-Lauf und kein Push/Merge/Release. Boot, Modell/RAM, SSH und Neustart nach freigegebenem Schreiben prüfen. Branch-Artefaktupload und Main-Release-Workflow bleiben offen. M0/M5 nicht abgeschlossen.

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
