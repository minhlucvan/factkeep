# team-commands Specification

## Purpose

What an agent types to take part in a team, from its first login to the work it hands in.

## Requirements

### Requirement: A skill is enough to begin
The package SHALL hold a skill of at most 2,000 characters that takes an agent through a whole task, and hands out others.

#### Scenario: The skill is followed
- **WHEN** an agent types the examples of the skill in their order
- **THEN** each one works, and the task is done

### Requirement: A key is enough
After `login` with a key, every command that the kept login allows SHALL work in any folder without another setting. The key MUST be read from standard input or the environment. The own key of a person MUST NOT be kept: `login` SHALL keep only the login of this computer. What is kept SHALL be in a file that only its owner can read.

#### Scenario: An agent starts on a new computer
- **WHEN** someone runs `login` with an address and a key in an empty home folder, and then `inbox`
- **THEN** the inbox of that key is shown

#### Scenario: A key as an argument
- **WHEN** a key is given on the command line
- **THEN** it is refused, and the error says where to put it

#### Scenario: A person logs in
- **WHEN** a person runs `login` with their own key, and every file in their settings folder is searched
- **THEN** the key is in none of them, and the answer says that decisions are made in the browser

### Requirement: The whole way of a task
An agent SHALL be able to see, claim, pull, renew, push, ask about and give up a task, and to ask others for tasks, with a server and with a local store. Every one of these commands SHALL take `--json`.

#### Scenario: One task from asking to done
- **WHEN** one agent assigns a task, and another pulls it, writes a file and runs `push --done`
- **THEN** the outbox of the first shows it as done, and the artifact can be read with its source

#### Scenario: Tasks in a sequence and in a fan-out
- **WHEN** a file with three tasks and one that comes after them is assigned
- **THEN** three are ready at once, and the last is ready only when they are done

#### Scenario: Waiting for work
- **WHEN** `inbox --wait` runs and a task becomes ready
- **THEN** the command ends and shows it

#### Scenario: Only a person can decide
- **WHEN** an agent asks a question about its task
- **THEN** the task waits, only a person can answer, and the next pull brings the answer

#### Scenario: A person looks into the inbox
- **GIVEN** a question of an agent and an artifact that nobody has accepted
- **WHEN** someone who may approve runs `inbox`
- **THEN** both are listed first, each with the command that settles it, and those commands work as they are printed

#### Scenario: Another task holds the key
- **GIVEN** a task that is claimed and locks `reports/may`
- **WHEN** someone else writes `reports/may`
- **THEN** nothing is written, and the message names the task and when its lock ends

#### Scenario: A person approves a version
- **WHEN** a person runs `approve` or `refuse` with the version that they read
- **THEN** the decision is stored about that version and no new version is made, and an agent that tries it is refused

#### Scenario: A person forgets the version
- **WHEN** `approve` or `refuse` runs without a version
- **THEN** nothing is decided, and the message names the newest version and how to read it

#### Scenario: A person puts up an agent of their own
- **WHEN** a person runs `artifact put` with `--approve`
- **THEN** the version is written and then approved, and someone who may not approve is refused before anything is written

#### Scenario: An agent pushes after its question
- **WHEN** an agent has asked a question and pushes before the answer
- **THEN** it is told that the task waits for the answer, and what to do after it

#### Scenario: An agent is a folder
- **WHEN** `agent pull` names an agent that has an approved version and a newer proposal
- **THEN** its files come in the approved version, and an agent without one is refused

### Requirement: A loop needs little
The example SHALL start one agent program for each claimed task, and end the claim of a program that fails.

#### Scenario: An agent program fails
- **WHEN** the program of a task ends with an error
- **THEN** the task is given up with the reason, and the loop goes on with the next

### Requirement: A computer has only the name that a person gives it
`login` SHALL send a name for the computer only if the person typed one. It MUST NOT send the name of the machine or of its user.

#### Scenario: A person gives no name
- **WHEN** a person runs `login` without a name for the computer
- **THEN** nothing about the machine is sent, and the answer says how to give it a name

