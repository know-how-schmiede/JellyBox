# PowerManager · Konzept und Entwicklungsplanung

Aktuelle Projektversion: [version.md](../version.md) · Arbeitsweise: [AGENTS.md](../AGENTS.md) · Meilensteine: [ROADMAP.md](../ROADMAP.md)

**Stand: 19.12.2026 · ausschließlich geplant, kein Programmcode implementiert.** Dieses Repository ist **JellyBox**. Vorhanden sind Projektanleitungen, Fachkonzepte, Prüfplan und Grafiken; ein Rust-Projekt ist noch nicht vorhanden. Die Codex-Arbeitsanweisung steht in [AGENTS.md](../AGENTS.md), die verbindliche Roadmap in [ROADMAP.md](../ROADMAP.md). Fusion-Add-in-Aktionen sind hier nicht betroffen.

Referenz bleibt der Raspberry Pi 4 Model B mit **2 GB RAM**, Raspberry Pi OS Lite 64 Bit und der geplante einzelne Rust-Anwendungsdienst mit systemd. Slint/SDL2- und GStreamer-Entscheidungen bleiben von den bisherigen Hardwaretests abhängig. Alle bestehenden Funktionen, Abbildungen und M0–M5 bleiben erhalten. Dieses Konzept erweitert die Planung um P0–P5; es erteilt keine Hardwarefreigabe.

## 1. Funktionsumfang und Betriebsmodi

`PowerManager` koordiniert automatisches TV-Einschalten, Auswahl des eigenen HDMI-Eingangs, TV-Standby, Betriebszeiten, kontrollierten OS-Shutdown, Wiederanlauf nach Versorgungsausfall und Protokollierung. Tasmota-Schaltung und Energieauswertung sind optionale Adapter. Die TV-Versorgung bleibt standardmäßig dauerhaft mit dem Stromnetz verbunden.

| Eigenschaft | Always On | TV Standby | Full Shutdown |
| --- | --- | --- | --- |
| JellyBox-Standard | Ja | Optional | Optional, zunächst gesperrt |
| Raspberry Pi | Dauerhaft an | Dauerhaft an | Kontrolliert herunterfahren, danach extern stromlos schalten |
| Fernseher | Dauerbetrieb vorgesehen; manuelle Bedienung möglich | CEC ein/Standby nach Zeitplan | Vor Shutdown CEC-Standby, nach Boot CEC ein und HDMI-Quelle wählen |
| Automatische Zeitabschaltung | Keine | Nur TV und Wiedergabe | TV, Wiedergabe, Betriebssystem und danach Pi-Versorgung |
| Medien außerhalb der Betriebszeit | Keine Zeitbeschränkung | Beendet | Beendet und Position gesichert |
| Netzwerk, Sync, Updates, Fernwartung | Verfügbar | Auch bei TV-Standby verfügbar | Nur solange Pi eingeschaltet; separates Wartungsfenster erforderlich |
| Tasmota erforderlich | Nein | Nein | Ja für die hier geplante externe Pi-Stromschaltung |
| Zusätzlicher Verwaltungsserver | Nicht erforderlich | Nicht erforderlich | Kein bestimmtes Produkt; unabhängige Einschaltlogik und externer Supervisor erforderlich |
| Energieerfassung | Optional | Optional | Optional; niemals alleinige Abschaltbestätigung |

Always On ignoriert automatische Betriebszeitabschaltungen auch bei gespeichertem Plan. Ein manuell ausgeschalteter Fernseher wird nicht durch dauerndes Wiederholen von Einschaltbefehlen geweckt. Der Wochenplan ist für JellyBox optional und lokal über die TV-Oberfläche konfigurierbar. Manuelles Ein/Aus, Wartung und geplante Neustarts bleiben in allen Modi erreichbar; sie umgehen keine Sicherheitsprüfung.

Ein Full-Shutdown-Profil ist nur wählbar, wenn Abschaltnachweis, externe Steuerung, erreichbares Schaltgerät und nächster unabhängiger Start nachgewiesen sind. Andernfalls bleibt der bisherige Modus aktiv. Ein Wechsel zu diesem Modus wird vor der ersten Aktion bestätigt; er schaltet nicht unmittelbar den Pi aus.

## 2. Architektur und Schnittstellen

Zunächst als abgegrenztes Modul `src/power/` im späteren einzelnen Rust-Paket planen. Fachlogik, Betriebssystem und Hardwareadapter trennen. In keinem JellyBox-Meilenstein eine InfoBox-Anwendung, ein InfoBox-Profil oder ein gemeinsames JellyBox-/InfoBox-Laufzeitpaket anlegen. Erst bei tatsächlichem JellyBox-Bedarf einen neutralen Kern als Rust-Bibliothek auslagern; keine Varianteninfrastruktur vorsorglich implementieren. Der Fachkern bleibt unabhängig von Jellyfin-Typen und benötigt keine InfoBox-Servermodelle.

```mermaid
flowchart LR
    UI["TV UI und app-Aktionen"] --> PM["PowerManager"]
    CFG["config: versionierte TOML und lokaler Zustand"] --> SM["ScheduleManager"]
    CLOCK["Clock: Systemzeit oder Simulation"] --> SM
    SM --> PM
    PM --> CEC["CecController"]
    CEC --> BUS["Ein gemeinsamer CEC-Adapter"]
    BUS --> INPUT["input: Fernbedienungsaktionen"]
    INPUT --> UI
    PM --> PLAY["PlaybackLifecycle: app und playback"]
    PLAY --> SYNC["JellyBox: jellyfin-Fortschritt und lokale Queue"]
    PM --> SD["ShutdownController"]
    SD --> OS["OS-Shutdown-Adapter"]
    SD --> EXT["ExternalPowerSupervisor: getrennte Versorgung"]
    EXT --> TA["TasmotaAdapter: HTTP oder MQTT"]
    TA --> PLUG["Nur Pi-Netzteil schalten"]
    TA --> EM["EnergyMonitor"]
    PM --> LOG["Strukturierte Ereignisse und Diagnose"]
    EXT --> LOG
```

