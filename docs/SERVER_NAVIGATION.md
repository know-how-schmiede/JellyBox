# Serververwaltung und Kopfzeile

Aktuelle Projektversion: [version.md](../version.md). Prüfstand und tatsächliche
Aktivierung: [Prüfplan](TEST_PLAN.md#41-serververwaltung-und-kopfzeile).

## Verbindung nach dem Einschalten

JellyBox prüft einen gespeicherten Server im Hintergrund. Bei vorübergehenden
Netzwerkproblemen wird die Prüfung begrenzt wiederholt. Während der Wartezeit
bleiben Abbrechen und die obere Navigation erreichbar. Eine unterbrochene
Netzverbindung löscht keine Anmeldung. Nach dem letzten Versuch werden ein
verständlicher Fehler, erneuter Verbindungsversuch und Serververwaltung angeboten.
Ungültige Adressen und abgelehnte Anmeldungen werden getrennt behandelt.

Die automatische Suche wird bei ausbleibender Antwort ebenfalls begrenzt
wiederholt. Sie benötigt erreichbare Jellyfin-Broadcast-Antworten im Netz;
eine manuelle Adresse bleibt deshalb als gleichwertiger Weg verfügbar.

## Einstellungen → Server und Anmeldung

Ein aktiver Server wird verwaltet. Die Seite bietet:

- Verbindung prüfen beziehungsweise herstellen.
- Automatisch nach Servern suchen und einen gefundenen Eintrag wählen.
- Adresse manuell eingeben und dauerhaft übernehmen.
- Quick Connect starten sowie die aktuelle Anmeldung abmelden.
- Gespeicherten Server nach Bestätigung entfernen; Abbrechen ist vorausgewählt.

Ohne Protokoll wird eine Eingabe wie `192.0.2.10` als HTTP-Adresse mit Port 8096
behandelt. Ein anderer Port kann ausdrücklich angegeben werden. Vollständige
HTTP-/HTTPS-Adressen mit einem Server-Unterpfad werden ebenfalls unterstützt.
Zugangsdaten und URL-Abfrageparameter sind in der Serveradresse nicht erlaubt.

Die Bildschirmtastatur lässt sich mit Pfeilen und OK bedienen. USB-Tastatur:
Text eingeben, Rücktaste löscht, Enter übernimmt, Escape verwirft. Die Abbildung
der USB-Zeichen folgt der bisherigen deutschen Tastaturreferenz. Bei der
Fernbedienung stehen auch Groß/Klein, Protokolle und der übliche Port als Tasten
zur Verfügung. Ungültige Eingaben bleiben zur Korrektur sichtbar.

Die Adresse liegt als `server-settings.json` neben der privaten Sitzungsdatei,
atomar und mit Modus 0600 geschrieben. Eine fehlende Datei übernimmt einmalig die
bisherige Sitzung beziehungsweise das Startargument als Ausgangspunkt. Eine
ausdrücklich entfernte Zuordnung wird beim nächsten Start nicht aus dem alten
Startargument oder Image-Standard zurückgeholt. Anmeldedaten bleiben im bisherigen
geschützten Sitzungsspeicher. Entfernen betrifft die lokale Adresse und Anmeldung;
der Jellyfin-Server und seine Medien bleiben erhalten.

## Menüzeile

Die Zeile des vorhandenen Logos enthält in dieser Reihenfolge:

**Startseite · Filme · Sammlungen · Serien · Suche · Einstellungen · Ausschalten**

Rechts steht die lokale Uhrzeit des Pi als Stunden und Minuten. Logo und Uhr
erhalten keinen Eingabefokus. Der bisherige Text „Mediathek“ entfällt in der
Kopfzeile. Der Navigationspfad, beispielsweise „Bibliotheken › Filme“, steht mit
Abstand darunter. Die Versions-/LAN-/WLAN-Zeile bleibt erhalten.

Aus der ersten Inhaltszeile führt Hoch zur Menüzeile. Links/Rechts wählen dort
eine Aktion, OK öffnet sie; Runter oder Zurück kehrt zum bisherigen Inhaltsfokus
zurück. Die aktive Seite wird mintfarben unterstrichen, der aktuelle Fokus erhält
unabhängig davon einen weißen Rahmen. Bearbeitung und Löschbestätigung behalten
ihren eigenen Fokus. Während der Wiedergabe gelten weiterhin die Player-Tasten.

Startseite öffnet die [drei Filmrubriken](HOME_SCREEN.md); die freigegebenen
Bibliotheken bleiben über die untere Aktion erreichbar. Filme, Sammlungen und Serien
fragen die entsprechenden Jellyfin-Inhalte über alle freigegebenen Bibliotheken
ab. Sammlungen und Serien bleiben als Ordner weiter navigierbar. Suche öffnet
eine Texteingabe und zeigt echte Serverergebnisse. Seitengröße, Liste, Poster und
Posterkarten verwenden weiter die vorhandenen Anzeigeeinstellungen und Bildlimits.
Einstellungen enthalten die Kategorie Server und Anmeldung; Ausschalten öffnet die vorhandene
Bestätigung und verwendet die bereits eingerichteten Systemrechte.

## Nachweise und Grenzen

Die Softwareprüfungen decken verzögerten Serverstart, Abbruch, Adressvalidierung,
dauerhaftes Entfernen, Navigation und begrenzte Serverabfragen ab. Softwarebilder
bei 1080p und 720p prüfen die Anordnung. Ein nativer Build oder ein Softwarebild
ersetzt keine physische TV-/Fernbedienungs- oder Bild-/Tonabnahme. Tatsächliche
Ergebnisse und verbleibende Prüfungen stehen im verlinkten Prüfplan.

Der geprüfte Kandidat ist auf dem bestätigten Entwicklungs-Pi aktiviert; der zweite
Pi bleibt auf dem bisherigen Image. Ergebnisse und offene Sicht-/Bootprüfungen
stehen im oben verlinkten Prüfplan.

## Einstellungsstruktur

Die freigegebene Kategorieübersicht und die aktuellen Rückwege stehen unter
[Einstellungen](SETTINGS_MENU.md). Sie ersetzt das frühere flache Einstellungsmenü.
