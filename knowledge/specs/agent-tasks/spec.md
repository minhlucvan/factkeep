# agent-tasks Specification

## Purpose

Tasks that agents and people ask for, claim, finish and follow, so that a team can work at the same time without losing or repeating anything.

## Requirements

### Requirement: One instance holds a task
A task SHALL be claimed by at most one instance at a time, in every store and from any number of programs. Without a named task, the claim SHALL give the oldest task that is ready and that this caller may do. Tasks of one request SHALL be claimed and listed in the order asked.

#### Scenario: Many instances want one task
- **GIVEN** one open task
- **WHEN** 50 instances claim at the same moment
- **THEN** one gets it, and the others hear that nothing is ready

#### Scenario: Many instances share the work
- **WHEN** 20 instances claim and finish 100 tasks at the same time
- **THEN** each task is finished once

#### Scenario: A named task is taken
- **WHEN** someone claims a task by name that another instance holds
- **THEN** the refusal says who holds it and until when

#### Scenario: A task is for another agent
- **GIVEN** a task for one agent, and a younger one for anyone
- **WHEN** another agent claims
- **THEN** it gets the younger one, and cannot claim the first by name

#### Scenario: Twelve months in one request
- **WHEN** one request asks for a task for each month, in the order of the year
- **THEN** they are claimed in that order, and the inbox, the outbox, the board and the chain show them in it

### Requirement: A claim ends by itself
A claim SHALL end at its time. Whoever holds it MUST name it in every change. If another instance took over, a late change MUST be refused and nothing of it written. So MUST a late change to a task that a person has dropped, or that a brake has stopped since. A claim that would end much later than any claim can SHALL count as ended.

#### Scenario: An instance stops in the middle
- **GIVEN** a claim that ended and a second instance that then claimed the task
- **WHEN** the first instance pushes late
- **THEN** it is refused, nothing it sent is stored, and the second one can finish

#### Scenario: Programs are killed
- **GIVEN** several programs that work through chains of tasks in one file
- **WHEN** some of them are killed while they hold a task, and their claims end
- **THEN** every task is finished once, and no change to a shared fact is lost

#### Scenario: Nobody took over
- **GIVEN** a claim that ended a moment ago, and nobody else who claimed the task
- **WHEN** its instance pushes
- **THEN** the work is accepted

#### Scenario: A claim is renewed
- **WHEN** an instance renews its claim before the end
- **THEN** nobody else can claim the task after the old end, and the older claim is refused

#### Scenario: A person drops a task that someone works on
- **WHEN** a person drops a claimed task, and its instance then pushes
- **THEN** the push is refused with the reason, and the lock of the task is free

#### Scenario: The third claim ended
- **GIVEN** a third claim without a result whose time is over
- **WHEN** its instance pushes or renews
- **THEN** it is refused, because the task waits for a person

#### Scenario: The clock was wrong
- **GIVEN** a claim that was made while the clock was a year ahead
- **WHEN** the clock is right again
- **THEN** someone else can claim the task

### Requirement: Tasks come after others
A task SHALL be ready only when every task it comes after is done. The claim SHALL then hold the exact version of each input, and the outputs of the tasks before it.

#### Scenario: A sequence
- **GIVEN** a task that comes after another
- **WHEN** the first is done and gave an artifact
- **THEN** the second is ready, and its claim names that artifact at its exact version

#### Scenario: A fan-out
- **WHEN** 199 tasks are asked for together with one that comes after all of them
- **THEN** the last one is ready only when all 199 are done, and gets all their outputs

#### Scenario: Tasks wait for each other
- **WHEN** a request holds tasks that come after each other in a circle
- **THEN** it is refused, the circle is named, and no task is made

#### Scenario: A task before it was dropped
- **WHEN** a task is dropped that another comes after
- **THEN** the other one waits for a person, who can let it go on without the first

#### Scenario: The input moves before the next claim
- **GIVEN** a claim that took the newest version of an input and ended without a result
- **WHEN** the input gets a new version and someone else claims the task
- **THEN** the new claim holds the new version, and an input whose version was given stays

### Requirement: The same reason makes one task
Two requests with the same reason SHALL make one task. Whoever asks again SHALL hear which tasks existed, and how far they are.

#### Scenario: The same reason comes twice
- **WHEN** many instances ask for a task with the same reason at the same moment
- **THEN** one task exists, and each of them hears its key

