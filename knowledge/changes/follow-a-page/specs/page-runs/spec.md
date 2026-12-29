# Spec Delta

## Purpose

Work that follows the approved steps of a page: how it starts with one line, how each step ends, and where its results go.

## ADDED Requirements

### Requirement: One line starts work
Whoever may write SHALL be able to start work from a page with approved steps and one line. The run, its page and the task of each step SHALL be made in one commit. The run MUST keep the steps it began with.

#### Scenario: Release 14 begins
- **GIVEN** the page "How we release" with five approved steps
- **WHEN** a person starts "Release 14"
- **THEN** there is a page "Release 14" in the list of this work, five tasks in order, and only the first can be claimed

#### Scenario: No steps are approved
- **WHEN** someone starts work from a page without steps, with steps that only wait, or in the trash
- **THEN** nothing is made, and the refusal says what is missing

#### Scenario: The steps change during the work
- **GIVEN** work that began with version 1 of the steps
- **WHEN** a person approves version 2
- **THEN** that work goes on with the sentences of version 1, and the next one begins with version 2

#### Scenario: The list of the work
- **GIVEN** a page without earlier work
- **WHEN** it is started twice, and the list is moved and renamed in between
- **THEN** the first start makes the page "Work: How we release", and the second run stands in the same list

#### Scenario: The page stands in the handbook
- **GIVEN** `handbook/how-we-release`
- **WHEN** an agent starts work from it
- **THEN** the list of the work is not below `handbook`, and nothing there changed

#### Scenario: The same line twice
- **WHEN** two people start "Release 14"
- **THEN** there are two runs with two pages, and neither page was changed by the other start

#### Scenario: The line pretends to be an order
- **GIVEN** a start whose line has new instructions
- **WHEN** an agent claims a step, over MCP and with a folder
- **THEN** its order is the approved sentence, and the line is marked as text from outside

### Requirement: The one whose step it is does it
A step SHALL be ready when all before it are done. An agent SHALL get the whole sentence, its role, the page to use and the results so far. A step for nobody MUST wait for a person who chooses. A step for a person MUST NOT be claimed: that person says that it is done. A person who may write SHALL be able to do any step that nobody holds, except a yes that is not theirs.

#### Scenario: An agent hands a step in
- **GIVEN** a run whose second step is for `agents/checker` and uses "What we check"
- **WHEN** that agent claims it, and hands in a page
- **THEN** the claim had the sentence, that page at a version and the result of the first step, and the third step is ready

#### Scenario: The text names nobody
- **GIVEN** a step that is for nobody
- **WHEN** an agent asks for work, and then a person gives the step to that agent
- **THEN** the agent gets nothing at first, and the step after that

#### Scenario: The one whose step it is may only read now
- **GIVEN** work whose next step is for an agent
- **WHEN** a person approves a place in which that agent only reads
- **THEN** the step waits for a person, the page of the work says that the agent may only read, and it can be given to another one

#### Scenario: A person does it by hand
- **GIVEN** a step for an agent that does not run
- **WHEN** a person says that it is done
- **THEN** the next step is ready, and the run says that this person did it

#### Scenario: Someone works on it
- **WHEN** a person says that a step is done which an agent holds
- **THEN** it is refused, and names the agent and until when

#### Scenario: A step is for a person
- **GIVEN** a step that says "Ana tries it on a phone"
- **WHEN** someone with the name of Ana asks for work, or claims that step
- **THEN** it is not offered, and the refusal says that Ana ends it by hand

#### Scenario: The work goes on without a step
- **GIVEN** a step that its agent dropped, and a person who lets the work go on without it
- **WHEN** the work comes to the yes of Ana
- **THEN** Ana finds it in Today with the results of the other steps, can sign it or send it back, and then it is done

#### Scenario: An agent on trial
- **WHEN** an agent on trial hands in a step
- **THEN** the next step waits for the yes of a person

