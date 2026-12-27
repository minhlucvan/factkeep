# Where scripts live, and how agents look after them

This belongs to [design.md](design.md). [api.md](api.md) says what a script can use. The owner asked for this on 28 December 2026: agents write all scripts, with their tests, and look after them. The owner accepted the proposal the same day, also that some scripts update without a person. Nothing is built.

## One folder in the space

A stored script lies in a plugin bundle, at `<scope>/plugins/<name>`. That is a folder with versions, rights and approval, and it is built. So there is no second kind of folder.

```text
shop/plugins/prices/
  plugin.toml               what each script is for, and its limits
  price-moved.js            the code
  price-moved.md            the rules in plain words
  price-moved.cases.json    input and expected answer
  price-moved.second.json   cases of a second agent, for a script that decides
  fixtures/may-prices.json  larger sample data
```

The whole folder has one version, so code and tests always fit each other.

| Looked at | Verdict |
| --- | --- |
| **A bundle in the space** | **Taken.** The same rights, history and approval as all else, where agents work already |
| Git as the home | No. It would be a second place for rights and approval, and each space would need a repository |
| Single files | No. Code and tests would have versions of their own and drift apart |
| One library for all spaces | No. A space is a workspace with a wall: [D-a-space-is-a-workspace](../../decisions/D-a-space-is-a-workspace.md) |

A script for one question need not be stored at all.

## The way of a change

```mermaid
flowchart TD
  write["Agent: rules, cases, code"] --> cases{"Factkeep runs all cases"}
  cases -- "one fails" --> back["Back to the agent. The old version goes on"]
  cases -- pass --> kind{"What does it do?"}
  kind -- "answers a question" --> live["Live"]
  kind -- "cleans or extracts" --> limits{"Allowed to update, and inside the limits?"}
  limits -- yes --> live
  limits -- no --> person["A person decides"]
  kind -- decides --> second["Cases of a second agent"]
  second --> person
  person -- yes --> live
  live -- "a person corrects a fact" --> newcase["New case, and a task to mend"]
  newcase --> write
```

| A script that | Its new version is live |
| --- | --- |
| Answers a question when someone names it | When its cases pass |
| Cleans or extracts for a source | The first after a yes. Later ones by themselves, if the person allowed it and it stays inside the limits |
| Decides: a check of a mandate, the start of a trigger or playbook | After a yes, always |
| Is a tool of a bundle | With the bundle, after a yes |

## What an update by itself may not do

The person allows it in `plugin.toml`, and so with the yes to the bundle:

```toml
[scripts.read-prices]
box = "read-prices.js"
updates = { alone = true, may_differ = 2 }
```

`may_differ` is how many of 100 recent answers may be different.

It waits for a person as soon as one of these is true:

- A case was changed or removed, or the rules in plain words changed.
- `needs` or `plugin.toml` changed, so it could see more or do more.
- More answers differ than allowed, **counted from the last version that a person approved.** So many small steps cannot add up unseen.
- An answer differs that a person approved or corrected.
- There are fewer than 20 recent inputs to compare with.
- Fewer than 8 of 10 planted mistakes were caught by the cases.
- The bundle has a tool with `run` or `agent`. Such a tool reaches the outside, and `runner.toml` names its exact files.

**This is no mandate.** A mandate still never covers a bundle. The permission belongs to one script, covers only its code and added cases, and is given by a person. What comes in by it is called accepted, never approved. The facts that the script makes still go the usual way: a mandate for them, or a person.

## Cases

They have the form that [api.md](api.md) shows. In place of a value a case can name a fact:

```json
{ "says": "the jump of May needs a person",
  "input": { "before": { "fact": "shop/prices/green", "version": 2 },
             "after": { "fact": "shop/prices/green", "version": 3 } },
  "gives": { "answer": "no" } }
```

**Stored versions are never deleted, so private data does not belong in a case.** Naming the fact keeps its rights. Other cases use invented data. Items of a source are cleared after a while, so a case for them holds invented text, or only the words that the fact already quotes.

**Three guards against tests that agree with a mistake:**

1. **Planted mistakes.** Factkeep changes a comparison, a number or a branch, and looks whether a case fails. Some changes make no difference to the answer, so not all can be caught.
2. **A second agent,** for scripts that decide. It gets the rules and the shape of the input, and not the code.
3. **Corrections by people** become cases.

## Git and other spaces

- **Git is a copy.** `factkeep pull` writes the folder, and anyone can commit it. `factkeep push` hands it in as a new version, under the same rules. There is no link to Git in this change.
- **Another space gets a copy** that names its origin and version. Cases that name facts stay behind. A newer version of the origin does not reach the copy by itself.

## Risks

- [Two agents of the same model make the same mistake] → names are all that we can compare. The person sees the rules and cases first, and corrections become cases.
- [Recent inputs of a source lie at the runner, not on the server] → the comparison runs there, with the box of the runner. The server then trusts the numbers of that runner, as it trusts its answers today. The page says who counted.
- [Planted mistakes and comparisons cost work] → at most 50 planted mistakes and 200 inputs, only when a version is handed in, and from the share of the space for the day. If the share is used up, the version waits.
- [Agents hand in version after version] → after three that fail for one task a person is asked.

The numbers 2, 3, 8 of 10, 20, 50 and 200 are guesses. Change them when real scripts show better ones.
