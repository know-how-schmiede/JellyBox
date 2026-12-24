# Fester Benutzer für das JellyBox-Image

Aktuelle Projektversion: [version.md](../version.md). Der feste Image-Nutzer ist
implementiert; tatsächliche Build- und Gerätenachweise im
[Prüfplan](TEST_PLAN.md#51-fester-image-nutzer-und-neues-testimage).
Bestehende Pi-Konten und ihr Entwicklungszugang werden nicht verändert.

## Beauftragter nächster Schritt auf dev

Der Nutzer hat den festen Anwendungsnutzer `jellybox` samt konkreter
Testpasswort-Vorgabe nach dem Main-Image der Navigation beauftragt. Nach Bestätigung
der sechs Oberflächenkorrekturen auf dem Pi am 23.12.2026 wird dieser Auftrag
gemeinsam mit dem neuen Dev-Testimage umgesetzt. Das bisher veröffentlichte
Main-Image behält seinen damaligen Benutzerablauf. Die frühere Empfehlung eines
gesperrten Passworts gilt für öffentliche Artefakte; der Nutzer hat für sein
lokales Testimage ausdrücklich die hinterlegte Passwortvorgabe gewählt.

## Konten und Rechte im neuen Image

- Die App läuft immer als `jellybox`, UID 1000, mit Home `/home/jellybox` und Bash.
  Das Home ist privat (0700). Grafik, Eingabe und Ton erhalten die Gruppen video,
  render, input, audio. Linger und Benutzerdienst starten die App ohne Login.
- Das App-Konto hat keine sudo-Rechte und erhält keinen SSH-Login. SSH bleibt
  ohne optionale Einrichtung abgeschaltet; `DenyUsers jellybox` schützt das
  App-Konto auch bei später aktiviertem SSH. Persönliche Sitzungen entstehen erst
  durch Jellyfin Quick Connect am jeweiligen Gerät.
- Ohne Imager-Anpassung ist kein weiterer Benutzer erforderlich. Eine optionale
  Imager-Anmeldung erzeugt einen getrennten Wartungsnutzer mit eigener UID,
  eigenem Home und selbst gewählten Zugangsdaten. `jellybox` ist dafür reserviert;
  auch `root` nicht als Wartungsnutzer wählen. Die Wartungsgruppe sudo verlangt
  das eigene Passwort; eine allgemeine NOPASSWD-Regel wird nicht erzeugt.
- Cloud-init behält die Pi-spezifische Netzwerk-/Tastaturbehandlung. Sein
  JellyBox-Distroadapter verwendet für weitere Konten die vorhandene Debian-
  Benutzeranlage statt der Pi-Umbenennung von UID 1000. Ein Versuch, den
  reservierten App-Namen, seine UID oder sein Home zu konfigurieren, wird vor
  einer Kontoänderung abgewiesen. Die interaktive Pi-Benutzereinrichtung ist maskiert.

Neue Images enthalten die eng begrenzte Ausschaltregel für jellybox.service
bereits beim Bau. „Jetzt ausschalten“ benötigt damit keine SSH-Nacharbeit.
Die App bleibt ohne sudo-Rechte; Bestätigung im Menü und tatsächlicher
Halt-/Wiederanlaufnachweis bleiben erforderlich. Ältere Images bis 0.1.32
benötigten die lokale Einrichtung nach [Menüfunktionen](MENU_SYSTEM.md).

## Testpasswort und öffentliche Artefakte

Die konkrete Passwortwahl liegt ausschließlich in der ausgeschlossenen lokalen
Auftragskonfiguration. Der öffentliche GitHub-Build enthält das feste Konto mit
gesperrter Passwortanmeldung und keine privaten Zugangsdaten. Für den ausdrücklich
beauftragten lokalen Test ergänzt
[personalize_test_image.py](../tools/personalize_test_image.py) die Vorgabe in
einer neuen Kopie des vollständig geprüften Images. OpenSSL erzeugt den
Passworthash über Standardeingabe; weder Passwort noch Hash werden protokolliert,
als Kommandoargument übergeben oder in Quellen/Buildmetadaten geschrieben.

Die lokale Imagekopie enthält notwendigerweise den Hash in `/etc/shadow`. Sie ist
als lokales Testimage markiert, hat eigene Image-Prüfsummen und darf nicht als
allgemeiner Download veröffentlicht werden. Der Releaseprüfer weist solche
Artefakte zurück. Die Zugangsdaten dienen der lokalen Konsolenanmeldung; ein
optionaler SSH-Wartungszugang benutzt eigene Daten. Der ursprüngliche geprüfte
Build wird nicht überschrieben.

## Prüfgrenzen

Der Image-Build prüft die tatsächliche Cloud-init-Nutzerbehandlung in getrennten
Overlays ohne Anpassung und mit einem Imager-förmigen Wartungsnutzer. Je zwei
Systemd-Boots prüfen Autostart ohne Login sowie neue und rebootstabile
SSH-Hostschlüssel. Nur der Playerprozess wird simuliert. Die spätere lokale
Passwortänderung betrifft allein das gesperrte App-Konto; Dateirechte, andere
Konten, App und Geräteidentität bleiben erhalten.

Frische Karte, vollständiger Imager-/Cloud-init-Boot, lokale Passwortanmeldung,
LAN/WLAN, Bild, Ton, Fernbedienung und Neustart brauchen weiterhin die echte
Pi-/Nutzerbeobachtung. WLAN und Quick Connect bleiben gerätespezifisch.