#### Scenario: The reason is known
- **GIVEN** a dropped task with a reason
- **WHEN** someone asks again with that reason, and for a second task after it
- **THEN** it is refused, because the first was dropped, and asking only for the first names it as existing

### Requirement: A lock keeps others out
Two tasks that lock the same key MUST NOT be claimed at the same time. While a task holds a lock on a key, nobody else MUST write to that key, by any way.

#### Scenario: Two tasks lock one key
- **GIVEN** two ready tasks with the same lock
- **WHEN** two instances claim at the same moment
- **THEN** one gets a task, and the other one only after the first is finished or its claim has ended

#### Scenario: Someone else had the lock meanwhile
- **GIVEN** an instance whose claim ended, and another task that locked the same key since
- **WHEN** the first instance pushes
- **THEN** it is refused

#### Scenario: Someone writes past a lock
- **GIVEN** a claimed task that locks an artifact
- **WHEN** another task, or someone without a task, pushes or writes to it
- **THEN** it is refused, the task that holds the lock is named, and nothing is written

#### Scenario: Someone changes a fact without the team
- **GIVEN** a claimed task that locks a fact
- **WHEN** someone changes that fact with the command line, or takes the lock at the same moment as they do
- **THEN** the change is refused with the name of the task, and nothing is written

#### Scenario: Someone guesses the version of a lock
- **WHEN** a plain write names the version that it expects of a lock
- **THEN** it is refused, because only the team checks locks

### Requirement: Brakes stop work that runs on
After three claims without a result, a task SHALL wait for a person. A task made by a task SHALL be one deeper, to a depth of at most 10. One task SHALL ask for at most 200 others. A task that an agent asks for without naming its origin SHALL be one deeper than the deepest task that the same instance has worked on within 24 hours, however that ended. It MUST NOT name a parent, because that would be a guess. One agent SHALL have at most 1,000 unfinished tasks that it asked for.

#### Scenario: A task fails three times
- **WHEN** three claims of a task end without a result
- **THEN** nobody can claim it until a person answers

#### Scenario: Tasks make tasks
- **WHEN** a task at depth 10 asks for another, or a task asks for more than 200 in all
- **THEN** it is refused, and says that a person must decide

#### Scenario: An agent hides where a task comes from
- **WHEN** an agent that holds a task asks for another without naming the one it holds
- **THEN** it is refused

#### Scenario: An agent finishes first and then asks
- **WHEN** an agent finishes a task, then asks for the next without naming the one before, again and again
- **THEN** it is refused at the same depth as if it had named them

#### Scenario: An agent asks for very many tasks
- **GIVEN** an agent with 1,000 unfinished tasks that it asked for
- **WHEN** it asks for one more, and a person does too
- **THEN** the agent is refused and the person is not

#### Scenario: An agent drops its task and then asks
- **WHEN** an instance drops a task or gives it back, then asks for the next without naming the one before, again and again
- **THEN** it is refused at the same depth as if it had named them, also by a program that has just started

#### Scenario: Another instance asks
- **GIVEN** an instance that works on a task at depth 10
- **WHEN** another instance of the same agent asks for a task of its own
- **THEN** it gets one at depth 0, which names no parent

#### Scenario: A program that has just started counts too
- **GIVEN** an agent with 1,000 unfinished tasks, and a program that has just started
- **WHEN** the agent asks it for more and names its claim
- **THEN** it is refused

### Requirement: A push is all or nothing
A push SHALL write artifacts, facts, the state of the task and new tasks in one commit, or nothing. It SHALL hold at most 1,000 changes. It MUST NOT end a task that gave nothing and asked for nothing, unless a note says why.

#### Scenario: Two artifacts moved
- **GIVEN** a push with three artifacts, of which two got a new version since they were read
- **WHEN** it is sent
- **THEN** it is refused, both are named with their versions, and nothing is written

#### Scenario: Work leads back to its sources
- **WHEN** a task with an input is finished with an artifact
- **THEN** the artifact rests on the claimed version of the input, names the task, and is stale as soon as the input moves

#### Scenario: A push ends a task and asks for the next
- **WHEN** a push holds an artifact, a fact that rests on it, the end of the task and a new task
- **THEN** all are in one commit, and the new task names the old one as the one that asked

