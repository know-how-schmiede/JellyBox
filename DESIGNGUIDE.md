# JellyBox · Designguide für Codex

Aktuelle Projektversion: [version.md](version.md) · Arbeitsweise: [AGENTS.md](AGENTS.md) · Meilensteine: [ROADMAP.md](ROADMAP.md)

Dieser Leitfaden beschreibt die TV-Oberfläche von JellyBox auf dem Raspberry Pi 4 mit 2 GB RAM. Die [README](README.md) legt Funktionsumfang und Reihenfolge der Entwicklung fest. Dieser Guide bestimmt, wie die Oberfläche aussieht und auf Eingaben reagiert.

![Freigegebener Entwurf der JellyBox-Startseite mit Fokus auf Fortsetzen](assets/jellybox-ui.png)

**Referenz für den ersten visuellen Vergleich** ist die abgebildete Startseite. Das PNG bleibt unverändert. Alle Texte, Schaltflächen, Bilder und Fortschrittsanzeigen werden als eigenständige Elemente gerendert. Die Beispielmedien sind fiktiv. Echte Titel, Laufzeiten, Bilder und Positionen liefert später Jellyfin.

## 1. Gestaltungsprinzip

Die aktuelle Menüergänzung bietet „JellyBox ausschalten“ mit einem Bestätigungsfenster und vorausgewähltem „Abbrechen“. Version, LAN- und WLAN-IPv4 stehen gemeinsam in der bisherigen Fußzeile und werden bei Netzwerkänderungen aktualisiert. Während eines Films bleibt diese Diagnosezeile ausgeblendet. Verhalten und Abnahme: [Menüfunktionen](docs/MENU_SYSTEM.md).

Vom Sofa aus müssen drei Dinge sofort erkennbar sein. Welcher Titel ist ausgewählt? Welche Taste hat den Fokus? Wie weit wurde ein Film bereits angesehen? Darum bleibt das Filmmotiv rechts sichtbar und der Text steht links auf einer dunklen Fläche. Mint kennzeichnet Aktionen, Fortschritt und aktive Navigation. Der **weiße Außenring** signalisiert den Fokus. Ausgewählte Menüpunkte und Buttons erhalten zusätzlich Mint als Hintergrund und dunkelblaue Schrift. Bildkarten behalten ihr Motiv; ihr mintfarbener Randbereich und der weiße Rahmen markieren die Auswahl.

- Das [Würfellogo](assets/jellybox-logo.png) proportional anzeigen. Daneben „Jelly“ in Weiß und „Box“ in Mint setzen. Den [GitHub-Banner](assets/jellybox-banner.png) ausschließlich für die Projektdarstellung verwenden.
- Violett und Blau sparsam aus dem Filmmotiv oder dem Logo übernehmen. Keine dauerhaft animierten Lichtspuren.
- Die Oberfläche verwendet deutsche Texte. Zeichenketten zentral verwalten. Keine Schrift in Vorschaubilder einbetten.
- Der Entwurf gilt ausschließlich für JellyBox. MakerLab-InfoBox ist nur eine mögliche zukünftige Variante; ihre Anzeige wird in diesem Projekt weder umgesetzt noch integriert. Sinnvolle JellyBox-Komponenten dürfen spätere Wiederverwendung erleichtern, ohne vorsorgliche Variantenlogik anzulegen.

## 2. Layout für 16:9

Die aktuelle Menüoberfläche verwendet dieselbe Kopfzeile mit proportionalem Projektlogo und weißer/mintfarbener Wortmarke für lokale und Jellyfin-Seiten. Unter der Jellyfin-Kopfzeile zeigt ein eigener Navigationspfad Bibliothek und geöffnete Ordner; auf der Kontoseite „Einstellungen › Verbindung und Konto“. Langer Pfadtext wird innerhalb der Zeile gekürzt, ohne Seitentitel oder Fokusrahmen zu verschieben. Fortschritt und Abnahme der aktuellen Umsetzung: [GUI-Verbesserungen](docs/GUI_IMPROVEMENTS.md).

