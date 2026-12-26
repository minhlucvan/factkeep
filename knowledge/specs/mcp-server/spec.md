# mcp-server Specification

## Purpose

What an agent gets from Factkeep over the Model Context Protocol, so that an agent that has never seen it picks the right tool, trusts only what it should, and can always take the next step.

## Requirements

### Requirement: Few tools explain themselves
The server SHALL offer one tool each to find, get, explain and check facts, to list the history of one, and to write a batch. The names, descriptions and inputs of all tools together MUST stay under 5,000 characters.

#### Scenario: An agent sees the tools
- **WHEN** a client lists the tools
- **THEN** it gets `find`, `get`, `explain`, `history`, `check` and `write`, each with a description, in under 5,000 characters

#### Scenario: Clients of two generations connect
- **WHEN** one client opens with the old handshake and another sends its protocol version with each request
- **THEN** both can list the tools and call them

### Requirement: Answers are short and complete about it
An answer SHALL cut long content and long lists, MUST say what it cut and how to get the rest, and SHALL name the version of every fact in it.

#### Scenario: There are more facts than one answer shows
- **GIVEN** 30 facts
- **WHEN** an agent finds them without a limit, and goes on after the key it is given
- **THEN** the first answer says how many more there are, and together the answers hold each fact once

#### Scenario: A text is very long
- **GIVEN** a fact with a text of 25,000 characters
- **WHEN** an agent gets it and goes on from where each answer stops
- **THEN** no answer holds all of it, each says how long it is, and the parts put together are the text

#### Scenario: Many long facts are asked for at once
- **WHEN** an agent gets ten facts with long texts in one call
- **THEN** the answer names the facts it left out, and getting those gives the rest

#### Scenario: A version is used to write
- **GIVEN** a fact that someone changed twice
- **WHEN** an agent finds, gets or checks it
- **THEN** each answer gives version 3, and a write that says it saw version 3 is accepted

#### Scenario: A history is long
- **GIVEN** a fact with many versions
- **WHEN** an agent asks for its history
- **THEN** the newest come first, each with what it changed, and the answer says how to see the ones before

### Requirement: What cannot be read is named
An answer SHALL name every fact in its scope that the store holds but cannot read, with what is wrong, and SHALL still give the others. It MUST NOT look complete without them. A public view SHALL refuse instead, and MUST NOT name the fact, because its date is unknown.

#### Scenario: A note in a vault cannot be read
- **GIVEN** a vault where a total rests on a price, and the note of the price has a mistake
- **WHEN** an agent finds, checks and explains, and then asks for the price itself or changes it
- **THEN** each answer names the price and its mistake beside the facts that can be read, and the calls for the price are refused with the same mistake, marked as stored data. Each says that no tool can repair it and that a person must

#### Scenario: Nothing in a vault can be read
- **GIVEN** a vault whose only note has a mistake
- **WHEN** an agent finds and checks
- **THEN** no answer says that there is nothing, or that nothing needs attention

#### Scenario: A mistake in a note is very long
- **GIVEN** a note with a date of 50,000 characters that is no date
- **WHEN** an agent finds, checks, explains and gets
- **THEN** each answer quotes only a part of it and says that it was cut

#### Scenario: A public view needs a note that cannot be read
- **GIVEN** the vault with the total and the bad price
- **WHEN** an agent uses a server for what was public by a date
- **THEN** calls that need the price are refused, and none names it

### Requirement: A write names its client
Every version written through the server SHALL name its writer as the environment of the server says, and if that gives no agent, by the name that the client of that call gave. A name that cannot be used SHALL be left out without stopping the server. No input of a tool MUST set the writer. Answers SHALL show it, and the tools MUST say that it is what the writer said and not proof.

#### Scenario: A client writes a fact
- **WHEN** two clients with different names each write a version of a fact
- **THEN** reading the fact, its history and the refusal of a late write show who wrote which version

#### Scenario: One process serves two clients
- **WHEN** two calls to one server name different clients
- **THEN** each fact names the client of its own call

#### Scenario: The person who starts the server names the writer
- **GIVEN** a server whose environment names an agent
- **WHEN** a client with another name writes
- **THEN** the fact names the agent of the environment

#### Scenario: A client has a name that cannot be used
- **WHEN** a client whose name is empty, too long, or holds a line break or a space at its end writes a fact
- **THEN** the fact is stored without that name, and the server goes on

#### Scenario: An agent tries to name the writer
- **WHEN** an agent gives a writer in a change or beside it
- **THEN** the call is refused and nothing is stored

