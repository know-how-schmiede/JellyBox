# Entwicklung am Arbeitsplatz-Pi

Aktuelle Projektversion: [version.md](../version.md) · Arbeitsweise: [AGENTS.md](../AGENTS.md) · Meilensteine: [ROADMAP.md](../ROADMAP.md)

**Stand: 20.12.2026 · lokale Anmeldung möglich, Entwicklungszugang noch offen.** JellyBox wird ab M0 nativ auf einem Raspberry Pi 4 Model B mit 2 GB RAM gebaut, ausgeführt und getestet. LXC-Tests sind auf später verschoben. VS Code, Git und Codex können auf Windows bleiben; PowerShell mit SSH/SCP steuert den Pi. Die hardwareunabhängige Architektur bleibt erhalten, auch wenn portable Laufzeittests zunächst ausschließlich auf dem Pi stattfinden.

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

Die Ausgaben von `ip -br address`, `ip route` und der Gerätediagnose sind inzwischen im Nutzerfoto geprüft. Die Diagnose zeigt Debian GNU/Linux 13 (trixie), Root-Dateisystem 29G mit 24G frei sowie Buildmarker 0.0.9 mit dem zum lokalen Full-HD-Artefakt passenden Quellfingerabdruck. Der öffentliche Host-Fingerprint ist inzwischen vollständig im Foto gelesen; Dienststatus und Port noch nicht bestätigt. Benutzeranlage und erneuter lokaler Start ersetzen weder SSH nach Neustart noch eine PowerManager-/Full-Shutdown-Abnahme.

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

Ein eventuell in der abgeschnittenen Diagnose sichtbares Wortende reicht nicht zur Unterscheidung von aktiv und inaktiv. Bisher kein SSH-Verbindungsversuch durch Codex und keine Änderung an Schlüsseldateien, Dateirechten oder Dienstkonfiguration.

**Aktuelle Nutzerentscheidung:** Links und rechts wird jetzt alles angezeigt. Oben und unten bleibt Beschnitt, den der Nutzer für den aktuellen Stand ausdrücklich akzeptiert. Dafür keine weitere Bildkorrektur verlangen. Das ist die Annahme der derzeitigen Konsole; die spätere grafische Oberfläche und ihre Fokusrahmen werden in den vorgesehenen UI-Prüfungen beurteilt.

IMG_1446 zeigt am Ende den erfolgreichen vollständigen Fingerprint-Aufruf. ED25519-Vergleichswert und Quellfoto sind ausschließlich lokal unter `.local/` erfasst. Frühere Benutzerschlüsselerzeugung oder Fehlermeldungen nicht mit dieser letzten erfolgreichen Host-Fingerprint-Ausgabe verwechseln. Noch kein Vergleich mit einem über das Netzwerk gelieferten Server-Schlüssel.

## 2. SSH-Zugang für Codex

