import { expect, test } from "vitest";

import type { Accepted, AcceptedWay, Agents, AgentCopies, AgentSetup, Assigned, AtWork, Beginning, BundlePages, Called, ChangedCollection, Computer, Favourites, FieldRefused, FieldSet, FileLooked, FileOpened, FileSaved, FollowableList, Followed, Found, Graph, HarnessAgents, Head, AgentAccessView, Journal, Keys, LaunchPreview, LeftOver, Logins, MadeKey, ModelsView, VaultView, MandateAsked, MandateChanged, MandateList, MandateStory, Me, Members, Messages, NeedsYes, NewsLine, NewsTold, Offered, Page, PageSaved, PageSteps, PageStepsRead, Places, Reviewed, RoleSet, Rows, RunChanged, RunList, RunStory, SpaceMade, Spaces, StartText, StepsDecided, StepsRead, StoredThere, TaskLine, Task, Tasks, TaskStory, TextFile, Tips, Today, Trash, Tried, Trust, Undone, Versions, WaitsForMe, WayBack } from "./shapes.ts";

// A Rust test reads the part between the two marks as JSON, and compares each with a real answer. TypeScript compares
// them with the types. So neither can change alone. `fr\u006fm` is written so that `cargo xtask check` does not take it
// for an import.
const samples = /* samples */ {
  "graph": {
    "things": [
      { "key": "agents/writer", "kind": "agent", "place": "agents", "title": "writer" },
      { "id": "F13-2NDEXYJBW2", "key": "notes/one", "kind": "page", "place": "notes", "standing": "nobody", "title": "One", "version": 1 },
      { "id": "F19-6WVWXN2Z2J", "key": "prices/offer", "kind": "value", "out_of_date": true, "place": "prices", "standing": "nobody", "title": "offer", "value": "4.2", "version": 1 },
      { "id": "F17-HT574TYM25", "key": "prices/zhu", "kind": "value", "place": "prices", "standing": "waits", "title": "zhu", "value": "4.0", "version": 2, "waits_value": "9" },
      { "icon": "leaf", "id": "F1-CH94AVC6Q8", "key": "teas/zhu", "kind": "page", "place": "teas", "standing": "waits", "title": "Zhu", "version": 2 }
    ],
    "lines": [{ "fr\u006fm": 1, "to": 0, "kind": "made" }, { "fr\u006fm": 2, "to": 3, "kind": "rests", "behind": true }],
    "total": 5, "complete": true, "upto": 20
  },
  "news": {
    "events": [
      { "event": "again", "space": "acme", "upto": 1 },
      { "event": "hello", "spaces": [{ "space": "acme", "role": "approve", "upto": 1 }] },
      { "event": "changed", "space": "acme", "upto": 1, "pages": [{ "id": "F1-V3H4V3H402", "key": "teas/zhu" }], "more": false }
    ],
    "mark": "run.acme:1:approve"
  },
  "head": { "changed": [], "since": 1, "total": 0, "upto": 1 },
  "me": {
    "workspace": "acme", "title": "Acme", "name": "people/ana", "role": "approve", "key": "1a2b3c4d", "ends_at": null,
    "parent": null, "owner": null, "instance": "browser", "version": "0.0.0", "protocol": 1,
    "largest_file": 104857600
  },
  "page": {
    "key": "teas/zhu", "version": 1, "newest": 1, "title": "Zhu", "at": "2026-02-06T09:00:00Z",
    "by": { "person": "people/ana", "session": "run-1" },
    "trashed": false, "writes": true, "only_words_of_folder": false, "from_file": null, "links": {}, "look": {},
    "frame": { "font": "serif", "locked": true },
    "locked": { "key": "teas/zhu", "at": "2026-02-06T09:00:00Z", "by": { "person": "people/ana", "session": "run-1" } },
    "properties": {
      "beside": [],
      "list": [
        { "name": "kind", "held": "green", "at": "2026-02-06T09:00:00Z", "by": { "person": "people/ana", "session": "run-1" } },
        { "name": "seen", "held": ["ana", "ben"], "choice": true, "at": "2026-02-06T09:00:00Z", "by": { "person": "people/ana", "session": "run-1" } },
        { "name": "raw", "held": { "as_is": "{a: 1}" }, "at": "2026-02-06T09:00:00Z", "by": { "person": "people/ana", "session": "run-1" } },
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
    "standing": "waiting", "waits": false, "may_approve": true, "fields": [], "values": [], "moved": [], "below": [], "rests_on": [],
    "upto": 1
  },
  "reviewed": {
    "before": null,
    "blocks": [{"level": 1, "marks": [], "n": 1, "shape": "heading", "text": "Zhu"}],
    "by": "people/ana",
    "cannot_read": [],
    "cannot_read_total": 0,
    "cites": [],
    "cites_hidden": 0,
    "comments": [],
    "comments_hidden": 0,
    "decision": null,
    "due": null,
    "evidence": [],
    "gone": false,
    "ignored": 0,
    "key": "teas/zhu",
    "kind": "document",
    "latest": 1,
    "left_out": [],
    "mark": "1008c234",
    "moved": [],
    "problems": [],
    "properties": [{"called": "kind", "name": "kind", "now": "green", "was": null}, {"called": "seen", "name": "seen", "now": ["ana", "ben"], "was": null}, {"called": "raw", "name": "raw", "now": {"as_is": "{a: 1}"}, "was": null}, {"called": "left", "name": "left", "now": null, "was": null}],
    "recorded_at": "2026-02-06T09:00:00Z",
    "shown": "85fc1e58",
    "since": null,
    "sources": {},
    "sources_total": 0,
    "standing": "waiting",
    "terms": {"due": null, "kind": "asserted", "public_at": null, "status": "supported", "valid": null},
    "text": "",
    "title": "Zhu",
    "title_cut": false,
    "titles": {},
    "unchecked": false,
    "utc_offset": 0,
    "version": 1,
    "versions": [{"act": null, "act_by": null, "recorded_at": "2026-02-06T09:00:00Z", "version": 1, "wrote": [["session", "run-1"], ["person", "people/ana"]]}],
    "weak": []
  },
  "saved": {
    "key": "teas/zhu", "version": 1, "newest": 1, "title": "Zhu", "at": "2026-02-06T09:00:00Z",
    "by": { "person": "people/ana", "session": "run-1" },
    "writes": true, "from_file": null, "frame": { "font": "serif", "locked": true }, "look": {}, "links": {}, "written": false, "joined": false,
    "locked": { "key": "teas/zhu", "at": "2026-02-06T09:00:00Z", "by": { "person": "people/ana", "session": "run-1" } },
    "properties": {
      "beside": [],
      "list": [
        { "name": "kind", "held": "green", "at": "2026-02-06T09:00:00Z", "by": { "person": "people/ana", "session": "run-1" } },
        { "name": "seen", "held": ["ana", "ben"], "choice": true, "at": "2026-02-06T09:00:00Z", "by": { "person": "people/ana", "session": "run-1" } },
        { "name": "raw", "held": { "as_is": "{a: 1}" }, "at": "2026-02-06T09:00:00Z", "by": { "person": "people/ana", "session": "run-1" } },
        { "name": "left", "held": null }
      ]
    },
    "doc": {
      "type": "doc",
      "content": [
        { "type": "front", "attrs": { "text": "kind: green" } },
        { "type": "heading", "attrs": { "level": 1 }, "content": [{ "type": "text", "text": "Zhu" }] }
      ]
    }
  },
  "field": {
    "key": "teas/zhu", "version": 2,
    "fields": { "kind": "black", "seen": ["ana", "ben"], "raw": { "as_is": "{a: 1}" }, "left": null }
  },
  "refused": { "code": "both", "message": "someone else changed this value", "now": "black" },
  "members": {
    "members": [{ "name": "agents/writer", "role": "work", "stands": "team" }, { "name": "people/ana", "role": "manage" }]
  },
  "role": { "name": "people/ben", "role": "work" },
  "agents": {
    "agents": [
      {
        "agent": "agents/writer", "approved": 1, "heard_at": "2026-02-06T09:00:00Z", "job": "Writes short texts.",
        "quiet": false, "seat": { "place": "writes", "tools": {}, "window": true }, "stands": "team"
      }
    ]
  },
  "at_work": {
    "agents": [
      {
        "approved": 1, "by_hand": true, "key": "agents/writer", "owner": null, "recorded_at": "2026-02-06T09:00:00Z",
        "standing": "approved", "taken_back": false, "title": "The writer", "version": 1,
        "works": [
          {
            "agent": { "key": "agents/writer", "version": 1 }, "instance": "run-1", "task": "sys/tasks/sum",
            "title": "Sum", "until": "2026-02-06T09:30:00Z"
          }
        ],
        "works_total": 1
      }
    ],
    "more": false
  },
  "beginning": { "is_new": false },
  "book": {
    "path": "AGENTS.md", "size": 1, "change": null, "left_out": [], "show": "text", "not_compared": null,
    "blocks": [
      { "n": 0, "shape": "heading", "level": 1, "text": "Role", "marks": [] },
      { "n": 1, "shape": "paragraph", "text": "Writes short texts.", "marks": [] }
    ]
  },
  "compared": {
    "path": "AGENTS.md", "size": 1, "change": "changed", "left_out": [], "show": "text", "not_compared": null,
    "blocks": [
      { "n": 0, "shape": "heading", "level": 1, "text": "Role", "marks": [] },
      {
        "n": 1, "shape": "paragraph", "text": "Writes long texts.", "marks": [], "change": "changed", "ins": [[7, 11]],
        "was": { "text": "Writes short texts.", "marks": [], "del": [[7, 12]] }
      },
      {
        "n": 2, "shape": "table", "text": "", "marks": [], "heading": "Role", "columns": ["Tea", "Price"],
        "rows": [["Zhu", "1.50"]], "change": "changed", "cells": [[0, 1, "1.20"]], "new_rows": [], "gone_rows": [],
        "new_columns": [], "gone_columns": [], "reordered": null
      }
    ]
  },
  "start": { "agent": "agents/writer", "text": "Be the agent writer." },
  "computer": { "computer": "laptop", "ends_at": "2026-02-06T09:10:00Z" },
  "nameless": { "computer": null, "ends_at": "2026-02-06T09:10:00Z" },
  "places": {
    "places": [
      { "below": 0, "key": "teas/zhu", "written": null, "page": {
        "id": "F1-V3H4V3H402", "title": "Zhu", "opens": true, "icon": "leaf", "version": 1, "at": "2026-02-06T09:00:00Z",
        "by": { "person": "people/ana", "session": "run-1" } } }
    ],
    "total": 1
  },
  "found": {
    "found": [
      { "key": "teas/zhu", "line": "A green tea.",
        "id": "F1-V3H4V3H402", "title": "Zhu", "opens": true, "icon": "leaf", "version": 1, "at": "2026-02-06T09:00:00Z",
        "by": { "person": "people/ana", "session": "run-1" } }
    ],
    "total": 1,
    "files_wait": 0
  },
  "versions": {
    "id": "F1-V3H4V3H402", "key": "teas/zhu", "upto": 1, "complete": true,
    "versions": [{ "version": 1, "fr\u006fm": 1, "by": { "person": "people/ana", "session": "run-1" }, "at": "2026-02-06T09:00:00Z" }]
  },
  "favourites": {
    "favourites": [
      { "key": "teas/zhu", "written": null, "page": {
        "id": "F1-V3H4V3H402", "title": "Zhu", "opens": true, "icon": "leaf", "version": 1, "at": "2026-02-06T09:00:00Z",
        "by": { "person": "people/ana", "session": "run-1" } } }
    ]
  },
  "trash": {
    "pages": [
      { "id": "F1-V3H4V3H402", "key": "teas/pu", "version": 2, "title": "Pu", "opens": true, "icon": "leaf", "color": "green", "file": null, "at": "2026-02-06T09:00:00Z",
        "by": { "person": "people/ana", "session": "run-1" } }
    ],
    "total": 1, "complete": true, "upto": 1
  },
  "spaces": { "spaces": [{ "address": "acme", "name": "Acme", "role": "manage", "you": "people/ana" }] },
  "made": { "address": "52963337affb55cd", "name": "Two", "secret": "fk_1", "you": "people/ana" },
  "day": {
    "aside": [],
    "aside_total": 0,
    "complete": true,
    "mentions_total": 0,
    "mine": { "complete": true, "list": [], "total": 0 },
    "news": {
      "complete": true,
      "list": [
        { "at": "2026-02-06T09:00:00Z", "folder": "sys/folders/shop", "kind": "folder", "pages": 1 },
        {
          "at": "2026-02-06T09:00:00Z",
          "by": "agents/writer",
          "called": { "teas/long": "Zhu" },
          "kind": "answer",
          "looks": { "teas/long": { "icon": "leaf" } },
          "page": { "key": "teas/long", "version": 1 },
          "question": "sys/tasks/2026-02-06-1a2b3c/question"
        },
        {
          "at": "2026-02-06T09:00:00Z",
          "by": "agents/writer",
          "kind": "page",
          "looks": { "teas/long": { "icon": "leaf" } },
          "page": { "key": "teas/long", "version": 1 },
          "title": "Zhu"
        }
      ],
      "total": 3
    },
    "own": {
      "complete": true,
      "list": [
        {
          "at": "2026-02-06T09:00:00Z",
          "by": "people/ana",
          "key": "teas/mao",
          "kind": "page",
          "looks": { "teas/mao": { "icon": "leaf" } },
          "title": "Zhu",
          "version": 2
        }
      ],
      "total": 1
    },
    "questions": {
      "complete": true,
      "list": [
        {
          "asked_by": "people/ana",
          "changed_at": "2026-02-06T09:00:00Z",
          "for": "agents/writer",
          "held_by": "agents/writer",
          "is": "waits",
          "key": "sys/tasks/2026-02-06-1a2b3c/count",
          "state": { "waiting": "Which ones?" },
          "title": "Count",
          "version": 3
        }
      ],
      "total": 1
    },
    "stopped": { "complete": true, "list": [], "total": 0 },
    "upto": 16,
    "yes": {
      "complete": true,
      "list": [
        {
          "at": "2026-02-06T09:00:00Z",
          "by": "agents/writer",
          "key": "teas/zhu",
          "kind": "page",
          "looks": { "teas/zhu": { "icon": "leaf" } },
          "title": "Zhu",
          "version": 2
        }
      ],
      "total": 1
    }
  },
  "journal": {
    "complete": false,
    "entries": [
      {
        "act": "not_sure",
        "at": "2026-02-06T09:00:00Z",
        "by": "agents/writer",
        "task": "sys/tasks/2026-02-06-1a2b3c/count",
        "title": "Count",
        "words": "Which ones?"
      },
      {
        "act": "did",
        "at": "2026-02-06T09:00:00Z",
        "by": "agents/writer",
        "called": { "notes/one": "One" },
        "folder": "sys/folders/shop",
        "pages": [{ "key": "notes/one", "version": 1 }],
        "title": "One"
      }
    ],
    "next": "cb92969c8829c1952231332d3022",
    "upto": 16
  },
  "changes": {
    "complete": true,
    "entries": [
      {
        "act": "did",
        "at": "2026-02-06T09:00:00Z",
        "by": "agents/writer",
        "called": { "teas/zhu": "Zhu" },
        "changed": { "more": 0, "text": false, "values": [{ "called": "price", "name": "price", "now": "1.50", "was": "1.20" }] },
        "pages": [{ "key": "teas/zhu", "version": 2 }],
        "title": "Zhu"
      }
    ],
    "next": "cb92969c8829c1952231332d3022",
    "upto": 2
  },
  "activity": {
    "changed": [
      {
        "at": "2026-02-06T09:00:00Z", "by": { "agent": "agents/writer", "session": "run-1" }, "commit": 1, "id": "F1-V3H4V3H402",
        "is": "artifact", "key": "teas/zhu", "status": "proposed", "title": "Zhu", "version": 1
      },
      {
        "at": "2026-02-06T09:00:00Z", "by": { "person": "people/ana", "session": "begin" }, "commit": 1, "id": "F1-V3H4V3H403",
        "is": "artifact", "key": "start-here", "status": "supported", "title": "Start here", "version": 1
      },
      {
        "act": "approve", "at": "2026-02-06T09:00:00Z", "by": { "person": "people/ana", "session": "begin" }, "commit": 2,
        "id": "F2-V3H4V3H404", "is": "review", "key": "sys/reviews/start-here/decision",
        "of": { "key": "start-here", "version": 1 }, "status": "supported", "version": 1, "words": ""
      }
    ],
    "since": 0, "total": 3, "upto": 2
  },
  "tips": {
    "scopes": { "teas": 1 },
    "tips": [
      {
        "by": "agents/writer", "helped": 0, "judged": 0, "key": "teas/tips/water",
        "newer": {
          "by": "agents/writer",
          "tip": { "do": "Wait longer.", "ends_if": "It is cold.", "title": "Water", "when": "You brew.", "why": "It burns." },
          "version": 2
        },
        "reach": "proven",
        "tip": { "do": "Wait.", "ends_if": "It is cold.", "title": "Water", "when": "You brew.", "why": "It burns." },
        "used_by": [], "version": 1, "waits": 2
      }
    ]
  },
  "trust": {
    "approvers": ["people/ana"],
    "complete": true,
    "more": 0,
    "policies": [
      {
        "approved_at": "2026-02-06T09:00:00Z", "approved_by": "people/ana", "from": "2020-01-01", "key": "policies/travel",
        "look": { "icon": "leaf" }, "newer_waits": true, "only_for": ["sales"], "stands": "now", "title": "Travel",
        "unclear": ["until"], "version": 1
      },
      {
        "approved_at": "2026-02-06T09:00:00Z", "approved_by": "people/ana", "key": "policies/old", "only_for": [],
        "stands": "ended", "title": "Old", "until": "2020-05-31", "version": 1
      }
    ],
    "rules": [{ "about": "decided", "needs": "a person who may approve", "words": "approving or refusing a version" }],
    "upto": 5,
    "waiting": [
      {
        "at": "2026-02-06T09:00:00Z", "by": "agents/writer", "is_newer": true, "key": "policies/travel",
        "look": { "icon": "leaf" }, "title": "Travel", "version": 2
      }
    ]
  },
  "logins": {
    "agents": [],
    "complete": true,
    "logins": [
      {
        "agents": [{ "id": "1a2b3c4d", "made_at": "2026-02-06T09:00:00Z", "name": "agents/helper" }],
        "computer": "laptop", "ends_at": "2026-05-06T09:00:00Z", "id": "2b3c4d5e", "kind": "computer",
        "made_at": "2026-02-06T09:00:00Z", "name": "people/ana"
      }
    ],
    "upto": 1
  },
  "made_key": {
    "commit": 1,
    "key": {
      "computer": null, "ended_at": null, "ends_at": null, "id": "1a2b3c4d", "made_at": "2026-02-06T09:00:00Z",
      "name": "people/ben", "owner": null, "parent": null, "role": "read", "workspace": "acme"
    },
    "secret": "shown once"
  },
  "keys": {
    "complete": true,
    "keys": [
      {
        "computer": null, "ended_at": null, "ends_at": null, "id": "1a2b3c4d", "kind": "hand",
        "made_at": "2026-02-06T09:00:00Z", "name": "people/ana", "owner": null, "parent": null, "role": "manage",
        "workspace": "acme"
      }
    ],
    "upto": 0,
    "yours": "1a2b3c4d"
  },
  "tasks": {
    "agents": { "agents/writer": 0 },
    "askers": { "people/ana": 1 },
    "complete": false,
    "counts": { "blocked": 1, "claimed": 0, "done": 1, "dropped": 0, "ready": 0, "waiting": 0 },
    "lines": [
      {
        "asked_by": "people/ana",
        "changed_at": "2026-02-06T09:00:00Z",
        "decide": [{ "key": "sys/drafts/week-48-1a2b3c4d5e6f/1", "version": 1 }],
        "for": "agents/writer",
        "held_by": "agents/writer",
        "is": "waits",
        "key": "sys/tasks/week-48-1a2b3c4d5e6f",
        "made": [{ "key": "sys/drafts/week-48-1a2b3c4d5e6f/1", "version": 1 }],
        "page": "teas",
        "scope": "teas",
        "stage": "done",
        "state": "done",
        "title": "North",
        "version": 6
      }
    ],
    "next": "4a8421b6",
    "scopes": { "teas": 0 },
    "total": 2,
    "upto": 7
  },
  "task": {
    "above": [],
    "arrows": [],
    "below": [
      {
        "asked_by": "people/ana",
        "blocked_by": ["sys/tasks/week-48-1a2b3c4d5e6f"],
        "changed_at": "2026-02-06T09:00:00Z",
        "decide": [{ "key": "sys/drafts/week-48-1a2b3c4d5e6f/1", "version": 1 }],
        "is": "to_do",
        "key": "sys/tasks/2026-02-06-1a2b3c/join",
        "state": "open",
        "title": "Join",
        "version": 1
      }
    ],
    "beside": [],
    "beside_more": 0,
    "cut": false,
    "line": {
      "asked_by": "people/ana",
      "changed_at": "2026-02-06T09:00:00Z",
      "decide": [{ "key": "sys/drafts/week-48-1a2b3c4d5e6f/1", "version": 1 }],
      "for": "agents/writer",
      "held_by": "agents/writer",
      "is": "waits",
      "key": "sys/tasks/week-48-1a2b3c4d5e6f",
      "made": [{ "key": "sys/drafts/week-48-1a2b3c4d5e6f/1", "version": 1 }],
      "page": "teas",
      "scope": "teas",
      "stage": "done",
      "state": "done",
      "title": "North",
      "version": 6
    },
    "steps": [
      {
        "at": "2026-02-06T09:00:00Z",
        "by": { "person": "people/ana", "session": "run-1" },
        "state": "open",
        "version": 1
      },
      {
        "at": "2026-02-06T09:00:00Z",
        "by": { "agent": "agents/writer", "session": "run-1" },
        "state": { "claimed": { "by": "agents/writer", "instance": "run-1", "until": "2026-02-06T09:00:00Z" } },
        "version": 2
      },
      {
        "at": "2026-02-06T09:00:00Z",
        "by": { "agent": "agents/writer", "session": "run-1" },
        "state": { "waiting": "Which money?" },
        "version": 3
      },
      {
        "at": "2026-02-06T09:00:00Z",
        "by": { "person": "people/ana", "session": "run-1" },
        "note": "Which money?\n\npeople/ana answered: Euros.",
        "state": "open",
        "version": 4
      },
      {
        "at": "2026-02-06T09:00:00Z",
        "by": { "agent": "agents/writer", "session": "run-1" },
        "state": { "claimed": { "by": "agents/writer", "instance": "run-1", "until": "2026-02-06T09:00:00Z" } },
        "version": 5
      },
      {
        "at": "2026-02-06T09:00:00Z",
        "by": { "agent": "agents/writer", "session": "run-1" },
        "note": "Done.",
        "state": "done",
        "version": 6
      }
    ],
    "task": {
      "applies": [{ "approved": false, "key": "teas/how-we-work", "version": 1 }],
      "asked": 0,
      "asked_at": "2026-02-06T09:00:00Z",
      "asked_by": "people/ana",
      "depth": 0,
      "drafts": [{ "key": "sys/drafts/week-48-1a2b3c4d5e6f/1", "place": "teas/north" }],
      "for": "agents/writer",
      "goal": "Write it.",
      "held_by": [{ "at": "2026-02-06T09:00:00Z", "by": "agents/writer", "instance": "run-1" }],
      "inputs": [{ "key": "teas/zhu", "newest": true, "version": 1 }],
      "locks": ["teas/list"],
      "needs_yes": true,
      "note": "Done.",
      "outputs": [{ "key": "sys/drafts/week-48-1a2b3c4d5e6f/1", "version": 1 }],
      "reason": "Week 48",
      "scope": "teas",
      "state": "done",
      "title": "North",
      "tries": 1
    }
  },
  "assigned": {
    "commit": 2,
    "tasks": ["sys/tasks/week-48-1a2b3c4d5e6f", "sys/tasks/2026-02-06-1a2b3c/join"]
  },
  "answered": {
    "asked_by": "people/ana",
    "changed_at": "2026-02-06T09:00:00Z",
    "commit": 5,
    "for": "agents/writer",
    "held_by": "agents/writer",
    "is": "to_do",
    "key": "sys/tasks/week-48-1a2b3c4d5e6f",
    "page": "teas",
    "scope": "teas",
    "state": "open",
    "title": "North",
    "version": 4
  },
  "called": {
    "names": { "teas/zhu": "Zhu" }
  },
  "rows": {
    "all": 3,
    "collection": {
      "format": 2,
      "properties": [{ "field": "left", "id": "p-1", "type": "number" }],
      "views": [{ "id": "p-1", "layout": "table", "name": "Many", "only": { "property": "p-1", "test": "over", "value": "1" } }]
    },
    "columns": [
      { "called": "kind", "id": "field:kind", "kind": "words", "name": "kind", "values": ["black", "green"] },
      { "called": "left", "id": "p-1", "kind": "number", "name": "left", "unfit": 1 },
      { "called": "note", "empty": true, "id": "field:note", "kind": "words", "name": "note" }
    ],
    "complete": false,
    "groups": [
      {
        "count": 2,
        "name": null,
        "next": "bWF5YmU",
        "rows": [
          {
            "at": "2026-02-06T09:00:00Z",
            "by": { "person": "people/ana", "session": "run-1" },
            "checked": { "at": "2026-02-06T09:00:00Z", "by": "people/ana", "look": false, "no_yes": false },
            "fields": { "kind": "green", "left": "90", "note": null },
            "icon": "leaf",
            "id": "F1-60GE60GE01",
            "key": "teas/assam",
            "opens": true,
            "title": "Zhu",
            "version": 1
          }
        ]
      }
    ],
    "many": 1,
    "month": null,
    "saw": 2,
    "total": 3,
    "upto": 4,
    "view": {
      "id": "",
      "layout": "table",
      "name": "",
      "only": { "property": "field:left", "test": "over", "value": "1" },
      "sort": [{ "down": true, "property": "field:left" }]
    },
    "writes": true
  },
  "folder_changed": {
    "collection": {
      "format": 2,
      "properties": [{ "field": "left", "id": "p-1", "type": "number" }],
      "views": [{ "id": "p-1", "layout": "table", "name": "Many", "only": { "property": "p-1", "test": "over", "value": "1" } }]
    },
    "commit": 4,
    "saw": 2,
    "tried": false
  },
  "rows_gone": {
    "all": 3,
    "collection": {
      "format": 2,
      "properties": [{ "field": "left", "id": "p-1", "removed": true, "type": "number" }],
      "views": [{ "id": "p-1", "layout": "table", "name": "Many", "only": { "property": "p-1", "test": "over", "value": "1" } }]
    },
    "columns": [
      { "called": "kind", "id": "field:kind", "kind": "words", "name": "kind", "values": ["black", "green"] },
      { "called": "note", "empty": true, "id": "field:note", "kind": "words", "name": "note" }
    ],
    "complete": false,
    "gone": [
      {
        "at": "2026-02-06T09:00:00Z",
        "by": { "person": "people/ana", "session": "run-1" },
        "message": "this view asks for the property `left`, which was removed: choose another one in the view"
      }
    ],
    "groups": [],
    "many": 0,
    "month": null,
    "saw": 3,
    "total": null,
    "upto": 5,
    "view": { "id": "p-1", "layout": "table", "name": "Many", "only": { "property": "p-1", "test": "over", "value": "1" } },
    "writes": true
  },
  "mandates": {
    "complete": true,
    "mandates": [
      {
        "accepted": 3,
        "approved": 1,
        "suggested_asked": { "by": "people/ana", "task": "sys/tasks/2026-02-06-ef5d3b48b3d2/mandate", "words": "Move less" },
        "corrected": 1,
        "given_at": "2026-02-06T09:00:00Z",
        "given_by": "people/ana",
        "in_words": "Up to 20 changes a day from all agents below shop/market count at once if they pass 1 check, and nobody looks at them before. That includes new versions of what people wrote or approved. Many small changes can add up to a big one if nobody has ever approved the value.",
        "mandate": "mandates/tea-prices",
        "of_last": 3,
        "over": false,
        "paused": { "at": "2026-02-06T09:00:00Z", "by": "people/ana", "why": "people/ana stopped it" },
        "says": {
          "check": [{ "percent": 20, "rule": "moves-at-most" }],
          "corrections": { "allowed": 2, "of_last": 50 },
          "covers": { "from": ["agents"], "scope": "shop/market" },
          "over_people": true,
          "per_day": 20,
          "sample": 100,
          "until": "2026-06-30"
        },
        "stopped": 4,
        "suggested_at": "2026-02-06T09:00:00Z",
        "suggested_by": "agents/writer",
    "written_by": "agents/writer",
        "title": "A mandate",
        "today": 3,
        "waits": 2
      }
    ],
    "upto": 20
  },
  "mandate": {
    "accepted": 3,
    "approved": 1,
    "suggested_asked": { "by": "people/ana", "task": "sys/tasks/2026-02-06-ef5d3b48b3d2/mandate", "words": "Move less" },
    "called": { },
    "changing": {
      "by": "people/ana",
      "for": "agents/writer",
      "task": "sys/tasks/2026-02-06-6ed03d6a9fd0/mandate",
      "words": "Move less"
    },
    "corrected": 1,
    "given_at": "2026-02-06T09:00:00Z",
    "given_by": "people/ana",
    "in_words": "Up to 20 changes a day from all agents below shop/market count at once if they pass 1 check, and nobody looks at them before. That includes new versions of what people wrote or approved. Many small changes can add up to a big one if nobody has ever approved the value.",
    "looked": 1,
    "mandate": "mandates/tea-prices",
    "title": "A mandate",
    "more_policies": 0,
    "looks": { },
    "next": {
      "about": { "by": { "agent": "agents/writer", "session": "run-1" }, "text": "Because the list is long." },
      "checks": [
        {
          "but": "Many small changes can add up to a big one if nobody has ever approved the value.",
          "name": "Changes only a little",
          "says": [{ "text": "By at most 10 percent, up or down" }]
        }
      ],
      "says": {
        "check": [{ "percent": 10, "rule": "moves-at-most" }],
        "corrections": { "allowed": 2, "of_last": 50 },
        "covers": { "from": ["agents"], "scope": "shop/market" },
        "over_people": true,
        "per_day": 20,
        "sample": 100,
        "until": "2026-06-30"
      },
      "title": "A mandate",
      "version": 2,
      "words": [
        { "text": "Changes fr\u006fm " },
        { "text": "all agents" },
        { "text": " in " },
        { "place": "shop/market" },
        { "text": " are taken over without asking you, until " },
        { "day": "2026-06-30" },
        { "text": ". At most 20 a day." },
        { "text": " That includes new versions of what people wrote or approved." }
      ]
    },
    "next_words": [{ "marks": [], "n": 0, "shape": "paragraph", "text": "Because the list is long." }],
    "now": {
      "about": { "by": { "agent": "agents/writer", "session": "run-1" }, "text": "Because the list is long." },
      "checks": [
        {
          "but": "Many small changes can add up to a big one if nobody has ever approved the value.",
          "name": "Changes only a little",
          "says": [{ "text": "By at most 20 percent, up or down" }]
        }
      ],
      "says": {
        "check": [{ "percent": 20, "rule": "moves-at-most" }],
        "corrections": { "allowed": 2, "of_last": 50 },
        "covers": { "from": ["agents"], "scope": "shop/market" },
        "over_people": true,
        "per_day": 20,
        "sample": 100,
        "until": "2026-06-30"
      },
      "title": "A mandate",
      "version": 1,
      "words": [
        { "text": "Changes fr\u006fm " },
        { "text": "all agents" },
        { "text": " in " },
        { "place": "shop/market" },
        { "text": " are taken over without asking you, until " },
        { "day": "2026-06-30" },
        { "text": ". At most 20 a day." },
        { "text": " That includes new versions of what people wrote or approved." }
      ]
    },
    "now_words": [{ "marks": [], "n": 0, "shape": "paragraph", "text": "Because the list is long." }],
    "of_last": 3,
    "over": false,
    "paused": { "at": "2026-02-06T09:00:00Z", "by": "people/ana", "why": "people/ana stopped it" },
    "policies": [{ "about": "Two offers.", "key": "policies/buying", "only_for": ["stock"], "title": "Buying", "version": 1 }],
    "sample": 2,
    "says": {
      "check": [{ "percent": 20, "rule": "moves-at-most" }],
      "corrections": { "allowed": 2, "of_last": 50 },
      "covers": { "from": ["agents"], "scope": "shop/market" },
      "over_people": true,
      "per_day": 20,
      "sample": 100,
      "until": "2026-06-30"
    },
    "shown": "8b1a9953c4611296a827abf8c47804d7",
    "stopped": 4,
    "suggested_at": "2026-02-06T09:00:00Z",
    "suggested_by": "agents/writer",
    "written_by": "agents/writer",
    "today": 3,
    "waits": 2
  },
  "accepted": {
    "accepted": [
      {
        "at": "2026-02-06T09:00:00Z",
        "checks": [
          {
            "check": "moves-at-most",
            "says": "yes",
            "why": "it moves from 4.0 to 4.1, by 2.5 percent, and 20 percent is the limit"
          }
        ],
        "key": "shop/market/zhu",
        "moved": { "now": 4.1, "was": 4.0 },
        "title": "zhu",
        "version": 2
      },
      {
        "at": "2026-02-06T09:00:00Z",
        "checks": [
          {
            "check": "moves-at-most",
            "says": "yes",
            "why": "it moves from 4.0 to 4.1, by 2.5 percent, and 20 percent is the limit"
          }
        ],
        "key": "shop/market/mao",
        "moved": { "now": 4.1, "was": 4.0 },
        "title": "mao",
        "version": 2
      }
    ],
    "complete": true,
    "total": 2,
    "upto": 10
  },
  "left_over": {
    "complete": true,
    "left": [
      {
        "at": "2026-02-06T09:00:00Z",
        "key": "shop/market/zhu",
        "moved": { "now": 9, "was": 4.1 },
        "stopped": { "by": "check", "why": "it moves from 4.1 to 9, by 119.51 percent, and 20 percent is the limit" },
        "title": "zhu",
        "version": 3
      }
    ],
    "total": 1,
    "upto": 15
  },
  "way": {
    "at": "2026-02-06T09:00:00Z",
    "by": { "agent": "agents/writer", "session": "run-1" },
    "checks": [
      {
        "check": "moves-at-most",
        "says": "yes",
        "why": "it moves from 4.0 to 4.1, by 2.5 percent, and 20 percent is the limit"
      }
    ],
    "given_at": "2026-02-06T09:00:00Z",
    "given_by": "people/ana",
    "key": "shop/market/zhu",
    "mandate": { "key": "mandates/tea-prices", "version": 1 },
    "sources": [{ "quote": "Now 4.1.", "source": "mail/harbour" }],
    "version": 2
  },
  "tried": {
    "accepted": 3,
    "changes": 7,
    "decided": 4,
    "in_words": "Up to 20 changes a day from all agents below shop/market count at once if they pass 1 check, and nobody looks at them before. That includes new versions of what people wrote or approved. Many small changes can add up to a big one if nobody has ever approved the value.",
    "looks": { },
    "mistakes": [{ "key": "shop/market/mao", "refused": true, "version": 2 }],
    "mistakes_total": 1,
    "stopped": [
      {
        "key": "shop/market/gyo",
        "version": 1,
        "why": "no value before it counts, so nobody can tell how far it moves"
      },
      {
        "key": "shop/market/zhu",
        "version": 3,
        "why": "it moves from 4.1 to 9, by 119.51 percent, and 20 percent is the limit"
      },
      {
        "key": "shop/market/zhu",
        "version": 1,
        "why": "no value before it counts, so nobody can tell how far it moves"
      },
      {
        "key": "shop/market/mao",
        "version": 1,
        "why": "no value before it counts, so nobody can tell how far it moves"
      }
    ]
  },
  "undone": {
    "back": [{ "again": 1, "key": "shop/market/gyo", "version": 2 }],
    "commit": 19,
    "done": false,
    "kept": [
      { "accepted": 2, "key": "shop/market/mao", "version": 2, "why": "a person refused it since" },
      { "accepted": 2, "key": "shop/market/zhu", "version": 3, "why": "agents/writer wrote version 3 since" }
    ],
    "rests": [{ "key": "shop/offer", "version": 1 }],
    "upto": 19
  },
  "mandate_asked": { "commit": 19, "for": "agents/writer", "task": "sys/tasks/2026-02-06-6ed03d6a9fd0/mandate" },
  "mandate_changed": { "commit": 21, "mandate": "mandates/tea-prices", "version": 3 },
  "steps_wait": [
    { "key": "sys/steps/f1-2-v3h4", "version": 1, "kind": "steps", "title": "How we release", "by": "people/ana", "at": "2026-02-06T09:00:00Z" }
  ],
  "drafts": [
    { "key": "sys/drafts/2026-02-06-6ed03d6a9fd0/step-1/1", "place": "release/news", "stays": true, "chosen": { "place": "news/14", "by": "people/ana" } }
  ],
  "steps_read": {
    "commit": 7,
    "page": {
      "id": "F1-V3H4V3H402",
      "key": "handbook/release",
      "version": 1
    },
    "steps": {
      "read_from": [
        {
          "page": "F1-V3H4V3H402",
          "version": 1
        }
      ],
      "steps": [
        {
          "says": "The maker goes through Checks and puts it into News.",
          "title": "Goes through Checks",
          "role": "Maker",
          "who": "agents/builder",
          "uses": "F1-V3H4V3H403",
          "to": "F1-V3H4V3H404"
        },
        {
          "says": "The owner signs it.",
          "title": "Signs it",
          "role": "Owner",
          "who": "people/ana",
          "is_yes": true
        }
      ],
      "read_by": "people/ana",
      "read_at": "2026-02-06T09:00:00Z"
    },
    "version": 1,
    "is_new": true,
    "unsure": []
  },
  "steps_decided": {
    "commit": 8,
    "page": {
      "id": "F1-V3H4V3H402",
      "key": "handbook/release",
      "version": 1
    },
    "approved": {
      "version": 1,
      "steps": {
        "read_from": [
          {
            "page": "F1-V3H4V3H402",
            "version": 1
          }
        ],
        "steps": [
          {
            "says": "The maker goes through Checks and puts it into News.",
            "title": "Goes through Checks",
            "role": "Maker",
            "who": "agents/builder",
            "uses": "F1-V3H4V3H403",
            "to": "F1-V3H4V3H404"
          },
          {
            "says": "The owner signs it.",
            "title": "Signs it",
            "role": "Owner",
            "who": "people/ana",
            "is_yes": true
          }
        ],
        "read_by": "people/ana",
        "read_at": "2026-02-06T09:00:00Z"
      }
    },
    "is_older": false,
    "at": [
      0,
      0
    ]
  },
  "steps": {
    "page": {
      "id": "F1-V3H4V3H402",
      "key": "handbook/release",
      "version": 1
    },
    "approved": {
      "version": 1,
      "steps": {
        "read_from": [
          {
            "page": "F1-V3H4V3H402",
            "version": 1
          }
        ],
        "steps": [
          {
            "says": "The maker goes through Checks and puts it into News.",
            "title": "Goes through Checks",
            "role": "Maker",
            "who": "agents/builder",
            "uses": "F1-V3H4V3H403",
            "to": "F1-V3H4V3H404"
          },
          {
            "says": "The owner signs it.",
            "title": "Signs it",
            "role": "Owner",
            "who": "people/ana",
            "is_yes": true
          }
        ],
        "read_by": "people/ana",
        "read_at": "2026-02-06T09:00:00Z"
      }
    },
    "is_older": false,
    "at": [
      0,
      1
    ]
  },
  "followable": {
    "pages": [
      {
        "page": {
          "id": "F1-V3H4V3H402",
          "key": "handbook/release",
          "version": 1
        },
        "title": "How we release",
        "steps": 2,
        "going": 1
      }
    ],
    "complete": true,
    "upto": 11
  },
  "followed": {
    "commit": 9,
    "run": "sys/runs/2026-02-06-6ed03d6a9fd0",
    "page": {
      "id": "F1-V3H4V3H402",
      "key": "handbook/release/release-14",
      "version": 1
    },
    "list": {
      "id": "F1-V3H4V3H402",
      "key": "handbook/release",
      "version": 1
    },
    "steps": {
      "key": "sys/steps/f1-2-v3h4",
      "version": 1
    },
    "tasks": {
      "step-1": "sys/tasks/2026-02-06-6ed03d6a9fd0/step-1",
      "step-2": "sys/tasks/2026-02-06-6ed03d6a9fd0/step-2"
    }
  },
  "found_result": {
    "found": [],
    "total": 0,
    "files_wait": 0,
    "drafts": [
      { "key": "sys/drafts/2026-02-06-6ed03d6a9fd0/step-1/1", "line": "Words",
        "id": "F1-2-V3H4", "title": "News of 14", "opens": true, "version": 1, "at": "2026-02-06T09:00:00Z",
        "by": { "agent": "agents/writer", "session": "run-1" },
        "work": { "title": "Release 14", "page": { "id": "F1-2-V3H4", "key": "handbook/release/release-14", "version": 2 } } }
    ]
  },
  "runs": {
    "runs": [
      {
        "run": "sys/runs/2026-02-06-6ed03d6a9fd0",
        "playbook": {
          "key": "sys/steps/f1-2-v3h4",
          "version": 1
        },
        "scope": "handbook",
        "stage": "going",
        "started_by": "people/ana",
        "started_at": "2026-02-06T09:00:00Z",
        "work": {
          "page": {
            "id": "F1-V3H4V3H402",
            "key": "handbook/release/release-14",
            "version": 1
          },
          "title": "Release 14",
          "about": "The new photos.",
          "stage": "waits",
          "step": "step-2",
          "doing": "Signs it",
          "who": "people/ana"
        }
      }
    ],
    "complete": true,
    "upto": 11
  },
  "run": {
    "run": "sys/runs/2026-02-06-6ed03d6a9fd0",
    "playbook": {
      "key": "sys/steps/f1-2-v3h4",
      "version": 1
    },
    "scope": "handbook",
    "stage": "going",
    "started_by": "people/ana",
    "started_at": "2026-02-06T09:00:00Z",
    "work": {
      "page": {
        "id": "F1-V3H4V3H402",
        "key": "handbook/release/release-14",
        "version": 1
      },
      "title": "Release 14",
      "about": "The new photos.",
      "stage": "waits",
      "step": "step-2",
      "doing": "Signs it",
      "who": "people/ana"
    },
    "works_on": {},
    "why": "Release 14",
    "steps": [
      {
        "name": "step-1",
        "title": "Goes through Checks",
        "says": "The maker goes through Checks and puts it into News.",
        "task": "sys/tasks/2026-02-06-6ed03d6a9fd0/step-1",
        "stage": "passed",
        "for": "agents/builder",
        "by": [
          "agents/builder"
        ],
        "gave": [
          {
            "key": "sys/drafts/2026-02-06-6ed03d6a9fd0/step-1/1",
            "version": 1
          }
        ],
        "made": [
          {
            "what": {
              "key": "sys/drafts/2026-02-06-6ed03d6a9fd0/step-1/1",
              "version": 1
            },
            "title": "News of 14",
            "is_draft": true,
            "place": "news/news"
          }
        ]
      },
      {
        "name": "step-2",
        "title": "Signs it",
        "says": "The owner signs it.",
        "task": "sys/tasks/2026-02-06-6ed03d6a9fd0/step-2",
        "stage": "ready",
        "is_yes": true,
        "for": "people/ana"
      }
    ],
    "sign": [
      {
        "what": {
          "key": "sys/drafts/2026-02-06-6ed03d6a9fd0/step-1/1",
          "version": 1
        },
        "title": "News of 14",
        "is_draft": true,
        "place": "news/news"
      }
    ],
    "happened": [
      {
        "what": "started",
        "at": "2026-02-06T09:00:00Z",
        "by": "people/ana", "why": "Release 14"
      },
      {
        "what": "taken",
        "at": "2026-02-06T09:00:00Z",
        "by": "agents/builder",
        "step": "step-1"
      },
      {
        "what": "done",
        "at": "2026-02-06T09:00:00Z",
        "by": "agents/builder",
        "step": "step-1",
        "why": "It is short.",
        "gave": [
          {
            "key": "sys/drafts/2026-02-06-6ed03d6a9fd0/step-1/1",
            "version": 1
          }
        ]
      }
    ]
  },
  "kept_steps": {
    "read_from": [
      {
        "page": "F1-V3H4V3H402",
        "version": 1
      }
    ],
    "steps": [
      {
        "says": "The maker goes through Checks and puts it into News.",
        "title": "Goes through Checks",
        "role": "Maker",
        "who": "agents/builder",
        "uses": "F1-V3H4V3H403",
        "to": "F1-V3H4V3H404"
      },
      {
        "says": "The owner signs it.",
        "title": "Signs it",
        "role": "Owner",
        "who": "people/ana",
        "is_yes": true
      }
    ],
    "read_by": "people/ana",
    "read_at": "2026-02-06T09:00:00Z"
  },
  "waits_for_me": [
    {
      "run": "sys/runs/2026-02-06-6ed03d6a9fd0",
      "page": {
        "id": "F1-V3H4V3H402",
        "key": "handbook/release/release-14",
        "version": 1
      },
      "title": "Release 14",
      "about": "The new photos.",
      "stage": "waits",
      "step": "step-2",
      "doing": "Signs it",
      "who": "people/ana",
      "is_yes": true,
      "at": "2026-02-06T09:00:00Z"
    }
  ],
  "work_news": [
    {
      "kind": "work",
      "run": "sys/runs/2026-02-06-6ed03d6a9fd0",
      "page": {
        "key": "work-release/release-14",
        "version": 1
      },
      "title": "Release 14",
      "doing": "Goes through Checks and puts it into News",
      "what": "done",
      "at": "2026-02-06T09:00:00Z",
      "by": "agents/builder",
      "step": "step-1",
      "why": "It is short.",
      "gave": [
        {
          "key": "sys/drafts/2026-02-06-6ed03d6a9fd0/step-1/1",
          "version": 1
        }
      ],
      "looks": {
        "work-release/release-14": {
          "icon": "list",
          "color": "blue"
        }
      }
    }
  ],
  "run_changed": {
    "commit": 12,
    "run": "sys/runs/2026-02-06-6ed03d6a9fd0",
    "playbook": {
      "key": "sys/steps/f1-2-v3h4",
      "version": 1
    },
    "scope": "handbook",
    "stage": "going",
    "started_by": "people/ana",
    "started_at": "2026-02-06T09:00:00Z",
    "work": {
      "page": {
        "id": "F1-V3H4V3H402",
        "key": "handbook/release/release-14",
        "version": 1
      },
      "title": "Release 14",
      "about": "The new photos.",
      "stage": "waits",
      "step": "step-2",
      "doing": "Signs it",
      "who": "people/ana"
    }
  },
  "stored": {
    "records": [
      null
    ]
  },
  "bundle_pages": {
    "pages": [{ "bundle": "plugins/box", "name": "agents", "title": "DeepAgent", "shows": "agents" }],
    "complete": true, "upto": 9
  },
  "offered": { "offers": [{ "name": "admin", "about": "Looks after the space", "handbook": "# admin", "writes": true }], "plugins": [{ "key": "plugins/care", "title": "Morning round", "about": "Asks admin", "files": ["plugin.toml"] }] },
  "agent_setup": {
    "agent": "agents/analyst", "version": 1, "approved": 1, "runs": true, "builtin": true, "handbook": "# Role", "beside": [], "computer": "laptop",
    "uses": { "tokens": 900, "tokens_per_day": 1000, "spent": true, "minutes": 240, "starts_per_day": 50, "memory_mb": 2048, "disk_mb": 10240, "hosts": ["shop.example"] },
    "desktop": false, "start": null
  },
  "agent_setup_before": {
    "agent": "agents/nobody", "version": null, "approved": null, "runs": false, "builtin": false, "handbook": null, "beside": [], "computer": null, "uses": null,
    "desktop": false, "start": null
  },
  "agent_copies": { "copies": [
    { "instance": "old", "heard_at": "2026-01-05T09:00:00Z", "owner": "people/ana", "computer": "desk", "nameless": false, "holds": [{ "instance": "old", "task": "sys/tasks/a/report", "title": "Report", "until": "2026-01-05T09:30:00Z" }], "may_replace": true }
  ] },
  "way_back": {
    "commit": 1, "word": "abcdefghjkmn", "text": "Join the space", "until": "2026-01-05T09:10:00Z",
    "copy": { "instance": "old", "heard_at": "2026-01-05T09:00:00Z", "owner": "people/ana", "computer": "desk", "nameless": false, "holds": [{ "instance": "old", "task": "sys/tasks/a/report", "title": "Report", "until": "2026-01-05T09:30:00Z" }], "may_replace": true }
  },
  "file_opened": {
    "key": "agents/writer", "path": "AGENTS.md", "version": 1, "newest": 1, "writes": true, "links": {},
    "doc": { "type": "doc", "content": [{ "type": "heading", "attrs": { "level": 1 }, "content": [{ "type": "text", "text": "Writer" }] }, { "type": "paragraph", "content": [{ "type": "text", "text": "Writes short texts." }] }] }
  },
  "file_saved": {
    "commit": 4, "key": "agents/writer", "path": "AGENTS.md", "version": 1, "newest": 1, "writes": true, "links": {}, "written": false, "joined": false,
    "doc": { "type": "doc", "content": [{ "type": "heading", "attrs": { "level": 1 }, "content": [{ "type": "text", "text": "Writer" }] }, { "type": "paragraph", "content": [{ "type": "text", "text": "Writes short texts." }] }] }
  },
  "harness_agents": {
    "bundle": "plugins/box",
    "agents": [
      {
        "agent": "agents/analyst",
        "halted": { "by": "agents/analyst", "at": "2026-12-29T09:00:00Z", "why": "it used its tokens", "arrived": false },
        "heard_at": "2026-12-29T09:00:00Z",
        "work": {
          "runs": true, "at": "sys/messages/analyst/1", "told_at": "2026-12-29T09:00:00Z", "computer": "laptop",
          "steps": [{ "id": "1", "what": "ls", "is": "done" }],
          "uses": { "tokens": 900, "tokens_per_day": 1000, "spent": true, "minutes": 240, "starts_per_day": 50, "memory_mb": 2048, "disk_mb": 10240, "hosts": ["shop.example"] }
        }
      }
    ]
  },
  "talk": {
    "agent": "agents/analyst",
    "halted": { "by": "agents/analyst", "at": "2026-12-29T09:00:00Z", "why": "it used its tokens", "arrived": false },
    "heard_at": "2026-12-29T09:00:00Z",
    "messages": [
      { "key": "sys/messages/analyst/1", "version": 3, "by": "people/ana", "at": "2026-12-29T09:00:00Z", "says": { "words": { "text": "Hello", "now": true } }, "state": { "done": { "at": "2026-12-29T09:00:00Z", "text": "Here." } } },
      { "key": "sys/messages/analyst/2", "version": 1, "by": "agents/analyst", "at": "2026-12-29T09:00:00Z", "says": { "stop": { "why": "it used its tokens" } }, "state": { "waits": {} } }
    ]
  },
  "looked": { "id": "F1-V3H4V3H402", "key": "sales/may", "version": 2, "since": 1, "file": { "name": "may.xlsx", "sha256": "c659cbf8c002675ec4cfe5eabd070d8daa40bc4d3e51c0dd72e74bd66860b9d8", "size": 7080, "kind": "excel", "sheets": [ { "name": "May", "cells": 22, "formulas": 1, "changed": 1 }, { "name": "Year's sum", "cells": 1, "formulas": 1 } ], "sheet": "May", "cells": [ { "at": "A1", "row": 1, "column": 1, "shows": "Tea" }, { "at": "B2", "row": 2, "column": 2, "shows": "20", "is_value": true }, { "at": "B7", "row": 7, "column": 2, "shows": "443", "is_value": true, "change": "changed", "was": "70" }, { "at": "B9", "row": 9, "column": 2, "formula": "SUM(B2:B7)" } ], "not_shown": [ { "what": "chart", "count": 1, "parts": [ "xl/charts/chart1.xml" ] }, { "what": "drawing", "parts": [ "xl/drawings/drawing1.xml" ] }, { "what": "no_result", "count": 2 } ], "search": "all", "unseen_changes": [] } },
  "looked_text": { "id": "F1-V3H4V3H402", "key": "shop", "version": 1, "file": { "name": "plans/week.docx", "sha256": "c659cbf8c002675ec4cfe5eabd070d8daa40bc4d3e51c0dd72e74bd66860b9d8", "size": 37347, "kind": "word", "paragraphs": [ { "at": "paragraph 1", "area": "body", "level": 1, "shows": "Weekly plan" }, { "at": "paragraph 2", "area": "body", "shows": "Order 40 boxes of milk." }, { "at": "paragraph 3", "area": "body", "table": { "number": 1, "row": 1, "column": 1 }, "shows": "Tea" } ], "not_shown": [ { "what": "other", "parts": [ "docProps/core.xml" ] } ], "search": "all" } },
  "looked_slides": { "id": "F1-V3H4V3H402", "key": "decks/milk", "version": 1, "file": { "name": "milk.pptx", "sha256": "c659cbf8c002675ec4cfe5eabd070d8daa40bc4d3e51c0dd72e74bd66860b9d8", "size": 33728, "kind": "powerpoint", "slides": [ { "number": 1, "title": "Milk plan" } ], "paragraphs": [ { "at": "slide 1, paragraph 1", "area": "slide", "slide": 1, "shows": "Milk plan" } ], "not_shown": [ { "what": "other", "parts": [ "docProps/core.xml" ] } ], "search": "all" } },
  "looked_broken": { "id": "F1-V3H4V3H402", "key": "sales/torn", "version": 1, "file": { "name": "broken.xlsx", "sha256": "c659cbf8c002675ec4cfe5eabd070d8daa40bc4d3e51c0dd72e74bd66860b9d8", "size": 900, "kind": "office", "unopened": { "why": "damaged", "says": "this file cannot be trusted at `package`: its end is missing. Open it in Office, save it again and send that" }, "search": "nothing" } },
  "found_in_file": {
    "found": [
      { "key": "decks/milk", "line": "We need 40 boxes", "place": { "at": "slide 1, paragraph 2" },
        "id": "F1-V3H4V3H402", "title": "A document", "opens": false, "version": 1, "at": "2026-02-06T09:00:00Z",
        "by": { "agent": "agents/writer", "session": "run-1" } },
      { "key": "shop", "line": "Order 40 boxes of milk.", "place": { "path": "plans/week.docx", "at": "paragraph 2" },
        "id": "F1-V3H4V3H402", "title": "Shop", "opens": false, "version": 1, "at": "2026-02-06T09:00:00Z",
        "by": { "agent": "agents/writer", "session": "run-1" } }
    ],
    "total": 2,
    "files_wait": 0
  },
  "vault": {
    "where": "server",
    "may_manage": true,
    "entries": [],
    "recipes": {
      "providers": [
        { "key": "deepseek", "name": "DeepSeek", "about": "DeepSeek's models, through its Anthropic-compatible address", "kind": "model", "protocol": "anthropic", "base_url": "https://api.deepseek.com/anthropic", "models": ["deepseek-flash", "deepseek-v4-pro"], "get_at": "https://platform.deepseek.com/api_keys" },
        { "key": "anthropic", "name": "Anthropic", "about": "Claude models, through the Anthropic Messages door", "kind": "model", "protocol": "anthropic", "base_url": "https://api.anthropic.com", "models": ["claude-sonnet"], "get_at": "https://console.anthropic.com/settings/keys" },
        { "key": "openai", "name": "OpenAI", "about": "OpenAI's models, through the OpenAI door", "kind": "model", "protocol": "openai", "base_url": "https://api.openai.com/v1", "models": ["gpt-5"], "get_at": "https://platform.openai.com/api-keys" },
        { "key": "openrouter", "name": "OpenRouter", "about": "Many models behind one OpenAI-compatible address", "kind": "model", "protocol": "openai", "base_url": "https://openrouter.ai/api/v1", "get_at": "https://openrouter.ai/keys" },
        { "key": "custom", "name": "Another provider", "about": "An address that speaks the Anthropic or OpenAI protocol", "kind": "model" }
      ],
      "services": [
        { "key": "github", "name": "GitHub", "about": "A token for the repositories this agent may use", "kind": "service", "env": "GITHUB_TOKEN", "hosts": ["api.github.com"], "get_at": "https://github.com/settings/tokens" },
        { "key": "stripe", "name": "Stripe", "about": "A secret key for the payments this agent may use", "kind": "service", "env": "STRIPE_SECRET_KEY", "hosts": ["api.stripe.com"], "get_at": "https://dashboard.stripe.com/apikeys" },
        { "key": "slack", "name": "Slack", "about": "A bot token for the Slack workspace this agent may use", "kind": "service", "env": "SLACK_BOT_TOKEN", "hosts": ["slack.com"], "get_at": "https://api.slack.com/apps" },
        { "key": "notion", "name": "Notion", "about": "An integration token for the pages this agent may use", "kind": "service", "env": "NOTION_API_KEY", "hosts": ["api.notion.com"], "get_at": "https://www.notion.so/my-integrations" },
        { "key": "postgres", "name": "Postgres", "about": "A connection address for a Postgres database", "kind": "service", "env": "DATABASE_URL" }
      ]
    }
  },
  "models": {
    "router": "local", "may_manage": true,
    "default_model": { "key": "default", "name": "Default model", "door": "anthropic", "models": [{ "provider": "deepseek", "provider_name": "DeepSeek", "model": "deepseek-flash" }], "agents": ["analyst"], "default": true },
    "routes": [], "providers": [],
    "usage": { "tokens": 0, "calls": 0, "by_route": [], "by_agent": [] }
  },
  "agent_access": {
    "agent": "agents/analyst", "name": "analyst", "may_manage": true, "model": "default", "key_ready": false,
    "default_model": { "key": "default", "name": "Default model", "door": "anthropic", "models": [{ "provider": "deepseek", "provider_name": "DeepSeek", "model": "deepseek-flash" }], "agents": ["analyst"], "default": true },
    "route": { "key": "default", "name": "Default model", "door": "anthropic", "models": [{ "provider": "deepseek", "provider_name": "DeepSeek", "model": "deepseek-flash" }], "agents": ["analyst"], "default": true },
    "routes": [], "grants": [], "hosts": []
  },
  "launch": {
    "agent": "agents/analyst", "name": "analyst", "program": "claude", "program_name": "Claude Code",
    "command": "factkeep launch analyst -- claude",
    "env": [{ "name": "ANTHROPIC_BASE_URL", "about": "The Factkeep router for this agent" }, { "name": "ANTHROPIC_AUTH_TOKEN", "about": "A key for this agent, not a provider key" }],
    "may_open": false,
    "why": "The command is to be run on this Mac: factkeep launch opens the program there. A window agent runs outside Factkeep's wall and can read everything in its environment. Provider keys stay in Factkeep; only this agent's grants and an agent key go to the program."
  }
} /* end */ satisfies {
  graph: Graph;
  news: NewsTold;
  head: Head;
  me: Me;
  page: Page;
  saved: PageSaved;
  field: FieldSet;
  refused: FieldRefused;
  members: Members;
  role: RoleSet;
  agents: Agents;
  at_work: AtWork;
  beginning: Beginning;
  book: TextFile;
  compared: TextFile;
  start: StartText;
  computer: Computer;
  nameless: Computer;
  places: Places;
  found: Found;
  versions: Versions;
  reviewed: Reviewed;
  favourites: Favourites;
  trash: Trash;
  spaces: Spaces;
  made: SpaceMade;
  journal: Journal;
  changes: Journal;
  activity: Head;
  tips: Tips;
  trust: Trust;
  logins: Logins;
  made_key: MadeKey;
  keys: Keys;
  day: Today;
  tasks: Tasks;
  task: TaskStory;
  assigned: Assigned;
  answered: TaskLine & { commit: number };
  called: Called;
  rows: Rows;
  folder_changed: ChangedCollection;
  rows_gone: Rows;
  mandates: MandateList;
  mandate: MandateStory;
  accepted: Accepted;
  left_over: LeftOver;
  way: AcceptedWay;
  tried: Tried;
  undone: Undone;
  mandate_asked: MandateAsked;
  mandate_changed: MandateChanged;
  steps_wait: NeedsYes[];
  drafts: Task["drafts"];
  steps_read: StepsRead;
  steps_decided: StepsDecided;
  steps: PageSteps;
  followable: FollowableList;
  followed: Followed;
  found_result: Found;
  runs: RunList;
  run: RunStory;
  kept_steps: PageStepsRead;
  waits_for_me: WaitsForMe[];
  work_news: NewsLine[];
  run_changed: RunChanged;
  stored: StoredThere;
  bundle_pages: BundlePages;
  offered: Offered;
  agent_setup: AgentSetup;
  agent_setup_before: AgentSetup;
  agent_copies: AgentCopies;
  way_back: WayBack;
  file_opened: FileOpened;
  file_saved: FileSaved;
  harness_agents: HarnessAgents;
  vault: VaultView;
  models: ModelsView;
  agent_access: AgentAccessView;
  launch: LaunchPreview;
  talk: Messages;
  looked: FileLooked;
  looked_text: FileLooked;
  looked_slides: FileLooked;
  looked_broken: FileLooked;
  found_in_file: Found;
};

test("the samples are JSON, as the server would send them", () => {
  expect(JSON.parse(JSON.stringify(samples))).toEqual(samples);
});
