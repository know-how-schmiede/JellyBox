# Arbeitsanweisung für Codex · JellyBox

Gültig für das gesamte Repository. Aktuelle Projektversion und Versionsregeln: [version.md](version.md). Dieses Dokument ist die verbindliche Arbeitsanweisung für Codex; die [Roadmap](ROADMAP.md) bestimmt Reihenfolge und Abschlusskriterien.

## 1. Vor jeder Arbeit

1. Nutzerauftrag, `git status --short` und vorhandene Änderungen prüfen. Fremde oder nicht zugeordnete Änderungen erhalten.
2. [README](README.md), [version.md](version.md), [Roadmap](ROADMAP.md), neueste Einträge in [Timeline.md](Timeline.md) und die betroffenen Fachdokumente lesen. Für Oberfläche den [Designguide](DESIGNGUIDE.md), für Pi-Zugriff die [Entwicklungsanleitung](docs/DEVELOPMENT.md) beachten.
3. Beauftragten Umfang und tatsächlichen Implementierungsstand unterscheiden. Ein Dokumentationsauftrag startet weder M0 noch eine Installation. Offene Punkte aus der Timeline übernehmen.
4. Fehlende Angaben nur erfragen, wenn sie für den nächsten Schritt erforderlich sind. Bereits bestätigte Entscheidungen weiterverwenden; Geräte, Ziele und Ergebnisse nicht erfinden.

## 2. Projektgrenzen und Architektur

- JellyBox ist ein Jellyfin-Client für Raspberry Pi 4 Model B mit 2 GB RAM und Raspberry Pi OS Lite 64 Bit. Die deutsche TV-Oberfläche folgt dem Designguide; vorhandene Projektgrafiken erhalten.
- Tatsächlich vorhandenes Testgerät: Laut Nutzer Pi 4 mit Angabe „2018“, 32-GB-MicroSD, LAN, HDMI-Bildschirm und USB-Tastatur; Diagnose Raspberry Pi 4 Model B Rev. 1.5, aarch64 und 1,8 GiB OS-sichtbares RAM. Nominelle 2-GB-Referenz vom OS-RAM unterscheiden. Grundsystem-Buildmarker 0.0.9 und SSH nach Neustart belegt; M0-/Testprozess-RSS ist kein vollständiges Grafik-/Videobudget. H1-Bildtests am Monitor ohne Lautsprecher einschließlich 30-Minuten-Lauf vom Nutzer bestätigt; hörbarer HDMI-Ton inzwischen am Samsung-TV bestätigt, detaillierte A/V-Prüfung offen.
- Rust mit Cargo, zunächst ein Paket `jellybox`. Hardwareunabhängige Anwendungs-, Eingabe- und Wiedergabelogik von Pi-, CEC-, Player- und Netzwerkadaptern trennen.
- M0 ist eine Textdemo mit fiktiven Daten und simulierter Eingabe. Für M0 keine Grafik-/Videobibliothek und keinen echten Jellyfin-Server verwenden.
- Nativ auf dem bestätigten Entwicklungs-Pi bauen und testen. Windows/VS Code dient Quelltextbearbeitung, Git und SSH/SCP-Steuerung. LXC- und Windows-Laufzeittests sind verschoben.
- WLAN und M2/Jellyfin wurden auf Nutzerwunsch vorgezogen. Nutzer bestätigt inzwischen etwa 45 Minuten WLAN-Streaming am direkt angeschlossenen TV (HDMI3), anfangs kurze Aussetzer, später störungsfrei. CEC-Bedienung trotz aktivierter TV-Funktion ohne Wirkung; Live-Diagnose offen und unabhängig von M2. Pi zuletzt wieder am Monitor; SSH ausschließlich über WLAN nach physischem LAN-Abziehen nachgewiesen. Geräteadressen nur lokal speichern. M1-Restprüfungen nicht als bestanden markieren. WLAN-Geheimnisse ausschließlich vom Nutzer bei NetworkManager eingeben lassen; Jellyfin-Anmeldung bevorzugt per Quick Connect, Sitzung außerhalb von Git und Releases halten.
- Always On ist der Standard. Full Shutdown bleibt bis zum extern bestätigten Halt, unabhängigen Wiederanlauf und bestandenen Sicherheitsprüfungen gesperrt. Details im [PowerManager-Konzept](docs/POWER_MANAGER.md).
- Ausdrücklich beauftragtes manuelles Menü-Herunterfahren und aktuelle LAN-/WLAN-IP-Adressen in der Versionszeile: [Menüfunktionen](docs/MENU_SYSTEM.md). Bestätigung mit vorausgewähltem Abbrechen; keine automatische Full-Shutdown-/CEC-/Relaisfreigabe. Eng begrenzte logind-Regel erst nach konkreter Vorschau mit lokalem Nutzer-sudo installieren; keine sudo-Regel ändern. Am bestätigten Testgerät sind die Berechtigung vom Nutzer eingerichtet sowie Ausschalten und IP-Anzeige bestätigt; neuer Boot mit aktiver geprüfter App ist nachgewiesen. Bereits erfolgte Einrichtung berücksichtigen. Angenommener OS-Auftrag allein ist kein Nachweis des vollständigen Pi-Halts oder Wiederanlaufs; keine automatische Full-Shutdown-Freigabe daraus ableiten.
- MakerLab-InfoBox ist ausschließlich eine mögliche zukünftige Variante außerhalb dieses Projekts. Im Projekt JellyBox weder umsetzen noch integrieren: keine InfoBox-Profile, Playlist-Controller, Serveranbindungen, Verwaltungsoberflächen, Pakete, Images oder variantenspezifischen Tests anlegen. Diese Grenze gilt für alle Meilensteine, nicht nur M0.
- Mögliche spätere Wiederverwendung bei Architekturentscheidungen berücksichtigen, soweit dies dem aktuellen JellyBox-Bedarf entspricht: klare Modulgrenzen, neutrale Player-Ereignisse und getrennte Hardwareadapter. Keine zusätzlichen Abstraktionen, Erweiterungspunkte, Abhängigkeiten oder Konfigurationsschalter ausschließlich für InfoBox implementieren. InfoBox-Ideen bleiben unverbindlicher Ausblick und erzeugen keine JellyBox-Aufgaben oder Abnahmekriterien.
- JellyBox ist kein Autodesk-Fusion-Add-in. Bei einem später ausdrücklich beauftragten Fusion-Add-in gelten die vom Nutzer vorgegebenen gesonderten Regeln zu Menü, Icon, Version, Zielpfad, Kopierfreigabe und Abnahme; JellyBox-Entscheidungen nicht als Fusion-Vorgaben übertragen.

