#!/usr/bin/env bash
# Runs the Factkeep loopback lab behind a TLS reverse proxy with a local CA (host-only; round 24).
#
# Usage: mobile/live/serve-tls.sh [--dir DIR] [--port TLS_PORT] [--lab-port LAB_PORT] [--ca-dir DIR]
#   --dir       where the lab folder goes (default: a fresh folder under /tmp)
#   --port      loopback TLS port (default: the next free one)
#   --lab-port  loopback plain-HTTP port behind the proxy (default: the next free one)
#   --ca-dir    where the local CA and leaf certificate live (default: DIR/tls)
#
# It prints the HTTPS origin, the key file, the CA certificate path and fingerprint, and the
# Android system-store file name, then runs until Ctrl-C. The folder, keys and certificates are
# expendable and stay outside the repository. This is a host-only lab against 127.0.0.1; it is
# not a production proxy and not an iOS/Android build. To trust the CA in a userdebug emulator:
#   mobile/live/trust-ca.sh --ca DIR/tls/ca.pem
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"
DIR=""
PORT=""
LAB_PORT=""
CADIR=""
while [ $# -gt 0 ]; do
  case "$1" in
    --dir) DIR="${2:?--dir needs a folder}"; shift 2 ;;
    --port) PORT="${2:?--port needs a number}"; shift 2 ;;
    --lab-port) LAB_PORT="${2:?--lab-port needs a number}"; shift 2 ;;
    --ca-dir) CADIR="${2:?--ca-dir needs a folder}"; shift 2 ;;
    -h|--help) sed -n '2,18p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) echo "[live-tls] unknown argument $1" >&2; exit 2 ;;
  esac
done

free_port() { python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1]); s.close()'; }
if [ -z "$DIR" ]; then DIR="$(mktemp -d "${TMPDIR:-/tmp}/fk-live-tls.XXXXXX")"; fi
mkdir -p "$DIR"; chmod 700 "$DIR"
if [ -z "$PORT" ]; then PORT="$(free_port)"; fi
if [ -z "$LAB_PORT" ]; then LAB_PORT="$(free_port)"; fi
if [ -z "$CADIR" ]; then CADIR="$DIR/tls"; fi
CADIR="$(cd "$(dirname "$CADIR")" && pwd)/$(basename "$CADIR")"
mkdir -p "$CADIR"; chmod 700 "$CADIR"

# A local CA and a leaf certificate for 127.0.0.1 / localhost. RSA 2048, 30 days, SHA-256.
# The private keys stay in the lab folder and are never copied into the repository.
if [ ! -s "$CADIR/ca.pem" ] || [ ! -s "$CADIR/leaf.pem" ] || [ ! -s "$CADIR/ca.key" ] || [ ! -s "$CADIR/leaf.key" ]; then
  cat > "$CADIR/ca.cnf" <<'CNF'
[req]
distinguished_name = dn
x509_extensions = v3_ca
prompt = no
[dn]
CN = Factkeep Lab CA (local only)
O = Factkeep lab
[v3_ca]
basicConstraints = critical, CA:TRUE
keyUsage = critical, keyCertSign, cRLSign
subjectKeyIdentifier = hash
CNF
  cat > "$CADIR/leaf.cnf" <<'CNF'
[req]
distinguished_name = dn
prompt = no
[dn]
CN = 127.0.0.1
O = Factkeep lab
CNF
  cat > "$CADIR/leaf-ext.cnf" <<'CNF'
basicConstraints = critical, CA:FALSE
keyUsage = critical, digitalSignature, keyEncipherment
extendedKeyUsage = serverAuth
subjectAltName = IP:127.0.0.1, DNS:localhost
subjectKeyIdentifier = hash
authorityKeyIdentifier = keyid, issuer
CNF
  openssl req -x509 -newkey rsa:2048 -nodes -keyout "$CADIR/ca.key" -out "$CADIR/ca.pem" -days 30 -sha256 -config "$CADIR/ca.cnf" >/dev/null 2>&1
  openssl req -newkey rsa:2048 -nodes -keyout "$CADIR/leaf.key" -out "$CADIR/leaf.csr" -config "$CADIR/leaf.cnf" >/dev/null 2>&1
  openssl x509 -req -in "$CADIR/leaf.csr" -CA "$CADIR/ca.pem" -CAkey "$CADIR/ca.key" -CAcreateserial -out "$CADIR/leaf.pem" -days 30 -sha256 -extfile "$CADIR/leaf-ext.cnf" >/dev/null 2>&1
  rm -f "$CADIR/leaf.csr"
  chmod 600 "$CADIR/ca.key" "$CADIR/leaf.key"
fi
HASH="$(openssl x509 -in "$CADIR/ca.pem" -subject_hash_old -noout)"
CA_SHA="$(shasum -a 256 "$CADIR/ca.pem" | cut -d' ' -f1)"

# The plain-HTTP lab server behind the proxy, in the server's --behind-tls-proxy mode
# (https Origin, __Host-factkeep Secure cookie, Secure session rules).
mobile/live/serve.sh --dir "$DIR" --port "$LAB_PORT" --behind-tls-proxy > "$DIR/lab.out" 2>&1 &
LAB_PID=$!
PROXY_PID=""
cleanup() { [ -n "$PROXY_PID" ] && kill "$PROXY_PID" 2>/dev/null || true; kill "$LAB_PID" 2>/dev/null || true; }
trap cleanup EXIT INT TERM
for _ in $(seq 1 300); do curl -fsS --max-time 1 "http://127.0.0.1:$LAB_PORT/healthz" >/dev/null 2>&1 && break; sleep 0.1; done
if ! curl -fsS --max-time 1 "http://127.0.0.1:$LAB_PORT/healthz" >/dev/null 2>&1; then
  echo "[live-tls] the HTTP lab did not start; see $DIR/lab.out" >&2; exit 1
fi

python3 mobile/live/tls-proxy.py --port "$PORT" --cert "$CADIR/leaf.pem" --key "$CADIR/leaf.key" --upstream-port "$LAB_PORT" > "$DIR/proxy.log" 2>&1 &
PROXY_PID=$!
for _ in $(seq 1 100); do curl -fsS --max-time 1 --cacert "$CADIR/ca.pem" "https://127.0.0.1:$PORT/healthz" >/dev/null 2>&1 && break; sleep 0.1; done
if ! curl -fsS --max-time 1 --cacert "$CADIR/ca.pem" "https://127.0.0.1:$PORT/healthz" >/dev/null 2>&1; then
  echo "[live-tls] the TLS proxy did not answer; see $DIR/proxy.log" >&2; exit 1
fi

echo "[live-tls] https origin  https://127.0.0.1:$PORT"
echo "[live-tls] lab server    http://127.0.0.1:$LAB_PORT (proxied; reach it through TLS only from the device)"
echo "[live-tls] data          $DIR"
echo "[live-tls] key file      $DIR/person.key   (people/ana, manage)"
echo "[live-tls] CA cert       $CADIR/ca.pem   sha256 $CA_SHA"
echo "[live-tls] system name   $HASH.0   (Android system CA store file name)"
echo "[live-tls] trust (emulator, userdebug, -writable-system): mobile/live/trust-ca.sh --ca $CADIR/ca.pem"
echo "[live-tls] host check    curl --cacert $CADIR/ca.pem https://127.0.0.1:$PORT/healthz"
echo "[live-tls] Ctrl-C stops the proxy and the lab server."
wait "$PROXY_PID"
