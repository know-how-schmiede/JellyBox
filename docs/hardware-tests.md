# Hardwaretests · JellyBox

Aktuelle Projektversion: [version.md](../version.md). Kriterien aus der [Projektübersicht](PROJECT_STATUS.md#hardwaretests), dem [Designguide](../DESIGNGUIDE.md) und dem [Prüfplan](TEST_PLAN.md) gelten gemeinsam. Reine SSH-/Textdemo-Prüfungen ersetzen keine Beobachtung am Gerät.

## Nachgewiesene Ausgangsbasis

Entwicklungs-Pi: Raspberry Pi 4 Model B Rev. 1.5, ARM64, 1,8 GiB OS-sichtbarer RAM. Grundsystem-Buildmarker 0.0.9, Raspberry Pi OS Lite 64 Bit mit Debian 13 (trixie), Kernel 6.18.65+rpt-rpi-v8. Nichtinteraktiver Schlüsselzugang und Rückkehr nach Nutzerneustart sind belegt. Konkrete Netzwerk- und Gerätekennungen verbleiben lokal.

Nutzer akzeptiert das aktuelle Konsolenbild: links/rechts vollständig, oben/unten weiter beschnitten. Daraus keine Abnahme der späteren TV-Grafik ableiten. In den folgenden H1-Kurztests sind H.264-Hardwaredecodierung und KMS-Ausgabe 1920×1080 am Monitor belegt; hörbarer Ton und CEC noch offen. Nominelle 2-GB-Referenz und OS-RAM-Messwert bleiben getrennt.

## Offene Versuche

| ID | Versuch und erforderlicher Nachweis | Ergebnis |
| --- | --- | --- |
| H1 | Lokales H.264, 8 Bit, 4:2:0 mit AAC-Stereo: zunächst 720p, dann 1080p30 für 30 Minuten. Aktive Decoderpipeline, synchroner HDMI-Ton, Bildverluste und Ressourcen erfassen | Bildteil einschließlich 30-Minuten-Lauf und Endbeobachtung abgenommen; hörbarer HDMI-Ton inzwischen bestätigt, detaillierte A/V-Prüfung offen |
| H2 | Pfeile, OK und Zurück über CEC je zehnmal; gehaltene Taste. Codes und Wiederholungen protokollieren | Offen |
| H3 | Menü/Video zehnmal wechseln und Playerleiste prüfen; sichtbare Rückkehr, Fokus und Speicherverlauf belegen | Minimaler Pfad mit dauerhafter Ausgabe und Playerleiste geprüft; Nutzer bestätigt Übergänge ohne Konsole und Bedienung. Neue Gesamt-App im Langzeitlauf/TV-Layout weiter prüfen |
| H4 | Passenden und umzuwandelnden Titel über das spätere Jellyfin-System starten; Servermodus, Startzeit und Pufferpausen belegen | Offen |
| H5 | Pause, Sprung, Stopp, Neustart und Wiederaufnahme; gespeicherte Positionen vergleichen | Offen |
| H6 | Netz-/Server-/Sitzungsfehler und leere Suche; bedienbare Rückkehr ohne Werksreset | Offen |
| H7 | H.264 1080p60 und HEVC 1080p über LAN/WLAN getrennt; Decoder, Bildverluste, Ton und Modus je Profil erfassen | Offen |

## Kleinster naechster Versuch fuer H1

Decoder und DRM-/HDMI-Ausgang wurden aufgenommen; kurze H.264-Tests folgten. Folgende Diagnosepakete sind inzwischen auf dem Entwicklungs-Pi installiert:

- `gstreamer1.0-tools`
- `gstreamer1.0-plugins-base`
- `gstreamer1.0-plugins-good`
- `gstreamer1.0-plugins-bad`
- `gstreamer1.0-alsa`
- `gstreamer1.0-libav` für den [AAC-Audiodecoder](https://gstreamer.freedesktop.org/documentation/libav/avdec_aac.html)
- `libdrm-tests` für `modetest`

Vor Bildausgabe Anschluss, DRM-/Video-/Audiorechte und Nutzerbereitschaft am Monitor klären. Mit `gst-inspect-1.0` verfügbare V4L2-Decoder, H.264-Parser, AAC-Decoder und `kmssink` prüfen; `modetest -M vc4 -c` liest die Anschlüsse. [kmssink](https://gstreamer.freedesktop.org/documentation/kms/index.html) gibt direkt auf eine DRM-Ebene aus. [V4L2-Codecs](https://gstreamer.freedesktop.org/documentation/v4l2codecs/index.html) werden anhand der tatsächlichen Gerätefähigkeit registriert; einen Plugin-Namen oder Hardwaredecoder nicht allein aus einer Paketinstallation ableiten.

Die erste Pipeline erst mit den tatsächlich gefundenen Elementen und dem bestätigten Anschluss festlegen. Vollständige aktive Pipeline samt Decodername protokollieren und Bild sowie synchronen HDMI-Ton vom Nutzer bestätigen lassen. Ein automatischer Software-Fallback ist kein Hardwaredecodierungsnachweis. Erst danach 1080p30 und den 30-Minuten-Lauf durchführen. Keine Grafikbibliothek oder Playerintegration während M0 hinzufügen.

## Protokoll je Versuch

Datum/Zeitzone, Projektversion, Quellmanifest/Commit, tatsächlich gestartete Binärdatei, Grundsystemmarker, Pi-Modell/RAM, OS/Kernel, Paketversionen, Monitor/TV/Anschluss, Auflösung, Testdatei/Profil und Pipeline erfassen. Dazu Startzeit, CPU, RSS/verfügbarer RAM, Bildverluste, hörbarer Ton, Nutzerbeobachtung und Rückkehr zur Konsole aufnehmen. Fehlende Beobachtungen als offen führen; Geräteadressen und Zugangsdaten nicht eintragen.

## Zwischenstand des ersten H1-Versuchs

20.12.2026, Softwarestand 0.1.0: Nutzer bestätigt M0-Textbedienung sowie einen bildbereiten Monitor ohne Lautsprecher. H1 beginnt deshalb mit Bild; hörbarer HDMI-Ton bleibt für einen späteren Versuch an geeignetem Gerät offen.

HDMI-A-1 ist verbunden und enabled. Video-/Render-/Audiogruppen sowie Decoder- und Audiogeräte sind lesend erfasst. Daraus noch keine aktive Auflösung, Decoderpipeline oder erfolgreiche Bildausgabe ableiten. Aus der vom Nutzer benannten privaten HEVC-Datei wurde separat ein 15-Sekunden-H.264/AAC-Clip in 1280×720 bei 30 fps und 8 Bit 4:2:0 erzeugt, am Pi abgelegt und per Hash verglichen. Original unverändert; Dateipfade und Quellmetadaten bleiben außerhalb von Git.

Dieser Vorbereitungsstand wurde mit den folgenden Kurztests fortgesetzt. Die ursprüngliche Paketplanung und Clip-Vorbereitung bleiben im [Prüfplan](TEST_PLAN.md#24-m0-nutzerbestaetigung-und-h1-bildvorbereitung) dokumentiert.

## H1-Kurztests mit Hardwaredecoder

20.12.2026, 16:36/16:39 CET, Softwarestand 0.1.0, bestehendes Grundsystem 0.0.9 plus nachinstallierten Diagnosepaketen. GStreamer 1.26.2. Je 15 Sekunden H.264, 8 Bit 4:2:0 mit 30 fps: 720p High L3.1 und 1080p High L4.1. Keine Änderung des Rust-Programms.

Pipeline explizit: MP4-Demuxer → H.264-Parser → `v4l2h264dec` am BCM2835-Decodergerät → `fpsdisplaysink` mit `kmssink` am erfassten HDMI-A-1. Kein automatischer Softwaredecoder-Fallback. Die Sink-Caps melden DMA-BUF/DMA_DRM mit YU12. AAC-Daten laufen in `fakesink`; es wird kein Audioausgang geöffnet.

| Messung | 720p30 | 1080p30 |
| --- | ---: | ---: |
| Pipeline-Ende | EOS, Exit 0 | EOS, Exit 0 |
| Wiedergabedauer laut Pipeline | 15,0007 s | 15,0006 s |
| Letzte gemeldete Durchschnittsbildrate | 30,01 fps | 30,00 fps |
| Verworfene Bilder in laufenden Meldungen | 0 | 0 |
| Maximal gemeldeter Renderzähler | 426 | 428 |
| Höchster abgetasteter Prozess-RSS | 14.908 KiB | 15.404 KiB |
| CPU im gesamten Prozesslauf | 0,670 s | 0,735 s |
| CPU-Mittel relativ zu einem Kern | 4,37 % | 4,80 % |
| Nutzerbeobachtung | Flüssig und korrekt, danach Konsole | Flüssig und korrekt, danach Konsole |

Renderzähler sind periodische Zwischenmeldungen und keine abschließende Gesamtzählung aller 450 Eingabebilder. Die Ressourcendaten gelten für den externen Kurztest, nicht für eine spätere grafische JellyBox-App. KMS meldet 1920×1080 Anzeigefläche; modetest liest den aktiven CRTC-Modus mit 60 Hz. SSH bleibt nach beiden Tests erreichbar.

## H1-Langzeitlauf am Monitor

Nutzer hat den Monitor ausdrücklich für 30 Minuten freigegeben; Ton wird später getestet. Ein temporärer Clip wiederholt den geprüften Full-HD-Videostream ohne neue Codierung: FFprobe bestätigt 1800 Sekunden und 54.000 Bilder in 1920×1080 bei 30 fps, ohne Audiospur. Übertragung per Hash geprüft. Lauf mit derselben Hardwaredecoder-/KMS-Kette vom 20.12.2026, 16:45:08 bis 17:15:08 CET.

| Abschlussmessung | Ergebnis |
| --- | --- |
| Pipeline-Ausführungszeit | 1800,0007 s; EOS, Exit 0, kein Timeout |
| Letzter FPS-Durchschnitt | 30,00 fps |
| Maximal gemeldeter Dropzähler | 0 |
| Renderzähler | Letzte periodische Meldung 53.971; Abschlussgraph PLAYING→PAUSED meldet frames-rendered=54.000, passend zur Eingabebildzahl |
| Maximal abgetasteter Prozess-RSS | 18.768 KiB, ca. 18,3 MiB |
| RSS nach 60 Sekunden / am Ende | 18.448 / 18.768 KiB; Differenz 320 KiB, keine Nullwachstumsbehauptung |
| CPU im Prozesslauf | 59,467 s, durchschnittlich 3,30 % eines Kerns |
| Höchste gemeldete Temperatur | 54,043 °C |
| get_throttled vor / nach Lauf | jeweils 0x0 |
| Protokoll | 4 Startwarnungen in den ersten 0,2 s, 0 ERROR-Zeilen; reguläres Ende |

Die Startwarnungen betreffen KMS-FD/driver-name sowie V4L2-Abfragen für Compose-Rechteck und Streamparameter. Sie sind im Originalprotokoll erhalten; keine weiteren WARN-/ERROR-Zeilen im vollständigen Lauf. Am 20.12.2026 um 18:24 CET bestätigt der Nutzer auch korrekte Bildwiedergabe und Rückkehr zur Konsole nach dem Langzeitlauf. RSS und CPU gelten für den eigenständigen GStreamer-Prozess; GPU-/Kernelpuffer und die spätere grafische App sind damit nicht vollständig vermessen.

Messprotokolle wurden vor der Bereinigung lokal gesichert. Nur die beiden generierten langen Videodateien auf Windows und Pi nach Hashprüfung entfernt, jeweils ca. 1,08 GB. Originaldatei, beide Kurzclips und Messlogs bleiben erhalten. Pi-Rootdateisystem danach ca. 23 GB frei, SSH aktiv. Der H1-Bildteil ist abgenommen. Vollständige H1-Abnahme bleibt wegen hörbarem Ton/A-V-Synchronität offen; Ton ist ausdrücklich auf später verschoben.

## M1-Menue und lokaler Player

20.12.2026, 19:36–19:41 CET, geprüfter Kandidat `0.1.1`, Basis `0a15e8c` plus Arbeitsbaum; Codekennung `4bb93acab743`. Minimales Slint-Menü mit Software-Renderer direkt über Linux KMS, lokaler GStreamer-Hardwareplayer mit derselben H.264-Referenz und verworfener Audiospur. Der Menüprozess endet vor dem Video vollständig; nach `NULL` und Freigabe des Players wird er mit erhaltener Auswahl neu gestartet. [Bedienung und Build](M1.md), [vollständiger Prüfnachweis](TEST_PLAN.md#26-m1-grafikkandidat-mit-lokalem-hardwareplayer).

Zehn automatische Wechsel bestehen mit je 49 Bildern und 0 gemeldeten Drops, einer tatsächlichen Pause/Fortsetzen und Stopp. Elf Menüstarts einschließlich letzter Rückkehr; Auswahl jeweils Tiefblau. Nutzer bestätigt lesbares korrektes Menü, Video, sichtbare Rückkehr und Konsole. Danach bestätigt er die USB-Bedienung einschließlich Pause/Fortsetzen, Escape, Filmende, Fokus und Beenden. Logs zeigen zwei reguläre Filmenden mit je 450 Bildern und einen manuellen Stopp nach 69 Bildern, jeweils 0 Drops.

Wegen zunächst steigendem Controller-RSS folgte ein eigener 30-facher Automatiklauf: ebenfalls vollständig bestanden. Nach Warmup liegt der Controller bei etwa 20,5 MiB; in den letzten zehn Rückkehrphasen 20.980–21.108 KiB, abschließend 21.032 KiB. Der gemeinsame Spitzen-RSS von Controller und Menü erreicht in den beiden Automatikläufen etwa 73,6 MiB; gemeinsame Seiten werden dabei mehrfach gezählt. Höchste Temperatur 55,504 °C, Throttling vor/nach jeweils 0x0. Kein fortlaufender Speicheranstieg im beobachteten Folgelauf; dies ersetzt keinen Langzeittest der späteren vollständigen Anwendung.

Je Pipeline treten dieselben vier bekannten KMS-/V4L2-Startwarnungen auf wie im H1-Test, keine ERROR-Zeilen. Nach den Läufen bleibt kein eigener Prozess übrig; SSH funktioniert weiter. Ein absichtlich fehlendes Eingabegerät beendet den Kandidaten sauber; das erhaltene M0-Artefakt bleibt unverändert startbar. Kein Dienst oder Autostart aktiviert.

Damit ist der minimale Menü-/Playerpfad als Slint-/GStreamer-Kandidat am 1080p-Monitor bestätigt. H3 insgesamt bleibt wegen der noch fehlenden Playerleiste offen. HDMI-Ton/A-V, CEC am Samsung-TV, vollständiges Layout bei beiden Zielauflösungen und Dienst-/Updateabnahme sind weitere Nachweise.

## Dauerhafte Ausgabe und Autostart

Prüfstand `0.1.2`, 20.12.2026, Basis `6c7c62a` plus Arbeitsbaum. Endgültige Codekennung `0a28f16e6e71`; vollständige Quell-/Binärzuordnung und alle Versuche in [Prüfplan Abschnitt 27](TEST_PLAN.md#27-dauerhafte-ausgabe-playerleiste-und-autostart). Das frühere Konsolenbild beim Prozesswechsel wurde durch einen dauerhaften DRM-Master mit getrennten Video-/Bedienebenen ersetzt. [Bedienung und Wartung](M1.md).

Zehn automatische Übergänge in der ersten eingefrorenen Fassung: neunmal Pause/Fortsetzen, Leiste schließen/zeigen, realer Rücksprung und fokussierter Stopp; zuletzt reguläres Ende mit allen 450 Bildern und zeitgesteuertem Ausblenden. Auswahl erhalten, ein Grafikprozess, 49,120 s Gesamtzeit, 0 Sink-Drops und keine Decoder-QoS-Dropmeldungen. Peak-Prozess-RSS ca. 74,5 MiB, 54,043 °C, Throttling vor/nach 0x0. Drei bekannte V4L2-Startwarnungen je Pipeline, kein ERROR. Ein früher Versuch mit langsamerer Pufferkopie und Decoder-Drops wurde korrigiert und bleibt separat protokolliert.

Der erste Benutzer-Dienststart scheiterte an der Auswahl von USB- und HDMI-CEC-Eingabegeräten; die automatische Rücknahme funktioniert. Nach Begrenzung auf USB und erneutem nativen Prüflauf startet der endgültige Dienst erfolgreich. Fehlende USB-Tastatur verhindert das Zeichnen des Menüs nicht; physischer Hotplug ist noch kein abgenommener Test.

Die echte Dienstprüfung belegt geordneten Stopp während Wiedergabe, gesicherte Position und Wiederherstellung nach einem absichtlich fehlerhaften Kandidatenstart. Der Nutzer startet den Pi neu; anschließend läuft die bestätigte Version automatisch nach ca. zwölf Sekunden, ohne Anmeldung oder Startbefehl. Versionslink, tatsächliche Binärdatei, neue Bootkennung, Linger=yes, enabled/active und NRestarts=0 geprüft. Der Nutzer bestätigt danach auch Darstellung, Bedienung und Übergänge ohne sichtbare Konsole.

Nach dem Neustart belegen die zusätzlichen manuellen Dateiwiedergaben im Journal volle Bildzahlen und die erhaltene Auswahl. Der Dienst bleibt im Kioskmodus gestartet. Neuer App-Langzeitlauf, vollständiges TV-Layout bei beiden Zielauflösungen, hörbarer HDMI-Ton/A-V und CEC sind weiterhin offen; diese Monitorabnahme beendet M1 insgesamt nicht.

## Drei Dateien für den TV-Test

Prüfstand `0.1.4`, 20.12.2026. Zwei zusätzlich benannte private HEVC-Originale sind als vollständige H.264-Full-HD-Testkopien mit AAC-Stereo ergänzt. Die bisherigen drei Demotitel mit derselben Datei werden in der TV-Konfiguration durch drei tatsächlich getrennte Testtitel ersetzt. Der alte Ein-Datei-Aufruf bleibt kompatibel. [Bedienung](M1.md#videos-für-den-tv-test), [Prüfplan](TEST_PLAN.md#29-drei-auswählbare-tv-testvideos).

Ein nativer Hardwarelauf spielt die Referenz sowie die neue Hochkantdatei (25,47 s) und Querformatdatei (33,03 s) vollständig ab. 450, 764 und 991 Bilder gerendert, jeweils 0 Sink-Drops, keine Decoder-Drop-/ERROR-Meldung; Pause/Fortsetzen, Leisten-Ausblenden und Rückkehr zur richtigen Auswahl bestehen. Der Nutzer bestätigt drei verschiedene korrekte Inhalte am Monitor. Die übertragenen Medien sind per Hash geprüft, Originaldateien vor/nach unverändert und ihre Metadaten aus den Testkopien entfernt.

Die Version ist mit allen drei Dateiargumenten im bestehenden Autostartdienst aktiviert, Grafikbereitschaft und richtige Binärdatei geprüft; frühere Version und Referenz bleiben erhalten. Die AAC-Spuren liegen für den späteren Tonversuch vor, der aktuelle Player verwirft den Audiozweig weiterhin. Native HEVC-/4K-Fähigkeit, hörbarer HDMI-Ton/A-V und CEC werden damit nicht abgenommen.

## HDMI-Stereoton am Samsung-TV

20.12.2026: Nutzer bestätigt mit installiertem Stand `0.1.4` korrektes Video, Start/Pause und Escape am TV; bei allen drei Dateien kein Ton. Ursache im Player: AAC wurde für die bisherigen Bildtests ausdrücklich in `fakesink` verworfen. Samsung-ELD am angeschlossenen Ausgang meldet Stereo-LPCM mit 32/44,1/48 kHz; AAC-Decoder, Konverter, Resampler und ALSA-Ausgang sind bereits installiert. Keine Paketinstallation oder Lautstärkeänderung erforderlich.

Der Kandidat `0.1.5` ergänzt AAC-Decodierung und PCM-Stereo mit 48 kHz/16 Bit auf dem eindeutig erkannten HDMI-Empfänger. Gemeinsame Pipeline für Bild/Ton und automatische Erkennung über stabile Kartenkennung; ohne geeigneten Empfänger bleibt ein ausdrücklich angezeigter Bildtest möglich. Native Prüfungen, Geräte-/Dienstnachweis und tatsächliche Hörbeobachtung werden im [Prüfplan](TEST_PLAN.md#30-hdmi-stereoton-am-samsung-tv) erfasst. CEC ist davon getrennt.

Native Format-/Clippy-Prüfungen, 32 Kern-/38 GUI-Rusttests und 24 Python-Tests bestanden. Vollständiger Drei-Datei-Lauf mit je einer Pause/Fortsetzen: 450/764/991 Bilder ohne Sink-Drops, jeweils decodierte PCM-Daten am laufenden HDMI-Gerät, 80,674 s/Exit 0. Zusätzlicher Sprung-/Stopp-/EOS-Lauf bestanden. Nicht erfolgreiche ALSA-Parameterproben erzeugen Startwarnungen, die eigentliche PCM-Ausgabe läuft. Version `0.1.5` danach mit allen drei Dateien im Autostartdienst aktiviert und aktive Binärdatei geprüft; `0.1.4` bleibt erhalten. Tatsächlicher hörbarer Ton und A/V-Synchronität sind bis zur Nutzerantwort offen.

Nachtrag: Nutzer bestätigt hörbaren HDMI-Ton mit `0.1.5`; detaillierte A/V-Synchronität weiterhin offen. Nächster Schritt ist H2/CEC03: [CEC-Fernbedienungseingabe](TEST_PLAN.md#31-cec-fernbedienungseingabe), getrennt von späteren TV-Powerfunktionen.

## CEC-Eingabe für den nächsten TV-Test vorbereitet

`0.1.6`, 20.12.2026: 34 Kern-/41 GUI-Rusttests, 24 Python-Tests, Format, Clippy und Releasebuild bestanden. Selbstständige CEC-Anmeldung durch die App nach gelöschter eigener Testanmeldung und exklusives passendes RC-Eingabegerät nachgewiesen. Drei vollständige Monitor-Videoläufe mit Pause/Rückkehr, 450/764/991 Bilder ohne Sink-Drops bestanden; Fallback ohne Audio am namenlosen Monitor. Nutzer hat den Rückwechsel zum Monitor ausdrücklich bestätigt. Fehlende CEC-Antworten sind daher keine Samsung-Abnahme oder Widerlegung seiner CEC-Fähigkeit.

Version `0.1.6` mit allen drei Dateien im bestehenden Autostart aktiviert; tatsächliche Binärdatei, Grafik- und CEC-Eingabebereitschaft geprüft, Vorgängerversion `0.1.5` erhalten. H2/CEC03 erfordern weiterhin den angeschlossenen TV mit aktivem Anynet+ und tatsächliche Fernbedienungstasten. Keine Wake-/Standby-/Quellensteuerung implementiert; keine vollständige CEC-/P2-Abnahme.

## WLAN vor dem späteren TV-Standort

Prüfstand `0.1.7`: Nutzer priorisiert WLAN und Jellyfin vor CEC und bestätigt den normalen Monitor als aktuellen Arbeitsplatz. WLAN zunächst soft-blockiert/Land unset, nach lokaler Eingabe des Nutzers Land DE und NetworkManager-Profil mit Autoconnect. Kein WLAN-Schlüssel im Projekt oder Protokoll; Passwort ausschließlich an NetworkManager übergeben. Erster Scan erfolgte zu früh; begrenzte Scanwartezeit im Helfer ergänzt, erneute Einrichtung erfolgreich.

Erste SSH-WLAN-Prüfung mit bekanntem Pi-Hostschlüssel und Interface-gebundener Serverabfrage bei angeschlossenem LAN erfolgreich. Nach erstem LAN-Abzug war Windows-SSH/ARP vorübergehend nicht erreichbar; LAN zur Diagnose wieder angeschlossen. Zweiter begrenzter Hintergrundlauf mit neun Messpunkten bei eth0 DOWN belegt Gateway, Windows-PC und Jellyfin jeweils erfolgreich über wlan0. Funkverbindung laut NetworkManager durchgehend aktiv. Damit Serverzugriff ohne LAN nachgewiesen; Ursache des ersten SSH-Timeouts und erneuter SSH-Nachweis ohne LAN separat offen. Aktuelle Entwicklung weiter am Monitor mit LAN, kein Neustart oder TV-CEC-Nachweis.

Standard-Discovery und öffentliche API identifizieren Jellyfin 10.11.8 mit aktiviertem Quick Connect; Adresse vom Nutzer bestätigt. Weitere native API-/GUI- und echte Sitzungsnachweise stehen in [M2-Prüfung](TEST_PLAN.md#32-wlan-und-jellyfin-serverzugang).

## Jellyfin-Verbindungsseite am Monitor

`0.1.7`: 48 GUI-Rusttests, 34 M0-Tests und 26 Werkzeugtests sowie Format/Clippy und Releasebuild bestanden. Abgegrenzte Loopback-Tests decken Quick Connect, Server-/Benutzerbindung, Weiterleitungsablehnung, private Sitzung, Codeablauf, 401, Discovery und Adresswechsel ab. Echte öffentliche Serverabfrage und Discovery erfolgreich; noch keine Account-Freigabe daraus ableiten.

Der eingefrorene Kandidat spielt alle drei lokalen Dateien mit 450/764/991 Bildern ohne Sink-Drops bis zum Ende, jeweils mit Pause/Fortsetzen und Rückkehr. 80,565 s/Exit 0, Peak-RSS 81.516 KiB, maximal 59,887 °C und Throttling 0x0; keine zusätzlichen App-Fehler. Anschließend Jellyfin-Modus mit drei lokalen Rückfalldateien im Autostart aktiviert und aktive Binärdatei/Version geprüft. 0.1.6 bleibt erhalten. Nutzerbestätigung von Anmeldeseite, Quick Connect und gespeicherter Sitzung nach Dienstneustart ist noch offen; CEC bleibt ausdrücklich verschoben.

Nachtrag: Nutzer bestätigt erfolgreiche Quick-Connect-Anmeldung und die Anzeige seines Benutzers samt Bibliotheken. App lädt vier echte Bibliotheken, private Sitzungsdatei und Serverbindung geprüft, keine Geheimnisse ausgegeben. Kontrollierter Dienstneustart stellt dieselbe Sitzung mit identischem Token/Benutzer/Server/Gerät ohne neuen Anmeldecode wieder her und lädt erneut vier Bibliotheken. Keine OS-Neustart- oder Streamingabnahme; vollständige Fehler-/Einrichtungsbedienung und CEC bleiben offen.

## Echte Jellyfin-Medien am Entwicklungsmonitor

`0.1.8`, Nacht 20./21.12.2026: Nach bestätigter Anmeldung werden Bibliotheksinhalte und HTTP-Streaming mit dem vorhandenen Hardwaredecoder ergänzt. Das Geräteprofil begrenzt direkte Wiedergabe auf MP4/H.264 bis 1080p30 und AAC-Stereo; HEVC und andere Formate werden vom Server umgewandelt. Bibliotheksnavigation, Decoderprüfung und sichtbare Nutzerabnahme werden getrennt erfasst. [M3-Bedienung und Grenzen](M3.md), [Prüfprotokoll](TEST_PLAN.md#33-echte-jellyfin-medien).

H4 am tatsächlichen TV-Standort einschließlich Server-Dashboard, H5 mit Box-Neustart und H7 je Profil/Netzwerk bleiben offen. Die Monitorprüfung bestätigt weder hörbaren Ton noch A/V-Synchronität, CEC oder nativen HEVC-/1080p60-Betrieb.

Native M3-Prüfung bestanden: 54 reguläre GUI-/34 M0-Rusttests, 26 Werkzeugtests, Format/Clippy und Releasebuild. Direkte MP4- und umgewandelte HEVC/HTTP-TS-Wiedergabe mit v4l2h264dec, Pause/Fortsetzen und jeweils neuer Stream bei 30 s liefern zusammen je 240 Bilder ohne Sink-Drops; TS registriert ein Pufferereignis. Drei volle lokale Kontrollvideos ebenfalls fehlerfrei. Version `0.1.8` im bisherigen Benutzerdienst aktiviert; richtige Binärdatei, erhaltene `0.1.7`, vier Bibliotheken und dieselbe private Sitzung nach Dienstneustart geprüft. Tatsächlicher Nutzertest läuft, DirectPlay und laufende Position serverseitig beobachtet; keine Sichtabnahme daraus abgeleitet.
