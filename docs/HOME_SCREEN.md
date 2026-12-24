# Startseite und Filmrubriken

Aktuelle Projektversion: [version.md](../version.md). Auftrag: [Fehler und Verbesserungen](../BUGFIXIG.md).

Nach der Anmeldung und über Startseite erscheinen in dieser Reihenfolge
Angefangene Filme, Neu auf dem Server, Favoriten und Zufällig entdecken. Die Daten stammen vom
angemeldeten Jellyfin-Konto. Angefangene Filme werden über dessen Resume-Abfrage
geladen; Neu bedeutet absteigend nach dem Hinzufügen zum Server, nicht nach
Erscheinungsjahr. Favoriten werden nach Titel sortiert. Ein Film darf in mehreren
Rubriken erscheinen. Zufällig entdecken verwendet die benutzerbezogene
Movie-Abfrage mit SortBy=Random. Die Auswahl wird einmal je Startseitenabruf
geladen und bleibt bei Fokuswechsel und Detailrückkehr erhalten; doppelte
Medien-IDs oder andere Medientypen werden als ungültige Antwort abgewiesen.
Serien und Folgen bleiben über die Bibliotheken erreichbar.

Die Startseite zeigt zwei Rubriken gleichzeitig mit jeweils bis zu fünf Karten.
Links/Rechts wählt Titel innerhalb der Rubrik und verschiebt den sichtbaren
Ausschnitt; Runter wechselt zur nächsten belegten Rubrik und bleibt am unteren
Ende bei der letzten Auswahl. Hoch führt über die vorherigen Rubriken zur
Menüzeile. OK öffnet die Details mit Abspielen und gegebenenfalls Fortsetzen.
Zurück aus den Details erhält Auswahl und Ausschnitt. Leere Rubriken zeigen einen
Hinweis. Die vier unteren Startseitenaktionen entfallen nach Konzeptfreigabe.
Bibliotheksbereiche, Einstellungen und Ausschalten bleiben in der Kopfzeile
erreichbar. Ein neuer Besuch über Startseite lädt die Rubriken neu; eine leere
Startseite behält ihren Fokus in der Kopfzeile. Ausschalten behält die Bestätigung.

Unter Einstellungen → Startseite lässt sich die Anzahl je Rubrik von 1 bis 20
festlegen; Standard ist jeweils 8. Es handelt sich um die angeforderte Titelzahl,
nicht um eine Zusicherung, dass der Server so viele passende Filme enthält.
Speichern schreibt die Werte atomar in die vorhandene lokale Einstellungsdatei;
Verwerfen und Zurück übernehmen sie nicht. Bestehende Dateien erhalten die
Standardzahlen, während Ansicht, Spalten- und Seitengröße erhalten bleiben.
Eine bisherige Datei mit drei Titelzahlen übernimmt diese unverändert und
ergänzt für Zufällig entdecken den Standard 8. Neue Dateien speichern vier Zahlen.

Die vier Abfragen laufen im vorhandenen Hintergrundarbeiter. Abbruch und
Seitenwechsel verwerfen alte Antworten; ein Fehler bietet einen erneuten
Verbindungsversuch. Sichtbare Bilder werden begrenzt geladen; der bestehende
Bildcache und dessen Speichergrenzen gelten weiter. Ein Rubrikenwechsel erzeugt
keinen weiteren Medienlistenabruf. Aktualisieren und ein neuer Besuch der
Startseite laden die Listen erneut.

## Alle Anzeigen und vollständige Rubriken

Jede belegte Rubrik erhält am Ende eine eigene Kachel **Alle Anzeigen**. Beim
Erreichen des letzten Films wird die Kachel daneben sichtbar. Sie zählt nicht
als Film und löst keine Detail-/Bildabfrage mit einer erfundenen Medien-ID aus.
Leere Rubriken haben keine solche Kachel. Links/Rechts bewegt zwischen Film und
Abschlusskachel; beim Wechsel zur nächsten Rubrik bleiben Filme und Aktionen
eindeutig getrennt.

Die vollständige Rubrikseite verwendet denselben Querformat-Kartenrenderer wie
die Startseite, fünf Spalten und zwei sichtbare Reihen. Weitere Einträge werden
seitenweise mit der eingestellten Seitengröße geladen. Filter und Sortierung der
ersten drei Rubriken bleiben identisch; ein Abruf ist auf höchstens 200 Einträge
begrenzt, ohne dadurch die vollständige Pagination dieser Rubriken einzuschränken.

Für **Zufällig entdecken** wird eine erweiterte Auswahl von bis zu 200 Filmen
einmal geladen und während des Besuchs gehalten. Bereits auf der Startseite
gezeigte Filme bleiben am Anfang erhalten; doppelte IDs werden entfernt.
Die Seite benennt diese Grenze ausdrücklich. Weitere Seiten dieser Auswahl
benötigen keine neue Zufallsabfrage. Erst ein neuer Startseitenabruf verwirft sie.

Details und Wiedergabe nutzen die vorhandenen Abläufe. Zurück aus Details erhält
die Auswahl der Rubrikseite. Zurück zur Startseite stellt Rubrik, Ausschnitt und
Abschlusskachel wieder her. Ein Abbruch oder eine verspätete Antwort darf diese
Rückkehr nicht überschreiben. Bei Fehlern bleibt ein Rückweg zu bereits geladenen
Titeln oder zur Startseite erhalten.

API-Verträge: [Jellyfin Resume-Abfrage](https://kotlin-sdk.jellyfin.org/dokka/jellyfin-api/org.jellyfin.sdk.api.operations/-library-api/get-resume-items.html)
und [Jellyfin Filter-/Sortierparameter einschließlich Random](https://typescript-sdk.jellyfin.org/interfaces/generated-client.LibraryApiGetItemsRequest.html).
Geräteabnahme und Prüfergebnisse stehen im [Prüfplan](TEST_PLAN.md#53-startseite-mit-filmrubriken).

### Gemeinsame rechte Kartenkante

Rubrikzähler enden an der rechten Außenkante der fünften Karte. Der Kartenraster
reserviert 28 logische Pixel für die Bildlaufleiste und 16 Pixel am letzten
Kartenplatz; der Zähler erhält denselben zusätzlichen 16-Pixel-Einzug. Damit
liegen 44 Pixel zwischen Zählerende und äußerer Rasterkante. Die vollständige
Rubrikseite verwendet dieselbe Kante. Alle Maße skalieren proportional bei 720p;
auch mehrstellige Zähler bleiben rechtsbündig und haben Abstand zum Balken.
