# Neue GUI-Konzepte · Freigabe A bis D

Stand: 24.12.2026. Aktuelle Projektversion: [version.md](../../../version.md).
Auftrag: neun neue Punkte in [BUGFIXIG.md](../../../BUGFIXIG.md).
**Konzepte A–D am 24.12.2026 ausdrücklich freigegeben.** Zusatzauftrag: Icons für alle sieben Einträge der oberen Navigationsleiste. Die Einzelumsetzungen und ihre Prüfungen werden in BUGFIXIG.md und im Prüfplan getrennt nachgeführt.

Die Bilder wurden mit dem eingebauten Imagegen-Werkzeug aus vorhandenen
JellyBox-Oberflächenaufnahmen als Designkonzepte erzeugt. Sie zeigen erfundene
Titel und Motive. Sie sind keine App-Screenshots und werden nicht als solche in
der README verwendet. Verbindlich für die spätere Umsetzung sind die folgenden
Bedienregeln und der bestehende [Designguide](../../../DESIGNGUIDE.md).
Die Konzeptmarkierung und die erfundenen Filmmotive werden nicht in die App
übernommen; dort kommen die Bilder vom eigenen Jellyfin-Server.

## A · Startseite

![Konzept A: Favoriten, Zufällig entdecken, Alle-Anzeigen-Kachel, ausgerichtete Zähler und reduzierte Aktionen](a-startseite.png)

Das Bild zeigt den unteren Ausschnitt der Startseite. Die Reihenfolge insgesamt
lautet **Angefangene Filme → Neu auf dem Server → Favoriten → Zufällig entdecken**.
Es bleiben zwei Rubriken gleichzeitig sichtbar. Die neuen Symbole erscheinen
zusammen mit den bisherigen Textbeschriftungen in der Kopfzeile.

- **BUG11:** Die vier unteren Buttons Bibliotheken, Aktualisieren, Einstellungen
  und Ausschalten entfallen auf der Startseite. Die Bibliotheksbereiche,
  Einstellungen und Ausschalten bleiben über die Kopfzeile erreichbar. Ein neuer
  Besuch über Startseite lädt die Rubriken erneut; Zurück aus Details erhält den
  bisherigen Zustand. Der Fokus darf nicht bei einer entfernten Aktion landen.
  Sind alle Rubriken leer, bleibt die Kopfzeile bedienbar.
- **BUG12:** Die vierte Rubrik heißt **Zufällig entdecken** und enthält eine
  zufällige Auswahl zugänglicher Filme des angemeldeten Kontos. Keine
  personalisierte Empfehlung behaupten. Ihre Titelzahl wird wie bei den anderen
  Rubriken separat auf der Startseiten-Einstellungsseite gespeichert, Standard 8,
  Bereich 1–20. Keine doppelten Titel innerhalb einer Auswahl. Die Reihenfolge
  bleibt bei Fokuswechsel, Detailrückkehr und innerhalb der geöffneten Übersicht
  stabil; erst ein neuer Abruf erzeugt eine neue Auswahl.
- **BUG13, gemeinsam mit B:** Am Ende jeder belegten Rubrik folgt eine virtuelle
  Kachel **Alle Anzeigen**. Sie hat dieselben Maße und denselben Fokusrahmen wie
  eine Filmkarte, aber kein Film-Metadatum oder Vorschaubild. Rechts vom letzten
  Film führt Rechts auf diese Kachel; Links führt zurück. Sie zählt nicht als
  Film, verändert die konfigurierte Titelzahl nicht und löst keine Bildabfrage
  mit einer erfundenen Medien-ID aus. Auch die Zufallsrubrik erhält diese Kachel.
  Eine leere Rubrik zeigt ihren Hinweis, ohne unbedienbare Kachel.
- **BUG14:** Rubrikenzähler werden an der rechten Kante des Kartenbereichs
  ausgerichtet. Gegenüber dem bisherigen Stand entspricht das bei 1080p etwa
  20 Pixeln nach links. Karten und Zähler verwenden dieselbe Inhaltsbreite;
  Abstand zur passiven Bildlaufleiste bleibt auch bei langen Zahlen erhalten.

## B · Alle Anzeigen

![Konzept B: Ganze Rubrik mit zehn Querformatkarten und Rückkehr zur Startseite](b-alle-anzeigen.png)

Diese Seite gehört zu **BUG13** und öffnet die vollständige entsprechende
Rubrik, nicht nur die auf der Startseite begrenzte Vorschau. Angefangene Filme,
Neu auf dem Server und Favoriten verwenden dieselben Filter und Sortierungen
wie ihre Startseitenrubrik. Zufällig entdecken zeigt die erweiterte zufällige
Filmauswahl mit stabiler Reihenfolge während des Besuchs.