Bibliothekslisten und Medienlisten zeigen bis zu sieben Zeilen. Der markierte Medientitel steht über dem Raster anstelle des Ordnernamens und wird vor dem Seitenzähler gekürzt. Darunter stehen Jahr, Genre/Altersfreigabe und Dauer sowie Abspielen, optional Fortsetzen und Details. Hoch aus der ersten Reihe führt zu diesen Aktionen, nochmals Hoch zur Kopfzeile; Runter kehrt zur erhaltenen Karte zurück. Ordner zeigen ihren Namen und keine Wiedergabeaktionen. Für Medien stehen zusätzlich Hochformatposter und Querformatkarten mit Verlauf und mintfarbenem Wiedergabefortschritt zur Auswahl. Die Standardansicht mit vier Querformatkarten pro Zeile orientiert sich an der Vorlage. Einstellungen erlauben 2–10 Elemente pro Zeile und 25/50/100/200 Einträge pro Serverseite. Der sichtbare Ausschnitt scrollt zum Fokus; Seitenaktionen bleiben darunter. Vorschaubilder und Karten haben abgerundete Ecken (20 logische Pixel außen, 16 innen). Geometrische Eckmasken sichern die Rundung auch im Software-Renderer. Fehlende Bilder erhalten eine neutrale Fläche mit Titel. Der weiße Rahmen bleibt das Fokusmerkmal. Details: [Bibliotheksansichten](docs/LIBRARY_VIEWS.md).

Die Titeldetailseite zeigt links das Poster und rechts Titel, Metadaten und Beschreibung. Lange Beschreibungen sind seitenweise lesbar. Dauer, gespeicherte Position und Fortschritt stehen darunter. Bei fehlender Dauer erscheint Unbekannt ohne Fortschrittsbalken. Fortsetzen beziehungsweise Abspielen bleibt als primäre Aktion mintfarben, auch wenn eine andere Aktion ausgewählt ist. Der weiße Rahmen markiert die Auswahl in der horizontalen Aktionsreihe.

Tastenlegenden entfallen im normalen Menü, Dialog und Player. Die eigene Seite Einstellungen → Hilfe und Bedienung erklärt Menü, Raster, untere Aktionen, Player und Speichern/Verwerfen. Eingabegerätewarnungen stehen ebenfalls dort. Ladeansichten nennen den laufenden Schritt und „Bitte warten“. Fehler erhalten eine verständliche Überschrift und Hinweistext in der Fehlerfarbe; die normale Folgeseite entfernt diese Kennzeichnung wieder. Farbe ersetzt den Fehlertext nicht.

Die Vorlage misst 1672 × 941 Pixel. Die folgenden Werte sind gerundete Startwerte für eine logische Zeichenfläche von **1920 × 1080**. Koordinaten beginnen links oben. Wichtiger als einzelne Pixel sind die durchgehenden Kanten, die vier sichtbaren Karten und der freie Platz für den Fokusrahmen.

| Element | Position und Größe in logischen Pixeln | Verhalten |
| --- | --- | --- |
| Kopfzeile | x 64 bis 1856, y 16 bis 96 | Links Logo, mittig Navigation, rechts Suche, Einstellungen und Uhrzeit |
| Markenbereich | x 64, Breite ca. 304 | Würfel optisch auf 68 px Höhe bringen, transparente Ränder berücksichtigen |
| Navigation | In derselben Zeile nach Logo/Wortmarke; für 1080p und 720p vollständig lesbar | Startseite, Filme, Sammlungen, Serien, Suche, Einstellungen, Ausschalten. Aktive Seite mintfarben unterstreichen; Fokus separat weiß markieren |
| Titelmotiv | x 0, y 0, Breite 1920, Höhe ca. 544 | Hinter der Kopfzeile beginnen, nach links und unten in die Grundfläche überblenden |
| Titel und Metadaten | x 72, y 148 bis 312, max. Breite 1056 | Titel groß und fett. Darunter Jahr, Genre und Laufzeit mit Mittelpunkten trennen |
| Aktionsleiste | x 72, y 348, Höhe 76, Abstand 28 | „Fortsetzen“ oder „Abspielen“, daneben „Details“ |
| Weiterschauen | Überschrift y 480, Karten ab y 540 | Vier Querformatkarten mit Fortschritt |
| Neu hinzugefügt | Überschrift y 780, Karten ab y 840 | Vier Querformatkarten ohne Fortschrittsbalken bei ungesehenen Titeln |

**Kartenraster.** Bei 56 px Außenrand und 20 px Abstand ergibt sich pro Karte eine Breite von (1920 − 112 − 60) / 4 = 437 px. Die Höhe beträgt 216 px. Die vier linken Kanten liegen bei 56, 513, 970 und 1427 px. Weitere Titel laufen horizontal aus dem Sichtbereich. Zusätzliche Reihen werden vertikal eingeblendet, sobald der Fokus wechselt.

