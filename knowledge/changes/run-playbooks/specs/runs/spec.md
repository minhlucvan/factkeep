# Spec Delta

## ADDED Requirements

### Requirement: Only an approved playbook runs
A start SHALL name a playbook, a scope, and the artifact for each kind that the playbook works on. It SHALL make the task of every step in one commit, from the newest approved version, and the run SHALL keep that version. Every artifact MUST lie in the scope of the run.

#### Scenario: A run starts
- **GIVEN** a playbook with four steps whose version 1 is approved and whose version 2 is proposed
- **WHEN** an agent with the role `work` starts it in `sales/blue-cafe`
- **THEN** there are four tasks with that scope, each names the run and its step, and the run names version 1

#### Scenario: No person has approved it
- **WHEN** someone starts a playbook that is only proposed
- **THEN** nothing is made, and the error says that a person must approve it and where

#### Scenario: An artifact is missing or outside
- **WHEN** a start leaves out a kind of artifact, or names one in another scope
- **THEN** nothing is made, and the error names the kind

#### Scenario: The playbook changes during the run
- **GIVEN** a run of version 1
- **WHEN** a person approves version 2, and an agent then claims the next step
- **THEN** the agent gets the step of version 1

### Requirement: Many runs contribute to one artifact
Two runs SHALL be able to work on the same artifact. Each version that a step gave SHALL say which run and step it came from. While a step that gives an artifact is claimed, no other task MUST change it.

#### Scenario: Three processes work on one offer
- **GIVEN** three runs of different playbooks that all work on `sales/blue-cafe/offer`
- **WHEN** each gives a version
- **THEN** the artifact lists the three runs with their versions, and no version is lost

#### Scenario: Two steps want it at once
- **GIVEN** a claimed step that gives the offer
- **WHEN** an agent asks for a step of another run that gives it too
- **THEN** it does not get that step until the first ends, and the board names what it waits for

### Requirement: A step contributes what it promised
A step MUST NOT end before each artifact that it gives has a new version from it, or a reason why it stays as it is.

#### Scenario: A step ends with nothing
- **WHEN** an agent ends a step that gives the offer, and pushes no offer
- **THEN** it is refused, and the error names the offer and both ways out

#### Scenario: Nothing had to change
- **WHEN** the agent ends the step with the reason that the prices still hold
- **THEN** the step is done, and the run shows the reason

### Requirement: A step can wait for a yes
If a step needs a yes, the steps after it SHALL be ready only when a person approved the version it gave of each artifact, or a later one. A no SHALL open the step again in the same commit, with the words of the person, unless a step after it has begun. A step has begun while an agent holds it, when it is done, and when it has given something. A step that a person skipped does not stand in between: those after it count. An agent MUST NOT be able to give the yes.

#### Scenario: Nobody has decided
- **GIVEN** a finished step that needs a yes
- **WHEN** an agent asks for the next step
- **THEN** it does not get it, and the board says that a person must decide

#### Scenario: A person says yes
- **WHEN** a person approves what the step gave
- **THEN** the next step is ready, and gets exactly that version

#### Scenario: Another run made a newer version
- **GIVEN** a step that gave version 6, and a version 7 from another run
- **WHEN** a person approves version 7 and never decided about version 6
- **THEN** the next step is ready

#### Scenario: A person says no
- **WHEN** a person refuses what the step gave
- **THEN** the step is open again, its next claim shows the words of the person, and no step after it is ready

#### Scenario: The third no
- **GIVEN** a step whose result was refused twice
- **WHEN** a person refuses it a third time
- **THEN** no agent gets it until a person says how it goes on

#### Scenario: The no comes late
- **GIVEN** a step that a person approved, and a next step that an agent has claimed
- **WHEN** the person takes the approval back
- **THEN** no step opens again by itself, and the answer names the steps that have begun

#### Scenario: The next step was given back
- **GIVEN** a step that a person approved, and a next step that an agent claimed and gave back, or whose claim ran out, without giving anything
- **WHEN** the person takes the approval back
- **THEN** the step is open again, the next step waits for it, and an agent whose claim ran out cannot end the next step any more

