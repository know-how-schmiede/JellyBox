# JellyBox-SD-Image auf einem zweiten Pi testen

Das Image enthält Raspberry Pi OS Lite (64 Bit), JellyBox mit Grafikoberfläche,
die Laufzeitpakete und Autostart. Zielgerät ist ein Raspberry Pi 4 mit mindestens
2 GB RAM und einer MicroSD-Karte ab 16 GB. Die App startet ohne Desktop als
Benutzerdienst. Die synthetischen Testvideos enthalten Testbild und Testton.

Der GitHub-Build prüft Anwendung und Image-Datei. Ein erfolgreicher Build ersetzt
keinen Start-, Bild-, Ton- oder CEC-Test am zweiten Pi. Eine vorhandene Karte wird
beim Schreiben überschrieben; die Karte des funktionierenden ersten Pi behalten.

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
5. Die **für den zweiten Pi bestimmte Karte** wählen. Danach die Anpassung durchlaufen:
   Hostname, **normaler Benutzer**, Passwort, WLAN und SSH. Als Benutzer beispielsweise
   **pi** wählen und ein eigenes Passwort vergeben. **root ist hierfür ungeeignet**:
   JellyBox startet als normaler Benutzer mit UID 1000; ein Root-Konto ersetzt diesen
   Benutzer nicht. Zur späteren Diagnose **SSH aktivieren** und die gewünschte
   Anmeldemethode wählen. Zugangsdaten ausschließlich im Imager eingeben.
6. In der Zusammenfassung Benutzer, WLAN und aktiviertes SSH kontrollieren. Falls diese
   Anpassungsschritte fehlen, noch nicht schreiben: zurück zur Betriebssystemauswahl
   gehen und den JellyBox-Eintrag prüfen. Keine Geräte- oder Sitzungskonfiguration des
   ersten Pi kopieren. Anschließend Schreiben und Verifizieren abwarten.

## Erster Start

1. Karte einsetzen, HDMI und bei Bedarf USB-Tastatur anschließen. Für die erste
   Einrichtung ist LAN hilfreich; eingerichtetes WLAN ist ebenfalls möglich.
   Der erste Start richtet das System und den Benutzerdienst ein und dauert länger.
   Das Betriebssystem erzeugt dabei für diesen Pi eigene SSH-Hostschlüssel. Diese
   Schlüssel bleiben bei weiteren Neustarts erhalten und werden nicht mitgeliefert.
2. JellyBox startet automatisch. Der Imager-Benutzer mit UID 1000 erhält die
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
- Bei SSH-Zugriff: `systemctl --user status jellybox.service` und
  `journalctl --user -u jellybox.service -b` zeigen den Appzustand. Die einmalige
  Einrichtung protokolliert `journalctl -u jellybox-first-boot.service -b`.
  `bash /boot/firmware/jellybox-diagnose.sh` liest den Image-Buildmarker aus.
- Wenn auf der Konsole eine fehlende Benutzer-Einrichtung gemeldet wird, fehlt der
  normale Imager-Benutzer. Die Meldung nennt den nächsten Schritt; JellyBox startet
  nicht als root. Die erste Systemeinrichtung und die App müssen getrennt geprüft werden.
- Die Menüfunktion Ausschalten benötigt auf jedem neuen Pi eine eng begrenzte
  Polkit-Freigabe. Diese wird im Image nicht stillschweigend erteilt. Zunächst mit
  `python3 /usr/lib/jellybox/poweroff_policy.py --help` die Vorschau-/Installationsoptionen
  lesen, Regel für den eigenen Benutzernamen prüfen und lokal mit sudo installieren.
  Bis dahin zum Herunterfahren `sudo systemctl poweroff` verwenden.

Bei Rückmeldungen Version und Quellkennung aus `build-info.json` nennen. Sitzungen,
Passwörter und komplette private Konfigurationsdateien nicht veröffentlichen.
