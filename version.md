# JellyBox · zentrale Projektversion

Projektversion: `0.1.17`

Stand: 21.12.2026. Status: M0-Textdemo, M1-Grafikmenü mit dauerhafter KMS-Ausgabe, Playerleiste und Benutzerdienst sowie erste M2-/M3-Serveranbindung implementiert. Aktuelle Erweiterung: [wählbare Bibliotheksansichten und Anzeigeeinstellungen](docs/LIBRARY_VIEWS.md); die Korrektur des [Video-Seitenverhältnisses](docs/TEST_PLAN.md#37-video-seitenverhältnis) bleibt erhalten; die [fünf GUI-Verbesserungen](docs/GUI_IMPROVEMENTS.md) bleiben enthalten; CEC-Fernbedienung am TV auf HDMI 1 nach Quellenanmeldung bestätigt, begrenzte Anmeldung und Menü-Neuverbindung implementiert, nativ geprüft und aktiviert; GUI einschließlich Neustart vom Nutzer bestätigt. Manuelles Ausschalten und Netzwerkzeile bleiben erhalten. Anleitung und Grenzen: [M1](docs/M1.md), [M2](docs/M2.md) und [M3](docs/M3.md); tatsächliche Build-, Geräte- und Installationsstände im [Prüfplan](docs/TEST_PLAN.md). Versions-/Timeline-Werkzeug synchronisiert Cargo aus dieser Datei; Buildprüfung über tools/cargo.py. Grundsystem-Buildmarker bleibt 0.0.9. Hörbarer HDMI-Ton und etwa 45 Minuten WLAN-Streaming am TV sind vom Nutzer bestätigt; anfängliche Aussetzer, detaillierte A/V-Prüfung und CEC-Abnahme bleiben offen. Manueller Menü-Shutdown und automatischer Full-Shutdown-Modus bleiben getrennt.

## Verbindliche Quelle

Diese Datei ist die einzige redaktionell gepflegte Quelle der aktuellen JellyBox-Projektversion. Die Zeile `Projektversion:` kommt genau einmal am Zeilenanfang vor; ihr Wert steht in Backticks und hat die Form `MAJOR.MINOR.PATCH` ohne Präfix. Künftige Werkzeuge lesen genau diese Zeile und brechen bei fehlendem, mehrfachem oder ungültigem Wert ab.

Die Projektversion gilt gemeinsam für Quelltext, Dokumentation und die daraus gebaute App. Die Nummer allein bedeutet weder Funktionsfertigstellung noch Veröffentlichung. Zusätzlich immer Git-/Quellstand, Prüfstatus und tatsächlichen Installationsstand zuordnen. Der erste M0-App-Stand ist eine Textdemo; spätere Grafik-, Server- und Hardwarefunktionen bleiben getrennte Meilensteine.

## Versionsfortschreibung

- **Patch:** Ein neues abgeschlossenes Änderungspaket, einschließlich reiner Dokumentationsänderungen, erhöht die Patchnummer.
- **Minor:** Eine bewusst abgeschlossene neue Funktionsetappe, etwa die erste M0-App, erhöht Minor und setzt Patch auf null.
- **Major:** Eine bewusst beschlossene inkompatible Änderung einer freigegebenen Schnittstelle oder eines Datenformats erhöht Major und setzt Minor/Patch auf null. Vor `1.0.0` solche Änderungen samt Migration ausdrücklich dokumentieren.
- Wiederholung desselben Builds, Tests oder Transfers sowie Korrekturen am selben noch offenen Änderungspaket erzeugen keine weitere Version. Neuer Versuch und Ergebnis werden separat protokolliert.
- Abgeschlossene oder ausgelieferte Stände nicht nachträglich unter derselben Nummer durch andere Inhalte ersetzen. Git-/Quellstand kennzeichnet auch nicht committierte Kandidaten eindeutig.
- Der eigene Versions-/Timeline-Eintrag löst keine weitere Erhöhung aus. Das Werkzeug `tools/project_version.py prepare` führt die Fortschreibung als zusammengehörige Änderung mit ausdrücklicher Paket-ID aus; Wiederholung derselben ID erhöht nicht erneut. Anleitung: [M0-Versionspflege](docs/M0.md#version-und-timeline-vorbereiten).

## Version und automatische Main-Releases

Vereinbart ist ein automatisches GitHub-Release nach erfolgreichem Build und Prüfungen für release-relevante Pushes auf `main`: Änderungen an Anwendung, Laufzeitressourcen, Abhängigkeiten oder Build-/Image-/Release-Verfahren. Reine Dokumentationsänderungen erzeugen weder Release noch Tag; auch eine alleinige Fortschreibung dieser Datei und der Timeline löst keine Veröffentlichung aus. Bei gemischten Pushes gelten die enthaltenen release-relevanten Änderungen. Die gesamte Änderung des Pushes wird bewertet, nicht nur der letzte Commit.

Die Release-Automatik ist noch nicht aktiv. Die Entwicklung erfolgt nach dem [ausgeführten lokalen Commit-/Merge-Ablauf](docs/DEVELOPMENT.md#vereinbarter-wechsel-auf-dev) auf `dev`. Versionsfortschreibung einschließlich Dokumentationsständen und Release-Veröffentlichung sind getrennte Schritte: Nicht jede Projektversion erhält einen Release-Tag. Der neue release-relevante Main-Stand muss bereits eine neue, konsistente Version mit Timeline-Eintrag enthalten. Das lokale Werkzeug bereitet Version und Timeline vor dem Push vor; ein gewöhnlicher CI-Build erhöht keine Version und schreibt keine Änderungen zurück ins Repository. Der aktuelle Branchplan ändert den auf dem Pi geprüften und installierten Stand nicht.

Release-Tag: `v<Projektversion>`. Der Tag bezeichnet genau den auslösenden Commit; Image und App verwenden dieselbe Projektversion plus Buildkennung. Ein vorhandener Tag mit anderem Quellstand ist ein Fehler, kein Anlass zum Überschreiben. Wiederholungen für denselben unveränderten Stand erzeugen kein zusätzliches Release. Branch-Testartefakte verwenden Version und Commit als Kennung und sind keine regulären Releases. Details im [Branch-/Release-Ablauf](docs/DEVELOPMENT.md#7-branches-und-automatische-releases).

## Verwendung in Dokumentation und Timeline

Alle lebenden Projektdokumente verlinken auf diese Datei für die aktuelle Version. Keine unabhängig gepflegten Kopfzeilen mit einer zweiten aktuellen Versionsnummer anlegen. Datumsangaben bleiben zulässig und kennzeichnen den Bearbeitungsstand.

[Timeline.md](Timeline.md) und Testprotokolle enthalten dagegen die konkrete Version des jeweiligen Ereignisses. Alte Ereignisse behalten ihre ursprüngliche Version oder Kennzeichnung als unversionierter Planungsstand. Zu jeder abgeschlossenen Änderung gehören Datum/Uhrzeit mit Zeitzone, Grund, Quellstand, Prüfungen, Übertragung/Installation und offene Nachtests. Die [Roadmap](ROADMAP.md) beschreibt Ziele und keine bereits installierten Versionen.

## Verwendung in Build und App ab M0

**In M0 implementiert; tatsächliche Prüfergebnisse im Prüfplan:**

1. `tools/project_version.py` liest diese Datei und synchronisiert `package.version` des einzelnen `Cargo.toml` und den eigenen Paketeintrag in `Cargo.lock`. Cargo ist ein abgeleiteter Verbraucher, keine zweite redaktionelle Quelle.
2. Der schreibfreie Modus `check` vergleicht Versionsdatei, Cargo und Lockdatei. Der verbindliche Einstieg `tools/cargo.py` bricht vor Cargo bei fehlender Quelle, ungültigem Wert oder Abweichung ab; `build.rs` prüft zusätzlich. Keine stillen Ersatzwerte oder automatische Erhöhung während eines gewöhnlichen Builds.
3. Die App übernimmt die geprüfte Cargo-Version zur Compilezeit über `env!("CARGO_PKG_VERSION")` in eine gemeinsame Versionskonstante. `jellybox --version`, Startprotokoll und später die Diagnose-/Infoansicht verwenden diese Konstante; sichtbare Darstellung: `JellyBox – Version <Projektversion>`.
4. App-Version in die Binärdatei einbetten, nicht bei jedem Start aus einer lokal veränderbaren Markdown-Datei lesen. Ein ausgeliefertes Programm muss seine eigene gebaute Version auch ohne Repository korrekt melden.
5. Pakete und Images übernehmen dieselbe Projektversion plus separate Buildkennung. Änderungen, Versionsdatei, abgeleitete Cargo-Dateien und Timeline gemeinsam prüfen. Bei Fehler keine teilweise aktualisierten Dateien zurücklassen.
6. Prüfungen müssen eine absichtlich erzeugte Abweichung erkennen; eine unveränderte Wiederholung darf die Version nicht erhöhen. Beim installierten Teststand Versionsabfrage und Startprotokoll tatsächlich ausführen; UI-Anzeige später zusätzlich am Gerät abnehmen.

Die Umsetzung und Abnahme gehören zu M0 und DEV09 im [Prüfplan](docs/TEST_PLAN.md#6-entwicklungszugang-updates-und-versionierung). Bedienung, Wiederholung, ausdrückliche Korrektur und Grenzen der Dateitransaktion stehen in der [M0-Anleitung](docs/M0.md). Spätere UI-Versionsanzeige und Image-/Release-Automatik bleiben separat zu prüfen.