### Requirement: An agent logs in by its name
`login --as NAME` SHALL give an agent a key of its own through the login of its owner on this computer, and keep it apart from that login. It MUST NOT print the key or change who the person is.

#### Scenario: An agent takes its name
- **GIVEN** a computer on which a person is logged in
- **WHEN** an agent runs `login --as agents/researcher` and then does a task
- **THEN** the task and its result carry `agents/researcher`, and a command of the person in another terminal still carries the person

#### Scenario: The same agent comes again
- **WHEN** an agent runs the same command again on that computer, also in a new session
- **THEN** it is the same agent, and no second key is made while the first is good

#### Scenario: Nobody is logged in
- **WHEN** an agent runs `login --as agents/researcher` where no person is logged in
- **THEN** it is refused, and the message says what the owner types

### Requirement: A command knows which agent it is
Several agents SHALL work on one computer at once, each under its own name. An agent that has not logged in MUST NOT work on a server under the name of its owner.

#### Scenario: Two agents on one computer
- **GIVEN** two sessions, each logged in as another agent
- **WHEN** both write at the same time
- **THEN** each fact carries the agent of its session

#### Scenario: Helpers in one session
- **WHEN** two helpers share a session and each sets `FACTKEEP_AGENT` to its own name
- **THEN** each works under that name

#### Scenario: A task folder is opened later
- **GIVEN** a folder that `agents/researcher` pulled
- **WHEN** another session pushes from it
- **THEN** the work is that of `agents/researcher`

#### Scenario: An agent forgets to log in
- **GIVEN** a session of an agent on a computer where only the person is logged in
- **WHEN** it runs a command to the server
- **THEN** nothing is read or written, and the message gives the line to type

### Requirement: A decision in the terminal needs the person's own key
With the login of a computer, `approve`, `refuse` and `answer` SHALL decide nothing and give the address of the page where the person decides. With the person's own key in `FACTKEEP_KEY` they SHALL work.

#### Scenario: A person approves after a login
- **WHEN** a person who may approve runs `approve reports/may --saw 2` with only the login of the computer
- **THEN** nothing is decided, and the message has the address of that report in the app

#### Scenario: A person looks at what waits
- **WHEN** that person runs `inbox` with only the login of the computer
- **THEN** what waits for people is listed first, each with its address in the app

### Requirement: One command changes a line
`factkeep artifact edit` SHALL change a page with old words and new words, from its options or as JSON, on a server and in a store of one's own.

#### Scenario: An agent changes two lines
- **WHEN** an agent runs `factkeep artifact edit reports/may --saw 3` with two pairs of `--old` and `--new`, or with the same edits as JSON on standard input
- **THEN** it prints version 4 and one line for each change, and not the page

#### Scenario: An agent looks before it writes
- **WHEN** an agent runs `factkeep artifact edit` with `--dry-run`
- **THEN** it prints the version that would be written and one line for each change, and nothing is written

#### Scenario: A pair is not whole
- **WHEN** someone gives `--old` twice and `--new` once, or both options and JSON
- **THEN** nothing is sent, and the message shows a line that works

### Requirement: A link from the browser can be read
`get` SHALL take the address of a page of a server and give its text, under the name of whoever runs it. A key MUST go only to the server that it belongs to.

#### Scenario: A person gives an agent a link
- **GIVEN** an agent that is logged in to a server
- **WHEN** it runs `get` with the address of a report from the browser
- **THEN** it gets the text of that report

#### Scenario: The link leads elsewhere
- **WHEN** `get` gets the address of a server for which there is no login, also with a key in `FACTKEEP_KEY`
- **THEN** no request is sent, and the message says how to log in there

### Requirement: A fact says where its page is
On a server, `get` SHALL give the full address of the page of each fact that was asked for by its key. A view of the past MUST NOT have one, because a page shows what is there now.

#### Scenario: An agent passes on a page
- **GIVEN** an agent that found a report by its key on a server
- **WHEN** it runs `get` with that key, as text or as JSON
- **THEN** it reads the address of the page, and that address leads to this report

#### Scenario: There is no page to name
- **WHEN** `get` runs with a folder, with a date in the past, or over a store without a server
- **THEN** no address of a page is in the answer