Die Seite zeigt dieselben Querformatkarten, Rundungen, Fortschrittsbalken und
Abstände wie die Startseite, standardmäßig fünf Spalten und zwei sichtbare
Reihen. Weitere Einträge werden begrenzt und seitenweise geladen. Die neue
Ansicht bleibt im Stil der Startseite, auch wenn für den allgemeinen
Bibliotheksbereich später eine andere Poster-/Listenansicht gewählt ist.

Pfeile und OK bedienen die Karten; Details und Wiedergabe nutzen die vorhandenen
Abläufe. Zurück aus Details erhält Auswahl und Ausschnitt dieser Seite. Zurück
zur Startseite stellt Rubrik, Ausschnitt und die Alle-Anzeigen-Kachel wieder her.
Ein Laden-/Serverfehler lässt Rücknavigation zu; alte Antworten nach Verlassen
der Seite werden verworfen. Der Zähler enthält ausschließlich echte Filme.

## C · Serienübersicht

![Konzept C: Staffeln links bis zur Bildschirmmitte, Serienbild und Beschreibung rechts](c-serienuebersicht.png)

**BUG15:** Auf der Übersichtsseite einer Serie stehen die Staffeln links bis
ungefähr zur Bildschirmmitte. Rechts stehen Serieninformationen: Bild, Titel,
Jahr, Genre/Altersfreigabe soweit vorhanden und Beschreibung. Fehlende Angaben
erzeugen keine leeren Trennzeichen. Der sichtbare Fokus liegt zunächst auf
einer Staffel. OK öffnet deren Episoden und startet nicht unbeabsichtigt eine
Wiedergabe. Zurück aus der Episodenliste erhält die vorherige Staffel.

Bei vielen Staffeln scrollt die linke Liste mit Bildlaufanzeige. Lange
Beschreibungen bleiben über den vorhandenen seitenweisen Beschreibungsmechanismus
mit einer bei Bedarf eingeblendeten Aktion im rechten Bereich erreichbar.
Links/Rechts wechselt dann zwischen Staffelliste und dieser Aktion. Fehlt ein
Serienbild, bleibt eine ruhige Ersatzfläche; die Beschreibung bleibt lesbar.
Die neue Staffelübersicht behält ihre Zweiteilung unabhängig von der allgemeinen
Serien-Bibliotheksansicht. Eine Serie ohne Staffeln zeigt einen bedienbaren
Leerzustand mit Rückweg.

## D · Einstellungen und einheitliche Aktionen

![Konzept D: Eigene Ansichten je Bereich, Abstand vor Aktionen und kein zusätzliches Ausschalten](d-einstellungen.png)

- **BUG16:** Unter Darstellung und Bibliothek wechselt **Bereich** zwischen
  Filme, Sammlungen und Serien. Jeder Bereich erhält eigene Werte für Ansicht,
  Kacheln pro Zeile und Titel pro Seite. Die bisherigen Wertebereiche bleiben:
  Liste/Poster/Posterkarten, 2–10 Kacheln und 25/50/100/200 Titel pro Seite.
  Die Zuordnung folgt dem gewählten Bibliotheksbereich einschließlich seiner
  Unterordner; die feste Staffelübersicht aus C und Startseitenkarten bleiben
  eigene Darstellungen. Beim Wechsel des Bereichs bleiben ungespeicherte
  Entwürfe erhalten. Speichern übernimmt die drei Bereichsentwürfe atomar;
  Verwerfen und Zurück übernehmen sie nicht. Bestehende Einstellungsdateien
  initialisieren alle drei Bereiche aus ihrer bisherigen gemeinsamen Auswahl;
  Startseitenwerte und sonstige Einstellungen bleiben erhalten. Die Werte im
  Bild sind Beispiele und ersetzen keine bestehenden Nutzereinstellungen.
- **BUG17:** Zwischen Werte-/Navigationseinträgen und abschließenden Aktionen
  wie Speichern, Verwerfen oder Zurück entsteht ein zusätzlicher Abstand von
  etwa 32 logischen Pixeln bei 1080p, proportional skaliert bei 720p. Dieser
  Abstand ist kein unsichtbarer Fokusplatz. Reine Aktionslisten erhalten keine
  künstliche leere Wertegruppe. Aktionsbuttons bleiben untereinander gleich weit
  auseinander; lange Listen scrollen weiterhin passend zum Fokus.