## 3. Umsetzung und Versionierung

Die fünf beauftragten [GUI-Verbesserungen](docs/GUI_IMPROVEMENTS.md) sind mit je eigenem lokalen Commit umgesetzt; Gesamtstand auf dem Pi aktiviert, gemeinsame Nutzersichtprüfung offen. CEC ausdrücklich zurückgestellt. Dieser frühere Auftrag enthielt keine Posterintegration. Der neue ausdrückliche Auftrag ergänzt wählbare Liste, Poster und Posterkarten, Spalten- und Seitengrößen sowie Einstellungen mit eigener Hilfeseite; siehe [Bibliotheksansichten](docs/LIBRARY_VIEWS.md).

1. Eine zusammenhängende beauftragte Änderung umsetzen und betroffene Dokumentation gleichzeitig pflegen. Vorhandene Lösungen und Konventionen bevorzugen.
2. Die Projektversion ausschließlich in [version.md](version.md) festlegen. Andere Dokumente verlinken den aktuellen Stand; Timeline und Testprotokolle halten die zum Ereignis gehörende konkrete Version dauerhaft fest.
3. Versionsfortschreibung nach den dortigen Regeln mit `tools/project_version.py prepare` durchführen. Keine eigenständige Versionsnummer in Cargo, App-Code oder UI pflegen. Der Einstieg `tools/cargo.py` prüft Cargo/Lockdatei vor Cargo; `build.rs` prüft zusätzlich. Anleitung und Grenzen in [M0](docs/M0.md).
4. Änderungen mit Grund, Version, Quellstand, Prüfergebnissen und offenen Punkten in [Timeline.md](Timeline.md) erfassen. Roadmap-Status nur anhand nachgewiesener Abschlusskriterien ändern.
5. Historische Protokolle nicht auf die neue Version umschreiben. Geplante Automatik, implementierte Funktion, bestandener Test und tatsächlich installierte Version ausdrücklich unterscheiden.

## 4. Prüfungen und Gerätezugriff