Pfeile zeigen Verantwortungs- und Datenbeziehungen; der externe Supervisor läuft ausdrücklich **außerhalb** des Pi. Die Anwendung bleibt ein Dienst. Für Full Shutdown kommt eine separate externe Instanz hinzu, die nicht mit dem abzuschaltenden Pi oder dessen Steckdose ausfällt. Ein MQTT-Broker für den Wiederanlauf muss ebenfalls unabhängig verfügbar sein. Die Basis ohne Tasmota benötigt weder Broker noch Supervisor.

Die folgenden Bezeichner beschreiben geplante Verträge, noch keine vorhandene API:

| Komponente | Verantwortung und geplante Operationen | Ergebnis und Grenze |
| --- | --- | --- |
| `PowerManager` | `request_mode`, `request_state`, `extend_operation`, `enter_maintenance`, `get_status`; Übergänge serialisieren | Liefert Soll-/Istzustand, Grund und nächste Aktion; keine direkten Hardwareaufrufe aus der UI |
| `ScheduleManager` | `validate_schedule`, `resolve_state`, `next_transition`; Wochenregeln, Ausnahmen und Zeitzone auswerten | Liefert gewünschte Betriebsphase und Regelquelle, führt keine Schaltaktion aus |
| `CecController` | `wake_tv`, `select_active_source`, `standby_tv`, `read_power_state`, `subscribe_events` | Timeout/Unsupported/Unknown getrennt; CEC-Zustand ist keine Bestätigung des Pi-Shutdowns |
| `TasmotaAdapter` | `get_capabilities`, `get_relay_state`, `set_relay_state`, `get_reachability`, `read_energy`, `sync_wake_timers` | Nur explizite Zustände On/Off; OFF am Pi-Relais ausschließlich durch externen Supervisor nach Bestätigung |
| `ShutdownController` | `prepare_shutdown`, `cancel_shutdown`, `request_os_shutdown`, `request_reboot` | Vorbereitung und OS-Auftrag lokal; vollständiger Halt wird ausschließlich extern bestätigt |
| `EnergyMonitor` | `ingest_sample`, `get_period_totals`, `get_operating_hours` | Messwert, Einheit, Messbereich, Zeitpunkt und Qualität; keine Abschaltentscheidung |
| `PlaybackLifecycle` | `prepare_stop`, `persist_position`, `stop_playback`, `resume_after_start` | Anschluss für JellyBox-Wiedergabe und Jellyfin-Sync, unabhängig vom Fachkern; keine InfoBox-Implementierung |
| `ExternalPowerSupervisor` | `arm_shutdown`, `observe_halt`, `cut_power`, `schedule_wake`, `get_status` | Unabhängig versorgt; alleinige Instanz für automatische Relais-OFF-Freigabe |
| `Clock` / `EventSink` | Uhrzeit und monotone Dauer / strukturierte Ereignisse | Austauschbar für reproduzierbare Tests ohne echte Wartezeiten |

Für Hardwarezugriffe gemeinsame Ergebnisarten `Ok`, `Unsupported`, `Unavailable`, `Timeout` und `Rejected` vorsehen. Statusmeldungen enthalten `desired_state`, `observed_state`, `observed_at`, `reason`, `schedule_revision` und bei Übergängen `operation_id` sowie `boot_id`. `Unknown` darf nicht als ausgeschaltet interpretiert werden. Eine API-Annahme oder ein erfolgreicher Prozessaufruf belegt noch keinen physischen Zustandswechsel.

Der Kern verarbeitet Ereignisse nacheinander. Verlängerungen, Moduswechsel und Neustarts entwerten alte Aufträge. Pro Pi-Relais gibt es genau einen autorisierten Schreiber. Hardwareaufrufe sind asynchron und zeitlich begrenzt; UI, Eingabe und Fortschrittsmeldungen bleiben während Wartezeiten bedienbar.

### Simulation und Plattformtrennung

`SimulatedCecController`, `SimulatedTasmotaAdapter`, `SimulatedShutdownController`, `SimulatedExternalPowerSupervisor` und `FakeClock` bleiben hardwareunabhängig und portabel angelegt. Ihre aktuellen Builds und Tests laufen nativ auf dem [Entwicklungs-Pi](DEVELOPMENT.md); Windows-/LXC-Laufzeittests sind verschoben. Simulationen benötigen dort keine angeschlossenen CEC-/Tasmota-/Rückmeldegeräte. Linux-CEC, GPIO und OS-Shutdown werden erst in Plattformadaptern angebunden. Ein Simulationsmodus darf niemals echte Shutdown- oder Relaisbefehle senden. Er soll Antwortverlust, verspätete Ereignisse, unbekannte Zustände und Neustarts gezielt nachbilden.

## 3. Zeitsteuerung und lokale Konfiguration

Die Planung verwendet lokale Uhrzeiten in `Europe/Berlin` als Standard, aber speichert Ereigniszeitpunkte zusätzlich in UTC. Der Scheduler nutzt gepflegte IANA-Zeitzonendaten für Sommer-/Winterzeit; kein festes UTC+1. Konfigurationsdateien werden versioniert, validiert und atomar gespeichert. Die letzte gültige Fassung bleibt bei Syntaxfehlern oder Serverausfall aktiv.

