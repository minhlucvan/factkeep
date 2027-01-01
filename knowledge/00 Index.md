# Factkeep vault

Start with [Architecture](Architecture.md) for the parts, [Roadmap](Roadmap.md) for the order, [Glossary](Glossary.md) for the words and [METHOD](METHOD.md) for how notes work.

The foundation for others to build on: [Foundation](Foundation.md).

What we are building and how we know it works: [Vision](Vision.md), [Journeys](Journeys.md), [Quality](Quality.md) and [Team](Team.md).

<!-- auto:start -->

## Claims

- [[C-knoverge-is-closest]]: Knoverge is the closest project we know (sourced)
- [[C-knowstrata-is-free]]: The name knowstrata was free on 25 December 2026 (sourced)
- [[C-name-is-free]]: The name factkeep is free on crates.io, npm and PyPI (sourced)
- [[C-openspec-works-through-a-link]]: OpenSpec 2.4.2 works when its folder is a link (measured)

## Decisions

- [[D-a-model-call-carries-a-profile-token]]: A model call goes through Factkeep's router with a profile token, and no agent holds a provider key (superseded)
- [[D-a-page-keeps-its-identity]]: The key is an address, and the id is the page (active)
- [[D-a-pdf-stands-in-a-closed-frame]]: A PDF is read by PDF.js, in a frame that has no login and no network (active)
- [[D-a-profile-grants-env-or-tools]]: A profile grants a service as an environment variable or only to tools, and never a host of a model provider (superseded)
- [[D-a-runner-does-the-work]]: A runner starts the tools of a bundle, and the server never runs code (active)
- [[D-a-space-is-a-workspace]]: A space in the app is a workspace on the server (superseded)
- [[D-a-space-is-code-underneath]]: A space is a set of files that agents can program, and people see an app (proposed)
- [[D-a-space-is-created-first-with-an-onboarding-task]]: A space is made first, and its onboarding task is handed to the assistant (proposed)
- [[D-a-tour-guides-the-first-day]]: A five-step tour at /tour guides the first day before any seeded demo space (proposed)
- [[D-a-wall-inside-a-workspace]]: A space is a page with members, and who is no member gets nothing of it (active)
- [[D-access-belongs-to-the-agent]]: Access belongs to the agent; there are no named profiles (proposed)
- [[D-accounts-stay-separate]]: Accounts stay separate (active)
- [[D-agent-teams-on-one-server]]: Agent teams share one server, and an agent needs only a key (active)
- [[D-agents-learn-in-two-minds]]: Each agent learns its craft in its own vault, and the shared mind holds what only a team can know (active)
- [[D-agents-share-the-ledger]]: Agents work together through facts, not through a chat (active)
- [[D-approve-ahead-of-time]]: A person may accept a kind of change ahead of time, and it is never called an approval (active)
- [[D-beside-the-teams-tools]]: Factkeep stands beside the tools of a team and replaces none (active)
- [[D-bring-in-a-copy-first]]: Bring notes in as a reviewed copy before the app keeps a folder in step (proposed)
- [[D-commits-add-versions]]: A commit adds versions and never overwrites (active)
- [[D-desktop-is-free-and-no-key-stands-first]]: The desktop is free and account-free; cloud accounts replace keys (proposed)
- [[D-every-store-is-equal]]: Every store is equal (superseded)
- [[D-everything-is-a-fact]]: A few concepts, and everything stored is a fact (active)
- [[D-files-are-a-surface]]: Plain files are something we make, not something we compete with (active)
- [[D-first-release-is-factkeep]]: The first release is called Factkeep (active)
- [[D-keys-live-in-a-sealed-vault]]: Keys and values live once in a sealed vault of the server, and a saved secret is never shown again (active)
- [[D-licence]]: The licence is MIT or Apache-2.0 (active)
- [[D-links-are-the-pipeline]]: The links between facts are the pipeline (active)
- [[D-markdown-in-the-core]]: The core reads Markdown (active)
- [[D-names-in-every-alphabet-we-can]]: The server makes a plain name from a typed one with unicode-normalization (proposed)
- [[D-names-of-our-own]]: One rule says which names belong to Factkeep (active)
- [[D-office-files-stay-whole]]: The real Office file is the truth, and our own small reader changes it (active)
- [[D-official-mcp-sdk]]: The MCP server uses the official Rust SDK, in a crate of its own (proposed)
- [[D-one-page-one-click]]: One page for every agent, and one click to set it up (proposed)
- [[D-one-store-contract]]: Every store is equal and implements five calls (active)
- [[D-openspec-inside-the-vault]]: OpenSpec runs inside the vault (active)
- [[D-paste-first-manager-if-wanted]]: One pasted text is enough to start, and a manager is a choice (active)
- [[D-playbooks-are-processes]]: A playbook says how work is done, and the outcome belongs to the scope (active)
- [[D-plugin-standard]]: One plugin standard, with four shapes of answer (active)
- [[D-plugins-are-programs]]: Plugins are separate programs that advise, and never decide what is true (active)
- [[D-policies-are-a-place-with-power]]: Approved pages below policies are rules, as those of the handbook are (active)
- [[D-rust-core]]: The core is written in Rust (active)
- [[D-schemas-are-json-schema]]: A schema is a fact that holds JSON Schema (active)
- [[D-schemas-help-pages]]: A schema helps with pages and is a wall only for facts (proposed)
- [[D-scripts-in-a-box]]: Small scripts run in a box that reaches nothing, and only after cheaper steps (proposed)
- [[D-search-is-a-copy-of-the-ledger]]: Every way to find something is a copy of the ledger, and only the ledger says what can be trusted (proposed)
- [[D-shapes-from-the-types]]: The Rust types describe themselves, with schemars (active)
- [[D-small-core-many-outside]]: A small core, and most contributions outside it (active)
- [[D-sources-come-in-rounds]]: Information from outside comes in rounds, and its raw content stays out of the store (proposed)
- [[D-sources-in-surfaces-out]]: Any source comes in as tracked facts, and any surface is made from them (active)
- [[D-speak-open-knowledge-format]]: Read and write the Open Knowledge Format (active)
- [[D-the-app-stands-on-a-client]]: The app stands on a client, and is built with React (proposed)
- [[D-the-core-is-a-ledger]]: The core is a ledger, and everything else is an adapter around it (active)
- [[D-the-design-is-the-style]]: The style of the design is the style of the app (proposed)
- [[D-the-desktop-updates-itself]]: The desktop shell updates its own bundle from a signed release manifest, and only the owner holds the signing key (active)
- [[D-the-index-is-only-a-copy]]: The index is a copy that can be lost at any time (proposed)
- [[D-the-name-is-knowstrata]]: The name is Knowstrata (superseded)
- [[D-the-wall-is-ours]]: An agent that runs by itself stands behind a wall of ours, and people write to it on its page (active)
- [[D-wiki-command-line-first]]: The wiki command line comes first (active)

