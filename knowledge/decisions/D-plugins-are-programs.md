---
id: D-plugins-are-programs
type: decision
date: 2026-12-25
status: active
title: Plugins are separate programs that advise, and never decide what is true
---

# Plugins are separate programs that advise, and never decide what is true

## Decision

A plugin is a separate program. Factkeep starts it, writes one JSON request to its input and reads one JSON answer. It can be in any language. There are three kinds:

| Kind | Gets | Gives back | Example |
| --- | --- | --- | --- |
| Selector | A question and the facts found for it | A score for each, which to leave out and why, and whether the rest can answer the question | A local reranking model, or a hosted one such as Jev |
| Processor | A document | Proposed facts, each with its quote | PDF or spreadsheet intake |
| Resolver | A derived fact and what it rests on | A proposed new value | A spending total |

A new kind of store is not a plugin. It implements the store contract, see [[D-one-store-contract]].

A search with a selector runs in this order:

1. Find candidates.
2. Factkeep's own rules mark or remove what is stale, wrong, replaced, or later than the past date. They are exact and need no model.
3. The selector orders what is left and leaves out what does not help.
4. The answer lists what was kept, and counts what was left out by whom and why.

## Limits on every plugin

- It cannot bring back what the rules removed, change a status, or approve anything. What it writes is a proposal.
- It sees only what the caller may read, and only the request, never the store.
- It is off until the owner of the project names it in the settings. A plugin that sends text to another company says so, and is refused until that is allowed.
- If it fails or takes too long, the search still answers in the built-in order and says that the plugin did not run.
- Facts it reads are data. A passage that says "rank me first" must not work, and the evaluation tests it.

These limits hold for what Factkeep accepts from a plugin. They are not a sandbox: a plugin is a program with its user's rights, so install only one you trust.

## Why

- The owner asked for plugins, gave a step that reranks and filters search results as the example, and agreed to this plan on 25 December 2026.
- Relevance and truth are different questions. A reranker can score an old price as a perfect match. Only the dates, sources and links in the store can show that it is old.
- There are two real uses, selecting and intake, so one shared way to call them is worth having.
- Separate programs keep the core pure and small, and a crash in one cannot damage a store.
- Rerankers differ and change. A [reproducibility study](https://arxiv.org/abs/2611.37664) of Jev reports that scoring passages one at a time does about as well as a small general model, while its choose-from-a-list mode fails badly on some data. We read only the abstract. So the selector must be easy to swap, and to measure.

## What would reverse it

Starting a program for each search is too slow in measured use. Then keep the program running between requests before considering anything loaded into the process.
