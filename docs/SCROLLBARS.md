# Bildlaufleisten

Aktuelle Projektversion: [version.md](../version.md). Der Nutzer hat das
[gezeigte Konzept](concepts/scrollbar-concept.md) am 23.12.2026 freigegeben.

Eine schmale mintfarbene Leiste am rechten Rand des Inhalts zeigt an, dass mehr
Zeilen vorhanden sind als gleichzeitig sichtbar. Die dunkle Spur und die Länge
und Position des Schiebers zeigen den sichtbaren Anteil. Die Leiste erscheint
nur bei Überlänge. Mindesthöhe des Schiebers: 24 logische Pixel, Breite: 8 Pixel;
der Inhalt erhält Abstand, damit Bilder und weiße Fokusrahmen frei bleiben.

Die Leiste ist eine reine Anzeige. Pfeiltasten und OK behalten ihre Funktion;
es gibt keinen zusätzlichen Fokus, keine Pfeilbuttons und keine Mausbedienung.
Der Ausschnitt folgt weiterhin der Auswahl. Die Anzeige gilt für Menülisten,
Bibliotheksliste, Karten-/Posterraster und lokale Testmedien. Bei der Startseite
zeigt sie zwei von drei Rubriken an. Die horizontalen Titelzahlen bleiben daneben
sichtbar. Leere und vollständig sichtbare Listen erhalten keine Leiste.

In einer Bibliothek bezieht sich die Anzeige auf die **geladene Serverseite**.
Weitere Titel und Vorherige Titel wechseln weiterhin explizit die Seite. Die
Leiste behauptet keinen Ausschnitt über alle noch nicht geladenen Serverdaten.
In Rastern zählen auch unvollständige letzte Zeilen als eine Zeile.

Der Fortschrittsbalken der neuen Startseitenkarten beginnt links; sein Anteil
entspricht der gespeicherten Wiedergabeposition. Bildlaufleiste und
Wiedergabefortschritt bleiben getrennte Anzeigen.

Prüfungen und noch offene TV-Beobachtung: [Prüfplan](TEST_PLAN.md#54-bildlaufleisten).
