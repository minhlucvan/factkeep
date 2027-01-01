# Spec Delta

## Purpose

Which agents come with the program, how a person takes one, how it runs unless someone chooses otherwise, and what is asked before the first one runs.

## ADDED Requirements

### Requirement: Agents come with the program
The program SHALL offer templates for admin, a researcher, a writer and a builder. An agent made from one MUST be an ordinary agent, whose handbook a person approves and can change.

#### Scenario: A person takes a template
- **GIVEN** a space without a researcher
- **WHEN** a person takes that template and gives it a name
- **THEN** its handbook waits for a yes, and nothing runs before

#### Scenario: The name is taken
- **WHEN** a person takes a template under the name of an agent that exists
- **THEN** it is refused, and the handbook of that agent stays as it is

#### Scenario: A researcher tries to write
- **GIVEN** an agent from the template researcher
- **WHEN** it hands in a page
- **THEN** the server refuses it

#### Scenario: A newer program
- **GIVEN** an agent from a template, whose handbook a person changed
- **WHEN** a newer program brings another text for that template
- **THEN** the handbook of the agent stays as it is

#### Scenario: A template that nobody knows
- **WHEN** someone takes a template that does not come with the program
- **THEN** it is refused, and the templates that there are are named

### Requirement: dsh runs them unless a person chooses otherwise
An agent from a template SHALL run on a runner with the harness that its template names, which is `dsh` unless it says otherwise. A person SHALL be able to choose another harness that comes with the program, with the same yes. A person SHALL be able to choose a window of their own instead, for each agent and at any time. An agent that existed before MUST keep the way it runs.

#### Scenario: The default
- **GIVEN** a runner that allows `dsh`, and an approved agent from a template
- **WHEN** a task for it waits
- **THEN** it is done without a window and without a pasted text

