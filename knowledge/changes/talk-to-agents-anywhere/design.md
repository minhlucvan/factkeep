# Design

## What is there

Read in the code on 29 December 2026.

| Way | Address | Where it is stored | Who reads it | Works with |
| --- | --- | --- | --- | --- |
| A question about a page or marked words | `thread_begin`, `thread_reply` with the agent in `mentions` | a comment, and a task with `under` that names the thread | whoever may read the page | each agent |
| Words to an agent | `message_write` | `sys/messages/AGENT` | everybody in the space who may see the agent | only agents that a harness runs |
| A job | `task_assign` | `sys/tasks` | by the rules of tasks | each agent |
| A yes, or a no with its reason | the decision about the result | a review at the result | whoever may read the result | each agent |

So all of it has a home, an author, a time and a rule for who may read it. **What is missing is one place to read it in.**

| Missing | Where |
| --- | --- |
| A read that puts these four together for one agent and one person | new `GET /v1/conversation` |
| Words without a page to an agent without a harness | they go to a thread on the page of the agent, see below |
| A team | a kind of page, as the last step |
| That a comment without a name goes on with the agent that spoke | in the app |
| To say beforehand that an agent may not read a page | a read for the box. The check at the write is part 0 |
| Up to where a person has read | as `page_seen` for Today, for each agent |
| To find what was said. `find` knows only pages | the search, with tasks |
| A thread on several parts | part 6 of `use-by-keyboard` |

## A gap in the rights comes first

**If a page was closed to an agent, a question still carried words of it to the agent.** It was found and mended on 29 December 2026, see `verification.md`. Before:

1. `thread_begin`, `thread_reply` and the older `question_ask` took the name of an agent that may not read the page. `names` in `talking.rs` checked this for people only, and `question_ask` did not even look at who asks.
2. The inbox of the agent listed the question, and `task_claim` gave the words of the person, the key of the page and the marked words of it, and after a reply what was said before in the thread too. Neither asked whether the agent may read the page, while the list of tasks and the board did (`sees` in `by_hand.rs`).
3. `sees` lets whoever works on a task know of it, and it counted a claim that was over as work.

**Now one rule decides:** `sees`, for the lists, the inbox and the claim, for each task and not only for questions. A claim that runs goes on, and its holder still gets what they have. What becomes of a running claim when its page is closed belongs to `keep-one-tree`.

**Nobody was hurt by it, in 0.2 or in 0.3 so far.** The code was the same in both, but no page can be closed to anybody there: the server never sets a wall (`with_walls` is only called by tests), so everyone in a space reads all of it. That is what an agent gets to see today: every page of its space, with or without a question. 0.1 had no threads.

**It would have been a real leak on the day the first page can be closed,** which is `keep-one-tree`. So this has to be in before the server sets a wall. Both places are needed: the check at the question tells the person, and the check at the inbox and the claim holds if the page is closed after the question was asked. Then the question waits, and the person is told why (0.4, not built).

**Many other doors do not ask yet,** first of all the plain reads of the store and `renew`. `verification.md` has the list. They belong to `keep-one-tree`, 5.3 to 5.8, and no wall may be set before.

## What the messages to an agent can carry

From the session that builds DeepAgent, on 29 December 2026:

- The answer is no message of its own. It is the text in the state `done` of the message that it answers, so each message has at most one answer. One that was lost says why, and is not given again by itself.
- Only words, up to 20,000 characters, with no field for a page or a quote. So what is about a page goes into a thread.
- An agent cannot begin. By itself it writes only a Stop, with its reason.
- Stop, go on, off and on stand in the same list. The conversation shows each as one quiet line.
- At most 20 messages wait for one agent. One that is turned off refuses words, and one that is only stopped goes on when somebody writes. The box says both before one sends.
- `GET /v1/messages` gives the newest 100 and `more`, and no way to the older ones. They are stored. **To lose nothing, it needs a way back,** which is task 1.5.
- Everyone who may read the space reads all messages of an agent, whoever wrote them. The box says so.

## The box

`H` or "Ask or give a job" opens it from anywhere. It is the box that `use-by-keyboard` plans, and there is only one.

1. **Write first.** What was typed stays when the box closes.
2. **Then whom:** agents and teams below the words, with the arrows or `@` and a name. First who worked on this last, then who was asked last, then the others by name.
3. **As a question or as a job.** Two lines, "Ask" and "Give as a job". If the words end with a question mark, "Ask" stands first, and else the job. It is only the order. Both are always there, because many questions have no mark, as in Vietnamese.
4. `Enter` sends the line that is chosen. The person stays where they are.

**A question makes no task that people see, and a job always makes one.** The owner decided that messages are talk and tasks are formal. An answer can become a job later with "Make it work for someone", which is there.

**On a task** `H` offers a third line first: "Give this task to …", over `task_change`. While an agent holds the task it is not offered, and the box says who works on it.

## What "this" means

The first of these that is there:

| In front | A question goes | A job gets |
| --- | --- | --- |
| Selected parts or words | into a thread on them | the page in the version seen, and the words as a quote |
| An open page | into a thread on the page | the page in the version seen |
| Several marked pages | it is not offered, and the box says why | all of them as `inputs` |
| The marked line in Today | into a thread on the page that it is about | that page, or the result in the version that waits |
| Nothing of these | to the agent alone | nothing |

The box says it in one line: "About **Black Krim**, 2 paragraphs". One can take it out. A question about several pages has no home: a thread belongs to one page, and to set the names of closed pages under another would show them to others.

**Without a page** a question to an agent with a harness is a message, as today. For another agent it is a thread on its own page, where each agent has one. So both stand at the agent.