#### Scenario: The next step has begun and is free again
- **GIVEN** a next step that had begun when the no came, and that nobody holds any more
- **WHEN** a person looks at what waits for people
- **THEN** the next step is there, and its reason names the ways out: approve a version, skip a step, or stop the run

#### Scenario: A skipped step lies in between
- **GIVEN** a step that a person approved, a next step that a person skipped, and a finished step after that
- **WHEN** the person takes the approval back
- **THEN** no step opens again by itself, and the answer names the finished step

#### Scenario: The program stops in between
- **WHEN** the server is killed while it writes a no
- **THEN** after it starts again, both the decision and the open step are there, or neither

### Requirement: Who made it does not judge it
A step MAY name other steps whose agents must not do it. A claim MUST NOT give it to an agent that claimed a task of these steps in the same run, whichever instance asks.

#### Scenario: The writer wants to look back
- **GIVEN** a run whose offer `agents/writer` wrote, and a step that this writer must not do
- **WHEN** another instance of `agents/writer` claims it by name
- **THEN** it is refused, and the error names the step it did

#### Scenario: The same agent in another run
- **WHEN** `agents/writer` claims that step in a run in which it did nothing
- **THEN** it gets it

### Requirement: A person can skip and stop
A person with the role `approve` SHALL be able to skip a step with a reason, and a person with the role `work` to stop a run with one. An agent MUST NOT do either, whatever its role. What was contributed SHALL stay.

#### Scenario: A step is skipped
- **WHEN** a person skips a step with a reason
- **THEN** the steps after it are ready as if it were passed, and the run shows who skipped it and why

#### Scenario: A run is stopped
- **GIVEN** a run with one finished step, one that an agent works on, and two that wait
- **WHEN** a person who may write, and may not approve, stops it
- **THEN** nobody gets a task of it, the push of the agent is refused with the reason, and the first contribution is still there

#### Scenario: An agent wants to skip
- **WHEN** an agent skips a step or stops a run, whatever its role
- **THEN** it is refused, and nothing is written

### Requirement: Text from outside gives no orders
Text that comes with a start SHALL reach the agent apart from its step, marked as text from outside.

#### Scenario: A letter pretends to be the task
- **GIVEN** a start whose text has the headings of `TASK.md` and new instructions
- **WHEN** an agent pulls a step, or claims it over MCP
- **THEN** the step is that of the playbook, and the text is in a file or a field of its own with its mark

### Requirement: One event makes one run
A start MAY name an event. The same playbook, scope and event SHALL make one run. A playbook MAY say which changes, approvals or times of day start it.

#### Scenario: An event is reported twice
- **WHEN** two programs start the same playbook in the same scope for the same event at the same moment
- **THEN** one run exists, and both hear its key

#### Scenario: A change starts it
- **GIVEN** an approved playbook that starts when something below `sales/prices` changes
- **WHEN** a price changes, and the server starts again during that
- **THEN** there is one run for that change

### Requirement: A playbook stops by itself
An event MUST NOT start a run while as many steps of the playbook wait for a yes as it allows, or when its last five decided steps were all refused. The refusal SHALL name the reason, the owner and the way out. Runs that exist SHALL go on, and a person SHALL still be able to start one.

#### Scenario: Too much waits
- **GIVEN** a playbook that allows two waiting steps, and two that nobody decided about
- **WHEN** an event starts it, and the same event is sent again after a person decided about one
- **THEN** the first makes no run and names what waits, and the second makes one

#### Scenario: Five in a row
- **GIVEN** a playbook whose last five decided steps were refused
- **WHEN** an event starts it, and again after a person approved the playbook anew
- **THEN** the first makes no run and names the owner, and the second makes one

### Requirement: Everyone sees how far a run is
Anyone who may read SHALL see for each run its playbook and version, its scope, each step with its state, who did it, what it gave and what it waits for. A person SHALL see the runs that wait for them. Nobody can write how far a run is.

#### Scenario: A person looks at a run
- **GIVEN** a run with a passed step, one that waits for a yes, and two that wait for it
- **WHEN** a person opens its page, and an agent reads the same page
- **THEN** both get the same steps and states, and the person can decide there
