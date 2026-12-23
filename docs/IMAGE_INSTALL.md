# JellyBox-SD-Image auf einer neuen Karte testen

Das Image enthält Raspberry Pi OS Lite (64 Bit), JellyBox mit Grafikoberfläche,
die Laufzeitpakete und Autostart. Zielgerät ist ein Raspberry Pi 4 mit mindestens
2 GB RAM und einer MicroSD-Karte ab 16 GB. Die App startet ohne Desktop als
Benutzerdienst. Die synthetischen Testvideos enthalten Testbild und Testton.

Der GitHub-Build prüft Anwendung und Image-Datei. Ein erfolgreicher Build ersetzt
keinen Start-, Bild-, Ton- oder CEC-Test am Pi. Eine vorhandene Karte wird
beim Schreiben überschrieben; die bisher funktionierende Karte getrennt behalten.
Der Test ist mit dem vorhandenen Pi und einer neuen Karte oder mit einem weiteren
passenden Pi möglich. Karten nur bei geordnet ausgeschaltetem Pi wechseln.

## Herunterladen und vorbereiten

1. Aus demselben GitHub-Release die Datei `jellybox-…-arm64-client.img.xz`,
   `build-info.json`, `SHA256SUMS` und `New-ImagerManifest.ps1` in einen neuen
   gemeinsamen Ordner herunterladen. Keine Dateien verschiedener Läufe mischen.
2. In PowerShell im Downloadordner ausführen:

   ```powershell
   powershell -NoProfile -ExecutionPolicy Bypass -File .\New-ImagerManifest.ps1 -ImageDirectory .
   ```

   Das Skript vergleicht Größe und SHA256 des Images mit dem Buildnachweis und
   erstellt `jellybox-local.rpi-imager-manifest`. Es beschreibt keine Speicherkarte.
   Optional die Prüfsumme zusätzlich mit `Get-FileHash` und `SHA256SUMS` vergleichen.
3. Das Manifest mit Raspberry Pi Imager **2.x** öffnen. Falls Windows die Datei
   nicht zuordnet: Imager über seine Programmdatei mit dem Manifestpfad als
   Argument starten. Das Manifest ist nötig, damit Imager die Einrichtung dieses
   Cloud-Init-Images anbietet; die bloße Auswahl als beliebiges Image kann diese
   Einrichtung überspringen. Das Manifest bietet ausschließlich Raspberry Pi 4 an
   und wählt den JellyBox-Eintrag bereits aus.
4. **Raspberry Pi 4** wählen. Bei **Betriebssystem** muss **JellyBox mit der Version
   dieses Downloads** stehen. Den angebotenen JellyBox-Eintrag verwenden. Eine erneute
   Dateiauswahl über **Eigenes Image / Benutzerdefiniertes Image** entfernt die Angaben
   zur Einrichtung; in diesem Fall Imager schließen und das Manifest erneut öffnen.
5. Die **für den neuen Test bestimmte Karte** wählen. Das App-Konto **jellybox**
   ist bereits eingerichtet. Für LAN-Betrieb kann die Benutzeranpassung entfallen.
   Bei WLAN/SSH-Anpassung gegebenenfalls einen **getrennten Wartungsnutzer** mit
   eigenem Passwort einrichten, beispielsweise `wartung`. Weder `jellybox` noch
   `root` dafür verwenden. Imager-Daten verändern das App-Konto nicht.
6. Hostname, WLAN und gewünschte SSH-Anmeldemethode kontrollieren. SSH bleibt ohne
   Aktivierung abgeschaltet; der App-Nutzer darf sich auch dann nicht per SSH
   anmelden. Keine Geräte-/Sitzungskonfiguration des ersten Pi kopieren.
   Anschließend Schreiben und Verifizieren abwarten.

Das öffentliche Image hat ein passwortgesperrtes App-Konto. Die ausdrücklich
vorbereitete lokale Testkopie verwendet die vereinbarte Vorgabe für die lokale
Konsolenanmeldung; sie ist als `local_test_personalization` im Buildnachweis
markiert. Wartungszugang und Testpasswort sind getrennt. Details:
[Image-Nutzer](IMAGE_USER.md). Diese Anleitung beschreibt den neuen festen Nutzer;
ältere Image-Releases behalten ihren bisherigen Imager-Benutzerablauf.