Codex soll über PowerShell `ssh` für Remote-Befehle und `scp` für Übertragungen verwenden können. Beide Programme sind am Windows-Arbeitsplatz am 19.12.2026 gefunden worden; eine Verbindung zu einem Pi wurde noch nicht getestet. SSH ermöglicht Remote-Terminalzugriff, SCP Dateitransfer. Siehe [Raspberry-Pi-Fernzugriff](https://www.raspberrypi.com/documentation/computers/remote-access.html#ssh) und [Windows-OpenSSH](https://learn.microsoft.com/en-us/windows-server/administration/openssh/openssh-overview).

Vor der ersten Verbindung gemeinsam festhalten: Hostname/IP oder SSH-Alias, Port, Benutzer, Schlüsselnutzung, bestätigter Host-Fingerprint, Pi-Projektverzeichnis, Release-/Installationsverzeichnis und späterer Dienstname. Keine Adressen, Benutzer oder Zielpfade raten. Rechnerbezogene Angaben in einer lokalen, von Git ausgeschlossenen Projektkonfiguration oder der lokalen SSH-Konfiguration speichern; die konkrete Projektkonfigurationsdatei samt Git-Ausschluss entsteht erst bei Einrichtung. Zugangsdaten und private Schlüssel gehören nicht in Repository, Timeline oder Chat.

Für selbstständige Abläufe Schlüsselanmeldung mit lokal verfügbarem Schlüssel beziehungsweise entsperrtem SSH-Agent vorsehen. Der Nutzer richtet die Schlüsselverfügbarkeit ein; ein notwendiger Entsperrdialog bleibt ein interaktiver Schritt. Den ersten Host-Fingerprint über den lokalen Pi-Zugang prüfen und anschließend die Hostprüfung beibehalten. Ein geänderter Fingerprint wird geklärt, nicht automatisch akzeptiert.

Aktuell fehlen vor der ersten Verbindung noch vollständiger Dienststatus, Port, Anmeldeart und bestätigte Arbeitsziele. Die nächsten angeforderten lokalen Leseaufrufe lauten:

```bash
systemctl is-active ssh
sudo /usr/sbin/sshd -T | grep '^port '
```

`sshd -T` prüft die Konfiguration, gibt wirksame Einstellungen aus und beendet sich; es startet keinen Server. Quelle: [OpenSSH-Handbuch](https://man.openbsd.org/sshd#T). Ein sudo-Kennwort nur lokal am Pi eingeben. Fehlermeldungen ebenfalls als Befund melden, keine Aktivierung oder Konfigurationsänderung daraus ableiten.

Ein Vorschlag für Quell-, Versions- und Aktivierungspfad unter dem Benutzer-Home sowie den späteren Dienstnamen ist lokal vorbereitet und dem Nutzer zur Bestätigung vorgelegt. Er gilt noch nicht als freigegeben, Verzeichnisse wurden nicht angelegt. M0 läuft zunächst ohne Dienst. Vor Netzwerkzugriff erst diese Angaben klären, anschließend den Server-Schlüssel mit dem am Pi gelesenen Vergleichswert prüfen und die Anmeldung einrichten.

Ein normaler Entwicklungsbenutzer baut und testet die Anwendung. Privilegierte Aktionen werden auf die benötigte Einrichtung, Installation und Dienststeuerung begrenzt; kein allgemeiner passwortloser Root-Zugang als Voraussetzung. Konkrete Rechte beim Einrichten prüfen, nicht ungeprüft annehmen. Codex benötigt außerdem Netzwerkzugang aus seiner jeweiligen Ausführungsumgebung; eine Sandbox kann dafür eine zusätzliche Freigabe erfordern.

Ist der Test-Pi eindeutig bestätigt und der Entwicklungszugriff eingerichtet, darf Codex im beauftragten Entwicklungsablauf Routineübertragungen, Builds, Tests, JellyBox-Dienstwechsel und Logprüfungen selbstständig ausführen. SD-Neubeschreiben, Neuinstallation des Betriebssystems und Änderungen am SSH-Zugang sind eigene Aktionen. Dieses Dokument richtet noch keine Verbindung ein und führt kein Update aus.

## 3. Ablauf eines Testupdates

1. Zielidentität und Erreichbarkeit prüfen. Aktuell installierte Version, verfügbaren Speicher und Dienstzustand erfassen; Quelle, geplante Version und konkretes Ziel anzeigen.
2. Quellstand mit Version und Git-Commit in ein getrenntes Arbeitsverzeichnis auf dem Pi übertragen. Bei noch nicht committierten Quellen zusätzlich den abweichenden Stand eindeutig erfassen; ein Commit allein bezeichnet diese Dateien nicht vollständig. Zugangsdaten, `.git`, Caches und rechnerlokale Konfiguration nicht übertragen.
3. Nativ auf dem Pi formatprüfen, linten, testen und bauen. Zunächst den bestehenden Dienst weiterlaufen lassen. Ein fehlgeschlagener Build verändert die aktive Version nicht.
4. Erfolgreichen Build als separates Release vorbereiten; Binärdatei, Ressourcen und Versions-/Quellnachweis prüfen. Konfiguration, Jellyfin-Sitzung und Wiedergabestand außerhalb des austauschbaren Programmbestands behalten.
5. Vor Aktivierung laufende Wiedergabe warnend und geordnet beenden, Position sichern und den Dienst stoppen. Im Wartungszustand automatische PowerManager-Abschaltungen blockieren. Das vorbereitete Release vollständig aktivieren und den Dienst neu starten; keine laufende Binärdatei teilweise überschreiben.
6. Dienstzustand, tatsächlich laufende Version und bereinigte Logs prüfen; bei UI-/Playeränderungen Bild/Ton/Bedienung am Monitor prüfen. Bei Fehler die vorherige kompatible Version wieder aktivieren und Rückkehr prüfen. Änderungen am Datenformat benötigen eine ausdrücklich geprüfte Migrations-/Rückkehrstrategie.
7. Timeline und Testprotokoll mit Version, Quellstand, Übertragungszeit, Zielkennung, aktivem Stand, Ergebnissen und offenen Sichtprüfungen aktualisieren. Ein fehlgeschlagener Versuch wird nicht als installiert oder bestanden verbucht.

Ausgangssystem, SSH und Netzwerk bleiben bei normalen JellyBox-Updates erhalten. Ein Neustart des Pi ist nur erforderlich, wenn die konkrete Änderung ihn benötigt; danach SSH und Versionsstand erneut prüfen. Kompilier- und Diensteprozesse dürfen den SSH-Zugang nicht vom JellyBox-Prozess abhängig machen.

Codex kann Kommandos, Logs und geeignete maschinelle Prüfungen auswerten. SSH allein zeigt das physische Monitorbild nicht. Visuelle Abnahme, hörbarer Ton und Fernbedienung benötigen Nutzerbeobachtung oder später einen gesondert nachgewiesenen Aufnahmeweg. Erfolgreicher Dienststart ersetzt diese Abnahme nicht. Bis zum vorhandenen Dienst läuft M0 als Textdemo in der SSH-Sitzung; die zugehörigen Dienstprüfungen bleiben offen.

## 4. Automatische Versionierung und Timeline

**Zentrale Versionsquelle angelegt; Automatik und App-Anbindung noch nicht implementiert.** [version.md](../version.md) ist die einzige redaktionelle Quelle der Projektversion für Dokumentation, Build und App. Die dort festgelegten Fortschreibungs- und Synchronisierungsregeln sind verbindlich. Mit M0 übernimmt `package.version` im einzigen `Cargo.toml` den daraus abgeleiteten Wert; Cargo ist keine zweite redaktionelle Versionsquelle. Keine zusätzliche `version.py` oder hart codierte App-Version anlegen.

Für den ersten M0-Softwarestand ist `0.1.0` vorgesehen. Bereits die aktuelle Dokumentationsbasis trägt eine Projektversion; sie bedeutet keinen Software-Release. Bis M0 wird die Fortschreibung manuell als zusammengehörige Änderung durchgeführt. Später erhöht der geplante Ablauf bei einem neuen abgeschlossenen Änderungspaket einschließlich Dokumentation standardmäßig automatisch die Patchnummer in `version.md`. Neue Funktionsetappen oder inkompatible Änderungen werden bewusst Minor/Major zugeordnet. Wiederholungen unveränderter Builds, Tests oder Transfers erzeugen keine neue Version; Versuche erhalten eigene Zeitstempel und Ergebnisse. Frühere unversionierte Planungsstände bleiben historisch erhalten.

Ein späteres gemeinsames Werkzeug bereitet `version.md`, die abgeleiteten Cargo-Angaben einschließlich des eigenen Cargo.lock-Paketeintrags und den Eintrag in [Timeline.md](../Timeline.md) konsistent vor. Sein schreibfreier Prüfmodus muss vor Builds fehlende, ungültige oder abweichende Versionsangaben ablehnen. Bei Fehlern darf kein halbfertiger Versionsstand verbleiben. Der Ablauf darf weder durch einen erneuten CI-Lauf noch durch seinen eigenen Timeline-Eintrag eine weitere Erhöhung auslösen. Bereits abgeschlossene oder ausgelieferte Versionen dürfen nicht mit anderen Inhalten überschrieben werden. Änderungen am selben noch offenen Kandidaten und erneute Testversuche bleiben durch Quellstand und Versuch getrennt nachvollziehbar.

Der Timeline-Eintrag wird von Codex mit dem tatsächlichen Änderungstext versorgt und im gemeinsamen Ablauf automatisch angelegt beziehungsweise aktualisiert. Er enthält mindestens Datum/Uhrzeit mit Zeitzone, konkrete Projektversion, Änderungen mit Grund, Git-/Quellstand, Prüfungen, Übertragungs-/Installationsstatus, Rückkehrversuch und offene Nachtests. Hostnamen, Adressen und Zugangsdaten durch eine unkritische Zielkennung ersetzen. Automatische Nummerierung ersetzt keine inhaltlich korrekte Änderungsbeschreibung.

Die gebaute Anwendung übernimmt den aus `version.md` synchronisierten und geprüften Cargo-Wert mit `env!("CARGO_PKG_VERSION")` in eine gemeinsame Versionskonstante. `jellybox --version`, Startprotokoll und später die Diagnose-/Infoansicht verwenden diese Konstante; sichtbare Darstellung: `JellyBox – Version <Projektversion>`. Die Binärdatei muss ihre gebaute Version auch ohne Repository melden. Pakete und Images verwenden dieselbe Projektversion plus nachvollziehbare Buildkennung. Die installierte Version wird nach jedem Update aus dem tatsächlich laufenden Programm überprüft; eine lokale Versionsänderung allein ist kein Installationsnachweis. Git-Tags und Release-Publikation sollen künftig im Main-Workflow aus Abschnitt 7 erfolgen; derzeit noch nicht implementiert.

## 5. Frühe Images und spätere Tests

Die Bedienung von Raspberry Pi Imager für Einsteiger steht in [SD_KARTE_SCHREIBEN.md](SD_KARTE_SCHREIBEN.md); der [technische Image-Build](IMAGE_BUILD.md) bleibt davon getrennt. Der Nutzer hat den Schreibabschluss und danach den Boot bis zur Benutzereinrichtung am Samsung-TV belegt. Lesbarkeit und Abschluss der Einrichtung sowie vollständige Verifikation sind noch offen; siehe [TV-Start](SD_KARTE_SCHREIBEN.md#erster-start-am-samsung-tv-textdialog-zu-klein).

Die ersten Versuche für ein bootfähiges SD-Testimage und die Release-Automatik werden im Branch `feature/raspi-image` durchgeführt. Ein frühes Grundsystem-Image darf zunächst ohne JellyBox-App entstehen; dies ist ausdrücklich zu kennzeichnen. Das Entwicklungsgrundsystem benötigt vor Anwendungsentwicklung den bestätigten SSH-Zugang; dafür muss nicht auf den eigenen Image-Workflow gewartet werden. Anwendungsbuilds und Funktionstests erfolgen im festgelegten Entwicklungsablauf auf dem Pi. Ein späterer Image-Build darf einen exakt zugeordneten dort getesteten Anwendungsstand übernehmen. GitHub-Läufe gelten nicht als Ersatz für Zielgerätetests.

Lokal bleiben die vier letzten erfolgreichen Testimages erhalten; ein erfolgreicher Neubau bereinigt ältere verwaltete Image-Dateien automatisch. Quellarchive und Buildnachweise bleiben bestehen, fehlgeschlagene Builds löschen nichts. Umfang, schreibfreie Vorschau und Grenzen der Wiederherstellung stehen im [Image-Build](IMAGE_BUILD.md#lokale-aufbewahrung-und-wiederherstellung). Die bestehende MicroSD und die GitHub-Aufbewahrung werden dadurch nicht verändert.

Ein Entwicklungsimage muss den SSH-Dienst bereitstellen und die gerätespezifische Zugangseinrichtung ermöglichen. Benutzer, freigegebener öffentlicher Schlüssel und Netzwerk werden bei der Geräteinbetriebnahme gesetzt; keine privaten Schlüssel, universellen Passwörter oder gemeinsamen SSH-Hostschlüssel in das generische Image aufnehmen. Erstinstallation und Wiederherstellung per Image bleiben vom laufenden SSH-Anwendungsupdate getrennt. A/B-Systemupdates mit Bootprüfung sind eine spätere eigene Entscheidung vor dem endgültigen Partitionslayout.

LXC-Tests und Windows-Laufzeittests werden jetzt nicht aufgebaut und blockieren M0–M5 nicht. MakerLab-InfoBox bleibt ein möglicher zukünftiger Variantenentwurf außerhalb dieses Projekts. Dafür werden hier weder Entwicklungsumgebung, LXC-Server, Profil, Integration noch Tests eingerichtet. Klare Modulgrenzen dürfen spätere Wiederverwendung erleichtern; allein daraus entsteht kein zusätzlicher Entwicklungsauftrag. Image-Buildwerkzeuge, Änderungsklassifikation und Branch-Testworkflow sind jetzt lokal implementiert; siehe [Image-Build](IMAGE_BUILD.md). Die Image-Dateibearbeitung und Werkzeugtests in Ubuntu-WSL sind keine ARM-App-Laufzeittests. Cargo-Versionsautomatik, Main-Release-Workflow, Übertragungsskript und SSH-Konfiguration bleiben offen.

## 6. Offene Einrichtung und Abnahme

Lokale Einrichtung/Startfolge, LAN-Adresse/Standardroute sowie die gezeigte Modell-/RAM-/OS-Diagnose und Buildmarker 0.0.9 sind belegt. Konsolenbild akzeptiert und öffentlicher Host-Fingerprint gelesen. Noch fehlen Netzwerkvergleich dieses Fingerprints, vollständiger SSH-Status/Port und Zugang, Schlüssel-/Agent-Verfügbarkeit, bestätigte Arbeitsziele und Dienstrechte sowie DNS/Internet, gemessene aktive Auflösung und Audio-/CEC-Fähigkeiten. Keine Pi-Befehle durch Codex ausgeführt. Der [Prüfplan](TEST_PLAN.md#6-entwicklungszugang-updates-und-versionierung) enthält DEV01–DEV10; der [aktuelle Vorbereitungsstand](TEST_PLAN.md#20-konsolenbild-akzeptiert-und-host-fingerprint-gelesen) ist separat erfasst. Ergebnisse und Änderungen werden in der [Timeline](../Timeline.md) geführt.

## 7. Branches und automatische Releases

**Image-Build und Branch-Testworkflow lokal implementiert; Main-Release-Workflow noch offen.** Der lokale Branch `feature/raspi-image` wurde ursprünglich auf Basis von `e08820f` angelegt. Die Dokumentation ist inzwischen in Commit `805c9a8` enthalten; die ersten Image-Werkzeuge entstehen darauf im Arbeitsbaum. Ein Grundsystem-Testimage ist lokal gebaut; noch kein GitHub-Lauf, Merge nach main oder Release ausgeführt. Stand und Tests stehen in [IMAGE_BUILD.md](IMAGE_BUILD.md).

### Image-Versuche und Übernahme nach main

1. Image-Rezept, Buildwerkzeuge, Workflow und Testanleitung im Image-Branch entwickeln. Basisimage, Architektur, Version und Buildquellen eindeutig festhalten. Branch-Pushes sollen prüfbare Testartefakte mit Versions-/Commitkennung erzeugen, keine regulären Releases.
2. Separates Testmedium am vorhandenen Pi verwenden; tatsächlichen RAM/Revision zuerst ermitteln, Referenzziel bleibt Pi 4 mit 2 GB. Boot, gerätespezifische Zugangseinrichtung, SSH nach Neustart, Netzwerk und Ressourcen prüfen; DEV10 und REL01–REL08 protokollieren. Image ohne App als Grundsystem-Test kennzeichnen. SD-Schreibziel vor einer tatsächlichen Übertragung ausdrücklich klären; bestehende Testinstallation erhalten.
3. Funktionierenden Testbetrieb am realen Pi dokumentieren; Nutzer bestätigt die erforderlichen Beobachtungen. Ein erfolgreicher GitHub-Build allein genügt nicht. CEC-, Player- und vollständige M5-Abnahmen bleiben entsprechend dem enthaltenen Funktionsstand offen.
4. Geprüften Branch per Pull Request/Merge nach `main` übernehmen. `main` wird weder zurückgesetzt noch durch Force-Push oder Branch-Umbenennung ersetzt. Die erste Übernahme bringt auch den zuvor geprüften Main-Release-Workflow mit.

### Releases für relevante Main-Änderungen

- GitHub Actions soll bei `push` auf `main` zunächst die Änderungen des gesamten Pushes klassifizieren. Reine Dokumentationsänderungen überspringen Image-Build, Tag und Release-Veröffentlichung; Dokumentationsprüfungen dürfen weiterhin laufen. Release-relevant sind Änderungen an Anwendung, Laufzeitressourcen, Abhängigkeiten oder Build-/Image-/Release-Verfahren. Gemischte Pushes mit solchen Änderungen durchlaufen den Release-Ablauf und erzeugen ein Release für den auslösenden Endcommit. Grundlage für den Trigger: [GitHub-Workflow-Ereignisse](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#push).
- Als reine Dokumentation Änderungen an Markdown-Dateien im Projektstamm und unter `docs/` ausnehmen, einschließlich `version.md` und Timeline; zusätzlich reine PNG-/JPG-/JPEG-/WebP-Anleitungsbilder ausschließlich unter `docs/screenshots/`. Der Branch-Filter implementiert diese Einteilung seit 0.0.7. Ein allgemeines Muster wie `docs/**` darf keine dort abgelegten ausführbaren Werkzeuge ausblenden. Laufzeitressourcen und Workflow-Dateien sind keine Dokumentationsausnahme. Neue oder unbekannte Dateipfade bleiben release-relevant, bis ihre Rolle geklärt ist. Die Einteilung muss auch Hinzufügungen, Löschungen und Umbenennungen sowie den gesamten Push-Vergleich berücksichtigen; bei nicht ermittelbarem Vergleich abbrechen statt fälschlich als Dokumentation einzustufen.
- Vor dem Push Versionsfortschreibung und Timeline-Eintrag gemäß `version.md` vorbereiten. Ein Dokumentationsstand benötigt keinen Release-Tag; für release-relevante Änderungen ist eine neue, konsistente Version erforderlich. Im Release-Ablauf `version.md` und abgeleitete Versionsangaben schreibfrei prüfen, genau den auslösenden Commit bauen und Artefakte zuordnen. Kein Versions-Bot-Commit zurück nach `main`, kein Erhöhungskreislauf.
- Erst nach erfolgreichem Build und allen vorgesehenen maschinellen Prüfungen das Release mit Tag `v<Projektversion>` für genau diesen Commit veröffentlichen. Image, Prüfsummen, Versions-/Buildnachweis und Hinweise zu enthaltenen Funktionen/offenen Gerätetests beifügen. Release-Publikation ist kein automatischer Nachweis eines Pi-Tests für jeden neuen Build. GitHub-Releases sind an Tags gebunden; siehe [GitHub-Releases](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases).
- Fehlgeschlagene Läufe veröffentlichen kein Release. Ungültige/fehlende Version, bereits anderweitig verwendeter Tag oder fehlendes Image sind Fehler. Bestehende Tags und veröffentlichte Assets nicht überschreiben. Wiederholung desselben Quellstands ohne neue Inhalte erzeugt kein zweites Release.
- Mehrere release-relevante Main-Pushes müssen jeweils ihren eigenen Commit und Versionsstand behalten. Keine pauschale Abbruchregel einrichten, die erfolgreiche Veröffentlichungen für zwischenliegende release-relevante Pushes unterschlägt. Ein älterer, später fertig werdender Build darf nicht ungeprüft als neuester Stand erscheinen.
- Reguläre Main-Releases und kurzlebige Branch-Testartefakte unterscheiden. Der frühe Testbetrieb bleibt Entwicklungsstand; vollständige JellyBox-Funktion wird erst gemäß M0–M5 abgenommen. MakerLab-InfoBox ist in keinem Image oder Release enthalten.

Die Nutzerentscheidung legt diesen Zielablauf fest; sie ersetzt weder die noch fehlende Implementierung noch einen tatsächlichen Geräte-/GitHub-Lauf. Aktueller Status und Abnahmekriterien stehen im [Prüfplan](TEST_PLAN.md#9-image-branch-und-automatische-main-releases).
