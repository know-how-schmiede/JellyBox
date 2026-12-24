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

API-Verträge: [Jellyfin Resume-Abfrage](https://kotlin-sdk.jellyfin.org/dokka/jellyfin-api/org.jellyfin.sdk.api.operations/-library-api/get-resume-items.html)
und [Jellyfin Filter-/Sortierparameter einschließlich Random](https://typescript-sdk.jellyfin.org/interfaces/generated-client.LibraryApiGetItemsRequest.html).
Geräteabnahme und Prüfergebnisse stehen im [Prüfplan](TEST_PLAN.md#53-startseite-mit-filmrubriken).
