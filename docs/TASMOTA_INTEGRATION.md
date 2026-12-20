# Tasmota · optionale Stromsteuerung und Energie

Aktuelle Projektversion: [version.md](../version.md) · Meilensteine: [ROADMAP.md](../ROADMAP.md#powermanager)

**Stand: 19.12.2026 · Konzept, keine Implementierung oder Hardwarefreigabe.** [Always On und TV Standby](POWER_MANAGER.md#1-funktionsumfang-und-betriebsmodi) funktionieren ohne Tasmota. Eine optionale Steckdose schaltet ausschließlich das Pi-Netzteil; der TV bleibt am Netz. Referenz ist Raspberry Pi 4 Model B mit 2 GB RAM.

## 1. Zuständigkeit und Hardware

Der geplante `TasmotaAdapter` vereinheitlicht HTTP/MQTT, Fähigkeiten, Relaiszustand, Erreichbarkeit, lokale Wake-Timer und optionale Messwerte. Für automatische OFF-Befehle ist ausschließlich der unabhängig versorgte `ExternalPowerSupervisor` zuständig. Die Pi-Anwendung fordert einen Abschaltzyklus an, sendet selbst kein Relais-OFF. Broker, Supervisor und benötigte Netzwerkinfrastruktur dürfen nicht mit dem Pi-Relais ausfallen.

Bei der Geräteaufnahme Modell, Firmware/Build, Relaisnummer, Versorgung, vorhandene Leistungsmessung, Timer, Zeitquelle und Neustartverhalten dokumentieren. Ein erreichbares Gerät ist noch kein bestätigtes Relais. Eine Relaismeldung beweist nicht den OS-Zustand. Installation und elektrischer Aufbau werden erst mit konkreter Hardware geplant; GPIO-Leitungen dürfen den abgeschalteten Pi nicht rückspeisen.

```mermaid
flowchart LR
    PI["Pi: ShutdownController"] --> SUP["Externer Supervisor"]
    HALT["Qualifizierter Haltkanal"] --> SUP
    WAKE["Unabhängige Uhr und Wake-Plan"] --> SUP
    SUP --> TA["TasmotaAdapter: HTTP oder MQTT"]
    TA <--> PLUG["Steckdose: Pi-Relais"]
    PLUG --> PSU["Pi-Netzteil"]
    PLUG --> EM["Optionale Messwerte: EnergyMonitor"]
```

## 2. HTTP- und MQTT-Vertrag

Die folgenden Transportbeispiele sind Dokumentation, keine Installationsanweisung. Adresse und Topic sind fiktiv. Keine echten Zugangsdaten eintragen.

| Zweck | HTTP-Beispiel | MQTT bei Standard-Topic-Struktur |
| --- | --- | --- |
| Relais 1 abfragen | `http://plug.example.invalid/cm?cmnd=Power1` | `cmnd/jellybox-demo/POWER1`, leere Nutzlast |
| Relais einschalten | `http://plug.example.invalid/cm?cmnd=Power1%20ON` | Gleiches Topic, Nutzlast `ON` |
| Relais ausschalten | `http://plug.example.invalid/cm?cmnd=Power1%20OFF` | Gleiches Topic, Nutzlast `OFF`; nur extern nach Haltfreigabe |
| Sensorstatus anfordern | `http://plug.example.invalid/cm?cmnd=Status%2010` | `cmnd/jellybox-demo/STATUS`, Nutzlast `10` |

Tasmota unterstützt HTTP-Kommandos und indizierte Relaisbefehle; Verfügbarkeit hängt vom Firmware-Build ab. Web-Zugangsdaten können in der URL enthalten sein und müssen aus Logs entfernt werden. Siehe [Tasmota-Kommandos](https://tasmota.github.io/docs/Commands/).

MQTT-Antworten unter `stat/` und Telemetrie unter `tele/` getrennt auswerten; `FullTopic` kann vom Standard abweichen. LWT und Telemetriealter dienen der Erreichbarkeitsbewertung. Retained-Nachrichten können nach Wiederverbindung erneut wirksam werden. Siehe [Tasmota MQTT](https://tasmota.github.io/docs/MQTT/).

Geplante Adapterregeln: keine Toggle-Befehle; nach On/Off den frischen Relaiszustand prüfen. Anfrage-ID, Ziel, Zeit, Ergebnis und Frist intern führen. Native Transportantworten sind keine Bestätigung der `operation_id` oder `boot_id`. Zugangsdaten außerhalb von Git in einem nur für den Dienst lesbaren Bestand speichern. Gerätezugriff auf das lokale Verwaltungsnetz begrenzen; bei unterstütztem sicherem Transport die etablierte Bibliotheksprüfung verwenden. MQTT-Rechte auf konkrete Gerätetopics begrenzen.

## 3. Externe Abschaltfreigabe

Der [Shutdown-Ablauf](POWER_MANAGER.md#5-ausschalten-und-sicherer-shutdown) ist verbindlich: warnen und Verlängerung ermöglichen → Position lokal sichern und Jellyfin-Abgleich versuchen → Player stoppen → TV-Standby bestätigen → unabhängigen nächsten Start und Supervisor vorbereiten → OS-Shutdown → vollständigen Halt extern positiv nachweisen → erst dann Relais-OFF.

Jede Freigabe ist an Gerät, Relais, aktuelle Planrevision, `operation_id`, `boot_id` und eine kurze Gültigkeit gebunden. Ein neuer Boot, Abbruch, Wartung oder neue Revision entwertet die alte Freigabe. GPIO kommt nur als qualifizierter später Haltkanal mit definierten Zuständen bei Boot, Reboot, Hänger, Leitungsbruch und Supervisor-Neustart infrage. Eine letzte App-Nachricht liegt zu früh. Das Raspberry-Pi-Overlay `gpio-poweroff` bleibt ein Prüfkandidat mit Nebenwirkungen; die [offizielle Beschreibung](https://github.com/raspberrypi/firmware/blob/master/boot/overlays/README) ersetzt keine Freigabe.

**Ohne gültigen positiven Haltnachweis bleibt die Versorgung an.** Timeout, fehlender Ping und geringe Leistungsaufnahme genügen auch zusammen nicht. Konfigurierbare Beobachtungs- und Relaisfristen begrenzen Wartezeiten; ihr Ablauf erzeugt einen Fehler. Nach angehaltenem OS bleibt der externe Supervisor für Diagnose und Wiederherstellung zuständig.

Für Relais-OFF keine retained Commands, dauerhaften Broker-Warteschlangen, Backlog-Verzögerungen oder blinden Wiederholungen planen. Nach unterbrochener Verbindung Zustand neu lesen und Freigabe neu prüfen. Ein gesendeter OFF-Befehl kann bei Antwortverlust dennoch wirksam gewesen sein: kein neuer Boot-/Wake-Zyklus, solange eine verspätete Ausführung nicht ausgeschlossen ist. Eine Anwendungs-ID kann einen bereits im Transport befindlichen nativen Befehl nicht widerrufen. Kann die gewählte HTTP-/MQTT-/Gerätekette dies nicht nachweislich beherrschen, bleibt Full Shutdown gesperrt.

Geplante Reboots verwenden ausschließlich den OS-Reboot mit Fortschrittssicherung, ohne Relais-OFF. Auch die spätere TasmotaFleet-Anbindung darf keinen zweiten automatischen Schreiber anlegen.

## 4. Wiederanlauf und lokale Timer

Ein stromloser Pi kann sich nicht selbst starten. Der nächste Start muss vor seinem Shutdown bei einem unabhängig verfügbaren Supervisor oder geprüften lokalen Tasmota-Wake-Timer hinterlegt und bestätigt sein. Supervisor und Steckdose benötigen eine brauchbare Zeitquelle auch bei Ausfall von Jellyfin, Verwaltungsserver oder Internet. Fehlt diese, ist Full Shutdown nicht freigegeben.

Tasmota bietet 16 lokale Timer mit Uhrzeit, Wochentagsmaske, Wiederholung, Ausgang und Aktion. Der folgende JSON-Entwurf beschreibt Montag bis Freitag 07:25 Uhr, Ausgang 1, ausschließlich ON ohne Zufallsfenster. Siehe [Tasmota-Timer](https://tasmota.github.io/docs/Timers/).

```json
{
  "Enable": 1,
  "Mode": 0,
  "Time": "07:25",
  "Window": 0,
  "Days": "0111110",
  "Repeat": 1,
  "Output": 1,
  "Action": 1
}
```

Dieses Beispiel gehört zum späteren Raumprofil T1.1.03, nicht zum JellyBox-Standard. Ein Timer bildet weder Feiertage und Ausnahmen noch den vollständigen Scheduler ab. Aktive Rules und vorhandene Timer müssen vor Nutzung geprüft werden. Keine lokalen OFF-, Toggle-, Pulse- oder konkurrierenden Zeitaktionen am Pi-Relais zulassen. Der externe Planer gleicht bestätigte Timer mit der aktuellen Revision ab; außerhalb des gewünschten Fensters bleibt nach einem zusätzlichen Boot die Anzeige aus.

Nach Netzwiederkehr ist `PowerOnState` für das konkrete Gerät zu prüfen; der Kandidat `1` fordert Einschalten nach Versorgungsausfall an. Andere Einstellungen, Rules und alte MQTT-Befehle müssen im Test berücksichtigt werden. [Tasmota dokumentiert die Startzustände](https://tasmota.github.io/docs/Commands/#control); [retained Power-Nachrichten können sie übersteuern](https://tasmota.github.io/docs/MQTT/#retained-mqtt-messages). Kein pauschales Gerätekommando wird hier freigegeben.

Die Planzeitzone bleibt `Europe/Berlin` mit IANA-Sommer-/Winterzeitregeln. Timer-Zeitzone, tatsächliche Sommerzeitumschaltung, Zeitverlust nach Neustart sowie Timer-Neusynchronisation separat nachweisen; eine feste UTC-Abweichung reicht nicht. Nach Boot alte OFF-Freigaben verwerfen, Zeit und lokalen Plan laden und erst zum Anzeigezeitpunkt CEC aktivieren. JellyBox zeigt Fortsetzen an. Die im Variantenentwurf erwähnte InfoBox-Playlist gehört nicht zum JellyBox-Ablauf und wird hier weder umgesetzt noch integriert.

## 5. Energie und Betriebsstunden

`EnergyMonitor` ist optional und erhält nur Messwerte, keine Abschaltbefugnis. Die konkrete Steckdose muss Messfähigkeit und Einheiten nachweisen. Gerätezähler und Telemetrie werden in einem später definierten Normalformat mit UTC-Zeit, Quelle, Umfang und Qualität abgelegt.

| Anzeige | Geplante Auswertung |
| --- | --- |
| Aktuelle Leistung | Frischer gemessener Wert in W mit Alter; ohne Sensor „Nicht verfügbar“ |
| Energie pro Tag | kWh-Differenzen innerhalb des lokalen Kalendertags; Reset und Lücken kennzeichnen |
| Monat und Jahr | Aus persistierter Historie aggregieren, keine nativen Monats-/Jahreszähler voraussetzen |
| Betriebsstunden | Bestätigte Relais-On-Zeiten als „Versorgungsstunden“; Pi-Anwendungszeit separat erfassen |
| Datenqualität | Gemessen, abgeleitet, unvollständig oder unbekannt; fehlende Daten nie als 0 behandeln |

Zeitzonenwechsel, 23-/25-Stunden-Tage, Zählerrücksprünge, Geräteaustausch und Messlücken gesondert behandeln. Keine Watt-Integration als exakte kWh-Messung ausgeben. Begrenzte lokale Historie mit Rotation vorsehen; Aufbewahrung und Schreibbudget erst auf dem Pi bestimmen. Der Messbereich ist das Pi-Netzteil einschließlich Verlusten, nicht der TV oder das gesamte System.

## 6. Fehler und Wiederholungen

| Fehler | Geplante Behandlung |
| --- | --- |
| HTTP-/MQTT-/Broker-Ausfall | Status veraltet/unerreichbar; OFF sperren; Basismodi und lokale Bedienung erhalten |
| Antwort verloren, Relaiszustand unklar | Frisch abfragen, Unklarheit anzeigen; keinen Power-Cycle als Reparatur auslösen |
| Steckdose/Supervisor startet neu | Alte Freigaben verwerfen; Identität, Relais, Zeit und Wake-Plan neu bestätigen |
| Messung fehlt, ist alt oder springt zurück | Qualitätsfehler und Lücke markieren; keine Auswirkung auf Haltfreigabe |
| Wake-Timer fehlt, ist voll oder veraltet | Full Shutdown nicht beginnen; Grund und benötigte externe Aktion anzeigen |
| Haltsignal fehlt oder widerspricht Bootzustand | Kein OFF; externe Störung melden und sichere Wartung veranlassen |

Leseanfragen und ON dürfen nach Zustandsprüfung begrenzt mit wachsendem Abstand wiederholt werden. OFF wird nicht blind erneut zugestellt. Ereignisse beim Supervisor unabhängig persistieren, nach Boot korrelieren und Geheimnisse entfernen. Ein Protokollfehler darf nie als Erfolg gewertet werden.

## 7. Spätere TasmotaFleet-Schnittstelle

Die vorhandene Verwaltungssoftware ist ein späterer Integrationskandidat, keine neue JellyBox-Abhängigkeit. Konkrete API-Dokumentation und Version wurden nicht bereitgestellt; keine Endpunkte, Authentisierungsart oder vorhandenen Fähigkeiten werden angenommen.

Der geplante Vertrag umfasst Geräteidentität und Relaiszuordnung, Fähigkeiten, gewünschte/beobachtete Zustände mit Zeitstempeln, erreichbare Wake-Pläne samt Revision, Energie samt Datenqualität und strukturierte Fehler. Schaltanforderungen führen durch denselben externen Supervisor und dieselbe Haltfreigabe. Vor P5 tatsächliche API, Berechtigungen, Versionierung, Offline-Verhalten und Eigentümerschaft klären. Fällt TasmotaFleet aus, bleiben lokale Basismodi und bestätigte externe Startpläne funktionsfähig.

## 8. Tests und Freigabekriterien

**Alle Funktions- und Hardwaretests sind offen.** Zusammen mit [PM13–PM17/PM19/PM20](POWER_MANAGER.md#9-testfälle-und-abnahmekriterien) im [Prüfplan](TEST_PLAN.md) protokollieren.

| ID | Versuch | Erfolgskriterium |
| --- | --- | --- |
| TA01 | Basismodi ohne Steckdose/Messsensor | Always On/TV Standby bedienbar, kein Verbindungszwang |
| TA02 | HTTP/MQTT, Relaiszuordnung, Status und Telemetrie | Richtiger Ausgang, frische Zustände, begrenzte Fristen; keine Toggle-Befehle |
| TA03 | Vollständiger Shutdown mit externem Haltkanal | Position/TV/OS-Halt zeitlich belegt; OFF ausschließlich danach |
| TA04 | Frühes/altes/fehlendes Signal, Timeout, kein Ping, geringe Watt | In jedem Fall kein OFF; Versorgung bleibt an |
| TA05 | Antwortverlust, verspätetes OFF, retained Command, neuer Boot | Kein alter Auftrag beeinflusst den neuen Zyklus; sonst Full Shutdown gesperrt |
| TA06 | Wake-Timer, Wochenende, Ausnahme, Sommerzeit und Serverausfall | Gültiger unabhängiger Start; korrekte Revision; keine lokale OFF-Automatik |
| TA07 | Netzausfall sowie Steckdosen-/Broker-/Supervisor-Neustart | Geprüftes Startverhalten, keine alten Freigaben, erreichbare externe Diagnose |
| TA08 | Sensor vorhanden/fehlend, Zählerreset, Lücke, Tag/Monat/Jahr | Einheiten und Qualität korrekt; keine erfundene Null oder Abschaltfreigabe |
| TA09 | Wartung, Reboot und spätere Fleet-Steuerung | Kein konkurrierender Schreiber und kein Relais-OFF beim Reboot |

Full Shutdown bleibt bis zum Nachweis aller betroffenen Schutz- und Wiederanlauffälle gesperrt. Die technische Dokumentation wurde am 19.12.2026 anhand der verlinkten Primärquellen geprüft; Geräte- und Firmwareverhalten muss vor Umsetzung erneut abgeglichen werden.
