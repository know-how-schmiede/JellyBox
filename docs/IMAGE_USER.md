# Fester Benutzer für das JellyBox-Image

Aktuelle Projektversion: [version.md](../version.md). Bewertung des Nutzerwunsches
nach einem vorgegebenen Installationsnutzer; keine ausgeführte Konto-, SSH- oder
Image-Umstellung. Bestehende Geräte und ihr Entwicklungszugang bleiben erhalten.

## Beauftragter nächster Schritt auf dev

Nach der grundsätzlichen Navigationsbestätigung beauftragt der Nutzer zuerst die
Übernahme des aktuellen App-Stands nach `main` und ein neues Image. Anschließend
sind der feste Anwendungsnutzer `jellybox` und die gewünschte Testpasswort-Vorgabe
im nächsten Entwicklungsschritt auf `dev` umzusetzen. Diese Folgearbeit ist
vorgemerkt. Die Main-Übernahme und das neue Image sind inzwischen abgeschlossen;
[Nachweise](TEST_PLAN.md#49-main-image-nach-navigationsprobe). Dieses Image behält
den bisherigen Benutzerablauf.
Der konkret genannte Passwortwunsch bleibt in der ausgeschlossenen lokalen
Auftragskonfiguration und wird nicht als Zugangsdatum in der Dokumentation geführt.

Die folgende Erstbewertung bleibt als Empfehlung erhalten. Die neue Nutzerpriorität
ersetzt ihre Passwortempfehlung als Umsetzungsvorgabe: Benutzeranlage, Passwort,
Imager-Verhalten und Erststart müssen gemeinsam umgesetzt und geprüft werden.
SSH-Voreinstellung und Wartungsrechte dabei ausdrücklich dokumentieren; keine
Umbenennung oder Passwortänderung auf dem vorhandenen Entwicklungs-Pi ableiten.

## Ergebnis der Erstbewertung

Ein fester Anwendungsnutzer `jellybox` ist für ein Geräte-Image sinnvoll: feste
Dateipfade, vorhersehbare Dateirechte und automatischer App-Start, ohne beim
Schreiben einen Benutzernamen auswählen zu müssen. Dafür ist kein gemeinsames
Passwort erforderlich. Empfehlung: Anwendungsnutzer vorgeben, Passwortanmeldung
sperren, SSH zunächst deaktiviert lassen und optional einen persönlichen
Administrationszugang mit Schlüssel einrichten.

Ein auf allen Karten identisches öffentlich bekanntes Passwort spart zwar eine
Eingabe, eröffnet bei aktivierter SSH-Passwortanmeldung aber auch anderen Geräten
im LAN denselben Zugang. Der App-Nutzer kann seine Jellyfin-Sitzung und
Einstellungen lesen; mit zusätzlichen Administratorrechten wären auch
Systemänderungen möglich. Das Risiko hängt damit wesentlich von SSH und den
Rechten ab, nicht nur vom Benutzernamen. Für ein bewusst isoliertes Testgerät ist
ein gemeinsames Testpasswort technisch möglich; es ist keine gute Vorgabe für
ein allgemein herunterladbares Image.

Raspberry Pi hat den früheren Standardnutzer aus seinen Images entfernt.
Die [offizielle Erläuterung](https://www.raspberrypi.com/news/raspberry-pi-bullseye-update-april-2022/)
begründet die Umstellung und unterscheidet Benutzernamen und Zugangsdaten.
Die aktuelle [SSH-Anleitung](https://www.raspberrypi.com/documentation/computers/remote-access.html)
beschreibt Passwort- und Schlüsselauthentisierung sowie den standardmäßig
deaktivierten SSH-Server. Diese Aussagen betreffen Raspberry Pi OS; das konkrete
JellyBox-Image muss seine eigene Voreinstellung gesondert nachweisen.

## Geprüfter derzeitiger Ablauf

- [build_client_image.py](../tools/build_client_image.py) akzeptiert im Basisimage
  genau das gesperrte `pi`-Skelett mit UID 1000 und `nologin`. Ein bereits
  personalisiertes Basisimage wird zurückgewiesen. Es wird kein Passwort erzeugt.
- [jellybox-first-boot.py](../image/jellybox-first-boot.py) wartet auf einen
  eingerichteten Nutzer mit UID 1000, passendem Home und gültiger Shell. Erst dann
  richtet es Gruppen, App-Konfiguration, Benutzerdienst und Linger ein.
- Imager-Konfiguration, lokale Anmeldung, Autostart und der bestätigte
  Entwicklungsnutzer sind unterschiedliche Dinge. Nur im Skript einen Namen
  zu ersetzen würde den derzeitigen Erststartvertrag verletzen.

## Umsetzungsplan für die Dev-Folgearbeit

1. Festen Nutzer samt Home und der beauftragten Testpasswort-Vorgabe im Image
   einrichten. Die Passwortwahl ausdrücklich als Vorgabe des Testimages behandeln;
   keine persönlichen Sitzungstoken oder privaten SSH-Schlüssel einbetten.
   Personenbezogene Einstellungen weiterhin erst am Gerät erfassen.
2. Erststart und Imager-Anpassung gemeinsam ändern: keine Umbenennung oder
   Überschreibung des App-Kontos durch optional gesetzte Administrationsdaten.
3. App-Autostart ohne interaktive Anmeldung prüfen; erforderliche Grafik-,
   Eingabe-, Ton- und begrenzte Ausschaltrechte passend einrichten.
4. Optionalen Wartungszugang getrennt behandeln. Ein abgeschalteter SSH-Server
   darf die spätere Einrichtung eines persönlichen Zugangs nicht verhindern.
5. Frische Karte ohne Imager-Benutzereingabe sowie Karte mit optionaler
   Einrichtung jeweils einschließlich Neustart, Netzwerk, Fernbedienung und
   Rückkehr prüfen. Kein Passwort oder Nutzerwechsel auf dem vorhandenen Pi
   als Ersatz für diesen Image-Test.

LAN/WLAN und die Jellyfin-Anmeldung bleiben gerätespezifisch. Ein fester
Anwendungsnutzer beseitigt die Benutzerabfrage; WLAN-Zugang und Quick Connect
werden dadurch nicht automatisch eingerichtet. Diese Bewertung startet weder
einen Image-Build noch ein Neuschreiben der SD-Karte.
