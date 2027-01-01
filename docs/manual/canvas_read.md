# canvas_read

A canvas as an outline, without an image. Needs `read`.

## Fields

| Field | What it is |
| --- | --- |
| `key` | The canvas, such as `canvases/launch` |
| `version` | An exact version. Without it, the newest |
| `after` | The ID of the last element of the part before |
| `limit` | How many elements to show, 1 to 100. Without it, 50 |

## Example

```json canvas_read
{"key": "canvases/launch"}
```

The answer has `version`, `title`, `elements`, `total`, `left` and, when there is more, `next`. Each element has a stable `id`, its `kind`, its `text`, and where it fits: `frame`, `from` and `to` for a connector, or the `key` and `version` of a card. A card that you may not read has `readable` false and no key.

The read follows your rights. A canvas that is closed to you, or that belongs to another space, answers as a canvas that is not there. There is no image here: the outline is text, and a snapshot is a separate file that a task carries as an input.

Pass the version that you read to `canvas_comment` and `canvas_propose`. A proposal against a version that has moved is refused with both versions named; read again and propose against the current one. There is no chat on a canvas: comments are threads and proposals wait for a person.

## Mistakes

- **You suppose that a canvas is an image here.** You get its outline, in parts. A snapshot is a separate file.
- **You comment or propose with a version you did not read.** Read the canvas first and use its `version` as `saw`.
- **You try to accept or reject a proposal.** Only a person does that.
- **You take a card for a fact that you may read.** `readable` false means that its fact is closed to you.
- **You look for messages here.** A canvas has no chat. Read its comments as threads, its tasks, and its proposals.
