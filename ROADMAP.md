# JellyBox · Roadmap

Aktuelle Projektversion und Versionsregeln: [version.md](version.md). Arbeitsweise: [AGENTS.md](AGENTS.md). Nachweise und Historie: [Prüfplan](docs/TEST_PLAN.md) und [Timeline.md](Timeline.md).

Stand: 24.12.2026. M0 und H1-Bildteil sind geprüft. Das minimale Slint-Menü mit Hardwareplayer, Playerleiste und dauerhafter KMS-Ausgabe ist nativ geprüft und vom Nutzer am Monitor bestätigt; kein Konsolenbild bei normalen Übergängen. Benutzerdienst und Autostart nach Neustart funktionieren, geordneter Stopp/Positionssicherung und Rückkehr nach Fehlstart sind geprüft. Hörbarer HDMI-Ton ist am TV bestätigt. Detaillierte A/V-Synchronität, CEC und vollständige TV-Oberfläche bleiben offen. App-Versionen, Grundsystem-Buildmarker 0.0.9 und zusätzliche Pakete werden getrennt geführt; vollständige Image-/GitHub-Abnahmen fehlen weiterhin.

**Projektumfang:** MakerLab-InfoBox ist nur eine mögliche zukünftige Variante außerhalb dieses Projekts. Sie wird in JellyBox weder umgesetzt noch integriert und gehört zu keinem M- oder P-Meilenstein. Ihre möglichen Anforderungen dürfen bei sinnvollen Modulgrenzen mitbedacht werden; daraus entstehen keine zusätzlichen Implementierungen, Abhängigkeiten oder Abnahmekriterien.

## Status und Reihenfolge

