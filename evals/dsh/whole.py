"""One real task from the beginning to the end: a server, a runner, and `dsh` in the container of the bundle `kits/dsh`.

`whole.py` takes a stand-in for the model, which costs nothing. `whole.py --key FILE --tokens 300000` takes the real one,
and the proxy holds it to that many tokens. Needs the images `factkeep-linux` and `factkeep-dsh`, and `target/debug/factkeep`.
"""

import argparse
import json
import os
import re
import shutil
import subprocess
import tempfile
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FACTKEEP = ROOT / "target/debug/factkeep"
REPORT = "# Order milk\n\nMilk is enough for a few days. The best month was 2026-05.\n"
asked = []
kill = False


class Model(BaseHTTPRequestHandler):
    """Reads the task with the shell, tries to look around, hands in over MCP and ends."""

    def log_message(self, *_):
        pass

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["content-length"])))
        asked.append(body)
        text = json.dumps(body["messages"])
        results = text.count('"tool_result"')
        names = [tool.get("name", "") for tool in body.get("tools", [])]
        shell = next((name for name in names if name.lower() == "bash"), None)
        push = next((name for name in names if name.endswith("push")), None)
        said = "".join(part.get("text", "") for m in body["messages"] for part in (m["content"] if isinstance(m["content"], list) else [{"text": m["content"]}]))
        held, key = re.search(r"^held: (.*)$", said, re.M), re.search(r'^key: "(.*)"$', said, re.M)
        block, delta, why = {"type": "text", "text": ""}, {"type": "text_delta", "text": "Handed in."}, "end_turn"
        if kill:
            steps = [(shell, {"command": "setsid sleep 300 & sleep 300", "description": "wait"})]
        else:
            steps = [(shell, {"command": "cat task/TASK.md; ls -R task/inputs; env | sort; id -u", "description": "read the task"}),
                     (push, held and key and {"held": json.loads(held[1]), "done": True, "note": "One page",
                                              "documents": [{"key": key[1], "title": "For the owner", "markdown": REPORT}]})]
        if held and results < len(steps) and steps[results][0]:
            name, given = steps[results]
            block = {"type": "tool_use", "id": f"toolu_{time.time_ns()}", "name": name, "input": {}}
            delta, why = {"type": "input_json_delta", "partial_json": json.dumps(given)}, "tool_use"
        head = {"id": "msg_x", "type": "message", "role": "assistant", "model": body.get("model"), "content": [], "stop_reason": None,
                "stop_sequence": None, "usage": {"input_tokens": 1000, "cache_read_input_tokens": 0, "cache_creation_input_tokens": 0, "output_tokens": 1}}
        events = [{"type": "message_start", "message": head}, {"type": "content_block_start", "index": 0, "content_block": block},
                  {"type": "content_block_delta", "index": 0, "delta": delta}, {"type": "content_block_stop", "index": 0},
                  {"type": "message_delta", "delta": {"stop_reason": why, "stop_sequence": None}, "usage": {"output_tokens": 50}}, {"type": "message_stop"}]
        whole = json.dumps({**head, "content": [{"type": "text", "text": "ok"}], "stop_reason": "end_turn"})
        stream = "".join(f"event: {e['type']}\ndata: {json.dumps(e)}\n\n" for e in events)
        data = (stream if body.get("stream") else whole).encode()
        self.send_response(200)
        self.send_header("content-type", "text/event-stream" if body.get("stream") else "application/json")
        self.send_header("content-length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)


def main():
    parse = argparse.ArgumentParser()
    parse.add_argument("--key", type=Path)
    parse.add_argument("--tokens", type=int, default=300_000)
    parse.add_argument("--only-check", action="store_true")
    parse.add_argument("--keep", type=Path, help="copy the live work of the agent into this file")
    parse.add_argument("--kill", action="store_true", help="kill the runner in the middle of the work")
    given = parse.parse_args()
    global kill
    kill = given.kill
    base = Path(tempfile.mkdtemp(prefix="fk-whole-"))
    home, work = base / "home", base / "work"
    home.mkdir(), work.mkdir()
    # The container program finds its own settings in the real home.
    clean = {k: v for k, v in os.environ.items() if not k.startswith(("FACTKEEP", "CLAUDE")) and k != "AI_AGENT"}
    socket = subprocess.run(["docker", "context", "inspect", "-f", "{{.Endpoints.docker.Host}}"], capture_output=True, text=True).stdout.strip()
    env = {**clean, "HOME": str(home), "XDG_CONFIG_HOME": str(home / ".config"), "DOCKER_HOST": socket}

    def factkeep(*words, text=None, good=(0,), **more):
        done = subprocess.run([FACTKEEP, *words], cwd=work, env={**env, **more}, input=text, capture_output=True, text=True, timeout=900)
        if done.returncode not in good:
            raise SystemExit(f"factkeep {' '.join(words)}: {done.returncode}\n{done.stdout}\n{done.stderr}")
        return done

    team = str(base / "team")
    factkeep("server", "init", team)
    factkeep("server", "workspace", "add", "acme", "--dir", team)
    keys = {name: factkeep("server", "key", "add", "--workspace", "acme", "--name", name, "--role", role, "--dir", team).stdout.strip()
            for name, role in (("people/ana", "approve"), ("agents/planner", "work"))}
    server = subprocess.Popen([FACTKEEP, "server", "run", team, "--listen", "127.0.0.1:0"], env=env, stderr=subprocess.PIPE, text=True)
    try:
        address = re.search(r"http://\S+", server.stderr.readline())[0]
        threading.Thread(target=lambda: [None for _ in server.stderr], daemon=True).start()
        planner = {"FACTKEEP_STORE": address, "FACTKEEP_KEY": keys["agents/planner"]}
        ana = {"FACTKEEP_STORE": address, "FACTKEEP_KEY": keys["people/ana"]}
        factkeep("login", address, text=keys["people/ana"] + "\n")
        for name in ("agents/mac", "agents/analyst"):
            factkeep("login", "--as", name)
        factkeep("apply", str(ROOT / "kits/shop-plugin/facts.json"), **planner)
        for place, folder in (("shop/plugins/sales", "kits/shop-plugin/sales"), ("plugins/dsh", "kits/dsh/dsh")):
            factkeep("artifact", "put", place, str(ROOT / folder), **planner)
            factkeep("approve", place, "--saw", "1", **ana)
            factkeep("runner", "allow", place, "--saw", "1")
        image = {name: subprocess.run(["docker", "image", "inspect", "-f", "{{.Id}}", name], capture_output=True, text=True).stdout.strip()
                 for name in ("factkeep-dsh", "factkeep-linux")}
        key, model_at = "invented-model-key", "https://api.deepseek.com/anthropic"
        if given.key:
            key = given.key.read_text().strip()
        else:
            model = ThreadingHTTPServer(("127.0.0.1", 0), Model)
            threading.Thread(target=model.serve_forever, daemon=True).start()
            model_at = f"http://127.0.0.1:{model.server_port}"
        settings = home / ".config/factkeep/runner.toml"
        settings.write_text(settings.read_text() + f"""env = {{ DEEPSEEK_KEY = "{key}" }}

[agents."agents/analyst"]
harness = "plugins/dsh"
image = "{image['factkeep-dsh']}"
proxy = "{image['factkeep-linux']}"
model = "deepseek-flash"
model_at = "{model_at}"
key = "DEEPSEEK_KEY"
tokens_per_day = {given.tokens}
""")
        settings.chmod(0o600)
        begun = time.time()
        print(factkeep("runner", "check", good=(0, 1)).stdout, f"  {time.time() - begun:.1f} s", flush=True)
        if given.only_check:
            return
        task = json.loads(factkeep("query", "shop/plugins/sales/report", "What must we do now?", "--no-wait", "--json", **planner).stdout)["task"]
        if given.kill:
            count = lambda *what: len(subprocess.run(["docker", *what, "-q", "--filter", "label=factkeep.agent"], capture_output=True, text=True).stdout.split())
            runner = subprocess.Popen([FACTKEEP, "runner"], cwd=work, env={**env, "FACTKEEP_AGENT": "agents/mac"}, stderr=subprocess.DEVNULL)
            while not any('"tool_use"' in json.dumps(one["messages"]) for one in asked) and len(asked) < 1:
                time.sleep(0.2)
            time.sleep(4)
            print("while it works:", count("ps"), "containers run")
            runner.kill(), runner.wait()
            begun = time.time()
            while count("ps") and time.time() - begun < 30:
                time.sleep(0.2)
            print(f"the runner was killed: {count('ps')} containers run after {time.time() - begun:.1f} s, {count('ps', '-a')} are left")
            factkeep("runner", "check")
            print("after the next start:", count("ps", "-a"), "containers and", count("network", "ls"), "networks are left")
            return
        begun = time.time()
        ran = factkeep("runner", "--once", FACTKEEP_AGENT="agents/mac")
        print(ran.stdout, ran.stderr, f"  {time.time() - begun:.1f} s", flush=True)
        answer = factkeep("query", task, good=(0, 1, 2), **planner)
        print(answer.stdout, answer.stderr)
        box = next((home / ".config/factkeep/boxes").iterdir())
        if given.keep:
            shutil.copy(box / "last-session.jsonl", given.keep)
        print("calls:", (box / "state/calls.jsonl").read_text())
        print("used:", (box / "state/used.json").read_text())
        # No key may be anywhere that the agent, the model or a reader of the logs could see.
        login = json.loads((home / ".config/factkeep/agents.json").read_text())[address]["keys"]["agents/analyst"]
        for file in (file for file in box.rglob("*") if file.is_file() and not file.is_symlink()):
            text = file.read_bytes()
            assert key.encode() not in text and login.encode() not in text, f"a key is in {file}"
        assert key not in json.dumps(asked) and login not in json.dumps(asked), "a key went to the model"
        left = subprocess.run(["docker", "ps", "-aq", "--filter", "label=factkeep.agent"], capture_output=True, text=True).stdout.split()
        print("no key in", box.name, "and", len(left), "containers left")
    finally:
        server.kill()
        shutil.rmtree(base, ignore_errors=True)


if __name__ == "__main__":
    main()
