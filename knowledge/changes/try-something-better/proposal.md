# Trying something better beside the old words

## Why

An agent often sees that a skill, a page or its own handbook could be better. Today it can only write a new version, which nobody has seen in use, or a tip. A person then decides about words, and not about what they do.

The owner decided how it works in the design: an agent tries its idea first, and asks once, when it has results to show. On 28 December 2026 the owner said that the design is final and that its gaps are built for 0.1.

## What Changes

- **An agent suggests other words for a page and works with them.** The page stays as it is, and everybody else works with the old words.
- **It names its results.** A person reads each one and says good, or sends it back with a sentence. This is the yes or no that every page has already, so nobody is asked twice.
- **It asks once,** after three results. A person sees now and tried, the reason and each result, and says yes, try longer, or no with a reason.
- **A yes changes the page** in a new version. It can be taken back, which brings the old words back as one more version.
- **A no is kept.** The agent gets the reason with its next task, and the same words are not asked again.

## Capabilities

### New Capabilities

- `suggestions`: other words for a page, tried by one agent, with results that a person judges before deciding

### Modified Capabilities

- `mcp-over-http`: an agent suggests and names a result with the tools that are there
- `team-commands`: the same on the command line, and the decision for a person

## Impact

`crates/contract` owns the shape, `crates/core` the pure rule, `crates/team` who may do what, and `crates/server` and `crates/cli` the ways in. The app draws it in `build-the-app-on-a-client`. No store gets a new call, and no library is added.

It builds the suggestion that 5.3 and 5.4 of `describe-one-interface` plan, in one shape for both. `design.md` says what stays there.

## Not in this change

- An ordinary save of an approved page that becomes a suggestion. That stays in `describe-one-interface`.
- The page "What people corrected" in the folder of an agent, and lines that someone writes into the journal by hand. Others build them, and can take the reasons from here.
- Counting how a change does after the yes.
- Knowing that the same idea comes back in other words.
