#!/bin/sh
# Interactive administrative helper. Secrets are entered only in NetworkManager.
set -eu
PATH=/usr/sbin:/usr/bin:/sbin:/bin
export PATH

usage() {
    printf 'Aufruf: sudo sh tools/setup_wifi.sh [LAND]\nOhne LAND wird der Ländercode im Terminal abgefragt.\n'
}
if [ "$#" -gt 1 ]; then usage; exit 2; fi
country=${1-}
if [ "$(id -u)" -ne 0 ]; then
    printf 'Die WLAN-Einrichtung benötigt sudo; das Passwort nur im Terminal eingeben.\n' >&2
    exit 2
fi
if [ ! -t 0 ] || [ ! -t 1 ]; then
    printf 'Bitte direkt in einer interaktiven Pi-/SSH-Konsole ausführen.\n' >&2
    exit 2
fi
if [ -z "$country" ]; then
    printf 'WLAN-Ländercode (zwei Großbuchstaben, Deutschland: DE): '
    IFS= read -r country
fi
case "$country" in
    [A-Z][A-Z]) ;;
    *) printf 'Ungültiger Ländercode; abgebrochen.\n' >&2; exit 2 ;;
esac
for tool in raspi-config nmcli rfkill; do
    command -v "$tool" >/dev/null || { printf 'Werkzeug fehlt: %s\n' "$tool" >&2; exit 1; }
done
printf 'WLAN-Land: %s\nLAN-Verbindung bleibt eingerichtet.\n' "$country"
printf 'WLAN-Name (SSID): '
IFS= read -r ssid
if [ -z "$ssid" ]; then printf 'Kein WLAN-Name angegeben; abgebrochen.\n' >&2; exit 2; fi
raspi-config nonint do_wifi_country "$country"
rfkill unblock wifi
nmcli radio wifi on
printf 'Warte auf den ersten WLAN-Scan ...\n'
attempt=0
while ! nmcli --wait 10 device wifi rescan ifname wlan0; do
    attempt=$((attempt + 1))
    if [ "$attempt" -ge 5 ]; then
        printf 'WLAN-Scan nicht bereit. LAN bleibt verfügbar; Einrichtung später erneut starten.\n' >&2
        exit 1
    fi
    sleep 2
done
# Rescan schedules a scan; wait until the requested SSID has reached the cache.
attempt=0
while ! nmcli --escape no -t -f SSID device wifi list --rescan no ifname wlan0 | grep -Fxq -- "$ssid"; do
    attempt=$((attempt + 1))
    if [ "$attempt" -ge 10 ]; then
        printf 'Das WLAN wurde nicht gefunden. Name, Reichweite und Sichtbarkeit prüfen.\n' >&2
        exit 1
    fi
    sleep 2
done
printf 'Das WLAN-Passwort jetzt ausschließlich bei NetworkManager eingeben.\n'
nmcli --ask --wait 45 device wifi connect "$ssid" ifname wlan0
printf '\nWLAN-Verbindung:\n'
nmcli -f GENERAL.STATE,GENERAL.CONNECTION,IP4.ADDRESS,IP4.GATEWAY device show wlan0
printf '\nLAN bleibt unverändert. Verbindung über WLAN vor dem Umstellen des Pi prüfen.\n'