#### Scenario: Bytes are missing
- **WHEN** an artifact names a file that was not sent
- **THEN** the push is refused and nothing is written

#### Scenario: A task ends with nothing
- **WHEN** a push ends a task that has no result, no new task and no note
- **THEN** it is refused, and with a note it is accepted

#### Scenario: A push has too many changes
- **WHEN** a push holds 1,001 facts and artifacts
- **THEN** it is refused before any work, and the error names the limit

### Requirement: Rights are checked for every way in
Reading SHALL need the role `read`, working `work`, and answering `approve`. A name below `agents/` MUST NOT get more than `work`. What is written with less than `approve` MUST be a proposal.

#### Scenario: An agent claims to be more
- **WHEN** a caller with an agent's name and the role `approve` or `manage` answers for a task
- **THEN** it is refused

#### Scenario: A reader writes
- **WHEN** a caller with the role `read` claims, asks for a task or pushes
- **THEN** it is refused

#### Scenario: An agent changes an accepted fact
- **WHEN** an agent pushes a new value, or only another status, for a supported fact
- **THEN** the new version is proposed, and the accepted one stays in the history

#### Scenario: A push reaches for what is not its own
- **WHEN** a push names a key below `sys/`
- **THEN** it is refused

#### Scenario: A name says only what someone is
- **WHEN** a caller is named exactly `agents` or `people`
- **THEN** it is refused, and told to use a name below it

### Requirement: A person answers for a task that waits
An instance SHALL be able to end its claim with a question. Only a person with the role `approve` can let the task go on, or drop it.

#### Scenario: An agent asks a person
- **WHEN** an agent asks a question about its task, and a person answers
- **THEN** nobody can claim it in between, and the next claim shows the question and the answer

#### Scenario: An agent gives up
- **WHEN** an agent gives a task back with a note, or drops it
- **THEN** another one can claim it and reads the note, or nobody can claim it again

### Requirement: Everyone sees where the work stands
A caller SHALL see its inbox and outbox, each task with its versions and its whole chain, where an artifact comes from, every task by how far it is, and what changed after a commit. What another program wrote SHALL be in the next answer.

#### Scenario: An agent looks at its inbox and outbox
- **GIVEN** an agent that holds one task, could claim another, asked for a third, and made an artifact
- **WHEN** it asks for its inbox and its outbox
- **THEN** each of the four is where it belongs, and no other agent's work is

#### Scenario: Someone follows a task
- **GIVEN** a chain of tasks
- **WHEN** someone asks for the one in the middle
- **THEN** they see its versions with who wrote them, every task above it and every task below it

#### Scenario: The board has many tasks
- **WHEN** someone reads the board page by page
- **THEN** each task is on one page, and the counts are of all tasks

#### Scenario: Someone watches
- **WHEN** someone asks what changed since the commit they saw last
- **THEN** they get what is new once, with who wrote it

#### Scenario: Another program works on the same store
- **GIVEN** two programs with the same SQLite file
- **WHEN** one adds, claims or finishes a task
- **THEN** the next answer of the other shows it

#### Scenario: A person looks at the inbox
- **GIVEN** a task with a question, an artifact and a fact that are proposed
- **WHEN** a person who may approve asks for the inbox
- **THEN** it counts each kind and names the first ones, and an agent is not shown this

#### Scenario: The board shows who asked
- **GIVEN** tasks that several people and agents asked for
- **WHEN** someone asks the board for one of them, and for the names
- **THEN** it gives only the tasks of that one, each name with its unfinished tasks, and the commit it was read at

#### Scenario: Someone asks where an artifact comes from
- **WHEN** someone asks for the origin of an artifact with versions from two tasks
- **THEN** each version comes with its task, its inputs, and the version of the agent that worked

### Requirement: One bad task stops nobody
A task that cannot be started SHALL wait for a person with the reason, and MUST NOT keep anyone from the others. Something in the place of the tasks that is no task SHALL be left out.

#### Scenario: An input cannot be read
- **GIVEN** the oldest task, with an input that nobody can read, and a younger one
- **WHEN** an agent claims without a name
- **THEN** it gets the younger one, the board shows the older one as waiting with the reason, and a person can drop it

#### Scenario: Something else is in the place of a task
- **GIVEN** a task whose newest version is no task
- **WHEN** someone claims, and looks at the board
- **THEN** both work as if it were not there