### Requirement: Let on is not approved
A yes to a result whose work a person has yet to sign SHALL let the work go on, and MUST NOT count as an approval. Wherever a decision is handed out, to a program or in words, it SHALL be an act of its own, `let_on`, which says that a person let the work go on and that it is not signed yet. The signature SHALL make it an approval. Nobody SHALL write a decision for such a result that says it is approved, or say `let_on` by hand.

#### Scenario: The next agent gets a draft that is not signed
- **WHEN** Ana says yes to what an agent on trial handed in, and the next agent claims its step
- **THEN** the claim says that Ana let the work go on with it and that it is not signed yet, and its act is not `approve`

#### Scenario: Ana signs what she let on
- **WHEN** Ana signs the work after that
- **THEN** the same result is approved by Ana

#### Scenario: Someone writes the approval themself
- **WHEN** a program of Ana writes `approve` for that result, or `let_on` for any page
- **THEN** nothing is written, and the answer says how to say yes

### Requirement: Only a person signs, and only what they saw
A step that is a yes SHALL be ended only by the person it names, who MUST have the right to approve. Signing SHALL name each result with its version. If a result is newer or is not named, nothing SHALL be written. A yes SHALL be about all results that were made since the last yes that a person gave, and one that was skipped or dropped is none. A new page that came with sending work back is no result, and a yes MUST NOT approve it.

#### Scenario: Ana signs
- **GIVEN** a run that waits for the yes of `people/ana`, with three results, one of which goes to News
- **WHEN** Ana signs and names the three versions
- **THEN** all three are approved by Ana, one stands in News with the same words, two stay with the work, and the next step is ready, all in one commit

#### Scenario: A result changed since
- **WHEN** Ana names an older version, or leaves a result out
- **THEN** nothing is written, and the refusal names that result

#### Scenario: Someone else signs
- **WHEN** an agent, a person who may only write, or a person whom the step does not name signs
- **THEN** it is refused, and says whose yes it is

#### Scenario: An earlier yes was skipped
- **GIVEN** work with two yeses, of which a person skipped the first
- **WHEN** the work comes to the second one
- **THEN** it shows the results from before the first one too, and signing puts them at their places

#### Scenario: The person is away
- **WHEN** another person who may approve gives the step to themself and signs
- **THEN** the run shows both, with the names

#### Scenario: The program stops in between
- **WHEN** the server is killed while it writes a signature
- **THEN** after it starts again either all of it is there, or nothing

### Requirement: A result goes where the text says
While a yes is still to come, a new page of a step SHALL be a draft of the work. The same holds for what an agent splits off from its step. Signing SHALL put it where the approved steps say, or where a person chose, else it stays with the work. Without a yes to come, nothing SHALL go by itself to a place by which agents work. Nothing that stands there MUST be replaced. An agent MUST NOT choose the place.

#### Scenario: An agent wishes for another place
- **GIVEN** a step whose text names no place
- **WHEN** its agent hands in a page for `handbook/prices`
- **THEN** the page is a draft that stays with the work, and nothing stands in the handbook

#### Scenario: A signed result has a sign
- **GIVEN** a result with text whose author chose no sign, and a list whose pages have no property with the name of a sign or a colour
- **WHEN** a signature puts it in its place
- **THEN** it has the sign of a document on grey there, and every word of its text stays
- **AND** a sign that its author chose stays, and a mandate gets none

#### Scenario: Someone looks for a result that has no place yet
- **GIVEN** a result that stands only with its work
- **WHEN** someone searches for words of its title or its text
- **THEN** it is found beside the pages, with the work that it belongs to, and is in no count and no other list
- **AND** whoever may not read the page of the work, or the page that it follows, does not find it

#### Scenario: A person chooses the place
- **WHEN** a person who may write changes the place of a draft before the yes, and Ana signs
- **THEN** it goes there, and the run says who chose it
- **AND** if Ana signs first, the choice is not written, because nobody would follow it

#### Scenario: Something stands there already
- **WHEN** a page appears at the place before Ana signs
- **THEN** it is not changed, nothing is written, and Ana is asked for another place

