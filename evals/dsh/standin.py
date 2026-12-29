"""Stands in for the model. It speaks the Messages format and follows the last words of the person:
`RUN: command` becomes a call of the shell tool, and `SAY: words` an answer."""

import json
import re
import sys
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


class Model(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *_):
        pass

    def do_GET(self):
        self.give(json.dumps({"object": "list", "data": [{"id": "deepseek-flash", "object": "model", "owned_by": "x"}]}).encode(), "application/json")

    def give(self, body, kind):
        self.send_response(200)
        self.send_header("content-type", kind)
        self.send_header("content-length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_POST(self):
        asked = json.loads(self.rfile.read(int(self.headers["content-length"])))
        with open("/tmp/asked.jsonl", "a") as log:
            log.write(json.dumps({"path": self.path, "auth": self.headers.get("x-api-key", "")[:12], "asked": asked}) + "\n")
        words, done, last = "", 0, "nothing ran"
        for message in asked["messages"]:
            parts = message["content"] if isinstance(message["content"], list) else [{"type": "text", "text": message["content"]}]
            results = [part for part in parts if part["type"] == "tool_result"]
            said = " ".join(part["text"] for part in parts if part["type"] == "text")
            if message["role"] == "user" and re.search("RUN: |SAY: |SLOW", said):
                words, done = said, 0
            if results:
                done, last = done + len(results), json.dumps(results[-1]["content"])[-1500:]
        runs = re.findall(r"RUN: ([^\n<]*)", words)
        if "SLOW" in words:
            time.sleep(8)
        tool = next((t["name"] for t in asked.get("tools", []) if t.get("name", "").lower() == "bash"), None)
        if done < len(runs) and tool:
            block = {"type": "tool_use", "id": f"toolu_{time.time_ns()}", "name": tool, "input": {}}
            delta, why = {"type": "input_json_delta", "partial_json": json.dumps({"command": runs[done], "description": "a step"})}, "tool_use"
        else:
            said = re.search(r"SAY: ([^\n<]*)", words)
            block = {"type": "text", "text": ""}
            delta, why = {"type": "text_delta", "text": said[1] if said else f"DONE {last}"}, "end_turn"
        head = {"id": "msg_x", "type": "message", "role": "assistant", "model": asked.get("model"), "content": [], "stop_reason": None, "stop_sequence": None,
                "usage": {"input_tokens": 1000, "cache_read_input_tokens": 0, "cache_creation_input_tokens": 0, "output_tokens": 1}}
        events = [{"type": "message_start", "message": head}, {"type": "content_block_start", "index": 0, "content_block": block},
                  {"type": "content_block_delta", "index": 0, "delta": delta}, {"type": "content_block_stop", "index": 0},
                  {"type": "message_delta", "delta": {"stop_reason": why, "stop_sequence": None}, "usage": {"output_tokens": 50}}, {"type": "message_stop"}]
        if asked.get("stream"):
            self.give("".join(f"event: {e['type']}\ndata: {json.dumps(e)}\n\n" for e in events).encode(), "text/event-stream")
        else:
            self.give(json.dumps({**head, "content": [{"type": "text", "text": "DONE"}], "stop_reason": "end_turn"}).encode(), "application/json")


ThreadingHTTPServer(("0.0.0.0", int(sys.argv[1]) if len(sys.argv) > 1 else 9000), Model).serve_forever()
