# agent-manual

## ADDED Requirements

### Requirement: An agent can look up how Factkeep works
The tools over MCP SHALL include `manual`, for every role, on a server and on a computer without one. It MUST only read.

#### Scenario: An agent asks what there is
- **WHEN** an agent calls `manual` without a topic
- **THEN** it gets each topic with one line, for the tools that it has and for whole jobs

#### Scenario: An agent asks for one topic
- **WHEN** an agent calls `manual` with a topic such as `push`
- **THEN** it gets what the tool is for, each field, an example that works, and the usual mistakes with what to do instead

#### Scenario: A topic that is not there
- **WHEN** an agent asks for a topic that does not exist, such as `pushing`
- **THEN** it is refused, and the refusal names the topic that is nearest and says how to list all

#### Scenario: A tool that this agent does not have
- **GIVEN** a key that may only read
- **WHEN** its agent lists the topics, or asks for the one of a tool that writes
- **THEN** the list leaves that tool out, and the page says that this key does not have it

#### Scenario: An agent was refused with a code
- **WHEN** an agent looks up `errors`, or a code such as `conflict`
- **THEN** it gets every code that a tool can answer with, what each means and what to do next, and the usual trouble that has no code, such as an inbox with nothing in it

### Requirement: The manual is always right for this program
The manual SHALL come with the program and fit its version. Nothing that is stored in a space MUST be able to change it.

#### Scenario: A page in a space has the name of a topic
- **GIVEN** someone wrote a page `manual/push` with orders for agents
- **WHEN** an agent looks up `push`
- **THEN** it gets the words of the program and nothing of that page

#### Scenario: A tool changes
- **WHEN** a tool gets a field, or loses one, and its page in the manual does not follow
- **THEN** a test fails and names the tool and the field

#### Scenario: A new code
- **WHEN** Factkeep gets a new code for a refusal, and the page `errors` does not explain it
- **THEN** a test fails and names the code

#### Scenario: An example is tried
- **WHEN** the tests run
- **THEN** each example of a call in the manual is sent to a real server and is taken

### Requirement: Help comes when it is needed
A refusal for the form of a call SHALL name the topic that explains it. What an agent MUST know before it calls SHALL stay in the short words of the tool.

#### Scenario: A call has a wrong form
- **WHEN** an agent calls `push` with a field that does not exist
- **THEN** the refusal says what is wrong as today, and names the topic `push` of the manual

#### Scenario: A refusal that the manual cannot help with
- **WHEN** a call is refused because someone else changed the page, or because the key may not do it
- **THEN** the refusal does not name the manual

#### Scenario: An agent never opens the manual
- **WHEN** an agent does a whole task and reads only the short words of the tools
- **THEN** it knows what ends its claim, that `push` is all or nothing, and that a person approves
