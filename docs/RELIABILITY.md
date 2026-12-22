# Zuverlässigkeit und Wiederherstellung

Aktuelle Projektversion: [version.md](../version.md). Nutzeranforderung vom
22.12.2026: Der gesamte Ablauf soll sicher und robust sein und nicht an
Zeitüberschreitungen enden. Diese Vorgabe betrifft CEC, Übertragung, Prüfungen
und den Versionswechsel. Die folgenden Kriterien sind verbindliche Ziele;
der jeweilige Implementierungs- und Prüfstand steht im
[Prüfplan](TEST_PLAN.md#44-zuverlässigkeit-und-wiederherstellung).

## Grundregel

Einzelne Geräte-, Netzwerk- und Prozessaufrufe brauchen Zeitgrenzen, damit sie
die Oberfläche und den weiteren Betrieb nicht unbegrenzt blockieren. Eine
Zeitüberschreitung muss in einen bekannten, wiederherstellbaren Zustand führen.
Sie darf weder als Erfolg gelten noch ungeprüfte Wiederholungen schreibender
Aktionen auslösen. Längeres Warten allein ist kein Nachweis von Zuverlässigkeit.

| Ergebnis eines Aufrufs | Erforderliche Behandlung |
| --- | --- |
| Erfolgreich und nachgeprüft | Zustand übernehmen; Nachweis protokollieren |
| Lesender Aufruf ohne Antwort | Ursache/Zustand erfassen; mit begrenzter Last erneut prüfen; Oberfläche bleibt bedienbar |
| Schreibender Aufruf sicher nicht gestartet | Nach Behebung der Ursache denselben konkret autorisierten Auftrag fortsetzen |
| Schreibender Aufruf möglicherweise ausgeführt | Tatsächlichen Zielzustand auslesen; keine blinde Wiederholung |
| Aktueller Zielzustand nicht feststellbar | Als unbestätigt kennzeichnen und sicher warten; weder Erfolg noch erfolgte Rückkehr behaupten |
| Dauerhaft fehlende Voraussetzung | Verständlichen Zustand mit nächstem möglichen Schritt anzeigen; übrigen Betrieb erhalten |

## CEC und Fernbedienung

- Eingabe und Oberfläche bleiben unabhängig von einer ausstehenden CEC-Antwort
  bedienbar. Ein funktionierendes Eingabegerät darf nicht auf den Abschluss
  einer längeren Quellenanmeldung warten müssen. USB bleibt verfügbar.
- TV aus, TV im Übergang, fehlender Adapter, verlorene HDMI-Verbindung,
  geänderte Gerätezuordnung und fehlende Antwort sind unterschiedliche Zustände.
  Ein sichtbares HDMI-Bild allein belegt weder TV-On-Antwort noch Tastenempfang.
- Ein abgelaufenes Wartefenster darf einen noch erforderlichen Verbindungsauftrag
  nicht unbemerkt als erledigt verbuchen. Wiederkehr und ausdrücklich angeforderte
  Neuverbindung benötigen einen definierten Fortsetzungspfad und Status.
- Wiederholte Statusabfragen müssen Last und Protokollmenge begrenzen, etwa durch
  wachsende Abstände. Es gibt genau einen Eigentümer und keinen unbegrenzten
  Vorrat an parallelen Helfern oder Einrichtungsaufträgen.
- Quellenmeldungen sind von lesenden Statusabfragen getrennt. Weiterhin höchstens
  eine Quellenmeldung je App-Aktivierung beziehungsweise ausdrücklicher
  Neuverbindung, nur nach frischem TV-On und erneut geprüfter Zuordnung. Eine
  möglicherweise bereits gesendete Meldung wird nicht automatisch wiederholt.
- Späte Antworten dürfen keine veralteten Aufträge nach Abbruch, Neuverbindung
  oder Gerätewechsel ausführen. Insbesondere darf eine spätere TV-On-Antwort
  nach manueller Wahl einer anderen Quelle kein ungefragtes Zurückholen auslösen.
- Allgemeine TV-Wake-/Standby-Befehle und PowerManager-Quellensteuerung bleiben
  gesonderte Aufgaben. Kein zweiter Übersetzer für Fernbedienungstasten neben
  dem Kernel-RC-/evdev-Pfad. Erweiterungen zur Erkennung einer Quellenwahl sind
  vor einer Implementierung gegen diese Grenzen zu prüfen.

Die Startwartephase des installierten Stands ist ein vorhandener Teilnachweis.
Sie garantiert keine Wiederherstellung nach beliebig später TV-Rückkehr. Solange
eine sichere automatische Fortsetzung nicht nachgewiesen ist, muss dieser
Rest offen ausgewiesen werden. Details: [HDMI-CEC](HDMI_CEC.md).

## Übertragung, Prüfungen und Versionswechsel

- Vor jedem schreibenden Schritt Quelle, Ziel, Version und Quellkennung festhalten.
  Nur vollständige, geprüfte Artefakte dürfen aktiviert werden. Übertragungsabbruch
  oder Buildfehler verändern die aktive Version nicht.
- Gleichzeitige Versionswechsel ausschließen. Der bestätigte Vorgänger und die
  Informationen zur Wiederherstellung dürfen nicht durch einen erneuten Versuch
  eines noch ungeklärten Wechsels überschrieben werden.
- Unterbrechungen benötigen einen dauerhaft nachvollziehbaren Ablaufzustand.
  Nach Wiederverbindung zuerst Link, Unit, Dienstzustand, tatsächlich laufende
  Binärdatei, Version und Hash abgleichen. Bereits abgeschlossene Schritte nicht
  erneut ausführen, wenn der konkrete Auftrag unverändert ist.
- Bei gescheitertem Kandidaten geordnet zum geprüften Vorgänger zurückkehren.
  Auch die Rückkehr selbst prüfen. Scheitert sie oder bleibt ihr Ergebnis unklar,
  den Zustand ausdrücklich als nicht bestätigt melden und nachvollziehbare
  Wiederherstellung ermöglichen.
- Sitzungen, Einstellungen und Wiedergabestand außerhalb des austauschbaren
  Programmbestands erhalten. Ein erfolgreich gestarteter Dienst ist keine
  Bild-, Ton-, Fernbedienungs- oder Standby-Abnahme.
- Freigabezeitüberschreitung vor Prozessstart, SSH-Verbindungsfehler,
  unterbrochener bereits gestarteter Remoteauftrag und Geräteantwort ohne
  Bestätigung werden getrennt erfasst. Externe Freigabesysteme lassen sich aus
  dem Projekt weder umgehen noch verlässlich steuern. Ausbleibende Freigabe
  autorisiert keine Ausführung; ein ungeklärter Remoteausgang autorisiert keine
  blinde Wiederholung.

Der vorhandene Installer schützt den Versionslink und hält den Vorgänger für
eine Rückkehr bereit. Eine vollständige unterbrechungsfeste Transaktion mit
Sperre und geprüftem Wiederanlauf ist damit noch nicht belegt. Verfahren und
Grenzen: [Entwicklungsanleitung](DEVELOPMENT.md#3-ablauf-eines-testupdates).

## Erforderliche Nachweise

Gezielte Fehlerprüfungen müssen langsame und ausbleibende Antworten, Abbruch,
späte Antworten, Kabel-/Gerätewechsel, TV-Standby und Rückkehr sowie unterbrochene
Übertragung, Aktivierung und Rückkehr abdecken. Wiederholungen dürfen keine
doppelten Aktionen, Quellenkämpfe, verlorenen Sitzungen oder unkontrollierten
Hintergrundprozesse erzeugen. Reale Gerätebeobachtung bleibt für Tasten, Bild,
Ton und Standby-Rückkehr erforderlich. Ergebnisse einzeln im Prüfplan erfassen;
geplante Prüfungen gelten nicht als bestanden.
