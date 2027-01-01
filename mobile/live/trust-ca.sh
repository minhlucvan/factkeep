#!/usr/bin/env bash
# Trust a lab CA in a userdebug Android emulator's system CA store (round 24, HTTPS loopback lab).
#
# Usage: mobile/live/trust-ca.sh --ca FILE [--serial SERIAL] [--reboot]
#   --ca      the local CA certificate (PEM) from mobile/live/serve-tls.sh (e.g. DIR/tls/ca.pem)
#   --serial  adb serial (default: emulator-5554)
#   --reboot  reboot the emulator afterwards so the certificate store reads the new CA
#
# ONLY for a local userdebug emulator started with -writable-system. Never run this against a
# physical device or a store build: it changes the emulator's system partition (overlayfs) so
# that emulator trusts the lab CA. The emulator's original image is not changed.
set -euo pipefail
CA=""
SERIAL="emulator-5554"
REBOOT=0
while [ $# -gt 0 ]; do
  case "$1" in
    --ca) CA="${2:?--ca needs a certificate}"; shift 2 ;;
    --serial) SERIAL="${2:?--serial needs a value}"; shift 2 ;;
    --reboot) REBOOT=1; shift ;;
    -h|--help) sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) echo "[trust-ca] unknown argument $1" >&2; exit 2 ;;
  esac
done
[ -n "$CA" ] && [ -s "$CA" ] || { echo "[trust-ca] --ca FILE is required" >&2; exit 2; }
ADB="${ADB:-$(command -v adb || true)}"
[ -n "$ADB" ] || { echo "[trust-ca] set ADB=/path/to/adb (host toolchain platform-tools)" >&2; exit 2; }
HASH="$(openssl x509 -in "$CA" -subject_hash_old -noout)"
echo "[trust-ca] $SERIAL: CA $(openssl x509 -in "$CA" -noout -subject) -> /system/etc/security/cacerts/$HASH.0"
"$ADB" -s "$SERIAL" root >/dev/null 2>&1 || true
sleep 2
if ! "$ADB" -s "$SERIAL" shell id 2>/dev/null | grep -q 'uid=0'; then
  echo "[trust-ca] adb root failed; this needs a userdebug/eng emulator" >&2; exit 1
fi
REMOUNT="$("$ADB" -s "$SERIAL" remount 2>&1 || true)"
if ! echo "$REMOUNT" | grep -qiE 'overlay|remount succeeded|success'; then
  echo "$REMOUNT" | tail -3 >&2
  echo "[trust-ca] adb remount failed; restart the emulator with -writable-system (see mobile/live/README.md)" >&2
  exit 1
fi
"$ADB" -s "$SERIAL" push "$CA" "/system/etc/security/cacerts/$HASH.0" >/dev/null
"$ADB" -s "$SERIAL" shell "chmod 644 /system/etc/security/cacerts/$HASH.0; restorecon /system/etc/security/cacerts/$HASH.0 2>/dev/null || true; ls -lZ /system/etc/security/cacerts/$HASH.0" | tr -d '\r'
echo "[trust-ca] installed. A running app process may need a restart (force-stop); the system cert store reads its directory at boot."
if [ "$REBOOT" = "1" ]; then
  echo "[trust-ca] rebooting $SERIAL..."
  "$ADB" -s "$SERIAL" reboot
  "$ADB" -s "$SERIAL" wait-for-device
  for _ in $(seq 1 120); do [ "$("$ADB" -s "$SERIAL" shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" = "1" ] && break; sleep 2; done
  echo "[trust-ca] booted=$("$ADB" -s "$SERIAL" shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')"
  echo "[trust-ca] if the system store is not mounted after the reboot, run: adb root; adb remount; ls /system/etc/security/cacerts/$HASH.0"
fi
