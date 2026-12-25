# Factkeep vault

Start with [Architecture](Architecture.md) for the parts, [Roadmap](Roadmap.md) for the order, [Glossary](Glossary.md) for the words and [METHOD](METHOD.md) for how notes work.

What we are building and how we know it works: [Vision](Vision.md), [Journeys](Journeys.md), [Quality](Quality.md) and [Team](Team.md).

<!-- auto:start -->

## Claims

- [[C-name-is-free]]: The name factkeep is free on crates.io, npm and PyPI (sourced)
- [[C-openspec-works-through-a-link]]: OpenSpec 2.4.2 works when its folder is a link (measured)

## Decisions

- [[D-accounts-stay-separate]]: Accounts stay separate (active)
- [[D-commits-add-versions]]: A commit adds versions and never overwrites (active)
- [[D-every-store-is-equal]]: Every store is equal (superseded)
- [[D-licence]]: The licence is MIT or Apache-2.0 (proposed)
- [[D-markdown-in-the-core]]: The core reads Markdown (active)
- [[D-names-of-our-own]]: One rule says which names belong to Factkeep (active)
- [[D-official-mcp-sdk]]: The MCP server uses the official Rust SDK, in a crate of its own (proposed)
- [[D-one-store-contract]]: Every store is equal and implements four calls (active)
- [[D-openspec-inside-the-vault]]: OpenSpec runs inside the vault (active)
- [[D-plugins-are-programs]]: Plugins are separate programs that advise, and never decide what is true (active)
- [[D-rust-core]]: The core is written in Rust (active)
- [[D-sources-in-surfaces-out]]: Any source comes in as tracked facts, and any surface is made from them (active)
- [[D-the-core-is-a-ledger]]: The core is a ledger, and everything else is an adapter around it (active)
- [[D-wiki-command-line-first]]: The wiki command line comes first (active)

## Lessons

- [[L-check-before-archive]]: A change was archived before its record was finished (absorbed)
- [[L-openspec-init-writes-to-home]]: OpenSpec's setup installs skills for the whole computer (absorbed)
- [[L-stop-only-your-own-programs]]: Stop a program only by the process id you started (absorbed)

## Questions

- [[Q-name]]: Is Factkeep the final name? (open)
- [[Q-own-project]]: Should this be its own project, or help an existing one? (open)
- [[Q-replace-or-wrap]]: Should the command line replace the first vault's current tool? (open)

## Specs

- [[specs/asking/spec|asking]]: 18 scenarios
- [[specs/changing-facts/spec|changing-facts]]: 19 scenarios
- [[specs/command-line/spec|command-line]]: 19 scenarios
- [[specs/mcp-server/spec|mcp-server]]: 38 scenarios
- [[specs/past-views/spec|past-views]]: 11 scenarios
- [[specs/review/spec|review]]: 9 scenarios
- [[specs/sqlite-store/spec|sqlite-store]]: 16 scenarios
- [[specs/staleness/spec|staleness]]: 5 scenarios
- [[specs/store/spec|store]]: 29 scenarios
- [[specs/vault-store/spec|vault-store]]: 43 scenarios

## Open changes

- [[changes/add-review-app/proposal|add-review-app]]
- [[changes/add-works/proposal|add-works]]
- [[changes/reserve-our-names/proposal|reserve-our-names]]

<!-- auto:end -->
