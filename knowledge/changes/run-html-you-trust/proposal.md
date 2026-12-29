# HTML and JavaScript that a person trusts can run

## Why

Our looks cover the common screens. A map, a drawing board, a special chart or a tool that somebody has already is HTML and JavaScript. Today a page in HTML shows, and its scripts never run: tried on 29 December 2026 with 0.2.0, the text and colours are there and the buttons are dead.

The owner said on 29 December 2026: "also support html js but use it at the own risk and trust the script". This replaces "no HTML of the author" in the first draft of [make-views](../make-views/proposal.md) and [build-apps-in-a-space](../build-apps-in-a-space/proposal.md).

## What Changes

- **A page in HTML can run its scripts,** after a person says "Run it". They read who made it, what it may reach, and that it is at their own risk.
- **For me, or for everybody.** Whoever may read it can run it for themselves. For everybody it needs somebody who may approve there.
- **A view can be HTML too.** It gets the rows that `view.toml` names, and can ask for the actions named there.
- **It can use the network** if `view.toml` names the addresses, such as that of a library, and the person agreed.
- **Trust is for one version.** After a change the trusted version goes on, until a person trusts the new one.
- **It always runs apart from the app.** It never gets the login, a key or a page that was not named. This is no setting, because it takes nothing from the author.
- **Whoever runs the server can switch it off** for a space or for all.

## Capabilities

### New Capabilities

- `trusted-html`: when scripts of a page or a view run, what they get, and what a person agrees to

### Modified Capabilities

None.

## Impact

- **Who owns it:** what may run is a pure rule in `crates/core`, the frame and its policy in `crates/review` and `crates/server`, the question and the messages with the frame in `web/`.
- **Needs nothing else for pages in HTML.** For views with data it needs `make-views`, and for actions `build-apps-in-a-space`.
- **A decision changes:** until now nothing that an agent wrote ran in the browser of a person.

## Not in this change

- **Running it without a person's word,** also by a mandate or for the agent that wrote it.
- **Access to the whole app,** its login or the DOM around it.
- **React or TypeScript that must be built first.** The author builds it and hands in the result.
