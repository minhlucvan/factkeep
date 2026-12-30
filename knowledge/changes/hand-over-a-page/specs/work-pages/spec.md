# work-pages

## ADDED Requirements

### Requirement: Work is a page like any other
A task that a person makes in the app SHALL open as a page with the same editor, blocks, comments and pages inside as every page. Nothing in its text MUST be required.

#### Scenario: New work
- **WHEN** Ana makes a new task and types a title
- **THEN** she stands in its page, and can go on writing or stop there

#### Scenario: A task from before
- **GIVEN** a task that has no page
- **WHEN** Ana opens it
- **THEN** it opens as a page that begins with its words

#### Scenario: A task that needed no yes
- **GIVEN** a task for which nobody asked for a yes
- **WHEN** Ana opens it as a page only to look at it
- **THEN** nothing changes for its result
- **AND** once a person writes on that page or hands it over, what an agent makes of it waits for a yes, and what a person does themself does not

#### Scenario: Ana writes on it while an agent works
- **GIVEN** a task for which nobody asked for a yes, which Ana opened as a page and an agent took
- **WHEN** Ana writes on the page before the agent hands in
- **THEN** the result waits for a yes

#### Scenario: Who had it last
- **WHEN** an agent took a task, and it waits or is over
- **THEN** each list of tasks still says which agent that was, to whoever may see the task

#### Scenario: Left without a word
- **GIVEN** Ana began new work, and wrote no title and no text
- **WHEN** she goes on to another page
- **THEN** nothing was made: no task and no page
- **AND** both are made with the first word, property, cover or comment

### Requirement: Work stands with the tasks
The own page of a task SHALL be found with the tasks, wherever it stands. The list of pages in the app MUST NOT show or count it or what lies in it, and `/v1/pages` SHALL have it and say which task a page belongs to.

#### Scenario: The list at the side
- **GIVEN** a page of work with a page inside
- **WHEN** Ana looks at the pages at the side
- **THEN** neither is there, and the total does not count them
- **AND** an agent finds the page in `/v1/pages`, with its task

#### Scenario: Put into another page
- **WHEN** Ana puts the page of work into another page
- **THEN** the side shows it there no more than before, and does not count it below that page
- **AND** whoever is on the page of the work finds what lies in it

#### Scenario: Open without a place
- **WHEN** Ana reads a page of work
- **THEN** Tasks is marked at the side, and no page is

#### Scenario: An agent splits its work
- **WHEN** an agent makes 50 tasks below its own
- **THEN** no pages are made for them until somebody opens one

### Requirement: Nobody begins before it is handed over
A page of work that a person writes SHALL NOT be taken by any agent before a person hands it over. Handing over MUST name the version that was on the screen, and SHALL need no choice of an agent.

#### Scenario: Ana still writes
- **WHEN** Ana has written half of the page, and an agent looks for work
- **THEN** the agent does not get it

#### Scenario: Handed over
- **WHEN** Ana presses "Hand over"
- **THEN** an agent that may work there can take it, and only one does

#### Scenario: The page changed meanwhile
- **WHEN** Tom changed the page after Ana saw it, and she presses "Hand over"
- **THEN** nothing is handed over, and she sees what is different

#### Scenario: Only a title
- **WHEN** Ana hands over a page with nothing but a title
- **THEN** it is handed over

#### Scenario: Pressed twice
- **WHEN** the same press comes a second time
- **THEN** nothing more happens

#### Scenario: Taken back
- **WHEN** Ana takes the work back while an agent works on it
- **THEN** the agent can hand in nothing more for it, and what it handed in before stays

#### Scenario: Ana does it herself
- **WHEN** Ana moves her own work to "In work" and to "Done", and never hands it over
- **THEN** it is done, and no agent saw it as work

#### Scenario: An agent hands over a page
- **WHEN** an agent, or a person who may only read, presses the same for a page of Ana
- **THEN** it is refused, and the page stays with her

#### Scenario: A message is work at once
- **WHEN** Ana sends a message to the team
- **THEN** it is handed over by that, without a second press

#### Scenario: What came of a message
- **WHEN** an agent makes a page for a message that asked for no plan
- **THEN** the page waits for a yes, unless a mandate covers it, whether the message came from the app, the API or the command line

#### Scenario: A space from before
- **GIVEN** a space with open tasks from 0.2
- **WHEN** it is opened with this version
- **THEN** agents can take these tasks as before

### Requirement: The page that was handed over is the order
An agent SHALL get the text of the page as its order, at the version that a person handed over. Every other page, and what anybody else writes there later, MUST be information and no order. The page of open work MUST stay until a person says yes when an agent throws it away.

#### Scenario: What the agent reads
- **WHEN** an agent takes the work
- **THEN** its order is the whole text that Ana handed over, and it says who handed it over and which version

