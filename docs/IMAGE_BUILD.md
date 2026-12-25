# Raspberry-Pi-Images und GitHub-Releases

Aktuelle Projektversion: [version.md](../version.md) · Arbeitsweise: [AGENTS.md](../AGENTS.md) · Planung: [ROADMAP.md](../ROADMAP.md)

Für die Bedienung ohne Buildkenntnisse gibt es die [Anfängeranleitung zum Schreiben der MicroSD](SD_KARTE_SCHREIBEN.md). Dieses Dokument beschreibt die technischen Hintergründe und den vorhandenen Image-Stand.

## Stand und Umfang

Der am 25.12.2026 bis 0.1.51 bestätigte Entwicklungsstand ist regulär über
[PR 7](https://github.com/know-how-schmiede/JellyBox/pull/7) nach Main übernommen und als [Release v0.1.52](https://github.com/know-how-schmiede/JellyBox/releases/tag/v0.1.52)
veröffentlicht. Enthalten sind GUI-Runde BUG11–BUG19, alle sieben Menü-Icons,
CEC-Korrektur BUG20 und die überarbeitete Anfängeranleitung. Tag, App und
vollständiges Image gehören zu `d0fc2255b83cc3010742ae0c131cbe8235ce55d7`.
ARM64-/Image-Prüfungen, alle acht öffentlichen Downloads, exakte Git-Quellen
und vollständige XZ-/Rohimageprüfung sind bestanden; lokales Imager-Manifest
erstellt. [Nachweise](TEST_PLAN.md#61-main-image-nach-gui-und-cec-bestätigung).
Neuer SD-Erststart, Wiederanlauf und detaillierte Geräteabnahmen bleiben offen.
Die folgenden Veröffentlichungsnachweise bleiben historisch erhalten.

Der am 24.12.2026 beauftragte aktuelle Entwicklungsstand ist über [PR 6](https://github.com/know-how-schmiede/JellyBox/pull/6)
regulär nach Main übernommen und als [Release v0.1.38](https://github.com/know-how-schmiede/JellyBox/releases/tag/v0.1.38) veröffentlicht.
Tag, App und vollständiges Image gehören zu `761823689233937ffdab7c93cbadfb602f7a3562`. Neue Startseite,
Bildlaufleisten und Einstellungsseiten, fester App-Nutzer und Ausschaltberechtigung
sind enthalten. Öffentliche Downloads haben ein gesperrtes App-Passwort und keine
privaten Wartungs-/WLAN-/Jellyfin-Daten. Alle acht Downloads, exakte Git-Quellen
und vollständige XZ-Dekomprimierung sind lokal unabhängig geprüft; Imager-Manifest
erstellt. [Nachweise](TEST_PLAN.md#56-main-release-mit-aktuellem-dev-stand).
Neuer SD-Erststart und offene TV-Abnahmen bleiben getrennt. Der folgende
Release-Nachweis beschreibt den früheren Benutzerablauf.

Nach der grundsätzlichen Navigationsbestätigung wurde der geprüfte App-Stand
regulär nach Main übernommen und erfolgreich als neues Client-Image gebaut.
[Release v0.1.25 mit Downloads](https://github.com/know-how-schmiede/JellyBox/releases/tag/v0.1.25); Tag und Image gehören zum
Main-Commit 0530c0d197e3. Alle Downloads sind zusätzlich lokal SHA256-geprüft. [Prüfstand und Laufnachweise](TEST_PLAN.md#49-main-image-nach-navigationsprobe).
Dieses Image nutzt weiterhin den bisherigen Imager-Benutzerablauf. Die
[beauftragte Vereinfachung mit festem Nutzer und Testpasswort](IMAGE_USER.md#beauftragter-nächster-schritt-auf-dev)
ist Bestandteil des aktuellen Dev-Testimages; [aktueller Ablauf](#neues-dev-testimage-mit-festem-nutzer).

Der neue [SD-Image-Workflow](../.github/workflows/release-image.yml) baut erstmals
ein vollständiges Client-Image mit App und Autostart. Benutzeranleitung:
[Image auf zweitem Pi testen](IMAGE_INSTALL.md). Dieser Versuch hat Vorrang vor
weiterer GUI-Entwicklung. Der folgende Grundsystem-Nachweis bleibt historisch
getrennt; das laufende erste Gerät wird beim Image-Build nicht verändert.

## Vollständiges Client-Image

Der Erststart-Bugfix ist im [Prüfplan](TEST_PLAN.md#40-image-erststart-bugfix) dokumentiert.
Die Image-Erstellung erhält `uninitialized` als systemd-Erststartkennzeichnung;
eine leere `machine-id` würde die native SSH-Schlüsselerzeugung überspringen.
Grundlage: [systemd First Boot Semantics](https://www.freedesktop.org/software/systemd/man/latest/machine-id.html#First%20Boot%20Semantics).
Der vorhandene Pi-OS-Dienst zur Schlüsselerzeugung bleibt aktiviert. Ein explizites
Preset erhält den JellyBox-Erststart-Timer bei den systemd-Erststart-Presets.

Vor der Komprimierung startet ein Test eine wegwerfbare Overlay-Kopie im
systemd-Container je zweimal ohne Anpassung und mit Wartungskonto. Er prüft die SSH-Erzeugung, den erreichbaren SSH-Dienst,
stabile Schlüssel beim zweiten Start sowie das echte Benutzer-Setup und den Launcher
mit UID 1000. Die tatsächliche Cloud-init-Nutzerbehandlung wird geprüft; der
Spielerprozess wird simuliert. Vollständiger Cloud-init-Boot und Hardwarezugriff
bleiben Geräteprüfungen. Die produktive Image-Datei bleibt ohne Schlüssel
und mit unverändertem App-Binärhash. Gerätetests bleiben erforderlich.

- Pull Requests nach `main` prüfen relevante Änderungen durch ARM64-Anwendungsbau
  und Image-Dateibau, ohne Release. Reine Markdown-Änderungen lösen diesen Bau nicht aus.
- **Actions → JellyBox SD image and release → Run workflow → main** hält den aktuellen
  Main-Commit fest, baut ihn und veröffentlicht nach Erfolg ein Vorabrelease
  `v<Projektversion>` mit Downloads. Ein vom Nutzer veröffentlichtes Release löst
  denselben Build für seinen Tag aus. Der Tag muss zur zentralen Version passen
  und sein Commit bereits in `main` enthalten sein. Ein Main-Push allein erstellt
  in diesem ersten Versuch noch keinen Tag; die weitergehende Push-Automatik bleibt offen.
- [ci_client_bundle.sh](../tools/ci_client_bundle.sh) baut und prüft auf einem
  nativen ARM64-Runner in einem per Datum und Digest fixierten Debian-Trixie-Container. Core und GUI
  durchlaufen Formatprüfung, Clippy und Tests; der Releasebuild wird zuletzt gebaut.
  Drei kurze stumme Testbild-Clips werden erzeugt. Private Medien fehlen.
- [build_client_image.py](../tools/build_client_image.py) verifiziert die feste
  OS-Basis und den passenden Client. Es erweitert ausschließlich eine temporäre
  Image-Datei auf 6 GiB, prüft Partitionen und Loop-Zuordnung, installiert Laufzeitpakete
  im ARM64-Chroot und bindet am ersten Start das feste Konto jellybox/UID 1000 ein.
  Hostschlüssel, Rechnerkennung, persönliche Konten, WLAN und Jellyfin-Sitzungen werden nicht übernommen.
  Nur der geprüfte gesperrte `pi`-Platzhalter mit Shell-Skelett wird in das App-Konto
  überführt; personalisierte OS-Basen werden abgewiesen. Ein Boot-Timer wartet für das Setup auf
  Cloud-Init, ohne das normale Bootziel durch eine zyklische Abhängigkeit zu blockieren.
- JellyBox läuft als Benutzerdienst mit Linger, Gerätgruppen, privaten Zustandsdateien
  und unverändertem getesteten Anwendungscode. Keine Root-GUI. Ausschaltberechtigung
  wird für neue Images gezielt für den festen App-Nutzer und seine Dienst-Cgroup
  eingerichtet. Die Imageprüfung fragt echte Polkit-Entscheidungen und CanPowerOff
  ab; fremde Aufrufer, Neustart und Inhibitor-Umgehung erhalten keine Freigabe durch
  diese Regel. Kein tatsächlicher Shutdown im Container; siehe Installationsanleitung.
- Dateisystemprüfung, ARM64-/Versions-/Binärhashprüfung, auflösbare Bibliotheken und
  GStreamer-Plugins werden vor dem Komprimieren geprüft. Das ist keine Boot-/TV-Abnahme.
- Downloads: `.img.xz`, `build-info.json`, `source-manifest.json`, exaktes `source.tar.gz`,
  `runtime-packages.txt`, `SHA256SUMS`, Imager-Hilfe und Installation. Paketversionen
  werden aufgezeichnet. Trotz fester OS-Basis, Lockdatei und Container-Digest werden
  APT-Updates bezogen; ein Neubau ist daher nicht als bytegleich zugesagt.
- Veröffentlichung hat nur im abschließenden Job Schreibrechte. Tags und vorhandene
  Assets werden niemals ersetzt. Nach einem unterbrochenen Upload den ursprünglichen
  fehlgeschlagenen Publish-Job erneut ausführen, damit die gleichen Image-Bytes benutzt
  werden. Abweichende vorhandene Assets führen zum Abbruch.
  Ein bereits vollständiges, zum selben Quellstand passendes Release wird vor dem
  Neubau erkannt; der Wiederholungslauf endet erfolgreich mit dem vorhandenen Download.

Tatsächliche Läufe und Downloadnachweise stehen im [Prüfplan](TEST_PLAN.md#39-github-client-image).
Der [Bugfix-Prüfstand](TEST_PLAN.md#40-image-erststart-bugfix) hält zusätzlich die
bestandenen Container-Erststart-/Neustarttests und den noch offenen echten Kartentest fest.
Der zweite Pi und dessen Neustart/Bild/Ton/CEC bleiben bis zur Nutzerbeobachtung offen.

## Historische Grundsystem-Versuche

Am 19.12.2026 wurde im Branch `feature/raspi-image` erstmals ein ARM64-Grundsystem-Testimage lokal gebaut und auf Dateiebene geprüft. Das Grundsystem-Image enthält **keine JellyBox-App**, keinen Player und keine automatische Abschaltung. Einrichtung, Startfolge, Diagnose, SSH nach Neustart und DNS/HTTPS sind belegt. Remote-Buildmarker: Full-HD-Testimage 0.0.9 mit passendem Quellfingerabdruck. Konsolenbild bei verbleibendem vertikalem Beschnitt vom Nutzer akzeptiert. Spätere H1-Diagnose nach Multimedia-Paketinstallation liest aktiven Modus 1920×1080/60 Hz und bestätigt H.264-Kurzbildtests; vollständige Hardware-/Audio-/Grafikabnahmen bleiben offen. M0 wurde separat per SSH/SCP als Terminalprogramm gebaut und geprüft; dafür kein neues Image erstellt. Das Image ist kein veröffentlichtes Release und keine M5-Abnahme.

Das aktuelle Konsolenbild ist inzwischen vom Nutzer akzeptiert: links/rechts vollständig, oben/unten weiter beschnitten. Weitere Korrektur dafür nicht angefordert. Der öffentliche Host-Fingerprint ist im letzten Nutzerfoto gelesen; Netzwerkvergleich, Dienststatus/Port und Anmeldung noch offen. Diese Teilergebnisse sind von einer vollständigen späteren UI-/Image-Abnahme zu unterscheiden.

Der Nutzer hat eine 32-GB-MicroSD sowie LAN, HDMI-Bildschirm und USB-Tastatur bestätigt. Im Diagnosefoto ist das vorhandene Gerät als Raspberry Pi 4 Model B Rev. 1.5 mit 1,8 GiB OS-sichtbarem RAM und ARM64 identifiziert. Nutzbarer RAM, nominelle 2-GB-Referenz und späterer App-Verbrauch bleiben getrennte Angaben.

## Basis und Build

Die [feste Basisdefinition](../image/base-image.json) verwendet Raspberry Pi OS Lite 64 Bit vom 18.12.2026 (Trixie). URL, Downloadgröße, komprimierte und entpackte SHA256 sind festgelegt; keine gleitende „latest“-Quelle. Metadaten stammen aus dem [offiziellen Image-Verzeichnis](https://downloads.raspberrypi.com/os_list_imagingutility_v4.json), die Downloadprüfsumme aus der dort verlinkten Image-Prüfsummendatei.

Das [Buildwerkzeug](../tools/build_test_image.py) prüft beide Basisprüfsummen, entpackt in eine temporäre Datei unter `.build/` und prüft die MBR-/FAT-Grenzen sowie die erwarteten Cloud-init-Bootdateien. Über mtools ergänzt es ausschließlich auf der FAT-Bootpartition:

- `jellybox-build.json`: zentrale Projektversion, Git-Basis, Dirty-Kennzeichnung, Fingerabdruck des Quellstands und Basisdefinition; ausdrücklich `bootstrap-only`/ohne App/ohne Hardwareabnahme.
- `jellybox-diagnose.sh`: rein lesendes Diagnosewerkzeug für Modell, Architektur, RAM, Speicher, OS, SSH-Dienst und Buildmarker.
- `cmdline.txt`: vorhandene Root-, Konsolen- und Ersteinrichtungsparameter bleiben erhalten. Die zwei HDMI-Modusvorgaben werden auf Full HD gesetzt; vorhandene Vorgaben für diese Anschlüsse ersetzt, andere Ausgänge nicht verändert.

Alle drei Dateien werden aus dem Image zurückgelesen und verglichen. Das Root-Dateisystem bleibt unverändert. Kein physischer Datenträger wird geöffnet, kein Benutzer/Passwort/Schlüssel eingebaut und kein globales passwortloses sudo eingerichtet. Das Werkzeug lehnt vorhandene Ausgabeordner, ungültige Prüfsummen, falsche Bootlayouts, Ausgaben außerhalb von `.build/`/`.cache/` sowie Änderungen am Quellstand während des Builds ab. Fehlende, leere, mehrzeilige oder beschädigte `cmdline.txt` führt zum Abbruch. Bei Fehlern entsteht kein fertiger Ausgabeordner.

Danach entstehen ein komprimiertes `.img.xz`, `build-info.json`, `source-manifest.json`, `source.tar.gz` und `SHA256SUMS`. Das Quellarchiv enthält die zum Quellmanifest gehörenden vorhandenen Dateien einschließlich nicht committierter und neuer, nicht ignorierter Dateien. Git-Verwaltungsdaten, ignorierte lokale Einstellungen und Buildverzeichnisse gehören nicht zum Archiv. Quellarchiv und Bild stehen gemeinsam im Prüfsummennachweis; der abschließende Vergleich des Quellstands bleibt bestehen. Ältere Builds vor Einführung dieser Regel enthalten noch kein Quellarchiv. `.build/`, `.cache/` und `.local/` sind von Git ausgeschlossen.

Build auf Linux/WSL ab Python 3.11 mit Git, mtools und xz, im Projektstamm:

```bash
python3 -m unittest discover -s tests -v
python3 tools/build_test_image.py --output .build/bootstrap-neuer-versuch
cd .build/bootstrap-neuer-versuch
sha256sum --check SHA256SUMS
```

Benötigte Distributionspakete: `python3`, `git`, `mtools`, `xz-utils`. Am Windows-Arbeitsplatz wurde die vorhandene Ubuntu-WSL-Umgebung verwendet; mtools wurde nur in `.cache/mtools/root/` entpackt, nicht systemweit installiert. Dies ist ein Image-Dateibuild ohne ARM-App-Ausführung. Anwendungsbuilds und Funktionstests bleiben auf dem Pi.

## Lokale Aufbewahrung und Wiederherstellung

Vereinbart ist die Aufbewahrung der **vier zuletzt erfolgreich erzeugten Testimages**. Das Buildwerkzeug bereinigt nach einem erfolgreichen Neubau automatisch die erkannten älteren Image-Dateien in direkten Unterordnern von `.build/`. Sortierung nach Änderungszeit von `build-info.json`, bei Gleichstand nach Dateipfad; das gerade erzeugte Image bleibt immer erhalten. Bei einem fehlgeschlagenen Build wird keine Bereinigung aufgerufen. Ausgabeordner unter `.cache/` oder tiefer verschachtelte Buildordner werden nicht automatisch bereinigt.

Gelöscht wird ausschließlich die in den gültigen Buildnachweisen genannte `.img.xz`-Datei. Projekt-/Artefaktkennung, Dateiname, Größe, Metadatenprüfsummen und vor dem Löschen auch die Image-Prüfsumme werden geprüft. Bei neuen Builds muss auch das zugehörige Quellarchiv vorhanden und prüfsummengültig sein. Dateien außerhalb des Projekt-Buildordners, Verknüpfungen, unbekannte oder beschädigte Bestände bleiben unangetastet und werden gegebenenfalls als übersprungen gemeldet. Die Grenze gilt für verwaltete Testimages; unbekannte Dateien werden nicht zur Einhaltung der Grenze gelöscht.

`build-info.json`, `source-manifest.json`, `source.tar.gz` und `SHA256SUMS` bleiben erhalten. Auch sonstige Dateien im Ausgabeordner werden nicht gelöscht. Ein vorhandenes Imager-Manifest verweist nach Löschen des Images auf eine fehlende Datei und ist erst nach erneutem Build und Neuerzeugung verwendbar. Die unveränderte Prüfsummenliste dokumentiert weiterhin das ursprüngliche Artefakt; eine vollständige Prüfung dieser Liste meldet das absichtlich entfernte Image als fehlend.

Das separate [Aufräumwerkzeug](../tools/prune_test_images.py) zeigt standardmäßig nur eine schreibfreie Vorschau. Auf Linux/WSL im Projektstamm:

```bash
python3 tools/prune_test_images.py
python3 tools/prune_test_images.py --apply
```

Nur `--apply` löscht die angezeigten alten Images. Der normale Build ruft diese Anwendung bereits selbstständig nach erfolgreichem Abschluss auf. Die Ausgabe nennt erhaltene, vorgesehene, gelöschte und übersprungene Dateien sowie die Größe der Löschkandidaten. Es werden weder ganze Verzeichnisbäume noch die offizielle Basis in `.cache/images/` gelöscht. Temporäre Arbeitsdateien eines regulär beendeten Builds entfernt weiterhin das vorhandene TemporaryDirectory-Verfahren; Reste eines hart abgebrochenen Prozesses benötigen eine gesonderte Prüfung.

**Wiederherstellung:** Ein Image lässt sich aus dem exakten Quellstand, der festgelegten offiziellen Basis und den benötigten Buildwerkzeugen erneut bauen. Künftige Quellarchive sichern dafür auch nicht committierte Buildquellen. Archiv und Manifest vor Verwendung gegen ihre Prüfsummennachweise prüfen; in einer getrennten Arbeitskopie aus der genannten Git-Basis wiederherstellen und die Dateiliste einschließlich damals gelöschter Dateien mit dem Quellmanifest abgleichen. Das Archiv enthält keine `.git`-Historie. Der Basisdownload bleibt lokal erhalten und ist zusätzlich über URL und Prüfsummen identifiziert; spätere Verfügbarkeit im Netz ist nicht garantiert.

Die bisherige Build-Pipeline ist **nicht als bytegenau reproduzierbar nachgewiesen**. Ein erneuter Build kann andere Zeitstempel, Quellkennungen und Image-Prüfsummen erhalten. Die alten Images 0.0.5 und 0.0.9 haben noch kein Quellarchiv: Ihre Fingerabdrücke enthalten keine Quelltexte; Git-Basis plus Fingerabdruck allein stellen damalige nicht committierte Änderungen nicht wieder her. Deshalb keine garantierte exakte Wiederherstellung dieser alten Stände behaupten.

Bestandsprüfung am 20.12.2026: zwei erkannte Images (0.0.5 und 0.0.9), keine Löschkandidaten, beide unverändert erhalten. Regel und temporäre Löschtests sind in [Prüfplan Abschnitt 16](TEST_PLAN.md#16-lokale-image-aufbewahrung-und-quellarchive) protokolliert. Die GitHub-Artefaktaufbewahrung von sieben Tagen ist davon unabhängig.

## Full HD für die Bootkonsole

Nach dem ersten TV-Test hat der Nutzer die Auflösungsbegrenzung für künftige Images beauftragt. Seit dem Buildstand 0.0.9 setzt das Werkzeug diese beiden Parameter auf der einzigen Zeile in `cmdline.txt`:

```text
video=HDMI-A-1:1920x1080M@60 video=HDMI-A-2:1920x1080M@60
```

Am Pi 4 entspricht dies **HDMI0 und HDMI1** am Pi, unabhängig von der Eingangsnummer des Fernsehers. Beide Anschlüsse erhalten die Vorgabe, weil der aktuell benutzte Anschluss nicht bekannt ist. Es wird kein nicht angeschlossener Bildschirm zwangsweise aktiviert. Syntax und Zuordnung folgen der [offiziellen KMS-Anleitung](https://www.raspberrypi.com/documentation/computers/configuration.html#configure-screen-resolution).

Das ist eine Full-HD-Vorgabe mit 60 Hz für die Bootkonsole und Ersteinrichtung, keine Sperre sämtlicher späterer Grafikmodi. Konsolenschrift und Dialoginhalt werden nicht geändert. Ob der konkrete Bildschirm den Modus verwendet und der Dialog ausreichend lesbar ist, muss am Gerät geprüft werden. Der Nutzer probiert zunächst einen anderen Monitor mit dem vorhandenen Stand; daraus folgt keine Abnahme des neuen Images.

Die Vorgaben stehen zusätzlich als `console_video` im eingebetteten Buildmarker und in `build-info.json`. Werkzeugtests prüfen den Erhalt der Root-/Ersteinrichtungsparameter, genau eine Zeile, wiederholte Anwendung ohne Dopplung, Ersatz alter HDMI-Vorgaben, Erhalt anderer Ausgänge, fehlerhafte Eingaben und das Zurücklesen aus einem echten temporären FAT-Image.

Rückweg bei einer später installierten Fassung: Vor einer Änderung die aktuelle `/boot/firmware/cmdline.txt` sichern. Zum Zurückkehren zur automatischen Auflösungswahl nur die beiden genannten `video=`-Parameter entfernen, alle anderen Parameter und die einzeilige Struktur erhalten und kontrolliert neu starten. Falls keine lesbare Anmeldung möglich ist, den Zugang zur Bootpartition nach geordnetem Herunterfahren gesondert klären. Keine laufende Karte abziehen. Ein lokaler Build verändert keine bereits geschriebene Karte.

## Vorliegende lokale Artefakte

### Full-HD-Kandidat

Lokal gebaut und geprüft am 20.12.2026: `.build/bootstrap-0.0.9/jellybox-0.0.9-2ede1d01a5ce-arm64-bootstrap.img.xz`, 731.278.224 Byte komprimiert, 3.120.562.176 Byte entpackt. `SHA256SUMS`, `build-info.json`, `source-manifest.json` und das lokale `jellybox-local.rpi-imager-manifest` liegen im selben Ordner. Das Manifest wurde gegen die tatsächliche Image-Datei erstellt; es beschreibt keine Karte.

Git-Basis `7912594`, nicht committierter Quellstand mit Fingerabdruck `2ede1d01a5ce951c6fcdfc2c7f023f5c582019b43fdef197a0af763a7b3cd0ff`. Die anschließende Ergebnisdokumentation gehört nicht zum eingefrorenen Quellmanifest; eingebettete Dateien und Buildwerkzeug sind unverändert. Alle Artefaktprüfsummen sowie die vollständige Dekomprimierung gegen Rohgröße/SHA256 erfolgreich geprüft; Ergebnisse in [Prüfplan Abschnitt 15](TEST_PLAN.md#15-full-hd-vorgabe-im-image-build). Inzwischen zeigt die Nutzerdiagnose diesen Buildmarker auf dem gestarteten Pi; [aktueller Gerätebefund](TEST_PLAN.md#19-geraetediagnose-tv-randbeschnitt-und-host-fingerprint). Zeitpunkt/Verfahren der zwischenzeitlichen Nutzerübertragung nicht durch Codex beobachtet. Gemessene aktive Auflösung, Bild ohne Randbeschnitt und vollständige Geräteabnahme weiterhin offen.

### Erstes Image, auf der MicroSD verwendet

Ausgabeordner: `.build/bootstrap-0.0.5/`, bewusst nicht in Git. Image-Datei: `jellybox-0.0.5-c4940cddaef6-arm64-bootstrap.img.xz`, 731.286.632 Byte (rund 697 MiB), entpackt 3.120.562.176 Byte. Die 32-GB-Karte bietet dafür ausreichend Platz; tatsächlicher Schreibtest und Dateisystemerweiterung sind offen.

Buildbasis: Git `805c9a8`, nicht committierter Quellstand mit Fingerabdruck `c4940cddaef645e3ddf03ad077c78302bd7c5d055c6cf524230c16b1e308b69d`. Die anschließend ergänzte Ergebnisdokumentation und LF-Regeln in .gitattributes gehören nicht zum eingefrorenen Quellmanifest dieses bereits gebauten Artefakts; die eingebetteten Dateien sind unverändert. Vollständige Prüfsummen und die konkrete Dateiliste stehen im Ausgabeordner. Die Versionsdatei ist die redaktionelle Quelle; das Image trägt seinen eigenen eingefrorenen Buildnachweis.

## Vorbereitung in Raspberry Pi Imager

Die aktuelle Basis verwendet `cloudinit-rpi`. Raspberry Pi Imager **2.x** benötigt bei einem lokalen Image ein Manifest mit diesem Format, damit die Einrichtung angeboten wird. Nur „Use custom“ mit der `.img.xz`-Datei kann die Einrichtung ausblenden; siehe [offizielle Imager-Anleitung](https://www.raspberrypi.com/documentation/computers/imager.html) und [lokale Manifeste](https://github.com/raspberrypi/rpi-imager/blob/main/doc/local_json/README.md).

Das Windows-Hilfswerkzeug [New-ImagerManifest.ps1](../tools/New-ImagerManifest.ps1) prüft Imagegröße und SHA256 gegen `build-info.json` und erzeugt `jellybox-local.rpi-imager-manifest` mit dem absoluten lokalen Datei-URI. Nach Verschieben oder Herunterladen der Artefakte das Manifest am neuen Speicherort neu erzeugen:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools/New-ImagerManifest.ps1 -ImageDirectory .build/bootstrap-0.0.5
```

Die Ausführungsrichtlinie gilt hier nur für den Hilfsprozess; keine dauerhafte Änderung der Windows-Einstellung. Das Hilfswerkzeug erstellt lediglich eine Manifestdatei und beschreibt keine Karte. Das Manifest enthält einen lokalen Pfad und gehört ebenfalls nicht in Git oder in ein generisches Release.

Die rein lesende Bestandsaufnahme der angeschlossenen Karte hatte eine LibreELEC-Installation ergeben. Der Nutzer hat das Überschreiben des konkret identifizierten Ziels mit Image 0.0.5 ausdrücklich freigegeben. Die Automatisierung wurde auf Nutzerwunsch beendet; der Nutzer hat den Schreibvorgang selbst übernommen. Nach der Aufnahme bei 9 % zeigt ein weiterer Nutzer-Screenshot „Schreibvorgang beendet!“ und automatischen Auswurf. Weitere Nutzerbelege zeigen Einrichtung/Startfolge und inzwischen Buildmarker 0.0.9; siehe [aktuelles Prüfprotokoll](TEST_PLAN.md#19-geraetediagnose-tv-randbeschnitt-und-host-fingerprint). Vollständiger Imager-Verifikationslauf weiterhin nicht separat belegt. Konkrete Laufwerkskennungen werden nicht als Vorgabe auf andere Vorgänge übertragen. Der folgende Ablauf dient als allgemeine Anleitung und startet keinen neuen Schreibvorgang:

1. Manifest in Imager 2.x öffnen; alternativ unter App Options das lokale Manifest als Content Repository wählen. Das JellyBox-Grundsystem-Testimage auswählen.
2. Bestätigte 32-GB-MicroSD als Ziel wählen. Laufwerksidentität und Größe kontrollieren; das Schreiben löscht vorhandene Daten.
3. Gewünschten Hostnamen, Benutzer, lokales Kennwort, Sprache/Tastatur und Europe/Berlin festlegen. Diese gerätespezifischen Angaben werden vor dem ersten Zugriff bestätigt und lokal außerhalb von Git gespeichert. Keine Passwörter im Chat oder Repository ablegen.
4. SSH aktivieren, vorzugsweise mit dem eigenen öffentlichen Schlüssel. Kein neuer privater Schlüssel wird ins Image kopiert. Für LAN keine WLAN-Zugangsdaten erforderlich. Falls nur ein gesperrtes lokales Benutzerkennwort gewählt wird, gesondert klären, wie spätere sudo-Schritte lokal bestätigt werden können; kein allgemeines passwortloses Root-Recht voraussetzen.
5. Erst nach konkreter Zielfreigabe schreiben und Imagers Verifikation vollständig abschließen. Sicher auswerfen und Karte in den ausgeschalteten Pi einsetzen.

Nach dem später freigegebenen Schreiben und Boot am lokalen Monitor den SSH-Host-Fingerprint bestätigen, bevor Codex sich verbindet. Der Diagnoseaufruf auf dem Pi lautet:

```bash
bash /boot/firmware/jellybox-diagnose.sh
```

Auswertung und Nutzerbeobachtungen werden mit DEV01/DEV02/DEV10 und REL02 protokolliert. Dienststatus allein bestätigt weder Bild/Ton noch CEC. Projekt-/Installationspfade und Dienstrechte erst für die anschließende Anwendungsentwicklung festlegen.

## Früherer Grundsystem-Workflow

Der [Branch-Testworkflow](../.github/workflows/test-image.yml) unterstützt Pushes auf `feature/raspi-image` und `dev`, Pull Requests nach main und manuelle Läufe; nur Leserechte, Tests, Image-Dateibuild, Artefakt mit sieben Tagen Aufbewahrung. Der zusätzliche Branchfilter begleitete den [Wechsel auf dev](DEVELOPMENT.md#vereinbarter-wechsel-auf-dev). Reine Markdown-Dokumentationsänderungen werden anhand des gesamten Push-Vergleichs erkannt und überspringen den Image-Build. Unbekannte Dateipfade bleiben relevant. Ein manueller Lauf ist ein ausdrücklicher Buildversuch. Tatsächliche Grundsystem-GitHub-Läufe sind inzwischen belegt; neue Nachweise im [Image-Prüfstand](TEST_PLAN.md#39-github-client-image).

Der Grundsystem-Workflow bleibt vom neuen vollständigen Client-Image getrennt. Er
hat keinen Release-Schritt. Historische Nachweise im
[Prüfplan](TEST_PLAN.md#11-erster-grundsystem-image-build) ersetzen keinen Client-Image-Test.

## Neues Dev-Testimage mit festem Nutzer

Nach der Nutzerbestätigung aller sechs Oberflächenkorrekturen wird das neue
Testimage mit [festem Image-Nutzer](IMAGE_USER.md) erstellt. Der manuelle Workflow
unterstützt jetzt `dev` zusätzlich zu `main`: Auf `dev` ausschließlich ARM64-Tests,
Client und vollständiges Image als zeitlich begrenzte Actions-Artefakte, ohne
Release oder Tag. Auf `main` bleibt der bisherige veröffentlichende Ablauf
erhalten. Der ausgewählte Commit muss zum aktuellen Remote-Branch passen.

Der neue Erststart bindet das bereits vorhandene Konto jellybox/UID 1000 ein.
Die tatsächliche Cloud-init-Nutzerbehandlung wird ohne Zusatzkonto sowie mit
optionaler Imager-Wartungsanmeldung geprüft. Je zwei Systemd-Boots verwenden den
echten Launcher und einen simulierten Player. Keine Pi-Hardwareabnahme daraus
ableiten. Die früheren Nachweise mit simuliertem Imager-Nutzer bleiben historisch.

Öffentliche Builds enthalten kein gemeinsames Passwort. Für den lokalen Auftrag
wird anschließend eine neue Imagekopie mit der ausgeschlossenen Testvorgabe
erzeugt, inklusive eigener Prüfsummen und lokalem Testmarker. Der Releaseprüfer
verweigert deren Veröffentlichung. Die lokale Aufbewahrung schützt auch dieses
fertige Image; vier erfolgreiche Images bleiben erhalten. Quelle und öffentlicher
Buildnachweis bleiben nachvollziehbar. Tatsächlicher Lauf und frische
SD-Kartenprüfung: [Prüfplan](TEST_PLAN.md#51-fester-image-nutzer-und-neues-testimage).