## Lessons

- [[L-check-before-archive]]: A change was archived before its record was finished (absorbed)
- [[L-openspec-init-writes-to-home]]: OpenSpec's setup installs skills for the whole computer (absorbed)
- [[L-stop-only-your-own-programs]]: Stop a program only by the process id you started (absorbed)

## Questions

- [[Q-agents-around-the-clock]]: Should work on tasks come before schemas and plugins? (answered)
- [[Q-connectors-are-folders]]: Can a connector be only a program that fills a folder? (open)
- [[Q-first-plugin-kind]]: Should the first plugin kind be a processor, not a selector? (open)
- [[Q-licence-before-contributors]]: Are the licence and the terms for contributors settled? (answered)
- [[Q-name]]: Is Factkeep the final name? (answered)
- [[Q-own-project]]: Should this be its own project, or help an existing one? (open)
- [[Q-replace-or-wrap]]: Should the command line replace the first vault's current tool? (open)
- [[Q-smaller-roadmap]]: Should databases, accounts, S3 and SDKs wait for a user who needs them? (answered)

## Specs

- [[specs/agent-pages/spec|agent-pages]]: 11 scenarios
- [[specs/agent-profiles/spec|agent-profiles]]: 17 scenarios
- [[specs/agent-tasks/spec|agent-tasks]]: 85 scenarios
- [[specs/agent-workspace/spec|agent-workspace]]: 17 scenarios
- [[specs/artifact-reviews/spec|artifact-reviews]]: 6 scenarios
- [[specs/artifacts/spec|artifacts]]: 35 scenarios
- [[specs/asking/spec|asking]]: 24 scenarios
- [[specs/changing-facts/spec|changing-facts]]: 27 scenarios
- [[specs/command-line/spec|command-line]]: 24 scenarios
- [[specs/desktop-update/spec|desktop-update]]: 24 scenarios
- [[specs/edge-stores/spec|edge-stores]]: 16 scenarios
- [[specs/file-surface/spec|file-surface]]: 22 scenarios
- [[specs/mcp-over-http/spec|mcp-over-http]]: 14 scenarios
- [[specs/mcp-server/spec|mcp-server]]: 51 scenarios
- [[specs/model-router/spec|model-router]]: 17 scenarios
- [[specs/past-views/spec|past-views]]: 11 scenarios
- [[specs/remote-store/spec|remote-store]]: 7 scenarios
- [[specs/review/spec|review]]: 12 scenarios
- [[specs/review-app/spec|review-app]]: 60 scenarios
- [[specs/server/spec|server]]: 51 scenarios
- [[specs/sqlite-store/spec|sqlite-store]]: 16 scenarios
- [[specs/staleness/spec|staleness]]: 5 scenarios
- [[specs/store/spec|store]]: 41 scenarios
- [[specs/team-app/spec|team-app]]: 47 scenarios
- [[specs/team-commands/spec|team-commands]]: 33 scenarios
- [[specs/vault/spec|vault]]: 14 scenarios
- [[specs/vault-store/spec|vault-store]]: 47 scenarios