- **BUG18, alle Bilder:** Nachträgliche Nutzerergänzung zur Freigabe: Alle sieben Hauptmenüpunkte erhalten einheitliche Liniensymbole: **Haus** für Startseite, **Filmstreifen** für Filme, **gestapelte Karten** für Sammlungen, **TV-/Episodensymbol** für Serien, **Lupe** für Suche, **Zahnrad** für Einstellungen und **Ein/Aus-Symbol** für Ausschalten. Symbole stehen vor dem vorhandenen Text, verwenden dieselben
  Proportionen und Strichstärken und werden überall aus denselben Ressourcen
  bezogen. Keine Emoji-/Systemschriftzeichen. Weiß bzw. Dunkelblau auf Mint folgt
  dem bisherigen Fokuszustand. Alle sieben Hauptmenüpunkte behalten ihre Textlabels. Die Bilder mit vier Icons dokumentieren den ursprünglichen Entwurf; die ausdrücklich freigegebene Erweiterung auf sieben Icons hat Vorrang.
- **BUG19:** Zusätzliche Buttons **JellyBox ausschalten** entfallen in sämtlichen
  Einstellungs-Unterseiten, einschließlich Hilfe, System- und Serverseiten.
  Der Eintrag Ausschalten in der Kopfzeile und sein Bestätigungsdialog bleiben
  erhalten. Keine Änderung der Berechtigung und keine automatische Abschaltung.

## Zuordnung und Reihenfolge nach Freigabe

| Einzelpaket | Bilder | Geplante eigenständige Prüfung |
| --- | --- | --- |
| BUG11 · Untere Startseitenaktionen entfernen | A | Leere/belegte Rubriken, Rückwege und Header-Fokus |
| BUG12 · Zufällig entdecken | A | Kontofilter, zufällige stabile Auswahl, eigene Titelzahl, Migration |
| BUG13 · Alle Anzeigen und vollständige Rubrik | A, B | Virtuelle Kachel, alle vier Rubriken, Pagination, Details und Rückkehr |
| BUG14 · Rubrikenzähler einrücken | A, B | Gemeinsame Kartenkante und Balkenabstand bei 1080p/720p, lange Zähler |
| BUG15 · Geteilte Serienübersicht | C | Staffeln, Episoden-Rückkehr, lange/fehlende Infos, leere Liste |
| BUG16 · Ansichten je Bereich | D | Drei getrennte Wertepakete, Migration, Speichern/Verwerfen und Neustart |
| BUG17 · Abstand vor Aktionen | D | Gemischte/reine Listen, Scrollen und Fokus ohne Leerplatz |
| BUG18 · Sieben konsistente Icons | A–D | Gleiche Ressourcen, Kontrast, Text-/Icon-Abstand bei 1080p/720p |
| BUG19 · Ausschalten in Einstellungen entfernen | D | Alle Unterseiten, Rückwege und erreichbarer Header-Abschaltdialog |

Nach ausdrücklicher Nutzerfreigabe werden diese neun Pakete in dieser Reihenfolge
autonom mit jeweils **eigener neuer Projektversion, eigenem Commit auf dev und
Push zu GitHub** bearbeitet. Dokumentation und native Pi-Prüfungen werden pro
Paket nachgeführt. Vorhandene Zugangsdaten und Geräteentscheidungen weiterverwenden.
Notwendige neue Sachinformationen oder echte Blockaden bleiben von optionalen
Gestaltungsrückfragen getrennt. Es gibt keine pauschale Freigabe für SD-Schreiben,
OS-/SSH-/Kontenänderungen, Main-Merge oder neue Veröffentlichungen.

Die gemeinsame Geräteabnahme bleibt nach der Implementierung getrennt. Eine
Konzeptfreigabe ist weder ein bestandener Funktionstest noch eine TV-Abnahme.
[Prüfplan](../../TEST_PLAN.md#58-designkonzepte-für-neun-neue-gui-punkte).

## Erzeugung und Bildherkunft

Die Entwürfe basieren auf den vorhandenen nativen UI-Aufnahmen aus dem geprüften
Funktionsstand. Erzeugt mit dem eingebauten Imagegen-Werkzeug, ohne API-/CLI-
Fallback. In einem zweiten Durchgang wurden die Kopfzeilen auf die vier
beauftragten Symbole vereinheitlicht und die Textvorschau in D bereinigt.
Die endgültigen PNGs liegen neben diesem Dokument; verworfene Zwischenstände
werden nicht vom Projekt referenziert.

Vollständige Prompts: [erster Durchgang](PROMPTS.json),
[gezielte Korrekturen](REFINEMENTS.json). [Bilddateinachweis](IMAGES.json).
