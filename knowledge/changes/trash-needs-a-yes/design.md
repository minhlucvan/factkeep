# Design

## The question is a version of the page

How a policy holds on today: the agent writes a new version that says `trashed`, that version waits for a yes, and the list of policies reads the approved one until then. Every other list reads the newest version, so there the page is gone.

This change keeps that way and turns one thing around. The new version does not say `trashed`. It has the words of the version before it and the mark `asks: "trash"`. So whoever reads the newest version, which is every list, the search, the links, the graph, the tables, the numbers and the index, finds the page as it was. None of them changes, and none gets slower. The version waits for a yes like each change of an approved page, in the same line of Today, with the same action.

For the way back it is the same: the version stays `trashed` and has `asks: "back"`.

| Someone writes | The page | The server stores |
| --- | --- | --- |
| `trashed`, an agent or a person who may not approve | has a yes that counts | the newest words, `asks: "trash"` |
| `trashed`, all others | any | what they wrote |
| not `trashed`, an agent | a person put it into the trash | the newest words, `trashed`, `asks: "back"` |
| any `asks` | any | the same without it |

One function does this, `ask_first` in `crates/team/src/leaving.rs`. A push calls it before it compares what is there already, so to ask twice writes nothing. Every other write calls it in `with_noes`. It runs after the rules that refuse an agent outright, so mandates and kinds are refused as before. The commit expects the version and the decision that it looked at.

## A yes and a no

The answer writes the next version of the page and a decision about that version, in one commit, as a yes to a draft does with the page at its place.

| Answer | Next version | Decision |
| --- | --- | --- |
| Yes to `trash` | the same words, `trashed` | a yes to it. Then no older version works, by the rule that is there |
| No to `trash`, the words before were approved, or all since the yes are the own words of who answers | the same words, no mark | a yes to it, with the words "Said no to the trash: it stays" |
| No to `trash`, something waited before | the same words, no mark, proposed | none. So the yes of before still counts, and the version waits as before |
| Yes to `back` | the same words, out of the trash | a yes to it, if the page ever had one. Else none. A mandate waits for a yes of its own |
| No to `back` | the same words in the trash, no mark | the same, or Today would ask again |

A no needs no reason, and then it only ends the question. A no with words sends the task back that asked, like each other no.

**Why a no is stored as a yes to the page:** Today goes by the newest decision. If that were a refusal, it would never ask about a later change of the page. And it is what the person said: it is good that this page stands here.

A decision about a version with a mark is written in this way only. If a program writes one as a plain fact, it is refused, because the page would not follow.

## A mandate for the trash

To wait for a yes is how a space begins. A person who may approve can say otherwise for a place, with a mandate that has `over_people`. There is no new setting: `over_people` already means what people approved, and its sentence now names the trash too.

`by_mandates` sees the write that asks, and judges what the author wants: the same page in the trash. If the mandates accept that, this page is written in place of the question, with the ruling, in the same commit. So there is no moment in between, and all that reads rulings works as it is: the limits, the list below "Went without you", the samples, the corrections and the way back. If they do not accept it, the question is written and no ruling, as if there were no mandate. The reason, such as a day that is full, is then not said.

Pages below `policies` and the other places that give power are never covered. A page that a person kept with a no goes to a person again as long as its words are the same.

## What it costs

- The page gets a new version when somebody asks and another one with the answer. What rests on the page shows that it has a newer version, as with each change that an agent suggests. Its words are the same.
- One more read of the history of a page and its decisions, only for a write that puts a page into the trash or takes one out, by an agent or by somebody who may not approve.
- A plain write of an agent reads the newest version of its pages once. A push has read them already.

## Rejected

- **A question beside the page,** as a fact of its own. No page would get a version. But it is a second way to wait for a yes, with its own line in Today, its own answer and its own place in each store, and a push would have to say that it wrote a page when it did not.
- **Reading the approved version in each list.** The index would need the history of a page for each line, and every reader would need the rule.
- **A new state beside `trashed`.** Two fields could say both. `asks` is only a wish and never moves anything.

## Risks

- A program that builds a page from the stored one can carry the mark along. The server takes it away from all that comes in, and the four places in the server that write a page on their own clear it.
- An agent that throws away a page sends words too. They are not kept, because a yes is to what stands there.