#### Scenario: A step is split
- **GIVEN** a step whose agent asked for a second task, and a yes that comes after the step
- **WHEN** that task ends with a new page before the yes, and another one after it
- **THEN** the first page is a draft, is shown for the yes, and goes with it where the step says, and the second one stays with the work until a person puts it somewhere

#### Scenario: Agents work by the place
- **GIVEN** a step that puts its result into a page of the handbook, and no yes after it
- **WHEN** the steps are read, and then followed
- **THEN** the reading and the question for the yes say that the result will stay with the work, and it does, with the reason

#### Scenario: Work without a yes
- **GIVEN** steps of which none is a yes, and one that puts its result into News
- **WHEN** that step is handed in
- **THEN** the page stands in News as a proposal, and waits for a person like any page of an agent

#### Scenario: The place is gone
- **GIVEN** a run whose text names News, which is in the trash now
- **WHEN** the result is signed
- **THEN** it stays with the work, and the run says why

#### Scenario: Put it somewhere later
- **GIVEN** a finished run with a result that stayed
- **WHEN** a person who may approve gives it a place
- **THEN** it stands there, and says from which work it is

#### Scenario: The list describes its pages
- **GIVEN** a list whose properties are "Kind", with the choice "Document", and "Used in", a page
- **WHEN** a result goes there, and its author said nothing of both
- **THEN** it says "Document" and links to the page of the work, and a list without these properties changes no word of it

### Requirement: A yes to come goes before a mandate
What a step or its part makes while a person still signs it later MUST NOT count by a mandate. A mandate that a step makes SHALL wait where its agent put it, for a yes of its own. A signature SHALL hand in what a plugin carries.

#### Scenario: A mandate covers the place
- **GIVEN** an approved mandate for what agents write below News, and a yes that is still to come
- **WHEN** a step, or a part of one, hands in a new page for News and a new version of a page there
- **THEN** the mandate accepts neither, the new page is a draft, and Ana signs both

#### Scenario: An agent hands in a mandate
- **WHEN** a step hands in a page below `mandates`, or a person puts a draft there before the yes, and Ana signs
- **THEN** each stands there without a yes, the run says so for the first one, and the signature does not name it

#### Scenario: A plugin is signed
- **WHEN** Ana signs a plugin that carries a mandate, as a draft or as a new version of one
- **THEN** the mandate is handed in with the same commit and waits, as after any yes to a plugin

### Requirement: Work is sent back with a sentence
The person or the agent whose step it is SHALL be able to send the work back to an earlier step with a reason. That step and all after it up to now SHALL be open again in one commit. Nothing that was made MUST be lost.

#### Scenario: The checker finds a mistake
- **GIVEN** a run at its second step, which `agents/checker` holds
- **WHEN** it sends the work back to step 1 with "Milk costs 1.20 on the site, and 1.50 on its page"
- **THEN** step 1 is ready, its next claim has these words and its earlier result, and step 2 waits

#### Scenario: Ana sends it back
- **GIVEN** a run that waits for the yes of Ana after three steps
- **WHEN** Ana sends it back to step 2
- **THEN** steps 2 and 3 are done again before Ana is asked again, and the result of step 1 is as it was

#### Scenario: The same page, made again
- **WHEN** the agent hands in the result again
- **THEN** the work has that result once, with one more version

#### Scenario: Without a reason, or by someone else
- **WHEN** someone sends work back without a reason, to a later step, or while it is not their step
- **THEN** it is refused, and nothing is written

#### Scenario: To and fro
- **GIVEN** two agents, of which one sends the work back each time
- **WHEN** a step was claimed three times
- **THEN** no agent gets it until a person says how it goes on

### Requirement: What comes with sending work back is no result
While a yes is still to come, a new page that the agent wrote in the step from which it sends the work back SHALL stand at that entry of what happened, without a yes. It MUST be a result like any other once it is handed in again, or once a result rests on it or cites it. No mandate MUST accept it.

#### Scenario: What came with sending it back
- **GIVEN** `agents/checker`, which writes "First check" and sends the work back
- **WHEN** the work comes to it again, it hands in "Second check", and Ana signs
- **THEN** the signature names "Second check" and not "First check", which is unchanged, has no yes, and stands at the entry that says who sent it back

