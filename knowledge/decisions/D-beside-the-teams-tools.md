---
id: D-beside-the-teams-tools
type: decision
date: 2026-12-26
status: active
title: Knowstrata stands beside the tools of a team and replaces none
---

# Knowstrata stands beside the tools of a team and replaces none

## Decision

The owner decided this on 26 December 2026, after a study of how software teams of people and agents work.

- **Tickets stay in the tracker, and code stays in the code host.** Knowstrata holds decisions, current facts, the scope of agents' work and approvals, and links to the rest.
- **Our own tasks are for the steps that agents do.** They are not a second place for the tickets of a team.
- **Each connection is a separate program with a login of its own.** It only reads at first, and may only propose here ([[D-plugins-are-programs]]). The code host comes first, then the tracker, then chat.
- **We store a link and one approved sentence,** not a copy of a message or a ticket.
- **No connection holds a key to production.**

## Why

A team can begin on the day it hears of us only if it need not move. Trackers, code hosts and AI reviewers are good already, and a second board would bring the double writing that we want to end. The gap that others leave open is the decision that does not travel with the work, and agents that act on old facts.

## What is not shown yet

Nobody has shown that a shared layer makes a software team faster, and our own tests do not show it. So the first connection stays small. A pilot counts for two weeks why work waits, before any product is used. If missing or old information causes fewer than one in five of the delays, we stop there for that team.

## What would reverse it

- Teams in the pilot ask to drop their tracker, because our tasks do all they need.
- The code hosts and trackers close the access that a small program of one team needs.
