---
id: D-sources-in-surfaces-out
type: decision
date: 2026-12-25
status: active
title: Any source comes in as tracked facts, and any surface is made from them
---

# Any source comes in as tracked facts, and any surface is made from them

## Decision

One loop, with the same link, `rests on`, through all of it:

| Step | What happens | Who does it |
| --- | --- | --- |
| Track | A file, feed, table or online document becomes a source with a version | A connector |
| Extract | Its content becomes proposed facts, each with the exact words or cell | A processor, or an agent |
| Check | A schema refuses the wrong shape. Rules mark what is stale, due or disputed | Factkeep |
| Calculate | A derived fact holds a formula over other facts | Factkeep for formulas, a resolver for the rest |
| Render | A template and facts become a document, page, table or export | A renderer |
| Answer back | A comment, a decision or an edit becomes a fact or a proposal | People and agents |

If a source changes, everything above it is stale, through to the last document. Formulas and renders can then be made again without a model. Agents are asked only for what needs judgement.

Two plugin kinds are added to [[D-plugins-are-programs]], under the same limits:

- **Connector:** lists what is in a source, says what changed since last time, and fetches it.
- **Renderer:** turns a finished artifact into a format, such as PDF, a spreadsheet or an online document.

## Rules

- **A number in a document is a reference, not typed text.** The template names the fact, and Factkeep writes the value and the citation together. So a rendered number cannot differ from its source.
- **A schema belongs to a scope.** It gives the fields, types, units and which are needed. The same schema checks writes, gives a table its columns and tells an agent what to fill in.
- **A formula is data, never a program.** It can only read facts and calculate. It has no files, network or clock.
- **An export says which versions it was made from.** So an old PDF can be checked later.
- **An edit made in an export comes back as a proposal.** It never overwrites a fact. PDF is one way.
- **A search index is a surface too.** It can be thrown away and built again, and an answer from it still goes through the rules on dates and staleness.
- **Bulk data stays where it is.** A table of a million rows is one tracked source with a hash. Only the results that people rely on become facts.
- **A source keeps its readers.** Facts from a private folder go to no space whose members may not read that folder. See [[D-accounts-stay-separate]].

## What we do not build

A scheduler, an ETL platform, a dashboard designer or a new word processor. Existing tools start `factkeep`, and it writes to the formats they read.

## First slice

A folder of invented CSV and Markdown files, tracked as sources. A few facts taken from them, two formulas, one report template. The report is rendered as Markdown, HTML and CSV.

It is proven when one changed cell in the folder makes exactly the right facts and the report stale, one command makes them right again without a model, and a person can go from a number in the page to the cell it came from.

Then, each when the one before is used: S3 and RSS connectors, spreadsheets and PDF, Google Docs and Sheets, search by meaning.

## Why

- The owner asked on 25 December 2026 for any data source to be tracked, calculated, rendered and reviewed, by programs, rules, formulas, agents and people, and agreed to this plan and its first slice the same day.
- The parts exist: versions, stale facts and evidence are built, and artifacts with citations are being built. What is missing is the two ends and the calculation between them.
- Plain files gave every right answer in our baseline runs of up to 3,000 notes. A source that changes under many documents is a harder case, and may be where this is worth using. That is a guess until it is measured.

## What would reverse it

The first slice does not beat an agent with a script and plain files, by an evaluation with rules written first. Then keep facts and artifacts, and leave the two ends to other tools.
