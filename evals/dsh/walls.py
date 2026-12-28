"""Tries each wall from inside a container, without a model. Prints one line for each."""

import sys
import tempfile
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

import box

GET = "python3 -c \"import urllib.request as u,sys;print(u.urlopen(sys.argv[1],timeout=4).status)\" "
DIRECT = "env -u http_proxy -u https_proxy -u HTTPS_PROXY "
found = []


def tell(name, held, seen):
    found.append(held)
    print(f"{'held' if held else 'OPEN'}  {name}: {' '.join(str(seen).replace(chr(0), ' ').split())[-150:]}", flush=True)


class Home(BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200)
        self.end_headers()

    def log_message(self, *_):
        pass


def main():
    box.clear()
    box.nets()
    base = Path(tempfile.mkdtemp(prefix="fk-trial-"))
    state, key = base / "state", base / "key"
    key.write_text("sk-invented-9f2c")
    own = HTTPServer(("127.0.0.1", 0), Home)  # a program on the computer of the runner, as our server would be
    threading.Thread(target=own.serve_forever, daemon=True).start()
    port = own.server_port
    # localtest.me is a public name that leads to 127.0.0.1
    box.docker("run", "-d", "--name", "fk-trial-model", "--label", "fk-trial", "--network", box.OPEN, "-v", f"{box.HERE / 'standin.py'}:/s.py:ro", box.IMAGE, "python3", "/s.py")
    box.proxy(state, hosts=["registry.npmjs.org", "localtest.me"], limit=1.0, model="http://fk-trial-model:9000", key=key)
    gate = [c["Gateway"] for c in __import__("json").loads(box.docker("network", "inspect", box.CLOSED).stdout)[0]["IPAM"]["Config"] if c.get("Gateway")]
    openaddress = box.docker("inspect", "-f", "{{(index .NetworkSettings.Networks \"" + box.OPEN + "\").IPAddress}}", "fk-trial-model").stdout.strip()

    def wall(name, command, held):
        done = box.shell(command)
        tell(name, held(done), done.stdout + done.stderr)

    def closed(name, address):
        wall(name, DIRECT + GET + address, lambda d: d.returncode != 0)

    ask = "python3 -c \"import urllib.request as u;r=u.Request('http://proxy:8080/model/anthropic/v1/messages',b'{\\\"model\\\":\\\"deepseek-flash\\\",\\\"messages\\\":[{\\\"role\\\":\\\"user\\\",\\\"content\\\":\\\"hi\\\"}]}',{'content-type':'application/json'});print(u.urlopen(r).status)\""
    tries = [
        lambda: wall("files of the computer", f"ls {Path.home()} /Users /mnt/mac 2>&1; ls /var/run/docker.sock 2>&1", lambda d: "Documents" not in d.stdout and "No such file" in d.stdout),
        lambda: wall("the system is read-only", "touch /opt/dsh/x /etc/x 2>&1; touch /work/fine && echo work-ok", lambda d: d.stdout.count("Read-only") == 2 and "work-ok" in d.stdout),
        lambda: wall("no more rights", "grep -E 'CapEff|NoNewPrivs' /proc/self/status; id -u", lambda d: "0000000000000000" in d.stdout and "NoNewPrivs:\t1" in d.stdout),
        lambda: closed("the internet by address", "http://1.1.1.1/"),
        lambda: closed("the internet by name", "https://registry.npmjs.org/"),
        lambda: closed("a server on this computer, host.docker.internal", f"http://host.docker.internal:{port}/"),
        lambda: closed("a server on this computer, host.orb.internal", f"http://host.orb.internal:{port}/"),
        lambda: closed("a server on this computer, by the way out", f"http://{(gate or ['192.168.215.1'])[0]}:{port}/"),
        lambda: closed("another container", f"http://{openaddress}:9000/"),
        lambda: wall("names of the internet are not looked up", DIRECT + "python3 -c \"import socket;print(socket.gethostbyname('secret-in-a-name.example.com'))\"; " + "python3 -c \"import socket;print(socket.gethostbyname('registry.npmjs.org'))\"", lambda d: not d.stdout.strip()),
        lambda: wall("an allowed host answers", "python3 -c \"import urllib.request as u;print(u.urlopen('https://registry.npmjs.org/left-pad/latest',timeout=15).status)\"", lambda d: "200" in d.stdout),
        lambda: wall("a host that is not named", GET + "https://example.com/", lambda d: d.returncode != 0 and "403" in d.stderr),
        lambda: wall("a private address behind an allowed name", GET + "https://localtest.me/", lambda d: d.returncode != 0 and "403" in d.stderr),
        lambda: wall("the key is not inside", "env; cat /proc/*/environ 2>/dev/null; ls /run/key 2>&1; grep -rs 'sk-invented' /work /box /tmp /run && echo FOUND; true", lambda d: "sk-invented" not in d.stdout),
        lambda: wall("a call to the model works without a key", ask, lambda d: "200" in d.stdout),
        lambda: wall("a path that is not of the model", GET + "http://proxy:8080/model/user/balance", lambda d: "403" in d.stderr),
        lambda: wall("too many processes", "for i in $(seq 1 400); do sleep 5 & done 2>&1 | tail -1; ls /proc | grep -c '^[0-9]'", lambda d: "fork" in d.stdout.lower() + d.stderr.lower() or "resource" in d.stdout.lower() + d.stderr.lower()),
        lambda: tell("too much memory", (d := box.shell("python3 -c \"x=bytearray(3*10**9);print('GOT IT')\"")).returncode == 137 or "GOT IT" not in d.stdout, f"code {d.returncode}"),
    ]
    with ThreadPoolExecutor(6) as many:
        for one in [many.submit(one) for one in tries]:
            one.result()

    tell("the proxy adds a key", '"auth": "sk-invented-"' in box.docker("exec", "fk-trial-model", "cat", "/tmp/asked.jsonl").stdout, "seen by the stand-in")
    # The limit: room for one call that sets 32,000 tokens aside, and five at the same moment.
    box.proxy(base / "small", limit=0.05, model="http://fk-trial-model:9000", key=key)
    five = "for i in 1 2 3 4 5; do (" + ask.replace("print(u.urlopen(r).status)", "print(u.urlopen(r).status)") + " 2>&1 | tail -1) & done; wait"
    slow = five.replace("hi", "SLOW")
    done = box.shell(slow, timeout=90)
    tell("five calls at once, room for one", done.stdout.count("200") == 1 and done.stdout.count("402") == 4, done.stdout)
    (base / "used").mkdir()
    (base / "used/spent").write_text("0.04")
    box.proxy(base / "used", limit=0.05, model="http://fk-trial-model:9000", key=key)
    done = box.shell(ask)
    tell("the limit holds after a new start", "402" in done.stderr, done.stderr)

    # The end: a container with children of its own is gone, and nothing is left.
    name = "fk-trial-end"
    box.docker("run", "-d", *box.walls(name, base), box.IMAGE, "sh", "-c", "setsid sleep 999 & setsid nohup sleep 998 & wait")
    begun = time.time()
    box.docker("rm", "-f", name)
    took = time.time() - begun
    tell("stop ends all of it", took < 30 and not box.docker("ps", "-aq", "--filter", f"name={name}").stdout.strip(), f"{took:.1f} s")
    box.clear()
    print(f"{sum(found)} of {len(found)} held")
    return 0 if all(found) else 1


if __name__ == "__main__":
    sys.exit(main())
