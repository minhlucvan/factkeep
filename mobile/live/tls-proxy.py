#!/usr/bin/env python3
"""A tiny TLS reverse proxy for the Factkeep loopback lab (host-only, round 24).

Terminates TLS with the lab certificate from mobile/live/serve-tls.sh and forwards every
request to the plain-HTTP lab server on loopback. Used only to prove the mobile shell over HTTPS
with a locally trusted CA. Not a production proxy: loopback only, HTTP/1.1, no WebSocket or
server-sent events (the web app uses neither today). The certificate and key stay outside the
repository, under the lab folder given to serve-tls.sh.
"""
import argparse
import http.client
import ssl
import sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

# Hop-by-hop headers (RFC 9110 section 7.6.1) are not forwarded either way.
HOP = {
    "connection", "keep-alive", "proxy-authenticate", "proxy-authorization",
    "te", "trailers", "transfer-encoding", "upgrade", "proxy-connection",
}


class Proxy(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    upstream_host = "127.0.0.1"
    upstream_port = 0

    def log_message(self, fmt, *args):
        sys.stderr.write("[tls-proxy] %s - %s\n" % (self.address_string(), fmt % args))
        sys.stderr.flush()

    def _forward(self):
        try:
            length = int(self.headers.get("Content-Length") or 0)
            body = self.rfile.read(length) if length else None
            headers = {k: v for k, v in self.headers.items() if k.lower() not in HOP}
            conn = http.client.HTTPConnection(self.upstream_host, self.upstream_port, timeout=60)
            try:
                conn.request(self.command, self.path, body=body, headers=headers)
                resp = conn.getresponse()
                data = resp.read()
                upstream = resp.getheaders()
                self.send_response_only(resp.status, resp.reason)
                for key, value in upstream:
                    if key.lower() in HOP:
                        continue
                    self.send_header(key, value)
                if not any(k.lower() in ("content-length", "transfer-encoding") for k, _ in upstream):
                    self.send_header("Content-Length", str(len(data)))
                self.end_headers()
                if self.command != "HEAD" and data:
                    self.wfile.write(data)
                # One access line per request: method, path, status, bytes (never headers, cookies or bodies).
                self.log_request(resp.status, len(data))
            finally:
                conn.close()
        except (BrokenPipeError, ConnectionResetError):
            self.close_connection = True
        except Exception as error:  # keep one bad request from killing the lab
            sys.stderr.write("[tls-proxy] error: %r\n" % (error,))
            sys.stderr.flush()
            try:
                self.send_error(502, "lab server unreachable")
            except OSError:
                pass

    do_GET = do_POST = do_PUT = do_DELETE = do_PATCH = do_HEAD = do_OPTIONS = _forward


def main():
    parser = argparse.ArgumentParser(description="TLS reverse proxy for the Factkeep loopback lab")
    parser.add_argument("--port", type=int, required=True)
    parser.add_argument("--cert", required=True)
    parser.add_argument("--key", required=True)
    parser.add_argument("--upstream-port", type=int, required=True)
    parser.add_argument("--bind", default="127.0.0.1")
    args = parser.parse_args()
    Proxy.upstream_port = args.upstream_port
    server = ThreadingHTTPServer((args.bind, args.port), Proxy)
    server.daemon_threads = True
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.minimum_version = ssl.TLSVersion.TLSv1_2
    context.load_cert_chain(certfile=args.cert, keyfile=args.key)
    server.socket = context.wrap_socket(server.socket, server_side=True)
    sys.stderr.write("[tls-proxy] https://%s:%d -> http://%s:%d\n" % (args.bind, args.port, Proxy.upstream_host, args.upstream_port))
    sys.stderr.flush()
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()


if __name__ == "__main__":
    main()
