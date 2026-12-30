# The walks in Safari's engine

The walks of the web app run in Chrome. A window on a Mac uses the engine of Safari. This small program has that engine and speaks as much of Chrome's protocol for tests as the walks use, so the same walks run in it unchanged. macOS only, and no packages.

```bash
swiftc -O evals/webkit/webkit.swift -o target/webkit
```

```bash
FACTKEEP_TEST_BROWSER="$PWD/target/webkit" cargo test -p factkeep --test server walk:: -- --ignored
```

Windows open while it runs. They never take the keyboard.

| Setting | What it does |
| --- | --- |
| `WEBKIT_HISTORY=slow` | Each change of the history waits its turn. The engine refuses the 101st within 10 seconds, and walks go faster than people. Run it with and without: only without it, a walk shows what the app does then |
| `WEBKIT_KEYS=system` | Tab goes where the setting of this Mac lets it go. Without it, Tab also reaches buttons |

## A red walk is not yet a fault of the app

Run the same walk in Chrome first. Then look whether it is one of these:

- **`WEBKIT TOOL: …`** is something that this program cannot do. Above all it cannot read what a screen reader is told, so no walk that asks for it can pass.
- A walk that measures at once what the engine does a moment later.
- Words of dates: this engine writes "1 Jan 1970 at 08:00", and Chrome "1 Jan 1970, 08:00".
- `offsetParent` of what a closed part hides: here it is there, and the part is hidden all the same.
