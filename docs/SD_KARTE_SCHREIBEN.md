# JellyBox-Image auf die MicroSD schreiben

> Historische bebilderte Schreibprobe für ein frühes Grundsystem ohne JellyBox-App.
> Für aktuelle Client-Images verwende [JellyBox installieren](IMAGE_INSTALL.md).


Eine Anleitung für Anfänger unter Windows mit Raspberry Pi Imager 2.x. Die bisher im Projekt beobachtete Oberfläche stammt aus **Imager 2.0.3**. Bezeichnungen können bei anderen Versionen etwas abweichen.

Aktueller Dokumentationsstand: [version.md](../version.md). Das hier beschriebene erste Testimage trägt weiterhin **Version 0.0.5**. Es enthält Raspberry Pi OS Lite als Grundsystem und **noch keine JellyBox-App**. Für diese Anleitung wurde kein neues Image oder Release erstellt.

Die ursprünglichen Schreibbeispiele und Imager-Screenshots unten beziehen sich auf dieses erste Image. Inzwischen zeigt die Nutzerdiagnose den installierten Buildmarker des Full-HD-Testimages **0.0.9**. Der aktuelle Stand und die lokale Datei stehen in [IMAGE_BUILD.md](IMAGE_BUILD.md#full-hd-kandidat); daraus folgt kein neuer Schreibauftrag.

## Bevor du beginnst

Ein **Image** ist eine Datei mit dem vorbereiteten Betriebssystem. Der Imager überträgt deren Inhalt auf die Speicherkarte und prüft anschließend, ob die Übertragung richtig funktioniert hat. Einfaches Kopieren der Datei im Explorer reicht dafür nicht.

Du brauchst:

- einen Windows-Rechner mit installiertem [Raspberry Pi Imager](https://www.raspberrypi.com/software/),
- die MicroSD-Karte, hier eine 32-GB-Karte, und einen passenden Kartenleser,
- die vorbereitete JellyBox-Image-Datei,
- später den ausgeschalteten Raspberry Pi, ein geeignetes Netzteil, Monitor, Tastatur und für unseren ersten Test ein LAN-Kabel.

**Beim Schreiben wird die gesamte ausgewählte Karte gelöscht.** Sichere vorher alle Dateien, die du behalten möchtest. Eine vorhandene LibreELEC- oder andere Installation bleibt dabei nicht erhalten. Wenn du nicht sicher bist, welches Laufwerk die Karte ist, beginne den Schreibvorgang noch nicht.

Wenn der Imager bereits schreibt oder prüft, lass ihn fertig werden. Starte ihn nicht wegen dieser Anleitung neu.

## 1. Image-Datei finden

Öffne im Explorer den Projektordner und darin `.build`, anschließend `bootstrap-0.0.5`.

Am bisherigen Windows-Arbeitsplatz lautet der Ordner:

```text
C:\Data\GitHub\JellyBox\.build\bootstrap-0.0.5
```

Darin liegt das erste Testimage:

```text
jellybox-0.0.5-c4940cddaef6-arm64-bootstrap.img.xz
```

Die Datei ist ungefähr **697 MiB** groß. Die Endung `.xz` bedeutet, dass sie komprimiert ist. **Nicht entpacken:** Der Imager kann diese Datei direkt verarbeiten. Bei späteren Images kann der Dateiname anders lauten; verwende dann das ausdrücklich dafür bereitgestellte Image.

Im selben Ordner liegt `jellybox-local.rpi-imager-manifest`. Diese kleine Hilfsdatei enthält Informationen für den Imager, ist aber selbst kein Betriebssystem-Image.

## 2. Imager öffnen

Wenn du Benutzername, Netzwerk und SSH bereits vor dem ersten Start einrichten möchtest, öffne **`jellybox-local.rpi-imager-manifest`** per Doppelklick. Damit erfährt der Imager, welche Einrichtung das lokale Testimage unterstützt.

Falls sich das Manifest nicht per Doppelklick öffnen lässt, starte Raspberry Pi Imager aus dem Windows-Startmenü. In den Einstellungen lässt sich die Betriebssystemliste auf eine lokale Manifestdatei umstellen. Die offizielle Bezeichnung dieses Bereichs ist **Content Repository**: Bearbeiten → lokale Datei auswählen → anwenden und neu starten. Dabei werden vorherige Modell- und Image-Auswahlen zurückgesetzt. Weitere Einzelheiten stehen in der [offiziellen Imager-Anleitung](https://www.raspberrypi.com/documentation/computers/imager.html#use-a-custom-image-repository).

Du kannst das Image auch direkt auswählen, wie in Schritt 4 beschrieben. Dabei kann der Schritt **„Anpassung“** fehlen. Für einen Aufbau ohne Monitor und Tastatur musst du den Zugang vor dem Schreiben einrichten; an unserem Arbeitsplatz sind beide vorhanden.

Wenn Windows fragt, ob Raspberry Pi Imager Änderungen am Gerät vornehmen darf, kontrolliere den Programmnamen und bestätige den Start selbst. Diese Administratorrechte werden für das Beschreiben der Karte benötigt.

## 3. Raspberry-Pi-Modell wählen

1. Wähle im Schritt **„Modell“** den Eintrag **„Raspberry Pi 4“** für den im Projekt als Pi 4 bezeichneten Rechner.
2. Klicke auf **„Weiter“**.

Die RAM-Größe musst du dafür nicht auswählen. Den tatsächlichen Arbeitsspeicher und die genaue Gerätebezeichnung lesen wir nach dem ersten Start aus.

![Imager 2.0.3: Raspberry Pi 4 ist blau ausgewählt, darunter steht die Schaltfläche Weiter](screenshots/20-12-2026_00-04-15.png)

*Modellwahl: „Raspberry Pi 4“ markieren und anschließend „Weiter“ wählen.*

## 4. Betriebssystem beziehungsweise eigenes Image auswählen

Wenn du das Manifest geöffnet hast, wähle den angebotenen Eintrag **„JellyBox 0.0.5 – Grundsystem-Test (ARM64)“**; das Trennzeichen kann in der Oberfläche abweichen.

Wenn du den normalen Imager ohne Manifest geöffnet hast:

1. Öffne den Schritt **„Betriebssystem“**.
2. Suche unten in der Liste **„Eigenes Image“** beziehungsweise **„Use custom“**.
3. Wähle die Datei `jellybox-0.0.5-c4940cddaef6-arm64-bootstrap.img.xz` aus Schritt 1.

Wähle hier **nicht** das Manifest, die Prüfsummendatei oder irgendein anderes Raspberry-Pi-OS-Image aus. Die `.img.xz`-Datei ist das vorbereitete JellyBox-Testimage. Klicke danach auf **„Weiter“**.

![Imager 2.0.3: Ein grüner Pfeil zeigt im Schritt Betriebssystem auf Eigenes Image](screenshots/20-12-2026_00-04-52.png)

*Der grüne Pfeil zeigt auf „Eigenes Image“. Der darüber stehende Eintrag „Löschen“ wird für das Schreiben des Images nicht benötigt.*

![Windows-Dateiauswahl: Ein grüner Pfeil zeigt auf die JellyBox-img.xz-Datei im Ordner bootstrap-0.0.5](screenshots/20-12-2026_00-05-54.png)

*Die komprimierte `.img.xz`-Datei auswählen und auf „Öffnen“ klicken. Der gezeigte Pfad gehört zu diesem Arbeitsplatz.*

## 5. Die richtige Speicherkarte auswählen

1. Stecke die MicroSD in den Kartenleser und verbinde ihn mit dem Rechner.
2. Wähle im Schritt **„Speicher“** diese Karte aus.
3. Prüfe **Gerätename und Größe**, bevor du weitergehst.

Eine 32-GB-Karte kann je nach Anzeige mit ungefähr 29 bis 32 GB erscheinen. In unserem bisherigen Versuch hieß der Kartenleser **„MXT-USB Storage Device“** und zeigte etwa **31,9 GB** an. Das sind Beispiele dieses Arbeitsplatzes, keine Vorgabe für einen anderen Kartenleser.

Verlasse dich nicht allein auf einen Laufwerksbuchstaben wie `E:` oder eine Datenträgernummer: Beides kann sich ändern. Eine SSD oder Festplatte mit beispielsweise 2 TB ist nicht die gesuchte 32-GB-Karte. Lasse den Schutz zum Ausblenden von Systemlaufwerken eingeschaltet.

Bei Unsicherheit kannst du **vor Beginn des Schreibens** den Kartenleser abziehen und beobachten, welcher Eintrag verschwindet. Nach dem Wiederanschließen die Auswahl erneut prüfen. Während des Schreibens oder Prüfens darfst du ihn nicht abziehen.

<!-- Screenshot-Platz 03: Speicherwahl mit erkennbarer Kartenkapazität. -->

## 6. Einrichtung prüfen, wenn „Anpassung“ angeboten wird

Mit dem Manifest kann der Imager Einstellungen für den ersten Start anbieten:

| Einstellung | Was bedeutet das? |
| --- | --- |
| Hostname | Der Name des Pi im Netzwerk. Wähle einen Namen und notiere ihn. |
| Benutzername und Kennwort | Damit meldest du dich später am Pi an. Merke dir beides; Kennwörter gehören nicht in die Dokumentation oder in Screenshots. |
| Sprache, Tastatur und Zeitzone | Passend zum Arbeitsplatz einstellen, hier eine deutsche Tastatur und Europe/Berlin. |
| Netzwerk | Für unseren LAN-Test sind keine WLAN-Zugangsdaten erforderlich. Das LAN-Kabel muss beim Start eingesteckt sein. |
| SSH | Ermöglicht später die Fernsteuerung vom Windows-Rechner. Für den Entwicklungszugang ist die Einrichtung mit einem eigenen öffentlichen SSH-Schlüssel vorgesehen; ein privater Schlüssel bleibt auf dem Rechner. |

Lege Benutzer und Hostname bewusst fest; vorgeschlagene oder früher gespeicherte Werte sind keine verbindlichen JellyBox-Vorgaben. Wenn du SSH noch nicht kennst, können wir diesen Schritt gemeinsam einrichten. Erfinde dafür keine Schlüssel oder Zugangsdaten.

Ist **„Anpassung“** übersprungen oder ausgegraut, wurde sie für die direkte lokale Image-Auswahl möglicherweise nicht angeboten. Bei unserem Aufbau kann die erforderliche Benutzereinrichtung dann beim ersten Start am Monitor erfolgen; SSH ist dadurch noch nicht als eingerichtet bestätigt. Ohne Monitor/Tastatur zuerst die Einrichtung mit Manifest klären.

<!-- Screenshot-Platz 04: Anpassung, nur ohne sichtbare Kennwörter oder private Schlüssel. -->

## 7. Zusammenfassung kontrollieren und Schreiben starten

Kontrolliere auf der Seite **„Schreiben“** noch einmal:

- Ist das richtige **JellyBox-Testimage** ausgewählt?
- Ist die richtige **MicroSD-Karte** mit passender Größe ausgewählt?
- Sind wichtige Daten der Karte gesichert und dürfen gelöscht werden?
- Stimmen die gewünschten Einstellungen, soweit du sie vorgenommen hast?

Klicke erst dann auf **„Schreiben“**. Bestätige den Hinweis zum Löschen nur, wenn du das ausgewählte Ziel geprüft hast. Der genaue Wortlaut der Bestätigung kann sich zwischen Imager-Versionen unterscheiden.

Wenn Codex die Karte für dich beschreiben soll, muss die konkrete Freigabe für genau dieses Image und Ziel vorliegen. Eine Freigabe für einen früheren Schreibvorgang gilt nicht automatisch für eine andere Karte oder ein anderes Image.

<!-- Screenshot-Platz 05: Zusammenfassung und Löschbestätigung. -->

## 8. Schreiben und anschließende Prüfung abwarten

Während des Schreibens zeigt der Imager **„Schreibe Image“**, einen Fortschrittsbalken und einen Prozentwert an. Die folgende Beispielaufnahme mit **„Schreibe… 9 %“** gehört zu diesem Schritt: Die Übertragung hat begonnen, ist aber noch nicht abgeschlossen.

**„Limited by storage device speed“** bedeutet: Karte oder Kartenleser begrenzen gerade die Geschwindigkeit. Diese Meldung allein ist kein Fehler. Je nach Karte und Kartenleser kann der Vorgang mehrere Minuten dauern; eine feste Dauer lässt sich nicht versprechen.

Lass den Rechner währenddessen eingeschaltet und wach. Ziehe weder Karte noch Kartenleser ab. Klicke nicht auf **„Schreibvorgang abbrechen“**, solange du den normalen Vorgang fortsetzen möchtest.

Nach dem Schreiben folgt die **Prüfung beziehungsweise Verifikation**. Dabei liest der Imager die Karte zurück und vergleicht die Daten. Eine neue Fortschrittsanzeige oder erneut niedrige Prozentwerte können zu dieser zweiten Phase gehören. **Die Prüfung vollständig durchlaufen lassen und nicht überspringen.**

![Imager 2.0.3 schreibt das Image: Fortschritt 9 Prozent, Hinweis auf begrenzte Geschwindigkeit des Speichermediums](screenshots/19-12-2026_23-58-56.png)

*Schreiben läuft bei 9 %. Die Karte noch nicht trennen; die anschließende Prüfung ebenfalls abwarten.*

<!-- Screenshot-Platz 07: Verifikation läuft; noch kein Erfolgsnachweis. -->

## 9. Erst nach der Fertigmeldung entfernen

Die Karte ist erst bereit, wenn der Imager Schreiben **und** Prüfung erfolgreich abgeschlossen hat und dies im Schritt **„Fertig“** bestätigt. Ein Screenshot bei 9 %, 100 % Schreiben oder während der Prüfung reicht dafür noch nicht aus.

Die inzwischen bereitgestellte Beispielaufnahme zeigt **„Schreibvorgang beendet!“** und den Hinweis, dass das Speichermedium automatisch ausgeworfen wurde und sicher entfernt werden kann. Als Modell ist **Raspberry Pi 4** angegeben, als Betriebssystem das JellyBox-Testimage. Die Aufnahme bestätigt diese Abschlussmeldung; ob die Prüfung vollständig durchlief oder übersprungen wurde, ist daraus allein nicht erkennbar. Lasse sie beim eigenen Vorgang wie in Schritt 8 beschrieben vollständig durchlaufen.

![Imager 2.0.3 meldet Schreibvorgang beendet und bestätigt, dass die Speicherkarte automatisch ausgeworfen wurde und sicher entfernt werden kann](screenshots/20-12-2026_00-03-46.png)

*Abschlussmeldung mit automatischem Auswurf. Für den ersten Start „Beenden“ wählen; „Neuen Schreibvorgang“ ist dafür nicht nötig.*

1. Lies die Abschlussmeldung. Bei einem Fehler die Karte noch nicht als erfolgreich vorbereitet behandeln.
2. Beende den Vorgang über die angebotene Fertig-Schaltfläche.
3. Falls Imager die Karte bereits ausgeworfen hat, kannst du sie entnehmen. Andernfalls verwende in Windows **„Hardware sicher entfernen“** beziehungsweise **„Auswerfen“** und warte auf die Freigabe.

Falls Windows anschließend anbietet, ein Laufwerk zu formatieren: **Abbrechen.** Windows kann nicht alle Linux-Partitionen des Images lesen; daraus folgt nicht, dass die Karte defekt ist. Eine Formatierung würde den geschriebenen Inhalt verändern.

## Danach: erster Start am Pi

Wenn Schreiben und Prüfung erfolgreich beendet sind, setze die Karte in den **ausgeschalteten** Pi ein. Verbinde Monitor, USB-Tastatur und LAN; schließe erst dann das Netzteil an. Folge einer eventuell angezeigten Ersteinrichtung. Raspberry Pi OS Lite hat keinen gewöhnlichen Windows-ähnlichen Desktop; eine Textanzeige oder Anmeldung kann zum erwarteten Grundsystem gehören.

Die erfolgreiche Image-Übertragung bestätigt noch nicht, dass der Pi startet oder dass Netzwerk, Ton und Fernbedienung funktionieren. Diese Ergebnisse prüfen und dokumentieren wir anschließend getrennt. Melde dafür die erfolgreiche Fertigmeldung und danach, was am Pi-Monitor erscheint. Es ist nicht nötig, die Karte für diesen Bericht erneut zu beschreiben.

### Erster Start am Samsung-TV: Textdialog zu klein

Am 20.12.2026 hat der Nutzer den Pi direkt am Samsung-TV gestartet, der später für JellyBox vorgesehen ist. Das [Originalfoto IMG_1433.HEIC](screenshots/IMG_1433.HEIC) zeigt eine blaue Konsolenfläche mit einem sehr kleinen Dialog in der Mitte. Darin steht **„Please enter new username“**, also **„Bitte neuen Benutzernamen eingeben“**. Das ist die Benutzereinrichtung von Raspberry Pi OS Lite. Im Grundsystem-Testimage ist noch keine JellyBox-Oberfläche enthalten.

Wenn dieser Dialog noch geöffnet ist, einen selbst gewählten Benutzernamen in Kleinbuchstaben, ohne Leerzeichen und Umlaute eingeben und mit Enter bestätigen. Weitere Schritte erst nach Lesen der jeweiligen Meldung ausführen; Kennwörter nicht in Fotos oder im Chat weitergeben. Bei unlesbaren Folgedialogen zunächst die Darstellung klären.

Die geringe Textgröße kann durch eine hohe automatisch gewählte HDMI-Auflösung mit kleiner Konsolenschrift entstehen. Die tatsächliche Auflösung und das genaue TV-Modell sind noch nicht ermittelt; 4K ist eine Vermutung, kein Messwert. Für Image-Builds ist inzwischen **1920 × 1080 bei 60 Hz für beide HDMI-Anschlüsse** eingebaut; Details in [IMAGE_BUILD.md](IMAGE_BUILD.md#full-hd-für-die-bootkonsole). Der Nutzer zeigt inzwischen den zugehörigen Buildmarker 0.0.9 am Pi. Die tatsächliche Auflösung ist noch nicht gemessen; abgeschnittene Ränder sind zusätzlich durch Bildschirmanpassung zu klären.

Für Raspberry Pi OS Lite dokumentiert Raspberry Pi die Einstellung über `video=` in `cmdline.txt`, beispielsweise `video=HDMI-A-1:1920x1080M@60`. Alle vorhandenen Bootparameter müssen dabei erhalten bleiben und auf **einer einzigen Zeile** stehen. Am Pi 4 bezeichnet `HDMI-A-1` den Anschluss **HDMI0** am Pi, `HDMI-A-2` den Anschluss **HDMI1**; die Nummer des TV-Eingangs ist dafür nicht maßgeblich. Vor einer konkreten Änderung den benutzten Pi-Anschluss und bestehenden Inhalt klären, die Datei sichern und einen Rückweg vorsehen. Quelle: [offizielle Raspberry-Pi-Anleitung zur Auflösung](https://www.raspberrypi.com/documentation/computers/configuration.html#configure-screen-resolution).

Für die Diagnose ist kein erneutes Schreiben der ganzen Karte erforderlich. Benutzeranlage, lokale Anmeldung, Herunterfahren und erneutes Hochfahren sind bestätigt; nach den ersten Netzwerktests ohne Link sind inzwischen LAN-Adresse/Standardroute und Buildmarker 0.0.9 belegt. Der frühere Schreibstand 0.0.5 bleibt historisch erhalten; eine gemessene Auflösungsabnahme ist aus dem Buildmarker allein nicht abzuleiten.

### Nach erfolgreicher Anmeldung

Als Nächstes den Pi per LAN mit dem eingeschalteten Router oder Switch verbinden. Im neuen Foto meldet `eth0` **NO-CARRIER**: Es wurde kein Kabel-Link erkannt. Deshalb zuerst Kabel und Gegenstelle prüfen und anschließend am Pi eingeben:

```bash
ip -br address
```

Für Ethernet benötigen wir eine LAN-Adresse. Die Loopback-Adresse ist nur für Zugriffe auf dem Pi selbst gedacht. Die sichtbare Meldung „Temporary failure in name resolution“ zeigt eine fehlgeschlagene Namensauflösung; zusammen mit dem fehlenden Link ist zunächst die Netzwerkverbindung zu klären. Ein anderer DNS-Server behebt keinen fehlenden Kabel-Link.

Danach folgen [Gerätediagnose und Entwicklungszugang](DEVELOPMENT.md#nach-der-lokalen-anmeldung-netzwerk-und-diagnose). Der bisherige lokale Neustarttest ersetzt keinen SSH-Test nach Neustart. Die Fotos zeigen außerdem teilweise abgeschnittene Zeilenanfänge; Bildbeschnitt und aktive Auflösung bleiben separat zu prüfen.

**Aktueller Nachweis:** Ein weiteres Foto zeigt inzwischen Ethernet UP mit LAN-Adresse und DHCP-Standardroute. Der vorherige Kabel-Link-Blocker ist behoben. Als nächste lesende Schritte sind das vorhandene Diagnosewerkzeug und der öffentliche SSH-Host-Fingerprint aus der Entwicklungsanleitung angefordert; DNS/Internet und SSH sind noch nicht bestätigt. Kein erneutes Kartenschreiben erforderlich.

### Abgeschnittene TV-Ränder und Permission denied

Die neue Diagnose ist inzwischen vorhanden: Pi 4 Model B Rev. 1.5, 1,8 GiB OS-sichtbares RAM, ARM64 und Image-Buildmarker 0.0.9. Der Nutzer bestätigt abgeschnittene TV-Ränder. Am aktiven HDMI-Eingang unter **Bild → Bildformat/Bildgröße → Bildschirmanpassung / An Bildschirm anpassen** die Einstellung **Ein** suchen; genaue Bezeichnungen sind modellabhängig. Ergebnis am Bildschirm prüfen. [Samsung erläutert die Funktion](https://www.samsung.com/us/support/answer/ANS10006970/).

Die Fehlermeldung **Permission denied** im Foto entstand beim Versuch, die öffentliche Hostschlüsseldatei direkt als Programm auszuführen. Zum Lesen ihres Fingerabdrucks die vollständige Zeile mit `ssh-keygen -l -f` verwenden; der Dateipfad gehört auf dieselbe Zeile. Der separat angelegte Benutzerschlüssel ist von diesem Server-Hostschlüssel zu unterscheiden. Vollständiger Befehl und nächster SSH-Dienststatus in der [Entwicklungsanleitung](DEVELOPMENT.md#tv-randbeschnitt-und-oeffentlicher-host-fingerprint).

**Nachfolgender Nutzerstand:** Links und rechts wird jetzt alles angezeigt; den verbleibenden Beschnitt oben und unten akzeptiert der Nutzer. Die letzte neue Aufnahme zeigt den erfolgreichen vollständigen Aufruf für den öffentlichen Host-Fingerprint. Er ist lokal erfasst. Jetzt Dienststatus, Port und Arbeitsziele für den [ersten SSH-Zugang](DEVELOPMENT.md#2-ssh-zugang-für-codex) bestätigen; dafür weder Schlüssel neu erzeugen noch die Karte neu schreiben.

## Wenn etwas nicht funktioniert

| Problem | Nächster Schritt |
| --- | --- |
| Die Karte fehlt in der Liste | Vor dem Schreiben Kartenleser, USB-Anschluss und gegebenenfalls den Schreibschutzschieber des SD-Adapters prüfen. Systemlaufwerke nicht einfach einblenden und auswählen. |
| „Anpassung“ fehlt | Lokales Manifest verwenden; bei verschobenem Image muss es am neuen Ort neu erzeugt werden. Details stehen in der technischen Anleitung. |
| Schreiben oder Prüfung meldet einen Fehler | Fehlertext festhalten. Karte nicht als fertig verwenden. Vor einem neuen Versuch Ziel erneut prüfen; bei wiederholtem Fehler anderen Kartenleser, USB-Port oder eine andere Karte testen. |
| Der Vorgang wurde unterbrochen | Die Karte ist nicht zuverlässig vorbereitet. Vor einem neuen Schreibversuch wichtige Datenfrage und Zielauswahl erneut klären. |
| Die Prüfung ist erfolgreich, aber der Pi startet nicht | Fehlermeldung/Bild sowie Modell und Stromversorgung erfassen. Nicht allein aus einem schwarzen Bildschirm auf einen fehlerhaften Schreibvorgang schließen. |

## Screenshots und weitere Informationen

Fünf vom Nutzer bereitgestellte Original-Screenshots sind eingebunden: Modellwahl zu Schritt 3, „Eigenes Image“ und Dateiauswahl zu Schritt 4, Schreibfortschritt zu Schritt 8 und Abschluss/automatischer Auswurf zu Schritt 9. Vorhandene grüne Hinweispfeile wurden beibehalten. Weitere Aufnahmen zu Speicherwahl, Anpassung, Zusammenfassung und laufender Verifikation können ergänzt werden; fehlende Bilder erzeugen keine kaputten Bildverweise. Die [Bildliste](screenshots/README.md) hält den Stand fest.

Technische Details, Prüfsummen, Manifest-Erzeugung und Buildverfahren: [IMAGE_BUILD.md](IMAGE_BUILD.md). Die Bedienfolge ist mit der [offiziellen Raspberry-Pi-Imager-Anleitung](https://www.raspberrypi.com/documentation/computers/imager.html) abgeglichen; die eigenen Screenshots werden für unsere deutsche Oberfläche ergänzt.
