# Agents that come with the program, run by dsh

## Why

A new space has one agent, admin, and it works only if a person opens a window of an agent program and pastes a text. Every other agent begins with an empty handbook. The owner asked on 28 December 2026 that the DeepSeek agent becomes the default agent of the system, and that Factkeep offers templates with some agents built in, such as admin.

## What Changes

- **Templates for agents come with the program.** Each is a handbook and what the agent may do. The first four are admin, researcher, writer and builder.
- **A person takes one with one press,** gives it a name, reads the handbook and says yes. Nothing starts before that yes, as today.
- **dsh is the default.** An agent from a template runs by itself on a runner, in the container of `run-dsh-agents`. No window and no pasted text is needed.
- **The window stays a choice.** For each agent a person can choose "in a window of my own" instead, such as with Claude Code. Agents that exist keep the way they run.
- **The first setup asks for three things in one place:** the key of the model, the limit for a day, and a yes to what leaves the computer. Without them nothing runs, and the window is offered.
- **admin works without seeing the folder of the person.** The runner looks at the folder and keeps it in step, which needs no model. admin gets the names and counts, and reads the pages that a person let in.

## Capabilities

### New Capabilities

- `built-in-agents`: which agents come with the program, how a person takes one, how it runs unless someone chooses otherwise, and what is asked before the first one runs

### Modified Capabilities

None in the specs. The words for admin in `docs/start.md` and its order change.

## Impact

- **Owner of the change:** `crates/cli` for the templates and the start, `crates/contract` for one field in `agent.toml`, `crates/server` and `crates/review` for the choice in the app. No new crate, library or import rule
- **It needs** `run-dsh-agents`, parts 2 to 4, and part 3 of `start-with-one-line`
- **What leaves the computer changes.** With the default, the pages that an agent reads go to DeepSeek, the company, and are worked on there. Today they go to whoever makes the agent program that the person chose

## Not in this change

- **A shop for templates,** or templates from others. A bundle can bring them later, if a second source needs it.
- **Choosing a model for each template.** The computer names the model.
- **Changing agents that exist** to dsh by themselves.