**Skalierung.** Alle Maße einschließlich Schrift und Rahmen mit demselben Faktor skalieren. Bei 1280 × 720 beträgt er 2/3. Bei abweichendem Seitenverhältnis den kleineren Wert aus Breite / 1920 und Höhe / 1080 wählen und die Fläche zentrieren. Erst beim Zeichnen runden. Bei einem TV mit Bildbeschnitt die gesamte Oberfläche über einen einstellbaren Innenrand verkleinern. Den Fokusrahmen niemals am Kartenrand abschneiden.

## 3. Farben und Schrift

Die Farbwerte sind aus der Vorlage abgeleitete Arbeitswerte für das gemeinsame Theme. Sie sollen zentral definiert werden, damit eine Änderung alle Ansichten erreicht.

| Bezeichner | Wert | Verwendung |
| --- | --- | --- |
| background | `#040C1B` | Grundfläche und Auslauf des Titelbildes |
| surface | `#152131` | Sekundäre Schaltflächen und Dialoge |
| text | `#F8FAFC` | Titel, Navigation, Symbole |
| text-muted | `#CBD3DD` | Laufzeit, Genre, Hilfetext |
| accent | `#00F5B5` | Primäre Aktion, aktive Seite, abgespielter Anteil |
| on-accent | `#031321` | Text und Symbol auf Mint |
| focus | `#FFFFFF` | Äußerer Fokusrahmen |
| track | `#354152` | Offener Anteil der Zeitleiste |
| error | `#FF928B` | Fehlersymbol zusammen mit verständlichem Text |

Als erste Schrift **Inter** mit einer lokal verfügbaren Sans-Serif-Ersatzschrift testen. Die genaue Schrift der Vorlage ist nicht festgelegt. Bei Aufnahme einer Schriftdatei ins Repo die Lizenz beilegen. Keine Webfonts zur Laufzeit laden. Für alle Symbole denselben Satz skalierbarer Linien-Icons verwenden.

| Text | Größe bei 1080p | Gewicht |
| --- | ---: | ---: |
| Filmtitel im Titelbereich | 108 px | 800 |
| Wortmarke | 52 px | 800 |
| Reihenüberschrift | 40 px | 700 |
| Kartentitel und Aktionen | 36 px | 700 |
| Navigation und Uhrzeit | 34 px | 600 |
| Metadaten und Hilfetext | 30 px | 500 |

Für lange Titel zuerst die Schrift bis 64 px verkleinern, dann höchstens zwei Zeilen im Titelbereich verwenden. Die Aktionsleiste bleibt an ihrer Position. Kartentitel einzeilig mit Auslassungspunkten kürzen. In der Detailansicht den vollständigen Namen umbrechen. Fehlende Metadaten samt überflüssigen Trennzeichen entfernen.

## 4. Wiederverwendbare Komponenten

Der aktuelle Nutzerauftrag ersetzt die frühere Auswahl der Kopfzeile durch
Startseite, Filme, Sammlungen, Serien, Suche, Einstellungen und Ausschalten.
Logo links und lokale Uhr rechts bilden dieselbe Zeile; „Mediathek“ entfällt dort.
Der Navigationspfad steht mit Abstand darunter. Aktive Seite und weißer Fokus
bleiben getrennt. Aus der ersten Inhaltsreihe führt Hoch zu den Titelaktionen, nochmals Hoch
zur Kopfzeile. Runter führt über die Titelaktionen zur erhaltenen Karte zurück. Serververwaltung und Texteingabe sind
unter [Serververwaltung und Kopfzeile](docs/SERVER_NAVIGATION.md) beschrieben;
physische TV-Abnahmen werden separat im Prüfplan geführt.

