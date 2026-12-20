# JellyBox · zentrale Projektversion

Projektversion: `0.0.11`

Stand: 20.12.2026. Status: Nutzer bestätigt Benutzeranlage, Herunterfahren und erneutes Hochfahren; drei neue Fotos zeigen lokale Anmeldung und Netzwerktests. LAN ohne Kabel-Link/IP, WLAN deaktiviert, Namensauflösung fehlgeschlagen. Nächster Schritt ist LAN-Verbindung, danach Gerätediagnose und bestätigter SSH-Zugang. Kein neues Image gebaut; Full-HD-Artefakt 0.0.9 vorhanden, bisheriger Schreibstand 0.0.5 noch nicht per Buildmarker geprüft. Modell/RAM und weitere Geräteabnahmen offen. Keine JellyBox-App und kein Release.

## Verbindliche Quelle

Diese Datei ist die einzige redaktionell gepflegte Quelle der aktuellen JellyBox-Projektversion. Die Zeile `Projektversion:` kommt genau einmal am Zeilenanfang vor; ihr Wert steht in Backticks und hat die Form `MAJOR.MINOR.PATCH` ohne Präfix. Künftige Werkzeuge lesen genau diese Zeile und brechen bei fehlendem, mehrfachem oder ungültigem Wert ab.

Die Projektversion gilt gemeinsam für Quelltext, Dokumentation und die daraus gebaute App. Die Nummer allein bedeutet weder Funktionsfertigstellung noch Veröffentlichung. Zusätzlich immer Git-/Quellstand, Prüfstatus und tatsächlichen Installationsstand zuordnen. Der erste abgeschlossene M0-App-Stand ist mit `0.1.0` geplant; dies ist eine Zielversion, keine vorhandene App.

## Versionsfortschreibung

- **Patch:** Ein neues abgeschlossenes Änderungspaket, einschließlich reiner Dokumentationsänderungen, erhöht die Patchnummer.
- **Minor:** Eine bewusst abgeschlossene neue Funktionsetappe, etwa die erste M0-App, erhöht Minor und setzt Patch auf null.
- **Major:** Eine bewusst beschlossene inkompatible Änderung einer freigegebenen Schnittstelle oder eines Datenformats erhöht Major und setzt Minor/Patch auf null. Vor `1.0.0` solche Änderungen samt Migration ausdrücklich dokumentieren.
- Wiederholung desselben Builds, Tests oder Transfers sowie Korrekturen am selben noch offenen Änderungspaket erzeugen keine weitere Version. Neuer Versuch und Ergebnis werden separat protokolliert.
- Abgeschlossene oder ausgelieferte Stände nicht nachträglich unter derselben Nummer durch andere Inhalte ersetzen. Git-/Quellstand kennzeichnet auch nicht committierte Kandidaten eindeutig.
- Der eigene Versions-/Timeline-Eintrag löst keine weitere Erhöhung aus. Bis zur M0-Automatik führt Codex die Fortschreibung als zusammengehörige Änderung manuell aus.

## Version und automatische Main-Releases

Vereinbart ist ein automatisches GitHub-Release nach erfolgreichem Build und Prüfungen für release-relevante Pushes auf `main`: Änderungen an Anwendung, Laufzeitressourcen, Abhängigkeiten oder Build-/Image-/Release-Verfahren. Reine Dokumentationsänderungen erzeugen weder Release noch Tag; auch eine alleinige Fortschreibung dieser Datei und der Timeline löst keine Veröffentlichung aus. Bei gemischten Pushes gelten die enthaltenen release-relevanten Änderungen. Die gesamte Änderung des Pushes wird bewertet, nicht nur der letzte Commit.

Die Automatik wird mit den Image-Versuchen im Branch `feature/raspi-image` entwickelt; sie ist noch nicht aktiv. Versionsfortschreibung einschließlich Dokumentationsständen und Release-Veröffentlichung sind getrennte Schritte: Nicht jede Projektversion erhält einen Release-Tag. Der neue release-relevante Main-Stand muss bereits eine neue, konsistente Projektversion mit Timeline-Eintrag enthalten. Die geplante lokale Versionsautomatik bereitet dies vor dem Push vor; ein gewöhnlicher CI-Build erhöht keine Version und schreibt keine Änderungen zurück ins Repository.