#### Scenario: A task before it cannot be read
- **GIVEN** a task that comes after one that nobody can read
- **WHEN** a person answers for it
- **THEN** it is refused as with an input, and it still comes after the first one

### Requirement: A request has limits
A title SHALL be at most 200 characters. A goal, a note, a question, an answer and a reason SHALL be at most 20,000 each. A task SHALL have at most 100 inputs, 50 locks and 200 tasks before it. The refusal SHALL say what to do instead, and MUST come before any work on the request.

#### Scenario: A request is too large
- **WHEN** someone asks for a task with a text or a list over its limit, or for 20,000 tasks
- **THEN** it is refused at once, the error names the limit, and nothing is written

### Requirement: An approval is its own act
Only a decision of a person about one exact version SHALL approve it. The status of an artifact, or who pushed it, MUST NOT count. Each version SHALL have its own decision, and claims, the inbox, the outbox and the review app SHALL give the same answer. A decision SHALL need the role `approve`, and a comment `work`. A refusal MUST have words, or an open comment of the same person on that version. A review MAY name facts that must not have moved.

#### Scenario: An agent changes itself
- **GIVEN** an agent whose version 1 a person approved
- **WHEN** it pushes version 2 and claims a task
- **THEN** the claim names version 1, and version 2 waits for approval

#### Scenario: A person takes an approval back
- **GIVEN** an agent with two approved versions
- **WHEN** a person refuses the second, or marks the same content as wrong
- **THEN** the next claim names the first, and after both are taken back no claim is given

#### Scenario: An agent was never approved
- **GIVEN** an agent with a proposed version, or one that a person pushed but did not approve
- **WHEN** it claims a task
- **THEN** it gets the task, and the claim names no version of the agent

#### Scenario: An agent decides
- **WHEN** a caller with an agent's name approves or refuses, whatever its role
- **THEN** it is refused, and a comment from it is stored under its name

#### Scenario: A person refuses with an open comment
- **GIVEN** a version, and an open comment on it by the same person
- **WHEN** that person refuses it without words
- **THEN** it is refused, and without such a comment the refusal is not accepted

#### Scenario: A person settles what was said
- **WHEN** a person who may approve settles a comment
- **THEN** it gets a version that is superseded, with the same words if a person wrote it, and none of them if an agent did

#### Scenario: A source moves before the decision
- **GIVEN** a review that names a source at the version that was read
- **WHEN** the source gets a new version before the review is written
- **THEN** the review is refused, the source is named with both versions, and nothing is written

#### Scenario: A person decides about an older version later
- **GIVEN** an agent whose newest version a person approved or refused
- **WHEN** a person then decides about an older version
- **THEN** the newest one does not wait again in any inbox or outbox, and the next version does

### Requirement: Plain writes follow the same rules
A write that is no push SHALL be checked for its role, its files and the locks in one place, for every way in.

#### Scenario: Someone writes without the team
- **WHEN** someone with `work` writes an accepted fact, a task, a lock or a review as a plain fact
- **THEN** it is refused, and a proposal is stored under the name of its key

### Requirement: An instance without a chosen name hides nothing
Where a caller did not choose the name of its instance, the depth SHALL follow the deepest task that any instance of that agent has worked on within 24 hours. A caller MUST count as one that did not choose, unless it is said that it did. This SHALL hold for a push with next tasks and no claim too. A refusal for this reason MUST say how to give the instance a name.

#### Scenario: An agent gets a new instance each time
- **GIVEN** an agent that did not choose the name of its instance, and has another one for each claim
- **WHEN** it finishes a task, then asks for the next without naming the one before, again and again
- **THEN** it is refused at the same depth as if it had named them, also by a program that has just started

#### Scenario: Nothing is said about the instance
- **WHEN** a caller is described without saying whether it chose the name of its instance
- **THEN** it counts as one that did not

#### Scenario: A push asks for tasks without a claim
- **GIVEN** an agent that did not choose the name of its instance, and finished a task at depth 10 in another one
- **WHEN** it pushes next tasks without naming a claim
- **THEN** it is refused, and the message says how a program with work of its own can go on

### Requirement: A task has a place
A task SHALL be able to name a scope. A task that comes from the work of another SHALL get its scope, unless it names one. A scope below `sys` MUST be refused. A task without a scope SHALL work as if there were none.