Aktuelle Priorität: neuer SD-Kartenstart und Geräteabnahme mit dem
[Release v0.1.52](https://github.com/know-how-schmiede/JellyBox/releases/tag/v0.1.52). Der am 25.12.2026 bis 0.1.51 bestätigte
Entwicklungsstand ist über [PR 7](https://github.com/know-how-schmiede/JellyBox/pull/7) regulär nach Main übernommen;
ARM64-/Image- und lokale Download-/Quellen-/Rohimageprüfung sind bestanden.
GUI-Runde und CEC-Korrektur sind enthalten; der bestehende Pi bleibt unverändert
0.1.50. [Release-Prüfstand](docs/TEST_PLAN.md#61-main-image-nach-gui-und-cec-bestätigung).
Neuer SD-Erststart, Wiederanlauf, detaillierte GUI-/TV-/CEC-/A/V-/P2-Abnahmen und
unabhängiger technischer Bootnachweis bleiben getrennt.

Der Nutzer bestätigt am 24.12.2026 die erfolgreiche Installation des veröffentlichten
Images 0.1.38. README und Installation sind für Einsteiger überarbeitet;
technische Informationen stehen in der [Projektübersicht](docs/PROJECT_STATUS.md).
Neun neue GUI-Punkte aus BUGFIXIG.md sind als [vier Designkonzepte](docs/concepts/gui-round2/README.md) mit Bedienplan vorbereitet. Die Konzepte sind am 24.12.2026 ausdrücklich freigegeben, einschließlich Icons für alle sieben Hauptmenüpunkte. Die neun Einzelumsetzungen sind mit eigenen Versionen und Commits auf dev umgesetzt, nativ geprüft und zu GitHub gepusht. [Einzelnachweise und offene TV-Abnahme](docs/TEST_PLAN.md#59-neun-freigegebene-gui-verbesserungen). Der Gesamtstand ist inzwischen mit dem CEC-Fix als 0.1.50 aktiviert und grundsätzlich bedienbar bestätigt; die detaillierte GUI-Geräteabnahme bleibt offen. [Dokumentationsnachweis](docs/TEST_PLAN.md#57-einsteiger-dokumentation-und-installationsrückmeldung).


Die drei neuen GUI-Punkte sind einzeln umgesetzt und nativ geprüft:
[Startseite](docs/HOME_SCREEN.md), [Bildlaufleisten](docs/SCROLLBARS.md) und
[Einstellungsstruktur](docs/SETTINGS_MENU.md). Beide Konzepte wurden ausdrücklich
freigegeben. Gemeinsame TV-/Serverabnahme bleibt gesondert offen. Der zusätzlich
beauftragte Main-Merge und das [neue Image-Release](https://github.com/know-how-schmiede/JellyBox/releases/tag/v0.1.38) sind einschließlich
ARM64-/Image- und lokaler Downloadprüfung abgeschlossen;
[Prüfstand](docs/TEST_PLAN.md#56-main-release-mit-aktuellem-dev-stand).
Der bisherige Gesamtstand ist auf dem bestätigten Entwicklungs-Pi aktiviert;
[Prüfplan](docs/TEST_PLAN.md#55-gegliederte-einstellungen).

**Aktueller Prüfstand:** Der Nutzer bestätigt für das neue Testimage 0.1.33,
dass Abschalten direkt nach dem Hochfahren funktioniert. Die Imagekorrektur ohne
SSH-Nacharbeit ist im grundlegenden Geräteablauf bestätigt. Anschließender
manueller Wiederanlauf und Autostart nach diesem Halt bleiben unbestätigt;
[Prüfplan](docs/TEST_PLAN.md#52-ausschalten-direkt-im-frischen-image).
Der neue Image-/Release-Auftrag ist keine zusätzliche Geräteabnahme. Automatischer
Full Shutdown bleibt gesperrt; weitere GUI-Wünsche bleiben eigene Folgeaufträge.

**Neue verbindliche Qualitätsanforderung:** [Zuverlässigkeit und Wiederherstellung](docs/RELIABILITY.md)
für CEC sowie Update-/Prüfabläufe. Zeitüberschreitungen als wiederherstellbare
Zustände behandeln, unbestätigte schreibende Aktionen abgleichen und die
Fehlerfälle im Prüfplan nachweisen. CEC-Eingabe während der Anmeldung,
ereignisbezogene Fortsetzung und gesperrte, journalisierte Updates sind implementiert,
nativ geprüft und aktiviert. Die echte Rückkehr nach unterbrochener Unit-/Link-Aktivierung
ist nachgewiesen. Ein echter Standby-Zyklus von mindestens 45 Sekunden mit
HDMI1-Rückkehr und funktionierenden Tasten ohne App-Neustart ist vom Nutzer
bestätigt. Nächster Schritt: weitere Standby-/Quellenwechseltests, Kabelwiederkehr
sowie die neue Pfeilbedienung und Kapitelmarken abnehmen. Nutzer bestätigt für
0.1.23 zusätzlich TV-Steuerung nach Pi-Neustart, Spulen und Kapitel vor/zurück.
Die [Überarbeitung der Playerpfeile](docs/PLAYBACK_SEEKING.md) ist als nächster
beauftragter Schritt implementiert, nativ geprüft und aktiviert. Nutzer bestätigt die
grundsätzliche Funktion der 0.1.24, meldet aber den störenden Hintergrund bei
Sprüngen. Aktuelle Überarbeitung nativ geprüft und aktiviert: Loslassen steuert den Sprung,
Hoch wählt das nächste Kapitel und der Bildwechsel bleibt im Player; [Prüfstand](docs/TEST_PLAN.md#47-loslassen-und-stabiles-bild-beim-sprung).
Die [Bewertung eines festen Image-Nutzers](docs/IMAGE_USER.md) ist dokumentiert;
die beauftragte Folgeumsetzung auf `dev` ist Bestandteil des aktuellen Image-Auftrags. Stromausfall und die
vollständige automatische Wiederherstellung an beliebigen TVs bleiben offen.
[Prüfstand](docs/TEST_PLAN.md#45-fortsetzbare-updates-und-cec-wiederherstellung).

**Vorherige Nutzerpriorität, erster Downloadversuch ausgeführt:** Das vollständige
SD-Image aus `main` auf GitHub bauen und als Testrelease herunterladen. Manueller
Action-Start und Build bei Release-Veröffentlichung sind der erste Umfang;
automatische Tags bei Main-Pushes bleiben ein späterer Schritt. Der neue
[Image-Ablauf](docs/IMAGE_BUILD.md) zieht den Verteilungstest vor, ohne M4 oder M5
vorzeitig abzunehmen. Zweiter Pi einschließlich Erststart und Neustart bleibt offen.

Der erste Gerätetest des vollständigen Images hat fehlende SSH-Hostschlüssel und
eine unvollständige Einrichtung des normalen Benutzers gezeigt. Der
[Erststart-Bugfix](docs/TEST_PLAN.md#40-image-erststart-bugfix) wurde als neues Image
geliefert und vom Nutzer erneut geschrieben. Die damals vorhandene Installation
wurde nicht repariert.

**Aktueller Prüfstand:** Die Startdiagnose zeigt übersprungene CEC-Anmeldung; nach freigegebener einmaliger Anmeldung bestätigt der Nutzer wieder Tastenfunktion. [Prüfstand](docs/TEST_PLAN.md#43-cec-tastenausfall-nach-tv-standby). Die Robustheitskorrektur ist nativ geprüft und aktiviert. Unter 0.1.23 bestätigt der Nutzer einen Standby-Zyklus, TV-Steuerung nach Pi-Neustart sowie Spulen und Kapitel vor/zurück. Neue Pfeilbedienung und Kapitelmarken erhalten eine eigene Prüfung; kein M1-/P2-Abschluss.

**Nächste Nutzerprüfung:** [Schnelles Vor-/Zurückspulen und Jellyfin-Kapitel](docs/PLAYBACK_SEEKING.md) sind implementiert, nativ geprüft und aktiviert. Die neue Loslassbedienung, Hoch vorwärts und das gehaltene Bild bei Sprüngen am TV prüfen. Die bisherige Spul-/Kapitelbedienung und ein Standby-Zyklus sind unter 0.1.23 bestätigt. Die frühere Korrektur des CEC-Nachweises gilt weiter: Erst nach Umbau und Einspielen von 0.1.20 funktionierte die Fernsteuerung von allein; zuvor nicht. Vollständige CEC-/P2- und M5-Abnahmen bleiben getrennt.

**Vorheriger Auftrag nach dem zweiten Image-Test:** Der Nutzer bestätigt den Start
von JellyBox, Serverzugriff über die manuell gesetzte Adresse und manuelles
Ausschalten nach lokaler Berechtigungseinrichtung. Beim Neustart erfolgt die erste
Serverprüfung zu früh. Der anschließende ausdrückliche Auftrag zieht jetzt
[Serververwaltung und Kopfzeile](docs/SERVER_NAVIGATION.md) vor: begrenzte
Startwiederholung, manuelle Adresse/Quick Connect in Einstellungen sowie die neue
Navigation mit Uhr. Vollständige Image-, Hardware- und M5-Abnahmen bleiben getrennt.

- **Dokumentiert:** Konzept vorhanden und dokumentarisch geprüft; noch kein Funktionsnachweis.
- **Offen:** Umsetzung oder zugehörige Prüfung fehlt.
- **Abgenommen:** Abschlusskriterien mit Ergebnissen belegt; Geräte-/Nutzerabnahmen ausdrücklich erfasst.

Zuerst Entwicklungszugang und M0, anschließend M1 bis M5. Nutzerentscheidung vom 20.12.2026: WLAN vorbereiten und M2/Jellyfin jetzt vor den verbleibenden CEC-Abnahmen vorziehen. Der Nutzer hat H2/CEC03 inzwischen wieder beauftragt: Pi direkt am TV an HDMI 1, CEC eingeschaltet und WLAN erreichbar. GUI einschließlich Neustart ist bestätigt. TV-Powerfunktionen bleiben getrennt. P1 kann nach M0 parallel zur weiteren Client-Entwicklung bearbeitet werden; P2 benötigt M1/P1 und ein geeignetes CEC-Gerät. P3 folgt erst nach M3/M4 und P2. Die optionalen PowerManager-Erweiterungen blockieren den normalen Always-On-Client nicht.

## Projektgrundlagen

| Schritt | Ergebnis | Status und Abschluss |
| --- | --- | --- |
| Dokumentationsbasis | Codex-Arbeitsanweisung, zentrale Roadmap, Versionsquelle, Fachkonzepte und Prüfplan | Dokumentiert und gemäß DOC01–DOC05 geprüft; Funktions- und Geräteabnahmen offen |
| Anleitung für die MicroSD | Eigenständige Anfängeranleitung mit Original-Screenshots | Fünf Originalbilder visuell geprüft und in Modellwahl, Image-/Dateiauswahl, Schreiben und Fertigmeldung eingebunden; zusätzliche Aufnahmen optional |
| Pi-Arbeitsplatz | Pi 4 Model B Rev. 1.5, 1,8 GiB OS-sichtbares RAM, ARM64 und Grundsystem 0.0.9; Konsolenbild akzeptiert, SSH nach Neustart, DNS/HTTPS, Rust-Werkzeuge und Arbeitsordner geprüft | DEV01/DEV02 sowie Benutzer-Dienst/DRM und Autostart nachgewiesen. Administrativer Neustart erfordert Nutzereingabe |
| Versionsbasis | Version aus `version.md`, abgeleitete Cargo-Angaben, Paket-ID und Timeline, Prüfung vor Cargo und gemeinsame App-Konstante | DEV09 nativ geprüft; spätere UI- und Image-/Release-Anbindung separat offen |
| Frühe Image-Versuche | Grundsystem-Testimage erhalten und vollständiges Client-Image mit GitHub-Downloads ergänzen | Grundsystem-Boot/Einrichtung und GitHub-Builds belegt; ARM64-App und Image-Dateisystem/Laufzeitprüfungen erfolgreich, abschließender Gesamtlauf im [Image-Prüfstand](docs/TEST_PLAN.md#39-github-client-image). Erststart auf zweitem Pi und vollständige DEV10/REL01–REL08/M5-Abnahmen bleiben offen |

## JellyBox-Client

| Phase | Ergebnis und Voraussetzung | Abschlusskriterien | Status |
| --- | --- | --- | --- |
| M0 · Entwicklungsbasis | Ein Rust-Paket, portable Navigation, Textdemo mit fiktiven Daten; Versionswerkzeug und Timeline-Pflege | DEV01–DEV03/DEV09 bestanden; Formatprüfung, Clippy, Tests und Demo auf dem Pi; `--version`/Startprotokoll konsistent. DEV04–DEV06 bleiben vor erstem Dienstupdate nachzuweisen | Abgenommen als Textdemo; [M0-Prüfstand](docs/TEST_PLAN.md#23-neustartnachweis-und-native-m0-textdemo) |
| M1 · Hardware | Nach M0: lokales Video, Ton, CEC und minimales Menü am Arbeitsplatz-Pi | H1–H3 dokumentiert, Grafik-/Playerentscheidung getroffen; DEV04–DEV08 geprüft. Nicht unterstützte CEC-/Tonfälle bleiben ohne Freigabe; DEV10 im frühen Image-Branch nachweisen | In Prüfung: H1-Bildteil und minimaler H3-Pfad mit Leiste bestätigt. Dauerhafte Ausgabe, USB-Bedienung, Dienst-/Rückkehrtests und Autostart nach Neustart geprüft; [Nachweis](docs/TEST_PLAN.md#27-dauerhafte-ausgabe-playerleiste-und-autostart). Grundlegende H2-Fernsteuerung nach Quellenanmeldung vom Nutzer bestätigt. H1-A/V-Detailprüfung, H2-/CEC03-Detailserien, weitere TV-Nachtests und App-Langzeitlauf offen |
| M2 · Serverzugang | Auf Nutzerwunsch vor verbleibenden M1-/CEC-Abnahmen: Discovery, manuelle URL, Anmeldung und Sitzung | Kein/ein/mehrere Server, Abbruch, abgelaufene Anmeldung, widerrufene Sitzung und Adressänderung geprüft | Verbindungsbasis geprüft: echter Server, Quick Connect, vier Bibliotheken und automatische Sitzung nach Dienstneustart. Native Fehler-/Adresswechseltests bestanden; vollständige Einrichtungs-/Fehlerbedienung am echten Gerät offen. [M2](docs/M2.md), CEC unabhängig offen |
| M3 · Streaming | Nach M2: echten Titel auswählen, abspielen und fortsetzen | H4/H5 bestanden, H7 je Profil ausgewertet; Positionssicherung und Serverfehler geprüft | In Prüfung: [Bibliotheksnavigation und HTTP-Streaming](docs/M3.md) aktiviert; direkte und serverseitig umgewandelte Wiedergabe einschließlich Stream-Wiederaufnahme nativ geprüft. Sicht-/Bedienabnahme läuft; vollständige H4/H5/H7-Abnahmen offen |
| M4 · Bedienung | Nach M3: Einrichtungsassistent, Filme, Serien, Fehlerbehandlung und Diagnose-/Infoansicht | H6 bestanden; vollständiger Ablauf per Fernbedienung, 1080p/720p-Fokusführung und zentrale Versionsanzeige am Gerät abgenommen | Offen |
| M5 · Verteilung | Nach M4: reproduzierbares SD-Image und Installationsanleitung; frühe Image-Arbeit weiterführen | Frische Karte ohne Entwicklungsrechner eingerichtet; Versions-/Buildnachweis, gerätespezifischer Zugang und Rückkehr-/Wiederherstellungsweg geprüft; automatischer Main-Release-Ablauf nachgewiesen | Offen |

H1–H7 sind in der [Projektübersicht](docs/PROJECT_STATUS.md#hardwaretests) definiert, DEV01–DEV10 im [Prüfplan](docs/TEST_PLAN.md#6-entwicklungszugang-updates-und-versionierung). Der ursprüngliche M0-Auftrag steht ebenfalls in der [Projektübersicht](docs/PROJECT_STATUS.md#erster-arbeitsauftrag-für-codex); der [Designguide](DESIGNGUIDE.md) regelt die spätere grafische Umsetzung.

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

Ausdrücklicher GUI-Folgeauftrag: [wählbare Liste, Poster und Posterkarten, Spalten-/Seitengrößen und eigene Hilfe](docs/LIBRARY_VIEWS.md). Native Umsetzung und Geräteprüfung werden im [Prüfplan](docs/TEST_PLAN.md#38-bibliotheksansichten-und-einstellungen) getrennt von der Nutzersichtprüfung erfasst. M4 bleibt bis zu seinen vollständigen Kriterien offen. Der Nutzer bestätigt die neuen Ansichten einschließlich Neustart sowie die korrekte Darstellung der zuvor auffälligen Videos. Die grundlegende CEC-Fernsteuerung am TV auf HDMI 1 ist nach Quellenanmeldung bestätigt; der geprüfte Folge-Kandidat übernimmt die begrenzte Anmeldung und ist aktiviert. Vollständige H2-/CEC03-Detailserien und P2 bleiben offen.

Die vom Nutzer gemeldete Verzerrung anamorpher Videos ist im gemeinsamen Hardwareplayer korrigiert; tatsächliche DRM-Geometrie und Wiedergabewege sind geprüft, der Kandidat ist auf dem Pi aktiviert. Der Nutzer meldet die zuvor auffälligen Videos nun als richtig dargestellt; vollständige A/V-Abnahme bleibt getrennt. [Nachweis und Grenzen](docs/TEST_PLAN.md#37-video-seitenverhältnis).

Nutzerpriorität vom 21.12.2026: Die [fünf GUI-Verbesserungen](docs/GUI_IMPROVEMENTS.md) sind als getrennte Versionen und lokale Commits umgesetzt; Gesamtstand auf dem Pi aktiviert, gemeinsame Nutzersichtprüfung offen. CEC ist ausdrücklich zurückgestellt und blockiert die GUI-Arbeit nicht. M4 bleibt bis zu seinen vollständigen Abnahmekriterien offen.

Aktueller Nutzerauftrag: [manuelles Ausschalten im Menü und aktuelle LAN-/WLAN-Adressen neben der Version](docs/MENU_SYSTEM.md). Implementierung, native Prüfung und Aktivierung sind nachgewiesen; Nutzer bestätigt eingerichtete Systemberechtigung, funktionierendes Ausschalten und IP-Anzeige. Neuer Boot mit aktiver geprüfter App und begrenzter Ausschaltfreigabe ist nachgewiesen; [Prüfplan](docs/TEST_PLAN.md#35-menü-ausschalten-und-netzwerkadressen). Dies schließt weder M4 noch den automatischen Full-Shutdown-Modus ab. CEC-Live-Diagnose bleibt offen; WLAN-SSH ohne LAN am Monitor ist inzwischen nachgewiesen. Der 45-Minuten-WLAN-Stream am TV ist ein H4-Teilnachweis mit anfänglichen Aussetzern.

Der bisherige Entwicklungsbranch `feature/raspi-image` wurde lokal in `dev` umbenannt,
regulär nach `main` gemergt und wird auf `dev` weitergeführt; [Ablauf](docs/DEVELOPMENT.md#vereinbarter-wechsel-auf-dev).
Grundsystem- und vollständige Client-Image-Versuche sind im [Image-Build](docs/IMAGE_BUILD.md)
getrennt beschrieben. Der erste Release-Umfang reagiert auf veröffentlichte Releases
und manuelle Main-Starts; Pull Requests prüfen ohne Veröffentlichung. Automatische Tags
bei relevanten Main-Pushes bleiben ein späterer Ausbau. Reine Dokumentation löst keinen
Release aus. Der Image-Download und der erneute Erststart am zweiten Gerät sind inzwischen belegt; vollständige M5-Abnahme bleibt offen. Der neue ausdrückliche Auftrag zieht nun Spulen und Kapitel vor.

1. WLAN und die [Jellyfin-Verbindungsbasis](docs/M2.md) sind geprüft: echte Anmeldung, vier Bibliotheken und erhaltene Sitzung nach Dienstneustart. Bibliotheksinhalte und M3-Wiedergabe echter Servermedien sind aktiviert und nativ geprüft; Sicht-/Bedienabnahme und vollständige H4/H5/H7-Nachweise nachführen; verbleibende M2-Fehler-/Einrichtungsbedienung nachführen. Entwicklung weiter am Monitor über LAN/WLAN. Grundlegende Fernbedienung erst für 0.1.20 nach Umbau/Einspielen vom Nutzer bestätigt; vollständige H2/CEC03-Serie Spulen und Kapitel vor/zurück sind unter 0.1.23 bestätigt; neue Pfeilbedienung und Kapitelmarken prüfen; detaillierte A/V-, Layout- und App-Langzeitnachweise bleiben offen. M1 insgesamt bleibt offen.
2. Bestätigte Arbeitsordner und Windows-Agent für Routinezugriff weiterverwenden. Akzeptiertes Konsolenbild beibehalten. Vor erneutem Kartenschreiben weiterhin konkretes Image, Ziel und gesonderte Freigabe klären.
3. Für den lokalen M1-Dienst sind Fehlerstart/Rückkehr, geordnetes Ende, Positionssicherung und tatsächlicher aktiver Stand geprüft. Spätere echte Versionsupdates einschließlich Jellyfin-Konfiguration/Sitzung bleiben erneut nachzuweisen. M0 bleibt getrennt erhalten.
4. Hardwarebeobachtung und Image-/Main-Release-Verfahren getrennt weiterführen; kein Merge oder Release aus dem M0-Test ableiten.

Benutzerwechsel, automatische nächste Episode, Smartphone-Steuerung, eigene Fernbedienung, Gehäuse und Netzwerkupdates bleiben spätere Erweiterungen. LXC-/Windows-Laufzeittests sind verschoben. Der nun vorgesehene frühe Image-Test DEV10 ersetzt M5 nicht. MakerLab-InfoBox ist keine spätere JellyBox-Erweiterung; eine mögliche Umsetzung müsste außerhalb dieses Projekts eigens geplant werden.

Nach jedem abgeschlossenen Arbeitspaket Status anhand tatsächlicher Ergebnisse aktualisieren und die zugehörige Version in der Timeline erfassen. Aktuelle Versionsnummern werden ausschließlich in `version.md` gepflegt.