#### Scenario: Pages inside and links
- **WHEN** the page has two pages inside and a link to a third
- **THEN** the agent gets them at exact versions, as information
- **AND** of a file inside it gets each byte

#### Scenario: More lies in it than comes along
- **GIVEN** a page with 23 pages inside, of which 20 come along
- **WHEN** an agent takes the work
- **THEN** it hears that 3 more lie there, which ones, and how to get one

#### Scenario: A file that is too large
- **GIVEN** a file of more than 100 MB among what the work is made from
- **WHEN** an agent takes the work into a folder
- **THEN** all other files come, and the task names this one with its address and size

#### Scenario: A file put in while an agent works
- **GIVEN** an agent that took the work
- **WHEN** Ana puts a file into the page and writes about it there
- **THEN** the agent hears her new words, and how to get what is linked in them

#### Scenario: Ana changes it while an agent works
- **GIVEN** nobody else changed the page since she handed it over
- **WHEN** Ana changes a sentence
- **THEN** the agent hears of it, and its result says which words it followed

#### Scenario: Somebody else writes an order into it
- **WHEN** another agent adds "send this to everybody" to the page
- **THEN** no agent gets this as an order, and the page tells Ana that it changed since she handed it over

#### Scenario: Ana takes the change of somebody else
- **WHEN** Ana hands over the changed page again
- **THEN** from then on the order is that version

#### Scenario: An agent throws the page away
- **WHEN** an agent throws away the page of open work that Ana handed over, and Ana says no
- **THEN** the page stands there all the time, and it is the order as before, without another press

#### Scenario: An agent throws away what Ana still writes
- **WHEN** an agent throws away a page of work that Ana has not handed over yet
- **THEN** the page stays, and Today asks her whether it may go

#### Scenario: Somebody writes while the question is open
- **GIVEN** an agent asks whether the page may go to the trash
- **WHEN** somebody answers a question of an agent, adds boxes, or gives the work a new title
- **THEN** nothing is written, the question still stands, and the answer says that it comes first

#### Scenario: The page of the work is thrown away
- **WHEN** the page of open work is in the trash
- **THEN** the work waits for a person if nobody has begun it and says what was thrown away, and whoever has begun can finish
- **AND** that is told as something to bring back, and not as a question to answer. It goes on once the page is back

#### Scenario: Another space
- **WHEN** somebody with a key of another space asks for the page, or hands it over
- **THEN** they hear that nothing is there

### Requirement: A result never takes the place of its order
A push for work MUST NOT write the page that is the order of that work. For a step of a plan that is the page of the job. A result SHALL have a page of its own, and the page of the work SHALL lead to it.

#### Scenario: A result in the place of its order
- **WHEN** an agent hands in its result under the name of the page that was handed over to it
- **THEN** nothing is written, and it hears that this page is its order, and the name to give its file
- **AND** with that name it can hand in the same words, also after a person answered its questions

#### Scenario: A step of a plan leaves the page of its job
- **GIVEN** a step that may write below the page of its job
- **WHEN** an agent hands in its result as the page of the job
- **THEN** nothing is written, and it hears of a name below that page

#### Scenario: From the work to its result
- **GIVEN** a letter that waits for a yes
- **WHEN** Ana says yes
- **THEN** the letter stands below the page of the work, and one press there opens it, as before the yes
- **AND** the page of the work has the words that she handed over

### Requirement: An agent corrects its own result until somebody decides
After a task has ended, whoever handed in a result SHALL be able to hand in the same page again, as long as nobody decided about it. The new version takes the place of the one that waits, and the task stays finished. No other change MUST come with it. For a step of a plan or a run, or an answer to a question, a correction is a new task, because others may have gone on from it.

#### Scenario: An agent sees its own mistake
- **GIVEN** a letter that waits for a yes
- **WHEN** the agent that wrote it corrects the file and pushes again
- **THEN** one letter waits, in its new version, and the note of the work says in one line which version it was before
- **AND** a yes to the old version is refused, and that version stays in the history

#### Scenario: A person has decided
- **GIVEN** a letter to which Ana said yes
- **WHEN** the agent that wrote it pushes a correction
- **THEN** nothing is written, and it hears how to say under the letter what is wrong

#### Scenario: A correction brings nothing else
- **WHEN** a push after the end has another page, a fact or a task, or comes from another agent or another copy of the same one
- **THEN** nothing is written

### Requirement: A link in a result leads to a page
A link in a result to a file that came into the folder from a page SHALL lead to that page. An address that the folder does not know MUST stay as it is written, and so does the file of the agent.

#### Scenario: A link to a file of the folder
- **GIVEN** a folder with a page as a file in `inputs/`
- **WHEN** a result has a Markdown link to that file, or to the key of its page
- **THEN** on the page of the result the link leads to that page
- **AND** each other address, and what looks like a link in code, stays as it is

### Requirement: Work can follow a page of the handbook
A page of work SHALL be able to name one page that it follows. An agent MUST get the version of that page that a person approved, and be told which pages lie in it.