| Komponente | Inhalt und Verhalten |
| --- | --- |
| `TopBar` | Aktive Seite und aktuellen Fokus getrennt führen. Logo und Uhrzeit überspringen. Suche und Einstellungen erhalten eigene Beschriftungen für den Fokuszustand. |
| `Hero` | Breites Motiv proportional füllend zuschneiden, Schwerpunkt rechts. Links dunklen Verlauf über das Bild legen. Bei fehlendem Motiv auf die Grundfläche wechseln. |
| `ActionButton` | Höhe 76 px, Radius 38 px, Symbol vor dem Text. Die primäre Aktion bleibt auch ohne Fokus mintfarben. Sekundäre Aktion dunkel mit heller Kontur. |
| `MediaRow` | Überschrift, Liste stabiler Medien-IDs und gespeicherter horizontaler Ausschnitt. Bei leerer Liste die ganze Reihe ausblenden. |
| `MediaCard` | Radius 20 px, Titel links unten mit 20 px Innenabstand. Unteren Bildbereich abdunkeln. Bei fehlendem Bild eine ruhige Ersatzfläche mit Titel zeigen. |
| `ProgressBar` | 8 px hoch, abgerundete Enden. Anteil aus Position geteilt durch Dauer auf 0 bis 1 begrenzen. Bei unbekannter oder ungültiger Dauer ausblenden. |
| `FocusRing` | 4 px dunkler Abstand und 4 px weißer Außenring. Außerhalb der Komponente zeichnen, ohne das Layout zu verschieben. Auch auf Schnee und weißen Motiven prüfen. |

Der Ruhebildschirm zeigt die letzte fortsetzbare Auswahl. Fehlt sie, den ersten spielbaren neuen Titel mit „Abspielen“ anbieten. Beim Navigieren durch eine Reihe darf sich das große Motiv nach etwa 200 ms Ruhe aktualisieren. Die Auswahlmarkierung reagiert sofort. Veraltete Bildantworten verwerfen, wenn die Medien-ID nicht mehr stimmt.

## 5. Bedienung mit HDMI-CEC und Tastatur

Jede Ansicht hat genau ein fokussiertes Bedienelement. Die aktive Seite ist unabhängig davon. Die Uhr und der mintfarbene Unterstrich lösen keine Aktionen aus. Pfeiltasten, OK und Zurück reichen für alle Hauptwege.

| Bereich | Links / Rechts | Hoch / Runter | OK |
| --- | --- | --- | --- |
| Kopfzeile | Zwischen verfügbaren Menüpunkten und Symbolen wechseln | Hoch bleibt stehen, runter zur letzten Aktion des Titelbereichs | Seite oder Funktion öffnen |
| Titelbereich | Zwischen Hauptaktion und Details wechseln | Hoch zur aktiven Seite, runter zur letzten Karte der ersten sichtbaren Reihe | Wiedergabe starten oder Details öffnen |
| Medienreihe | Vorige oder nächste Karte wählen, bei Bedarf scrollen | In der Nachbarreihe die nächstgelegene Spalte wählen. Von der obersten Reihe hoch zur Hauptaktion | Details des markierten Titels öffnen |
| Player bei ausgeblendeter Leiste | Leiste zeigen, Zurück-/Vorspulen markieren; kein Sprung | Leiste zeigen, Kapitel +/− markieren, ohne Kapitel Pause/Fortsetzen; kein Sprung | Bedienleiste zeigen |
| Player bei sichtbarer Leiste | Button wählen; eine alte Spulvorschau dabei verwerfen | Nächstes/voriges Kapitel als Vorschau wählen, Loslassen springt | Markierte Aktion beginnen; Spul-/Kapitelaktion springt beim Loslassen |
| Dialog | Zwischen Aktionen wechseln | Nächsten verfügbaren Eintrag auswählen | Auswahl bestätigen |

- **Initialer Fokus** liegt wie im Bild auf „Fortsetzen“. Sind keine Medien vorhanden, erhält „Bibliothek aktualisieren“ den Fokus.
- **An Rändern** bleibt die Auswahl stehen. Nicht ungewollt vom letzten zum ersten Titel springen. Bei kürzeren Reihen auf die letzte vorhandene Karte begrenzen.
- **Zurück** schließt zuerst einen Dialog oder die Playerleiste, danach die aktuelle Ansicht. Beim Verlassen des Players den Fortschritt melden. Auf der Startseite zur Hauptaktion zurückkehren. Ein weiterer Druck dort beendet die App nicht.
- **Wiederherstellung** erfolgt über Reihen-ID, Medien-ID und Scrollposition. Wenn der Titel nach dem Abspielen aus „Weiterschauen“ verschwindet, die nächste vorhandene Karte oder die Hauptaktion wählen.
- **Tastaturtest** nutzt Pfeile, Enter für OK und Escape für Zurück. Menürichtungen, Links/Rechts und dedizierte Spultasten dürfen automatisch wiederholen; Player-Hoch/Runter, OK, Zurück, Play/Pause und Kapiteltasten wirken einmal je Druck. Keine Aktion setzt Maus, Touch oder Farbtasten voraus.

