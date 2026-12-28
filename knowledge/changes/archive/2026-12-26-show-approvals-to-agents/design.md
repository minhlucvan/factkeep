# Design

## Context

`factkeep-app` already works out the decision about the version that a view shows, and gives it as `Seen.decision`. The command line prints it. `crates/mcp` drops it when it builds an answer. So most of this change passes on what is known.

`read` and the inputs of a task do not go through the app. They read records from the store, and `crates/team` knows how a version stands.

## Decisions

- **The approval is a field of its own, `decision`,** with `act`, `by`, `why` and `proved`. It has the first three names of the command line's JSON. Rejected: a status `approved`. A status is what the author claims, and an agent can write any. Reversed if agents keep reading `proposed` and overlook what stands beside it.
- **`proved` is always there, true or false.** Rejected: leaving it out when it is true, because an agent would have to know what a missing field means. It is true on a server and for a store that a server keeps, since there only a key that may approve can write a decision. Whoever starts the tools says so: `crates/mcp` does not guess from the address.
- **Facts show only approvals there. A refusal stays under `attention`,** where agents already find it. `read` and the inputs have no `attention`, so they show both.
- **A row of `find` has no words of the person,** only `act`, `by` and `proved`. Rows stay short.
- **The words are cut like an old version, at 1,000 characters,** and `cut` gives their length.
- **`write` refuses the place of a decision, not the word in the value.** That is every key that `Review::decision_key` can give. Whatever else is written there would also hide a decision that a person made. It is checked in `crates/mcp`, before anything is stored. Rejected: refusing it in every store, because the review app and `factkeep approve` write there. Reversed if decisions move out of the facts.
- **It is refused also for the key of a person.** A program that holds such a key is still a program. The person has the app and `factkeep approve`.
- **For `read` and the inputs, the rule in `crates/team` decides,** the same one that claims use. It counts only what a person decided. No second rule is written.
- **Nothing is added to the descriptions of the tools.** They are 98 characters below their limit, and the limit is not raised. One sentence in the instructions of the server says what an approval changes. Without it, three of three fresh agents saw the approval and still doubted the price, because its status was `proposed`.
- **The words of an approval are loaded only for facts that are asked for by key.** A list may hold thousands of approved facts, and each would be one more look into the store. So `factkeep get` now shows these words too.
- **The server and `crates/mcp` refuse with the same words.** The server already refused every key below `sys/`, but did not say that a person decides.

## Risks

- [An agent takes an approval for proof that the fact is still true] → the reasons under `attention` stay beside it, and a scenario holds that for a stale fact.
- [An agent with a shell writes a decision without MCP on a store without a server] → `proved` is false there. Only a server closes this.
- [Someone relies on writing decisions with the MCP tool] → no guide describes it, and the refusal says what to use.
- [A claim reads the decision of each input] → they are read together, in one call to the store. Only an input that is decided costs another look, for the words.
- [A decision about an input cannot be read] → the claim goes on, and the input looks undecided. That is the safe side.
