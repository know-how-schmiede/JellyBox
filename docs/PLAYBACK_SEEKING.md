# Spulen und Jellyfin-Kapitel

Aktuelle Projektversion: [version.md](../version.md). Auftrag vom 22.12.2026:
schnelles Vor-/Zurückspulen bei Wiedergabe, nach Möglichkeit Jellyfin-Kapitel.
Tatsächliche Prüfungen und Installation: [ursprünglicher Stand](TEST_PLAN.md#42-spulen-und-jellyfin-kapitel)
und [überarbeitete Pfeilbedienung](TEST_PLAN.md#46-playerpfeile-und-kapitelmarkierungen).
Der neue [Prüfstand](TEST_PLAN.md#47-loslassen-und-stabiles-bild-beim-sprung) führt
Loslassen, getauschte Kapitelrichtung und den Bildwechsel getrennt.

Die Nutzerkorrektur zum Ausgangsstand gilt ausdrücklich: Erst nach Umbau und
Einspielen von 0.1.20 funktionierte die Fernsteuerung von allein; zuvor nicht.
Neue Rückmeldung zum installierten Stand 0.1.23: Nach Pi-Neustart funktionieren
TV-Steuerung, Vor-/Zurückspulen und Kapitel vor/zurück. Der anschließende Auftrag
verbessert die Pfeilbedienung und ergänzt Kapitelmarkierungen. Die neue Bedienung
ist unter 0.1.24 grundsätzlich vom Nutzer bestätigt. Gemeldet wurden eine
unerwünschte Kapitelrichtung und ein sichtbarer Hintergrund bei Sprüngen.
Die Navigation der folgenden Überarbeitung ist inzwischen grundsätzlich bestätigt;
weitere Verbesserungen folgen später. Detaillierte Bild-/A/V- und CEC-Powerprüfungen
bleiben getrennt.

## Bedienung

| Eingabe | Verhalten |
| --- | --- |
| OK bei geschlossener Leiste | Leiste zeigen, zunächst Pause/Fortsetzen fokussiert |
| Erster Pfeildruck bei geschlossener Leiste | Nur Leiste einblenden und passende Aktion markieren: Links Zurückspulen, Rechts Vorspulen, Hoch Kapitel +, Runter Kapitel −; ohne Kapitel Hoch/Runter auf Pause/Fortsetzen. Kein Sprung |
| Links/Rechts bei sichtbarer Leiste | Pause/Fortsetzen, Stopp, Zurückspulen, Vorspulen und gegebenenfalls Kapitel −/+ auswählen; am Rand stehen bleiben |
| OK auf einer Spulaktion | Spulvorschau beginnen; Halten bewegt das Ziel weiter, Loslassen springt einmal |
| Hoch/Runter bei sichtbarer Leiste | Nächstes/vorheriges Kapitel als Vorschau wählen und passenden Button markieren; Loslassen springt einmal. Halten überspringt keine Kapitelserie |
| Links/Rechts während einer Vorschau | Alte Vorschau verwerfen und anderen Button auswählen; kein verspäteter Sprung während der Navigation |
| Rücklauf-/Vorlauftaste | Spulvorschau unabhängig vom Leistenfokus verstellen; erst Loslassen springt |
| Gehaltene Spulaktion | Ziel beginnt 10 Sekunden zurück beziehungsweise 30 Sekunden vor und wandert weiter; nach 2/5/10 Sekunden Haltedauer schneller. Keine Decoder-/Server-Sprünge während des Haltens |
| Loslassen der zugehörigen Taste | Letztes Ziel nach kurzer Zusammenfassung von RC-Loslasslücken einmal übernehmen; kein festes 0,9-Sekunden-Auto-Spulen |
| Zurück während der Vorschau | Vorschau verwerfen; tatsächliche Wiedergabe läuft an ihrer bisherigen Position weiter |
| Kapitel −/+ mit OK oder vorige/nächste Medientaste | Vorherige/nächste Marke als Vorschau wählen und beim Loslassen springen; USB alternativ Bild hoch/runter |
| Play/Pause | Pausezustand umschalten; ein anschließender Sprung behält den aktuellen Zustand |

Die Vorschau zeigt Zielzeit und Zielbalken sowie den Hinweis zum Loslassen; das laufende
Bild bleibt bis zum Sprung an der bisherigen Stelle. Es handelt sich um schnelle
Positionswahl mit anschließendem Sprung. Der Zielbalken wird animiert; das Video
läuft während der Zielwahl unverändert weiter beziehungsweise bleibt bei Pause
stehen. Es wird nicht mit geänderter Geschwindigkeit decodiert. Ziele liegen zwischen null und einer Sekunde
vor dem Ende. Bei noch unbekannter Dauer beginnt keine Spulvorschau. Die Leiste
bleibt während der Vorschau und bei Pause offen; ansonsten nach vier Sekunden
ohne Eingabe ausblenden. Zurück schließt außerhalb der Vorschau zuerst die Leiste,
ein weiterer Druck stoppt. Ein verlorenes Loslassereignis, ein Eingabegerätewechsel
oder Abbruch darf keinen späteren ungewollten Sprung auslösen: ohne Lebenszeichen
wird eine gehaltene Vorschau nach 15 Sekunden verworfen. Die [Hilfeseite](LIBRARY_VIEWS.md)
beschreibt die Eingaben.

## Jellyfin und Player

Die vorhandene Detailabfrage liest `Chapters[].StartPositionTicks` mit. Fehlende,
leere oder null-Kapitellisten ergeben keine Kapitelaktionen. Negative/fehlende
Positionen und Marken am/nach dem Medienende werden verworfen. Gültige Marken
werden auf Sekunden abgebildet, sortiert und entdoppelt; maximal 1000 Marken
werden übernommen. Kapitel wechseln ohne Umlauf zur nächsten größeren oder
vorherigen kleineren Marke, ausgehend von der Vorschau oder aktuellen Position.
Die Leiste zeigt die aktuelle Kapitelnummer. Weiße kurze Striche mit dunkler
Kontur markieren die Kapitelpositionen auf der Zeitleiste, auch hinter der
aktuellen Wiedergabeposition. Der mintfarbene Anteil zeigt Wiedergabe oder
Spulvorschau. Ohne Kapitel oder bei unbekannter Dauer werden keine Striche
angezeigt. Bei mehr als 200 Marken sind die Striche verkürzt, damit der
Fortschrittsbalken sichtbar bleibt. Randmarken bleiben innerhalb der Leiste; Kapitelbilder werden nicht
geladen. Die Marker werden nur bei Beginn der Wiedergabe oder geänderter Dauer
neu berechnet.

Referenz: Jellyfins [BaseItemDto](https://typescript-sdk.jellyfin.org/interfaces/generated-client.BaseItemDto.html)
und [ChapterInfo](https://typescript-sdk.jellyfin.org/interfaces/generated-client.ChapterInfo.html).
Die bestehende Detailroute wird weiterverwendet; keine zusätzliche Serverabfrage
während der Tastenserie.

Die portable Vorschau- und Fokuslogik liegt in [player_controls.rs](../src/player_controls.rs).
Lokale Dateien springen nach dem Loslassen einmal mit GStreamer; Jellyfin-Streams
werden am bestätigten Ziel neu vorbereitet. Dabei bleibt die App im Player und
hält das alte Video an. Ein einmalig konvertiertes Standbild liegt während des
Decoderwechsels hinter der Videoebene; der normale Videopfad wird nicht ständig
per CPU kopiert. Crop und Pixel-Seitenverhältnis werden beachtet. Ein MP4-Neustart
sucht zuerst im angehaltenen Decoder die Zielposition und beginnt erst danach
die gewünschte Wiedergabe. Das Standbild wird erst nach einem neuen Videobild
freigegeben; ein normaler Sprung führt nicht in die Menüansicht. Eine bereits
gewählte weitere Vorschau wartet mit dem nächsten Decoderwechsel, bis das neue
Bild verfügbar ist. So kann auch bei schnellen Kapitelaktionen kein noch
bildloser Player den gehaltenen Übergang ersetzen.

Scheitert die Vorbereitung, bleibt der alte Player erhalten und stellt seinen
Pausezustand wieder her. Zurück kann die Vorbereitung abbrechen; verspätete
Antworten dürfen den abgebrochenen Sprung nicht starten. Scheitert dagegen der
Start eines bereits vorbereiteten Ersatzstreams, erscheint eine ausdrückliche
Fehleransicht. Pausezustand und Fokus bleiben beim erfolgreichen Neuaufbau
erhalten. Alte Stop- und neue Startmeldung werden im Hintergrund geordnet;
weitere Ziele werden begrenzt vorgemerkt. USB und CEC liefern gedrückt, wiederholt
und losgelassen an dieselbe Logik; keine zusätzliche Roh-CEC-Tastenübersetzung.

## Nachweise und Grenzen

Native Format-/Clippy-/Core-/GUI-Prüfungen, Softwareansichten bei 1080p/720p,
lokale Wiedergabe und echter Jellyfin-Stream sind getrennt nachzuweisen. Die
physische Fernbedienung einschließlich angebotener Medientasten erfordert
Nutzerbeobachtung. Nicht jede TV-Fernbedienung überträgt eigene Spul-/Kapiteltasten;
alle Aktionen bleiben über Pfeile und OK erreichbar. Vollständige A/V-, CEC-/P2-,
Neustart- und M5-Abnahmen werden dadurch nicht geschlossen.