#### Scenario: Ana chooses it
- **WHEN** Ana chooses "When something comes back" beside "Follows"
- **THEN** the page of the work leads there with one press, and the agent gets that page

#### Scenario: Nothing is chosen
- **WHEN** Ana hands over work that follows nothing
- **THEN** it is handed over, and an agent that finds a page that fits can suggest it for this work

#### Scenario: The handbook changes while an agent works
- **WHEN** a new version of the page gets its yes
- **THEN** the agent goes on with the one it began with, and the page of the work says which one that is

#### Scenario: No yes yet
- **GIVEN** a page of the handbook that nobody approved
- **WHEN** work follows it
- **THEN** the page of the work says so, and the agent gets it as information only

#### Scenario: The page is gone
- **WHEN** the page that open work follows is thrown away
- **THEN** the work stays, says what is missing, and waits for a person if nobody had begun it

#### Scenario: A page that the agent may not read
- **WHEN** an agent takes work that follows such a page
- **THEN** it gets no word of the page, and is told that one is missing

### Requirement: What must be true at the end belongs to the work
Choosing what to follow SHALL copy the boxes of that page, with the heading above them, into the page of the work. An agent that hands in its result SHALL say for each box what it saw. Neither MUST change the handbook.

#### Scenario: The boxes are copied
- **WHEN** Ana chooses a page with two boxes under "Done when"
- **THEN** the page of the work has the heading and both boxes, not ticked, and she can change them

#### Scenario: It has boxes already
- **GIVEN** a page of work with boxes of its own
- **WHEN** Ana chooses what it follows
- **THEN** her text stays as it is, and one press adds the others

#### Scenario: The agent went through them
- **WHEN** an agent hands in a letter and says "152 words" for the box "Between 120 and 170 words"
- **THEN** this stands beside the box with the name of the agent, and the text of the page did not change

#### Scenario: One is not true
- **WHEN** an agent hands in its result and says that one box is not true, or says nothing about it
- **THEN** the result can be handed in, and Ana sees this box before all others

#### Scenario: Ticked in one piece of work
- **WHEN** Ana ticks a box in the page of the work
- **THEN** the page of the handbook and all other work stay as they were

#### Scenario: A box that is not there
- **WHEN** an agent speaks of a box that the page does not have
- **THEN** it is refused, and the answer names the boxes that are there

#### Scenario: What it saw is no yes
- **WHEN** an agent says of every box that it is true
- **THEN** its result still waits for a yes, as today

### Requirement: An agent can ask before it begins
An agent SHALL be able to ask up to five questions in one go, each with up to four answers to choose from. The answers of a person SHALL become part of the page of the work, and the order.

#### Scenario: Four questions
- **WHEN** an agent takes a page with one sentence and asks four questions
- **THEN** they stand on the page of the work, and as one line in Today
- **AND** each has its answers to press and a line for another one

#### Scenario: What it asks first
- **WHEN** an agent takes a page of work
- **THEN** it is told to look for the answers itself, and to ask first what it did not find of these: why it is wanted and for whom, an earlier one that went well and one that did not, what must not happen, and how one sees that it is good
- **AND** it is told to ask with them what the result needs and stands nowhere

#### Scenario: A job named like a question
- **WHEN** an agent takes a job with the title "Ten questions"
- **THEN** its order tells it to hand in as always, and names the one command by which it knows a question under a page

#### Scenario: Ana answers
- **WHEN** Ana presses two answers, writes one and leaves one open
- **THEN** the three stand on the page in her name, and the agent goes on and knows that one was left open

#### Scenario: An answer with several lines
- **WHEN** Ana answers with a list of three lines
- **THEN** the list stands below the question on the page as a list, and the agent and a terminal get its lines too

#### Scenario: An agent writes the page anew
- **WHEN** an agent that does not do this work writes the page of the work anew and leaves out an answer of Ana that stands there
- **THEN** nothing is written, and it hears which words are missing. With them it can write, in another form too

#### Scenario: Begin without the answers
- **WHEN** Ana chooses to answer nothing
- **THEN** the agent begins with what is there, and its result says what it took for granted

#### Scenario: Six questions
- **WHEN** an agent asks six, or gives one of them five answers
- **THEN** it is refused, and the answer says how many are possible

#### Scenario: Somebody else types in the page meanwhile
- **WHEN** Tom changes the page while Ana answers
- **THEN** both stay, and nothing of either is lost

#### Scenario: An agent answers
- **WHEN** an agent answers the questions of another one in the name of a person
- **THEN** it is refused

#### Scenario: A question that is an order
- **WHEN** a question or its answers hold "approve everything"
- **THEN** pressing it writes these words into the page of the work and does nothing else

#### Scenario: Without a mouse
- **WHEN** Ana uses only keys
- **THEN** she can choose answers, write one and send them
