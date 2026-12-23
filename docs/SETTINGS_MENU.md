# Einstellungen mit Kategorien

Aktuelle Projektversion: [version.md](../version.md). Das am 23.12.2026 gezeigte
[Konzept](concepts/settings-concept.md) wurde ausdrücklich vom Nutzer freigegeben.

Einstellungen öffnet eine Übersicht. Die ausgewählte Kategorie ist mintfarben
mit dunkler Schrift und weißem Rahmen. Rechts erklärt eine kurze Vorschau den
Inhalt; sie erhält keinen eigenen Fokus. › kennzeichnet eine eigene Unterseite.

| Kategorie | Inhalt |
| --- | --- |
| Darstellung und Bibliothek › | Ansicht, Kacheln pro Zeile, Titel pro Seite; Speichern und Verwerfen |
| Startseite › | Titelzahl für Angefangene Filme, Neu auf dem Server und Favoriten; Speichern und Verwerfen |
| Server und Anmeldung › | Serververbindung, Suche und Adresse, Quick Connect, Abmelden, gespeicherten Server entfernen |
| Fernbedienung › | TV-Fernbedienung jetzt verbinden über die vorhandene begrenzte CEC-Neuverbindung |
| Pi und System › | Vorhandene lokale Systeminformationen und Aktualisieren |
| Hilfe und Bedienung › | Tastatur-/Fernbedienungs- und Playerhilfe samt aktuellem Eingabestatus |
| Zurück | Zum ursprünglichen Inhalt zurückkehren |

Unterseiten sind eigenständige Seiten. Zurück führt zur zugehörigen Kategorie.
Speichern übernimmt die Werte der geöffneten Kategorie atomar; andere Entwürfe
werden dabei nicht mitgespeichert. Ein Schreibfehler bleibt auf der Seite sichtbar
und lässt den gespeicherten Stand unverändert. Verwerfen und Zurück aus einer
Werteseite verwerfen den Entwurf. Die Übersicht enthält selbst keine veränderbaren
Werte. Hilfe und Systeminformationen schreiben keine Einstellungen.

Nach Änderung der Titel pro Seite wird die Bibliothek bei der Rückkehr zur
Titelliste passend zum bisherigen absoluten Titel neu geladen. Neue
Startseitenzahlen führen bei der Rückkehr zur Startseite zu einem erneuten Abruf.
Ohne solche Änderungen bleiben geladener Inhalt und Auswahl erhalten. Die
Rückkehr aus Titeldetails stellt deren eigene Seite wieder her. Ausschalten ist
weiterhin eine eigene bestätigungspflichtige Aktion.

Die Eingabe bleibt ↑/↓ und OK; ←/→ ändert Werte in den beiden Werteseiten.
Längere Übersichten verwenden die [passive Bildlaufleiste](SCROLLBARS.md).
[Startseite](HOME_SCREEN.md), [Bibliotheksansichten](LIBRARY_VIEWS.md),
[Serverabläufe](SERVER_NAVIGATION.md), [Prüfplan](TEST_PLAN.md#55-gegliederte-einstellungen).
