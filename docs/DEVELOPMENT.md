# Entwicklung am Arbeitsplatz-Pi

Aktuelle Projektversion: [version.md](../version.md) · Arbeitsweise: [AGENTS.md](../AGENTS.md) · Meilensteine: [ROADMAP.md](../ROADMAP.md)

**Stand: 20.12.2026 · Entwicklungszugang, M0 und M1-Menü mit Autostart am Monitor geprüft.** JellyBox wird nativ auf dem bestätigten Raspberry Pi 4 gebaut und getestet; Referenzziel ist Pi 4 mit 2 GB RAM. Windows bleibt für Bearbeitung, Git und SSH/SCP zuständig. Anleitung: [M0](M0.md), [M1 mit Playerleiste und Autostart](M1.md). Die neue App läuft über den bestätigten aktiven Versionslink als Benutzerdienst `jellybox.service`; mit `systemctl --user` steuern. Geordneter Stopp, Positionssicherung, realer Fehlstart/Rückkehr und automatischer Start nach Nutzerneustart sind geprüft. [Prüfprotokoll](TEST_PLAN.md#27-dauerhafte-ausgabe-playerleiste-und-autostart). Ton/A-V, CEC, TV-Layout und App-Langzeitlauf bleiben offen; Windows-/LXC-Laufzeittests sind verschoben.

## 1. Arbeitsplatz und Grundsystem

| Bestandteil | Anforderung |
| --- | --- |
| Entwicklungsgerät | Raspberry Pi 4 Model B, 2 GB RAM, geeignetes eigenes Netzteil und ausreichend freier microSD-Speicher |
| Betriebssystem | Raspberry Pi OS Lite 64 Bit; genaue Release-/Kernelversion bei Einrichtung protokollieren |
| Arbeitsplatz | Eigener HDMI-Monitor, USB-Tastatur und Zugang zur SD-Karte; Netzwerkverbindung zum Windows-Rechner, vorzugsweise LAN |
| Fernzugriff | SSH-Server installiert, aktiviert und nach Neustart erreichbar, bevor die Anwendungsentwicklung beginnt |
| Entwicklung | Rust/Cargo, rustfmt, Clippy, Git und benötigte native Build-Werkzeuge auf dem Pi; RAM-/Speicherbedarf messen und Buildparallelität bei Bedarf begrenzen |
| Anzeige | Anwendung später auf dem physisch angeschlossenen Monitor starten; SSH-Sitzung und HDMI-/DRM-Sitzung getrennt prüfen |

Ein gewöhnlicher Monitor muss kein CEC unterstützen. Er ermöglicht Bild-, Layout- und passende Tontests; H2 sowie CEC-/TV-Standby-Abnahmen benötigen weiterhin ein nachgewiesen geeignetes CEC-Gerät. Fehlender Lautsprecher-/Audioausgang bleibt ebenfalls ein offener Tontest. Monitorbetrieb allein gibt weder CEC noch Full Shutdown frei.

Bestätigter Iststand vom Nutzer: Pi am Arbeitsplatz, ursprünglich als Pi 4 mit Angabe „2018“ bezeichnet; 32-GB-MicroSD, LAN, Bildschirm und USB-Tastatur vorhanden. Die inzwischen gezeigte Diagnose liest **Raspberry Pi 4 Model B Rev. 1.5**, aarch64, Kernel `6.18.65+rpt-rpi-v8` und **1,8 GiB OS-sichtbares RAM**. Dieser nutzbare RAM-Wert ist von der nominellen 2-GB-Referenz und späterem App-Verbrauch zu unterscheiden. Noch keine Messung des App-Ressourcenbudgets.

Inzwischen bestätigt der Nutzer Benutzeranlage, Herunterfahren und erneutes Hochfahren. Drei neue Fotos zeigen eine erfolgreiche lokale Anmeldung, die ARM64-Kernelanzeige sowie Netzwerktests. Im Fotozustand meldet Ethernet `NO-CARRIER` ohne LAN-Adresse, WLAN ist deaktiviert und eine Namensauflösung schlägt fehl. Daraus keine reine DNS-Störung ableiten: Zuerst fehlt der Kabel-Link. Sichtbare Gerätekennungen sind nur lokal unter `.local/` als Beobachtungen abgelegt, noch keine bestätigte SSH-Zielkonfiguration.

Nachfolgend zeigt IMG_1438 nun Ethernet `UP` mit LAN-Adresse und einer per DHCP eingetragenen Standardroute. Der vorherige Kabel-Link-Blocker ist damit behoben. Konkrete Netzwerkwerte sind lokal erfasst; DNS-/Internetfunktion und SSH sind durch dieses Foto noch nicht nachgewiesen.

### Nach der lokalen Anmeldung: Netzwerk und Diagnose

1. LAN-Port des Pi mit einem eingeschalteten Router oder Switch verbinden. Kabel an beiden Enden prüfen, bei fehlendem Link anderen Port oder ein anderes Kabel verwenden. Ein vorhandenes Kabel ist noch kein nachgewiesener Netzwerk-Link.
2. Am Pi `ip -br address` ausführen. Für Ethernet müssen Link und eine LAN-Adresse vorliegen; die Loopback-Adresse gehört nur zum Pi selbst und ist kein Ziel für die Verbindung vom Windows-Rechner.
3. Erst bei vorhandenem Link die Adressvergabe und Route mit `ip route` prüfen. Bei Link ohne Adresse zunächst DHCP/Netzwerkkonfiguration untersuchen, statt DNS-Server zu ändern. WLAN ist für den vereinbarten LAN-Test nicht erforderlich.
4. Das bereits im Image enthaltene lesende Diagnosewerkzeug ausführen:

   ```bash
   bash /boot/firmware/jellybox-diagnose.sh
   ```

   Es liest Modell, Architektur, RAM, Speicher, OS, SSH-Status und den eingebetteten Buildmarker. Fehlt die Datei, den Befund melden und den tatsächlichen Kartenstand klären; daraus folgt keine Freigabe zum Neuschreiben.
5. Den öffentlichen SSH-Host-Fingerprint lokal am Pi lesen:

   ```bash
   ssh-keygen -l -f /etc/ssh/ssh_host_ed25519_key.pub
   ```

   Dieser Aufruf liest nur die öffentliche Hostschlüsseldatei; er erzeugt oder ändert keinen Schlüssel. Fehlt die Datei, den Fehler als Befund melden und anschließend den SSH-Einrichtungsstand klären. Keine privaten Schlüsseldateien ausgeben.
6. Danach SSH-Zugang gemäß Abschnitt 2 konkret bestätigen und gegebenenfalls gesondert einrichten. Vor erster Verbindung den lokal gelesenen Host-Fingerprint vergleichen, Zugang, Projekt-/Installationspfade und späteren Dienst festhalten. Erst nach DEV01/DEV02 die native Rust-Entwicklungsbasis und M0 fortsetzen.

Die Ausgaben von `ip -br address`, `ip route` und der Gerätediagnose sind inzwischen im Nutzerfoto geprüft. Die Diagnose zeigt Debian GNU/Linux 13 (trixie), Root-Dateisystem 29G mit 24G frei sowie Buildmarker 0.0.9 mit dem zum lokalen Full-HD-Artefakt passenden Quellfingerabdruck. SSH-Port 22 ist inzwischen bestätigt und erreichbar, der öffentliche Hostschlüssel mit dem Foto verglichen. Benutzeranlage und erneuter lokaler Start ersetzen weder SSH nach Neustart noch eine PowerManager-/Full-Shutdown-Abnahme.

### TV-Randbeschnitt und oeffentlicher Host-Fingerprint

Der Nutzer bestätigt abgeschnittene Bildschirmränder; die Fotos zeigen fehlende Zeilenanfänge. Das passt zu TV-Overscan. Zunächst am **aktiven HDMI-Eingang** unter **Bild → Bildformat/Bildgröße** die Option **Bildschirmanpassung / An Bildschirm anpassen** suchen und auf **Ein** stellen. Bezeichnungen und Verfügbarkeit hängen vom Samsung-Modell ab. [Samsung beschreibt „Fit to Screen“](https://www.samsung.com/us/support/answer/ANS10006970/) als Anzeige des vollständigen Bildes ohne abgeschnittene Teile. Ergebnis am TV bestätigen lassen; noch keine Abnahme.

Damit wird der Bildbeschnitt getrennt von der bereits eingebauten Full-HD-Vorgabe behandelt. Falls die TV-Einstellung nicht verfügbar ist oder nicht genügt, kommen KMS-Ränder mit `margin_left`, `margin_right`, `margin_top` und `margin_bottom` infrage; siehe [Linux-Kernel-Dokumentation](https://docs.kernel.org/fb/modedb.html). Vor konkreter Anpassung aktiven Pi-Anschluss und vorhandene Bootzeile aufnehmen, Datei sichern und Rückweg vorsehen. Derzeit keine Bootdatei oder Image-Vorgabe verändert.

Die sichtbare Fehlermeldung **Permission denied** entstand, als der Pfad zur öffentlichen Hostschlüsseldatei allein als Befehl eingegeben wurde: Die Shell versuchte, die Textdatei auszuführen. Zum Lesen ist die **ganze folgende Zeile einschließlich des Programms und beider Optionen** einzugeben:

```bash
ssh-keygen -l -f /etc/ssh/ssh_host_ed25519_key.pub
```

Laut [OpenSSH-Handbuch](https://man.openbsd.org/ssh-keygen#l) zeigt `-l` den Fingerabdruck der angegebenen öffentlichen Schlüsseldatei. `-l` ist ein kleines L; `-f` benötigt den folgenden Dateipfad auf derselben Befehlszeile. Der frühere unvollständige Aufruf führte zu einer Benutzerschlüsselerzeugung im Home-Verzeichnis. Dessen sichtbarer Fingerabdruck ist kein bestätigter Server-Host-Fingerprint. Vorhandene Schlüssel unverändert lassen; für diesen Schritt ist keine Neuanlage erforderlich und keine private Schlüsseldatei auszugeben.

Nach lesbarer Bildanpassung zusätzlich den vollständigen Dienststatus erfassen:

```bash
systemctl is-active ssh
```

Ein eventuell in der abgeschnittenen Diagnose sichtbares Wortende reicht nicht zur Unterscheidung von aktiv und inaktiv. Der Nutzer meldete anschließend inaktiv; die Aktivierung wurde angeleitet. Inzwischen sind active/enabled und die erfolgreiche SSH-Rückkehr nach Nutzerneustart nachgewiesen. Die Schlüsseleinrichtung ist im folgenden Abschnitt dokumentiert.

**Aktuelle Nutzerentscheidung:** Links und rechts wird jetzt alles angezeigt. Oben und unten bleibt Beschnitt, den der Nutzer für den aktuellen Stand ausdrücklich akzeptiert. Dafür keine weitere Bildkorrektur verlangen. Das ist die Annahme der derzeitigen Konsole; die spätere grafische Oberfläche und ihre Fokusrahmen werden in den vorgesehenen UI-Prüfungen beurteilt.

IMG_1446 zeigt am Ende den erfolgreichen vollständigen Fingerprint-Aufruf. ED25519-Vergleichswert und Quellfoto sind ausschließlich lokal unter `.local/` erfasst. Frühere Benutzerschlüsselerzeugung oder Fehlermeldungen nicht mit dieser letzten erfolgreichen Host-Fingerprint-Ausgabe verwechseln. Der Netzwerkvergleich ist inzwischen erfolgreich: Die erste Fotoabschrift enthielt Zeichenfehler, die anhand eines vergrößerten Ausschnitts korrigiert wurden. Erst danach wurde eine Anmeldung mit strenger Hostprüfung versucht.

## 2. SSH-Zugang für Codex

Codex verwendet PowerShell mit Windows-OpenSSH für Remote-Befehle und später SCP für Übertragungen. Nichtinteraktive Schlüsselanmeldung mit strenger Hostprüfung am 20.12.2026 erfolgreich; der entsperrte JellyBox-Schlüssel ist im Windows-Agent verfügbar. Siehe [Raspberry-Pi-Fernzugriff](https://www.raspberrypi.com/documentation/computers/remote-access.html#ssh) und [Windows-OpenSSH](https://learn.microsoft.com/en-us/windows-server/administration/openssh/openssh-overview).

Vor der ersten Anmeldung gemeinsam festhalten: Hostname/IP oder SSH-Alias, Port, Benutzer, Schlüsselnutzung, bestätigter Host-Fingerprint, Pi-Projektverzeichnis, Release-/Installationsverzeichnis und späterer Dienstname. Keine Adressen, Benutzer oder Zielpfade raten. Rechnerbezogene Angaben sind inzwischen in der von Git ausgeschlossenen `.local/pi-development.json` gespeichert. Zugangsdaten und private Schlüssel gehören nicht in Repository, Timeline oder Chat.

Für selbstständige Abläufe Schlüsselanmeldung mit lokal verfügbarem Schlüssel beziehungsweise entsperrtem SSH-Agent vorsehen. Der Nutzer richtet die Schlüsselverfügbarkeit ein; ein notwendiger Entsperrdialog bleibt ein interaktiver Schritt. Den ersten Host-Fingerprint über den lokalen Pi-Zugang prüfen und anschließend die Hostprüfung beibehalten. Ein geänderter Fingerprint wird geklärt, nicht automatisch akzeptiert.

Für spätere Statusprüfungen stehen diese lokalen Leseaufrufe zur Verfügung; der Port und die aktuelle Netzwerkantwort sind bereits bestätigt:

```bash
systemctl is-active ssh
sudo /usr/sbin/sshd -T | grep '^port '
```

`sshd -T` prüft die Konfiguration, gibt wirksame Einstellungen aus und beendet sich; es startet keinen Server. Quelle: [OpenSSH-Handbuch](https://man.openbsd.org/sshd#T). Ein sudo-Kennwort nur lokal am Pi eingeben. Fehlermeldungen ebenfalls als Befund melden, keine Aktivierung oder Konfigurationsänderung daraus ableiten.

Der Nutzer hat Quell-, Versions- und Aktivierungspfad unter seinem Home sowie den späteren Dienstnamen ausdrücklich bestätigt. Konkrete Werte lokal gespeichert. Quell-/Releaseordner inzwischen angelegt und als beschreibbar geprüft; Aktiver Versionslink und Benutzerdienst sind inzwischen eingerichtet; M0 bleibt separat ohne Dienst erhalten. Der öffentliche Server-Schlüssel wurde vor der Anmeldung mit dem Foto verglichen. Nach anfänglich fehlender Authentisierung funktioniert jetzt `BatchMode=yes` mit `StrictHostKeyChecking=yes`, lokaler geprüfter Hostschlüsseldatei, `IdentitiesOnly=yes` und öffentlicher JellyBox-Identitätsdatei; der Windows-Agent übernimmt die Signatur.

Interaktive Passwortanmeldung, anschließende ED25519-Schlüsselerstellung außerhalb des Repositories und Eintrag am Pi unter Erhalt vorhandener authorized_keys-Einträge sind belegt. Nach lokalem Entsperren durch den Nutzer stimmt die vom Windows-Agent angezeigte Identität mit dem zuvor geprüften öffentlichen Schlüssel überein. Mehrere nichtinteraktive Remote-Aufrufe erfolgreich; keine privaten Schlüsseldateien ausgegeben oder in das Repository kopiert.

Beim öffentlichen Schlüsselabruf meldete das mitgelieferte Windows-OpenSSH 9.5 einen KEX-Kompatibilitätsfehler. Der bereits vorhandene Git-OpenSSH-Client 10.2 konnte den Schlüssel abrufen und wurde auch für den Anmeldeversuch verwendet. Keine Algorithmen oder Servereinstellungen verändert.

Für den Windows-Agent native Windows-Programme verwenden. Der Dienst läuft inzwischen mit automatischem Start; Schlüsselidentität und Anmeldung sind tatsächlich geprüft. Bei später fehlender Schlüsselverfügbarkeit entsperrt der Nutzer selbst mit Windows-ssh-add. Vorgehen nach [Microsofts Schlüsselverwaltung](https://learn.microsoft.com/en-us/windows-server/administration/openssh/openssh_keymanagement). Ein Dienststart allein ist kein Zugangsnachweis.

**Einrichtung abgeschlossen:** SSH ist active/enabled; DNS und HTTPS zum Debian-Paketserver funktionieren. Der Nutzer hat nach schreibfreier Paketprüfung Rust/Cargo, rustfmt, Clippy und Git installiert und neu gestartet. Danach nichtinteraktives SSH mit neuer Bootkennung und unverändertem Grundsystem-Buildmarker nachgewiesen. Toolchain: ARM64-Rust/Cargo 1.85.1, rustfmt 1.8.0, Clippy 0.1.85, Git 2.47.3 und Python 3.13.5. DEV01/DEV02 erfüllt. Sudo verlangt weiterhin das lokal eingegebene Pi-Passwort; keine sudo-Regeln ändern.

Verwendeter Einrichtungsbefehl als Referenz, nicht bei normalen App-Tests erneut ausführen:

```bash
sudo apt update &&
sudo apt install -y --no-install-recommends cargo rustc rustfmt rust-clippy git &&
sudo reboot
```

Nur in der Pi-Sitzung ausführen; sudo-Passwort lokal eingeben. Die Verkettung stoppt bei einem Fehler. Kein vollständiges OS-Upgrade und kein Kartenschreiben; Rust-Werkzeuge werden für die folgende native M0-Entwicklung installiert.

Ein normaler Entwicklungsbenutzer baut und testet die Anwendung. Privilegierte Aktionen werden auf die benötigte Einrichtung, Installation und Dienststeuerung begrenzt; kein allgemeiner passwortloser Root-Zugang als Voraussetzung. Konkrete Rechte beim Einrichten prüfen, nicht ungeprüft annehmen. Codex benötigt außerdem Netzwerkzugang aus seiner jeweiligen Ausführungsumgebung; eine Sandbox kann dafür eine zusätzliche Freigabe erfordern.

Ist der Test-Pi eindeutig bestätigt und der Entwicklungszugriff eingerichtet, darf Codex im beauftragten Entwicklungsablauf Routineübertragungen, Builds, Tests, JellyBox-Dienstwechsel und Logprüfungen selbstständig ausführen. SD-Neubeschreiben, Neuinstallation des Betriebssystems und Änderungen am SSH-Zugang sind eigene Aktionen. Dieses Dokument richtet noch keine Verbindung ein und führt kein Update aus.

## 3. Ablauf eines Testupdates

Zusätzlich gelten die verbindlichen [Zuverlässigkeitskriterien](RELIABILITY.md#übertragung-prüfungen-und-versionswechsel).
Bei einem unklar beendeten Remoteauftrag zuerst den tatsächlichen Installations-
und Dienstzustand abgleichen. Eine Zeitüberschreitung belegt weder Erfolg noch
Rückkehr und rechtfertigt keine blinde Wiederholung. Der Installer verwendet eine
exklusive Sperre und ein dauerhaftes Transaktionsprotokoll; Status und
Wiederherstellung werden vor einem weiteren Aktivierungsversuch ausgewertet.
[Native und reale Fehlerprüfungen](TEST_PLAN.md#45-fortsetzbare-updates-und-cec-wiederherstellung).

Eine getrennt bereitgestellte native Buildumgebung wird mit ihrem bestätigten `PKG_CONFIG_PATH` in der ausgeschlossenen Gerätekonfiguration erfasst. Entwicklungsmetadaten müssen zur installierten Laufzeit passen; weder Versionsprüfungen umgehen noch eine reine Bereitstellung im Benutzerverzeichnis als Systempaketinstallation dokumentieren. Der [Seitenverhältnis-Prüfnachweis](TEST_PLAN.md#37-video-seitenverhältnis) hält den tatsächlich verwendeten Aufbau fest.

1. Zielidentität und Erreichbarkeit prüfen. Aktuell installierte Version, verfügbaren Speicher und Dienstzustand erfassen; Quelle, geplante Version und konkretes Ziel anzeigen.
2. Quellstand mit Version und Git-Commit in ein getrenntes Arbeitsverzeichnis auf dem Pi übertragen. Bei noch nicht committierten Quellen zusätzlich den abweichenden Stand eindeutig erfassen; ein Commit allein bezeichnet diese Dateien nicht vollständig. Zugangsdaten, `.git`, Caches und rechnerlokale Konfiguration nicht übertragen. Ein Archiv erhält ein `SOURCE.json` mit relativen Dateinamen und SHA-256-Werten; zusätzlich den SHA-256 des gesamten Archivs erfassen. Mit [stage_sources.py](../tools/stage_sources.py) vor dem Entpacken den Archivhash prüfen, die Dateien verifizieren und den Quellordner atomar veröffentlichen. Quelle und optionale Buildkopie sind direkte Unterordner des bestätigten Projektziels. Derselbe vollständige Auftrag darf wiederverwendet werden; ein beschädigter oder fremder Quellordner wird nicht überschrieben.

   Bei wiederverwendeten Prüfverzeichnissen gültige Änderungszeiten der übertragenen Dateien sicherstellen. Quellarchive mit Zeitstempel null können Cargo-Änderungserkennung und erneute Buildskript-/UI-Generierung verhindern. Übertragene Dateizeiten vor Cargo auf dem Pi aktualisieren und Inhalt zusätzlich mit dem Quellmanifest vergleichen; ein neuer Quellhash allein beweist keinen neu gebauten UI-Stand.
3. Nativ auf dem Pi formatprüfen, linten, testen und bauen. Zunächst den bestehenden Dienst weiterlaufen lassen. Ein fehlgeschlagener Build verändert die aktive Version nicht.
4. Erfolgreichen Build als separates Release vorbereiten; Binärdatei, Ressourcen und Versions-/Quellnachweis prüfen. Konfiguration, Jellyfin-Sitzung und Wiedergabestand außerhalb des austauschbaren Programmbestands behalten.
5. Vor Aktivierung laufende Wiedergabe warnend und geordnet beenden, Position sichern und den Dienst stoppen. Im Wartungszustand automatische PowerManager-Abschaltungen blockieren. Das vorbereitete Release vollständig aktivieren und den Dienst neu starten; keine laufende Binärdatei teilweise überschreiben.
6. Dienstzustand, tatsächlich laufende Version und bereinigte Logs prüfen; bei UI-/Playeränderungen Bild/Ton/Bedienung am Monitor prüfen. Bei Fehler die vorherige kompatible Version wieder aktivieren und Rückkehr prüfen. Änderungen am Datenformat benötigen eine ausdrücklich geprüfte Migrations-/Rückkehrstrategie.
7. Timeline und Testprotokoll mit Version, Quellstand, Übertragungszeit, Zielkennung, aktivem Stand, Ergebnissen und offenen Sichtprüfungen aktualisieren. Ein fehlgeschlagener Versuch wird nicht als installiert oder bestanden verbucht.

Ausgangssystem, SSH und Netzwerk bleiben bei normalen JellyBox-Updates erhalten. Ein Neustart des Pi ist nur erforderlich, wenn die konkrete Änderung ihn benötigt; danach SSH und Versionsstand erneut prüfen. Kompilier- und Diensteprozesse dürfen den SSH-Zugang nicht vom JellyBox-Prozess abhängig machen.

Codex kann Kommandos, Logs und geeignete maschinelle Prüfungen auswerten. SSH allein zeigt das physische Monitorbild nicht. Visuelle Abnahme, hörbarer Ton und Fernbedienung benötigen Nutzerbeobachtung oder später einen gesondert nachgewiesenen Aufnahmeweg. Erfolgreicher Dienststart ersetzt diese Abnahme nicht. Bis zum vorhandenen Dienst läuft M0 als Textdemo in der SSH-Sitzung; die zugehörigen Dienstprüfungen bleiben offen.

### Quellvorbereitung und Wiederaufnahme

Die folgenden Variablen werden aus der bestätigten lokalen Gerätekonfiguration
und dem konkreten Quellauftrag gesetzt; keine Beispielpfade auf andere Geräte
übertragen:

```bash
python3 tools/stage_sources.py --root "$JB_SOURCE_ROOT" \
  --archive "$JB_ARCHIVE" --sha256 "$JB_ARCHIVE_SHA256" \
  --destination "$JB_VERIFIED_SOURCE" --build "$JB_BUILD_WORKSPACE"
python3 tools/install_user_service.py --root "$JB_INSTALL_ROOT" --status
python3 tools/install_user_service.py --root "$JB_INSTALL_ROOT" --recover
```

`--status` ist lesend: Journalabschluss und aktuell nachgewiesener Dienstzustand
werden getrennt ausgegeben. Ein früheres `committed` belegt nach einem externen
Stopp keinen weiterhin laufenden Prozess. `--recover` braucht keinen noch
vorhandenen neuen Kandidaten und keine erneute Medienangabe: Es nutzt den
gespeicherten Auftrag. Ein tatsächlich vollständig laufendes Ziel wird ohne
Neustart bestätigt; sonst wird der unveränderte Vorgänger geordnet wiederhergestellt.
Bei unbestätigtem Stopp werden Link und Unit nicht umgeschaltet. Scheitert die
Rückkehr, bleibt das Journal für denselben Wiederherstellungsbefehl erhalten.

Ein offenes Journal blockiert `--apply`. Bei einer unveränderten erfolgreichen
Wiederholung werden weder Dienst noch ursprünglicher Vorgängernachweis ersetzt.
Sitzung und Einstellungen bleiben im getrennten Zustandsordner. Der Installer
prüft Version, Binärhash, Buildnachweis, tatsächliche Prozessdatei und Unit sowie
Startbereitschaft des `Type=notify`-Diensts. Er installiert keine sudo-Regel und
führt keinen OS-Neustart aus. Hardwarebeobachtung, Stromausfall und SD-Defekte
bleiben separate Prüfungen.

## 4. Automatische Versionierung und Timeline

**In M0 implementiert und nativ geprüft.** [version.md](../version.md) ist die einzige redaktionelle Quelle für Dokumentation, Build und App. `tools/project_version.py prepare` synchronisiert daraus `Cargo.toml`, den eigenen Cargo.lock-Eintrag und die Timeline. Cargo ist keine zweite redaktionelle Versionsquelle. Anleitung: [M0-Versionspflege](M0.md#version-und-timeline-vorbereiten).

Ein neues benanntes Änderungspaket erhöht standardmäßig Patch, bewusst mit Minor/Major für Etappen beziehungsweise inkompatible Änderungen. Das Werkzeug wird vor dem Build ausdrücklich aufgerufen; identische Paket-ID und Angaben sind eine schreibfreie Wiederholung. `--amend` ist auf den noch offenen aktuellen Eintrag begrenzt. Abgeschlossene Einträge erhalten neue Paket-IDs. Builds, CI und Transfers erhöhen keine Version; Quellstände und Versuche werden separat erfasst.

`check` lehnt fehlende, ungültige oder abweichende Angaben schreibfrei ab. Der verbindliche Build-/Prüfeinstieg `tools/cargo.py` prüft vor Cargo, damit Cargo keine Lockdatei-Abweichung verdeckt; `build.rs` prüft zusätzlich. Vorbereitung validiert und stagiert alle Ausgaben vor Dateiersatz, eine exklusive Lockdatei verhindert parallele Vorbereitung. Rollback bei ersetzungsbedingtem Fehler, Wiederholung und Abbruch vor Cargo sind getestet. Grenzen bei System-/Prozessabbruch stehen in der M0-Anleitung; keinen stromausfallsicheren Mehrdatei-Commit behaupten.

Der Timeline-Eintrag wird von Codex mit dem tatsächlichen Änderungstext versorgt und im gemeinsamen Ablauf automatisch angelegt beziehungsweise aktualisiert. Er enthält mindestens Datum/Uhrzeit mit Zeitzone, konkrete Projektversion, Änderungen mit Grund, Git-/Quellstand, Prüfungen, Übertragungs-/Installationsstatus, Rückkehrversuch und offene Nachtests. Hostnamen, Adressen und Zugangsdaten durch eine unkritische Zielkennung ersetzen. Automatische Nummerierung ersetzt keine inhaltlich korrekte Änderungsbeschreibung.

Die gebaute Anwendung übernimmt den aus `version.md` synchronisierten und geprüften Cargo-Wert mit `env!("CARGO_PKG_VERSION")` in eine gemeinsame Versionskonstante. `jellybox --version`, Startprotokoll und später die Diagnose-/Infoansicht verwenden diese Konstante; sichtbare Darstellung: `JellyBox – Version <Projektversion>`. Die Binärdatei muss ihre gebaute Version auch ohne Repository melden. Pakete und Images verwenden dieselbe Projektversion plus nachvollziehbare Buildkennung. Die installierte Version wird nach jedem Update aus dem tatsächlich laufenden Programm überprüft; eine lokale Versionsänderung allein ist kein Installationsnachweis. Git-Tags und Release-Publikation des ersten vollständigen SD-Images erfolgen im Ablauf aus Abschnitt 7; tatsächliche Ausführungsnachweise im Prüfplan.

## 5. Frühe Images und spätere Tests

Die Bedienung von Raspberry Pi Imager für Einsteiger steht in [SD_KARTE_SCHREIBEN.md](SD_KARTE_SCHREIBEN.md); der [technische Image-Build](IMAGE_BUILD.md) bleibt davon getrennt. Benutzeranlage, lokale Startfolge, akzeptiertes Konsolenbild und SSH nach Neustart sind inzwischen belegt. Vollständige ursprüngliche Imager-Verifikation und spätere Grafik-/Hardwareabnahmen bleiben separat offen.

Die ersten Versuche für ein bootfähiges SD-Testimage und die Release-Automatik werden im Branch `feature/raspi-image` durchgeführt. Ein frühes Grundsystem-Image darf zunächst ohne JellyBox-App entstehen; dies ist ausdrücklich zu kennzeichnen. Das Entwicklungsgrundsystem benötigt vor Anwendungsentwicklung den bestätigten SSH-Zugang; dafür muss nicht auf den eigenen Image-Workflow gewartet werden. Anwendungsbuilds und Funktionstests erfolgen im festgelegten Entwicklungsablauf auf dem Pi. Ein späterer Image-Build darf einen exakt zugeordneten dort getesteten Anwendungsstand übernehmen. GitHub-Läufe gelten nicht als Ersatz für Zielgerätetests.

Lokal bleiben die vier letzten erfolgreichen Testimages erhalten; ein erfolgreicher Neubau bereinigt ältere verwaltete Image-Dateien automatisch. Quellarchive und Buildnachweise bleiben bestehen, fehlgeschlagene Builds löschen nichts. Umfang, schreibfreie Vorschau und Grenzen der Wiederherstellung stehen im [Image-Build](IMAGE_BUILD.md#lokale-aufbewahrung-und-wiederherstellung). Die bestehende MicroSD und die GitHub-Aufbewahrung werden dadurch nicht verändert.

Ein Entwicklungsimage muss den SSH-Dienst bereitstellen und die gerätespezifische Zugangseinrichtung ermöglichen. Benutzer, freigegebener öffentlicher Schlüssel und Netzwerk werden bei der Geräteinbetriebnahme gesetzt. Der bisherige Main-Image-Stand enthält keine privaten Schlüssel, universellen Passwörter oder gemeinsamen SSH-Hostschlüssel. Der nachfolgende Nutzerauftrag sieht einen festen App-Nutzer samt Testpasswort-Vorgabe für die nächste Dev-Umsetzung vor; [Umfang und Prüfplan](IMAGE_USER.md#beauftragter-nächster-schritt-auf-dev). Bestehende Geräte nicht umbenennen oder deren Zugang ändern. Erstinstallation und Wiederherstellung per Image bleiben vom laufenden SSH-Anwendungsupdate getrennt. A/B-Systemupdates mit Bootprüfung sind eine spätere eigene Entscheidung vor dem endgültigen Partitionslayout.

LXC-Tests und Windows-Anwendungslaufzeittests werden nicht aufgebaut und blockieren M0–M5 nicht. MakerLab-InfoBox bleibt außerhalb dieses Projekts. Grundsystem-Werkzeuge bleiben erhalten; der neue Client-Image-Workflow ergänzt manuelle Main-Builds und Release-Downloads. Der [M1-Installer](M1.md#autostart-und-updates) bietet geprüfte Vorschau, geschützte Aktivierung und Rückkehr für den Benutzerdienst; kein allgemeines OS-Updateverfahren. Verbindung und Quellmanifeste bleiben lokal.

## 6. Offene Einrichtung und Abnahme

Nachtrag 21.12.2026: SSH ausschließlich über WLAN nach physischem Abziehen des LAN-Kabels ist am Monitor nachgewiesen. LAN- und WLAN-Schnittstelle haben unterschiedliche Adressen; aktuellen Zugang und Hostschlüsselbindung aus der lokalen Konfiguration lesen. Nutzer bestätigt etwa 45 Minuten WLAN-Streaming am TV, anfangs kurze Aussetzer, später störungsfrei. CEC-Live-Diagnose am TV (HDMI3) bleibt offen. Die [neuen Menüfunktionen](MENU_SYSTEM.md) benötigen eine getrennte lokale Berechtigungseinrichtung und tatsächliche Geräteabnahme; keine sudo-Regel dafür ändern.

DEV01–DEV03 und DEV09 sind nachgewiesen. M0 bleibt separat erhalten. Der lokale M1-Pfad hat einen aktiven Versionslink, einen Benutzerdienst und nachgewiesenen Autostart nach Neustart. Fehler-/Rückkehrprüfung und Positionssicherung sind für die lokale Testanwendung belegt; künftige Versionsupdates mit echten Jellyfin-Sitzungen erneut prüfen. H1-Bildteil einschließlich 30-Minuten-Lauf bestätigt; Grundsystem-Buildmarker weiterhin 0.0.9. Hörbarer HDMI-Ton ist am Samsung-TV bestätigt. Vollständige DEV10-/Image-Abnahme, detaillierte A/V-Prüfung, CEC-Fernbedienungsabnahme und vollständige TV-Oberfläche bleiben offen. Die CEC-Eingabe ist vorbereitet; aktuell hängt der Pi wieder direkt am Monitor. [Aktuelle Nachweise](TEST_PLAN.md#27-dauerhafte-ausgabe-playerleiste-und-autostart).

### WLAN und Jellyfin vor CEC

Die Nutzerpriorität stellt [WLAN und M2/Jellyfin](M2.md) vor die verbleibende CEC-Abnahme. Der Pi steht wieder am Monitor. WLAN-Zugangsdaten ausschließlich in der eigenen SSH-Konsole über NetworkManager eingeben; das [Hilfsskript](../tools/setup_wifi.sh) liest keine Passwörter selbst. Profile und Sitzungstoken bleiben außerhalb von Git und Releases. Der begrenzte WLAN-Versuch ohne LAN belegt Zugriff auf Gateway, Windows-PC und Jellyfin; der erste Windows-SSH-Timeout bleibt als separater Befund dokumentiert. Konkrete LAN-/WLAN-Adressen und bestätigte Hostschlüsselzuordnung nur in lokaler Konfiguration pflegen. Die aktuelle Verbindung vor jeder Übertragung prüfen.

## 7. Branches und automatische Releases

**Vollständiger Client-Image-Workflow in Prüfung; Grundsystem-Workflow getrennt erhalten.** Die Entwicklung läuft auf `dev`; die vereinbarte lokale Umbenennung, reguläre Übernahme des ersten GUI-Commits nach `main` und Rückkehr auf `dev` sind ausgeführt. Die vorhandenen Pi-Nachweise bleiben von vollständigen Image-/Release-Abnahmen getrennt. Stand des Images: [IMAGE_BUILD.md](IMAGE_BUILD.md).

### Vereinbarter Wechsel auf dev

Am 21.12.2026 nach dem geprüften ersten GUI-Commit lokal ausgeführt: Arbeitsstand separat committet, mit `origin` abgeglichen, bisherigen Entwicklungsbranch in `dev` umbenannt, lokalen Main-Stand per Fast-forward an `origin/main` angeglichen und `dev` normal nach `main` gemergt. Anschließend zurück auf `dev` und dessen Stand per Fast-forward an den integrierten Main-Stand angeglichen. Keine fremden Änderungen verworfen; bestehende Main-Historie einschließlich beider Pull-Request-Merges erhalten.

Ausgeführte Reihenfolge nach dem Commit auf dem bisherigen Entwicklungsbranch und nach geprüftem Abgleich mit `origin`:

```bash
git branch -m dev
git switch main
git merge --ff-only origin/main
git merge --no-ff dev
git switch dev
git merge --ff-only main
```

Existiert `dev` bereits oder hat sich `main` zwischenzeitlich verändert, zunächst den tatsächlichen Verlauf klären und regulär integrieren; keine bestehenden Branchzeiger erzwingen. Diese Vereinbarung ist lokal umgesetzt. Remote-Pushes, Tags und Veröffentlichungen wurden dabei nicht ausgeführt.

Der Testworkflow unterstützt während des Übergangs beide Namen `feature/raspi-image` und `dev`, außerdem Pull Requests nach `main`. Beim ersten späteren Push von `dev` dessen Upstream auf `origin/dev` setzen; die geerbte Tracking-Zuordnung zum alten Remote-Branch wurde lokal entfernt, damit keine falsche Zielzuordnung bestehen bleibt. Remote-Push, Löschen des alten Remote-Branches, Tags und Veröffentlichungen bleiben gesonderte Aktionen im jeweils beauftragten Umfang. Der erste vereinbarte Merge übernimmt den geprüften Entwicklungsstand; die noch fehlende Main-Release-Automatik wird separat umgesetzt und geprüft. Ein Merge ersetzt keine Release-, Image- oder vollständige M1–M5-Abnahme.

### Image-Versuche und Übernahme nach main

1. Image-Rezept, Buildwerkzeuge, Workflow und Testanleitung im Image-Branch entwickeln. Basisimage, Architektur, Version und Buildquellen eindeutig festhalten. Branch-Pushes sollen prüfbare Testartefakte mit Versions-/Commitkennung erzeugen, keine regulären Releases.
2. Separates Testmedium am vorhandenen Pi verwenden; tatsächlichen RAM/Revision zuerst ermitteln, Referenzziel bleibt Pi 4 mit 2 GB. Boot, gerätespezifische Zugangseinrichtung, SSH nach Neustart, Netzwerk und Ressourcen prüfen; DEV10 und REL01–REL08 protokollieren. Image ohne App als Grundsystem-Test kennzeichnen. SD-Schreibziel vor einer tatsächlichen Übertragung ausdrücklich klären; bestehende Testinstallation erhalten.
3. Funktionierenden Testbetrieb am realen Pi dokumentieren; Nutzer bestätigt die erforderlichen Beobachtungen. Ein erfolgreicher GitHub-Build allein genügt nicht. CEC-, Player- und vollständige M5-Abnahmen bleiben entsprechend dem enthaltenen Funktionsstand offen.
4. Den geprüften Entwicklungsstand gemäß [vereinbartem Wechsel auf dev](#vereinbarter-wechsel-auf-dev) nach `main` übernehmen. `main` wird weder zurückgesetzt noch durch Force-Push oder Branch-Umbenennung ersetzt. Die Main-Release-Automatik bleibt bis zu ihrer eigenen Implementierung und Prüfung offen.

### Releases für relevante Main-Änderungen

**Aktueller erster Umfang nach Nutzerauftrag:**
`release: published` und `workflow_dispatch` auf `main`, außerdem prüfende Pull
Requests ohne Veröffentlichung. Anleitung und Grenzen im [Image-Build](IMAGE_BUILD.md).
App-Prüfungen laufen dafür zusätzlich auf einem nativen ARM64-GitHub-Runner in
Debian Trixie; das ersetzt keinen Pi-Hardwaretest und ändert den bestätigten
Entwicklungs-Pi nicht. Alle Jobs bauen denselben zuvor festgehaltenen Commit.
Nach einem fehlgeschlagenen Upload nur den ursprünglichen Publish-Job wiederholen;
vorhandene Tags/Assets werden nicht ersetzt. Nach erfolgreicher regulärer PR-Übernahme
bleibt `dev` der Entwicklungsbranch und wird per Fast-forward an Main angeglichen.

**Späterer Zielablauf, noch nicht implementiert: automatische Tags bei Main-Pushes.**
Die folgenden Kriterien beschreiben diesen weiteren Ausbau:

- GitHub Actions soll bei `push` auf `main` zunächst die Änderungen des gesamten Pushes klassifizieren. Reine Dokumentationsänderungen überspringen Image-Build, Tag und Release-Veröffentlichung; Dokumentationsprüfungen dürfen weiterhin laufen. Release-relevant sind Änderungen an Anwendung, Laufzeitressourcen, Abhängigkeiten oder Build-/Image-/Release-Verfahren. Gemischte Pushes mit solchen Änderungen durchlaufen den Release-Ablauf und erzeugen ein Release für den auslösenden Endcommit. Grundlage für den Trigger: [GitHub-Workflow-Ereignisse](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#push).
- Als reine Dokumentation Änderungen an Markdown-Dateien im Projektstamm und unter `docs/` ausnehmen, einschließlich `version.md` und Timeline; zusätzlich reine PNG-/JPG-/JPEG-/WebP-Anleitungsbilder ausschließlich unter `docs/screenshots/`. Der Branch-Filter implementiert diese Einteilung seit 0.0.7. Ein allgemeines Muster wie `docs/**` darf keine dort abgelegten ausführbaren Werkzeuge ausblenden. Laufzeitressourcen und Workflow-Dateien sind keine Dokumentationsausnahme. Neue oder unbekannte Dateipfade bleiben release-relevant, bis ihre Rolle geklärt ist. Die Einteilung muss auch Hinzufügungen, Löschungen und Umbenennungen sowie den gesamten Push-Vergleich berücksichtigen; bei nicht ermittelbarem Vergleich abbrechen statt fälschlich als Dokumentation einzustufen.
- Vor dem Push Versionsfortschreibung und Timeline-Eintrag gemäß `version.md` vorbereiten. Ein Dokumentationsstand benötigt keinen Release-Tag; für release-relevante Änderungen ist eine neue, konsistente Version erforderlich. Im Release-Ablauf `version.md` und abgeleitete Versionsangaben schreibfrei prüfen, genau den auslösenden Commit bauen und Artefakte zuordnen. Kein Versions-Bot-Commit zurück nach `main`, kein Erhöhungskreislauf.
- Erst nach erfolgreichem Build und allen vorgesehenen maschinellen Prüfungen das Release mit Tag `v<Projektversion>` für genau diesen Commit veröffentlichen. Image, Prüfsummen, Versions-/Buildnachweis und Hinweise zu enthaltenen Funktionen/offenen Gerätetests beifügen. Release-Publikation ist kein automatischer Nachweis eines Pi-Tests für jeden neuen Build. GitHub-Releases sind an Tags gebunden; siehe [GitHub-Releases](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases).
- Fehlgeschlagene Läufe veröffentlichen kein Release. Ungültige/fehlende Version, bereits anderweitig verwendeter Tag oder fehlendes Image sind Fehler. Bestehende Tags und veröffentlichte Assets nicht überschreiben. Wiederholung desselben Quellstands ohne neue Inhalte erzeugt kein zweites Release.
- Mehrere release-relevante Main-Pushes müssen jeweils ihren eigenen Commit und Versionsstand behalten. Keine pauschale Abbruchregel einrichten, die erfolgreiche Veröffentlichungen für zwischenliegende release-relevante Pushes unterschlägt. Ein älterer, später fertig werdender Build darf nicht ungeprüft als neuester Stand erscheinen.
- Reguläre Main-Releases und kurzlebige Branch-Testartefakte unterscheiden. Der frühe Testbetrieb bleibt Entwicklungsstand; vollständige JellyBox-Funktion wird erst gemäß M0–M5 abgenommen. MakerLab-InfoBox ist in keinem Image oder Release enthalten.

Die Nutzerentscheidung legt diesen Zielablauf fest; sie ersetzt weder die noch fehlende Implementierung noch einen tatsächlichen Geräte-/GitHub-Lauf. Aktueller Status und Abnahmekriterien stehen im [Prüfplan](TEST_PLAN.md#9-image-branch-und-automatische-main-releases).
