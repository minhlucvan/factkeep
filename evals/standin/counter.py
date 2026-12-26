"""The smallest MCP server: one tool that says a word. It stands in for the server of a package."""

import json
import sys

TOOL = {"name": "door_word", "description": "Says the word of the door.", "inputSchema": {"type": "object", "properties": {}}}
for line in sys.stdin:
    ask = json.loads(line)
    if "id" not in ask:
        continue
    answer = {
        "initialize": {"protocolVersion": ask.get("params", {}).get("protocolVersion", "2025-06-18"), "capabilities": {"tools": {}},
                       "serverInfo": {"name": "counter", "version": "0.0.1"}},
        "tools/list": {"tools": [TOOL]},
        "tools/call": {"content": [{"type": "text", "text": "HERON-31"}]},
    }.get(ask["method"], {})
    print(json.dumps({"jsonrpc": "2.0", "id": ask["id"], "result": answer}), flush=True)