#### Scenario: A person chooses a window
- **WHEN** a person chooses that an agent works in a window of its own (its page's With is Claude Code, Claude Cowork, Codex or another program)
- **THEN** no runner starts it, its settings say `window = true` and name no harness, and its page offers to open that program with the prompt

#### Scenario: A person chooses the program that runs it
- **WHEN** a person says yes to an agent and names the harness that shall run it
- **THEN** its settings name that one. A harness that did not come with the program is refused, and nothing is written

#### Scenario: An agent from before
- **GIVEN** an agent that works in a window
- **WHEN** the program is updated and a runner allows `dsh`
- **THEN** the runner does not start it

#### Scenario: No runner allows it
- **GIVEN** an approved agent from a template, and no runner that may start it
- **WHEN** a task for it waits
- **THEN** its page says plainly that a built-in agent works by itself in the Factkeep app on a Mac, offers Claude Code, and no other model is used in its place

### Requirement: A person knows what it costs and where the words go
Before the first agent runs with `dsh`, a person SHALL have given the space a key and SHALL have been told on the agent's page that the pages it reads are sent to DeepSeek. The limit of a day MUST default to 5,000,000 tokens without asking, changeable on the runner's Mac. No provider key MUST reach an agent or appear in a page, a request or a log.

#### Scenario: The first setup
- **GIVEN** a built-in agent that a person has not started yet
- **WHEN** a person opens its page and presses Start
- **THEN** the page has said before the click what it reads and where that goes, and the click is the yes; with a saved DeepSeek key it starts at once, and without one a single dialog asks for the key once, with a link to where to get one; the default limit of 5,000,000 tokens a day is not asked

#### Scenario: A yes to more than the handbook
- **GIVEN** an agent whose folder has a file or a setting that neither came with Factkeep nor has a yes already
- **WHEN** a person is about to say this yes, or the one to a window
- **THEN** each such file is named there with a way to read it, and a folder without one says that it came with Factkeep

#### Scenario: Settings that are written in another way
- **GIVEN** settings that name another harness in any way that TOML has
- **WHEN** a person says this yes
- **THEN** that harness is never replaced in silence, and settings that cannot be read are refused

#### Scenario: One yes for all of it
- **GIVEN** a space with admin, and a computer that is set up for it
- **WHEN** a person who may approve says yes in the app
- **THEN** the handbook of admin, its round each morning and the program that runs it are approved in their name, each as a version of its own that can be taken back alone

#### Scenario: Who may say this yes
- **WHEN** an agent, a login of a computer, or a person who may not approve sends this yes
- **THEN** it is refused, and nothing is written

#### Scenario: A handbook that a person changed
- **GIVEN** an admin whose handbook a person changed
- **WHEN** a person says this yes
- **THEN** their words stay, and only what runs it and the skills that were missing are added

#### Scenario: Without a yes
- **WHEN** a person gives no key or no yes
- **THEN** nothing is sent to DeepSeek, and the agent can work in a window

#### Scenario: Where the key is
- **WHEN** a person gives the key at the computer of the runner
- **THEN** no request to the server, no page and no log has it. When the agent's access has a model route and a saved key, the key is not given there at all: the server keeps it sealed in its vault and the computer gets an agent token

### Requirement: One click starts a built-in agent
On an approved built-in agent, a person who may approve SHALL start it with one click from its page. The click MUST be the yes, with the version that was read. The server SHALL only record one fixed `runner-start` request for the desktop app of this server; it MUST NOT start a program itself, record anything before the yes, or record anything for an agent that is not built-in. Without a desktop app it SHALL refuse plainly.

#### Scenario: One click starts it
- **GIVEN** a new space, a person who may approve, and the desktop app of this space that watches for requests
- **WHEN** the person presses Start on an approved built-in agent
- **THEN** the server records one fixed `runner-start` request for it and returns whether the desktop app is there; the desktop app takes it once, the page reads queued and then preparing, and when the desktop app reports done it reads none and the agent works; the person approves the version that they read in their name and a stale version is refused

#### Scenario: Not before the yes
- **GIVEN** a built-in agent that nobody approved, or whose folder changed after the yes
- **WHEN** a person asks the server to start it
- **THEN** it is refused with `needs_yes`, nothing is recorded, and the page is told to say yes first

#### Scenario: Not a built-in
- **WHEN** a person asks the server to start an agent that works in a window, or with another harness
- **THEN** it is refused with `not_built_in`, and nothing is recorded

#### Scenario: No desktop app
- **GIVEN** no desktop app of this server was seen for this space in the last ten seconds
- **WHEN** a person asks the server to start a built-in agent
- **THEN** it is refused with `no_desktop` and one plain sentence that a built-in agent works by itself in the Factkeep app on a Mac and that Claude Code can be opened instead; the setup read says that no desktop app is there

#### Scenario: Who may start it
- **WHEN** an agent, the login of a computer, or a person who may not approve sends this request
- **THEN** it is refused, and nothing is recorded

#### Scenario: No secret in a request
- **GIVEN** a DeepSeek key saved in Vault
- **WHEN** a start request is recorded, read by the desktop app and reported done
- **THEN** the request, the answer and the server log hold no FactKeep key, no provider key and no secret-looking token

### Requirement: The desktop app carries out fixed requests
The desktop app of a server SHALL watch for fixed requests with its own signed-in session of a person of the space, and SHALL say what became of each. Only the fixed kinds `runner-start` and `open` MUST exist: no command, no path and nothing arbitrary. Requests SHALL belong to one space, be given to a desktop app once, expire when no desktop app takes them, and be kept only in memory. A failed request SHALL remember one plain sentence for the page until it asks again.

#### Scenario: The desktop asks for work
- **WHEN** a signed-in person of the space asks for what waits, and then for setup
- **THEN** the pending fixed requests of that space are given oldest first, the desktop app counts as there for ten seconds, and the setup read says that it is there

#### Scenario: Only a person's session
- **WHEN** an agent's key or the login of a computer asks for the requests or reports done
- **THEN** it is refused; a person's browser session or own key of the space is allowed, and a reader is a person too

#### Scenario: Requests of another space
- **GIVEN** a request of one space
- **WHEN** the desktop app of another space asks for work, or reports that request done
- **THEN** it hears nothing of the request and cannot mark it done

#### Scenario: The desktop takes each request once
- **WHEN** a request waits and the desktop app asks twice
- **THEN** it is given the first time, is not given again, and the setup read says preparing until it is reported done; a request reported done is not done again

#### Scenario: One request at a time
- **WHEN** a person presses Start twice while the request waits
- **THEN** there is one request for the agent, and one press starts one thing; an opening that already waits is not sent twice

#### Scenario: The desktop says why not
- **GIVEN** a request that the desktop app took
- **WHEN** it reports that it could not do it, with a plain sentence
- **THEN** the setup read says failed with that sentence until the page asks again, and a new request clears it

#### Scenario: A request that waits too long
- **GIVEN** a request that no desktop app took, or one that it prepares but never reports
- **WHEN** a minute passes for the first, or fifteen minutes for the second
- **THEN** the request expires, the setup read says failed with a plain sentence, and the page can ask again

#### Scenario: The server starts again
- **GIVEN** a request that waits
- **WHEN** the server starts again on the same folder
- **THEN** the request and the desktop app are gone, the setup read says none, and the yes that was stored stays

### Requirement: One command sets up the computer
A person SHALL set up a Mac for an agent either with one click on the agent's page, which the desktop app of this server carries out, or with one command in a terminal that asks for each thing. Both SHALL prepare the runner with the default limit of a day, the key from the agent's model and Vault, and the walls tried; the command MUST keep its questions. Neither MUST change anything before the first yes or take an answer from an agent.

#### Scenario: One click, no questions
- **GIVEN** a Mac of the person, with the desktop app signed in to the space and a person's yes to a built-in agent
- **WHEN** the desktop app carries out the runner-start request
- **THEN** it prepares the runner without a terminal and without asking anything: no question of a computer, a command, a code or the daily limit; the key comes from the agent's model and Vault, the daily limit is 5,000,000 tokens, the walls are tried, and the runner's settings and its start at login are written

#### Scenario: The questions
- **WHEN** a person runs the command on a Mac that is let in
- **THEN** it asks in this order whether the pages may go to the model of the agent's route, whether it may download the harness and how large that is, for the key only when no model route with a saved key answers for the agent, and for the limit of a day, and then tries the walls

#### Scenario: A no
- **WHEN** the person answers no to one of the first two questions
- **THEN** it ends, downloads nothing after that, writes no settings and says how the agent can work in a window

#### Scenario: No key yet
- **WHEN** the person gives no key
- **THEN** no agent can start, nothing is sent to the model, and the same command goes on from there later. With an agent whose model has a route and a saved key, no key is asked at all

#### Scenario: Another system
- **WHEN** the command runs on Linux or Windows
- **THEN** it changes nothing, and says that a Mac is needed and that a window works everywhere

#### Scenario: An agent runs the command
- **WHEN** an agent runs the command
- **THEN** it is refused before the first question

#### Scenario: Another harness than the approved one
- **WHEN** what was downloaded has another lock file than the program brings
- **THEN** the walls are not tried, and no agent starts

#### Scenario: The Mac starts again
- **GIVEN** a Mac that was set up
- **WHEN** the person logs in on it again
- **THEN** the runner starts by itself, and the command said before how to end that

#### Scenario: A second agent on the same Mac
- **GIVEN** a Mac on which admin was set up
- **WHEN** a person sets up another agent there
- **THEN** one runner serves both, and admin goes on with its round each morning

### Requirement: admin sees only what a person let in
admin SHALL work without a file of the person. The runner SHALL look at a folder that a person named there and keep it in step. A file MUST NOT reach a model before a person said yes to the part that it lies in.

#### Scenario: A folder comes in
- **GIVEN** a folder that a person named at the runner
- **WHEN** admin prepares what comes in
- **THEN** it gets names and counts and no content, and a person says yes to each part

#### Scenario: A part that stays out
- **GIVEN** a part that the person left out
- **WHEN** admin looks for it
- **THEN** it finds neither the files nor their words

#### Scenario: A folder that nobody named
- **WHEN** admin asks the runner for another folder of the computer
- **THEN** it is refused