**No right comes from any of this.** The agent reads and writes what it could before. If it may not read the page, its line says "may not read this page" and cannot be chosen. The write checks it again, because rights can change in between. This tells only someone who may read the page themself, and a refusal says the same today for a person.

## One conversation

`GET /v1/conversation?with=agents/stock` gives the newest first, in parts:

| Entry | From | Leads to |
| --- | --- | --- |
| what I asked, and each answer | comments in threads where I and this agent both spoke, or where I named it | the place in the page |
| what I wrote without a page | `sys/messages` | the entry in its inbox |
| the job that I gave | the task | the task |
| that it waits, is worked on, is done | the same task, as one entry that changes | the task |
| the yes, or the no with its reason | the review | the result |

**It is the same thing and no copy.** Each entry has the key of what it is. Replying to an entry from a page is `thread_reply` in that thread, so it stands under the page too. Resolving it there does not take it out of the conversation, and an entry says that it was resolved.

- **Whose?** Mine. With "Everyone" one sees what others said to this agent as well, by the same rule. Threads can be read by all who may read the page, so this shows nobody anything new, and the box says so in the words "Whoever may read this page can read it".
- **Where?** At the agent, as its first tab "Conversation". Inbox and Outbox of DeepAgent stay, since the owner asked for them.
- **In a past view** there is no conversation. It is about now.

**A comment without a name goes on with the agent that spoke last.** The app puts its name into the reply, where one sees it as "to stock" and can take it out. So what is stored says whom it asked, and nothing on the server guesses. If a person spoke last, no agent is asked. Through the API and for agents nothing changes.

## What one may not read

**Nothing stands in its place: no gap, no "hidden", no count.** The search, the number and "Everyone" follow the same rule, and an entry with a page is checked against the rights of now, for the question, the answer and the pages that the answer rests on.

This holds for one's own words too. If a page is closed to Mai, the questions that Mai once asked there leave their conversation, since they often quote the page. They come back when the page does. Below each conversation, for everybody and always, stands the same sentence: "You see what you may read now." It gives nothing away, because it does not depend on what is missing.

| Weighed | Why not |
| --- | --- |
| "3 messages are hidden" | It says that a closed page was talked about, how often, and through the times also when |
| To show one's own words and hide the answers | Words about marked parts carry the quote |

An entry for a job without a page is seen by whoever may see the task today.

## A team

There is no team of agents today. A space is people and agents together, and a task is for one of them or for whoever fits.

**It is the last step, and nothing before it needs it.** To call one agent works without teams, and until then the box shows no word of them.

**A team is a page of the kind "Team",** with two properties: its agents, and who of them leads. Kinds, properties and the yes are there. The team that counts is the version that a person approved, so no agent makes itself the lead.

| | A question to a team | A job for a team |
| --- | --- | --- |
| Goes | to each agent of it, in one thread | to its lead, as one task |
| Then | each answers there with its own name | the lead does it, or makes tasks for the others, as an agent may today |
| The box says | "3 agents answer", because each one costs | "stock leads and shares it out" |

A comment names at most ten, so a team that is asked has at most ten agents. An agent who may not read the page is named in the box and left out.

| Weighed | Why not |
| --- | --- |
| A job for all, one task each | Three agents do the same thing, and three results wait for a yes |
| A task that is for a team | A new field in tasks and new rules for who may claim it. The lead needs neither |
| A new value for teams | The second use is missing. A page has history, rights and a yes already |

The conversation of a team is what was said to its page. The answers stand in the conversation of each agent as well, since they are the same comments.

## What is new

- **The number at Agents** counts answers and results since one last read them, for each agent and then together. Opening a conversation reads it up to its newest entry. An answer that was only seen under its page still counts, because one mark for each agent cannot say more.
- One value for each person says up to where, for each agent, as `page_seen` does today for "New since you last looked". It is on the server, so the phone and the computer agree.
- **It never moves anybody** and makes no sound. While someone writes, it waits.
- **To find:** what was said is a group of its own in the box, below pages, tasks and agents. A hit opens the place in the page.

## Limits

- **What an agent remembers depends on how it runs,** and the app says it where one writes, as a quiet line each time:

  | Agent | Remembers | The line |
  | --- | --- | --- |
  | without a harness | We give it what was said before in this thread (`so_far`). What its own program keeps, we do not know | "stock gets what was said in this thread. Say what else it needs." |
  | of DeepAgent | Its messages and tasks go on in one lasting session, **for all people who write to it.** If that cannot be brought back, it begins anew | "builder remembers what everyone here told it, and can forget." |

  To give an agent more would need a rule for what may go from one page to another, and costs tokens each time.
- **A memory for all people is a way around a wall.** What an agent of DeepAgent read or heard for one person can come up in its answer to another. Part 0 checks what goes in, and cannot hold this. No page can be closed today, so nothing leaks. Before the first wall it needs a decision, such as a session for each circle of readers, or that such an agent reads only what all who may write to it can read. It belongs to `keep-one-tree`.
- An agent whose program does not run does not answer. The entry says so, as comments do today.
- Answers can take minutes.

## Risks

- [The box asks the wrong thing] → the line with what goes along, and the choice between asking and giving always seen
- [A closed page shows through a time, a count or a search] → one function decides for all four, and the test for two people runs over each address
- [Asking a team costs much] → the number of agents before one sends
- [Putting four lists together is slow] → measured with 10,000 entries before the screen is built. The index knows threads by name and tasks by agent already
- [It becomes a chat in front of the pages] → each entry leads to its page, and no page opens the conversation by itself
