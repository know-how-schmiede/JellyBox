# Menü: Ausschalten und Netzwerkadressen

Aktuelle Projektversion: [version.md](../version.md). Tatsächliche Prüfungen und Installation: [Prüfplan](TEST_PLAN.md#35-menü-ausschalten-und-netzwerkadressen).

Am bestätigten Testgerät hat der Nutzer die Systemberechtigung eingerichtet und Ausschaltfunktion sowie IP-Anzeige bestätigt. Ein anschließender neuer Boot mit aktiver geprüfter App ist nachgewiesen. Die einmalige Berechtigungseinrichtung ist dort abgeschlossen. Spezifische Nachtests und Grenzen stehen im [Prüfplan](TEST_PLAN.md#35-menü-ausschalten-und-netzwerkadressen).

Für das neue Testimage 0.1.33 bestätigt der Nutzer zusätzlich das funktionierende
Abschalten direkt nach dem Hochfahren ohne die frühere SSH-Nacharbeit. Ein
anschließender manueller Wiederanlauf nach dieser Probe wurde noch nicht gemeldet.
[Image-Abnahme](TEST_PLAN.md#52-ausschalten-direkt-im-frischen-image).

## Bedienung

„JellyBox ausschalten“ ist sowohl in der lokalen Testmediathek als auch am Ende der Aktionsliste jeder Jellyfin-Menüseite erreichbar. Während eines Films zuerst die Wiedergabe über Zurück/Stopp beenden. Im Ausschaltfenster ist „Abbrechen“ vorausgewählt. Rechts/Runter wählt „Jetzt ausschalten“, OK bestätigt. Zurück bricht ab. Ein gehaltener Bestätigungsknopf oder Play/Pause darf keinen Shutdown auslösen.

JellyBox wartet vor dem OS-Auftrag begrenzt auf bereits laufende Serveraufträge und letzte Wiedergabemeldungen. Kommt die Vorbereitung nicht innerhalb von 15 Sekunden zum Abschluss, wird abgebrochen. Die vorhandene Positionssicherung bleibt maßgeblich: lokale Videos mit Zustandsdatei, Jellyfin über Online-Meldungen. Eine erfolgreiche Übertragung jeder Meldung oder dauerhafte Offline-Warteschlange wird damit nicht zugesichert; vollständige H5-Abnahme bleibt offen. Der manuelle Ausschaltauftrag benötigt eine erneute bewusste Auswahl nach einem Fehler.

Der Linux-Adapter fragt im Hintergrund `CanPowerOff` ab und ruft nur bei der Antwort `yes` `PowerOff(false)` über logind auf. Keine erzwungene Abschaltung, keine Kennworteingabe in der App, kein Root-Betrieb der Oberfläche. Berechtigungsfehler, Systemblockaden und Zeitüberschreitungen führen zu einer bedienbaren Fehlermeldung. Ein angenommener Auftrag ist noch kein bestätigter Pi-Halt. Nach dem Herunterfahren ist ein manueller Einschaltvorgang nötig. Schnittstellen: [logind](https://www.freedesktop.org/software/systemd/man/latest/org.freedesktop.login1.html).

Diese Funktion ist ein ausdrücklich bestätigtes manuelles OS-Herunterfahren. Sie aktiviert keine Zeitpläne, keinen CEC-Standby und keine Relais-/Tasmota-Steuerung. Der automatische [Full-Shutdown-Modus](POWER_MANAGER.md) bleibt gesperrt.

## Netzwerkzeile

In derselben Fußzeile wie die zentrale App-Version stehen LAN und WLAN. Die Anzeige liest die aktuellen globalen IPv4-Adressen der bestätigten Pi-Schnittstellen `eth0` und `wlan0` etwa alle drei Sekunden neu. Abgezogenes LAN erscheint als „nicht verbunden“; eine aktive Schnittstelle ohne IPv4 als „keine IP-Adresse“. Fehlgeschlagene Systemabfragen zeigen „nicht verfügbar“ und behalten keine alte Adresse als aktuellen Wert. IP-Adressen sind Laufzeitdaten; keine konkrete Geräteadresse im Quellcode oder Release hinterlegen. IPv6 gehört noch nicht zu dieser Anzeige.

Menü und Bestätigungsfenster skalieren mit der tatsächlichen Fenstergröße. Menüdatei und eingebettetes Logo sind explizite Cargo-Buildabhängigkeiten, damit Änderungen an der Oberfläche nicht als alter generierter Stand im Binärartefakt verbleiben.

## Ausschaltberechtigung im frischen Image

Nach der Nutzerprobe des Images ist die fehlende Berechtigung als Imagefehler
beauftragt: Die gleiche begrenzte Regel wird jetzt beim Image-Bau für den festen
Nutzer jellybox unter `/etc/polkit-1/rules.d/49-jellybox-poweroff.rules` eingerichtet.
Sie gilt ausschließlich für dessen jellybox.service-Cgroup und die beiden
manuellen logind-Power-off-Aktionen. Die App bleibt unprivilegiert. Neue Karten
benötigen dafür keine SSH-Einrichtung. Die Bestätigung im Menü bleibt unverändert.

Der Image-Test fragt echte Polkit-Entscheidungen und loginds CanPowerOff aus der
Benutzerdienst-Cgroup ab, ohne einen Shutdown auszulösen. Gleichnamige Aufrufer
außerhalb des Diensts, andere Nutzer, Neustart und Inhibitor-Umgehung erhalten
keine zusätzliche Freigabe. Echter Pi-Halt und manueller Wiederanlauf bleiben
gesondert nachzuweisen. [Prüfplan](TEST_PLAN.md#52-ausschalten-direkt-im-frischen-image).

## Einmalige Ausschaltberechtigung für ältere Installationen

Ältere Images bis einschließlich 0.1.32 enthalten die Regel noch nicht. Der Benutzerdienst hatte auch auf dem bestätigten Entwicklungs-Pi zunächst keine passwortlose logind-Ausschaltberechtigung; dort ist die Einrichtung inzwischen bestätigt. [poweroff_policy.py](../tools/poweroff_policy.py) erzeugt eine prüfbare Regel für den ausdrücklich angegebenen lokalen Benutzer. Sie erlaubt ausschließlich `power-off` und `power-off-multiple-sessions` aus dessen `jellybox.service`-Cgroup. Neustart, Inhibitor-Umgehung und andere Aufrufer bleiben unverändert. Die App selbst bleibt unprivilegiert.

Vorschau aus dem geprüften Quellstand; Benutzerplatzhalter vor Ausführung durch den bestätigten lokalen Benutzer ersetzen:

```bash
python3 tools/poweroff_policy.py --user BESTAETIGTER_BENUTZER
```

Erst nach Prüfung der konkreten Vorlage lokal auf dem Pi installieren:

```bash
sudo python3 tools/poweroff_policy.py --user BESTAETIGTER_BENUTZER --install
```

Das Passwort ausschließlich selbst in der eigenen Konsole eingeben. Der Installer erstellt `/etc/polkit-1/rules.d/49-jellybox-poweroff.rules`, ersetzt keine abweichende oder verlinkte Datei und führt keinen Shutdown aus. Derselbe unveränderte Inhalt ist wiederholbar. Keine sudo-Regel wird geändert. Nach der Einrichtung Berechtigung und tatsächlichen manuellen Menüablauf getrennt prüfen; kein Halt-/Wiederanlaufnachweis allein aus einer Berechtigungsabfrage ableiten.

## Abstand vor abschließenden Aktionen

Wertelisten erhalten vor Speichern/Verwerfen/Zurück zusätzlich 32 logische
Pixel Abstand; die Einstellungen-Startseite trennt ihre Kategorien ebenso vom
Rückweg. Die Lücke skaliert mit dem Bild, ist kein Fokusziel und verändert die
Tastenfolge nicht. Reine Aktionslisten wie Neuverbinden/Zurück erhalten keine
künstliche Wertegruppe. Der sichtbare Ausschnitt berücksichtigt den Abstand
auch beim Scrollen zu den letzten Aktionen.

## Ausschalten in der Hauptnavigation

In Einstellungen und sämtlichen Unterseiten einschließlich Hilfe, Pi/System,
Serververwaltung, Suche nach Servern und Anmeldung gibt es keinen zusätzlichen
„JellyBox ausschalten“-Footer. Die Tastennavigation endet an der letzten sichtbaren
Aktion; es bleibt kein unsichtbarer Abschaltplatz. Der Hauptmenüeintrag
„Ausschalten“ ist weiter erreichbar und öffnet den vorhandenen Bestätigungsdialog
mit vorausgewähltem Abbrechen. Berechtigungen und tatsächlicher Shutdownablauf
werden dadurch nicht verändert.
