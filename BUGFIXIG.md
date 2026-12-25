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
- [x] BUG11: Auf der Startseite können die 4 Buttons Bibliotheken, Aktualisieren, Einstellungen und Ausschalten entfernt werden.
- [x] BUG12: Auf der Startseite sollte noch eine 4te Art von Filmen angeboten werden: Zufällige Auswahl. Unter Favoriten sollte die Zufällige Auswahl (überlege dir eine passende Bezeichnung) angezeigt werden.
- [x] BUG13: Wenn bei der Auswahl der Kacheln (z.B. unter Angefangene Filme) die letzte erreicht wird, soll rechtsdaneben noch eine zusätzliche Kachel angezeigt werden (mit der Beschriftung "Alle Anzeigen"). Wird dann diese Kachel ausgewählt wird eine neue Seite mit allen angefangenen Filmen (oder allen neuen Filmen oder allen Favoriten) angezeigt. Die Darstellung der Kacheln soll mit der von der Startseite übereinstimmen.
- [x] BUG14: die Anzeige der in der Rubrik enhaltenen Filme auf der Startseite (z.B. Angefangene Filme    ...  1-5 von 15 auf der rechten Seite wird sehr dicht neben dem Bildlaufbalken angezeigt. Diese Angaben sollten rechtbündig mit den letzten Kacheln auf der Startseite angeiegt werden - also im aktuellen Fall ca. 20 Pixel nach links verschieben)
- [x] BUG15: Wenn die Übersichtsseite einer Serie ausgewählt wird, sollen auf der linken Seite die Staffeln angezeigt werden (bis zur Mitte des Bildschirms) AUf der rechten Seite des Bildschirms sollen die Beschreibung mit Infos zur der Serie angezeigt werden. Erstelle für diese Seite ein Konzeptbild und zeige dieses vor der Umsetzung


## System

