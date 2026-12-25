# Design

## Context

`factkeep-app` has every question and every change, and its past views cannot be left. What is missing is the way in for agents, who read the tool descriptions on every turn and pay for each word of every answer.

## Goals / Non-Goals

**Goals:** an agent picks the right tool the first time, reads little, and cannot be misled about what it reads. **Non-Goals:** new rules about facts, and serving over a network.

## Decisions

- **Six tools.** Each answers a question that no other can:

  | Tool | Question | Why it is not part of another |
  | --- | --- | --- |
  | `find` | Which facts are there about this? | Short rows for many facts |
  | `get` | What does this fact say? | Everything, for a few facts, with the version to write from |
  | `explain` | Where does it come from, and what rests on it? | Reads the whole store |
  | `history` | How did it change? | Older versions, which `get` must not show as current |
  | `check` | What must be looked at or repaired? | Starts from the problems, not from words or keys |
  | `write` | Add and change, one or many | The only tool that writes, so one name can be left out or refused |

  Rejected: separate tools to add, set and link, because `write` does all three and one batch can hold them. Moving a fact and rebuilding a vault's lists stay on the command line: they are rare, and a person should see them.
- **One flat shape in and out.** A fact is read and written with the same field names on one level, and links are text such as `team/price@3`. Rejected: the nested JSON of the command line, which costs more and must be reshaped before it can be written back. Reverse it if agents mix up the two in use.
- **Answers are JSON in text only.** The specification suggests giving structured content and the same JSON as text. A client may show the model both, and it then pays twice. Reverse it when a client needs a schema for the answers.
- **The definitions of all six tools are 4,895 characters**, about 1,200 tokens. A test stops them at 5,000. Almost half is the shape of a change, which saves an agent a refused write.
- **Limits are fixed.** A list ends at 30,000 bytes, a field at 10,000 characters and a value in a row at 200. Tokens would need the tokenizer of every model.
- **The view is chosen once, at the start.** The server turns the store into one `Facts::at(view)` and keeps only that. It also leaves out the recorded date in a public view, because that date can lie after the view.
- **What cannot be read is part of the answer.** `find`, `check` and `explain` name such facts under `unreadable`, and say that no tool here can repair them. Without that advice fresh agents tried one tool after the other. A mistake quotes the note, so it is cut and marked as stored data. A public view refuses without a name, as the app decides.
- **The writer comes from outside the call.** The environment of the server wins, because the person who set it up chose it. Else each write takes the client name of that call, as newer clients send it each time. No tool has an input for it, so an agent cannot sign for someone else through a call. A row of `find` shows the writer only when the search is by writer, to keep rows short.
- **The SDK is `rmcp` 3.17.0**, the official one, read on 25 December 2026 against the MCP specification of 2026-07-28. It also speaks the older versions with a handshake, which clients still use. Default features are off: that leaves out `chrono` and the macros. The input schemas are written by hand, because generated ones are longer and agents read them on every turn. Rejected: writing the protocol ourselves, which means following two generations of it.
- **Store calls run on their own threads.** They block. The protocol stays on one thread, and at most 8 calls run at once, so there is always a thread to read and one to answer. The others wait, and one that is cancelled while it waits never starts.
- **A cancelled write that has started may still be stored.** A commit cannot be taken back half way. Its author gets no answer, and writing again from the same version is refused with the current fact, which shows what happened.

- **A past view says what it cannot show.** Fresh agents that saw a fixed date still wrote "currently". Each answer now says that newer facts may exist, and the instructions ask the agent to name the date.
- **A public date is never guessed.** An agent used the date of a survey as the day it became public. The field now says to give it only if the source does.

## What a status means

A status is what the author of that version claimed. The server does not know who is asking, and the writer of a version is only a name that someone gave. So:

- `supported` set by an agent means: this agent says the evidence is in place. It does **not** mean that a person looked at it, and Factkeep has not compared the quote with its source.
- A new fact is `proposed` unless the agent says otherwise, and `check` lists it under `proposed` until someone decides. A fresh agent accepted such facts by itself, so the descriptions now say to leave them to a person. That is advice, not a lock.
- `asserted` means that a person stated it. An agent can write that too, so it is also only a claim.
- A person's approval comes with the review app. It must be stored apart from the status, with who approved which version, and no tool here may be able to write it.

Marking stored content as data helps an agent that is willing to be careful. It cannot force one. What the server guarantees is narrower: text in a fact never changes the tools, the instructions, the view or another fact.

## Risks / Trade-offs

- [The offset of a vault is read once, at the start] → restart the server after changing it.
- [An agent obeys an order in a fact and marks facts as supported] → each version is kept, so it can be seen and undone. Approval by a person closes this.
- [`check` reads the store twice, because the app's findings carry no version] → ask for the version in `Finding`.
- [A list of links or evidence longer than the limit is cut, and MCP has no way to read on] → the answer gives its full length. The command line shows all of it.
- [A whole number beyond 64 bits loses digits when JSON is read] → the same holds for `factkeep apply`. It belongs in the app.