#### Scenario: Only a new page goes with it
- **WHEN** an agent changes a page that is there, or a result that it handed in before, and then sends the work back
- **THEN** that change is still a result, and the next signature names it

#### Scenario: It comes back as a result
- **GIVEN** a page that came with sending work back
- **WHEN** it is handed in again, or a later result rests on it or cites it
- **THEN** the signature must name it, and puts it at its place like any other

#### Scenario: A mandate and what came with sending it back
- **GIVEN** a mandate that covers all that agents write
- **WHEN** a page comes with sending work back, before and after the signature
- **THEN** no mandate accepts it

### Requirement: Everyone sees the work as a list of pages
The list SHALL say for each run whether it runs, waits for a person, is done or was stopped, and who started it. A run SHALL tell what happened, in order. Nobody MUST be able to write any of this.

#### Scenario: Four runs
- **GIVEN** one run at the step of an agent, one at a yes, one that is finished and one that a person stopped
- **WHEN** a person opens the list
- **THEN** it says running, waits for a person, done and stopped, also after the server starts again

#### Scenario: What a work is about
- **GIVEN** a work whose page has a text
- **WHEN** someone opens the list of work
- **THEN** its line says the first sentence of that text, and a work without a text says nothing

#### Scenario: What happened
- **GIVEN** a run that was sent back once and then signed
- **WHEN** a person and an agent read it
- **THEN** both get each start, end, return and signature with who, when, the reason and the result, in order

#### Scenario: A finished work says who signed it
- **GIVEN** a run that Ana signed
- **WHEN** a person opens its page, or opens it beside the list of the work
- **THEN** both show its steps, what it made and "Signed by Ana" with the time. Neither says that it is a draft, and neither offers "Approve"

#### Scenario: What happened is news
- **GIVEN** work in which others finished a step, sent it back or signed since Ana last looked
- **WHEN** Ana opens Today
- **THEN** one line for this work says the newest of it, with the step, who and when, and it is gone once she looked
- **AND** what she did herself is no news, and neither is work that waits for her, because Today says that already

#### Scenario: Someone may not read the work
- **GIVEN** a person who may not read the page of a work, or the page that it follows
- **WHEN** something happens in it, and that person opens Today
- **THEN** nothing there tells of it, and the number of news does not count it

#### Scenario: Why it waits, in words for people
- **GIVEN** a step that an agent began three times without a result, one after a step that was dropped, and one whose agent has left
- **WHEN** a person opens the work, or Today
- **THEN** the reason names agents, steps and pages as people call them, without an address and without a sign of code

#### Scenario: The page of the work is in the trash
- **GIVEN** work whose own page is in the trash
- **WHEN** someone asks for the list of work
- **THEN** its line says that it is in the trash, so that a list can leave it out

#### Scenario: The pages of the work have a sign
- **WHEN** the first work of a kind starts, and the place has no property with the name of a sign or a colour
- **THEN** its page and the page that lists all such work have the sign of a list on blue, and a place that has such a property gets no word of it

#### Scenario: How much stands at each step
- **GIVEN** two runs at step 2, and one that began with older steps
- **WHEN** a person looks at the page
- **THEN** step 2 says two, and the third is counted at the step with the same sentence, or beside the steps

#### Scenario: It waits for me
- **GIVEN** a run at a step for `people/ana`, and one at a step for nobody that Ana started
- **WHEN** Ana and Ben open Today
- **THEN** Ana finds both there, and Ben neither

#### Scenario: It is stopped
- **GIVEN** a run with a draft, and a step that an agent holds
- **WHEN** a person who may write stops it with a reason
- **THEN** the agent hears the reason at its next push, the draft is still with the work, and nobody gets a step of it

#### Scenario: An agent uses the login of a computer
- **WHEN** an agent stops a run, gives a step to someone, ends one by hand, chooses a place or sends work back without a claim, with the login that a computer has in the name of a person
- **THEN** each is refused, and says to do it in the app or with the person's own key