| Regelbereich | Festlegung für die spätere Umsetzung |
| --- | --- |
| Woche | Montag bis Sonntag einzeln, mehrere Fenster je Tag; leere Liste bedeutet geschlossen. Fenster gelten inklusive Beginn und exklusive Ende. Überlappungen vereinigen, Fenster über Mitternacht auf zwei Tage normalisieren. |
| Feiertage, Ferien, Schließzeiten | Lokal gespeicherte Datumsregeln; Feiertagsregion explizit wählen, nicht aus Europe/Berlin ableiten. Kein laufender Kalender-Webdienst erforderlich. |
| Sonderveranstaltungen | Datierte zusätzliche Fenster; Öffnung trotz Schließzeit nur mit ausdrücklicher Freigabe `override_closed`. |
| Einmalige Ausnahmen | Explizite Datumsüberschreibung für Öffnen oder Schließen. Widersprüche gleicher Priorität zurückweisen, statt zufällig die Dateireihenfolge auszuwerten. |
| Temporäre Verlängerung | Einmalig mit Ablaufzeit; alten Abschaltauftrag verwerfen und neue Warnung vor dem neuen Termin planen. Nicht als neue Wochenregel speichern. |
| Manuelle Bedienung | On/Standby/Shutdown mit klarer Gültigkeit bis zu einer gewählten Endzeit oder nächsten Plangrenze. In Always On gilt manuelles TV-Aus bis zum nächsten manuellen Ein. Kein unbeschränktes Hin-und-her-Schalten gegen den Zeitplan. |
| Wartung | Zeitlich begrenzte Sperre automatischer Abschaltungen und Neustarts. Pi bleibt für Updates, Sync und Fernwartung an; TV kann im Standby bleiben. |
| Geplanter Neustart | Eigener OS-Reboot ohne Relais-OFF, mit Warnung und Fortschrittssicherung; durch Wartung oder laufende Vorbereitung verschieben. Nicht als Full-Shutdown-Zyklus modellieren. |
| Startvorlauf | Bei Full Shutdown früherer externer Pi-Start; TV und Wiedergabe erst bei Betriebsbeginn. Zu kurze Vorlaufzeit melden und tatsächliche Bootdauer messen. |
| Uhrzeit unklar | Keine neue automatische Abschaltung oder Stromtrennung. Netzwerkunabhängige Bedienung erhalten; nach Zeitsynchronisation den aktuellen Sollzustand neu berechnen. |

Priorität: Sicherheitsveto → Wartungssperre → gültige manuelle Aktion/Verlängerung → einmalige Datumsüberschreibung → freigegebene Veranstaltung mit `override_closed` → Feiertag/Ferien/Schließzeit → sonstige Veranstaltung → Wochenplan. Die Wartungssperre schützt den Pi; eine manuelle TV-Standby-Aktion bleibt möglich. Alle Schließregeln sind vor einer Öffnung in der Vorschau sichtbar. Always On wertet keine zeitgesteuerten Ausschaltregeln aus.

Bei der Sommerzeitlücke einen nicht existierenden Grenzzeitpunkt auf den ersten danach gültigen Zeitpunkt legen. Bei doppelt vorkommenden Uhrzeiten den Beginn in die erste, das Ende in die zweite Ausprägung legen. Dadurch entsteht ein zusammenhängendes Fenster. Jeden effektiven Übergang mit Regel-ID und eindeutigem Zeitpunkt nur einmal ausführen. Countdown und technische Fristen verwenden eine monotone Uhr; Uhrkorrekturen führen zur Neuberechnung, nicht zum Nachholen aller verpassten Abschaltungen.

### Konfigurationsentwurf: JellyBox-Standard

**Nur Dokumentationsbeispiel.** Es gibt noch keinen Parser und keine ausgelieferten Konfigurationsdateien. Namen und Schema werden in P1 geprüft. Keine echten Adressen oder Zugangsdaten eintragen.

```toml
schema_version = 1

[power]
mode = "always_on"
timezone = "Europe/Berlin"
startup_lead_seconds = 300
shutdown_warning_seconds = 300
extension_minutes = 30

[schedule]
enabled = false

[cec]
enabled = true
select_source_on_activation = true
respect_manual_standby = true

[tasmota]
enabled = false

[shutdown]
external_cut_enabled = false
```

Das bedeutet dauerhaft vorgesehenen TV-/Pi-Betrieb mit manueller Steuerung. Eine gespeicherte Startvorlaufzeit oder Warnzeit allein aktiviert keine automatische Aktion. CEC kann bei fehlender Hardware als nicht verfügbar gemeldet werden; die Bedienung über die USB-Tastatur bleibt erhalten.

### Konfigurationsentwurf: lokaler TV-Standby-Wochenplan

Eigenständiges alternatives Beispiel mit mehreren Fenstern; ohne Tasmota und zusätzlichen Verwaltungsserver. Für Feiertage/Schließzeiten werden Regeln lokal gepflegt oder später importiert und geprüft.

```toml
schema_version = 1

[power]
mode = "tv_standby"
timezone = "Europe/Berlin"
shutdown_warning_seconds = 300
extension_minutes = 30

[cec]
enabled = true
select_source_on_activation = true
respect_manual_standby = true

[tasmota]
enabled = false

[schedule]
enabled = true
revision = 1

[schedule.weekly]
monday = ["18:00-20:00", "20:30-23:00"]
tuesday = ["18:00-23:00"]
wednesday = ["18:00-23:00"]
thursday = ["18:00-23:00"]
friday = ["18:00-23:30"]
saturday = ["14:00-23:30"]
sunday = ["14:00-22:00"]

[[schedule.closures]]
id = "holiday-break"
start_date = "2026-12-24"
end_date_inclusive = "2026-12-26"
reason = "Schließzeit"

[[schedule.events]]
id = "movie-evening"
date = "2026-12-26"
windows = ["18:00-23:30"]
override_closed = true

[[schedule.overrides]]
id = "one-off-closed"
date = "2026-12-27"
windows = []
reason = "Einmalig geschlossen"
```

