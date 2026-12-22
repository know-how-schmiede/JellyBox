# Spulen und Jellyfin-Kapitel

Aktuelle Projektversion: [version.md](../version.md). Auftrag vom 22.12.2026:
schnelles Vor-/Zurückspulen bei Wiedergabe, nach Möglichkeit Jellyfin-Kapitel.
Tatsächliche Prüfungen und Installation: [Prüfplan](TEST_PLAN.md#42-spulen-und-jellyfin-kapitel).

Die Nutzerkorrektur zum Ausgangsstand gilt ausdrücklich: Erst nach Umbau und
Einspielen von 0.1.20 funktionierte die Fernsteuerung von allein; zuvor nicht.
Das bestätigt noch keine neuen Spul-/Kapiteltasten oder CEC-Powerfunktionen.

## Bedienung

| Eingabe | Verhalten |
| --- | --- |
| OK bei geschlossener Leiste | Leiste zeigen, zunächst Pause/Fortsetzen fokussiert |
| Links/Rechts bei sichtbarer Leiste | Pause/Fortsetzen, Stopp, Zurückspulen, Vorspulen und gegebenenfalls Kapitel −/+ auswählen; am Rand stehen bleiben |
| OK auf einer Spulaktion | Spulvorschau beginnen |
| Links/Rechts ohne Leiste oder während einer Vorschau | Ziel zunächst 10 Sekunden zurück beziehungsweise 30 Sekunden vor verstellen |
| Rücklauf-/Vorlauftaste | Spulvorschau unabhängig vom Leistenfokus verstellen; Halten wiederholt |
| Wiederholte Spuleingaben | Ab der vierten Eingabe doppelte, ab der siebten vierfache, ab der elften zehnfache Schritte; Richtungswechsel setzt Beschleunigung zurück |
| OK während der Vorschau | Sprung sofort übernehmen |
| 0,9 Sekunden ohne neue Spuleingabe | Gesammeltes Spulziel einmal übernehmen |
| Zurück während der Vorschau | Vorschau verwerfen; tatsächliche Wiedergabe läuft an ihrer bisherigen Position weiter |
| Kapitel −/+ oder vorige/nächste Medientaste | Vorherige/nächste Marke als Vorschau wählen; USB alternativ Bild hoch/runter |
| Play/Pause | Pausezustand umschalten; ein anschließender Sprung behält den aktuellen Zustand |

Die Vorschau zeigt Zielzeit und Zielbalken sowie „Spulen · Ziel …“; das laufende
Bild bleibt bis zum Sprung an der bisherigen Stelle. Es handelt sich um schnelle
Positionswahl mit anschließendem Sprung, keine kontinuierliche Bildwiedergabe
mit geänderter Geschwindigkeit. Ziele liegen zwischen null und einer Sekunde
vor dem Ende. Bei noch unbekannter Dauer beginnt keine Spulvorschau. Die Leiste
bleibt während der Vorschau und bei Pause offen; ansonsten nach vier Sekunden
ohne Eingabe ausblenden. Zurück schließt außerhalb der Vorschau zuerst die Leiste,
ein weiterer Druck stoppt. Die [Hilfeseite](LIBRARY_VIEWS.md) beschreibt die Eingaben.

## Jellyfin und Player

Die vorhandene Detailabfrage liest `Chapters[].StartPositionTicks` mit. Fehlende,
leere oder null-Kapitellisten ergeben keine Kapitelaktionen. Negative/fehlende
Positionen und Marken am/nach dem Medienende werden verworfen. Gültige Marken
werden auf Sekunden abgebildet, sortiert und entdoppelt; maximal 1000 Marken
werden übernommen. Kapitel wechseln ohne Umlauf zur nächsten größeren oder
vorherigen kleineren Marke, ausgehend von der Vorschau oder aktuellen Position.
Die Leiste zeigt die aktuelle Kapitelnummer. Kapitelbilder werden nicht geladen.

Referenz: Jellyfins [BaseItemDto](https://typescript-sdk.jellyfin.org/interfaces/generated-client.BaseItemDto.html)
und [ChapterInfo](https://typescript-sdk.jellyfin.org/interfaces/generated-client.ChapterInfo.html).
Die bestehende Detailroute wird weiterverwendet; keine zusätzliche Serverabfrage
während der Tastenserie.

Die portable Vorschau- und Fokuslogik liegt in [player_controls.rs](../src/player_controls.rs).
Lokale Dateien springen einmal mit GStreamer; Jellyfin-Streams werden wie bisher
am bestätigten Ziel neu vorbereitet. Erst dann werden bisheriger Stream und
Reporter geordnet beendet. Pausezustand gehört zum neuen Wiedergabeplan und
bleibt beim Neuaufbau erhalten. Netzwerkfehler führen weiterhin zurück zur
Titelseite. Ein abgebrochener Vorbereitungsauftrag hinterlässt keinen Pausezustand
für einen später gewählten anderen Titel. USB und CEC verwenden dieselben Aktionen;
Spultasten dürfen wiederholen, Kapitel/OK/Zurück nur einmal je Druck.

## Nachweise und Grenzen

Native Format-/Clippy-/Core-/GUI-Prüfungen, Softwareansichten bei 1080p/720p,
lokale Wiedergabe und echter Jellyfin-Stream sind getrennt nachzuweisen. Die
physische Fernbedienung einschließlich angebotener Medientasten erfordert
Nutzerbeobachtung. Nicht jede TV-Fernbedienung überträgt eigene Spul-/Kapiteltasten;
alle Aktionen bleiben über Pfeile und OK erreichbar. Vollständige A/V-, CEC-/P2-,
Neustart- und M5-Abnahmen werden dadurch nicht geschlossen.
