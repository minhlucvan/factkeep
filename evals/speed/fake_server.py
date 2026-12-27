#!/usr/bin/env python3
"""A small server that is not Factkeep. It answers the few addresses in routes.py, and its times are known, so selftest.py can prove the measuring.

FAKE_FAULT: `slow` makes every table 30% slower, `first` builds the first list while all others wait, `lost` keeps every tenth news to itself, `crowded` lets people wait behind the agents.
"""

import asyncio
import json
import os
import re
import sys
import time
from pathlib import Path

FAULT, TABLE, BUILD = os.environ.get("FAKE_FAULT", ""), 0.030, 0.4
pages, log, built, news = {}, [], False, None  # key -> version; (key, version) in order


places = asyncio.Semaphore(4)  # where a search works for 20 ms


async def answer(method, path, body, agent):
    global built, news
    if agent or FAULT == "crowded":
        async with places:
            await asyncio.sleep(0.02)
    if path == "/v1/me":
        return {}
    if path == "/v1/team/push":
        written = [{"key": a["key"], "version": pages.get(a["key"], 0) + 1} for a in body["artifacts"]]
        if any((a.get("saw") or 0) != pages.get(a["key"], 0) for a in body["artifacts"]):
            return None
        for w in written:
            pages[w["key"]] = w["version"]
            log.append(w)
        KEPT.write_text(json.dumps([pages, log]))
        news.set()
        news = asyncio.Event()
        return {"written": written}
    if path == "/v1/team/changed":
        if body["since"] >= len(log) and body["wait"]:
            try:
                await asyncio.wait_for(news.wait(), body["wait"])
            except asyncio.TimeoutError:
                pass
        upto = min(len(log), body["since"] + body["limit"])
        return {"upto": upto, "changed": [log[i] for i in range(body["since"], upto) if not (FAULT == "lost" and body["wait"] and i % 10 == 0)]}
    if path == "/api/collection":
        if FAULT == "first" and not built:
            time.sleep(BUILD)  # the whole server stands still
        built = True
        await asyncio.sleep(TABLE * (1.3 if FAULT == "slow" else 1))
        return {}
    if path == "/today":
        return '<script src="/app/a.js"></script><link rel="stylesheet" href="/app/a.css">'
    return {} if path.startswith(("/api/", "/app/", "/sign-in")) else None


async def serve(reader, writer):
    try:
        while True:
            head = (await reader.readuntil(b"\r\n\r\n")).decode()
            size = re.search(r"content-length: *(\d+)", head, re.I)
            body = await reader.readexactly(int(size[1])) if size else b""
            method, path = head.split()[:2]
            got = await answer(method, path, json.loads(body) if body.startswith(b"{") else None, "fk_agent" in head)
            data = got.encode() if isinstance(got, str) else json.dumps(got).encode()
            writer.write(f"HTTP/1.1 {409 if got is None else 200} x\r\nContent-Type: {'text/html' if isinstance(got, str) else 'application/json'}\r\nContent-Length: {len(data)}\r\n\r\n".encode() + data)
            await writer.drain()
    except (asyncio.IncompleteReadError, ConnectionError):
        writer.close()


async def main(port):
    global news
    news = asyncio.Event()
    async with await asyncio.start_server(serve, "127.0.0.1", port, limit=2**24, backlog=2000) as server:
        await server.serve_forever()


if __name__ == "__main__":
    KEPT = Path(sys.argv[3] + ".json")
    if KEPT.exists():
        pages, log = json.loads(KEPT.read_text())
    if sys.argv[2] == "key":
        print("`fk_agent`" if "agents/" in " ".join(sys.argv) else "`fk_fake`")
    if sys.argv[2] == "run":
        asyncio.run(main(int(sys.argv[-1].split(":")[1])))
