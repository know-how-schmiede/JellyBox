# Erstes Raspberry-Pi-Testimage

Aktuelle Projektversion: [version.md](../version.md) · Arbeitsweise: [AGENTS.md](../AGENTS.md) · Planung: [ROADMAP.md](../ROADMAP.md)

Für die Bedienung ohne Buildkenntnisse gibt es die [Anfängeranleitung zum Schreiben der MicroSD](SD_KARTE_SCHREIBEN.md). Dieses Dokument beschreibt die technischen Hintergründe und den vorhandenen Image-Stand.

## Stand und Umfang

Am 19.12.2026 wurde im Branch `feature/raspi-image` erstmals ein ARM64-Grundsystem-Testimage lokal gebaut und auf Dateiebene geprüft. Es enthält **noch keine JellyBox-App**, keine InfoBox, keinen Player und keine automatische Abschaltung. Boot, tatsächliches Modell/RAM, Bildausgabe, Netzwerk und SSH sind erst am Pi nachzuweisen. Das Image ist kein veröffentlichtes Release und keine M0-/M5-Abnahme.

Der Nutzer hat einen als Pi 4 bezeichneten Pi mit Angabe „2018“, eine 32-GB-MicroSD sowie LAN, HDMI-Monitor und USB-Tastatur bestätigt. Modell/Revision und RAM werden nach dem Boot ausgelesen; die bisherige 2-GB-Referenz ist keine Messung dieses Geräts. Ein Gerät mit mehr RAM belegt nicht automatisch das geplante 2-GB-Ressourcenbudget.

## Basis und Build