- Bei Dokumentationsänderungen lokale Links und Anker, Markdown-Struktur, widersprüchliche Vorgaben und `git diff --check` prüfen. Geänderte Beispiele und Diagramme passend validieren.
- Ab vorhandenem Rust-Projekt auf dem Pi mindestens `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets` sowie die betroffene Demo/Funktion prüfen. Versionsabfrage und Startprotokoll mit `version.md` vergleichen.
- Ergebnisse mit den IDs des [Prüfplans](docs/TEST_PLAN.md) erfassen. Nicht ausgeführte, fehlgeschlagene oder blockierte Prüfungen entsprechend benennen; keine Abnahme aus einem Dienststart ableiten.
- Bei Änderungen am optionalen Grafikpfad alle Rust-Quellen formatprüfen, zusätzlich Clippy und Tests nativ mit `--features gui` sowie den betroffenen realen Menü-/Playerablauf prüfen; Anleitung und Grenzen in [M1](docs/M1.md). Bestätigte 1080p-/USB-Abnahme nicht als Ton-, CEC-, Playerleisten- oder vollständige TV-Layoutabnahme übertragen.
- Vor erstem Pi-Zugriff Identität, Zugang, Host-Fingerprint, Projekt-/Installationspfade und Dienst klären. Bestätigte Gerätedaten lokal außerhalb von Git halten; keine Zugangsdaten, privaten Schlüssel oder Sitzungsdaten dokumentieren.
- Nach eingerichteter und bestätigter Testumgebung sind Routineübertragungen, Builds, Tests und Dienstwechsel im beauftragten Ablauf nach [Entwicklungsanleitung](docs/DEVELOPMENT.md) möglich. Quellstand, konkrete Version und Ziel vorab anzeigen; getrennt vorbereiten, aktive Version schützen und Rückkehr prüfen.
- JellyBox läuft inzwischen als Benutzerdienst `jellybox.service` mit `systemctl --user`; Autostart über aktivierten Benutzerverwalter nachgewiesen. Manuelle Hardwaretests beginnen mit geordnetem Dienststopp und enden mit erneutem Start des bestätigten Diensts. Aktivierung und Rückkehr über [install_user_service.py](tools/install_user_service.py); lokale Pfade und tatsächlichen Kandidaten weiter aus der ausgeschlossenen Gerätekonfiguration lesen. M0 und frühere Artefakte erhalten.
- M1-CEC-Eingabe nutzt den Kernel-RC-/evdev-Pfad nach begrenzter Hintergrund-Anmeldung mit `cec-ctl`. Genau ein Eingabepfad pro CEC-Taste; USB bleibt verfügbar. H2/CEC03 benötigen tatsächliche Fernbedienungsbeobachtung. Daraus keine P2-/TV-Wake-/Standby-Abnahme ableiten; Details in [HDMI-CEC](docs/HDMI_CEC.md#7-implementierter-m1-eingabepfad).
- SD-Neubeschreiben, OS-Neuinstallation, SSH-Änderungen und Veröffentlichung sind gesonderte Aktionen. Bild, Ton und CEC benötigen tatsächliche Gerätebeobachtung und die vorgesehenen Nutzerabnahmen.

## 5. Abschluss eines Arbeitspakets

- Betroffene Dokumente, Versionszuordnung, Timeline und Prüfplan konsistent; Roadmap mit verbleibenden Abhängigkeiten aktualisiert.
- Tatsächliche Prüfungen und ihr Ergebnis dokumentiert. Ohne App-Code keine App-Abnahme, ohne Gerätezugriff keine Installationsbehauptung.
- Dem Nutzer Ergebnis, Prüfungen und wesentliche offene Punkte knapp melden. Commits, Push, Releases oder Installationen nur im beauftragten Umfang ausführen.

## 6. Branches, Image-Versuche und Releases

- Die ersten Image-Versuche liefen auf `feature/raspi-image`. Der vereinbarte lokale Wechsel wurde nach dem ersten GUI-Commit ausgeführt: Branch in `dev` umbenannt, `main` regulär mit erhaltener Historie integriert, anschließend auf `dev` gewechselt und per Fast-forward an den integrierten Main-Stand angeglichen. Weitere Entwicklung auf `dev`; kein Reset, Force-Push oder Branch-Ersatz von `main`. Remote-Push und Veröffentlichungen bleiben gesonderte Aktionen. Nachweise in [Entwicklungsanleitung](docs/DEVELOPMENT.md#vereinbarter-wechsel-auf-dev) und Timeline.
- `main` erhält geprüfte Entwicklungsstände per Pull Request/Merge; seine Historie erhalten. Der vereinbarte nächste Merge übernimmt den aktuellen Entwicklungsstand samt nachgewiesenem Pi-Betrieb. Offene Main-Release-Automatik, vollständige Image-Abnahme und M1–M5 bleiben eigenständige Aufgaben. `main` nicht durch Branch-Umbenennung, Reset oder Force-Push ersetzen. Branch-Pushes liefern Testartefakte; der Testworkflow unterstützt während des Übergangs `feature/raspi-image` und `dev`.
- Auf `main` nur bei Änderungen an Anwendung, Laufzeitressourcen, Abhängigkeiten oder Build-/Image-/Release-Verfahren automatisch ein Release nach erfolgreichen Builds/Prüfungen erstellen. Reine Dokumentationsänderungen erzeugen weder Release noch Tag und benötigen keinen Image-Build. Gemischte Pushes mit Dokumentation und release-relevanten Änderungen durchlaufen den Release-Ablauf; maßgeblich sind alle Änderungen des Pushes, nicht nur dessen letzter Commit.
- Versionsfortschreibung und Timeline-Pflege bleiben nach `version.md` auch für Dokumentation bestehen, lösen allein aber kein Release aus. Für jeden release-relevanten neuen Main-Stand eine neue Projektversion vorbereiten; Release-Tag `v<Projektversion>`, App, Image und Quellstand müssen zusammenpassen. Ein unveränderter Wiederholungslauf erzeugt kein zweites Release und verändert kein vorhandenes Release.
- Image, Prüfsummen, Versions-/Buildnachweis und Hinweise zum tatsächlichen Testumfang zum Release bereitstellen. Die Pipeline darf keine Versions-/Timeline-Commits zurück nach `main` schreiben oder sich selbst erneut auslösen. Veröffentlichung muss an den auslösenden Commit gebunden sein.
- Lokal die letzten **vier erfolgreichen Testimages** aufbewahren. Nach erfolgreichem Neubau im direkten Unterordner von `.build/` ältere erkannte JellyBox-Image-Dateien automatisch löschen; ein fehlgeschlagener Build darf keine Bereinigung auslösen. Neu erstelltes Image schützen, Quellenarchive und kleine Buildnachweise erhalten. Unbekannte, beschädigte oder verlinkte Dateien nicht löschen. Einzelheiten und Vorschau im [Image-Build](docs/IMAGE_BUILD.md#lokale-aufbewahrung-und-wiederherstellung). Keine pauschale Löschung von `.build/` oder `.cache/`.
- Ein erstes Grundsystem-Image und der Branch-Testworkflow sind lokal vorbereitet; siehe [Image-Build und Einrichtung](docs/IMAGE_BUILD.md). Grundsystem-Buildmarker 0.0.9 ist remote belegt. Nutzer akzeptiert das Konsolenbild bei vollständiger Breite und verbleibendem oberen/unteren Beschnitt; weitere Bildkorrektur dafür nicht anfordern. Entwicklungszugang einschließlich SSH-Schlüsselanmeldung nach Neustart, Rust-Werkzeuge und Arbeitsziele ist nachgewiesen. M0 ist als separates Terminalprogramm nativ geprüft; kein Dienst/GUI-/Hardwaretest daraus ableiten. Privilegierte Systemaktionen benötigen weiterhin die lokale sudo-Eingabe des Nutzers. Kein GitHub-Lauf nachgewiesen; Main-Release-Ablauf offen, Branch-Testworkflow veröffentlicht keine Releases. Nachweise in [Prüfplan](docs/TEST_PLAN.md#23-neustartnachweis-und-native-m0-textdemo).

## 7. Zuständigkeit der Dokumente

| Datei | Inhalt |
| --- | --- |
| [version.md](version.md) | Einzige Quelle der aktuellen Projektversion; Regeln für Dokumentation, Build und App |
| [ROADMAP.md](ROADMAP.md) | Verbindliche Meilensteine, Abhängigkeiten, Status und nächste Schritte |
| [Timeline.md](Timeline.md) | Chronologische Änderungen, konkrete Versionen, Prüfungen und Installationen |
| [README.md](README.md) | Projekteinstieg, Funktionsumfang und Verweise auf die Planung |
| [DESIGNGUIDE.md](DESIGNGUIDE.md) | Oberfläche, Fokus, Bedienung und visuelle Abnahme |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | Pi-Einrichtung, Entwicklungszugriff, Build- und Updateverfahren |
| [docs/SD_KARTE_SCHREIBEN.md](docs/SD_KARTE_SCHREIBEN.md) | Anfängeranleitung für das Schreiben der MicroSD; bereitgestellte Original-Screenshots schrittweise ergänzen |
| [docs/TEST_PLAN.md](docs/TEST_PLAN.md) | Prüffälle, Ergebnisse und offene Abnahmen |
| [docs/M1.md](docs/M1.md) | Optionales lokales Grafikmenü, USB-Bedienung, Build und Grenzen des Hardwareplayer-Kandidaten |
| [PowerManager](docs/POWER_MANAGER.md), [HDMI-CEC](docs/HDMI_CEC.md), [Tasmota](docs/TASMOTA_INTEGRATION.md) | Fachliche Verträge, Adapter und Sicherheitskriterien |
