import { expect, test } from "vitest";

import type { Changes, FieldRefused, FieldSet, Head, Me, Page } from "./shapes.ts";

// A Rust test reads the part between the two marks as JSON, and compares each with a real answer. TypeScript compares
// them with the types. So neither can change alone. `fr\u006fm` is written so that `cargo xtask check` does not take it
// for an import.
const samples = /* samples */ {
  "changes": {
    "changed": [
      {
        "id": "0190a1b2", "key": "teas/zhu", "version": 1, "status": "supported", "commit": 1,
        "at": "2026-02-06T09:00:00Z", "by": { "person": "people/ana", "session": "run-1" }
      }
    ],
    "upto": 1,
    "more": false
  },
  "head": { "changed": [], "since": 1, "total": 0, "upto": 1 },
  "me": {
    "workspace": "acme", "title": "Acme", "name": "people/ana", "role": "approve", "key": "1a2b3c4d", "ends_at": null,
    "parent": null, "owner": null, "instance": "browser", "version": "0.0.0", "protocol": 1
  },
  "page": {
    "key": "teas/zhu", "version": 1, "newest": 1, "title": "Zhu", "at": "2026-02-06T09:00:00Z",
    "by": { "person": "people/ana", "session": "run-1" },
    "trashed": false, "writes": true, "only_words_of_folder": false, "from_file": null, "links": {},
    "properties": {
      "beside": [],
      "list": [
        { "name": "kind", "held": "green" },
        { "name": "seen", "held": ["ana", "ben"], "choice": true },
        { "name": "raw", "held": { "as_is": "{a: 1}" } },
        { "name": "left", "held": null }
      ]
    },
    "doc": {
      "type": "doc",
      "content": [
        { "type": "front", "attrs": { "text": "kind: green" } },
        { "type": "heading", "attrs": { "level": 1 }, "content": [{ "type": "text", "text": "Zhu" }] }
      ]
    },
    "history": [
      { "version": 1, "fr\u006fm": 1, "at": "2026-02-06T09:00:00Z", "by": { "person": "people/ana", "session": "run-1" } }
    ],
    "standing": "waiting", "waits": false, "may_approve": true, "fields": [], "values": [], "moved": [], "rests_on": [],
    "upto": 1
  },
  "field": {
    "key": "teas/zhu", "version": 2,
    "fields": { "kind": "black", "seen": ["ana", "ben"], "raw": { "as_is": "{a: 1}" }, "left": null }
  },
  "refused": { "code": "both", "message": "someone else changed this value", "now": "black" }
} /* end */ satisfies { changes: Changes; head: Head; me: Me; page: Page; field: FieldSet; refused: FieldRefused };

test("the samples are JSON, as the server would send them", () => {
  expect(JSON.parse(JSON.stringify(samples))).toEqual(samples);
});