Die Veranstaltung öffnet ausdrücklich trotz Schließzeit. Die einmalige Überschreibung schließt den Sonntag. Warnungen beginnen vor dem effektiven Ende; sehr kurze Fenster dürfen keinen Shutdown ohne vollständige Warnzeit während einer laufenden Wiedergabe auslösen. Wartung und manuelle Overrides sind separater lokaler Laufzeitzustand mit Ablaufzeit und werden beim Neustart gegen die aktuelle Zeit geprüft.

## 4. Einschalten und Wiederanlauf

```mermaid
flowchart TD
    A["Betriebsbeginn oder manuelles Einschalten"] --> B{"Pi läuft?"}
    B -->|Nein| C["Externe Startlogik schaltet Pi-Relais auf On"]
    C --> D["Pi bootet; Anwendungsdienst startet"]
    B -->|Ja| E["Lokalen Plan und aktuelle Zeit prüfen"]
    D --> E
    E --> F{"Anzeige jetzt gewünscht und Zeit verlässlich?"}
    F -->|Nein| G["TV im Standby lassen; Diagnose und neue Planung"]
    F -->|Ja| H["CEC: TV wecken und Bereitschaft abwarten"]
    H --> I["Eigene HDMI-Quelle aktivieren; Ergebnis prüfen"]
    I --> J{"TV und Quelle bestätigt?"}
    J -->|Nein| K["Begrenzte Wiederholung; Fehlerstatus; keine Relaiszyklen"]
    J -->|Ja| L["JellyBox-Mediathek mit Fortsetzen öffnen"]
```

In Always On gilt der Anwendungsstart als Aktivierung; ein bloßer Dienstneustart darf einen bereits manuell schlafenden TV nicht ungefragt wiederholt wecken. JellyBox zeigt nach Boot die Mediathek mit Fortsetzen an, startet einen Film aber nicht automatisch. Automatischer InfoBox-Playliststart gehört ausschließlich zum unverbindlichen Variantenentwurf in Abschnitt 7 und wird hier nicht implementiert.

