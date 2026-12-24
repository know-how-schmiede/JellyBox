# Bibliotheksansichten und Anzeigeeinstellungen

Aktuelle Projektversion: [version.md](../version.md). Gestaltung: [Designguide](../DESIGNGUIDE.md), Vorlage: [JellyBox-Entwurf](../assets/jellybox-ui.png). Prüfungen: [Prüfplan](TEST_PLAN.md#38-bibliotheksansichten-und-einstellungen).

## Ansichten

Unter **Einstellungen → Darstellung und Bibliothek** stehen drei Ansichten zur Verfügung:

| Auswahl | Darstellung |
| --- | --- |
| Liste | Sieben sichtbare Titelzeilen mit Jahr und Laufzeit, ohne Bildanfragen |
| Poster | Hochformatbilder mit Titel darunter; Bild bleibt proportional |
| Posterkarten | Querformatkarten nach der Vorlage, Titel über dunklem Verlauf und mintfarbener Fortschrittsbalken |

Standard sind Posterkarten mit vier Elementen pro Zeile und 25 Titeln pro Seite. Für beide Bildansichten können 2 bis 10 Elemente pro Zeile gewählt werden. Die Einstellung bleibt beim Wechsel zur Liste erhalten. Sehr große Poster werden in der Höhe begrenzt und innerhalb ihrer Spalte zentriert. Die Reihenanzahl passt sich der Kartengröße an; nur der sichtbare Ausschnitt wird als Bildmodell aufgebaut. Der Fokus scrollt mit, auch bei einer unvollständigen letzten Reihe.

Poster und Karten haben abgerundete Bildecken mit geometrischen Masken; der weiße Fokusrahmen liegt über dem Bild. Fehlende oder nicht ladbare Bilder zeigen eine neutrale Fläche und den Titel. Die App verwendet echte Jellyfin-Bilder: Hochformat bevorzugt Primary, Karten Thumb, danach Backdrop, danach Primary. Ein Kartenbild darf den Ausschnitt füllen; Hochformatposter verwenden proportional eingepasste Bilder. Die Videodarstellung ist davon unabhängig.

## Einstellungen und Hilfe

Die neue [Kopfzeile und Serververwaltung](SERVER_NAVIGATION.md) ergänzt die bisherigen
Ansichten. Hoch aus der ersten Reihe führt zu den Titelaktionen; nochmals Hoch führt zur Menüzeile; Einstellungen sind
dort direkt erreichbar. Die Serververwaltung bietet manuelle Adresse, Suche und
Quick Connect. Auswahl, Seitenmenge und Bildlimits dieser Anleitung bleiben erhalten.

Einstellungen sind über die obere Menüzeile, in den Bibliotheken, auf der Verbindungsseite, unterhalb der Filmliste und im lokalen Menü erreichbar. Im Raster führt Hoch aus der ersten Reihe über die Titelaktionen zur Menüzeile. Links/Rechts ändern Einstellungswerte, OK schaltet zur nächsten Auswahl. **Speichern** übernimmt die Auswahl, **Verwerfen** oder Zurück erhält den bisherigen Stand. Hilfe und Bedienung öffnet eine eigene Seite, ohne einen Entwurf zu verlieren. Die normalen Menüs, Bestätigung und Playerleiste zeigen keine Tastenlegenden mehr.

Die Auswahl **Filme pro Seite** bietet 25, 50, 100 und 200. Sie bestimmt das tatsächliche Jellyfin-Abfragelimit und gilt auch für Ordner, Serien und Episoden. Weitere/Vorherige Titel wechseln die Serverseite; im sichtbaren Raster scrollt der Fokus innerhalb derselben Seite. Beim Ändern der Seitengröße richtet JellyBox die Serverseite am bisher ausgewählten Titel aus. Zurück aus Details erhält Seite und Fokus.

Einstellungen liegen als `ui-settings.json` neben der privaten Sitzungsdatei beziehungsweise im Benutzer-State-Verzeichnis. Die Datei enthält ausschließlich Ansicht, Spaltenzahl, Seitengröße und Schema. Sie wird atomar mit Modus 0600 geschrieben, gehört nicht in Git und bleibt bei Updates erhalten. Fehlende Dateien verwenden Standards; ungültige Dateien werden nicht ungefragt überschrieben und zeigen einen Hinweis in Einstellungen. Ein fehlgeschlagenes Speichern lässt die bisherige Auswahl aktiv.

## Bildladen auf dem Pi

Ein einzelner abbrechbarer Hintergrundarbeiter lädt zuerst sichtbare Bilder und anschließend höchstens die nächste Rasterzeile derselben Serverseite (maximal zehn zusätzliche Bilder). Bildanfragen bleiben beim angemeldeten Server, verwenden dessen Headeranmeldung und folgen keinen Weiterleitungen. Keine Sitzung oder Bilddatei wird in den Quellstand geschrieben.

Anfragen sind auf maximal 512 Pixel Breite bei Karten beziehungsweise 384 bei Postern begrenzt; der Decoder akzeptiert höchstens 512 × 768 Pixel, 2 MiB übertragene PNG-Daten und ein Decoderbudget von 4 MiB. Der Speicher-Cache enthält höchstens 64 Bilder beziehungsweise 32 MiB RGBA-Daten; die Übergabe aus dem Arbeiter ist ebenfalls begrenzt. Beim Verlassen einer Seite werden ausstehende Aufträge abgebrochen, vor der Wiedergabe wird der Cache freigegeben. Eine Serverseite mit 200 Titeln lädt damit keine 200 Bilder gleichzeitig.

## Abnahme

Native Tests, 34 unabhängige Softwarebilder bei 1080p/720p und der echte KMS-Menüpfad sind bestanden und im Prüfplan getrennt dokumentiert. Der geprüfte Stand ist auf dem Pi aktiviert; die vorherige Installation bleibt erhalten. Der Nutzer hat die Funktion einschließlich Neustart bestätigt; Nachweis im Prüfplan. CEC ist als eigener Folgeauftrag wieder aufgenommen. Aus der bisherigen künstlichen Testeingabe folgt keine Fernbedienungsabnahme.

## Titelbereich

Der ausgewählte Titel ersetzt die Überschrift über dem Raster; der Bibliothekspfad bleibt darüber. Lange Namen werden vor dem Seitenzähler gekürzt. Jahr, bis zu drei Genres, Altersfreigabe und Dauer stehen darunter; fehlende Angaben entfallen. Abspielen startet von vorne, Fortsetzen erscheint bei gespeicherter Position, Details öffnet die eigene Titelseite. Die Aktionen sind mit Hoch aus der ersten Reihe erreichbar; Runter oder Zurück kehrt zur Karte zurück. Der Wiedergabestart lädt aktuelle Titeldaten einschließlich Kapitel im Hintergrund. Ordner haben keine Wiedergabeaktionen.

## Titeldetails

Details ist eine eigene Seite mit Poster links und Titel, Jahr, Genre/Altersfreigabe, Laufzeit und Beschreibung rechts. Lange Beschreibungen werden über Beschreibung weiter vollständig seitenweise lesbar. Fehlende Poster und Beschreibungen erhalten einen Hinweis. Dauer und gespeicherte Position bleiben sichtbar. Abspielen/Fortsetzen und Zurück zur Titelliste erhalten die bisherige Funktion; Zurück stellt die geladene Seite und Auswahl ohne neue Listenabfrage wieder her. Ein neuer Wiedergabestand wird dabei in die geladene Liste übernommen. Besetzung und Mitwirkende sind nicht enthalten.

Das Vorladen löst keinen zusätzlichen Bibliotheks-/Seitenabruf aus. Sichtbare Bilder stehen vor den vorzuladenden Bildern in der Warteschlange. Listenansicht, leere Listen und das Seitenende erzeugen keine unnötigen Bildanfragen; Abbruch, Cache- und Decoderlimits bleiben erhalten. Die wahrgenommene Scrollflüssigkeit benötigt den anschließenden TV-Test mit echtem Server.

## Pi und System

Einstellungen → Pi und System zeigt Modell, Betriebssystem, Kernel/Architektur, Temperatur, gesamten/genutzten/verfügbaren RAM, gesamten/freien Platz im Root-Dateisystem, SD-Rohkapazität und Betriebszeit. OS-sichtbares RAM und nomineller Arbeitsspeicher sind zu unterscheiden. SD-Rohkapazität und freier Dateisystemplatz sind verschiedene Werte; bei Start von USB kann das Root-Dateisystem auf einem anderen Laufwerk liegen. Nicht lesbare Daten erscheinen als Nicht verfügbar.

Die Werte werden auf der geöffneten Seite alle fünf Sekunden im Hintergrund gelesen. Aktualisieren fordert eine neue Messung an. Es werden ausschließlich lokale Systemdateien und Dateisystemstatistik gelesen; keine sudo-Aufrufe, Seriennummern, Zugangsdaten oder Netzwerkübertragung. Zurück erhält den Einstellungsentwurf. Die bestehende Fußzeile zeigt die eingebettete App-Version.

## Startseite

Die Startseite ergänzt drei getrennt konfigurierbare Filmrubriken; Bibliotheken
bleiben über die untere Aktion erreichbar. Bedienung und Grenzen stehen unter
[Startseite und Filmrubriken](HOME_SCREEN.md).

## Bildlaufanzeige

Lange Inhalte erhalten eine passive Bildlaufleiste rechts. Verhalten, Grenzen und
freigegebener Entwurf: [Bildlaufleisten](SCROLLBARS.md).

## Einstellungsstruktur

Die freigegebene Kategorieübersicht und die aktuellen Rückwege stehen unter
[Einstellungen](SETTINGS_MENU.md). Sie ersetzt das frühere flache Einstellungsmenü.

## Geteilte Serienübersicht

Eine ausgewählte Serie öffnet ihre eigene Übersicht: links Staffeln bis zur
Bildschirmmitte, rechts Serienbild, verfügbare Metadaten und Beschreibung.
OK auf einer Staffel öffnet Episoden; es beginnt keine Wiedergabe. Zurück aus
den Episoden stellt die Staffel und den Ausschnitt wieder her. Zurück aus der
Serienübersicht stellt die vorherige Serienliste und Auswahl wieder her.

Sechs Staffeln sind gleichzeitig sichtbar; längere Listen scrollen mit einer
passiven Anzeige und laden bei Bedarf weitere 25 Staffeln je Seite. Bei langen
Beschreibungen wechselt Rechts zur Aktion „Beschreibung weiter“, Links zur
Staffelliste. Fehlende Bilder/Angaben erhalten lesbare Ersatzflächen, eine
leere Staffelübersicht behält ihren Rückweg. Fehler können erneut versucht oder
verlassen werden; nach dem Verlassen werden verspätete Serienantworten ignoriert.
Diese feste Zweiteilung bleibt unabhängig vom allgemeinen Bibliotheksraster.

## Eigene Darstellung je Hauptbereich

„Einstellungen → Darstellung und Bibliothek → Bereich“ wählt Filme, Sammlungen
oder Serien. Ansicht, Kacheln pro Zeile und Titel pro Seite werden für jeden
Bereich separat gespeichert und gelten auch in dessen Unterordnern. Suche und
über die allgemeine Bibliothekenliste geöffnete Ordner verwenden die Filmauswahl.
Startseite, vollständige Startrubriken und geteilte Serienübersicht behalten ihre
eigenen Karten-/Listenlayouts; vollständige Startrubriken nutzen die Filmseitengröße.

Der Bereichswechsel erhält alle Entwürfe. Speichern schreibt die drei Pakete
gemeinsam atomar; Verwerfen und Zurück übernehmen keines. Eine bisherige gemeinsame
Konfiguration initialisiert alle drei Bereiche mit ihren vorhandenen Werten.
Startseitenzahlen und Sitzungen bleiben erhalten. Die bisherigen gemeinsamen
JSON-Felder bleiben als Migrationsbasis bestehen; `scopes` speichert die drei
Pakete in der Reihenfolge Filme/Sammlungen/Serien. Ältere Programmstände kennen
dieses neue Feld nicht und melden bei Rückkehr ihren Standard statt die neue
Datei falsch auszuwerten. Vor einer solchen Rückkehr die lokale Einstellungsdatei
sichern. Die Migration ändert keine vorhandene Installation durch einen Build.
