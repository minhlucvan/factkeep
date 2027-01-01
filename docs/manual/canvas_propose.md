# canvas_propose

Proposes typed changes to a canvas against the version you saw. A proposal is not a canvas version, and it is not a chat message.

Needs `work`. A person accepts or rejects the proposal, and the canvas changes only then.

## Fields

| Field | What it is |
| --- | --- |
| `key` | The canvas that it changes |
| `saw` | The version of the canvas that you saw |
| `operations` | The typed changes, in order |

## Example

```json canvas_propose
{"key": "canvases/launch", "saw": 1, "operations": [{"op": "add", "element": {"id": "s2", "at": {"x": 240, "y": 0, "width": 220, "height": 120}, "kind": {"sticky": {"text": "A new idea"}}}}]}
```

An operation is `add` with an `element`, `remove` with an `id`, `move` with an `id` and `at`, or `set_text` with an `id` and `text`. Removing an element also removes the connectors that end on it and lets the children of a removed frame stay outside it. Every operation is applied in order, or none is.

The answer has the proposal's key and version, and no `canvas`: the canvas stays at the version you saw. A person accepts or rejects it later. An accepted proposal makes one new canvas version that holds every operation, and undo makes a further version that restores the content before it; old versions stay. A rejected proposal makes no version. No mandate accepts a proposal, and no canvas tool accepts, rejects or undoes one. Only a person who may work decides. A person who accepts is named with the proposal and the agent that made it.

## Mistakes

- **You propose against a canvas that has moved.** The call is refused with both versions named; read the canvas again and propose against the current version. Nothing is stored.
- **You name an element ID that is not there, or one that is already used.** Read the canvas first and use the stable IDs it shows.
- **You try to accept or reject.** Only a person does that. An agent only reads, comments and proposes.
- **You write with a read-only key.** No canvas write tool is listed, and the call is refused.
- **The canvas is closed to you, or in another space.** The call answers as if the canvas were not there. A past view cannot be written in either.