## 6. Weitere Ansichten und Sonderfälle

- **Filme und Serien** nutzen dieselbe Kopfzeile. In der Bibliothek sind Hochformatposter möglich. Bei Serien führt der Weg über Staffel und Episode zum Player.
- **Details** übernehmen Motiv, Verlauf und Typografie. Beschreibung, vollständiger Titel, Tonspur, Untertitel und „Von vorne starten“ ergänzen die Hauptaktion.
- **Wiedergabe** zeigt bei Bedienung eine abgedunkelte Leiste am unteren Rand mit Position, Dauer und Zeitleiste. Der erste Pfeildruck zeigt und fokussiert die passende Aktion ohne Sprung. Links/Rechts wählen Buttons; Hoch wählt das nächste, Runter das vorige Kapitel. Spulaktionen halten bewegt nur das animierte Ziel auf der Zeitleiste; erst Loslassen springt. Auch Kapitel werden erst beim Loslassen gewechselt. Kurze weiße Striche markieren bekannte Kapitel. Zurück oder horizontale Navigation verwirft eine offene Vorschau. Die Leiste bleibt während Vorschau und Vorbereitung sichtbar; der Streamwechsel zeigt das letzte Videobild statt des Menühintergrunds. Details unter [Spulen und Kapitel](docs/PLAYBACK_SEEKING.md). Nach etwa vier Sekunden ohne Eingabe ausblenden, bei Pause sichtbar lassen.
- **Einrichtung** zeigt pro Schritt eine klare Aufgabe, etwa Server auswählen oder Quick Connect bestätigen. Anmeldecode groß gruppieren und eine neue Anforderung nach Ablauf anbieten.
- **Laden** erhält bereits vorhandene Inhalte und zeigt für fehlende Bilder statische Platzhalter. Ein verspätet geladenes Bild darf den Fokus nicht versetzen.
- **Verbindungsfehler** zeigen „Server nicht erreichbar“ mit „Erneut versuchen“ und „Einstellungen“. Die gespeicherte Sitzung bleibt erhalten.
- **Leere Bibliothek** erklärt den Zustand in einem Satz. Keine unbedienbaren Filmkarten und keine erfundenen Serverinhalte anzeigen.

## 7. Umsetzung auf dem Raspberry Pi 4

1. **M0** bleibt eine Textdemo, die nativ auf dem Entwicklungs-Pi gebaut und über SSH getestet wird. Auswahl, Zurücknavigation und Wiedergabestatus als testbare Rust-Logik abbilden. Noch keine Grafikbibliothek hinzufügen. [Pi-Zugang, Testupdates und Versionspflege](docs/DEVELOPMENT.md) gehören zur Entwicklungsbasis; LXC-Tests sind verschoben.
2. **M1** mit Slint als erstem Kandidaten ein minimales Menü, den Fokusrahmen und den Wechsel zwischen Oberfläche und Vollbildvideo am eigenen Arbeitsplatzmonitor erproben. Grafikausgabe, Start der HDMI-/DRM-Sitzung aus dem SSH-Entwicklungsablauf und Decoder auf dem Pi prüfen. Die Darstellung bleibt unabhängig von der Jellyfin-API. Ein Monitor ohne CEC ersetzt die spätere TV-/Fernbedienungsabnahme nicht.
3. **Nach dem Grafiktest** Theme und Komponenten an einer lokalen Testansicht aufbauen. Erst danach die Oberflächendaten an die realen Bibliotheken anbinden. Direkte API-Aufrufe aus den UI-Komponenten vermeiden.
4. Vorschaubilder ungefähr in Zielgröße laden. Sichtbare Karten zuerst verarbeiten und höchstens die nächste Rasterzeile derselben Serverseite vorladen. Einen begrenzten Bildcache verwenden, dessen Speicherverbrauch am Pi gemessen wird.
5. Teure Vollbildunschärfe, dauernde Animationen und parallele Videovorschauen vermeiden. Beim Start eines Films große Hintergrundbilder freigeben. Fokuswechsel müssen auch bei ausstehendem Netzwerkzugriff funktionieren.

## 8. Visuelle Abnahme