Nach Stromausfall startet der Pi bei wiederhergestellter Versorgung automatisch mit systemd. Bei Tasmota ist dafür ein geprüftes Einschaltverhalten nach Netzwiederkehr nötig; Entwurf siehe [Tasmota](TASMOTA_INTEGRATION.md#4-wiederanlauf-und-lokale-timer). Vor TV-Aktivierung den aktuellen Plan auswerten; außerhalb der Anzeigezeit TV im Standby lassen. Der externe Supervisor verwirft nach Neustart alte OFF-Aufträge und bestätigt neu, welcher Boot- und Schaltzyklus aktuell ist.

Ein Full-Shutdown-Pi kann sich selbst weder zeitgesteuert einschalten noch einen Timer nachträglich korrigieren. Wiederanlauf, Zeitquelle und Wake-Plan müssen außerhalb verfügbar sein, selbst wenn Jellyfin oder Internet nicht erreichbar sind. Bei unklarer Uhrzeit bleibt die Pi-Versorgung eingeschaltet; automatische Abschaltung ist gesperrt.

## 5. Ausschalten und sicherer Shutdown

Die ausdrücklich bestätigte [manuelle Menüaktion](MENU_SYSTEM.md) für das OS-Herunterfahren ist von diesem automatischen Ablauf getrennt. Sie schaltet keine Steckdose, benötigt keinen CEC-Standby und erteilt keine Freigabe für den automatischen Full-Shutdown-Modus oder einen externen Stromaus-/Wiedereinschaltzyklus.

**Sicherheitsinvariante:** Der automatische OFF-Befehl für das Pi-Relais darf erst nach positivem Nachweis des vollständigen OS-Halts durch die externe Steuerung erfolgen. Shutdown-Anforderung, erfolgreiche Rückgabe des OS-Aufrufs, letzte App-Meldung, Timeout, fehlender Ping und niedrige Wattzahl sind dafür keine ausreichenden Nachweise, auch nicht zusammen. Bei fehlender Bestätigung oder widersprüchlichem Zustand bleibt die Versorgung eingeschaltet.

```mermaid
flowchart TD
    A["Zeitfenster endet oder manuelles Ausschalten"] --> B{"Automatische Aktion in Always On?"}
    B -->|Ja| X["Keine zeitgesteuerte Abschaltung"]
    B -->|Nein| C["Bei Wiedergabe warnen; Verlängerung anbieten"]
    C --> D{"Verlängert oder Wartung aktiv?"}
    D -->|Ja| E["Auftrag verwerfen; nächste Aktion neu planen"]
    D -->|Nein| F["Position dauerhaft sichern; Jellyfin-Abgleich versuchen; Player stoppen"]
    F --> G{"Lokale Sicherung erfolgreich?"}
    G -->|Nein| ERR["Abbruch; Fehler protokollieren; Versorgung bleibt an"]
    G -->|Ja| H["TV per CEC in Standby versetzen"]
    H --> I{"Full Shutdown?"}
    I -->|Nein| J["Pi, Netzwerk und Hintergrunddienste bleiben aktiv"]
    I -->|Ja| K{"TV-Standby und externe Vorbereitung bestätigt?"}
    K -->|Nein| ERR
    K -->|Ja| L["Kontrollierten OS-Shutdown anfordern"]
    L --> M["Externer Supervisor beobachtet aktuellen Shutdown-Zyklus"]
    M --> N{"Vollständiger Halt positiv bestätigt und Freigabe gültig?"}
    N -->|Nein oder Fehler| ERR
    N -->|Ja| O["Extern Pi-Relais auf Off setzen und Zustand prüfen"]
    O --> P["Unabhängigen nächsten Start überwachen"]
```

Die Warnung beginnt standardmäßig fünf Minuten vor dem effektiven Ende, soweit eine Wiedergabe läuft. Wird erst innerhalb dieser Frist ein Plan aktiviert, ist eine volle Warnfrist oder ausdrückliche manuelle Bestätigung erforderlich. Eine Verlängerung um standardmäßig 30 Minuten oder bis zu einer gewählten Uhrzeit entwertet den bisherigen Auftrag. Alle Zeitwerte sind konfigurierbar; keine Wartezeit ersetzt einen Zustandsnachweis.

### Wiedergabeposition und Serverausfall

Vor Stopp/Shutdown aktuelle Position, Medienkennung, Sitzung und Ereignisreihenfolge dauerhaft lokal sichern. Die JellyBox-Anwendung sendet Fortschritt und Playback-Stopp an Jellyfin. Ist der Server nicht erreichbar, verbleibt eine dauerhafte, begrenzte Outbox für späteren Abgleich; das verhindert eine unbegrenzte Shutdown-Blockade. Zugangstoken bleiben im getrennten Sitzungsbestand, nicht im PowerManager-Ereignisprotokoll.

Eine spätere Übertragung darf keinen neueren Fortschritt eines anderen Clients überschreiben. Konfliktvergleich mit aktuellem Serverstand, zeitlich geordneten Ereignissen und verworfenen/erneuerten Sitzungen ist in P3 zu spezifizieren und zu testen. Bei unauflösbarem Konflikt den neueren Serverstand erhalten und lokalen Fortsetzen-Punkt separat anbieten. Scheitert bereits die dauerhafte lokale Sicherung, automatischen Shutdown abbrechen und die UI bedienbar halten.

### Externe Abschaltbestätigung

1. Vor dem OS-Auftrag prüft der Supervisor Relaiszuordnung, eigene Versorgung, Beobachtungskanal, aktuellen Boot-Zyklus und unabhängig gespeicherten nächsten Start. Er bestätigt `armed` für genau eine `operation_id` mit Gültigkeit und aktuellem `boot_id`.
2. Der Pi fordert über einen eng berechtigten OS-Adapter den kontrollierten Shutdown an. Die App darf keine „fertig heruntergefahren“-Bestätigung vorweg senden.
3. Der Supervisor benötigt einen **erst nach vollständigem Halt** wirksamen, am konkreten System nachgewiesenen Kanal. Ein optionaler GPIO-Endzustand ist ein Kandidat; alternativ muss ein geeigneter externer Hardware-/OS-Nachweis separat qualifiziert werden. Ohne solchen Kanal ist automatische Stromtrennung nicht verfügbar.
4. Signalzustand, frischen Übergang, Zykluszuordnung und notwendige Stabilisierungszeit prüfen. Leistungsmessung darf zusätzlich widersprüchliche Zustände erkennen, aber keinen Halt beweisen. Bei Leitungsbruch, alter Bestätigung, Timeout, Supervisor-Neustart oder Fehler niemals OFF freigeben.
5. Erst danach explizites Relais-Off auslösen und extern bestätigen. Ein bereits ausgeführtes OFF lässt sich bei Antwortverlust nicht als „Versorgung an“ darstellen; Zustand `Unknown` protokollieren, keine blinden Wiederholungen und keine automatische Neustartschleife. Vor jeder erneuten Aktion physische Zustände und aktuellen Zyklus prüfen.

Das Raspberry-Pi-Overlay `gpio-poweroff` ist lediglich ein Prüfkandidat: Es signalisiert einen späten Poweroff-Zustand, beeinflusst aber Poweroff-/Reboot-Verhalten und setzt eine funktionierende externe Abschaltung voraus. Es wird hier **nicht** als fertige Lösung oder einzutragende Bootkonfiguration freigegeben. Der dokumentierte Fehlerfall bei ausbleibender Stromtrennung muss ausdrücklich gegen das geforderte „Versorgung bleibt an“ bewertet werden. GPIO-Polarität, Startzustand, Leitungsfehler und mögliche Rückspeisung sind vor Nutzung zu messen. Siehe [offizielle Overlay-Beschreibung](https://github.com/raspberrypi/firmware/blob/master/boot/overlays/README).

Konfigurierbare Vorbereitung-, Beobachtungs-, Entprell- und Relaisfristen begrenzen Wartezeiten. Ihr Ablauf führt in den Fehlerzustand mit weiterhin eingeschalteter Versorgung. Ist das OS bereits angehalten, kann die lokale UI keinen Fehler mehr anzeigen; Supervisor-Protokoll und externer Status bleiben zuständig. Wiederherstellung erfordert dann einen nachgewiesen sicheren externen Startweg oder manuelle Wartung, keinen automatischen unbestätigten Power-Cycle.

## 6. Fehlerfälle, Protokollierung und Hardware

| Fehlerfall | Geplantes Verhalten und Wiederherstellung |
| --- | --- |
| CEC fehlt, HDMI getrennt oder TV antwortet nicht | Zustand Unknown/Unsupported; begrenzte Wiederholung, USB-Tastatur bleibt. Full Shutdown vor OS-Auftrag abbrechen, wenn TV-Standby nicht bestätigt ist. Keine Stromzyklen als TV-Reparatur. |
| Jellyfin ausgefallen | Konfiguration erhalten; lokale Position/Outbox sichern und nach Rückkehr geordnet abgleichen. Zeitsteuerung bleibt unabhängig vom Server. |
| Tasmota/Broker/Supervisor nicht erreichbar | OFF blockieren; Pi bleibt versorgt. Always On und TV Standby funktionieren weiterhin ohne diesen Adapter. |
| Haltbestätigung fehlt, zu früh, alt oder widersprüchlich | Versorgung bleibt an; Fehler und externe Prüfung erforderlich. Keine Ersatzfreigabe durch Timer oder Verbrauch. |
| Plan beschädigt oder Import unvollständig | Letzte gültige lokale Revision nutzen; ohne gültigen Plan automatisches Ausschalten sperren. JellyBox bleibt manuell bedienbar. |
| Uhrzeit unbekannt oder Zeitsprung | Neue automatische Abschaltungen sperren, lokale Diagnose zeigen; nach Korrektur aktuellen Zustand neu berechnen. |
| Speichermedium voll oder schreibgeschützt | Fehler melden, automatischen Shutdown bei ungesicherter Position abbrechen. Protokollfehler darf keine Abschaltfreigabe erzeugen. |
| Doppelte/verspätete Befehle, Dienstneustart | Operations-/Boot-Zuordnung und Ablauf prüfen; alte Aufträge verwerfen. Tasmota-Transport allein bietet diese Schutzlogik nicht. |
| Versorgungsunterbrechung | Lokalen konsistenten Zustand laden, aktuellen Plan prüfen, Jellyfin-Fortsetzen anbieten. Keine alten OFF-Aufträge wiederholen. |
| Fehler vor einem geplanten Neustart | Neustart verschieben, Strom anlassen, Grund protokollieren; Reboot niemals in unkontrolliertes Relais-Toggle umwandeln. |

Alle Schaltanforderungen, Zustandswechsel, manuellen Eingriffe, Verlängerungen, Wiederholungen und Fehler lokal strukturiert protokollieren: UTC-Zeitpunkt, lokale Anzeigezeit/Zeitzone, Gerät, Soll-/Istzustand, Regelquelle, Revision, `operation_id`, `boot_id`, Ergebnis und Dauer. Ist die Uhr unsicher, zusätzlich monotone Reihenfolge und Kennzeichnung speichern. Externe OFF-/ON-Vorgänge separat beim Supervisor persistieren und nach Boot zusammenführen. Begrenzung/Rotation und gebündelte Schreibzugriffe schützen RAM und microSD. Keine Kennwörter, Tokens, vollständigen URLs mit Geheimnissen oder Medieninhalte in Logs übernehmen.

| Hardware | Anforderung und noch offener Nachweis |
| --- | --- |
| Raspberry Pi | Pi 4 Model B mit 2 GB RAM, eigenes 5 V/3 A USB-C-Netzteil, microSD; Zusatzlast von Scheduler, Protokollierung und Adaptern auf Referenzgerät messen |
| Fernseher und Verbindung | CEC-fähiger TV, CEC aktiviert, geeignetes Micro-HDMI-Kabel; Standby, Wake und tatsächliche Eingangsauswahl modellabhängig prüfen |
| Optionale Tasmota-Steckdose | Schaltet ausschließlich das Pi-Netzteil; ihre Steuerelektronik bleibt bei Relais-Off erreichbar. Messfähigkeit ist optional und muss erkannt werden. |
| Externer Supervisor | Unabhängige Versorgung und Uhr/Startplan; eigener Beobachtungskanal und autorisierter Zugriff zum Pi-Relais. Netzwerk/Broker dürfen nicht von diesem Relais abhängen. |
| Optionale Rückmeldehardware | Qualifizierter Haltkanal, elektrisch geeignete GPIO-Anbindung mit definierten Fehlerzuständen; keine Versorgung oder Rückspeisung des Pi über Signalleitungen |

## 7. MakerLab-InfoBox als möglicher Variantenentwurf

**Unverbindlicher Ausblick außerhalb des Projekts JellyBox.** MakerLab-InfoBox ist eine mögliche zukünftige Variante; weder Anwendung noch Profil, Playlist-Anbindung, Serverintegration, Image oder zentrale Verwaltung werden in JellyBox umgesetzt. Die folgenden Ideen sind keine Anforderungen oder Abnahmekriterien für M0–M5 oder P0–P5.

Bei der aktuellen Architektur dürfen klare Modulgrenzen und die für JellyBox benötigte Trennung von Zeitregeln, Wiedergabe und Hardware eine mögliche spätere Wiederverwendung erleichtern. Keine zusätzlichen Variantenadapter, austauschbaren Zeitplanquellen oder gemeinsamen Bibliotheken ausschließlich für InfoBox implementieren. Eine tatsächliche InfoBox-Umsetzung wäre außerhalb dieses Projekts separat zu planen; die folgenden Funktionsbeschreibungen gelten nur als möglicher Entwurf dafür.

- Standardmodus **TV Standby**; der Pi bleibt nachts für Fernwartung, Synchronisation und automatische Updates erreichbar. Full Shutdown erfordert eigene Wartungsfenster und dieselben externen Sicherheitsnachweise.
- InfoBox-Server verwaltet globale Standards sowie Pläne pro Gerätegruppe, Raum und Gerät. Auflösung: Gerät → Raum → zugewiesene Zeitplangruppe → globaler Standard. Bei mehreren Gruppen eine ausdrückliche Priorität verlangen und Gleichstand ablehnen. Danach gelten die Datums-/Ausnahmeprioritäten aus Abschnitt 3.
- Der Server veröffentlicht je Box eine vollständige versionierte lokale Plankopie samt Feiertagen, Hochschulschließzeiten, Semesterferien, Veranstaltungen und Zeitzone. Box und externe Startlogik müssen dieselbe Revision bestätigen, bevor Full Shutdown zugelassen wird.
- Bei Serverausfall mit letzter gültiger Revision weiterarbeiten; Erreichbarkeit, Revisionsalter und Offline-Status anzeigen. Ohne verlässliche Uhrzeit keine automatische Abschaltung. Ein unabhängiger lokaler Supervisor oder geprüfter Wake-Timer ermöglicht den Start trotz Serverausfall.
- Zentrale Übersicht: letzter Boxkontakt, gewünschter/gemeldeter TV- und Relaiszustand, Zeitplanquelle, Fehler, aktuelle Leistung, Energieperioden und Datenlücken. Tasmota-Befehle laufen über denselben autorisierten externen Supervisor, nicht konkurrierend von Server und Box.
- Zu Betriebsbeginn letzte gültige lokale Playlist automatisch fortsetzen/starten; außerhalb der Anzeigezeiten Wiedergabe beenden und TV in Standby versetzen. Wartungsarbeiten aktivieren die Anzeige nicht automatisch.

| Beispiel Raum T1.1.03 | Montag bis Freitag | Samstag/Sonntag |
| --- | --- | --- |
| Pi-Start, falls Full Shutdown verwendet wird | 07:25 Uhr extern einschalten | Kein regulärer Start |
| TV und Informationsanzeige | 07:30 Uhr aktivieren, HDMI-Eingang wählen, Playlist starten | Kein regulärer Betrieb |
| Anzeigeende | 18:00 Uhr Wiedergabe beenden und TV-Standby | TV bleibt im Standby |

Bei TV Standby läuft der Pi bereits; die Startvorlaufzeit ist nur für Full Shutdown relevant. Sonderveranstaltungen können die Wochenregel überschreiben; eine Öffnung in einer Hochschulschließzeit erfordert die ausdrückliche Schließzeitfreigabe. Dieses Beispiel ist keine Vorgabe für den JellyBox-Wochenplan.

## 8. Entscheidungen und offene technische Fragen

| Entscheidung | Begründung |
| --- | --- |
| Ausschließlich JellyBox, Always On als Standard | Interaktive Jellyfin-Planung umsetzen; MakerLab-InfoBox bleibt ein unverbindlicher Variantenentwurf außerhalb des Projektumfangs |
| Fachkern plus austauschbare Adapter | Aktuelle Simulationstests auf dem Pi; portable Architektur und spätere Wiederverwendung ohne gegenseitige Projektabhängigkeit erhalten |
| Ein gemeinsamer CEC-Zugriff | Fernbedienung und PowerManager dürfen keine doppelten Eingaben oder konkurrierenden Buszustände erzeugen |
| TV bleibt am Netz | Standby/Wake über CEC, optionale Steckdose nur für das Pi-Netzteil |
| Externe OFF-Freigabe und unabhängiger Wake-Plan | Ein angehaltener Pi kann weder seinen Halt nachträglich bestätigen noch sich selbst starten |
| Kein OFF durch bloße Zeit-/Netz-/Leistungsheuristik | Versorgung bleibt bei fehlendem Nachweis an |
| Keine vorsorgliche Variantenbibliothek | Auslagerung nur bei tatsächlichem JellyBox-Bedarf; keine InfoBox-Umsetzung oder -Integration in diesem Projekt |

Offen und vor den jeweils betroffenen Meilensteinen zu entscheiden:

1. **P2:** Welcher TV, HDMI-Port, Kernel und CEC-Treiber sind vorhanden? Direkte Linux-CEC-API oder libCEC, mit welchem gemeinsamen Eingabepfad? Welche Geräte liefern belastbare Standby-/Quellenmeldungen?
2. **P3:** Welche Jellyfin-API-/Serverversion wird Ziel des Fortschrittsabgleichs? Wie lassen sich veraltete Offline-Meldungen und parallele Clients zuverlässig erkennen? Welche Warnfristen und Verlängerungsgrenzen werden nach UI-Test bestätigt?
3. **P1/P3:** Welche Feiertagsregion und Datenquelle werden gewünscht? Welche Haltbarkeit haben manuelle Overrides nach Neustart? Entwurf: nur bis zur gespeicherten, noch gültigen Ablaufzeit.
4. **P4, Freigabesperre:** Welches extern versorgte Gerät beobachtet den vollständigen OS-Halt? Welcher Kanal ist auch bei Hänger, Leitungsbruch und Reboot beweiskräftig? Kann ein geeigneter Kanal ohne problematische Overlay-Nebenwirkungen umgesetzt werden?
5. **P4:** Welches Tasmota-Modell, welche Firmware und Relaiszuordnung werden verwendet? Wie werden verspätete OFF-Zustellungen ausgeschlossen, Geräte-Reboots erkannt und Wake-Timer nach Netzausfall zeitlich abgesichert? Wo läuft die unabhängige Uhr/Startlogik?
6. **P5:** Welche öffentliche oder lokale TasmotaFleet-Schnittstelle existiert tatsächlich? Datenmodell, Authentisierung, Zuständigkeit und Versionierung müssen anhand der bereitgestellten Dokumentation geprüft werden; keine Endpunkte annehmen.
7. **P1/P5:** Welches RAM-/CPU-Budget, welche Logrotation und Aufbewahrung der Energiehistorie sind auf 2 GB angemessen? Erst Messung am Pi legt Grenzwerte fest; kein zusätzlicher Datenbankdienst ist für den Kern vorgesehen.

## 9. Testfälle und Abnahmekriterien

**Alle folgenden Funktionstests und Nutzerabnahmen sind offen.** Es existiert noch keine Implementierung. Simulationen auf dem Entwicklungs-Pi belegen später die Fachlogik; sie ersetzen keine reale Geräteabnahme. Ergebnisse später mit Datum, Projektversion, tatsächlich installiertem Git-/Quellstand, OS/Kernel, TV/HDMI-Pfad, Tasmota-Firmware, Rückmeldehardware, Modus, Soll-/Istverhalten und Logauszug gemäß [Prüfplan und Protokollvorlage](TEST_PLAN.md) festhalten. H1–H7 aus der README bleiben erforderlich.

| ID | Umgebung und Test | Abnahmekriterium |
| --- | --- | --- |
| PM01 | Simulation: alle drei Modi und ungültige Kombinationen | Always On ist Standard ohne automatische Abschaltung; TV Standby benötigt kein Tasmota; Full Shutdown ohne externen Nachweis nicht aktivierbar |
| PM02 | Simulation: alle Wochentage, mehrere/überlappende Fenster, Mitternacht, Wochenenden | Genau ein effektiver Übergang je Grenze, leere Tage bleiben geschlossen, nächste sieben Tage korrekt |
| PM03 | Simulation: Feiertage, Ferien, Schließzeit, Veranstaltung, Einmalausnahme, manuelle Verlängerung, Wartung | Dokumentierte Prioritäten gelten; Konflikte werden abgelehnt; alter Shutdownauftrag wird entwertet |
| PM04 | FakeClock: Europe/Berlin am 29.03.2026 und 25.10.2026 sowie Zeitsprünge | Zeitlücke/doppelte Stunde wie definiert, keine doppelten Aktionen, Countdown bleibt monoton |
| PM05 | Simulation: Server offline, beschädigter Plan, Neustart und unklare Uhrzeit | Letzte gültige lokale Revision bleibt; unklare Uhr sperrt automatische Abschaltung; manuelle Bedienung bleibt |
| PM06 | Pi/TV: Kaltstart, Wake und eigener HDMI-Eingang | TV und tatsächliche Quelle bestätigt; Wiederholungen begrenzt; Bootvorlauf gemessen |
| PM07 | Pi/TV: TV Standby außerhalb des Plans | Player beendet; Pi, Netzwerk, Sync und Wartungsdienste laufen weiter; TV bleibt am Stromnetz |
| PM08 | Simulation und Pi: CEC fehlt, TV manuell aus, Kabelwechsel und Fernbedienung | Kein Einschaltkampf, keine doppelten Tasten, UI mit Tastatur bedienbar; unbekannte Zustände korrekt |
| PM09 | TV-UI: laufender Film, automatische Warnung, Verlängerung und keine Eingabe | Volle Warnzeit; Verlängerung aktualisiert Ende und verhindert alten Auftrag; ohne Antwort angekündigte Aktion |
| PM10 | Simulation: atomare Konfiguration, Speicherfehler, Schemawechsel | Ungültige Revision nie aktiv; letzte gültige Fassung erhalten; keine echten Hardwarebefehle im Demo-Modus |
| PM11 | Jellyfin und lokale Speicherung: Pause/Sprung/Stopp vor Shutdown | Position dauerhaft gespeichert, Fortschritt/Playback-Stopp korrekt gemeldet; Wiederaufnahme innerhalb des definierten Meldeintervalls |
| PM12 | Jellyfin offline, paralleler Client und Wiederverbindung | Outbox überlebt Neustart, keine unkontrollierten Doppelmeldungen, neuerer Serverfortschritt wird nicht überschrieben; lokale Schreibfehler brechen Shutdown ab |
| PM13 | Hardware: vollständige Shutdown-Kette mit externem Nachweis | TV zuerst im bestätigten Standby, Dateisysteme vor nachgewiesenem Halt abgeschlossen, erst danach externes Relais-Off; zeitlich korrelierte Messung belegt Reihenfolge |
| PM14 | Fehler injizieren: fehlendes/frühes/altes GPIO-Signal, niedrige Watt, kein Ping, Timeout | In jedem Fall kein OFF; Versorgung bleibt an; externe Fehlermeldung unabhängig von Pi verfügbar |
| PM15 | Supervisor-/Broker-/Steckdosen-Ausfall vor und während Shutdown | Keine unbestätigte Abschaltung; nach Neustart alte Freigaben verworfen, sichere Zustände neu ermittelt |
| PM16 | Simulation: Duplikate, verzögerte OFF-Zustellung, Auftragsabbruch, Dienst-/Pi-Reboot | Nur ein Schreiber; keine Ausführung alter/abgelaufener OFF-Aufträge; neuer Boot-Zyklus geschützt |
| PM17 | Simulation und Pi: Wartungsmodus und geplanter Reboot | Automatische Abschaltung gesperrt; Reboot sichert Fortschritt, verwendet kein Relais-Off und wird nicht als Haltfreigabe missverstanden |
| PM18 | UI in 1080p/720p, CEC und Tastatur | [Designguide-Abnahme](../DESIGNGUIDE.md#10-powermanager--geplante-einstellungen-und-statusanzeigen) bestanden; Nutzer bestätigt Bedienung und Warnverhalten |
| PM19 | Messsteckdose und Simulation ohne Sensor | Watt, Tages-/Monats-/Jahres-kWh und Betriebsstunden samt Qualität korrekt; Lücken/Resets nicht als Null; keine Messung ist kein Funktionsausfall |
| PM20 | Referenz-Pi mit entbehrlicher Testkarte: Netzausfall und nächster externer Start | Autostart ohne Bedienung, aktuelle Zeitplanentscheidung, keine alten OFF-Aufträge; Boot auch ohne Jellyfin und Internet möglich, sofern lokale Zeitquelle verfügbar |

Für Full Shutdown sind PM13–PM17/PM20 und die [Tasmota-Sicherheitsprüfungen](TASMOTA_INTEGRATION.md#8-tests-und-freigabekriterien) zwingende Freigabesperren. Ein unbestätigter Versuch gilt nicht als bestanden. Bis dahin bleiben Always On/TV Standby die nutzbaren Zielmodi. [P0–P5 und ihre Abhängigkeiten](../ROADMAP.md#powermanager) legen die spätere Implementierungsreihenfolge fest.

## 10. Weiterführende Dokumentation

- [HDMI-CEC-Steuerung und Fernbedienung](HDMI_CEC.md)
- [Tasmota, externe Stromsteuerung und Energie](TASMOTA_INTEGRATION.md)
- [Prüfplan und Abschlussprotokoll](TEST_PLAN.md)
- [README mit Gesamtplanung](../README.md)
- [Designguide für die TV-Bedienung](../DESIGNGUIDE.md)

Technische Quellen und deren Grenzen sind in den jeweiligen Adapterkonzepten verlinkt. Firmware, Hardware und Bibliotheksversionen müssen vor der Implementierung erneut am Zielsystem geprüft werden.