Release-Tag: `v<Projektversion>`. Der Tag bezeichnet genau den auslösenden Commit; Image und App verwenden dieselbe Projektversion plus Buildkennung. Ein vorhandener Tag mit anderem Quellstand ist ein Fehler, kein Anlass zum Überschreiben. Wiederholungen für denselben unveränderten Stand erzeugen kein zusätzliches Release. Branch-Testartefakte verwenden Version und Commit als Kennung und sind keine regulären Releases. Details im [Branch-/Release-Ablauf](docs/DEVELOPMENT.md#7-branches-und-automatische-releases).

## Verwendung in Dokumentation und Timeline

Alle lebenden Projektdokumente verlinken auf diese Datei für die aktuelle Version. Keine unabhängig gepflegten Kopfzeilen mit einer zweiten aktuellen Versionsnummer anlegen. Datumsangaben bleiben zulässig und kennzeichnen den Bearbeitungsstand.

[Timeline.md](Timeline.md) und Testprotokolle enthalten dagegen die konkrete Version des jeweiligen Ereignisses. Alte Ereignisse behalten ihre ursprüngliche Version oder Kennzeichnung als unversionierter Planungsstand. Zu jeder abgeschlossenen Änderung gehören Datum/Uhrzeit mit Zeitzone, Grund, Quellstand, Prüfungen, Übertragung/Installation und offene Nachtests. Die [Roadmap](ROADMAP.md) beschreibt Ziele und keine bereits installierten Versionen.

## Verwendung in Build und App ab M0

**Verbindlich geplant, noch nicht implementiert:**

1. Ein gemeinsames Versionswerkzeug liest diese Datei und synchronisiert das `package.version` des zukünftigen einzelnen `Cargo.toml` und den betroffenen eigenen Paketeintrag in `Cargo.lock`. Cargo ist ein abgeleiteter Verbraucher, keine zweite redaktionelle Quelle.
2. Ein schreibfreier Prüfmodus vergleicht Versionsdatei, Cargo und Lockdatei. Build- und Paketierungsablauf müssen bei fehlender Quelle, ungültigem Wert oder Abweichung abbrechen. Keine stillen Ersatzwerte oder automatische Erhöhung während eines gewöhnlichen Builds.
3. Die App übernimmt die geprüfte Cargo-Version zur Compilezeit über `env!("CARGO_PKG_VERSION")` in eine gemeinsame Versionskonstante. `jellybox --version`, Startprotokoll und später die Diagnose-/Infoansicht verwenden diese Konstante; sichtbare Darstellung: `JellyBox – Version <Projektversion>`.
4. App-Version in die Binärdatei einbetten, nicht bei jedem Start aus einer lokal veränderbaren Markdown-Datei lesen. Ein ausgeliefertes Programm muss seine eigene gebaute Version auch ohne Repository korrekt melden.
5. Pakete und Images übernehmen dieselbe Projektversion plus separate Buildkennung. Änderungen, Versionsdatei, abgeleitete Cargo-Dateien und Timeline gemeinsam prüfen. Bei Fehler keine teilweise aktualisierten Dateien zurücklassen.
6. Prüfungen müssen eine absichtlich erzeugte Abweichung erkennen; eine unveränderte Wiederholung darf die Version nicht erhöhen. Beim installierten Teststand Versionsabfrage und Startprotokoll tatsächlich ausführen; UI-Anzeige später zusätzlich am Gerät abnehmen.

Die Umsetzung und Abnahme gehören zu M0 und DEV09 im [Prüfplan](docs/TEST_PLAN.md#6-entwicklungszugang-updates-und-versionierung). Aktuell gibt es weder `Cargo.toml` noch App-Binärdatei oder Versionswerkzeug. Dieser Dokumentationsstand behauptet daher keine bereits vorhandene App-Anbindung.