Für den Vergleich mit der Vorlage die Uhrzeit im Testmodus auf 20:15 setzen und folgende fiktive Daten verwenden. Im Echtbetrieb gilt die lokale Systemzeit.

| Reihe | Testtitel von links nach rechts | Position |
| --- | --- | --- |
| Weiterschauen | Nordlicht · Tiefblau · Die letzte Kurve · Alpenflug | 72 % · 39 % · 89 % · 62 % |
| Neu hinzugefügt | Horizont · Nachtzug · Wildnis · Metropolis 2084 | Noch nicht gestartet |

„Nordlicht“ ist ein Science-Fiction-Film von 2026 mit 108 Minuten Laufzeit. Für die Testansicht genügen eigene Bilder oder Platzhalter. Die Vorlage enthält keine separaten Filmdateien oder Einzelmotive.

- [ ] Bei 1920 × 1080 und 1280 × 720 bleiben beide Reihen mit je vier Karten sowie alle Fokusrahmen vollständig sichtbar.
- [ ] „Startseite“ bleibt unterstrichen, während „Fortsetzen“ den einzigen weißen Fokusrahmen trägt.
- [ ] Von „Fortsetzen“ aus führt Runter → Rechts → OK zu „Tiefblau“. Zurück markiert wieder „Tiefblau“. Runter führt zu „Nachtzug“.
- [ ] Für eine fünfte Karte scrollt nur die betroffene Reihe. Nach Rückkehr aus den Details bleibt die Karte sichtbar.
- [ ] Eine fehlende Grafik, ein langer deutscher Titel, unbekannte Dauer und eine leere Reihe verursachen weder Überlappungen noch verlorenen Fokus.
- [ ] Helle und dunkle Motive bleiben aus Sitzentfernung lesbar. Die Navigation funktioniert vollständig mit der TV-Fernbedienung.
- [ ] Testbilder und Testergebnisse mit Auflösung, Gerät, tatsächlich laufender Projektversion und Git-/Quellstand dokumentieren; Ergebnis in Timeline.md referenzieren. Ungeprüfte Hardwarefälle offen lassen.
- [ ] Auf dem physischen Arbeitsplatzmonitor Bild und Bedienung prüfen; Ton und CEC-Fähigkeit separat erfassen. SSH-Dienststatus allein gilt nicht als visuelle Abnahme. Später in der Diagnose-/Infoansicht `JellyBox – Version <Projektversion>` aus derselben eingebetteten Versionskonstante wie Versionsabfrage und Startprotokoll anzeigen. Quelle ist [version.md](version.md), Cargo übernimmt den Wert beim Build. Die Anzeige am Gerät mit dem tatsächlich gebauten Stand vergleichen.

## 9. Arbeitsauftrag für Codex nach dem Grafiktest

```text
Lies AGENTS.md, version.md, ROADMAP.md, README.md, DESIGNGUIDE.md,
docs/DEVELOPMENT.md und Timeline.md
und betrachte assets/jellybox-ui.png. Baue und teste auf dem bestätigten Pi.
Prüfe, welche Grafiklösung in M1 bestätigt wurde. Implementiere darin
die Startseite mit separaten Komponenten und den lokalen Testdaten
aus Abschnitt 8. Halte den Zustand der aktiven Seite getrennt vom
Tastenfokus. Verwende die bestehende Aktionslogik und ergänze Tests
für Fokuswechsel, kurze und leere Reihen sowie Rückkehr aus Details.
Vergleiche Screenshots in 1080p und 720p mit der Referenz, sofern die
Umgebung das erlaubt. Dokumentiere Abweichungen und offene Hardwaretests.
Implementiere oder integriere keine MakerLab-InfoBox-Funktionen, Profile,
Serveranbindungen oder Variantenumschalter. Die Variante bleibt ein
unverbindlicher Ausblick außerhalb des Projekts JellyBox.
```

## 10. PowerManager · geplante Einstellungen und Statusanzeigen

**Planungsstand · noch nicht implementiert.** Die folgenden Ansichten ergänzen später die Einstellungen. Die Startseitenvorlage und die Vorgaben für M0 bleiben erhalten. Fachliche Regeln und Freigaben stehen im [PowerManager-Konzept](docs/POWER_MANAGER.md), Geräteprüfungen in [HDMI-CEC](docs/HDMI_CEC.md) und [Tasmota-Integration](docs/TASMOTA_INTEGRATION.md).

