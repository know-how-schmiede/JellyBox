# Screenshots zur Anleitung für das Schreiben der MicroSD

Aktuelle Projektversion: [version.md](../../version.md). Zugehörige [Anfängeranleitung](../SD_KARTE_SCHREIBEN.md).

Hier liegen fünf vom Nutzer für diese Anleitung bereitgestellte Originalaufnahmen aus Raspberry Pi Imager 2.0.3. Alle wurden visuell geprüft und unverändert unter ihren ursprünglichen Dateinamen eingebunden. Vorhandene grüne Hinweispfeile bleiben erhalten. Keine nachgezeichneten oder aus einer anderen Anwendung aufgenommenen Bilder als diese Screenshots ausgeben.

| Bildplatz | Inhalt / Originaldatei | Status |
| --- | --- | --- |
| 01 | Modellwahl · [20-12-2026_00-04-15.png](20-12-2026_00-04-15.png) | In Schritt 3 eingebunden, Raspberry Pi 4 ausgewählt |
| 02 | Image-Auswahl · [20-12-2026_00-04-52.png](20-12-2026_00-04-52.png) | In Schritt 4 eingebunden, grüner Pfeil auf „Eigenes Image“ |
| 02a | Dateiauswahl · [20-12-2026_00-05-54.png](20-12-2026_00-05-54.png) | In Schritt 4 eingebunden, grüner Pfeil auf komprimierte Image-Datei |
| 03 | Speicherkarte auswählen · `03-speicherkarte.png` | Erwartet |
| 04 | Einrichtung · `04-anpassung.png` | Erwartet, nur ohne Zugangsdaten |
| 05 | Zusammenfassung und Löschbestätigung · `05-schreibfreigabe.png` | Erwartet |
| 06 | „Schreibe… 9 %“ · [19-12-2026_23-58-56.png](19-12-2026_23-58-56.png) | In Schritt 8 eingebunden, laufendes Schreiben |
| 07 | Laufende Verifikation · `07-verifikation.png` | Erwartet |
| 08 | Fertigmeldung · [20-12-2026_00-03-46.png](20-12-2026_00-03-46.png) | In Schritt 9 eingebunden, Schreibabschluss und automatischer Auswurf sichtbar; Verifikationsdurchlauf nicht separat belegt |

Die nicht verlinkten Dateinamen sind vorgesehene Ablageplätze, keine Verweise auf bereits existierende Bilder. Sobald eine weitere Originaldatei verfügbar ist, am zugehörigen Bildplatz einen relativen Markdown-Bildverweis mit beschreibendem Alternativtext ergänzen, den Status aktualisieren und die Verweise prüfen. Es müssen nicht alle Aufnahmen vorhanden sein, um einzelne passende Bilder einzubinden.

Bildunterschriften nennen Phase und beobachteten Stand. Eine Fortschrittsaufnahme nicht als Abschluss-/Verifikationsnachweis verwenden. Imager-Version angeben, soweit erkennbar. Kennwörter, private Schlüssel und andere Zugangsdaten vor der Ablage entfernen; solche Originale nicht in Git übernehmen. Persönliche Pfade oder Gerätenamen nur verwenden, soweit sie für den Schritt nötig und zur Veröffentlichung geeignet sind.

Seit Projektversion 0.0.7 nimmt der Branch-Filter neben Markdown auch PNG-, JPG-/JPEG- und WebP-Bilder unter docs/screenshots von Image-Builds aus. Diese eng begrenzte Ausnahme ist lokal geprüft; Bilder an anderen Orten sowie ausführbare Dateien in diesem Ordner bleiben relevant. Der spätere Main-Release-Ablauf muss dieselbe Einteilung verwenden. Kein allgemeiner PNG-Ausschluss für Laufzeitressourcen.

## Foto des ersten TV-Starts

[IMG_1433.HEIC](IMG_1433.HEIC) ist eine weitere unveränderte Nutzeraufnahme: erster Start am vorgesehenen Samsung-TV, blaue Konsolenfläche und zu kleiner Dialog „Please enter new username“. Am 20.12.2026 nach lokaler Formatumwandlung visuell geprüft; Vorschauen liegen ausschließlich im ignorierten Ordner `.local/`. Das Original bleibt erhalten. HEIC wird nicht von jedem Markdown-Betrachter dargestellt und ist deshalb als Datei verlinkt. Der bestehende Buildfilter nimmt HEIC derzeit nicht als Dokumentationsbild aus.

