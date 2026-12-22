# HDMI-CEC · TV-Steuerung und Fernbedienung

Aktuelle Projektversion: [version.md](../version.md) · Meilensteine: [ROADMAP.md](../ROADMAP.md#powermanager)

**Stand: M1-Fernbedienungseingabe und begrenzte Quellenanmeldung implementiert; Nutzer bestätigt die selbstständig funktionierende Fernsteuerung erst nach Umbau und Einspielen von 0.1.20; zuvor funktionierte sie nicht. Der Folge-Kandidat ist nativ sowie mit automatischer und expliziter Quellenanmeldung am TV geprüft und aktiviert. Allgemeine automatische TV-Steuerung bleibt Konzept.** Dieses Dokument ergänzt den [PowerManager](POWER_MANAGER.md). JellyBox bleibt ein Jellyfin-Client mit Always On als Standard. Raspberry Pi 4 Model B mit 2 GB RAM und Raspberry Pi OS Lite 64 Bit bleiben die Referenz.

## 1. Aufgaben und Grenzen

Der geplante `CecController` weckt den Fernseher, aktiviert die eigene HDMI-Quelle, fordert Standby an und erfasst verfügbare Zustandsmeldungen. Derselbe CEC-Adapter liefert die Fernbedienungsaktionen für `input`. Ein erfolgreicher Sendeaufruf beweist weder einen eingeschalteten Fernseher noch den tatsächlich gewählten Eingang.

| Vorgang | Geplantes Verhalten |
| --- | --- |
| Anwendungsaktivierung | TV wecken, Bereitschaft prüfen, eigene HDMI-Quelle auswählen; Mediathek anzeigen, keinen Film automatisch starten |
| TV Standby | Zum Planende Wiedergabe geordnet beenden, TV-Standby anfordern; Pi und Hintergrunddienste laufen weiter |
| Full Shutdown | Bestätigtes TV-Standby ist eine Voraussetzung vor dem OS-Auftrag; der vollständige Pi-Halt benötigt einen separaten externen Nachweis |
| Manuelles TV-Aus | Respektieren; keine wiederholten Wake-Befehle gegen die Fernbedienung. Nächste Aktivierung gemäß gültiger manueller Freigabe oder neuem Betriebsfenster |
| Fehlendes CEC | Zustand verständlich melden, USB-Tastatur und manuelle TV-Bedienung ermöglichen; automatische TV-Funktionen als nicht verfügbar kennzeichnen |

CEC benötigt eine geeignete HDMI-Verbindung und aktivierte Unterstützung am Fernseher. Die Linux-API stellt Adapter, Adressen, Empfang und Versand bereit; die Auswahl und Kompatibilität des konkreten Geräts bleiben nachzuweisen. Siehe [Linux-CEC-API](https://docs.kernel.org/userspace-api/media/cec/cec-api.html).

## 2. Gemeinsamer Gerätezugriff

```mermaid
flowchart LR
    PM["PowerManager"] --> CC["CecController"]
    CC --> AD["Ein gemeinsamer CEC-Adapter"]
    TV["TV und CEC-Bus"] <--> AD
    AD --> IN["input: vereinheitlichte Aktionen"]
    IN --> UI["TV-Oberfläche"]
    AD --> ST["Status, Gerätewechsel und Fehler"]
    ST --> CC
```

Nur ein Adapter koordiniert CEC-Zugriff und Gerätezuordnung. Direkte Linux-CEC-API und [libCEC](https://github.com/Pulse-Eight/libcec) sind Prüfkandidaten; noch keine Bibliothek ist festgelegt. Diagnosetools laufen beim Hardwaretest getrennt vom produktiven Adapter. Simulationen mit `SimulatedCecController` laufen ebenfalls auf dem [Entwicklungs-Pi](DEVELOPMENT.md); Windows-/LXC-Laufzeittests sind verschoben. Der Arbeitsplatzmonitor wird auf CEC-Unterstützung geprüft; fehlt sie, bleiben TV-/CEC-Tests bis zum geeigneten Gerät offen.

Fernbedienungsnachrichten werden in `Up`, `Down`, `Left`, `Right`, `Select`, `Back` und `PlayPause` übersetzt. Gelangen dieselben Tasten zusätzlich über Linux-Eingabeereignisse zur Anwendung, genau einen Pfad aktivieren. Richtungstasten dürfen wiederholen; OK und Play/Pause lösen pro Druck nur einmal aus. Der Kernel kann CEC-Eingaben über seine Fernbedienungsintegration weiterreichen; die tatsächliche Treiberkonfiguration muss geprüft werden. Siehe [CEC-Kerneltreiber](https://docs.kernel.org/driver-api/media/cec-core.html).

Statuswerte unterscheiden `On`, `Standby`, Übergang, `Unknown`, `Unavailable` und `Unsupported`. Letzte Beobachtung und Alter mitspeichern; fehlende oder alte Meldungen nie als Standby auswerten. Nach Kabel-/Portwechsel Gerätezuordnung und eigene physische Adresse neu ermitteln. Die eigene CEC-Adresse ist keine fest zu ratende TV-Portnummer.

## 3. Aktivierung, Fristen und Fehler

```mermaid
flowchart TD
    A["Anzeige gewünscht"] --> B["Adapter und Zuordnung prüfen"]
    B --> C{"CEC verfügbar?"}
    C -->|Nein| E["Fehlerstatus und manuelle Bedienung"]
    C -->|Ja| D["TV wecken; Bereitschaft prüfen"]
    D --> F["Eigene HDMI-Quelle auswählen"]
    F --> G{"TV und Quelle frisch bestätigt?"}
    G -->|Ja| H["Mediathek anzeigen"]
    G -->|Nein| I["Begrenzt wiederholen; danach Fehlerstatus"]
```

Wake, Quellenwahl und Standby haben getrennte Fristen und begrenzte Wiederholungen mit Abstand. Währenddessen bleiben UI und Eingabe bedienbar. Abbruch, Wartung oder neue Planrevision entwerten alte Aktionen. Keine unbegrenzte Busabfrage und keine Relaiszyklen zur Fehlerbehebung. Bei fehlender belastbarer Quellenmeldung bleibt die automatische Quellenprüfung offen; erfolgreiche manuelle Sichtprüfung ersetzt keine spätere maschinelle Beobachtung.

Vor TV-Standby Wiedergabeposition sichern und Player beenden. Ohne Standby-Bestätigung bleibt bei TV Standby der Pi aktiv mit Fehlerstatus; bei Full Shutdown wird vor dem OS-Auftrag abgebrochen. Fehler nach bereits erteiltem OS-Shutdown werden extern erfasst. CEC ist niemals der Haltkanal des Pi.

## 4. Konfigurationsentwurf und Hardwareaufnahme

Nur ein geplantes Teilstück der späteren TOML-Konfiguration, keine ausführbare Geräteinstallation:

```toml
[cec]
enabled = true
select_source_on_activation = true
respect_manual_standby = true
wake_timeout_seconds = 20
source_timeout_seconds = 10
standby_timeout_seconds = 20
max_attempts = 2
```

Fristen sind Startwerte für P2 und anhand der Geräte zu bestätigen. Vor Umsetzung TV-Modell/Firmware, HDMI-Port, Micro-HDMI-Kabel, eventuelle Receiver/Switches, OS/Kernel, Grafiktreiber, verfügbare Adapter und Zugriffsrechte protokollieren. Kein CEC-Gerätepfad wird pauschal vorgegeben. Rechte auf den nötigen Gerätezugriff begrenzen, keinen Root-Betrieb der gesamten Anwendung voraussetzen.

## 5. Geplante Tests und Abnahme

**Prüfstände unterscheiden:** Der Nutzer bestätigt die selbstständig funktionierende Fernsteuerung erst nach Umbau und Einspielen von 0.1.20; zuvor funktionierte sie nicht. Die vollständigen Serien und PowerManager-Tests bleiben offen; konkrete Ergebnisse stehen im Prüfplan. Mit [PM06–PM08](POWER_MANAGER.md#9-testfälle-und-abnahmekriterien), H2/H3 aus der README und dem [Prüfprotokoll](TEST_PLAN.md) zusammen ausführen.

| ID | Versuch | Erfolgskriterium |
| --- | --- | --- |
| CEC01 | Kaltstart sowie TV aus Standby wecken | TV-Zustand und tatsächlicher Eingang belegt; Boot-/Wake-Dauer erfasst |
| CEC02 | TV Standby zum Planende | Position gesichert, Wiedergabe beendet, TV-Standby bestätigt; Pi weiter erreichbar |
| CEC03 | Pfeile, OK, Zurück, Play/Pause; Richtung halten | Keine doppelten Aktionen, korrekte Wiederholungen; fehlende Sondertasten blockieren keinen Hauptweg |
| CEC04 | Manuell TV ausschalten, Eingang wechseln, Dienst neu starten | Kein Einschaltkampf; Status korrekt; keine ungefragte wiederholte Quellenübernahme |
| CEC05 | CEC deaktivieren, Kabel abziehen, Antworten verzögern | Begrenzte Wartezeit, Status Unknown/Unavailable, USB-Bedienung erhalten |
| CEC06 | Portwechsel und vorhandenen HDMI-Zwischenweg prüfen | Zuordnung neu ermittelt; Wiederkehr funktioniert ohne alte Adressen |
| CEC07 | Standby-/Quellenmeldung fehlt oder ist veraltet | Kein erfundener Erfolg; Full Shutdown vor OS-Auftrag blockiert |

## 6. Offene Entscheidungen und Referenzen

P2 klärt Adapterwahl, Eingabepfad, TV-Verhalten und belastbare Statusmeldungen. Ein Gerät ohne benötigte Rückmeldungen erhält keine Full-Shutdown-Freigabe. Die [TV-Einstellungen im Designguide](../DESIGNGUIDE.md#10-powermanager--geplante-einstellungen-und-statusanzeigen) erklären Testaktionen und Bildausfall vor Standby.

Technische Primärquellen wurden am 19.12.2026 geprüft. Die Links beschreiben Schnittstellen und Kandidaten; sie sind kein Nachweis für das Referenzgerät. Vor Implementierung Versionen erneut prüfen.

## 7. Implementierter M1-Eingabepfad

Für die erste Fernbedienungsbedienung ist der Kernel-RC-Pfad gewählt: `cec-ctl` meldet den zum aktiven DRM-Anschluss gehörenden Adapter als JellyBox-Wiedergabegerät mit RC-Passthrough an. Der [Linux-Adapter](../src/gui/cec.rs) öffnet genau dessen evdev-Gerät exklusiv. Die [portable Tastenlogik](../src/cec_input.rs) entprellt OK/Zurück/Play-Pause bis zum Loslassen, erlaubt Richtungswiederholungen und ignoriert Power-/Lautstärketasten. USB bleibt parallel nutzbar; CEC-Nachrichten werden nicht zusätzlich als Rohpakete in Aktionen übersetzt.

Einrichtung und spätere Suche erfolgen mit begrenzten Hilfsaufrufen in einem Hintergrundthread; Abbruch beim App-Ende beendet einen laufenden Helfer. Fehlende Werkzeuge, Geräte, Rechte oder Adressen werden als fehlende CEC-Eingabe protokolliert. Eine bereits anderweitig konfigurierte CEC-Schnittstelle wird nicht übernommen. Das ist die Eingabestufe für H2/CEC03, keine Umsetzung von P2: Allgemeine TV-Zustandsführung, automatische Quellensteuerung, Wake/Standby, Zeitpläne und Full Shutdown bleiben gesondert offen. Die für den bestätigten Tasteneingabepfad notwendige einmalige Quellenanmeldung ist unten beschrieben. Gerätebeobachtung und konkrete Prüfergebnisse stehen im [Prüfplan](TEST_PLAN.md#31-cec-fernbedienungseingabe).


## 8. Begrenzte Quellenanmeldung für Fernbedienungstasten

Zusätzlich gelten die verbindlichen [Zuverlässigkeitskriterien](RELIABILITY.md#cec-und-fernbedienung).
Das aktuelle einmalige Startfenster ist keine vollständige Wiederherstellung
nach beliebig später TV-Rückkehr. Noch offene Fortsetzungs- und Fehlerfälle stehen
im [Zuverlässigkeitsprüfstand](TEST_PLAN.md#44-zuverlässigkeit-und-wiederherstellung).

**Erneute Nutzermeldung vom 22.12.2026:** Auf der laufenden Version 0.1.20
kommt nach TV-Standby, Einschalten und manueller Auswahl von HDMI1 keine Taste
mehr an. JellyBox zeigt die Sammlung Serien; auch Zurück zur Startseite ist
nicht bedienbar. Die vorherige positive Beobachtung ist kein Nachweis einer
zuverlässigen Wiederverbindung nach Standby. Diese Fehlerklärung hat vor der
weiteren Spulabnahme Vorrang.

[Diagnose und offener Nachweis](TEST_PLAN.md#43-cec-tastenausfall-nach-tv-standby).

**Korrektur der Nutzerabnahme vom 22.12.2026:** Die Fernsteuerung funktionierte
erst nach Umbau und Einspielen von 0.1.20 von allein; zuvor funktionierte sie
nicht. Frühere Zuordnungen zu 0.1.16/0.1.17 sind durch diese Rückmeldung berichtigt.
Die damaligen maschinellen Diagnose- und Quellenmeldungen bleiben historische
Nachweise, keine frühere physische Nutzerabnahme. Vollständige CEC-/P2-Serien
bleiben offen. Die neuen Spul-/Kapiteltasten benötigen eine eigene
[Prüfung](TEST_PLAN.md#42-spulen-und-jellyfin-kapitel).

Am eingeschalteten TV zeigte der Pi ein Bild und war als JellyBox-Wiedergabegerät mit Kernel-RC-Passthrough registriert, erhielt aber keine Fernbedienungstasten. Der TV beantwortete Zustandsabfragen und meldete zunächst sich selbst als aktive CEC-Quelle. Nach einer einmaligen Active-Source-Meldung mit der frisch ermittelten eigenen physischen Adresse wurden Pfeil-, Select- und Back-Ereignisse im App-Log protokolliert. Die damalige Zuordnung einer physischen Nutzerabnahme ist durch die obige Rückmeldung berichtigt; die selbstständige Funktion ist erst für 0.1.20 nach Umbau und Einspielen bestätigt.

Der Adapter ergänzt deshalb eine begrenzte Quellenanmeldung im vorhandenen Einrichtungs-Hintergrundthread. Er prüft erst den Besitz und öffnet das zugeordnete Eingabegerät. Vor Active Source muss der TV frisch als On antworten; physische Adresse, DRM-Zuordnung, logische Adresse und OSD-Besitz werden danach erneut verglichen. Ungültige Adressen, Standby, Übergang, fehlende Antwort, geänderte Zuordnung oder ein veralteter Befund verhindern die Meldung. Die tatsächliche Tastenfunktion wird erst beim ersten empfangenen Eingabeereignis als bestätigt angezeigt; ein erfolgreicher Helferaufruf reicht dafür nicht.

Pro App-Aktivierung gibt es höchstens einen solchen Anmeldeablauf. Der nativ geprüfte und aktivierte Ablauf ergänzt dafür ein einmaliges Startzeitfenster von 30 Sekunden: Bei einer noch fehlenden TV-On-Antwort werden nur Statusabfragen wiederholt, mit 500 ms Abstand und Abbruch beim App-Ende. Nach frischer On-Antwort wird die Zuordnung erneut geprüft und höchstens eine Active-Source-Meldung gesendet. Ein ausgeschöpftes Zeitfenster startet keine spätere Übernahmeschleife. Die neue physische Start-/Standby-Abnahme bleibt offen. Der unmittelbare Start und genau eine Quellenmeldung sind am Gerät protokolliert; verspätetes On ist mit kontrollierten Regressionen geprüft. Die spätere periodische Gerätesuche meldet die Quelle nicht erneut an; ein manueller TV-Eingangswechsel wird nicht durch eine Übernahmeschleife zurückgesetzt. Ein Neustart der App ist eine neue Aktivierung. Unter **Einstellungen → TV-Fernbedienung verbinden** kann der Nutzer eine neue Verbindung ausdrücklich anfordern; laufende Einrichtungsaufträge werden nicht parallel verdoppelt. Ohne TV-On-Bestätigung bleiben USB und manuelle TV-Bedienung verfügbar. Dieser Eingabe-Handshake enthält weder Wake noch Standby und ist keine vollständige P2-/CEC01–CEC07-Abnahme.

Rohpakete wurden nur diagnostisch mit normalem CEC-Follower-Empfang beobachtet. Monitor-Modus erfordert am Gerät zusätzliche Rechte, die nicht eingerichtet wurden. Produktive Tasten bleiben ausschließlich beim Kernel-RC-/evdev-Pfad; kein zweiter Übersetzer wird ergänzt. Schnittstellen: [CEC-Modi und Kernel-RC](https://docs.kernel.org/userspace-api/media/cec/cec-ioc-g-mode.html) sowie [CEC-Senden und Empfangsstatus](https://docs.kernel.org/userspace-api/media/cec/cec-ioc-receive.html). CEC-Quellenmeldung und beobachtete Fernbedienungsfunktion bleiben getrennte Nachweise.