## Open changes

- [[changes/accept-by-mandate/proposal|accept-by-mandate]]
- [[changes/add-a-three-minute-tour/proposal|add-a-three-minute-tour]]
- [[changes/add-from-a-marketplace/proposal|add-from-a-marketplace]]
- [[changes/add-second-secret/proposal|add-second-secret]]
- [[changes/add-sources/proposal|add-sources]]
- [[changes/add-team-kits/proposal|add-team-kits]]
- [[changes/bring-a-team-into-a-space/proposal|bring-a-team-into-a-space]]
- [[changes/bring-an-agent-back/proposal|bring-an-agent-back]]
- [[changes/bring-notes-in-without-an-agent/proposal|bring-notes-in-without-an-agent]]
- [[changes/build-apps-in-a-space/proposal|build-apps-in-a-space]]
- [[changes/build-the-app-on-a-client/proposal|build-the-app-on-a-client]]
- [[changes/create-a-space-in-one-form/proposal|create-a-space-in-one-form]]
- [[changes/create-a-space-with-an-assistant/proposal|create-a-space-with-an-assistant]]
- [[changes/decide-in-today/proposal|decide-in-today]]
- [[changes/describe-one-interface/proposal|describe-one-interface]]
- [[changes/describe-properties/proposal|describe-properties]]
- [[changes/find-and-explore/proposal|find-and-explore]]
- [[changes/follow-a-page/proposal|follow-a-page]]
- [[changes/give-agents-a-manual/proposal|give-agents-a-manual]]
- [[changes/give-an-agent-its-page/proposal|give-an-agent-its-page]]
- [[changes/give-tasks-to-people/proposal|give-tasks-to-people]]
- [[changes/hand-in-documents-without-a-task/proposal|hand-in-documents-without-a-task]]
- [[changes/hand-over-a-page/proposal|hand-over-a-page]]
- [[changes/keep-a-space-as-code/proposal|keep-a-space-as-code]]
- [[changes/keep-identity/proposal|keep-identity]]
- [[changes/keep-mandates-in-folders/proposal|keep-mandates-in-folders]]
- [[changes/keep-one-tree/proposal|keep-one-tree]]
- [[changes/learn-tips/proposal|learn-tips]]
- [[changes/let-a-kind-act/proposal|let-a-kind-act]]
- [[changes/let-admin-prepare-and-move/proposal|let-admin-prepare-and-move]]
- [[changes/look-at-files-in-the-app/proposal|look-at-files-in-the-app]]
- [[changes/make-agents-ordinary-pages/proposal|make-agents-ordinary-pages]]
- [[changes/make-kinds-of-pages/proposal|make-kinds-of-pages]]
- [[changes/make-pages-people-can-use/proposal|make-pages-people-can-use]]
- [[changes/make-the-frame-people-can-use/proposal|make-the-frame-people-can-use]]
- [[changes/make-views/proposal|make-views]]
- [[changes/measure-every-step/proposal|measure-every-step]]
- [[changes/move-and-trash-a-place/proposal|move-and-trash-a-place]]
- [[changes/offer-built-in-agents/proposal|offer-built-in-agents]]
- [[changes/one-agent-page-one-click-setup/proposal|one-agent-page-one-click-setup]]
- [[changes/open-in-a-window/proposal|open-in-a-window]]
- [[changes/open-without-setup/proposal|open-without-setup]]
- [[changes/plan-before-the-work/proposal|plan-before-the-work]]
- [[changes/put-parts-in-a-page/proposal|put-parts-in-a-page]]
- [[changes/read-and-change-office-files/proposal|read-and-change-office-files]]
- [[changes/rename-space-and-you/proposal|rename-space-and-you]]
- [[changes/run-another-harness/proposal|run-another-harness]]
- [[changes/run-dsh-agents/proposal|run-dsh-agents]]
- [[changes/run-html-you-trust/proposal|run-html-you-trust]]
- [[changes/run-playbooks/proposal|run-playbooks]]
- [[changes/run-plugin-bundles/proposal|run-plugin-bundles]]
- [[changes/run-scripts-in-a-box/proposal|run-scripts-in-a-box]]
- [[changes/save-the-index/proposal|save-the-index]]
- [[changes/share-plugins/proposal|share-plugins]]
- [[changes/show-policies-and-mandates/proposal|show-policies-and-mandates]]
- [[changes/show-the-graph/proposal|show-the-graph]]
- [[changes/sign-in-links-for-people/proposal|sign-in-links-for-people]]
- [[changes/simplify-agent-access/proposal|simplify-agent-access]]
- [[changes/start-a-space-with-a-company/proposal|start-a-space-with-a-company]]
- [[changes/start-with-one-line/proposal|start-with-one-line]]
- [[changes/take-own-covers/proposal|take-own-covers]]
- [[changes/talk-in-one-thread/proposal|talk-in-one-thread]]
- [[changes/talk-to-agents-anywhere/proposal|talk-to-agents-anywhere]]
- [[changes/teach-real-features-in-the-tour/proposal|teach-real-features-in-the-tour]]
- [[changes/tell-who-wrote-a-value/proposal|tell-who-wrote-a-value]]
- [[changes/trash-needs-a-yes/proposal|trash-needs-a-yes]]
- [[changes/try-something-better/proposal|try-something-better]]
- [[changes/use-by-keyboard/proposal|use-by-keyboard]]
- [[changes/write-documents-like-artifacts/proposal|write-documents-like-artifacts]]
- [[changes/write-from-a-brief/proposal|write-from-a-brief]]
- [[changes/write-only-approved-text/proposal|write-only-approved-text]]

<!-- auto:end -->
