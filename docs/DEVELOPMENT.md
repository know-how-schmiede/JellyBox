# Entwicklung am Arbeitsplatz-Pi

**Stand: 19.12.2026 · verbindliche Entwicklungsanforderungen, noch nicht eingerichtet.** JellyBox wird ab M0 nativ auf einem Raspberry Pi 4 Model B mit 2 GB RAM gebaut, ausgeführt und getestet. LXC-Tests sind auf später verschoben. VS Code, Git und Codex können auf Windows bleiben; PowerShell mit SSH/SCP steuert den Pi. Die hardwareunabhängige Architektur bleibt erhalten, auch wenn portable Laufzeittests zunächst ausschließlich auf dem Pi stattfinden.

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

## 2. SSH-Zugang für Codex

Codex soll über PowerShell `ssh` für Remote-Befehle und `scp` für Übertragungen verwenden können. Beide Programme sind am Windows-Arbeitsplatz am 19.12.2026 gefunden worden; eine Verbindung zu einem Pi wurde noch nicht getestet. SSH ermöglicht Remote-Terminalzugriff, SCP Dateitransfer. Siehe [Raspberry-Pi-Fernzugriff](https://www.raspberrypi.com/documentation/computers/remote-access.html#ssh) und [Windows-OpenSSH](https://learn.microsoft.com/en-us/windows-server/administration/openssh/openssh-overview).

Vor der ersten Verbindung gemeinsam festhalten: Hostname/IP oder SSH-Alias, Port, Benutzer, Schlüsselnutzung, bestätigter Host-Fingerprint, Pi-Projektverzeichnis, Release-/Installationsverzeichnis und späterer Dienstname. Keine Adressen, Benutzer oder Zielpfade raten. Rechnerbezogene Angaben in einer lokalen, von Git ausgeschlossenen Projektkonfiguration oder der lokalen SSH-Konfiguration speichern; die konkrete Projektkonfigurationsdatei samt Git-Ausschluss entsteht erst bei Einrichtung. Zugangsdaten und private Schlüssel gehören nicht in Repository, Timeline oder Chat.

Für selbstständige Abläufe Schlüsselanmeldung mit lokal verfügbarem Schlüssel beziehungsweise entsperrtem SSH-Agent vorsehen. Der Nutzer richtet die Schlüsselverfügbarkeit ein; ein notwendiger Entsperrdialog bleibt ein interaktiver Schritt. Den ersten Host-Fingerprint über den lokalen Pi-Zugang prüfen und anschließend die Hostprüfung beibehalten. Ein geänderter Fingerprint wird geklärt, nicht automatisch akzeptiert.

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

**Geplante Automatik, noch nicht implementiert.** Mit M0 wird `package.version` im einzigen `Cargo.toml` zur zentralen Softwareversion. Cargo verwendet dafür Versionsangaben nach Semantic Versioning; siehe [Cargo-Manifest](https://doc.rust-lang.org/cargo/reference/manifest.html#the-version-field). Keine zusätzliche `version.py` oder manuell parallel gepflegte Versionsdatei für dieses Rust-Projekt anlegen.

Für den ersten M0-Softwarestand ist `0.1.0` vorgesehen. Danach erhöht der geplante Versionierungsablauf bei einem neuen abgeschlossenen Änderungspaket standardmäßig automatisch die Patchnummer. Neue Funktionsetappen oder inkompatible Änderungen werden bewusst einer Minor-/Major-Version zugeordnet. Reine Wiederholungen eines unveränderten Builds, Testlaufs oder Transfers erzeugen keine neue Softwareversion; Versuche erhalten eigene Zeitstempel und Ergebnisse. Weitere abgeschlossene Dokumentationsänderungen werden ab Einführung der Softwareversion ebenfalls zugeordnet. Bis dahin stehen sie als Planungsstände in der Timeline.

Ein späteres gemeinsames Werkzeug bereitet Versionsänderung, den zugehörigen Cargo.lock-Eintrag und den Eintrag in [Timeline.md](../Timeline.md) konsistent vor. Bei Fehlern darf kein halbfertiger Versionsstand verbleiben. Der Ablauf darf weder durch einen erneuten CI-Lauf noch durch seinen eigenen Timeline-Eintrag eine weitere Erhöhung auslösen. Bereits ausgelieferte Versionen dürfen nicht mit anderen Inhalten überschrieben werden. Mehrere Änderungen eines noch nicht ausgelieferten Kandidaten und erneute Testversuche bleiben durch Quellstand und Versuch getrennt nachvollziehbar.

Der Timeline-Eintrag wird von Codex mit dem tatsächlichen Änderungstext versorgt und im gemeinsamen Ablauf automatisch angelegt beziehungsweise aktualisiert. Er enthält mindestens Datum/Uhrzeit mit Zeitzone, Version oder Kennzeichnung als Planungsstand, Änderungen mit Grund, Git-/Quellstand, Prüfungen, Übertragungs-/Installationsstatus, Rückkehrversuch und offene Nachtests. Hostnamen, Adressen und Zugangsdaten durch eine unkritische Zielkennung ersetzen. Automatische Nummerierung ersetzt keine inhaltlich korrekte Änderungsbeschreibung.

Die gebaute Anwendung übernimmt ihre Version aus Cargo und zeigt sie über eine Versionsabfrage, im Startprotokoll und später in der Diagnose-/Infoansicht an. Pakete und Images verwenden dieselbe Projektversion plus nachvollziehbare Buildkennung. Die installierte Version wird nach jedem Update aus dem tatsächlich laufenden Programm überprüft; eine lokale Versionsänderung allein ist kein Installationsnachweis. Git-Tags und Release-Publikation sind gesonderte Schritte.

## 5. Frühe Images und spätere Tests

Ein früher GitHub-Workflow kann später ein bootfähiges SD-Testimage paketieren. Das Entwicklungsgrundsystem benötigt bereits vorher den bestätigten SSH-Zugang; dafür muss nicht auf den eigenen Image-Workflow gewartet werden. Anwendungsbuilds und Funktionstests erfolgen im festgelegten Entwicklungsablauf auf dem Pi. Ein späterer Image-Build darf einen exakt zugeordneten dort getesteten Anwendungsstand übernehmen. GitHub-Läufe gelten nicht als Ersatz für Zielgerätetests.

Ein Entwicklungsimage muss den SSH-Dienst bereitstellen und die gerätespezifische Zugangseinrichtung ermöglichen. Benutzer, freigegebener öffentlicher Schlüssel und Netzwerk werden bei der Geräteinbetriebnahme gesetzt; keine privaten Schlüssel, universellen Passwörter oder gemeinsamen SSH-Hostschlüssel in das generische Image aufnehmen. Erstinstallation und Wiederherstellung per Image bleiben vom laufenden SSH-Anwendungsupdate getrennt. A/B-Systemupdates mit Bootprüfung sind eine spätere eigene Entscheidung vor dem endgültigen Partitionslayout.

LXC-Tests und Windows-Laufzeittests werden jetzt nicht aufgebaut und blockieren M0–M5 nicht. Der mögliche spätere LXC-Server des eigenständigen InfoBox-Projekts bleibt davon unberührt. Für JellyBox werden aktuell weder Workflow, Versionswerkzeug, Übertragungsskript noch SSH-Konfiguration implementiert.

## 6. Offene Einrichtung und Abnahme

Noch fehlen der tatsächlich aufgestellte Pi, OS-Version, Monitor-/CEC-Fähigkeiten, bestätigte Verbindungsdaten, Schlüssel-/Agent-Verfügbarkeit, Zielpfade und Dienstrechte. Diese Angaben werden bei der Einrichtung erhoben; die Dokumentationsarbeit benötigt sie noch nicht. Der [Prüfplan](TEST_PLAN.md#6-entwicklungszugang-updates-und-versionierung) enthält DEV01–DEV10. Ergebnisse und Änderungen werden in der [Timeline](../Timeline.md) geführt.