Die Aufnahme belegt den Boot bis zur Benutzereinrichtung, keine abgeschlossene Einrichtung, lesbare TV-Darstellung, gemessene Auflösung oder SSH-Verbindung. Einordnung in der [Anfängeranleitung](../SD_KARTE_SCHREIBEN.md#erster-start-am-samsung-tv-textdialog-zu-klein), Ergebnis im [Prüfplan](../TEST_PLAN.md#14-erster-start-am-samsung-tv).

## Weitere lokale Nutzerbelege

Am 20.12.2026 drei neue Originalaufnahmen unverändert visuell geprüft; reine Formatvorschauen ausschließlich unter `.local/` erzeugt. Die Bilder enthalten Gerätekennungen; diese sind nur in der lokalen Gerätekonfiguration erfasst und werden hier nicht ausgeschrieben. Originale wurden durch Codex nicht zu Git hinzugefügt.

| Originaldatei | Beobachteter Inhalt |
| --- | --- |
| `IMG_1434.HEIC` | Erfolgreiche lokale Anmeldung, Shell, ARM64-Kernelanzeige und Hinweis auf deaktiviertes WLAN |
| `IMG_1435.HEIC` | Schnittstellenstatus: Ethernet ohne Kabel-Link/LAN-Adresse, WLAN deaktiviert; nur Loopback-Adressen sichtbar |
| `IMG_1436.HEIC` | Lokale Anmeldung und Befehle; fehlgeschlagene Namensauflösung, weiterhin nutzbare Shell |

Benutzeranlage, Herunterfahren und erneutes Hochfahren sind vom Nutzer ausdrücklich bestätigt. Die Fotos belegen die nutzbare Anmeldung und den Netzwerkzustand, zeigen aber keinen vollständigen Shutdown-Verlauf, keinen SSH-Zugang und keinen Image-Buildmarker. Zeilenanfänge sind teilweise abgeschnitten; keine pauschale Auflösungs-/Bildbeschnittabnahme ableiten. Ergebnis und nächste Schritte in [Prüfplan Abschnitt 17](../TEST_PLAN.md#17-lokale-anmeldung-und-naechster-schritt-netzwerk).

## LAN-Adresse und Route

`IMG_1438.HEIC` am 20.12.2026 unverändert geprüft, Formatvorschau nur in `.local/`. Die Aufnahme zeigt `ip -br address` und `ip route`: Ethernet UP mit LAN-Adresse und Standardroute aus DHCP, WLAN weiterhin DOWN. Konkrete Netzwerkwerte ausschließlich lokal erfasst. Der alte Kabel-Link-Blocker ist behoben; daraus folgen noch kein DNS-/Internetnachweis und keine SSH-Verbindung. Originalfoto nicht durch Codex zu Git hinzugefügt. Ergebnis in [Prüfplan Abschnitt 18](../TEST_PLAN.md#18-lan-adresse-und-standardroute-nachgewiesen).

## Diagnose und abgeschnittene TV-Ränder

Vier weitere Originalaufnahmen am 20.12.2026 unverändert geprüft; Format-/Drehvorschauen ausschließlich unter `.local/`. Originale nicht durch Codex zu Git hinzugefügt, konkrete Kontodaten ausschließlich lokal erfasst.

| Originaldatei | Beobachteter Inhalt |
| --- | --- |
| `IMG_1440.HEIC` | Nach anfänglichem Tippfehler Diagnose erfolgreich: Pi 4 Model B Rev. 1.5, ARM64, 1,8 GiB RAM total, Speicher/OS und Buildmarker; Zeilenanfänge abgeschnitten |
| `IMG_1441.HEIC` | Buildmarker 0.0.9, Full-HD-Vorgaben für beide HDMI-Anschlüsse und zum lokalen Artefakt passender Quellfingerabdruck |
| `IMG_1442.HEIC` | Unvollständige ssh-keygen-Aufrufe, anschließend Benutzerschlüsselerzeugung im Home-Verzeichnis; kein bestätigter Server-Host-Fingerprint |
| `IMG_1443.HEIC` | Öffentliche Hostschlüsseldatei als Befehl eingegeben; Shell meldet Permission denied. Keine fehlgeschlagene SSH-Anmeldung aus diesem Befund ableiten |

SSH-Dienststatus wegen Randbeschnitt nicht vollständig lesbar. Bildschirmanpassung am TV und korrektes Lesen des Host-Fingerprints sind vorbereitet, noch nicht abgenommen; siehe [Prüfplan Abschnitt 19](../TEST_PLAN.md#19-geraetediagnose-tv-randbeschnitt-und-host-fingerprint).

## Vollständiger Host-Fingerprint und akzeptiertes Konsolenbild

`IMG_1445.HEIC` und `IMG_1446.HEIC` unverändert visuell geprüft; reine Format-/Drehvorschauen in `.local/`. Frühere Fehlversuche und erneute Benutzerschlüsselerzeugung sind sichtbar. Die **letzte Befehlszeile in IMG_1446** zeigt den erfolgreichen lesenden Aufruf der öffentlichen Server-Hostschlüsseldatei und ihren vollständigen ED25519-Fingerprint. Der konkrete Vergleichswert bleibt ausschließlich lokal; er wurde noch nicht mit einem Netzwerk-Schlüssel verglichen. Originale nicht durch Codex zu Git hinzugefügt.

Nutzer bestätigt vollständige Anzeige links/rechts und akzeptiert verbleibenden Beschnitt oben/unten. Damit ist das aktuelle Konsolenbild für die Einrichtung akzeptiert. SSH-Dienststatus/Port und Zugang bleiben offen; [Prüfplan Abschnitt 20](../TEST_PLAN.md#20-konsolenbild-akzeptiert-und-host-fingerprint-gelesen).
