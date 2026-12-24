![JellyBox – Projektillustration mit Raspberry-Pi-Gehäuse und Fernbedienung](assets/jellybox-banner.png)

# JellyBox

**Deine Jellyfin-Mediathek auf dem Fernseher – mit einem Raspberry Pi.**

JellyBox macht aus einem Raspberry Pi 4 einen kompakten Jellyfin-Client fürs
Wohnzimmer. Durchstöbere deine Filme und Serien, starte einen Titel oder schaue
an der zuletzt gespeicherten Stelle weiter. Die Oberfläche ist auf große Schrift,
klare Auswahl und Bedienung vom Sofa ausgelegt.

Ein vorbereitetes SD-Image bringt Betriebssystem und App mit. Nach dem Start
öffnet sich JellyBox automatisch. Verbinde die Box mit deinem Jellyfin-Server
und schon kannst du deine eigene Mediathek entdecken.

[SD-Image herunterladen](https://github.com/know-how-schmiede/JellyBox/releases) ·
[JellyBox installieren](docs/IMAGE_INSTALL.md)

## Das kannst du mit JellyBox machen

- **Direkt weiterschauen:** Die Startseite zeigt angefangene Filme, neue Filme
  auf deinem Server, deine Favoriten und die Rubrik **Zufällig entdecken**.
- **Die eigene Mediathek durchstöbern:** Filme, Sammlungen und Serien öffnen,
  Titel suchen und Beschreibungen sowie Filminformationen ansehen.
- **Deine Ansicht wählen:** Zwischen Liste, Postern und Posterkarten wechseln
  und die Anzahl der Einträge für Filme, Sammlungen und Serien getrennt anpassen.
- **Filme bequem steuern:** Abspielen, pausieren, fortsetzen, vor- und zurückspulen
  und zwischen vorhandenen Kapiteln springen.
- **Mit dem Jellyfin-Konto verbinden:** Den Server suchen oder seine Adresse
  eingeben und die Anmeldung per Quick Connect bestätigen.
- **Einstellungen am Fernseher anpassen:** Darstellung, Startseiten-Titelzahlen,
  Server und Fernbedienung sind über eigene Einstellungsseiten erreichbar.
- **Die Box im Blick behalten:** Pi-/Systeminformationen ansehen und JellyBox
  über das Menü geordnet ausschalten.

Zur Bedienung reichen Pfeiltasten, OK und Zurück. Eine USB-Tastatur funktioniert
ebenfalls. Bei einem Fernseher mit passender HDMI-CEC-Unterstützung kannst du
die TV-Fernbedienung nutzen; die verfügbaren Tasten hängen vom Fernseher ab.

## Ein Blick auf die Oberfläche

Die folgenden Aufnahmen zeigen den geprüften Entwicklungsstand der JellyBox-Oberfläche mit
Beispieldaten aus den Layouttests. Die Testmuster und Platzhalter werden bei
deiner Mediathek durch die vom Jellyfin-Server gelieferten Bilder ersetzt.

### Deine Filme auf der Startseite

Angefangene und neue Filme sind schnell erreichbar. Der helle Rahmen zeigt
deine Auswahl; mit „Alle Anzeigen“ am Ende einer Reihe öffnest du die ganze
Rubrik. Mint markiert außerdem den Wiedergabefortschritt.

![JellyBox-Startseite mit angefangenen und neuen Filmen sowie gut erkennbarem Auswahlrahmen](docs/screenshots/ui/startseite.png)

### Durch die Mediathek blättern

Filminformationen und die Aktionen Abspielen, Fortsetzen und Details stehen
über den Bildkarten. Für lange Listen gibt es eine Bildlaufanzeige.

![JellyBox-Filmübersicht mit abgerundeten Bildkarten, Titelinformationen und Wiedergabeaktionen](docs/screenshots/ui/filme.png)

### Deine Serien entdecken

Links wählst du eine Staffel, rechts findest du Bild und Informationen zur Serie.
Mit OK geht es zu den Episoden; Zurück bringt dich zur gewählten Staffel.

![JellyBox-Serienübersicht mit Staffeln links und Serieninformationen rechts](docs/screenshots/ui/serien.png)

### Einstellungen ohne Umwege

Eigene Kategorien führen zu Darstellung, Startseite, Server, Fernbedienung
und Systeminformationen. Eine Vorschau erklärt den ausgewählten Bereich.

![JellyBox-Einstellungen mit Kategorien und einer Vorschau des ausgewählten Bereichs](docs/screenshots/ui/einstellungen.png)

## Was du brauchst

- Einen **Raspberry Pi 4 Model B mit mindestens 2 GB RAM**, ein passendes Netzteil
  und ein Micro-HDMI-auf-HDMI-Kabel.
- Eine **MicroSD-Karte ab 16 GB**, einen Kartenleser und einen Rechner zum
  Vorbereiten der Karte. Die bebilderte Anleitung beschreibt Windows.
- Einen Fernseher oder Monitor und eine USB-Tastatur für den ersten Einstieg.
- LAN oder eingerichtetes WLAN.
- Einen erreichbaren **Jellyfin-Server mit deinen Medien** und ein Jellyfin-Konto.
  JellyBox ist der Player am Fernseher; der Server läuft auf einem anderen Gerät.

Das aktuelle Ziel ist Full HD auf dem Pi 4. JellyBox wird aktiv weiterentwickelt
und als Vorabrelease zum Ausprobieren angeboten. Wiedergabe und Fernbedienung
können je nach Medienformat, Server und Fernseher unterschiedlich funktionieren.
Neue Funktionen können zunächst im Entwicklungsstand enthalten sein; beachte
den beschriebenen Funktionsstand deines veröffentlichten Downloads.

## Installation

1. Das neueste veröffentlichte **JellyBox-SD-Image** samt Begleitdateien von der
   [Downloadseite](https://github.com/know-how-schmiede/JellyBox/releases) laden.
2. Die Karte mit **Raspberry Pi Imager** vorbereiten. Das mitgelieferte Hilfsskript
   erstellt dafür ein passendes lokales Manifest.
3. Karte in den ausgeschalteten Pi einsetzen, Bildschirm und Netzwerk anschließen
   und den Pi starten. JellyBox öffnet sich automatisch.
4. Deinen Jellyfin-Server verbinden, Quick Connect bestätigen und einen Titel wählen.

**Beim Schreiben wird die ausgewählte Speicherkarte gelöscht.** Die
[vollständige Installationsanleitung](docs/IMAGE_INSTALL.md) erklärt Download,
Kartenauswahl, WLAN, ersten Start und Anmeldung Schritt für Schritt.

## Weitere Dokumentation

Für das Ausprobieren genügt die Installationsanleitung. Wer JellyBox entwickeln
oder technische Hintergründe nachlesen möchte, findet hier den Einstieg:

| Dokument | Inhalt |
| --- | --- |
| [Installation und erste Schritte](docs/IMAGE_INSTALL.md) | Vom Download bis zum ersten Film, Bedienung und einfache Fehlerhilfe |
| [Technische Projektübersicht](docs/PROJECT_STATUS.md) | Ausführlicher Entwicklungsstand, Architektur, Hardwareprüfungen und ursprüngliche Planung |
| [Entwicklungsanleitung](docs/DEVELOPMENT.md) | Pi-Zugang, native Builds, Tests und Anwendungsupdates |
| [Image-Build und Releases](docs/IMAGE_BUILD.md) | Aufbau, Prüfsummen und Veröffentlichung der SD-Images |
| [Roadmap](ROADMAP.md) · [Prüfplan](docs/TEST_PLAN.md) | Geplante Schritte, nachgewiesene Ergebnisse und offene Geräteprüfungen |
| [Designguide](DESIGNGUIDE.md) · [Fehler und Wünsche](BUGFIXIG.md) | Oberflächengestaltung und nächste Verbesserungen |
| [Version](version.md) · [Timeline](Timeline.md) · [Arbeitsanweisung](AGENTS.md) | Versionsregeln, Änderungshistorie und Vorgaben für die Entwicklung |

JellyBox ist ein unabhängiges Projekt für die Nutzung mit Jellyfin.
