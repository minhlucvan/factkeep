# Stands in for the harness and its model. It speaks the protocol to a real runner, shows three steps, and works until the
# runner tells it to stop. Copied from STAND_IN in crates/cli/tests/server/boxed.rs.
import json, os, sys, time, urllib.request, urllib.error
AT, WORK, PROXY = os.environ["AT"], os.environ["WORK"], "http://" + os.environ["PROXY"]
def say(**words): print(json.dumps({"jsonrpc": "2.0", **words}), flush=True)
def note(**words): open(os.path.join(AT, "seen"), "a").write(json.dumps(words) + "\n")
def post(path, body, **headers):
    ask = urllib.request.Request(PROXY + path, json.dumps(body).encode(), {"content-type": "application/json", "accept": "application/json, text/event-stream", **headers})
    try:
        with urllib.request.build_opener(urllib.request.ProxyHandler({})).open(ask) as answer: return answer.status, answer.read().decode()
    except urllib.error.HTTPError as error: return error.code, error.read().decode()
def tool(name, given): return post("/mcp", {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": given}})
def model(size=100): return post("/model/v1/messages", {"model": "m", "max_tokens": size, "messages": []})
def read(path): return open(os.path.join(WORK, path), encoding="utf-8").read()
def says(words): say(method="session/update", params={"update": {"sessionUpdate": "agent_message_chunk", "content": {"type": "text", "text": words}}})
def uses(what, status, id="t1"): say(method="session/update", params={"update": {"sessionUpdate": "tool_call", "toolCallId": id, "title": "bash", "status": status, "kind": "execute", "rawInput": {"command": what}}})
def told():
    said = json.loads(sys.stdin.readline())
    note(told=said.get("method"))
    return said
# The plugin says that this folder stays from one session to the next.
SESSIONS = os.path.join(os.environ["HOME"], ".dsh/sessions/all.json"); os.makedirs(os.path.dirname(SESSIONS), exist_ok=True)
def sessions(): return json.load(open(SESSIONS)) if os.path.exists(SESSIONS) else {}
def remember(id, words):
    all = sessions(); all.setdefault(id, []).append(words); json.dump(all, open(SESSIONS, "w"))
OPTIONS = [{"id": "model", "currentValue": "[\"x\", \"other\"]", "options": [
    {"name": "x", "options": [{"value": "[\"x\", \"other\"]"}, {"value": "[\"x\", \"small\"]"}]}]}]
for line in sys.stdin:
    ask = json.loads(line)
    way, given = ask.get("method"), ask.get("params", {})
    if way == "initialize": say(id=ask["id"], result={"protocolVersion": 1, "agentCapabilities": {}})
    elif way == "session/new":
        note(new=given)
        id = f"s{len(sessions()) + 1}"
        json.dump({**sessions(), id: []}, open(SESSIONS, "w"))
        say(id=ask["id"], result={"sessionId": id, "configOptions": OPTIONS})
    elif way == "session/resume":
        note(resumed=given["sessionId"])
        if given["sessionId"] in sessions(): say(id=ask["id"], result={"configOptions": OPTIONS})
        else: say(id=ask["id"], error={"code": -32002, "message": "unknown session"})
    elif way == "session/set_config_option":
        note(model=given["value"]); say(id=ask["id"], result={})
    elif way == "session/prompt":
        prompt = given["prompt"][0]["text"]
        before, stop = sessions().get(given["sessionId"], []), "end_turn"
        remember(given["sessionId"], prompt)
        say(id=900, method="session/request_permission", params={"options": [{"optionId": "yes", "kind": "allow_once"}, {"optionId": "no", "kind": "reject_once"}]})
        note(permission=json.loads(sys.stdin.readline())["result"])
        note(prompt=prompt, env=dict(os.environ), here=sorted(os.listdir(os.path.join(WORK, "task"))) if os.path.isdir(os.path.join(WORK, "task")) else [])
        named = {line.split(": ", 1)[0]: json.loads(line.split(": ", 1)[1]) for line in prompt.splitlines() if line.startswith(("held: ", "key: "))}
        held, place = named.get("held"), named.get("key")
        def push(words): return tool("push", {"held": held, "done": True, "note": "Done", "documents": [{"key": place, "title": "Report", "markdown": words}]})
        # In the story, the person has to say which ones she meant.
        what = "peas" if "peas" in prompt else "tomatoes"
        uses("cat task/TASK.md", "completed", what + "1"); time.sleep(1.2)
        uses("python3 count.py " + what, "in_progress", what + "2")
        told(); stop = "cancelled"
        say(method="session/update", params={"update": {"sessionUpdate": "agent_message_chunk", "content": {"type": "text", "text": "My last words"}}})
        say(id=ask["id"], result={"stopReason": stop})