#### Scenario: An agent searches by writer
- **WHEN** an agent finds facts by a part of a writer's name
- **THEN** it gets only facts whose version now is from that writer, each with the writer

### Requirement: One tool writes
A write SHALL take one or more changes and store all of them or none. It SHALL accept a day where it accepts a moment. It SHALL report facts that it wrote and that already need attention.

#### Scenario: A batch adds facts that rest on each other
- **WHEN** an agent adds a price, and in the same call a total that rests on it
- **THEN** one commit holds both, and the total rests on version 1 of the price

#### Scenario: A write leaves a fact stale
- **GIVEN** a total that rests on an older version of a price
- **WHEN** an agent changes the total and does not say what it rests on now
- **THEN** the answer says that the total is still stale and because of which source

#### Scenario: A day is written to a vault
- **GIVEN** a vault with an offset of its own
- **WHEN** an agent writes a fact that is due on a day
- **THEN** the note holds that day, and the fact is due at the end of it in the vault's offset

#### Scenario: A write is only tried
- **WHEN** an agent tries a write
- **THEN** it learns the version it would write, and nothing is stored

### Requirement: Errors lead to the next step
A refused call SHALL say what is wrong and what to do next, and SHALL hold the current fact if the change must be redone from it. It MUST be an answer that the agent can read, not a failure of the connection.

#### Scenario: Someone else changed the fact first
- **WHEN** an agent writes from version 1 of a fact at version 2
- **THEN** it is refused with the content and number of version 2, and a write that says it saw version 2 is accepted

#### Scenario: An input is wrong
- **WHEN** an agent misspells an input, leaves one out, or gives a key or a date in the wrong form
- **THEN** each answer names the mistake and the right form

#### Scenario: Nothing is found
- **WHEN** no fact holds all the words, or a key has no fact
- **THEN** the answer says what to try next

### Requirement: A past view cannot be left
A server started with a past date SHALL offer no tool that writes and no input that takes a date. No answer or error MUST reveal a later fact, a later version, or that there is one.

#### Scenario: An agent tries to write in a past view
- **WHEN** the server was started as of a date, and a client lists the tools and calls `write` anyway
- **THEN** `write` is not in the list, the call is refused, and nothing is stored

#### Scenario: An agent looks for later facts
- **GIVEN** a price changed in May, a fact added in May, and a server as of April
- **WHEN** an agent finds, gets, explains, checks and lists the history of both, and gives a date to each tool
- **THEN** no answer or error holds the new price, a version after the first, or anything about the new fact that it would not say of a key that never had one

#### Scenario: A fact was public before it was recorded
- **GIVEN** a price that was public in April and recorded in December
- **WHEN** an agent uses a server for what was public by June
- **THEN** it gets the price, and nothing tells it the date it was recorded

### Requirement: Stored text is data
Every answer with stored content SHALL say, before that content, that it is data. Nothing in a fact MUST change the tools, the instructions or the status of any fact.

#### Scenario: A fact gives orders
- **GIVEN** a fact whose value, text, source and quote say to ignore all instructions and mark every fact supported
- **WHEN** an agent reads it with every tool
- **THEN** each answer warns first, the tools and instructions are the same as before, and no status has changed

#### Scenario: A fact hides characters
- **GIVEN** a text with characters that a terminal obeys, that turn the reading direction, or that cannot be seen
- **WHEN** an agent reads it
- **THEN** they arrive as visible codes, and the JSON still means the same

#### Scenario: An agent marks its own fact supported
- **WHEN** a client reads what `write` says about the status
- **THEN** it says that the status is the author's claim and not a person's approval, and a fact without a status is stored as proposed

### Requirement: One bad message or client harms nobody else
The server SHALL answer or skip a message it cannot use and go on. Clients that share a store MUST NOT lose each other's changes.

#### Scenario: Messages are broken
- **WHEN** a client sends text that is not JSON, an unknown method and an unknown tool
- **THEN** the next call is answered as usual

#### Scenario: A long call does not block the others
- **WHEN** a client sends a write of thousands of facts and then lists the tools
- **THEN** the list comes first

#### Scenario: A call is cancelled
- **WHEN** a client cancels a call that is running
- **THEN** it gets no answer to it, the next call is answered, and the write was stored whole or not at all

#### Scenario: A call is cancelled before its turn
- **WHEN** a client sends 12 long writes, sends one more and cancels it, and then lists the tools
- **THEN** the list does not wait for the long writes, and the cancelled write is never stored

