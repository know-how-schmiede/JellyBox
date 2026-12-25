# Technische Projektübersicht und Entwicklungsstand

Dieses Dokument richtet sich an Entwickler. Es übernimmt die ausführliche
Projektübersicht aus der bisherigen README, damit technische Entscheidungen,
Hardwaretests und ursprüngliche Planungen erhalten bleiben. Die
[README](../README.md) beschreibt den Funktionsumfang für Anwender; die
[Installationsanleitung](IMAGE_INSTALL.md) führt durch den aktuellen Image-Ablauf.

## Aktuelle Einordnung

25.12.2026: Nutzer bestätigt die Anpassungen bis 0.1.51. Der Entwicklungsstand
ist über [PR 7](https://github.com/know-how-schmiede/JellyBox/pull/7) regulär nach Main übernommen und als
[Release v0.1.52 mit vollständigem SD-Image](https://github.com/know-how-schmiede/JellyBox/releases/tag/v0.1.52) veröffentlicht.
GUI-Runde BUG11–BUG19, sieben Menü-Icons und CEC-Korrektur BUG20 sind enthalten.
Native ARM64-/Image-Prüfungen und unabhängige lokale Download-/Quellen-/Rohimageprüfung
sind bestanden; [Nachweise](TEST_PLAN.md#61-main-image-nach-gui-und-cec-bestätigung).
Bestehende Pi-App bleibt 0.1.50; neuer SD-Erststart und detaillierte Geräteabnahmen
bleiben getrennt. Die folgenden älteren Prüfstände behalten ihren damaligen Umfang.

Am 24.12.2026 bestätigt der Nutzer die erfolgreiche Installation des veröffentlichten
Images 0.1.38. Dies belegt die grundsätzliche Image-Installation. Neue detaillierte
TV-/CEC-/A/V- und Wiederanlaufabnahmen sind damit nicht zusätzlich bestätigt.
[Prüfplan](TEST_PLAN.md#57-einsteiger-dokumentation-und-installationsrückmeldung).

Die folgenden Abschnitte enthalten auch historische Entwicklungsnachweise und das
ursprüngliche Zielbild. Insbesondere „Was die erste Version können soll“,
„Ersteinrichtung und täglicher Betrieb“, Architekturvorschläge und optionale
PowerManager-/Variantenideen beschreiben nicht pauschal den ausgelieferten
Funktionsumfang. Maßgeblich sind [Roadmap](../ROADMAP.md), [Prüfplan](TEST_PLAN.md)
und die jeweiligen Fachdokumente. InfoBox bleibt außerhalb dieses Projekts.

Die nächste GUI-Runde ist als [Konzeptpaket A–D](concepts/gui-round2/README.md)
für neun einzelne Umsetzungen freigegeben; zusätzlich sind Icons für alle sieben Hauptmenüpunkte beauftragt.

## Übernommene technische Übersicht

Aktuelle Projektversion: [version.md](../version.md) · [Arbeitsanweisung für Codex](../AGENTS.md) · [Roadmap](../ROADMAP.md) · [Timeline](../Timeline.md)

**Ein kompakter Jellyfin-Client für den Fernseher auf dem Raspberry Pi 4 Model B mit 2 GB RAM**

JellyBox soll direkt nach dem Einschalten die eigene Jellyfin-Mediathek anzeigen. Auf dem Sofa genügt im Idealfall die Fernbedienung des Fernsehers, um einen Film auszuwählen, abzuspielen und später an derselben Stelle fortzusetzen. Die Box ist ausschließlich für Jellyfin vorgesehen. Ein Desktop, ein App-Menü und weitere Medienanwendungen entfallen.

**Projektstand · Grafikmenü, Autostart und erster Jellyfin-Serverzugang geprüft.** Das [lokale Testmenü](M1.md) nutzt fiktive Titel und Hardwarevideo. Dauerhafte KMS-Ausgabe hält die Konsole bei Menü-/Videowechseln unsichtbar; Nutzer bestätigt die neue Darstellung und Bedienung. Playerleiste, Pause/Fortsetzen, Stopp, Filmende und Sprünge sind implementiert und geprüft. Der Benutzerdienst startet nach nachgewiesenem Neustart ohne Anmeldung; geordneter Stopp und Rückkehr nach Fehlstart sind geprüft. Details in den [Hardwaretests](hardware-tests.md). Hörbarer HDMI-Ton ist am TV bestätigt. Detaillierte A/V-Prüfung, CEC-Abnahme, vollständige Startseite und weitere M1-Nachweise bleiben offen. [M0](M0.md) bleibt ohne Grafikfeature baubar; Grundsystem-Buildmarker weiterhin 0.0.9.

Für den TV-Test sind drei unterschiedliche Dateien als „Testvideo 1–3“ auswählbar: die bisherige Referenz sowie vollständige Hochkant-/Querformat-Testkopien mit etwa 25 und 33 Sekunden. Bildwiedergabe und Zuordnung sind geprüft, der Autostart übernimmt alle drei Dateien. Der Nutzer bestätigt Bild, Start/Pause und Escape auch am TV. Die enthaltenen AAC-Spuren werden für Stereo-PCM über HDMI decodiert; hörbarer Ton ist bestätigt, die detaillierte A/V-Prüfung bleibt offen. Details: [TV-Testvideos](M1.md#videos-für-den-tv-test) und [HDMI-Ton](M1.md#hdmi-ton).

**Aktueller Prüfstand: [Liste, Poster und Posterkarten mit Anzeigeeinstellungen und Hilfeseite](LIBRARY_VIEWS.md) sind implementiert, nativ geprüft und auf dem Pi aktiviert; der Nutzer bestätigt die Funktion einschließlich Neustart.** Der Nutzer bestätigt, dass die zuvor auffälligen Videos nach der [Formatkorrektur](TEST_PLAN.md#37-video-seitenverhältnis) richtig dargestellt erscheinen; vollständige A/V-Abnahme bleibt getrennt. Die [fünf GUI-Verbesserungen](GUI_IMPROVEMENTS.md) bleiben enthalten. Der Nutzer präzisiert: Die CEC-Fernsteuerung funktionierte erst nach Umbau und Einspielen von 0.1.20 von allein; zuvor funktionierte sie nicht. Die App übernimmt diese Anmeldung beim Start nach frischer TV-On-Antwort; Einstellungen bieten eine ausdrückliche Neuverbindung. Der geprüfte Stand ist aktiviert, WLAN-Zugriff bestätigt. [CEC-Ablauf und Grenzen](HDMI_CEC.md#8-begrenzte-quellenanmeldung-für-fernbedienungstasten). [Manuelles Ausschalten und aktuelle Netzwerkadressen in der Versionszeile](MENU_SYSTEM.md) sind implementiert, aktiviert und vom Nutzer bestätigt. Die Systemberechtigung ist vom Nutzer eingerichtet; erneuter Boot und Autostart sind für den vorherigen Stand 0.1.9 nachgewiesen. Der GUI-Gesamtstand ist nach Dienstwechsel geprüft; eine neue Neustartabnahme bleibt offen. Der Pi ist für die aktuelle CEC-Prüfung wieder am TV; Fernzugriff ausschließlich über WLAN ist nachgewiesen. Nutzer bestätigt etwa 45 Minuten WLAN-Streaming mit Ton am TV, anfangs kurze Aussetzer, später störungsfrei. Beim früheren Versuch an HDMI3 reagierte die CEC-Bedienung trotz aktivierter TV-Funktion nicht. Die aktuelle Diagnose an HDMI 1 bestätigte die fehlende Quellenanmeldung als Ursache des nun getesteten Eingabepfads; vollständige PowerManager-/CEC-Abnahmen bleiben getrennt. [WLAN und Jellyfin-Serverzugang](M2.md) sind eingerichtet, Quick Connect und vier Bibliotheken bestätigt. Nach Dienstneustart wird dieselbe private Sitzung ohne neuen Code wiederverwendet. [M3](M3.md) ergänzt echte Bibliotheksinhalte und HTTP-Wiedergabe mit dem Hardwaredecoder; native und Geräteprüfungen werden getrennt im [Prüfplan](TEST_PLAN.md#33-echte-jellyfin-medien) erfasst.

Der erneut gemeldete Fernbedienungsausfall unter 0.1.20 ist auf eine beim Start übersprungene Anmeldung eingegrenzt; der Nutzer bestätigt die Tasten nach freigegebener einmaliger Wiederherstellung. Der damalige Stand mit begrenzter CEC-Startwartephase wurde nativ geprüft und aktiviert; die anschließende Robustheitskorrektur und neue Standby-Abnahme sind unten dokumentiert. [Fehlerstand](TEST_PLAN.md#43-cec-tastenausfall-nach-tv-standby). [Schnelles Vor-/Zurückspulen und Jellyfin-Kapitel](PLAYBACK_SEEKING.md) sind implementiert, nativ geprüft und auf dem Entwicklungs-Pi aktiviert; der Nutzer bestätigt diese Funktionen unter 0.1.23 einschließlich TV-Steuerung nach Pi-Neustart. Die Pfeilbedienung und Kapitelstriche sind unter 0.1.24 grundsätzlich bestätigt. Die anschließende Überarbeitung mit Hoch = nächstes Kapitel, animierter Zielwahl bis zum Loslassen und gehaltenem Bild ist nativ geprüft und aktiviert; der Nutzer bestätigt die Navigation grundsätzlich. Detaillierte Bild-/A/V-Nachtests bleiben offen. [Neue Prüfungen](TEST_PLAN.md#47-loslassen-und-stabiles-bild-beim-sprung). Implementierung, native Prüfung und Aktivierung werden getrennt im [Prüfplan](TEST_PLAN.md#42-spulen-und-jellyfin-kapitel) geführt.

Die sechs Punkte aus [BUGFIXIG.md](../BUGFIXIG.md) sind einzeln versioniert und
nativ geprüft: mintfarbener Fokus, runde Vorschaubilder, Titelaktionen,
Titeldetails mit Poster, Vorladen einer Bilderzeile und Pi-/Systeminfos.
Die gemeinsame TV-Abnahme und der anschließende neue Image-/SD-Kartentest
folgen getrennt; [Prüfstand und Ablauf](TEST_PLAN.md#50-oberflächenkorrekturen-und-systeminfos).

Die [Startseite](HOME_SCREEN.md) ergänzt angefangene Filme, neue Filme auf
dem Server und Favoriten mit getrennt einstellbaren Titelzahlen. Native Prüfungen
und der noch offene TV-Durchgang stehen im [Prüfplan](TEST_PLAN.md#53-startseite-mit-filmrubriken).

Lange Inhalte zeigen eine [Bildlaufleiste](SCROLLBARS.md). Die
[Einstellungen](SETTINGS_MENU.md) sind in Kategorien mit eigenen Seiten
gegliedert. Die drei neuen Punkte sind einzeln versioniert und nativ geprüft;
der gemeinsame TV-Durchgang bleibt offen.

Der aktuelle Entwicklungsstand wurde regulär nach `main` übernommen und als
[neues vollständiges SD-Image veröffentlicht](https://github.com/know-how-schmiede/JellyBox/releases/tag/v0.1.38). Fester App-Nutzer,
manuelles Ausschalten im frischen Image und alle neuen GUI-Punkte sind enthalten.
ARM64-/Image-Prüfungen und unabhängige lokale Downloadprüfung sind bestanden;
[Nachweise](TEST_PLAN.md#56-main-release-mit-aktuellem-dev-stand).
Neuer Kartenstart und die offenen TV-Prüfungen bleiben eigene Abnahmen.

## Vorschau der TV-Oberfläche

Der Nutzer bestätigt die Navigation des aktuellen App-Stands grundsätzlich.
Weitere Verbesserungen folgen später. Die Main-Übernahme und das neue
[Client-Image](TEST_PLAN.md#49-main-image-nach-navigationsprobe) sind abgeschlossen.
[Image und Prüfsummen herunterladen](https://github.com/know-how-schmiede/JellyBox/releases/tag/v0.1.25).
Dieses ältere Release verwendet den bisherigen Benutzerablauf. Der feste
Image-Nutzer und der getrennte Wartungszugang sind inzwischen auf `dev` umgesetzt
und Teil des neuen Image-/Release-Auftrags. Die lokale Testpasswort-Kopie bleibt
von öffentlichen Downloads getrennt; [Image-Nutzer](IMAGE_USER.md).

[Zuverlässigkeit und Wiederherstellung](RELIABILITY.md) sind implementiert und
auf dem Entwicklungs-Pi aktiviert: Eingaben bleiben während einer CEC-Anmeldung
verfügbar; eine neue TV-Quellenwahl kann die Anmeldung wieder aufnehmen. Updates
haben eine Sperre, ein dauerhaftes Journal und eine geprüfte Rückkehr.
Native Regressionen und die reale Rückkehr nach Aktivierungsabbruch sind bestanden.
Der Nutzer bestätigt funktionierende Tasten nach mindestens 45 Sekunden TV-Standby
und erneuter HDMI1-Wahl ohne App-Neustart. Weitere Standby-Zyklen und Kabeltests
bleiben offen. [Nachweise](TEST_PLAN.md#45-fortsetzbare-updates-und-cec-wiederherstellung).

Die [Serververwaltung und Kopfzeile](SERVER_NAVIGATION.md) ergänzt:
begrenzte Verbindungswiederholung nach dem Start, manuelle Serveradresse in den
Einstellungen, Quick Connect und Entfernen der lokalen Serverzuordnung sowie
Startseite, Filme, Sammlungen, Serien, Suche, Einstellungen, Ausschalten und Uhrzeit
in der Zeile des Logos. Prüf- und Installationsstand werden getrennt im
[Prüfplan](TEST_PLAN.md#41-serververwaltung-und-kopfzeile) geführt.

Der [Erststart-Bugfix für das SD-Image](TEST_PLAN.md#40-image-erststart-bugfix)
wurde veröffentlicht. Der Nutzer bestätigt den Start auf dem zweiten Pi sowie
Serverzugriff nach manueller Adresse und manuelles Ausschalten nach lokaler Freigabe.
Der dabei gemeldete Verbindungsfehler unmittelbar nach dem Boot ist Teil der aktuellen
Bearbeitung. Die [Installationsanleitung](IMAGE_INSTALL.md) beschreibt das Image.

Der nächste Verteilungstest baut den aktuellen Main-Stand als vollständiges SD-Image
mit JellyBox und Autostart auf GitHub. [Image-Build und Release-Ablauf](IMAGE_BUILD.md),
[Installation auf einem zweiten Pi](IMAGE_INSTALL.md). Buildprüfung und tatsächlicher
erster Gerätestart werden getrennt im [Prüfplan](TEST_PLAN.md#39-github-client-image) erfasst.

![JellyBox-Startseite mit Nordlicht, der markierten Aktion Fortsetzen und den Reihen Weiterschauen und Neu hinzugefügt](../assets/jellybox-ui.png)

Der Entwurf zeigt die Auswahl mit der TV-Fernbedienung. Der weiße Rahmen markiert die Aktion, die OK auslöst. Die mintfarbenen Balken zeigen, wie weit die Filme bereits abgespielt wurden. Die Titel sind fiktive Beispiele.

Im [Designguide für Codex](../DESIGNGUIDE.md) stehen Layoutmaße, Farben, Fokusregeln und Tests für Full HD und 720p.

## JellyBox und eine mögliche zukünftige Variante

**Projektgrenze:** Hier wird ausschließlich JellyBox entwickelt. MakerLab-InfoBox ist eine mögliche zukünftige Variante außerhalb dieses Projekts; sie wird hier weder umgesetzt noch integriert. Der Vergleich beschreibt einen unverbindlichen Ausblick, keine zweite Anwendung im JellyBox-Lieferumfang.

| | JellyBox · aktuelles Projekt | MakerLab-InfoBox · mögliche zukünftige Variante |
| --- | --- | --- |
| Aufgabe | Filme und Serien interaktiv auswählen | Raumbezogene Informationen automatisch anzeigen |
| Datenquelle | Bestehender Jellyfin-Server | Eigener zentraler InfoBox-Server im lokalen Netz |
| Bedienung | TV-Fernbedienung über HDMI-CEC | Redaktion über eine zentrale Weboberfläche |
| Start | Mediathek oder Einrichtungsassistent | Zugewiesene Playlist automatisch starten |
| Installation | microSD-Karte mit JellyBox-Image | Separate microSD-Karte mit InfoBox-Image |

**Falls die InfoBox-Variante später außerhalb dieses Projekts umgesetzt wird, wäre der Wechsel durch Tauschen der microSD-Karte bei ausgeschalteter Box vorgesehen.** Rechner, Netzteil, Gehäuse, HDMI-Kabel und Bildschirm könnten gleich bleiben; jede Karte hätte ihr eigenes Betriebssystem, ihre Anwendung und ihre Einstellungen. JellyBox erhält keinen Variantenumschalter oder Parallelbetrieb.

Entwickelt wird der Jellyfin-Client. Die [MakerLab-InfoBox](#makerlab-infobox) bleibt eine mögliche spätere Nutzungsidee. Klare Modulgrenzen und neutrale Player-Ereignisse dürfen eine spätere Wiederverwendung erleichtern, soweit sie bereits für JellyBox sinnvoll sind. Keine InfoBox-spezifischen Funktionen oder vorsorglichen Erweiterungspunkte implementieren.

## Einstieg für die Entwicklung

1. Das ZIP ins Stammverzeichnis des Repositories entpacken oder das Repository klonen. Den Ordner mit `README.md`, `DESIGNGUIDE.md` und `assets/` in VS Code öffnen. Vor der Arbeit [AGENTS.md](../AGENTS.md), [version.md](../version.md) und [ROADMAP.md](../ROADMAP.md) lesen.
2. Zuerst den [Pi-Arbeitsplatz und SSH-Zugang](DEVELOPMENT.md) vorbereiten: Raspberry Pi 4 mit 2 GB RAM, Raspberry Pi OS Lite 64 Bit, eigener Monitor und USB-Tastatur. Codex steuert den Pi aus PowerShell über SSH; Quelltextbearbeitung und Git bleiben im VS-Code-Arbeitsbereich möglich.
3. Den [ersten Arbeitsauftrag](#erster-arbeitsauftrag-für-codex) ausführen. Bereits ab M0 erfolgen Anwendungsbuild, Demo und Tests direkt auf dem Pi. LXC-Tests sind verschoben; Windows dient als Steuerrechner.
4. Ab M1 die [Hardwaretests](#hardwaretests) am selben Pi durchführen. Die Ergebnisse bestimmen, welche Video- und Grafikkomponenten zum Einsatz kommen. Monitor und CEC-fähiges Testgerät getrennt bewerten.

## Entwicklungszugang, Testupdates und Versionen

Der Entwicklungs-Pi bietet einen nach Neustart funktionsfähigen SSH-Schlüsselzugang. Codex kann dort Quellstände getrennt übertragen, nativ bauen und Tests ausführen. Host, Benutzer, Port, verifizierter Hostschlüssel und bestätigte Arbeitsziele bleiben lokal außerhalb von Git. Rust/Cargo, rustfmt, Clippy und Git sind installiert; Quell-/Releaseordner beschreibbar. Paketinstallation und privilegierte Systemaktionen benötigen weiterhin die lokale sudo-Eingabe des Nutzers. M0 startet ohne Dienst; spätere Dienstupdates bleiben eigenständig nachzuweisen.

Testupdates erfolgen über SSH/SCP, ohne die SD-Karte für jede Änderung neu zu beschreiben. Neue Versionen werden getrennt vorbereitet und geprüft, vor Aktivierung wird eine laufende Wiedergabe geordnet beendet. Einstellungen bleiben erhalten; die vorherige funktionierende Version dient der Rückkehr. SSH selbst und das Grundsystem werden bei normalen Anwendungsupdates nicht ersetzt. Bild-, Ton- und Fernbedienungstests erfolgen am Arbeitsplatzgerät.

Die zentrale Projektversion steht in [version.md](../version.md) und gilt für Dokumentation und App. Das M0-Werkzeug synchronisiert daraus `Cargo.toml`, `Cargo.lock` und den zugehörigen Timeline-Eintrag; eine Paket-ID verhindert erneute Erhöhung bei Wiederholung. Die Textdemo übernimmt die geprüfte Cargo-Version für Versionsabfrage und Startprotokoll. Build-/CI-Läufe erhöhen keine Version. Version, Quellstand, Prüfergebnis und tatsächlich installierter Stand bleiben getrennt nachweisbar. Ein erstes Client-Vorabrelease wurde veröffentlicht; der beim Gerätetest festgestellte Erststartfehler wird im aktuellen Bugfix korrigiert.

Die Entwicklung läuft auf `dev`. Der vereinbarte lokale Wechsel mit regulärer Übernahme nach `main` und anschließender Weiterarbeit auf `dev` wurde ausgeführt; die Historie blieb erhalten. [Ablauf](DEVELOPMENT.md#vereinbarter-wechsel-auf-dev). Der Testworkflow unterstützt beide Entwicklungsbranch-Namen. Automatische GitHub-Releases für release-relevante Main-Pushes sind weiterhin vorgesehen und noch umzusetzen; reine Dokumentationsänderungen bleiben ohne Release, Tag und Image-Build. Merge, GitHub-Veröffentlichung und vollständige Pi-/Image-Abnahme werden getrennt geführt. Versionsquelle bleibt `version.md`; späterer Release-Tag ist `v<Projektversion>`.

Für die Übertragung auf die Speicherkarte gibt es die [Schritt-für-Schritt-Anleitung für Anfänger](SD_KARTE_SCHREIBEN.md), einschließlich Verifikation und sicherem Entfernen. Image-Build und Einrichtung sind in [IMAGE_BUILD.md](IMAGE_BUILD.md) beschrieben. Der Nutzer hat eine 32-GB-Karte, LAN, Bildschirm und Tastatur bestätigt. Inzwischen zeigt die Diagnose Pi 4 Model B Rev. 1.5 und 1,8 GiB OS-sichtbares RAM; dieser Messwert ist von der nominellen 2-GB-Referenz und späteren App-Ressourcenmessungen zu unterscheiden.

Details zu Zugang, Updateablauf, Versionsregeln und [Branches/Release-Automatik](DEVELOPMENT.md#7-branches-und-automatische-releases) stehen in der [Entwicklungsanleitung](DEVELOPMENT.md). Image-Build und Testworkflows sind auf GitHub ausgeführt; der Main-Release-Workflow ist manuell erfolgreich erprobt. Automatische Tags bei Main-Pushes bleiben offen. Ein gebautes Image ersetzt keine Abnahme am Pi.

## Was die erste Version können soll

Der erste vollständige Test beginnt mit einer frisch eingerichteten Box und endet mit einem Film, der nach einem Neustart an der gespeicherten Position weiterläuft.

- [ ] Direkt in die Anwendung starten und einen Einrichtungsassistenten anzeigen.
- [ ] Eine Netzwerkverbindung herstellen und Jellyfin-Server im lokalen Netz finden.
- [ ] Server auswählen oder eine Adresse manuell eingeben.
- [ ] Anmeldung per Quick Connect ermöglichen und die Sitzung für den nächsten Start speichern.
- [ ] Filme und Serien mit der TV-Fernbedienung durchsuchen.
- [ ] Einen Titel starten, pausieren, vor- und zurückspringen und die Wiedergabe beenden.
- [ ] Fortschritt an Jellyfin melden und unter „Weiterschauen“ wieder aufnehmen.
- [ ] Bei Netzwerkfehlern eine verständliche Meldung mit „Erneut versuchen“ und „Einstellungen“ anzeigen.

**Für den ersten Prototyp** dürfen LAN oder WLAN und eine lokale Testdatei bereits vorbereitet sein. So lassen sich Bild, Ton und Bedienung untersuchen, bevor die Serveranmeldung und die vollständige Oberfläche stehen.

## Hardware und Wiedergabe

| Bauteil | Planung |
| --- | --- |
| Rechner | Raspberry Pi 4 Model B mit **2 GB RAM** als verbindliche Referenzplattform |
| Netzwerk | Gigabit-Ethernet oder WLAN mit 2,4 und 5 GHz. Für fest installierte Boxen nach Möglichkeit LAN verwenden |
| Speicher | microSD-Karte mit 16 oder 32 GB für System und Anwendung |
| Bild und Ton | Kurzes flexibles Micro-HDMI-auf-HDMI-Kabel mit CEC-Verbindung |
| Stromversorgung | Eigenes USB-C-Netzteil für den Pi 4, 5 V / 3 A |
| Eingabe | HDMI-CEC, USB-Tastatur als Rückfallebene für die Entwicklung |
| Gehäuse | Passiv gekühltes 3D-Druck-Gehäuse mit Lüftungsöffnungen, optionaler VESA-Halterung und frei zugänglichem Kartenschacht |

**Das erste Ziel ist Full HD.** Zuerst H.264 mit 1080p30 prüfen, danach 1080p60 und H.265/HEVC in Full HD. 4K mit HEVC ist ein späteres Testziel. Die Decoder-Spezifikation allein belegt noch keine störungsfreie Wiedergabe mit WLAN, Ton, Untertiteln und Oberfläche. Als erste Referenz dient eine eigene MP4-Testdatei mit H.264, 8 Bit, 4:2:0 und AAC-Stereoton.

| Eingangsmaterial | Geplantes Verhalten |
| --- | --- |
| Kompatible Bild-, Ton- und Containerformate | Unverändert abspielen (Direct Play) |
| Unterstütztes Video in ungeeignetem Container | Server verpackt die Streams bei Bedarf neu (Remux) |
| Unterstütztes Video mit ungeeigneter Tonspur | Wenn möglich nur den Ton umwandeln |
| H.265/HEVC in Full HD | Hardwaredecodierung separat nachweisen und nur bestätigte Profile zur Direktwiedergabe freigeben |
| AV1, 4K oder nicht unterstütztes Profil | Server liefert einen geeigneten H.264-Stream, bei Bedarf mit reduzierter Auflösung |
| Bildbasierte Untertitel oder HDR | Separat testen. Einbrennen von Untertiteln oder Tone Mapping kann den Server erheblich belasten |

Der Client meldet Jellyfin nur tatsächlich getestete Fähigkeiten. Er wertet die Wiedergabeinformationen des Servers aus und bietet bei unzureichender WLAN-Datenrate ein niedrigeres Qualitätsprofil an. Wenn der Server die erforderliche Umwandlung nicht erlaubt oder nicht bewältigt, zeigt JellyBox den Grund und eine mögliche Abhilfe an. Native 4K-Ausgabe gehört nicht zum Ziel der ersten Version.

## Ersteinrichtung und täglicher Betrieb

### Erster Start

1. **Eingabe prüfen.** Ein Willkommensbildschirm bittet um einen Druck auf OK. Reagiert CEC nicht, erscheinen Hinweise zur TV-Einstellung und zur USB-Tastatur. Die Einrichtung muss auch ohne bestehendes WLAN bedienbar sein.
2. **Netzwerk verbinden.** Bei bestehender LAN- oder WLAN-Verbindung direkt fortfahren. Sonst WLAN auswählen, Kennwort über eine Bildschirmtastatur eingeben und den Verbindungsstatus anzeigen.
3. **Server suchen.** Die Jellyfin-Discovery-Anfrage über UDP-Port 7359 im lokalen Subnetz senden. Antworten zeitlich begrenzt sammeln und anhand der Server-ID zusammenführen. Auch einen einzelnen Treffer zur Bestätigung anzeigen.
4. **Server bestätigen.** Bei mehreren Treffern Name und Adresse anzeigen. „Erneut suchen“ und „Adresse eingeben“ bleiben verfügbar. Manuelle URLs dürfen Port und Basispfad enthalten, etwa `https://media.example.org/jellyfin`. Die Verbindung vor der Anmeldung prüfen.
5. **Anmelden.** Quick-Connect-Code auf dem Fernseher anzeigen. Der Benutzer bestätigt ihn in einem bereits angemeldeten Jellyfin-Client. Abbruch, abgelaufenen Code und deaktiviertes Quick Connect behandeln. Als Alternative die Anmeldung mit Benutzername und Passwort anbieten.
6. **Startseite öffnen.** Gewählten Server und Sitzung lokal speichern. Die erste Auswahl liegt auf einem fortsetzbaren Titel oder der ersten verfügbaren Bibliothek.

### Weitere Starts

Die Anwendung prüft die gespeicherte Verbindung und Sitzung. Bei einem vorübergehend unerreichbaren Server bleiben die Einstellungen erhalten. Nach einer Adressänderung kann die Suche den bekannten Server über seine ID wiederfinden. Eine geänderte Adresse muss vor der Übertragung von Zugangsdaten bestätigt werden. Bei widerrufener Sitzung erneut anmelden.

Die automatische Suche ist auf das lokale Subnetz beschränkt. Für getrennte VLANs, unterdrückte Broadcasts oder Reverse-Proxys ist die manuelle Adresse vorgesehen. Ein späterer Einrichtungsmodus kann einen zeitlich begrenzten WLAN-Hotspot mit QR-Code für das Smartphone anbieten.

## Oberfläche und Bedienung

Die Oberfläche ist auf die typische Entfernung vom Sofa ausgelegt. Große Schrift, ein deutlich sichtbarer Fokus und kurze Navigationswege haben Vorrang. Jede Funktion der ersten Version muss mit Pfeiltasten, OK und Zurück erreichbar sein.

| Ansicht | Inhalt und Verhalten |
| --- | --- |
| Startseite | Weiterschauen, nächste Episoden, zuletzt hinzugefügte Titel und Bibliotheken |
| Bibliothek | Poster in kleinen Seiten laden, Titel und Auswahlposition beim Zurückkehren erhalten |
| Detailansicht | Beschreibung, Laufzeit, Jahr, Wiedergabe, Fortsetzen und von vorne starten |
| Serien | Serie → Staffel → Episode mit Wiedergabestatus |
| Player | Einblendbare Zeitleiste, Play/Pause, Sprünge, Tonspur und Untertitel |
| Einstellungen | Netzwerk, Server, Konto, Eingabegeräte, Qualität, Diagnose und Abmelden |

Poster nur in Anzeigegröße anfordern. Sichtbare Einträge zuerst laden, ausstehende Anfragen beim Verlassen der Ansicht abbrechen und den Bildcache begrenzen. Während der Wiedergabe große Hintergrundbilder freigeben.

### Fernbedienungen

Alle Eingabegeräte liefern dieselben internen Aktionen. Die Oberfläche kennt weder CEC-Tastencodes noch GPIO-Pins. Ein gedrückt gehaltener Richtungsknopf darf die Auswahl wiederholt bewegen. OK und Play/Pause lösen pro Tastendruck nur einmal aus.

| Aktion | Menü | Wiedergabe |
| --- | --- | --- |
| Hoch / Runter | Zeile wechseln | Zuerst Leiste und Kapitelbutton zeigen; bei sichtbarer Leiste nächstes/voriges Kapitel wählen, Loslassen springt |
| Links / Rechts | Auswahl wechseln | Zuerst Leiste und Spulbutton zeigen, danach Button wählen; OK führt die Aktion aus |
| OK | Auswahl öffnen | Leiste einblenden oder Funktion beginnen; Spulaktion halten, Loslassen springt |
| Zurück | Vorherige Ansicht | Zuerst Leiste schließen, sonst Wiedergabe beenden |
| Play/Pause, sofern verfügbar | Titel starten | Wiedergabe umschalten |

Die Lautstärke bleibt zunächst beim Fernseher. Sondertasten und Standby-Verhalten sind modellabhängig. Keine unverzichtbare Funktion darf ausschließlich über eine Sondertaste erreichbar sein.

| Eingabeweg | Umsetzung und Priorität |
| --- | --- |
| HDMI-CEC | Erste Wahl. Am realen Fernseher prüfen, welche Tasten über Linux ankommen. Pro Tastendruck nur einen Eingabepfad auswerten |
| USB-Tastatur | Ab dem ersten Prototyp für Entwicklung und Fehlersuche |
| Smartphone | Später lokale Weboberfläche mit QR-Code, bestätigter Kopplung, Texteingabe und WebSocket-Verbindung |
| Bluetooth HID | Standardfernbedienung oder eigener Sender mit ESP32-C3 und Tastenfeld |
| Infrarot am GPIO | Optionaler 38-kHz-Empfänger, etwa TSOP38438, mit `gpio-ir`, `ir-keytable` und Anlerndialog |
| Eigener Funkempfänger | Optional RP2040 mit nRF24L01+ als USB-HID-Empfänger für einen passenden Handsender |

Für den Eigenbau zuerst Bluetooth HID testen. Das spart einen zusätzlichen Empfänger. Ist ein separater Empfänger gewünscht, kann ein USB-HID-Prototyp dieselbe Eingabebelegung wie die Entwicklungstastatur verwenden. Einen IR-Empfänger bei verdeckter Montage der Box über ein kurzes Kabel an die Vorderseite des Fernsehers führen.

## PowerManager

**Geplant · noch nicht implementiert.** Der modulare `PowerManager` soll TV-Stromzustand, HDMI-Eingang, Betriebszeiten und kontrolliertes Herunterfahren koordinieren. JellyBox startet standardmäßig im Modus **Always On**. Die Konfiguration erfolgt lokal über die TV-Oberfläche und die vorhandene Fernbedienung; ein zusätzlicher Verwaltungsserver ist für Always On und TV Standby nicht erforderlich.

| Betriebsmodus | Raspberry Pi | Fernseher und Wiedergabe | Zusätzliche Voraussetzungen |
| --- | --- | --- | --- |
| Always On · Standard | Läuft dauerhaft | Dauerbetrieb vorgesehen, manuelle Bedienung möglich, keine zeitgesteuerte Abschaltung | Keine Tasmota-Steckdose erforderlich |
| TV Standby · optional | Läuft dauerhaft, Netzwerk und Hintergrunddienste bleiben aktiv | Lokaler Zeitplan steuert CEC-Einschalten, HDMI-Auswahl und Standby; außerhalb der Zeiten endet die Wiedergabe | Funktionierendes HDMI-CEC |
| Full Shutdown · optional | Fährt nach Sicherung der Wiedergabeposition kontrolliert herunter | Zuvor CEC-Standby; nach dem nächsten Start TV und HDMI-Eingang aktivieren | Externe Abschaltbestätigung, externe Einschaltlogik und Tasmota-Steckdose für den Pi |

Der Fernseher bleibt standardmäßig am Stromnetz. Nur die Pi-Versorgung wird bei freigegebenem Full Shutdown geschaltet. **Ohne bestätigten vollständigen OS-Shutdown bleibt die Versorgung eingeschaltet.** Zeitablauf, Netzwerkverlust und niedrige Leistungsaufnahme sind keine Abschaltfreigabe. Ein ausgeschalteter Pi kann seinen nächsten Start nicht selbst auslösen.

Vor einer automatischen Abschaltung während eines Films sind eine Warnung und eine Verlängerung vorgesehen. Die Position wird lokal gesichert und mit Jellyfin synchronisiert; bei Serverausfall bleibt eine lokale Meldung zur späteren Übertragung erhalten. Zeitpläne werden lokal gespeichert, berücksichtigen `Europe/Berlin` einschließlich Sommer-/Winterzeit und funktionieren ohne Verbindung zu einem Verwaltungsserver. Tasmota und Leistungsmessung bleiben optional.

- [PowerManager-Konzept](POWER_MANAGER.md): Schnittstellen, Zeitregeln, Konfigurationsentwürfe, Abläufe, offene Fragen und Abnahmetests.
- [HDMI-CEC](HDMI_CEC.md): gemeinsame Nutzung für Fernbedienung und TV-Steuerung, Gerätegrenzen und Hardwareprüfung.
- [Tasmota-Integration](TASMOTA_INTEGRATION.md): HTTP/MQTT, sichere externe Stromschaltung, Timer, Energieauswertung und spätere TasmotaFleet-Anbindung.
- [Prüfplan und Abschlussprotokoll](TEST_PLAN.md): Anforderungsabdeckung, Dokumentationsprüfung und offene Software-/Hardwareabnahmen.
- [Geplante Einstellungsseiten und Anzeigen](../DESIGNGUIDE.md#10-powermanager--geplante-einstellungen-und-statusanzeigen).

Die [PowerManager-Meilensteine](#powermanager-meilensteine-geplant) ergänzen die bestehende Entwicklung. Der erste Arbeitsauftrag bleibt auf M0 begrenzt. Das im Ausblick beschriebene InfoBox-Profil mit TV Standby und zentral verteilten Betriebszeiten ist keine JellyBox-Funktion; weder dieses Profil noch InfoBox-Serverfunktionen werden hier implementiert.

## Technische Architektur

Die folgende Auswahl ist ein Ausgangspunkt für die Machbarkeitsprüfung. Die Anwendung soll als einzelner Dienst starten. Betriebssystemdienste übernehmen Netzwerk und Geräteverwaltung.

| Bereich | Geplanter Ansatz |
| --- | --- |
| Zielsystem | Raspberry Pi OS Lite, 64 Bit (ARM64), Start über systemd |
| Anwendungslogik | Rust mit Cargo; hardwareunabhängiger Kern, nativ auf dem Entwicklungs-Pi gebaut und getestet |
| Oberfläche | Slint als erster Kandidat, SDL2 als Alternative bei Problemen mit Speicher oder Grafik |
| Video | GStreamer mit H.264- und HEVC-Hardwaredecodierung über V4L2 und Ausgabe über DRM/KMS prüfen |
| Eingabe | Linux-Eingabeereignisse, bei Bedarf direkter CEC-Zugriff oder libCEC |
| Server | Jellyfin HTTP-API für Anmeldung, Bibliotheken, Wiedergabe und Fortschritt, UDP für die Suche |
| Einstellungen | Versionierte TOML-Konfiguration, Sitzungsdaten getrennt speichern |

**Kritische Schnittstelle zwischen Menü und Player**  
Wenn Oberfläche und Videoplayer gleichzeitig die Bildausgabe beanspruchen, können Bildwechsel oder Einblendungen scheitern. Zuerst den Wechsel Menü → Vollbildvideo → Menü prüfen. Anschließend eine Zeitleiste über dem laufenden Video testen. Erst danach die Grafikarchitektur festlegen.

### Grenze zwischen Player und Anwendung

JellyBox entscheidet, **welcher Titel** abgespielt wird. Der Player übernimmt **Bild, Ton und Wiedergabesteuerung**. Für den ersten lokalen Test genügt ein Dateipfad. Beim Streaming kommt eine abspielbare Quelle mit den erforderlichen Zugriffsdaten hinzu.

- Die Anwendung übergibt die Quelle sowie bei Bedarf eine Startposition. Sie steuert Pause, Fortsetzen, Suchlauf und Stopp.
- Der Player meldet Start, Position, reguläres Ende, manuellen Stopp und Fehler getrennt. Damit kann JellyBox den Fortschritt und Wiedergabezustand korrekt behandeln; die neutralen Ereignisse könnten später auch außerhalb dieses Projekts wiederverwendet werden.
- Jellyfin-Anmeldung, Server-IDs, Bibliotheken und Fortschrittsmeldungen bleiben außerhalb des Players. Die Titelauswahl liegt bei der JellyBox-Anwendung; ein InfoBox-Playlist-Controller wird hier nicht angelegt.
- Erst bei tatsächlichem JellyBox-Bedarf Teile als Rust-Bibliothek auslagern. Keine gemeinsame Variantenbibliothek vorsorglich erstellen. In M0 genügt eine simulierte Wiedergabe ohne externe Abhängigkeiten.

### Vorgeschlagene Repository-Struktur

Die Verzeichnisse entstehen mit den jeweiligen Funktionen. Zu Beginn reicht ein einzelnes Rust-Paket.

```text
JellyBox/
├── README.md
├── AGENTS.md            Verbindliche Arbeitsanweisung für Codex
├── ROADMAP.md           Meilensteine, Abhängigkeiten und Status
├── version.md           Zentrale Projektversion für Dokumentation und App
├── DESIGNGUIDE.md       TV-Layout, Bedienung und Abnahmetests
├── Timeline.md          Änderungen, Versionen, Übertragungen und offene Nachtests
├── assets/              Logo, Banner und UI-Entwurf
├── Cargo.toml
├── Cargo.lock
├── src/
│   ├── main.rs          Programmstart und Betriebsmodus
│   ├── app/             Zustände, Aktionen und Navigation
│   ├── input/           Tastatur, CEC und weitere Eingabegeräte
│   ├── jellyfin/        Suche, Anmeldung, Bibliothek, Streamauswahl und Sitzungen
│   ├── playback/        Medienquellen, Player und Ereignisse
│   ├── power/           Später: PowerManager, Zeitregeln und Hardwareadapter
│   ├── ui/              Ansichten und Fokussteuerung
│   └── config/          Einstellungen und lokaler Zustand
├── tests/               Integrationstests mit anonymisierten Testdaten
├── scripts/             Build, Übertragung und Diagnose
├── deploy/              systemd-Dienst und spätere Image-Erstellung
├── docs/                Einrichtung, Testprotokolle und Entscheidungen
└── hardware/            Gehäuse und optionale Fernbedienung
```

### Betrieb und Datenschutz

- Anwendung unter einem eigenen Benutzer mit den benötigten Geräteberechtigungen betreiben.
- WLAN-Zugangsdaten dem Netzwerkdienst überlassen. Sitzungstoken nur für den Dienstbenutzer lesbar speichern und beim Abmelden löschen.
- Keine Passwörter, Tokens, Quick-Connect-Geheimnisse oder vollständigen Stream-URLs in Protokolle, Testdaten oder Git übernehmen.
- Bei HTTPS Zertifikate prüfen. Bei unverschlüsseltem HTTP vor der Anmeldung auf die fehlende Transportverschlüsselung hinweisen.
- Wiedergabestart, Fortschritt, Pause, Sprünge und Ende an Jellyfin melden. Bei abruptem Stromverlust darf höchstens der Fortschritt seit der letzten erfolgreichen Meldung verloren gehen.
- Schreibzugriffe begrenzen und Konfiguration atomar ersetzen. Wiederholte Kaltstarts und den Ausfall der Versorgung an einer entbehrlichen Testkarte prüfen.
- Für ein späteres Geräte-Image ein schreibgeschütztes Basissystem, rücksetzbare Einstellungen und Updates mit Rückkehr zur vorherigen Version einplanen.

## Hardwaretests

Ergebnisse je Test mit Datum, Projektversion, Git-Commit/Quellstand, tatsächlich installiertem Stand, Pi-Modell, Betriebssystem, Kernel, GStreamer-Version, Monitor/TV, Testmedium und tatsächlichem Verhalten in `docs/hardware-tests.md` erfassen. Änderungen und Übertragungen in [Timeline.md](../Timeline.md) zusammenfassen. Nicht durchgeführte Versuche als **offen** markieren.

| Test | Durchführung | Erfolgskriterium |
| --- | --- | --- |
| H1 · Bild und Ton | Lokale H.264-Datei zunächst in 720p, dann 1080p30 für 30 Minuten abspielen | Hardwaredecoder anhand der aktiven Pipeline belegt, HDMI-Ton synchron, keine anhaltenden Ruckler oder Speicherabbrüche |
| H2 · Fernbedienung | CEC aktivieren, Pfeile, OK und Zurück je zehnmal drücken, eine Taste halten | Jeder einzelne Druck erzeugt genau eine Aktion. Fehlende Tasten und Wiederholungen sind dokumentiert |
| H3 · Grafik | Menü und Video zehnmal wechseln, Playerleiste ein- und ausblenden | Kein schwarzer Bildschirm nach Rückkehr, Fokus bleibt bedienbar, kein fortlaufender Speicheranstieg |
| H4 · Netzwerk | Unter realen Bedingungen hinter dem Fernseher einen kompatiblen und einen umzuwandelnden Titel starten | Wiedergabemodus im Server-Dashboard bestätigt, Startzeit und Pufferpausen erfasst |
| H5 · Wiederaufnahme | Film pausieren, springen, beenden, Box neu starten und Titel fortsetzen | Jellyfin und Box zeigen eine übereinstimmende Position innerhalb des Meldeintervalls |
| H6 · Fehlerfälle | WLAN unterbrechen, Server stoppen, Sitzung widerrufen und erfolglose Suche simulieren | Bedienung bleibt möglich, Wiederverbindung oder erneute Anmeldung gelingt ohne Werksreset |
| H7 · Videoprofile | H.264 1080p60 und HEVC 1080p separat über LAN und WLAN abspielen | Je Profil tatsächlichen Decoder, Bildverluste, Ton und Wiedergabemodus dokumentieren. Unbestätigte Profile bleiben deaktiviert |

Bei H1 bis H4 und H7 CPU-Auslastung, verfügbaren Arbeitsspeicher und verworfene Frames protokollieren. Wenn H1 scheitert, zuerst Decoder, Ausgabe und Testdatei getrennt prüfen. Erst danach über eine Reduktion auf 720p oder leistungsfähigere Hardware entscheiden.

## Meilensteine

Die verbindliche Planung mit Abhängigkeiten, Abschlusskriterien und Status steht zentral in [ROADMAP.md](../ROADMAP.md#jellybox-client). M0 schafft die geprüfte Textdemo samt Entwicklungsbasis und Versionsanbindung; M1 prüft Hardware, M2 den Serverzugang, M3 Streaming, M4 die vollständige Bedienung und M5 die Verteilung. M1–M5 bleiben offen.

Spätere Erweiterungen sind Suche, Favoriten, Benutzerwechsel, automatische nächste Episode, Smartphone-Steuerung, eigene Fernbedienung, Gehäuse und Netzwerkupdates.

### PowerManager-Meilensteine (geplant)

P0 ist dokumentiert und im [Abschlussprotokoll](TEST_PLAN.md) geprüft. P1–P5 sowie Hardware- und Nutzerabnahmen bleiben offen. Die verbindlichen Phasen und Prüfkriterien stehen in [ROADMAP.md](../ROADMAP.md#powermanager): simulierter Kern → CEC → lokale JellyBox-Bedienung und Fortschrittssicherung → sicherer Full Shutdown → Energiehistorie und spätere JellyBox-Integrationen. Die optionalen Funktionen werden separat freigegeben; InfoBox ist in keiner Phase enthalten.

## MakerLab-InfoBox

**Unverbindlicher Ausblick auf eine mögliche zukünftige Variante; keine Umsetzung oder Integration im Projekt JellyBox.** Die folgenden Ideen dienen nur dazu, mögliche spätere Anforderungen bei heutigen Architekturentscheidungen mitzudenken. Sie sind weder beauftragt noch Teil der JellyBox-Roadmap oder -Abnahme und begründen keine vorsorglichen Implementierungen.

Für eine solche Variante wäre denkbar: Eine Person pflegt Videos, Termine und Workshop-Ankündigungen zentral. Die Boxen in den einzelnen Räumen spielen die ihnen zugewiesenen Inhalte selbstständig in einer Schleife ab. Der Betrieb wäre ohne Jellyfin-Konto und ohne Jellyfin-Server vorgesehen. Alle folgenden Funktionsbeschreibungen, Beispiele und Tests beziehen sich ausschließlich auf diesen möglichen späteren Variantenentwurf.

### Beispiel für die Verteilung im MakerLab

```mermaid
flowchart TD
    A["Redaktion im Browser"] --> B["InfoBox-Server im MakerLab"]
    B --> C["Eingang"]
    B --> D["3D-Druck-Labor"]
    B --> E["Elektroniklabor"]
    C --> F["Wochenkalender und offene Workshops"]
    D --> G["Drucktipps und nächste Einweisung"]
    E --> H["Lötworkshop und Labortermine"]
```

Der Server kann beispielsweise in einem Debian-LXC unter Proxmox laufen. Ein eigener Serverdienst genügt für alle Räume. Jede Box braucht lediglich die InfoBox-Karte und eine Verbindung zum lokalen Netzwerk. Netzwerkzugang und Gerätezuordnung werden auf dieser Karte separat eingerichtet.

### Beispielplaylist für das 3D-Druck-Labor

| Reihenfolge | Inhalt | Dauer | Regel |
| --- | --- | --- | --- |
| 1 | Kurzvideo „Vom CAD-Modell zum Druckteil“ | 45 s | Bis zum Ende des Clips |
| 2 | Kalender mit den nächsten Laborterminen | 20 s | Nur zukünftige Termine anzeigen |
| 3 | Ankündigung „3D-Druck für Einsteiger“ mit Anmelde-QR-Code | 15 s | Nach Anmeldeschluss ausblenden |
| 4 | Folie mit den Öffnungszeiten des MakerLabs | 10 s | Für alle Räume freigegeben |

Bei vier aktiven Einträgen dauert ein Durchlauf 90 Sekunden. Danach beginnt die Liste wieder mit dem ersten gültigen Eintrag. Der Kalender kann später aus einer freigegebenen iCalendar-Quelle gespeist werden. Für den ersten Test reichen manuell gepflegte Termine.

### Aufgaben des zentralen Servers

1. **Geräte verwalten.** Jede Box nach dem ersten Start mit einem einmaligen Code registrieren, einem Raum zuordnen und optional zu Gruppen zusammenfassen. Die Gerätekennung erst beim Einrichten erzeugen, damit kopierte Images unterschiedliche Geräte ergeben.
2. **Inhalte pflegen.** Videos und Bilder hochladen, Kalenderansichten und Ankündigungen erstellen. Für Folien die Anzeigedauer und für Inhalte den Gültigkeitszeitraum festlegen.
3. **Playlist veröffentlichen.** Reihenfolge festlegen, Vorschau prüfen und eine Version einer Box, einer Raumgruppe oder allen Boxen zuweisen. Bei Überschneidungen hat die Gerätezuweisung Vorrang vor der Gruppe und der allgemeinen Standardliste.
4. **Betrieb prüfen.** Letzten Kontakt, aktive Playlist-Version und Wiedergabefehler je Box anzeigen. Eine frühere Version bei Bedarf erneut veröffentlichen.

### Verhalten der Boxen im Netzwerk

Als erster Entwurf ist vorgesehen, dass jede Box ihre Zuweisung regelmäßig beim Server abruft. Die Redaktion steuert die Verteilung zentral. Die Boxen benötigen dafür keinen eigenen eingehenden Steuerungsport.

- **Start:** Nach dem Booten ohne Benutzereingriff mit der letzten gültigen lokalen Playlist beginnen. Beim allerersten Start ohne Zuweisung eine Einrichtungsseite anzeigen.
- **Aktualisierung:** Neue Liste und geänderte Medien zunächst vollständig herunterladen und prüfen. Erst an der nächsten Inhaltsgrenze umschalten. Unvollständige Downloads lassen die laufende Liste unverändert.
- **Ausfall:** Bei unterbrochenem Netzwerk aus dem lokalen Speicher weiterspielen. Abgelaufene Hinweise auch offline ausblenden. Bei unklarer Uhrzeit oder leerer Liste eine zeitunabhängige lokale Standardfolie anzeigen.
- **Fehler:** Defekte Medien überspringen, Fehler protokollieren und bei der nächsten Verbindung melden. Bei ausschließlich fehlerhaften Einträgen auf die Standardfolie wechseln.
- **Zugriff:** Redaktion und Geräte erhalten getrennte Berechtigungen. Eine Box darf nur die ihr zugewiesenen Inhalte abrufen und ihren Status melden. Auf öffentlichen Displays nur freigegebene Kalenderdaten zeigen.

### Denkbarer Test für die zukünftige Variante

Zwei Boxen in unterschiedlichen Räumen erhalten jeweils ein eigenes Video und dieselbe Workshop-Ankündigung. Die Redaktion ändert nur das Video in Raum A. Raum B läuft unverändert weiter. Danach wird der Server getrennt. Beide Boxen spielen lokal weiter und blenden die Ankündigung zum festgelegten Zeitpunkt aus. Nach Wiederverbindung erhalten sie die aktuelle Version. Abschließend startet eine der Boxen mit ihrer ursprünglichen JellyBox-Karte wieder direkt als Jellyfin-Client.

**Projektgrenze:** InfoBox-Anwendung, Profil, Server, Weboberfläche, Playlist-Format, Offline-Speicher, Image und Integration werden in JellyBox nicht umgesetzt. Eine spätere Umsetzung müsste außerhalb dieses Projekts eigens geplant werden. Die genannten Ideen und Tests sind keine Aufgaben oder Abnahmekriterien für irgendeinen JellyBox-Meilenstein.

### PowerManager als möglicher Variantenentwurf

Die InfoBox soll **TV Standby** als Standard verwenden. Globale Betriebszeiten sowie Zuweisungen für Gruppen, Räume und einzelne Geräte werden zentral verwaltet und lokal zwischengespeichert. Hochschulschließzeiten, Semesterferien und Sonderveranstaltungen gehören zu diesem Profil. Der Server soll Erreichbarkeit, Schaltzustände und verfügbaren Energieverbrauch anzeigen, Tasmota zentral steuern und Wartung sowie Updates außerhalb der Anzeigezeiten ermöglichen. Bei Betriebsbeginn startet die lokale Playlist automatisch.

Für Raum T1.1.03 ist als Beispiel Montag bis Freitag 07:25 Uhr Pi-Start bei Full Shutdown, 07:30 Uhr TV-/Anzeigestart und 18:00 Uhr Wiedergabeende mit TV-Standby vorgesehen. Am Wochenende ist regulär kein Betrieb; freigegebene Sonderveranstaltungen können dies überschreiben. Bei TV Standby entfällt der Pi-Start, weil er bereits läuft. Details und Prioritäten stehen im [unverbindlichen Variantenentwurf](POWER_MANAGER.md#7-makerlab-infobox-als-möglicher-variantenentwurf).

## Erster Arbeitsauftrag für Codex

Den folgenden Auftrag im geöffneten Repository in VS Code verwenden.

```text
Lies AGENTS.md, version.md, ROADMAP.md, README.md und DESIGNGUIDE.md
und prüfe den vorhandenen Projektstand.
Lies docs/DEVELOPMENT.md und Timeline.md. Bereite zuerst den bestätigten
Entwicklungs-Pi mit SSH vor; fehlen Zugangsdaten oder Zielpfade, kläre sie.
Beachte für M0 die Navigationsregeln. Die grafische Umsetzung folgt später.
Setze ausschließlich M0 für JellyBox um. Erhalte vorhandene Dateien und Änderungen.

1. Erstelle ein einzelnes Rust-Paket namens jellybox mit Cargo.
   Halte die Anwendungslogik von Pi-spezifischen Bibliotheken getrennt.
2. Implementiere ein Eingabemodell mit Up, Down, Left, Right, Select,
   Back und PlayPause. Bilde es im Demo-Modus auf dem Pi auf
   einfache Texteingaben ab. Beende die Demo mit quit oder bei EOF.
3. Zeige mit fiktiven Daten eine Serverauswahl, eine kleine Titelliste
   und eine Detailansicht. Erhalte beim Zurückgehen die Auswahl.
   Simuliere PlayPause, Stopp und reguläres Medienende getrennt.
   Halte die Wiedergabelogik frei von Jellyfin-spezifischen Typen.
4. Schreibe Tests für leere Listen, obere und untere Listengrenzen,
   Auswahl, Zurücknavigation und PlayPause.
   Teste auch den Unterschied zwischen Stopp und regulärem Ende.
5. Ergänze eine passende .gitignore, dokumentiere den Demo-Start
   und lege docs/hardware-tests.md mit offenen Tests H1 bis H7 an.
   Implementiere die automatische Versionspflege aus version.md samt
   Timeline.md gemäß docs/DEVELOPMENT.md. Synchronisiere Cargo.toml und
   Cargo.lock; prüfe Abweichungen vor jedem Build. Verwende die geprüfte
   Cargo-Version in --version und Startprotokoll; keine zweite Versionsquelle.
6. Übertrage den eindeutig bezeichneten Quellstand über SSH/SCP.
   Führe die unten genannten Prüfungen nativ auf dem Pi aus.
   Melde Version, tatsächliche Ergebnisse und offene Punkte.
7. Beschreibe zum Abschluss den kleinsten nächsten Versuch für H1
   auf dem Raspberry Pi 4 mit 2 GB und Raspberry Pi OS Lite 64 Bit.
   Nenne die für diesen Versuch benötigten Pakete.

MakerLab-InfoBox ist ausschließlich ein möglicher zukünftiger Variantenentwurf
außerhalb dieses Projekts. Implementiere oder integriere in JellyBox keine
InfoBox-Profile, Playlist-Controller, Serveranbindungen, Pakete oder Images.
Das gilt für alle Meilensteine. Berücksichtige mögliche Wiederverwendung nur
bei ohnehin sinnvollen Modulgrenzen; keine vorsorgliche Varianteninfrastruktur.
Verwende in Demo und Testdaten keine echten Jellyfin-Zugangsdaten,
keinen laufenden Jellyfin-Server und keine Grafik-/Videobibliotheken.
Der SSH-Zugang zum Pi gehört zur Entwicklungsumgebung, nicht zu den
Testdaten. Der Demo-Modus und seine Tests laufen auf dem Pi.
Erhalte die portable Logik; LXC-/Windows-Laufzeittests sind verschoben.
```

### Start aus Visual Studio Code über SSH

Im Projektordner ein PowerShell-Terminal öffnen. Auf Windows werden VS Code, Git und ein OpenSSH-Client für Steuerung und Übertragung benötigt. Rust/Cargo, rustfmt, Clippy und passende Linux-Build-Werkzeuge werden auf dem Pi eingerichtet. Windows-MSVC-Buildtools sind für diesen Entwicklungsweg keine Voraussetzung. Die Erweiterung rust-analyzer ist für die Navigation im Rust-Code hilfreich. Verbindungs- und Zielangaben siehe [Entwicklungsanleitung](DEVELOPMENT.md).

### Native M0-Prüfungen und Demo

```bash
python3 tools/cargo.py fmt --all -- --check
python3 tools/cargo.py clippy --all-targets --locked --offline -- -D warnings
python3 tools/cargo.py test --all-targets --locked --offline
python3 tools/cargo.py run --locked --offline -- --demo
```

Diese Befehle laufen in der SSH-Sitzung im übertragenen Quellverzeichnis auf dem Pi. Der Einstieg prüft Version und Lockdatei vor Cargo. Bedienbefehle und Versionspflege stehen in der [M0-Anleitung](M0.md). Ein erfolgreicher Demo-Test bestätigt die Bedienlogik; Hardwaredecodierung und CEC sind zusätzlich am Pi zu prüfen.

## Projektgrafiken

[Transparentes Logo](../assets/jellybox-logo.png) · [GitHub-Banner](../assets/jellybox-banner.png) · [TV-Entwurf in Originalgröße](../assets/jellybox-ui.png)

Das Banner zeigt einen Designentwurf für Gehäuse und Fernbedienung.

## Technische Referenzen

- [Raspberry Pi 4 Model B – Hardware und Spezifikation](https://www.raspberrypi.com/products/raspberry-pi-4-model-b/specifications/)
- [Jellyfin – Netzwerk und automatische Serversuche](https://jellyfin.org/docs/general/networking/)
- [Jellyfin – Quick Connect](https://jellyfin.org/docs/general/server/quick-connect/)
- [Jellyfin – API-Dokumentation](https://api.jellyfin.org/)
- [Jellyfin – Transcoding](https://jellyfin.org/docs/general/post-install/transcoding/)
- [Linux – HDMI-CEC](https://docs.kernel.org/driver-api/media/cec-core.html)
- [GStreamer – Ausgabe mit kmssink](https://gstreamer.freedesktop.org/documentation/kms/index.html)

JellyBox ist ein unabhängiges Projekt. Vor einer Veröffentlichung sind Projektlizenz, Nutzungsrechte der mitgelieferten Komponenten und Namensverwendung zu klären.
