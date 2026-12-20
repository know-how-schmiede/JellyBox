# Hardwaretests · JellyBox

Aktuelle Projektversion: [version.md](../version.md). Kriterien aus [README](../README.md#hardwaretests), [Designguide](../DESIGNGUIDE.md) und [Prüfplan](TEST_PLAN.md) gelten gemeinsam. Reine SSH-/Textdemo-Prüfungen ersetzen keine Beobachtung am Gerät.

## Nachgewiesene Ausgangsbasis

Entwicklungs-Pi: Raspberry Pi 4 Model B Rev. 1.5, ARM64, 1,8 GiB OS-sichtbarer RAM. Grundsystem-Buildmarker 0.0.9, Raspberry Pi OS Lite 64 Bit mit Debian 13 (trixie), Kernel 6.18.65+rpt-rpi-v8. Nichtinteraktiver Schlüsselzugang und Rückkehr nach Nutzerneustart sind belegt. Konkrete Netzwerk- und Gerätekennungen verbleiben lokal.

Nutzer akzeptiert das aktuelle Konsolenbild: links/rechts vollständig, oben/unten weiter beschnitten. Daraus keine Abnahme der späteren TV-Grafik ableiten. Aktive HDMI-Auflösung, Ton, Decoder und CEC sind noch nicht gemessen. Die nominelle 2-GB-Referenz und der OS-RAM-Messwert bleiben getrennt.

## Offene Versuche

| ID | Versuch und erforderlicher Nachweis | Ergebnis |
| --- | --- | --- |
| H1 | Lokales H.264, 8 Bit, 4:2:0 mit AAC-Stereo: zunächst 720p, dann 1080p30 für 30 Minuten. Aktive Decoderpipeline, synchroner HDMI-Ton, Bildverluste und Ressourcen erfassen | Offen |
| H2 | Pfeile, OK und Zurück über CEC je zehnmal; gehaltene Taste. Codes und Wiederholungen protokollieren | Offen |
| H3 | Menü/Video zehnmal wechseln und Playerleiste prüfen; sichtbare Rückkehr, Fokus und Speicherverlauf belegen | Offen |
| H4 | Passenden und umzuwandelnden Titel über das spätere Jellyfin-System starten; Servermodus, Startzeit und Pufferpausen belegen | Offen |
| H5 | Pause, Sprung, Stopp, Neustart und Wiederaufnahme; gespeicherte Positionen vergleichen | Offen |
| H6 | Netz-/Server-/Sitzungsfehler und leere Suche; bedienbare Rückkehr ohne Werksreset | Offen |
| H7 | H.264 1080p60 und HEVC 1080p über LAN/WLAN getrennt; Decoder, Bildverluste, Ton und Modus je Profil erfassen | Offen |

## Kleinster naechster Versuch fuer H1

Zuerst den tatsächlich verfügbaren Decoder und DRM-/HDMI-Ausgang aufnehmen; danach eine eigene kurze 720p-H.264/AAC-Datei lokal am angeschlossenen Bildschirm abspielen. Paketverfügbarkeit wurde am Entwicklungs-Pi geprüft; noch nichts davon installiert:

- `gstreamer1.0-tools`
- `gstreamer1.0-plugins-base`
- `gstreamer1.0-plugins-good`
- `gstreamer1.0-plugins-bad`
- `gstreamer1.0-alsa`
- `libdrm-tests` für `modetest`

Vor Bildausgabe Anschluss, DRM-/Video-/Audiorechte und Nutzerbereitschaft am Monitor klären. Mit `gst-inspect-1.0` verfügbare V4L2-Decoder, H.264-Parser, AAC-Decoder und `kmssink` prüfen; `modetest -M vc4 -c` liest die Anschlüsse. [kmssink](https://gstreamer.freedesktop.org/documentation/kms/index.html) gibt direkt auf eine DRM-Ebene aus. [V4L2-Codecs](https://gstreamer.freedesktop.org/documentation/v4l2codecs/index.html) werden anhand der tatsächlichen Gerätefähigkeit registriert; einen Plugin-Namen oder Hardwaredecoder nicht allein aus einer Paketinstallation ableiten.

Die erste Pipeline erst mit den tatsächlich gefundenen Elementen und dem bestätigten Anschluss festlegen. Vollständige aktive Pipeline samt Decodername protokollieren und Bild sowie synchronen HDMI-Ton vom Nutzer bestätigen lassen. Ein automatischer Software-Fallback ist kein Hardwaredecodierungsnachweis. Erst danach 1080p30 und den 30-Minuten-Lauf durchführen. Keine Grafikbibliothek oder Playerintegration während M0 hinzufügen.

## Protokoll je Versuch

Datum/Zeitzone, Projektversion, Quellmanifest/Commit, tatsächlich gestartete Binärdatei, Grundsystemmarker, Pi-Modell/RAM, OS/Kernel, Paketversionen, Monitor/TV/Anschluss, Auflösung, Testdatei/Profil und Pipeline erfassen. Dazu Startzeit, CPU, RSS/verfügbarer RAM, Bildverluste, hörbarer Ton, Nutzerbeobachtung und Rückkehr zur Konsole aufnehmen. Fehlende Beobachtungen als offen führen; Geräteadressen und Zugangsdaten nicht eintragen.