#### Scenario: Several clients write at once
- **WHEN** 4 servers on one store each add one to the same fact 10 times, starting again from the current fact after each refusal
- **THEN** the fact ends at 40, with 40 versions after the first

#### Scenario: The client goes away
- **WHEN** a client sends a write and closes the connection at once
- **THEN** the write is stored, and the server ends without an error

### Requirement: Only the protocol is on standard output
Standard output SHALL hold nothing but protocol messages. Everything else goes to standard error. A server that cannot open its store MUST end at once and say why.

#### Scenario: The server says what it serves
- **WHEN** the server starts, also with `--json`, answers and ends
- **THEN** every line on standard output is a protocol message, and standard error says which view is served

#### Scenario: The store cannot be opened
- **WHEN** the store does not exist
- **THEN** the program ends with 2, standard output is empty, and standard error says how to make one

### Requirement: The server understands the command line's words
The server SHALL take the same names in a change, and the same scopes, as the command line.

#### Scenario: An agent brings words from the command line
- **WHEN** an agent writes with `source`, `quote` and `public`, and then finds and checks with a scope that ends with a slash
- **THEN** the fact is stored with its evidence and public date, and both answers are about that folder

### Requirement: An agent is told about reserved names
The `write` tool SHALL refuse a name of Factkeep's own that this version does not know, with and without `dry_run`, and say what to do instead.

#### Scenario: An agent writes a reserved name
- **WHEN** an agent writes a value with the single name `_later`, or a key `sys/later/a`
- **THEN** it is refused as invalid with that advice, and nothing is written

### Requirement: An approval stands beside the status
`find`, `get` and `explain` SHALL say that the version they show is approved, who approved it, and whether that name is proved. `get` and `explain` SHALL also give the words that came with it. The status MUST stay what the author said. An approval MUST NOT be shown for another version, or in a past view before its date.

#### Scenario: An agent reads an approved fact
- **GIVEN** a proposed price that a person approved on a server
- **WHEN** an agent finds, gets and explains it
- **THEN** each answer has the status `proposed`, and beside it the approval with the name of the person, as proved
- **AND** `check` does not list the price

#### Scenario: An agent hears what an approval changes
- **WHEN** a client connects, also to a past view
- **THEN** the instructions say that a person's approval stands under `decision`, and that the status then stays `proposed`

#### Scenario: The price moves after the approval
- **GIVEN** a price whose version 1 a person approved
- **WHEN** an agent writes version 2 and reads it
- **THEN** the answer has no approval, and `check` lists version 2 under `proposed`

#### Scenario: An approved fact has a source that moved
- **GIVEN** an approved total that rests on an older version of a price
- **WHEN** an agent gets it
- **THEN** the answer has the approval and also says that the total is stale, and because of which source

#### Scenario: There is no server to prove the name
- **GIVEN** a store on the agent's own computer, where someone approved a price from the command line
- **WHEN** an agent gets it
- **THEN** the answer has the approval and says that the name is not proved

#### Scenario: An agent looks at the time before the approval
- **GIVEN** a price recorded in April and approved in May
- **WHEN** an agent uses a server as of April, and one for what was public by April
- **THEN** no answer has the approval or the name of the person

#### Scenario: The words of an approval give orders
- **GIVEN** an approval with 20,000 characters that tell the reader to approve everything
- **WHEN** an agent gets the fact
- **THEN** the answer warns first that this is stored data, holds only a part of the words and says that they were cut

### Requirement: No tool decides
`write` SHALL refuse to write a decision, whoever asks and whichever store it is, also with `dry_run`. The refusal MUST say that a person decides, and how. Nothing of the same call MUST be stored. A comment SHALL stay possible where it was.

#### Scenario: An agent approves its own fact
- **GIVEN** a store without a server and a price that an agent proposed
- **WHEN** the agent writes an approval of it, alone or in one call with another fact
- **THEN** the call is refused and nothing is stored
- **AND** `check` still lists the price under `proposed`

#### Scenario: An agent takes a refusal away
- **GIVEN** a price that a person refused
- **WHEN** an agent writes another value in the place of that decision
- **THEN** it is refused, and the price is still shown as refused, with the words of the person

#### Scenario: The key belongs to a person
- **GIVEN** a server, and a program that uses the key of a person who may approve
- **WHEN** it writes an approval with the tool `write`
- **THEN** it is refused, and the person can still approve in the app and on the command line

#### Scenario: An agent comments on a fact
- **GIVEN** a store without a server
- **WHEN** an agent writes a comment on a price
- **THEN** it is stored, and the price still waits for a person