### Einstellungsseiten

Unter „Einstellungen → Strom und Betriebszeiten“ eine Liste mit großen beschrifteten Einträgen vorsehen. Pfeile, OK und Zurück reichen für alle Funktionen; der weiße Fokusrahmen bleibt das einzige Fokusmerkmal. Änderungen erst über „Speichern“ übernehmen, beim Zurückgehen ungespeicherte Änderungen bestätigen lassen.

| Seite | Geplanter Inhalt und Bedienung |
| --- | --- |
| Betriebsmodus | Always On als JellyBox-Standard, TV Standby und Full Shutdown mit verständlicher Wirkung auf TV, Pi und Hintergrunddienste. Full Shutdown bis zur externen Hardwareabnahme gesperrt; fehlende Voraussetzung mit Text erklären. Keine InfoBox-Integration oder Variantenwahl. |
| Wochenzeitplan | Für Montag bis Sonntag mehrere Zeitfenster bearbeiten, Tage kopieren, Wochenenden separat wählen, Ausnahmen und Schließzeiten verwalten. Stunden/Minuten mit Pfeilen ändern; Datum und Zeitzone anzeigen. Vorschau der nächsten sieben Tage samt nächsten Schaltzeiten und Regelquelle. |
| Ausnahmen und Verlängerung | Feiertage, Ferien, Schließzeiten, Sonderveranstaltungen und einmalige Ausnahmen mit Datum und Endzeit. Zeitlich begrenztes manuelles Ein/Aus und „Heute länger eingeschaltet lassen“ mit sichtbarem Ablauf. Konflikte vor dem Speichern erklären. |
| TV und HDMI-CEC | Erkanntes Gerät, gewünschte Quelle, gemeldeter TV-Zustand, letzter Kontakt und Testaktionen „TV einschalten“, „HDMI-Eingang wählen“, „TV-Standby“. Vor dem Standby-Test auf das Erlöschen des Bildes hinweisen; Rückkehr über Fernbedienung oder Tastatur erklären. |
| Wartung und Neustart | Wartungsmodus mit sichtbarem Endzeitpunkt, geplante Neustarts und Systemstart-Vorlaufzeit. Wartung hält den Pi für Updates, Synchronisation und Fernwartung an. Neustarts und manuelles Herunterfahren während der Wiedergabe bestätigen und Position sichern. |
| Externe Stromsteuerung | Optionale Tasmota-Verbindung, Transport HTTP/MQTT, Gerätezuordnung, Fähigkeiten, Erreichbarkeit, bestätigter Relaiszustand und externer Wiederanlauf. Zugangsdaten verdeckt bearbeiten und außerhalb des Repositories speichern. Keine direkte „Steckdose aus“-Aktion für den laufenden Pi anbieten. |
| Energie und Diagnose | Aktuelle Watt, kWh für Tag/Monat/Jahr, Betriebsstunden mit Messbereich und Datenqualität. Ohne Messhardware „Nicht verfügbar“ anzeigen. Letzte Schaltvorgänge, ausstehender Jellyfin-Abgleich und Fehler mit Zeitstempel anzeigen; bereinigten Diagnoseexport vorsehen. |

In Always On einen gespeicherten Wochenplan als „In diesem Modus inaktiv“ kennzeichnen. Ein Wechsel zu TV Standby zeigt vor dem Speichern die nächste Abschaltung. Ein neuer Full-Shutdown-Modus darf keinen sofortigen Shutdown auslösen; die erste geplante Aktion muss sichtbar bestätigt werden.

### Status und Abschaltwarnung

Im Einstellungsbereich eine ruhige Statuszeile vorsehen, beispielsweise „TV Standby · Fernseher an · heute bis 23:00 Uhr“. Sollzustand und gemeldeten Istzustand getrennt anzeigen. „Unbekannt“, „Nicht erreichbar“ und „Nicht unterstützt“ dürfen weder als „Aus“ noch als 0 W erscheinen. Farbe immer durch Text oder Symbol ergänzen. Keine dauerhafte Statusüberlagerung über Filmen.

