"""Starts the containers of the trial, each with a name that begins with `fk-trial`, and ends them again."""

import json
import subprocess
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
IMAGE = "factkeep-dsh-trial"
CLOSED, OPEN = "fk-trial-closed", "fk-trial-open"


def docker(*words, check=True, text=None, timeout=120):
    done = subprocess.run(["docker", *words], capture_output=True, text=True, input=text, timeout=timeout)
    if check and done.returncode:
        raise RuntimeError(f"docker {' '.join(words[:3])}: {done.stderr.strip()[-400:]}")
    return done


def nets():
    for name, more in ((CLOSED, ["--internal", "-o", "com.docker.network.bridge.gateway_mode_ipv4=isolated"]), (OPEN, [])):
        if docker("network", "inspect", name, check=False).returncode:
            docker("network", "create", "--label", "fk-trial", *more, name)


def proxy(state, hosts=(), limit=0.0, model=None, key=None, name="fk-trial-proxy", alias="proxy"):
    docker("rm", "-f", name, check=False)
    Path(state).mkdir(parents=True, exist_ok=True)
    env = {"HOSTS": ",".join(hosts), "LIMIT_USD": str(limit), **({"MODEL": model} if model else {})}
    docker("create", "--name", name, "--label", "fk-trial", "--network", OPEN, "--user", "0", "--cap-drop", "ALL", "--memory", "256m",
           *(f"--env={k}={v}" for k, v in env.items()), "-v", f"{HERE / 'proxy.py'}:/proxy.py:ro", "-v", f"{state}:/state",
           *(["-v", f"{key}:/run/key:ro"] if key else []), IMAGE, "python3", "/proxy.py")
    docker("network", "connect", "--alias", alias, CLOSED, name)
    docker("start", name)
    for _ in range(50):
        if docker("exec", name, "python3", "-c", "import socket;socket.create_connection(('127.0.0.1',8080),1)", check=False).returncode == 0:
            return name
        time.sleep(0.1)
    raise RuntimeError("the proxy did not start: " + docker("logs", name).stderr[-300:])


def walls(name, work, home=None, memory="2g", processes=256, more=(), proxy="proxy"):
    """The words after `docker run` for a container of an agent."""
    return ["--name", name, "--label", "fk-trial", "--network", CLOSED, "--read-only", "--cap-drop", "ALL", "--security-opt", "no-new-privileges",
            "--user", "1000:1000", "--cpus", "2", "--memory", memory, "--memory-swap", memory, "--pids-limit", str(processes), "--init",
            "--env", "HOME=/box", "--tmpfs", "/tmp:size=512m,exec,mode=1777", "-v", f"{work}:/work",
            *(["-v", f"{home}:/box"] if home else ["--tmpfs", "/box:size=64m,uid=1000"]),
            "--env", f"http_proxy=http://{proxy}:8080", "--env", f"https_proxy=http://{proxy}:8080", "--env", f"HTTPS_PROXY=http://{proxy}:8080",
            "--env", f"no_proxy={proxy}", "--env", f"NO_PROXY={proxy}", "--workdir", "/work", *more]


def shell(command, work=None, timeout=60, **kind):
    name = f"fk-trial-{time.time_ns()}"
    work = work or tempfile.mkdtemp(prefix="fk-trial-")
    try:
        return docker("run", "--rm", *walls(name, work, **kind), IMAGE, "sh", "-c", command, check=False, timeout=timeout)
    except subprocess.TimeoutExpired:
        docker("rm", "-f", name, check=False)
        return subprocess.CompletedProcess(command, 124, "", "timeout")


def clear():
    ids = docker("ps", "-aq", "--filter", "label=fk-trial").stdout.split()
    if ids:
        docker("rm", "-f", *ids)
    for net in (CLOSED, OPEN):
        docker("network", "rm", net, check=False)


def lines(file):
    return [json.loads(line) for line in Path(file).read_text().splitlines()] if Path(file).exists() else []