#### Scenario: Work is divided
- **GIVEN** a claimed task with the scope `prices`
- **WHEN** its agent asks for three tasks: one without a scope, one for `prices/energy` and one for `reports`
- **THEN** the first has the scope `prices`, and the others have what they name

#### Scenario: A scope is not for tasks
- **WHEN** someone asks for a task with the scope `sys/reviews`
- **THEN** it is refused before anything is written

#### Scenario: The board shows one scope
- **WHEN** someone asks the board for the scope `prices`
- **THEN** it gives the tasks of `prices` and of all below it, and not those of `prices-old`

### Requirement: A claim brings what applies
A claim SHALL name the pages `how-we-work` of the workspace, of each scope above the task's, and of its own, in this order. Of each it SHALL give the newest approved version, or if none is approved the newest one, marked as not approved. A version that a person refused MUST NOT be given. The task SHALL keep these versions. A result MUST NOT become stale because a page changed.

#### Scenario: Rules come from above
- **GIVEN** approved pages for the workspace and for `prices`, and a page for `prices/energy` that an agent proposed
- **WHEN** an agent claims a task with the scope `prices/energy`
- **THEN** it gets the three in this order, and only the last is marked as not approved

#### Scenario: A page has a newer proposal
- **GIVEN** a page whose version 1 is approved and whose version 2 is proposed
- **WHEN** an agent claims a task in its scope
- **THEN** it gets version 1

#### Scenario: A page changes after the work
- **GIVEN** a finished task and its approved result
- **WHEN** a page that applied gets a new approved version
- **THEN** the result is not stale, and the task still names the version that applied

#### Scenario: A page cannot be read
- **WHEN** an agent claims a task whose page cannot be read
- **THEN** it is refused with the reason, and the agent gets another task if it named none

#### Scenario: A person refuses a page
- **GIVEN** a page whose versions 1 and 2 are proposals
- **WHEN** a person refuses version 2, and then version 1 too
- **THEN** a claim after the first refusal gets version 1, and one after the second gets no page

### Requirement: Work stays in its scope
While an agent holds a task with a scope, what it writes SHALL be in that scope. The refusal MUST name the key and the scope, say how to ask for a task in another one, and write nothing.

#### Scenario: A push reaches outside
- **GIVEN** a claimed task with the scope `prices`
- **WHEN** its agent pushes `prices/energy` and `reports/may` together
- **THEN** nothing is written, and the error names `reports/may`, `prices` and the way out

#### Scenario: An agent leaves out its claim
- **GIVEN** an instance that holds a task with the scope `prices`
- **WHEN** it writes `reports/may` without naming the claim, by a push or as a plain fact
- **THEN** it is refused in the same way

#### Scenario: An instance holds two tasks
- **GIVEN** an instance that holds a task for `prices` and one for `reports`
- **WHEN** it writes a fact in each without naming a claim
- **THEN** both are written

#### Scenario: Another instance is free
- **GIVEN** an instance that holds a task with a scope, and another instance of the same agent that holds none
- **WHEN** the other one writes elsewhere
- **THEN** it is written, as a proposal

#### Scenario: Work is handed to another scope
- **GIVEN** a claimed task with the scope `prices`
- **WHEN** its agent pushes a result and a new task for `reports` together
- **THEN** both are written in one commit

### Requirement: A task is no way out of a scope
An agent that chose no name for its instance, and holds a task with a scope, MUST name its claim or a scope when it asks for a task. While an agent holds a task with a scope, it MUST NOT be able to claim a task that it asked for from that one and that lies outside. Its inbox SHALL leave such a task out.

#### Scenario: An agent asks without its claim
- **GIVEN** an agent that chose no name and holds a task with the scope `prices`
- **WHEN** it asks for a task and names neither its claim nor a scope
- **THEN** nothing is written, and the error says to name the claim or a scope

#### Scenario: An agent hands work to itself
- **GIVEN** an agent that holds a task for `prices/energy` and asked from it for one for `prices`
- **WHEN** it claims the new task, by name or as the oldest
- **THEN** it does not get it, and learns which task to finish first

#### Scenario: The work was handed over
- **GIVEN** the same two tasks
- **WHEN** another agent claims the new one, or the same agent does after its first task is over
- **THEN** it gets it
