# JellyBox · Fehler und Verbesserungen

Aktuelle Projektversion: [version.md](version.md).

## Vorgehen

Bei den nächsten Bearbeitungsschritten die unten aufgeführten Punkte umsetzen bzw. verbessern. Umgesetzte Punkte in der Liste als bearbeitet kennzeichnen. Wenn der User im Chat Fehler aufführt oder Verbesserungen vorschlägt, die nicht sofort umgesetzt werden sollen, oder können, soll dies hier in diesem Dokument notiert werden.

Die sechs ursprünglichen Punkte sind implementiert, nativ geprüft und im Gesamtstand 0.1.31 auf dem Entwicklungs-Pi aktiviert. Der Nutzer bestätigt am 23.12.2026, dass diese Punkte auf dem Pi laufen, und beauftragt die Fortsetzung mit dem Image. Die drei neuen Punkte sind anschließend einzeln in 0.1.35, 0.1.36 und 0.1.37 umgesetzt und nativ geprüft. Die beiden Konzepte wurden ausdrücklich freigegeben. Gemeinsame TV-Abnahme und ein daraus folgendes neues Image bleiben getrennte Schritte. Das zusätzlich beauftragte [Main-Image-Release](https://github.com/know-how-schmiede/JellyBox/releases/tag/v0.1.38) ist inzwischen gebaut, veröffentlicht und lokal geprüft; [Nachweise](docs/TEST_PLAN.md#56-main-release-mit-aktuellem-dev-stand). Gemeinsame TV-Abnahme und neuer Kartenstart bleiben offen.

## Design-Anpassungen

- [x] Anpassung an der Darstellung des aktiven MenuPunktes. Der aktuell ausgewählte Menupunkt soll weiterhin die weiße Umrandung haben, allerdings soll der Menupunkt die Mintfarbe als Hintergrund haben. Schrift soll dann Schwarz oder Dunkelblau wie der Hintergrund sein
- [x] Die Vorschaubilder der Bibliothekseinträge sollen abgerundete Ecken haben. Der Radius soll in entwa die Größe haben wie die Kacheln der Referenz-Grafik im DEsign-Guide
- [x] Der Titel des aktuell ausgewählten Films soll an der Position der Überschrift z.B. "Filme" stehen. Fontgröße kann übernommen werden, wird der Titel zu lang, kann er auf den maximal mögliche Länge bis zur Info-Anzeige der Clip-Nummer gekürzt werden. Unter dem Filmtitel soll das Jahr, die Einteilung des Films und die Dauer des Films angezeigt werden. Designvorlage zum Aufbau des Demotitels "NORDLICHT" beachten. Unter den Filminfos, sollen die Buttons "Abspielen", "Fortsetzen" (wenn der Film schon angespielt wurde) und "Details" angezeigt werden
- [x] Unter "Details" soll dann eine zusätzliche Seite mit den Filminfos angezeigt werden. Auf der Linke Seite der Seite soll das Poster des Films angezeigt werden. Besetzung und Mitwirkende müssen noch nicht angezeigt werden. Das wird evtl. später umgesetzt.
- [x] Wenn es möglich ist, beim Anzeigen der Film-Kacheln die Bilder der nächsten Zeile schon vorab vom Server zu laden, damit der Scrollvorgang flüssiger angezeigt wird.
- [x] Auf der Startseite sollen zuerst angefangene Filme angeboten werden, dann die neusten auf dem Server und in einer dritten Rubrik sollen die Favoriten gezeigt werden. Wieviele Kacheln von jeder Rubrik dargestellt werden sollen, soll über eine entsprechede Einstellung in den Einstellungen konfigurierbar sein.
- [x] Wenn eine Liste länger ist als die Bildschirmhöhe sollte das über eine Bildlaufleiste am rechten Rand visuell angezeigt werden. Hier sollte vor der Umsetzung ein pasendes Konzeptbild erstellt werden und dem User gezeigt werden. Nach Abnahme kann es umgesetzt werden.

## System

- [x] BUG07: Jetzt ausschalten muss im frischen Image ohne nachträgliche SSH-/Polkit-Einrichtung funktionieren. In 0.1.33 umgesetzt und auf vier Containerstarts geprüft. Nutzer bestätigt Abschalten direkt nach Hochfahren des neuen Images; anschließender manueller Wiederanlauf und Autostart bleiben offen. [Prüfplan](docs/TEST_PLAN.md#52-ausschalten-direkt-im-frischen-image).

- [x] unter Einstellungen soll eine Seite mit Infos zum Pi und zum System angezeigt werden. Hier sollen Infos wie. z.B. aktuelle Temperatur, Speicher, freier Speicher, Speicher auf der SD-Karte, Pi-Typ usw. angezeigt werden. Diese Infos sollen dem User bei der Beschreibung von Problemen unterstützen.
- [x] Das Menü Einstellungen sollte über eine ersichtliche Untermenüstruktur verfügen um die einzelnen Einstellungen besser und übersichtrlicher erreichen zu können. Zudem sollten die einzelnen Menüpunkte eindeutige Benennungen haben. Gibt es Untermenüpunkte sollte das im Menü visuell sichtbar gemachte werden. Hier sollte vor der Umsetzung ein Konzeptbild erstellt werden. Umsetzung nach der Freigabe des Users.


## Bearbeitungsnachweise

- BUG01 · 0.1.26: Mintfarbener Fokus mit dunkler Schrift und weißem Rahmen. Implementiert; nativ geprüft; TV-Abnahme offen. [Prüfplan](docs/TEST_PLAN.md#50-oberflächenkorrekturen-und-systeminfos).

- BUG02 · 0.1.27: Abgerundete Vorschaubilder mit 20-Pixel-Kartenradius. Implementiert; nativ geprüft; TV-Abnahme offen. [Prüfplan](docs/TEST_PLAN.md#50-oberflächenkorrekturen-und-systeminfos).

- BUG03 · 0.1.28: Ausgewählter Titel mit Metadaten, Abspielen, Fortsetzen und Details. Implementiert; nativ geprüft; TV-Abnahme offen. [Prüfplan](docs/TEST_PLAN.md#50-oberflächenkorrekturen-und-systeminfos).

- BUG04 · 0.1.29: Titeldetails mit Poster, Metadaten und seitenweiser Beschreibung. Implementiert; nativ geprüft; TV-Abnahme offen. [Prüfplan](docs/TEST_PLAN.md#50-oberflächenkorrekturen-und-systeminfos).

- BUG05 · 0.1.30: Sichtbare Bilder zuerst, anschließend eine vollständige nächste Rasterzeile vorladen. Implementiert; nativ geprüft; TV-Abnahme offen. [Prüfplan](docs/TEST_PLAN.md#50-oberflächenkorrekturen-und-systeminfos).

- BUG06 · 0.1.31: Pi-Modell, System, Temperatur, RAM, SD-/Laufwerksplatz und Betriebszeit. Implementiert; nativ geprüft; TV-Abnahme offen. [Prüfplan](docs/TEST_PLAN.md#50-oberflächenkorrekturen-und-systeminfos).

- BUG08 · 0.1.35: Drei Filmrubriken und getrennte Titelzahlen implementiert, nativ geprüft; TV-Abnahme offen. [Prüfplan](docs/TEST_PLAN.md#53-startseite-mit-filmrubriken).

- BUG09 · 0.1.36: Nach Konzeptfreigabe passive Bildlaufleisten für lange Inhalte implementiert und nativ geprüft; TV-Abnahme offen. [Prüfplan](docs/TEST_PLAN.md#54-bildlaufleisten).

- BUG10 · 0.1.37: Nach Konzeptfreigabe Kategorien mit ›, Vorschau und eigenen Unterseiten implementiert und nativ geprüft; TV-Abnahme offen. [Prüfplan](docs/TEST_PLAN.md#55-gegliederte-einstellungen).
