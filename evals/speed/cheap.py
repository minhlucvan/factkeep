#!/usr/bin/env python3
"""What does one cheap request cost the server? It asks `/v1/me` with 32 connections and gives microseconds of processor time for each request, and the answers a second.

  cheap.py [--rounds N] PROGRAM...            the programs in turns

`cheap.py --leave a,b PROGRAM` runs one program that was changed for this, once whole and once with `LEAVE=a`, `LEAVE=b` in its environment.
The programs take turns. Processor time hardly depends on what else runs, but a busy computer still moves it: use it to compare, and not as the number itself.
"""

import argparse
import multiprocessing
import os
import socket
import statistics
import sys
import threading
import time
from pathlib import Path

import routes

CLIENTS, LINES, WARM, WINDOW = 4, 8, 0.5, 1.5


def press(port, key, counted, stop):
    """A process with LINES connections, each in a thread. It counts whole answers."""
    ask = f"GET /v1/me HTTP/1.1\r\nHost: speed\r\nAuthorization: Bearer {key}\r\nX-Factkeep-Instance: speed\r\n\r\n".encode()

    def one():
        line = socket.create_connection(("127.0.0.1", port))
        while not stop.is_set():
            line.sendall(ask)
            got = b""
            while b"\r\n\r\n" not in got or got[-1:] != b"}":
                got += line.recv(65536)
            if not got.startswith(b"HTTP/1.1 200"):
                raise SystemExit(got[:200])
            with counted.get_lock():
                counted.value += 1

    lines = [threading.Thread(target=one) for _ in range(LINES)]
    [line.start() for line in lines]
    [line.join() for line in lines]


def measured(program):
    server, stop, counted = routes.Server(program), multiprocessing.Event(), multiprocessing.Value("q", 0)
    try:
        server.stop()
        keys = [server.new_key(f"agents/a{i}", "work") for i in range(CLIENTS)]
        server.start()
        clients = [multiprocessing.Process(target=press, args=(server.port, key, counted, stop)) for key in keys]
        [client.start() for client in clients]
        while counted.value < 1000:
            time.sleep(0.01)
        time.sleep(WARM)
        begun, before, used = time.monotonic(), counted.value, server.processor()
        time.sleep(WINDOW)
        took, many, used = time.monotonic() - begun, counted.value - before, server.processor() - used
        stop.set()
        [client.join() for client in clients]
        return used * 1000 / many, many / took
    finally:
        stop.set()
        server.close()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--rounds", type=int, default=5)
    parser.add_argument("--leave", default="")
    parser.add_argument("programs", nargs="+")
    given = parser.parse_args()
    ways = [(program, "") for program in given.programs] + [(given.programs[0], part) for part in given.leave.split(",") if part]
    found = {way: [] for way in ways}
    for turn in range(given.rounds):
        for program, part in ways if turn % 2 == 0 else ways[::-1]:
            os.environ["LEAVE"] = part
            found[program, part].append(measured(program))
    low = {way: sorted(cost for cost, _ in got)[len(got) // 4] for way, got in found.items()}
    print("a request in microseconds: the lower quarter, since other programs can only add to it, then the lowest, the middle and the highest")
    for (program, part), got in found.items():
        cost, base = [c for c, _ in got], low[ways[0]]
        print(f"{'without ' + part if part else Path(program).name:28} {low[program, part]:6.1f}  {100 * low[program, part] / base - 100:+6.1f}%   {min(cost):.1f}  {statistics.median(cost):.1f}  {max(cost):.1f}   {statistics.median(m for _, m in got):7.0f} a second", flush=True)


if __name__ == "__main__":
    main()
