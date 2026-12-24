# JellyBox installieren

Diese Anleitung führt dich unter Windows vom Download bis zum ersten Film.
Das vorbereitete Image enthält Raspberry Pi OS Lite, JellyBox und den Autostart.
Du brauchst keinen eigenen App-Build und keinen Desktop auf dem Pi.

Am 24.12.2026 wurde die erfolgreiche Installation des veröffentlichten Images
0.1.38 vom Nutzer bestätigt. Verwende für deinen eigenen Versuch ein
veröffentlichtes SD-Image und beachte dessen Hinweise.

## 1. Alles bereitlegen

Du brauchst einen Raspberry Pi 4 Model B mit mindestens 2 GB RAM, ein geeignetes
Netzteil, ein Micro-HDMI-auf-HDMI-Kabel und einen Fernseher oder Monitor.
Hinzu kommen eine MicroSD-Karte ab 16 GB, Kartenleser und Windows-Rechner.
Eine USB-Tastatur erleichtert die erste Bedienung.

Der Pi und dein vorhandener Jellyfin-Server müssen sich erreichen können.
Für den Einstieg ist ein LAN-Kabel praktisch; WLAN lässt sich vor dem ersten
Start im Imager vorbereiten. Halte auch dein Jellyfin-Konto bereit.

Installiere [Raspberry Pi Imager](https://www.raspberrypi.com/software/) in
Version 2.x auf dem Windows-Rechner. Die Anwendung schreibt das Image auf die
Speicherkarte und prüft anschließend die Übertragung.

**Die ausgewählte Karte wird beim Schreiben vollständig gelöscht.** Sichere
vorher benötigte Dateien und behalte eine funktionierende Karte möglichst separat.

## 2. JellyBox herunterladen

Öffne die [JellyBox-Downloads](https://github.com/know-how-schmiede/JellyBox/releases)
und wähle das neueste veröffentlichte **SD-Image-Test**-Release. Vorabversionen
sind mit „Pre-release“ gekennzeichnet. Die Projektversion im Quellcode kann schon
weiter sein als das zuletzt veröffentlichte Image.

Unter **Assets** desselben Releases lädst du diese vier Dateien in einen
gemeinsamen Ordner herunter:

| Datei | Wofür sie gebraucht wird |
| --- | --- |
| `jellybox-…-arm64-client.img.xz` | Das vollständige Image für die Karte; nicht vorab entpacken |
| `build-info.json` | Versions-, Größen- und Prüfsummennachweis |
| `SHA256SUMS` | Zusätzliche Prüfsummenübersicht |
| `New-ImagerManifest.ps1` | Erstellt die lokale Image-Auswahl für Raspberry Pi Imager |

Verwende das **Client-Image**, nicht ein älteres `bootstrap`-Grundsystem ohne App.
Mische keine Dateien aus verschiedenen Releases.

## 3. Image-Auswahl vorbereiten

1. Öffne den Downloadordner im Windows-Explorer.
2. Klicke in die Adressleiste, tippe `powershell` und drücke Enter.
3. Führe im geöffneten Fenster diese Zeile aus:

   ```powershell
   powershell -NoProfile -ExecutionPolicy Bypass -File .\New-ImagerManifest.ps1 -ImageDirectory .
   ```

Das Skript vergleicht Größe und SHA256-Prüfsumme der Image-Datei mit dem
Buildnachweis. Bei Erfolg liegt daneben `jellybox-local.rpi-imager-manifest`.
Es wird nur diese Datei erstellt; es wird noch keine Karte beschrieben. Die
Ausführungsfreigabe gilt für diesen Skriptaufruf.

Falls das Skript einen Fehler meldet, korrigiere zuerst den genannten Download
oder Ordner. Ein verschobener Downloadordner benötigt ein neu erzeugtes Manifest.

## 4. Raspberry Pi Imager einrichten

Doppelklicke `jellybox-local.rpi-imager-manifest`. Wenn Windows die Datei nicht
zuordnet, öffne Raspberry Pi Imager und verwende **App Options → Content
Repository → EDIT → Use custom file**. Wähle das Manifest und anschließend
**APPLY & RESTART**. Die Bezeichnungen können je nach Sprache etwas abweichen.
Dieser Weg wird in der [offiziellen Manifest-Anleitung](https://github.com/raspberrypi/rpi-imager/blob/main/doc/local_json/README.md) beschrieben.

1. Wähle **Raspberry Pi 4** als Gerät.
2. Unter Betriebssystem muss der **JellyBox-Eintrag mit der Version deines
   Downloads** erscheinen. Wähle diesen Eintrag.
3. Wähle die richtige MicroSD-Karte. Vergleiche Größe und Laufwerksangabe mit
   deiner Karte, bevor du fortfährst.

Wähle die Image-Datei danach nicht erneut über **Eigenes Image / Use custom**.
Dabei können die Informationen für die Anpassung verloren gehen. Falls das
passiert ist, öffne das Manifest erneut.

### LAN, WLAN und optionaler Wartungszugang

Für **LAN ohne Fernzugriff** kannst du die Benutzeranpassung überspringen.
Das App-Konto `jellybox` ist bereits eingerichtet und die Oberfläche startet
ohne Linux-Anmeldung.

Für **WLAN** hinterlegst du im Imager deinen Netzwerknamen und dein WLAN-Passwort.
Wenn der Anpassungsdialog dabei Benutzerdaten verlangt, richte einen getrennten
Wartungsnutzer mit selbst gewähltem Namen und Passwort ein, zum Beispiel `wartung`.
Verwende dafür weder `jellybox` noch `root`.

**SSH ist optional und standardmäßig aus.** Aktiviere es nur, wenn du den Pi
später aus der Ferne verwalten möchtest. Auch dann erfolgt die Anmeldung über
deinen eigenen Wartungsnutzer. Das feste App-Konto hat im öffentlichen Image ein
gesperrtes Passwort und erlaubt keine SSH-Anmeldung. Zum Fernsehen brauchst du
diesen Wartungszugang nicht.

## 5. Karte schreiben und prüfen

Kontrolliere die Zusammenfassung: **Raspberry Pi 4**, richtige JellyBox-Version
und die tatsächlich vorgesehene MicroSD-Karte. Bestätige erst dann das Löschen.

Lass **Schreiben und Verifizieren** vollständig fertig werden. Wird ein Fehler
gemeldet, verwende die Karte noch nicht als fertige Installation. Nach erfolgreichem
Abschluss sicher auswerfen und aus dem Kartenleser nehmen.

Eine [bebilderte frühere Schreibprobe](SD_KARTE_SCHREIBEN.md) zeigt einzelne
Imager-Dialoge. Sie bezieht sich auf ein altes Grundsystem; für Image-Auswahl,
Benutzer und Netzwerk gilt die vorliegende aktuelle Anleitung.

## 6. Pi anschließen und starten

1. Setze die Karte in den ausgeschalteten Pi ein.
2. Schließe HDMI, eine USB-Tastatur und bei LAN-Nutzung das Netzwerkkabel an.
3. Schalte den Fernseher ein und wähle den HDMI-Eingang des Pi.
4. Verbinde den Pi mit dem Netzteil. Beim ersten Start wird die Einrichtung
   abgeschlossen; warte, bis JellyBox erscheint.

JellyBox startet automatisch. Ein Linux-Benutzername oder Linux-Passwort muss
für die App nicht eingegeben werden.

## 7. Mit Jellyfin verbinden

Wähle den gefundenen Jellyfin-Server aus. Wird er nicht gefunden, öffne
**Einstellungen → Server und Anmeldung → Adresse manuell eingeben**.
Trage die erreichbare Serveradresse samt gegebenenfalls benötigtem Port ein,
zum Beispiel `http://DEIN-SERVER:8096`.

Starte **Quick Connect**. JellyBox zeigt einen Anmeldecode:

1. Öffne Jellyfin auf deinem Handy oder im Browser und melde dich mit deinem
   vorhandenen Jellyfin-Konto an.
2. Öffne dort **Einstellungen → Quick Connect** und bestätige den Code vom TV.
3. Kehre zu JellyBox zurück und wähle einen Film aus deiner Mediathek.

Der Code ist vorübergehend gültig. Ist er abgelaufen, fordere in JellyBox einen
neuen an. Quick Connect muss auf deinem Server eingeschaltet sein. Das
[Jellyfin-Handbuch](https://jellyfin.org/docs/general/server/quick-connect/) erklärt
die Anmeldung. Deine Sitzung wird auf diesem Pi für spätere Starts gespeichert.

## 8. Bedienen und ausschalten

| Taste | Funktion |
| --- | --- |
| Pfeiltasten | Auswahl bewegen und angezeigte Werte ändern |
| OK / Enter | Ausgewählten Eintrag öffnen oder bestätigen |
| Zurück / Escape | Zur vorherigen Ansicht zurückkehren |
| Play/Pause / Leertaste | Wiedergabe pausieren oder fortsetzen |

Für die TV-Fernbedienung muss HDMI-CEC am Fernseher eingeschaltet sein; der Name
ist herstellerabhängig. Wenn sie nicht reagiert, nutze zunächst die USB-Tastatur.
Unter **Einstellungen → Fernbedienung** steht die erneute Verbindung bereit.

Zum Ausschalten wählst du **Ausschalten** in der oberen Menüleiste und bestätigst
**Jetzt ausschalten**. **Abbrechen** ist vorausgewählt. Warte den vollständigen
Halt des Pi ab, bevor du die Stromversorgung trennst oder eine Karte wechselst.

## Wenn etwas nicht funktioniert

| Beobachtung | Das kannst du prüfen |
| --- | --- |
| Das Manifest lässt sich nicht erzeugen | Liegen Image und Begleitdateien aus demselben Release im aktuellen Ordner? Fehlende oder beschädigte Downloads neu laden. |
| JellyBox fehlt in der Imager-Auswahl | Manifest erneut öffnen; nicht die Image-Datei über „Use custom“ neu auswählen. |
| Der Pi zeigt kein Bild | HDMI-Eingang am TV, Kabel und Stromversorgung kontrollieren. Fehlermeldung oder Foto festhalten. |
| Kein Server gefunden | Netzwerkverbindung und Erreichbarkeit des Servers prüfen; Adresse unter „Server und Anmeldung“ manuell eingeben. |
| Quick Connect funktioniert nicht | Code erneuern und im richtigen Jellyfin-Konto bestätigen; serverseitige Aktivierung prüfen. |
| Die TV-Fernbedienung reagiert nicht | USB-Tastatur verwenden, HDMI-CEC am TV prüfen und in JellyBox die Fernbedienung neu verbinden. |
| Bild oder Ton fällt auf | Betroffenen Titel, Verhalten, JellyBox-Version und TV-Modell notieren. Andere Formate können ein anderes Verhalten zeigen. |

Bei einer Fehlermeldung helfen die Version aus der JellyBox-Anzeige und die
Datei `build-info.json`. WLAN-Passwörter, Anmeldecodes und private Sitzungsdateien
nicht öffentlich teilen.

## Technische Dokumentation

Für Entwickler und Wartung: [Projektübersicht](PROJECT_STATUS.md),
[Image-Build](IMAGE_BUILD.md), [Entwicklungszugang und Diagnose](DEVELOPMENT.md),
[Image-Nutzer und Wartungskonto](IMAGE_USER.md) sowie [Prüfplan](TEST_PLAN.md).
Die [README](../README.md) führt zurück zur Funktionsübersicht.