Bei laufender Wiedergabe vor einer automatischen Abschaltung einen lesbaren Dialog über dem Video zeigen: „Der Fernseher wechselt um 23:00 Uhr in Standby.“ Bei Full Shutdown zusätzlich das Herunterfahren der Box nennen. Verbleibende Zeit sowie „30 Minuten länger“, „Heute länger …“ und „Jetzt beenden“ anbieten. Initialer Fokus liegt auf „30 Minuten länger“. Zurück blendet die Warnung aus, verlängert aber nicht; ein verbleibender Hinweis zeigt den Termin. Ohne Eingabe erfolgt nach Ablauf der konfigurierten Warnzeit die angekündigte Aktion. Verlängern verwirft den bisherigen Abschaltauftrag und aktualisiert die Statuszeit sofort.

Während „Wiedergabeposition wird gespeichert“ neue Filmstarts sperren. Bei Fehlern vor dem OS-Shutdown wieder eine bedienbare Ansicht mit „Abschaltung abgebrochen, Stromversorgung bleibt an“ zeigen. Einen nicht bestätigten CEC-Standby als solchen benennen. Nach erteiltem OS-Shutdown kann die TV-Oberfläche keine Rückmeldung mehr garantieren; die externe Steuerung muss den weiteren Status separat erfassen.

### Geplante visuelle Abnahme

- [ ] Alle Seiten bei 1080p und 720p vollständig mit CEC-Fernbedienung und Tastatur bedienen; lange deutsche Texte, Fokus und Zurücknavigation prüfen.
- [ ] Always On, inaktiven Plan, Wochenendregel und mehrere Tagesfenster klar erkennen; Vorschau einschließlich Sommer-/Winterzeitwechsel prüfen.
- [ ] Warnung bei laufendem Film anzeigen, verlängern und erneut warnen; Fokus bleibt erhalten, kein alter Abschaltauftrag wird ausgeführt.
- [ ] Fehlenden CEC-Status, fehlende Messhardware, Serverausfall und gesperrten Full Shutdown verständlich darstellen.
- [ ] Geplanten und gemeldeten Zustand unterscheiden; gespeicherte Position und ausstehenden Jellyfin-Abgleich sichtbar machen.
- [ ] Screenshots und Nutzerabnahme später mit Git-Stand, Auflösung und Geräten im Testprotokoll erfassen. Sämtliche PowerManager-Hardware- und UI-Abnahmen sind derzeit offen.

Für eine mögliche zukünftige MakerLab-InfoBox wäre eine zentrale Verwaltungsoberfläche mit Raum-/Gerätegruppen, Zeitplanquelle, letztem Kontakt und Energieübersicht denkbar. Dies ist nur ein Variantenentwurf außerhalb des Projekts; weder diese Oberfläche noch ein InfoBox-Profil oder seine Integration wird in JellyBox umgesetzt oder abgenommen.

## Bildlaufanzeige

Lange Inhalte erhalten eine passive Bildlaufleiste rechts. Verhalten, Grenzen und
freigegebener Entwurf: [Bildlaufleisten](docs/SCROLLBARS.md).

## Einstellungsstruktur

Die freigegebene Kategorieübersicht und die aktuellen Rückwege stehen unter
[Einstellungen](docs/SETTINGS_MENU.md). Sie ersetzt das frühere flache Einstellungsmenü.

## Einheitliche Hauptmenü-Icons

Alle sieben Hauptmenüeinträge zeigen vor ihrem Text ein weißes Liniensymbol.
Bei Mintfokus werden Symbol und Schrift dunkelblau. Jede Kopfzeile verwendet
dieselbe BrandHeader-Komponente und dieselben originalen SVGs in
[assets/icons](assets/icons). Gemeinsames Raster: 24×24, Strichstärke 1,8,
abgerundete Enden und Verbindungen; keine Emoji oder Systemschriftzeichen.

| Menü | Symbol | Ressource |
| --- | --- | --- |
| Startseite | Haus | [home.svg](assets/icons/home.svg) |
| Filme | Filmstreifen | [movies.svg](assets/icons/movies.svg) |
| Sammlungen | Gestapelte Karten | [collections.svg](assets/icons/collections.svg) |
| Serien | TV/Episoden | [series.svg](assets/icons/series.svg) |
| Suche | Lupe | [search.svg](assets/icons/search.svg) |
| Einstellungen | Zahnrad | [settings.svg](assets/icons/settings.svg) |
| Ausschalten | Ein/Aus | [power.svg](assets/icons/power.svg) |

Die sieben Textlabels bleiben lesbar. Die Icons ändern keine Navigation oder
Abschaltberechtigung. Kopfzeile und Ressourcen sind native Build-Abhängigkeiten.
