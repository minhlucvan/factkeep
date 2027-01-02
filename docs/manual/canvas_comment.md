# canvas_comment

A comment on a canvas or one element, as a thread. Needs `work`.

## Fields

| Field | What it is |
| --- | --- |
| `key` | The canvas |
| `saw` | The version you read |
| `text` | What you want to say |
| `element` | One element or frame, by its stable ID. Without it the whole canvas |

## Example

```json canvas_comment
{"key": "canvases/launch", "saw": 1, "text": "Is this right?", "element": "s1"}
```

The answer names the thread, the canvas and the version. It is an ordinary thread: a person reads it on the canvas and may answer in it. It is not a chat message, and the canvas version does not change.

Leave out `element` to comment on the whole canvas. A frame groups the elements inside it, so a comment on a frame is a comment on that region. The thread follows the stable ID across versions. When the element is gone, the thread stays with the old version and its words, and does not move to a copied element.

Only a person names an agent in a thread, resolves it or opens it again. A reply of a person opens a resolved thread, and a reply of an agent stands there and leaves it resolved. To ask for a change, use `canvas_propose`; a comment does not change the canvas.

## Mistakes

- **You send a version that you did not read.** `saw` must be a version you read.
- **You name an element ID that is not there.** Read the canvas first and use the stable `id` that it shows.
- **You expect an answer in the same call.** A comment opens a thread; a person or an agent who is named answers in it.
- **You write with a read-only key.** No canvas write tool is listed, and the call is refused.
- **The canvas is closed to you, or in another space.** The call answers as if the canvas were not there. A past view cannot be written in either.
