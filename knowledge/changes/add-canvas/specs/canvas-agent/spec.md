# Spec Delta

## Purpose

How people and agents work on a canvas beside their comments and tasks: honest presence, a task handoff with pinned context, typed agent tools, and no chat frame.

## ADDED Requirements

### Requirement: There is no chat on the canvas
The canvas MUST NOT offer a chat surface: no composer, message list, chat inbox, channel or direct message. Comments, tasks and proposals SHALL be the durable record; the Activity drawer SHALL be an inspector, and the agent-page message and any universal conversation box MUST NOT be required by, or added to, the canvas.

#### Scenario: A person opens the canvas
- **WHEN** a person opens the canvas
- **THEN** there is no message box, message list, chat inbox, channel or direct message, and the Activity drawer lists work and proposals, not messages

#### Scenario: A person wants an agent to answer
- **WHEN** a person asks an agent on the canvas
- **THEN** it is through an anchored thread or a task handoff, and no chat endpoint is offered

#### Scenario: The Activity drawer is opened
- **WHEN** a person opens the Activity drawer
- **THEN** no message or conversation is created; the drawer is an inspector of work, proposals and recent entries

#### Scenario: A message on the agent's own page
- **WHEN** a person writes to an agent on its own page
- **THEN** it is the existing agent message, and it does not become a canvas thread or chat

### Requirement: Presence and Stop are truthful
The canvas SHALL show live work and Stop only for an agent that Factkeep runs on a harness and can see or stop. For any other agent it MUST show its comments, tasks and proposals, and MUST NOT claim live presence or that Stop ended the program. A person who may only read MUST NOT stop an agent.

#### Scenario: A harness agent works
- **GIVEN** an agent that Factkeep runs on a harness
- **WHEN** it works on the canvas
- **THEN** the canvas shows the live work its page shows, with Stop; Stop ends its turn and gives the task back only after the runner confirms

#### Scenario: An external agent comments
- **GIVEN** an agent that reaches the canvas over MCP or the command line, with no harness in Factkeep
- **WHEN** it comments or proposes
- **THEN** the canvas shows those comments, tasks and proposals, and offers no live steps or Stop for it; it says that Factkeep does not run it

#### Scenario: A reader tries to stop an agent
- **WHEN** a person who may only read stops an agent
- **THEN** it is refused, and the agent keeps working

#### Scenario: Stop is not confirmed
- **WHEN** the runner has not confirmed that nothing of the agent is left
- **THEN** the canvas does not say that the agent stopped

#### Scenario: The canvas cannot see the agent
- **WHEN** Factkeep cannot see an agent's live work
- **THEN** the canvas says so, and does not invent presence

### Requirement: A selection becomes a task with pinned context
A person who may work SHALL hand over a selection, a frame or the whole canvas as an ordinary task. The task MUST name the canvas key and exact version, the selected element IDs and their data, a snapshot and linked facts at pinned versions; a snapshot MUST leave out facts the requester may not read. A selection MUST be optional.

#### Scenario: Give work from a selection
- **WHEN** Ana selects four stickies and gives the work
- **THEN** a task is created with the canvas key and version, the element IDs, their data and a snapshot; it stands in the agent inbox and the Activity drawer, and the canvas does not change

#### Scenario: Give work without a selection
- **WHEN** a person hands over the whole canvas without choosing elements
- **THEN** a task is created for that canvas, and no selection is required

#### Scenario: A closed fact is in the selection
- **GIVEN** a selected fact that the requester may not read
- **WHEN** the task is made
- **THEN** the snapshot and the task leave the fact out, and the card says that it is not readable

#### Scenario: The canvas moves after the handoff
- **GIVEN** a task made from canvas version 3
- **WHEN** the canvas gets version 4
- **THEN** the task still names version 3, and its inputs do not change

#### Scenario: A reader hands over work
- **WHEN** a person who may only read gives work
- **THEN** it is refused, and nothing is stored

### Requirement: An agent reads, comments and proposes with a version guard
The server and the command line SHALL offer an agent operations to read a canvas, comment on it and propose changes against the version it saw. A read MUST follow the agent's rights; a write against a moved canvas MUST be refused with both versions named; an agent MUST NOT accept or reject a proposal or decide a page.

#### Scenario: An agent reads the canvas
- **WHEN** an agent reads a canvas at a version
- **THEN** it gets the version, the outline, the selected IDs and the snapshot reference, and no more than its rights allow

#### Scenario: An agent comments
- **WHEN** an agent comments on an element
- **THEN** the thread is anchored there and the person is asked, and it is not a chat message

#### Scenario: The canvas moved before a proposal
- **GIVEN** an agent that saw version 1, and a canvas at version 2
- **WHEN** the agent proposes changes
- **THEN** the call is refused with both versions named, and nothing is stored; it can read version 2 and propose again

#### Scenario: An agent tries to decide
- **WHEN** an agent accepts or rejects a proposal, or approves a page
- **THEN** it is refused, and the answer says that a person decides

#### Scenario: A read-only key
- **WHEN** a key that may only read lists the tools or calls a canvas write
- **THEN** no canvas write tool is listed, and the call is refused

#### Scenario: A past view is written in
- **WHEN** an agent tries to comment or propose in a past view
- **THEN** it is refused, and the past view stays as it was

### Requirement: A selection is context, not a wall
A selection or a task snapshot SHALL narrow what an agent is asked to look at, not what it may read. An agent key SHALL still read what its space allows; a snapshot or file attached to a task MUST be readable by members of the space, and another space MUST NOT read it. The handoff SHALL say so.

#### Scenario: The agent reads beyond the selection
- **WHEN** an agent with a key is given a selection
- **THEN** it may still read other facts in its space, and the selection does not change its rights

#### Scenario: A snapshot is shared
- **WHEN** a task carries a snapshot
- **THEN** a member who may read the space can read it, a key of another space cannot, and the handoff says so

#### Scenario: A fact is closed to the requester
- **GIVEN** a person handing over a selection that names a fact they may not read
- **WHEN** the task is made
- **THEN** the snapshot leaves the fact out; the agent's own key still reads only what its space allows