Die [feste Basisdefinition](../image/base-image.json) verwendet Raspberry Pi OS Lite 64 Bit vom 18.12.2026 (Trixie). URL, Downloadgröße, komprimierte und entpackte SHA256 sind festgelegt; keine gleitende „latest“-Quelle. Metadaten stammen aus dem [offiziellen Image-Verzeichnis](https://downloads.raspberrypi.com/os_list_imagingutility_v4.json), die Downloadprüfsumme aus der dort verlinkten Image-Prüfsummendatei.

Das [Buildwerkzeug](../tools/build_test_image.py) prüft beide Basisprüfsummen, entpackt in eine temporäre Datei unter `.build/` und prüft die MBR-/FAT-Grenzen sowie die erwarteten Cloud-init-Bootdateien. Über mtools ergänzt es ausschließlich auf der FAT-Bootpartition:

- `jellybox-build.json`: zentrale Projektversion, Git-Basis, Dirty-Kennzeichnung, Fingerabdruck des Quellstands und Basisdefinition; ausdrücklich `bootstrap-only`/ohne App/ohne Hardwareabnahme.
- `jellybox-diagnose.sh`: rein lesendes Diagnosewerkzeug für Modell, Architektur, RAM, Speicher, OS, SSH-Dienst und Buildmarker.

Beide Dateien werden aus dem Image zurückgelesen und verglichen. Das Root-Dateisystem bleibt unverändert. Kein physischer Datenträger wird geöffnet, kein Benutzer/Passwort/Schlüssel eingebaut und kein globales passwortloses sudo eingerichtet. Das Werkzeug lehnt vorhandene Ausgabeordner, ungültige Prüfsummen, falsche Bootlayouts, Ausgaben außerhalb von `.build/`/`.cache/` sowie Änderungen am Quellstand während des Builds ab. Bei Fehlern entsteht kein fertiger Ausgabeordner.

Danach entstehen ein komprimiertes `.img.xz`, `build-info.json`, `source-manifest.json` und `SHA256SUMS`. Der Quellfingerabdruck berücksichtigt auch nicht committierte und neue, nicht ignorierte Dateien. Er ersetzt keine spätere Veröffentlichung des geprüften Quellstands. `.build/`, `.cache/` und `.local/` sind von Git ausgeschlossen.

Build auf Linux/WSL ab Python 3.11 mit Git, mtools und xz, im Projektstamm:

```bash
python3 -m unittest discover -s tests -v
python3 tools/build_test_image.py --output .build/bootstrap-neuer-versuch
cd .build/bootstrap-neuer-versuch
sha256sum --check SHA256SUMS
```

Benötigte Distributionspakete: `python3`, `git`, `mtools`, `xz-utils`. Am Windows-Arbeitsplatz wurde die vorhandene Ubuntu-WSL-Umgebung verwendet; mtools wurde nur in `.cache/mtools/root/` entpackt, nicht systemweit installiert. Dies ist ein Image-Dateibuild ohne ARM-App-Ausführung. Anwendungsbuilds und Funktionstests bleiben auf dem Pi.

## Vorliegendes lokales Artefakt

Ausgabeordner: `.build/bootstrap-0.0.5/`, bewusst nicht in Git. Image-Datei: `jellybox-0.0.5-c4940cddaef6-arm64-bootstrap.img.xz`, 731.286.632 Byte (rund 697 MiB), entpackt 3.120.562.176 Byte. Die 32-GB-Karte bietet dafür ausreichend Platz; tatsächlicher Schreibtest und Dateisystemerweiterung sind offen.

Buildbasis: Git `805c9a8`, nicht committierter Quellstand mit Fingerabdruck `c4940cddaef645e3ddf03ad077c78302bd7c5d055c6cf524230c16b1e308b69d`. Die anschließend ergänzte Ergebnisdokumentation und LF-Regeln in .gitattributes gehören nicht zum eingefrorenen Quellmanifest dieses bereits gebauten Artefakts; die eingebetteten Dateien sind unverändert. Vollständige Prüfsummen und die konkrete Dateiliste stehen im Ausgabeordner. Die Versionsdatei ist die redaktionelle Quelle; das Image trägt seinen eigenen eingefrorenen Buildnachweis.

## Vorbereitung in Raspberry Pi Imager

Die aktuelle Basis verwendet `cloudinit-rpi`. Raspberry Pi Imager **2.x** benötigt bei einem lokalen Image ein Manifest mit diesem Format, damit die Einrichtung angeboten wird. Nur „Use custom“ mit der `.img.xz`-Datei kann die Einrichtung ausblenden; siehe [offizielle Imager-Anleitung](https://www.raspberrypi.com/documentation/computers/imager.html) und [lokale Manifeste](https://github.com/raspberrypi/rpi-imager/blob/main/doc/local_json/README.md).

Das Windows-Hilfswerkzeug [New-ImagerManifest.ps1](../tools/New-ImagerManifest.ps1) prüft Imagegröße und SHA256 gegen `build-info.json` und erzeugt `jellybox-local.rpi-imager-manifest` mit dem absoluten lokalen Datei-URI. Nach Verschieben oder Herunterladen der Artefakte das Manifest am neuen Speicherort neu erzeugen:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools/New-ImagerManifest.ps1 -ImageDirectory .build/bootstrap-0.0.5
```

Die Ausführungsrichtlinie gilt hier nur für den Hilfsprozess; keine dauerhafte Änderung der Windows-Einstellung. Das Hilfswerkzeug erstellt lediglich eine Manifestdatei und beschreibt keine Karte. Das Manifest enthält einen lokalen Pfad und gehört ebenfalls nicht in Git oder in ein generisches Release.

Die rein lesende Bestandsaufnahme der angeschlossenen Karte hatte eine LibreELEC-Installation ergeben. Der Nutzer hat das Überschreiben des konkret identifizierten Ziels mit Image 0.0.5 ausdrücklich freigegeben. Die Automatisierung wurde auf Nutzerwunsch beendet; der Nutzer hat den Schreibvorgang selbst übernommen. Nach der Aufnahme bei 9 % zeigt ein weiterer Nutzer-Screenshot nun „Schreibvorgang beendet!“ und automatischen Auswurf. Eine vollständig durchlaufene Verifikation oder ein Pi-Boot sind damit nicht separat nachgewiesen. Konkrete Laufwerkskennungen werden nicht als Vorgabe auf andere Vorgänge übertragen. Der folgende Ablauf dient als allgemeine Anleitung und startet keinen neuen Schreibvorgang:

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

## GitHub und offene Schritte

Der [Branch-Testworkflow](../.github/workflows/test-image.yml) ist lokal vorbereitet: Branch-Push, Pull Request nach main und manueller Lauf; nur Leserechte, Tests, Image-Dateibuild, Artefakt mit sieben Tagen Aufbewahrung. Reine Markdown-Dokumentationsänderungen werden anhand des gesamten Push-Vergleichs erkannt und überspringen den Image-Build. Unbekannte Dateipfade bleiben relevant. Ein manueller Lauf ist ein ausdrücklicher Buildversuch. Der Workflow ist noch nicht gepusht oder auf GitHub ausgeführt.

Der automatische **Main-Release-Workflow bleibt noch umzusetzen**. Der vorliegende Workflow hat keinen Release-Schritt und reagiert nicht auf Main-Pushes. Merge nach main erst nach tatsächlichem Testbetrieb und fertig geprüftem Release-Ablauf. Der [Prüfplan](TEST_PLAN.md#11-erster-grundsystem-image-build) trennt lokale Werkzeugprüfung, fertiges Artefakt, GitHub-Ausführung und Geräteabnahme.
