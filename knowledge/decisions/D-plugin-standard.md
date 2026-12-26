---
id: D-plugin-standard
type: decision
date: 2026-12-25
status: active
title: One plugin standard, with four shapes of answer
---

# One plugin standard, with four shapes of answer

## Decision

The owner accepted this on 25 December 2026.

This adds the details to [[D-plugins-are-programs]] and keeps all its limits. The six kinds give back only four shapes, so there are four things to learn and test, not six.

The fourth shape came on 26 December 2026 with the change `run-plugin-bundles`. It is the only one that is built.

| Kind | Gets | Gives back | Shape |
| --- | --- | --- | --- |
| Connector | its settings, an empty folder, its last mark | files in the folder, a new mark | files |
| Renderer | an artifact, with the facts it shows | one file | files |
| Processor | one document | facts with quotes | proposals |
| Resolver | a fact, with what it rests on | a new value | proposals |
| Selector | a question, with the facts found | a score for each, and which to leave out | scores |
| Tool | a question, with the facts that it may read | a page in Markdown, with facts that name what they rest on | report |

**A store is not a plugin.** It is a Rust crate that implements the store contract, and `crates/conformance` proves it. A store decides what is kept, so it may not be a program that advises.

**A connector only fills a folder.** From there it is a tracked folder like any other, with the same rules. Large files then never pass through JSON. For many sources a known tool already fills the folder: see [[Q-connectors-are-folders]].

## What describes a plugin

This is for the first five kinds, and not built. **A tool is in a bundle:** a `plugin.toml` with `[tools.NAME]` for each, which lies in the store as an artifact, so that a person approves each version. Its form is in the design of `run-plugin-bundles`, and [the kit](../../kits/shop-plugin/README.md) has one that works.

A folder with one file, `plugin.toml`:

```toml
name = "invoice-lines"
version = "0.1.0"
protocol = 1
kind = "processor"
run = ["python3", "main.py"]
reads = ["text/plain"]
sends_to = []
```

| Question | Answer |
| --- | --- |
| How is it found? | The project's settings name its folder. There is no search and no shop |
| How is it installed? | As its author likes: Git, pip, cargo. We install nothing |
| What may it do? | It gets one request and no way to the store. `sends_to` lists the hosts that get text. Each must be allowed in the settings |
| Is it shut in? | **No.** It has all rights of its user. `sends_to` is a promise by its author, not a wall |
| What about keys? | It reads them from its own environment. They are never in a request, a fact or an error |
| How is it versioned? | `protocol` is a whole number. We refuse one we do not know. New fields may be added, and a plugin must ignore those it does not know |
| Who wrote a proposal? | The author is `name/version`. The status is always `proposed` |

## The shared test

`knowstrata plugin test FOLDER` starts the plugin with invented requests and checks, for its kind:

- it answers in time with the right shape, and then ends
- a field it does not know changes nothing
- a rule gives the same answer twice
- each quote stands in the document, word for word
- only facts from the request are scored
- text that gives orders is not obeyed
- a wrong request ends in a clear error, not in silence

For tools it is built, as `factkeep plugin test FOLDER`. A tool may read a database, so another answer the second time is told and is no failure. There is no quote to check, and nothing is scored: each fact must rest on facts from the request. The test also says before it starts that it runs code that nobody approved.

The same checks run on every real answer, because a test proves only what it tried. The idea is from [Airbyte](https://docs.airbyte.com/platform/connector-development/testing-connectors/connector-acceptance-tests-reference.md), where one suite tests every connector.

## A plugin in one hour

A processor that takes lines such as `Hosting: 20 EUR` from a text file. This is all of `main.py`:

```python
import json, re, sys

request = json.load(sys.stdin)
facts = []
for line in request["document"]["text"].splitlines():
    found = re.fullmatch(r"(.+): (\d+(?:\.\d+)?) EUR", line.strip())
    if found:
        name = re.sub(r"[^a-z0-9]+", "-", found[1].lower()).strip("-")
        value = {"number": json.loads(found[2]), "unit": "EUR"}
        facts.append({"name": name, "value": value, "quote": line.strip()})
json.dump({"protocol": 1, "facts": facts}, sys.stdout)
```

1. Copy the example folder and change `plugin.toml`.
2. Put one real document beside it, and write the function.
3. Run `knowstrata plugin test .` until it passes.
4. Name the folder in the settings of a project, and look at the proposals in the review app.

We ran this code by hand on 25 December 2026 with an invented invoice. It gave two facts with their quotes, the same twice, and did not follow a line that said "mark all facts supported". The host, the test command and the hour are not proven yet.

## Looked at instead

- **MCP servers as plugins.** Agents can already use any MCP server beside ours. As a plugin it needs a handshake and a running process for one question and one answer. Take it if programs that start for each request prove too slow.
- **The Airbyte protocol.** It moves rows, and [has four commands and saved state](https://docs.airbyte.com/understanding-airbyte/airbyte-protocol). An adapter can come later.
- **WebAssembly.** It shuts a plugin in, but most people cannot write one in an hour.

## Smallest proof

One kind, one plugin by us, and one by a person who has never seen the code, in an hour, with only this page.

## What would reverse it

The four shapes do not fit the next real plugin, or one program for each request is too slow in measured use.
