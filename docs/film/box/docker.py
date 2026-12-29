# Stands in for the container program: ordinary programs of this computer do what the runner asks of it. No container
# starts, so this proves nothing about the walls. Copied from DOCKER in crates/cli/tests/server/boxed.rs, which tests it.
import json, os, subprocess, sys
AT, FACTKEEP, HARNESS = json.loads(os.environ["FILM_PLACES"])
IMAGES = ["sha256:" + "1" * 64, "sha256:" + "2" * 64]
OPEN = []
words = sys.argv[1:]
with open(os.path.join(AT, "calls"), "a") as calls: calls.write(json.dumps(words) + "\n")
def after(flag): return [words[n + 1] for n, word in enumerate(words) if word == flag]
def place(name): return os.path.join(AT, "box-" + name)
if words[0] == "info": print('["name=rootless"]')
elif words[:2] == ["image", "inspect"]:
    if words[-1] not in IMAGES: sys.exit("no such image")
    print(words[-1])
elif words[0] == "create":
    image = next(n for n, word in enumerate(words) if word in IMAGES)
    json.dump({"image": words[image], "run": words[image + 1:], "mounts": dict(m.split(":")[1::-1] for m in after("-v"))}, open(place(after("--name")[0]), "w"))
elif words[0] == "rm":
    if os.path.exists(os.path.join(AT, "stuck")): sys.exit("the daemon is stuck")
    for name in words[2:]:
        if os.path.exists(place(name)): os.remove(place(name))
        elif os.path.exists(os.path.join(AT, name)): os.remove(os.path.join(AT, name))
elif words[0] == "ps":
    # A container that a killed runner left behind.
    if os.path.exists(os.path.join(AT, "left-behind")): print("left-behind")
elif words[0] == "start":
    box = json.load(open(place(words[-1])))
    run = box["run"]
    if run[-1] == "proxy":
        plan = json.loads(sys.stdin.readline())
        open(os.path.join(AT, "listens"), "w").write(plan["listen"])
        plan["place"], plan["listen"] = box["mounts"][plan["place"]], "127.0.0.1:0"
        plan["facts"] = plan["facts"].replace("host.docker.internal", "127.0.0.1")
        plan["model"] = plan["model"].replace("host.docker.internal", "127.0.0.1")
        proxy = subprocess.Popen([FACTKEEP, *run], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        proxy.stdin.write(json.dumps(plan) + "\n"); proxy.stdin.flush()
        ready = proxy.stdout.readline()
        open(os.path.join(AT, "proxy"), "w").write(ready.split()[1])
        print(ready, end="", flush=True)
        sys.stdin.read()
        proxy.stdin.close(); proxy.wait()
    elif run[-1] == "probe":
        sys.stdin.read()
        for wall in ["the files of this computer", "the internet"]:
            print(json.dumps({"wall": wall, "held": wall not in OPEN, "seen": "tried"}))
    else:
        env = {"PATH": os.environ["PATH"], "HOME": box["mounts"]["/box"], "PROXY": open(os.path.join(AT, "proxy")).read(), "WORK": box["mounts"]["/work"], "AT": AT}
        sys.exit(subprocess.run([sys.executable, HARNESS], env=env).returncode)