## Erster Start

1. Karte einsetzen, HDMI und bei Bedarf USB-Tastatur anschließen. Für die erste
   Einrichtung ist LAN hilfreich; eingerichtetes WLAN ist ebenfalls möglich.
   Der erste Start richtet das System und den Benutzerdienst ein und dauert länger.
   Das Betriebssystem erzeugt dabei für diesen Pi eigene SSH-Hostschlüssel. Diese
   Schlüssel bleiben bei weiteren Neustarts erhalten und werden nicht mitgeliefert.
2. JellyBox startet automatisch. Der feste Nutzer jellybox mit UID 1000 erhält die
   Geräteberechtigungen für Bild, Ton und Eingabe. Die App läuft ohne Rootrechte.
3. Jellyfin wird im lokalen Netz gesucht. Den eigenen Server wählen und Quick
   Connect im eigenen Jellyfin-Konto freigeben. Die neue Sitzung bleibt auf diesem Pi.
4. Falls die Serversuche keine Antwort liefert: Im aktuellen GUI-Stand unter
   **Einstellungen → Serververwaltung → Adresse manuell eingeben** die Serveradresse
   setzen, Verbindung prüfen und dort Quick Connect starten. Der aktuelle
   [GUI-Prüfstand](TEST_PLAN.md#41-serververwaltung-und-kopfzeile) benennt Version und
   tatsächliche Aktivierung; ältere Image-Downloads enthalten diese Erweiterung noch nicht.
   Alternativ vor dem ersten Start auf der sichtbaren Bootpartition
   `jellybox-config.json` bearbeiten:

   ```json
   {"server_url": "http://DEIN-SERVER:8096"}
   ```

   Nur eine Serveradresse, keine Passwörter oder Zugriffstoken eintragen. Nach der
   Ersteinrichtung liegt diese Einstellung im Benutzerverzeichnis unter
   `~/.config/jellybox/image.json`; Änderungen dort wirken beim nächsten Appstart,
   solange noch keine Serverzuordnung über die neue GUI gespeichert wurde. Die
   [Serververwaltung](SERVER_NAVIGATION.md) hat danach Vorrang und erhält auch das
   ausdrückliche Entfernen einer Zuordnung über Neustarts hinweg.

## Prüfen und Hilfe bei Problemen

- Startet das Menü einschließlich Versions- und IP-Anzeige? Lassen sich Anmeldung,
  Bibliothek, Posteransichten und Wiedergabe bedienen? Bildformat und hörbaren Ton prüfen.
- TV-CEC einschalten und den Pi als HDMI-Quelle wählen. Pfeile, OK, Zurück und
  Play/Pause prüfen. Ein GitHub-Test kann die CEC-Reaktion des Fernsehers nicht prüfen.
- Pi geordnet neu starten und Autostart sowie gespeicherte Einstellungen kontrollieren.
- Bei SSH-Zugriff als Wartungsnutzer: `sudo systemctl status user@1000.service`
  und `sudo journalctl -b _SYSTEMD_USER_UNIT=jellybox.service` lesen den Appzustand.
  `sudo journalctl -u jellybox-first-boot.service -b` zeigt die Ersteinrichtung.
  `bash /boot/firmware/jellybox-diagnose.sh` liest den Image-Buildmarker aus.
- Meldet der Erststart ein inkonsistentes festes Konto, Image-Build und Journal
  prüfen. Einen weiteren Imager-Benutzer anzulegen ersetzt das App-Konto nicht.
- Die Menüfunktion Ausschalten benötigt auf jedem neuen Pi eine eng begrenzte
  Polkit-Freigabe. Diese wird im Image nicht stillschweigend erteilt. Zunächst mit
  `python3 /usr/lib/jellybox/poweroff_policy.py --help` die Vorschau-/Installationsoptionen
  lesen, Regel für den App-Benutzer jellybox prüfen und als Wartungsnutzer lokal mit sudo installieren.
  Bis dahin zum Herunterfahren `sudo systemctl poweroff` verwenden.

Bei Rückmeldungen Version und Quellkennung aus `build-info.json` nennen. Sitzungen,
Passwörter und komplette private Konfigurationsdateien nicht veröffentlichen.