- [x] BUG20: TV-Fernbedienung fällt nach Pi-Neustart unter 0.1.37 aus. Nutzer bestätigt die Wiederherstellung nach geordnetem Neustart derselben App. Die erste tatsächliche TV-Auswahl nach einer gesendeten Startmeldung muss einen eigenen begrenzten Anmeldeauftrag auslösen; wiederholte Routingpakete dürfen keine weiteren Meldungen erzeugen. Korrektur in 0.1.50 nativ geprüft und geschützt aktiviert. Nutzer bestätigt sichtbare Version und Bedienung einschließlich Pi-Neustart. SSH zeigt weiterhin dieselbe App-Instanz; unabhängiger Bootnachweis und weitere CEC-Serien bleiben offen. [Prüfplan](docs/TEST_PLAN.md#60-cec-ausfall-nach-pi-neustart).

- [x] BUG07: Jetzt ausschalten muss im frischen Image ohne nachträgliche SSH-/Polkit-Einrichtung funktionieren. In 0.1.33 umgesetzt und auf vier Containerstarts geprüft. Nutzer bestätigt Abschalten direkt nach Hochfahren des neuen Images; anschließender manueller Wiederanlauf und Autostart bleiben offen. [Prüfplan](docs/TEST_PLAN.md#52-ausschalten-direkt-im-frischen-image).

- [x] unter Einstellungen soll eine Seite mit Infos zum Pi und zum System angezeigt werden. Hier sollen Infos wie. z.B. aktuelle Temperatur, Speicher, freier Speicher, Speicher auf der SD-Karte, Pi-Typ usw. angezeigt werden. Diese Infos sollen dem User bei der Beschreibung von Problemen unterstützen.
- [x] Das Menü Einstellungen sollte über eine ersichtliche Untermenüstruktur verfügen um die einzelnen Einstellungen besser und übersichtrlicher erreichen zu können. Zudem sollten die einzelnen Menüpunkte eindeutige Benennungen haben. Gibt es Untermenüpunkte sollte das im Menü visuell sichtbar gemachte werden. Hier sollte vor der Umsetzung ein Konzeptbild erstellt werden. Umsetzung nach der Freigabe des Users.
- [x] BUG16: Ergänze unter den Einstellugnen noch die Möglichkeit die Ansicht für Filme, Sammlungen, Serien getrennt einzustellen
- [x] BUG17: baue in den Menülisten zwischen den Buttons wo etwas eingestellt wird und den Buttons die eine Akttion auslösen (z.B. Speichern oder Verwerfen oder Zurück usw.) einen kleinen vertikalen Abstand ein
- [x] BUG18: Icons verwenden. Verwende für die Buttons "Startseite", Einstellugnen, Ausschalten, Suche ein passendes Icon. Die Icon sollen innerhalb von JeyyBox überall gleich gestaltet sein.
- [x] BUG19: In den EInstellungen ist stellenweise der Button enthalten "JellyBox ausschalten" dieser kann dort überall entfernt werden, da er ja schon in der obenen Menüleiste enthalten ist.


## Neue GUI-Runde · Konzepte zur Freigabe

Am 24.12.2026 bestätigt der Nutzer die erfolgreiche Installation von 0.1.38.
README und Installationsanleitung sind als eigenes Dokumentationspaket 0.1.39
überarbeitet und auf dev gepusht. Die neun oben neu erfassten Nutzerpunkte bleiben
inhaltlich erhalten und erhalten zur eindeutigen Zuordnung die IDs BUG11–BUG19.

**Konzepte A–D am 24.12.2026 ausdrücklich freigegeben.** Zusätzlicher Nutzerauftrag: Icons für alle sieben Einträge der oberen Navigationsleiste. Die Bearbeitung von BUG11–BUG19 erfolgt nun einzeln; Checkboxen erst nach jeweiliger Umsetzung und Prüfung setzen.
[Vier Bilder und verbindlicher Bedienplan](docs/concepts/gui-round2/README.md).

| Konzept | Enthaltene Punkte |
| --- | --- |
| A · Startseite | BUG11, BUG12, BUG13, BUG14 sowie BUG18 |
| B · Alle Anzeigen | BUG13, BUG14 sowie BUG18 |
| C · Serienübersicht | BUG15 sowie BUG18 |
| D · Einstellungen | BUG16, BUG17, BUG18 und BUG19 |

Nach ausdrücklicher Nutzerfreigabe jeden Punkt eigenständig mit eigener neuer
Version, nativen Prüfungen, eigenem Commit auf dev und Push zu GitHub bearbeiten.
Umsetzung, Aktivierung und spätere TV-Abnahme getrennt dokumentieren. Eine
Freigabe aller Konzepte A–D umfasst die im Bedienplan festgehaltenen Entscheidungen;
optional weitere Gestaltungsfragen sind danach nicht erforderlich.


25.12.2026: Nutzer bestätigt die Anpassungen bis 0.1.51 und beauftragt ausdrücklich
den regulären Merge von dev nach main samt neuem Release und vollständigem
SD-Image. Über PR 7 regulär ausgeführt; Release v0.1.52 am Main-Commit d0fc2255b83c,
ARM64-/Image- und lokale Downloadprüfung bestanden; [Nachweise](docs/TEST_PLAN.md#61-main-image-nach-gui-und-cec-bestätigung).
Die tatsächliche Pi-App bleibt 0.1.50. Diese Freigabe umfasst Veröffentlichung
und lokale Downloadprüfung; neuer Kartenstart und detaillierte Geräteabnahmen
bleiben getrennt. Keine SD-Karte oder bestehende Pi-Installation ändern.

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

- BUG11 · 0.1.41: Untere Startseitenaktionen entfernen und Header-Fokus erhalten. Implementiert und nativ geprüft, 84 Softwarebilder; nicht durch dieses Paket aktiviert, TV-Abnahme offen. [Prüfplan](docs/TEST_PLAN.md#59-neun-freigegebene-gui-verbesserungen).

- BUG12 · 0.1.42: Zufällig entdecken mit eigener Titelzahl ergänzen. Implementiert und nativ geprüft, 86 Softwarebilder; nicht durch dieses Paket aktiviert, TV-Abnahme offen. [Prüfplan](docs/TEST_PLAN.md#59-neun-freigegebene-gui-verbesserungen).

- BUG13 · 0.1.43: Alle Anzeigen und vollständige Rubrikseiten ergänzen. Implementiert und nativ geprüft, 90 Softwarebilder; nicht durch dieses Paket aktiviert, TV-Abnahme offen. [Prüfplan](docs/TEST_PLAN.md#59-neun-freigegebene-gui-verbesserungen).

- BUG14 · 0.1.44: Rubrikenzähler an der Kartenkante ausrichten. Implementiert und nativ geprüft, 92 Softwarebilder; nicht durch dieses Paket aktiviert, TV-Abnahme offen. [Prüfplan](docs/TEST_PLAN.md#59-neun-freigegebene-gui-verbesserungen).

- BUG15 · 0.1.45: Serienübersicht in Staffeln und Informationen teilen. Implementiert und nativ geprüft, 98 Softwarebilder; nicht durch dieses Paket aktiviert, TV-Abnahme offen. [Prüfplan](docs/TEST_PLAN.md#59-neun-freigegebene-gui-verbesserungen).

- BUG16 · 0.1.46: Eigene Ansichten für Filme, Sammlungen und Serien speichern. Implementiert und nativ geprüft, 98 Softwarebilder; nicht durch dieses Paket aktiviert, TV-Abnahme offen. [Prüfplan](docs/TEST_PLAN.md#59-neun-freigegebene-gui-verbesserungen).

- BUG17 · 0.1.47: Abstand vor Menüaktionen ergänzen. Implementiert und nativ geprüft, 100 Softwarebilder; nicht durch dieses Paket aktiviert, TV-Abnahme offen. [Prüfplan](docs/TEST_PLAN.md#59-neun-freigegebene-gui-verbesserungen).

- BUG18 · 0.1.48: Einheitliche Icons für alle sieben Hauptmenüpunkte ergänzen. Implementiert und nativ geprüft, 102 Softwarebilder; nicht durch dieses Paket aktiviert, TV-Abnahme offen. [Prüfplan](docs/TEST_PLAN.md#59-neun-freigegebene-gui-verbesserungen).

- BUG19 · 0.1.49: Zusätzliches Ausschalten aus Einstellungsseiten entfernen. Implementiert und nativ geprüft, 102 Softwarebilder; nicht durch dieses Paket aktiviert, TV-Abnahme offen. [Prüfplan](docs/TEST_PLAN.md#59-neun-freigegebene-gui-verbesserungen).
