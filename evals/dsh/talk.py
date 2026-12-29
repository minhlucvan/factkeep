"""Speaks the Agent Client Protocol with a dsh in a container."""

import json
import queue
import subprocess
import threading
import time

import box

ENV = {"DEEPSEEK_API_KEY": "the-proxy-has-it", "DSH_PERMISSION_MODE": "danger-full-access",
       "DSH_TELEMETRY_DISABLED": "1", "DSH_HOME": "/box/.dsh"}


class Talk:
    def __init__(self, name, work, home, profile=("--profile", "acp"), proxy="proxy", **kind):
        self.name, self.number, self.updates, self.asked = name, 0, [], []
        self.waits, self.lock = {}, threading.Lock()
        box.docker("rm", "-f", name, check=False)
        more = [f"--env={k}={v}" for k, v in {**ENV, "DEEPSEEK_BASE_URL": f"http://{proxy}:8080/model/anthropic"}.items()]
        self.log = open(f"{home}.err", "a")
        self.run = subprocess.Popen(["docker", "run", "-i", "--rm", *box.walls(name, work, home=home, more=more, proxy=proxy, **kind), box.IMAGE, "dsh", *profile],
                                    stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.log, text=True)
        threading.Thread(target=self.listen, daemon=True).start()

    def listen(self):
        for line in self.run.stdout:
            try:
                said = json.loads(line)
            except ValueError:
                continue
            if "method" in said and "id" in said:
                self.asked.append(said)
                options = said.get("params", {}).get("options", [])
                no = next((o["optionId"] for o in options if o.get("kind") == "reject_once"), None)
                self.write({"id": said["id"], "result": {"outcome": {"outcome": "selected", "optionId": no} if no else {"outcome": "cancelled"}}})
            elif "method" in said:
                self.updates.append((time.time(), said["params"]))
            elif said.get("id") in self.waits:
                self.waits.pop(said["id"]).put(said)
        for one in list(self.waits.values()):
            one.put({"error": {"message": "the program ended"}})

    def write(self, words):
        with self.lock:
            self.run.stdin.write(json.dumps({"jsonrpc": "2.0", **words}) + "\n")
            self.run.stdin.flush()

    def send(self, method, params):
        self.number += 1
        answer = self.waits[self.number] = queue.Queue()
        self.write({"id": self.number, "method": method, "params": params})
        return answer

    def call(self, method, params, timeout=60):
        answer = self.send(method, params).get(timeout=timeout)
        if "error" in answer:
            raise RuntimeError(f"{method}: {json.dumps(answer['error'])[:400]}")
        return answer["result"]

    def begin(self):
        return self.call("initialize", {"protocolVersion": 1, "clientCapabilities": {}, "clientInfo": {"name": "factkeep-trial", "version": "0"}})

    def new(self, model="deepseek-flash"):
        """A session with this model. The protocol of dsh takes `deepseek-v4-flash` if nobody says a name."""
        begun = self.call("session/new", {"cwd": "/work", "mcpServers": []})
        option = next(o for o in begun["configOptions"] if o["id"] == "model")
        values = [v["value"] for group in option["options"] for v in group.get("options", [group])]
        value = next(v for v in values if json.loads(v)[1] == model)
        self.call("session/set_config_option", {"sessionId": begun["sessionId"], "configId": "model", "value": value})
        return begun["sessionId"]

    def prompt(self, session, words):
        return {"sessionId": session, "prompt": [{"type": "text", "text": words}]}

    def said(self, since=0):
        parts = [p["update"] for at, p in self.updates if at >= since]
        return "".join(u["content"].get("text", "") for u in parts if u.get("sessionUpdate") == "agent_message_chunk")

    def kinds(self):
        return sorted({p["update"].get("sessionUpdate") for _, p in self.updates})

    def end(self):
        try:
            self.run.stdin.close()
            return self.run.wait(20)
        except (OSError, subprocess.TimeoutExpired):
            box.docker("rm", "-f", self.name, check=False)
            return None
        finally:
            self.log.close()
