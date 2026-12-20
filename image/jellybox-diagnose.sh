#!/bin/sh
# Read-only diagnostics; run on the Pi with: bash /boot/firmware/jellybox-diagnose.sh
set -eu
printf '%s\n' 'JellyBox bootstrap diagnostics (no hardware acceptance implied)'
printf '\nModel: '
if [ -r /proc/device-tree/model ]; then
    tr -d '\000' < /proc/device-tree/model
    printf '\n'
else
    printf '%s\n' 'unavailable; run this on the Raspberry Pi'
fi
printf '\nArchitecture: '
uname -m
printf '\nKernel: '
uname -r
printf '\nMemory:\n'
free -h
printf '\nRoot and boot storage:\n'
df -h / /boot/firmware
printf '\nOS:\n'
cat /etc/os-release
printf '\nSSH service:\n'
systemctl is-active ssh || true
printf '\nBuild marker:\n'
cat /boot/firmware/jellybox-build.json
