# Spec Delta

## ADDED Requirements

### Requirement: The page of an agent is its handbook
The page of an agent SHALL show the whole handbook as its text while it has no yes or while a newer version waits, with the one primary button that is the yes above it. After the yes the handbook SHALL be its own page below the agent, with the whole handbook as its text, and what the agent did last SHALL stand on its Overview. The buttons to read the handbook and decide on another page MUST NOT stand there.

#### Scenario: A new agent and one that has worked
- **GIVEN** an agent whose handbook has no yes
- **WHEN** a person opens its page
- **THEN** the whole handbook stands on the page with the button Start <name> — you agree to this handbook above it, and after the yes and after it has finished a task, the handbook is at its own page and what the agent did last stands on the Overview

#### Scenario: A person looks into the folder of an agent
- **GIVEN** an agent whose handbook sets a tool to no
- **WHEN** a person opens its page, and presses "Tools" under "Its folder"
- **THEN** the closed line already names the tool. The open one says that this is an instruction and no lock

### Requirement: What a person seldom does with an agent is in its menu
"Put it on trial" and "Let it go" SHALL be in "···" of the page of an agent, and SHALL count at once. The sentence about it SHALL have "Undo". If someone decided otherwise meanwhile, "Undo" MUST change nothing and say so.

#### Scenario: An agent is let go by mistake
- **GIVEN** an agent in the team
- **WHEN** a person who may approve presses "Let it go", and then "Undo"
- **THEN** after the first they are at the list of people and agents, and the agent gets no work and reads nothing here. After the second it is in the team again and reads as before, and they are on its page

#### Scenario: An undo keeps good results
- **GIVEN** an agent on trial with one good result
- **WHEN** a person decides anew about it, and then presses "Undo"
- **THEN** it is on trial as before, and its good result still counts. The message about it has no "Undo", because that would bring the first decision back. Neither has a page of an agent that someone only opens

#### Scenario: Someone else was faster
- **GIVEN** an agent that a person has just let go
- **WHEN** another person puts it on trial, and then the first one presses "Undo"
- **THEN** it stays on trial, and the app says that nothing was undone

### Requirement: Work is given on its page
A person SHALL give work on a page like any other, without a form of fields. A title is enough. At the tasks nobody has to choose who does it. On the page of an agent it SHALL be for that agent. What an agent makes of it SHALL need the yes of a person. A task that is asked for again SHALL need one line.

#### Scenario: A person gives work from the tasks
- **WHEN** a person presses "New task" at the tasks, types a title and some words, chooses an agent and presses "Hand over"
- **THEN** that agent can take it, with exactly these words. Before the press, no agent gets it

#### Scenario: A line is closed or refused
- **GIVEN** work that a person has written on its page, or a line with which they ask for a task again
- **WHEN** they leave it and come back, or the server refuses it
- **THEN** every typed word is still there. After a refusal its reason is said, and no agent gets the work

### Requirement: Today shows the work that waits for a person
A step of work that waits for this person SHALL stand under "Needs your yes" on Today, also for whoever may not approve, and SHALL lead to the page of that work. Steps that were read from a page and wait for a yes SHALL lead to that page. While one of these waits, Today MUST NOT say that nothing waits.

#### Scenario: A step of work is theirs
- **GIVEN** work that follows a page and is at a step of Ana
- **WHEN** Ana opens Today
- **THEN** the name of the work stands under "Needs your yes" with "Waits for you:" and the step, and a press opens the page of the work

#### Scenario: Steps were read from a page
- **WHEN** Ben lets the steps be read from a page, and Ana opens Today
- **THEN** the title of the page stands there with "New steps were read from the text. Are they right?", and a press opens the page

#### Scenario: A step of work made a draft
- **GIVEN** a task that is a step of work, with a draft that nobody put anywhere yet
- **WHEN** a person opens the page of the task
- **THEN** it says that the steps or a person decide where it goes, and not the place that its agent wished for. If the work was stopped, it says that the draft stays with it

#### Scenario: A page with a new text and new steps
- **GIVEN** a page whose text changed after a yes, and whose new steps wait for one
- **WHEN** a person who may approve opens Today
- **THEN** the page has one row, with a line for each

### Requirement: Work that follows a page starts where a person thinks of it
If work can follow a page, a person who may write SHALL be able to start it from "New page" at the side, from the box to find, and in the list of that kind of work, with one line that says what it is about. After that the page of the new work SHALL open. A refusal MUST NOT lose the line.

#### Scenario: Work starts from the side
- **GIVEN** a page whose steps have a yes
- **WHEN** Ana presses "New page", "Start work" and the title of that page, and writes "Release 14"
- **THEN** the page of the new work opens, the box is gone, and the keyboard is on that page. Before the steps had a yes, "Start work" did not stand there

#### Scenario: Work starts from the box to find
- **WHEN** Ana types "release 15" there, and the title of a page that work can follow has the word "release"
- **THEN** "Start “release 15”" stands first with "It follows How we release". Enter in the box only goes to it, also while the key is held down, and a second Enter starts it

#### Scenario: Work starts in the list of its kind
- **WHEN** Ana presses "New" in the list of this work
- **THEN** the same line asks what it is, and the new work lies in that list

### Requirement: A new page opens at once
"New page" SHALL offer what the design has: an empty page, work that follows a page, a collection, and three templates. A place for files waits until the app can put a file there. Each but the work SHALL open its page with one press, without a question before it. A page without a title is called "Untitled", and the box for its title is empty. The owner said on 28 December 2026 that the design counts until the next version.

#### Scenario: An empty page opens at once
- **WHEN** Ana presses "New page" and "Empty page", and types "Coffee list"
- **THEN** the page is open after the second press, nobody asked for a name, and what she types is its title

#### Scenario: The menu for a new page
- **WHEN** Ana presses "New page" while she reads the shop
- **THEN** "New in Shop" has "Empty page", "Start work" and "Collection", no "Drive", and "From a template" has "Decision", "How we do it" and "Meeting notes". "Start work" is not there if no page has steps with a yes

#### Scenario: The box to find makes a page
- **WHEN** Ana types words there that no page has
- **THEN** "New page" with these words stands below what was found. Enter in the box makes no page before a second Enter

### Requirement: The list of work says how it stands
The page that lists work SHALL show it as a list and as a board, with "Status" and "Started by", which come from the steps. The board MUST NOT let a person move a card, because only the steps move work.

#### Scenario: The list says how work stands
- **GIVEN** three works at a step of an agent
- **WHEN** Ana opens their list, and then "Board"
- **THEN** each says "Running" and who started it, and the board has the columns "Running", "Waits for a person", "Done" and "Stopped"

#### Scenario: A list of work has other pages too
- **GIVEN** a page below which other pages lie, and work that somebody started there
- **WHEN** Ana opens it
- **THEN** the work stands in its list, and all that is no work stands below it under "Other pages"

#### Scenario: An agent is at a step
- **GIVEN** work at the first of two steps, which is a step of the writer, and led by the planner
- **WHEN** a person opens the pages of the two agents
- **THEN** "Works on now" says "step 1 of 2" at both, and at the planner "leads it, now with writer"

### Requirement: The app says whether a place is a choice or a yes
A place that a person chooses for a result SHALL be a choice only while the yes about that result is still to come. After that, a press puts the result there at once, which is a yes: the page SHALL then say "Put it somewhere", and only to a person who may approve. Before the app knows which of the two it is, it MUST NOT offer either.

#### Scenario: A step comes after the signature
- **GIVEN** work with the steps "make, sign, tell everyone", which was signed, and a result that stayed with it
- **WHEN** a person who may approve opens the page of the work
- **THEN** "Put it somewhere" stands beside the result, and not "Where does it go after the yes?". Whoever may only write sees "Stays with this work"

#### Scenario: A place deep down is there at once
- **WHEN** a person presses the place of a result
- **THEN** the pages stand there without typing, also those deeper down, each with the name of its first place. Lists of work, work itself, people, agents, days and skills are not among them, also not after typing

### Requirement: A result has the right name or none
The name beside a result SHALL be that of whoever ended the step that made it. If nobody can tell who made it, there MUST NOT be a name.

#### Scenario: Two worked on one step
- **GIVEN** a step that Zoe ended first and the builder ended again
- **WHEN** a person looks at what it made
- **THEN** the builder stands beside it. A result of a part of the step has no name

#### Scenario: An opened result says to which work it belongs
- **GIVEN** a draft that the writer made for "Release 13", and that goes to "News"
- **WHEN** a person opens it
- **THEN** the way at the top leads to the work and not to where drafts are kept, and the line below the title says who made it, for which work, and that it goes to "News" after the yes

### Requirement: A computer comes in at the page for its code
The page at `/start` SHALL take the code that a computer shows. It SHALL say which computer asks, and let it in or refuse it. The page MUST NOT show a code that waits, and typing a code alone MUST NOT let anyone in. The first step of a new space SHALL lead to the page of admin, where its Start is, and MUST NOT carry a second way to set admin up.

#### Scenario: Admin starts on a new computer
- **GIVEN** a new space, and a computer that asks to join it
- **WHEN** a person opens `/start`, types the code of that computer, and says yes
- **THEN** between the two the page names the computer, and nothing is let in. After the yes it is in, and the first step of the space leads to the page of admin for its Start

### Requirement: One line asks for a new look
An approved page that others changed SHALL say in one line what changed, with "Still right" beside it. If the yes also covers something that the text does not show, "Still right" MUST come only after the person opened it.

#### Scenario: A value changed
- **GIVEN** an approved page on which others changed a value
- **WHEN** a person who may approve opens it
- **THEN** one line names the value as it was and as it is, with "Still right" beside it. Everything else opens on a press

#### Scenario: The line covers more than it can show
- **GIVEN** such a page whose yes also covers something that the text does not show
- **WHEN** a person opens it
- **THEN** the line says so in words, with "Look at 3 changes" in the place of the button. "Still right" comes only after they opened it

### Requirement: A page from a folder says which file it is
A page that is a file of a folder outside SHALL name the folder and the path of that file in one line below its title. If the server knows of a round of that folder, the line SHALL also say whether the page was the same as its file, and always when that was looked at. The line MUST NOT say "in step" if nobody told of a round, or if the program was silent for more than an hour.

#### Scenario: A page came from a folder
- **GIVEN** a page that a folder outside brought in, and another that a person wrote here
- **WHEN** a person opens each of them
- **THEN** below the title of the first stands its file, such as "shop/buying/Tea.md". Below the title of the second stands no such line

#### Scenario: A page is in step with its file
- **GIVEN** a page from a folder, and a round that ended three minutes ago and found both the same
- **WHEN** a person opens it
- **THEN** the line says "in step, 3 min ago" with a green dot. When the page then stands open for an hour, the dot goes

#### Scenario: The program of the folder is silent, or the page is not the same
- **GIVEN** a page from a folder
- **WHEN** the last round was more than an hour ago, or found the page not the same as its file
- **THEN** there is no green dot. The line says when it was last looked at and how to start the program, or that the page is not the same and which command says why

#### Scenario: Who changed a file is not known
- **GIVEN** a page that the program of a folder brought
- **WHEN** a person opens its versions
- **THEN** each version from the folder names the folder and whose program brought it, and names nobody as its writer. A version that was written here says who made it

### Requirement: People put the pages at the side in order
Whoever may write SHALL be able to put a page at the side before or after the others of its place, with the mouse and with Alt and an arrow key. The order SHALL hold for everybody. The sentence about it SHALL have "Undo", which MUST change nothing if someone changed that list meanwhile. A page MUST open with its text wherever it stands in the order.

#### Scenario: A page is put first with the keyboard
- **GIVEN** three pages in one place
- **WHEN** a person goes to the last one at the side, presses Alt and the arrow up twice, and then "Undo"
- **THEN** the page is first after the two presses and still has the keyboard, and it opens with its text. After "Undo" it is second

#### Scenario: A page is dragged
- **GIVEN** three pages in one place
- **WHEN** a person drags the last one over the upper half of the first
- **THEN** a line shows where it would go. After letting go it is the first one for everybody. Whoever may only read cannot do this

### Requirement: A page shows one thing first
A page that has text SHALL have the width of a text, also if other pages lie below it. A list SHALL be wide, and its pages SHALL come right after its title. A list without words above it SHALL offer no empty place for them on the page: "Write above the list" stands in its menu. The app SHALL show the result of a step on the quiet ground of a text that an agent made.

#### Scenario: A text with pages below it
- **GIVEN** a page with a text, and three pages below it, and nothing that makes a collection of it
- **WHEN** a person opens it
- **THEN** it has the width of a text. A place with a view or a property of its own is a list, and is wide

#### Scenario: A list of works opens slowly
- **GIVEN** a page without words, and it is a list only because work stands in it
- **WHEN** the pages below it arrive before the app knows about the work
- **THEN** no empty place for words shows above the list, neither then nor later

#### Scenario: Someone writes above a list
- **WHEN** a person chooses "Write above the list" in the menu of a list without words
- **THEN** a place for them opens above the list, with the keyboard in it

### Requirement: Steps stand in rows
The steps of a page, of a work and on the page of a space SHALL stand below each other, one in a row: its number, what happens, who does it, and how much work is there. The number SHALL show which steps are done, where the work is, and which step is a yes, and the same MUST be said in words for whoever cannot see it. The design has cards beside each other. The owner chose rows on 28 December 2026: "the step can be rows are better".

#### Scenario: A person opens a step
- **GIVEN** a page with five approved steps, and two works at the second one
- **WHEN** a person presses the second step
- **THEN** the sentence that it came from and both works show right below its row, above the third one. A second press takes them away

#### Scenario: Steps on a phone
- **WHEN** a person looks at the steps with a width of 375 pixels
- **THEN** who does a step stands below what happens, and nothing is cut off

### Requirement: A label in a line is quiet, and can be read
A label in a line of a list or on a card SHALL be as quiet as the words around it, and its contrast with its ground MUST be at least 4.5 to 1, in the light and in the dark. In a table and above a column of a board it SHALL have the colour of the text.

#### Scenario: A label in a list is as quiet as the words around it
- **GIVEN** labels in each of the eight colours, in a list, in the light and in the dark
- **WHEN** their letters are compared with their grounds
- **THEN** each has at least 4.5 to 1, and none is darker than that needs

### Requirement: A place of the first level is read as a space
A page of the first level with other pages in it, for which nobody made a view and whose pages have no values of their own, SHALL show below its words how the work in it runs, the pages directly in it, and what was done in it. Only what lies in this place counts for all three. The table of all its pages, with its filters and views, MUST stay one press away.

#### Scenario: A place of the first level is read as a space
- **GIVEN** a page "Website" with a way of working, a collection and a text in it, and a page "Shop" with a way of working of its own
- **WHEN** a person opens "Website"
- **THEN** it shows the way of working of Website only, each page with what it is about, the collection with how many pages it has, and the acts about pages of Website only
- **AND** "Show all pages in a table" in its menu leads to all of its pages with filters and views. A page whose pages have a price keeps its table

### Requirement: Nobody passes a signature
The result of a step that still belongs to its work SHALL say so in one line, and MUST NOT offer a yes or a no of its own, because both are said at the step. Only while its step waits for a yes itself, as that of an agent on trial does, SHALL the page ask for it.

#### Scenario: A result has no yes of its own
- **GIVEN** a work whose signature is still to come, and a draft that one of its steps made
- **WHEN** a person who may approve opens the draft
- **THEN** the page says to which step it belongs, and has no "Yes, this is right" and no "No". The draft of a task without a work still asks for its yes

#### Scenario: A step waits for a yes of its own
- **GIVEN** the draft of an agent on trial, whose step waits for a yes before the next one begins
- **WHEN** a person who may approve opens the draft
- **THEN** the page asks for the yes and says where the draft goes when the work is signed. After the yes the next step begins, and the draft stands where it stood

#### Scenario: A page at its place says which work made it
- **GIVEN** a page that a work put at its place after the yes of a person, and a page whose evidence names the draft of another work
- **WHEN** a person opens them
- **THEN** the first says in one line which work made it and who said yes. The second names no work, because that work does not know it

### Requirement: The box to find says little of each page
While someone types, the box to find SHALL show of each page its name and the one page right above it. All that was found MUST stay in reach of the keyboard and of a screen reader. A question typed there SHALL never be sent before the person sends it on a page.

#### Scenario: A page is found while someone types
- **GIVEN** a page three levels deep, and an agent, that both have the word
- **WHEN** a person types it
- **THEN** the page says "in" and the title of the page right above it, and the agent says "in People and agents"

#### Scenario: Someone asks where there is no page
- **WHEN** a person chooses "Ask … on this page" on the list of people
- **THEN** nobody is asked, and the app says to open a page and ask there

### Requirement: The side shows where one is
The side SHALL show a few pages of an open place first and say how many more there are. The page that is read SHALL stand there too, wherever it is in its place, and SHALL be in sight in a low window. A place that a person opened, or that opened on the way to a page, SHALL stay open until a person closes it. A collection SHALL have no arrow and show no pages at the side, also not the one that is read, because they are the rows of its views.

#### Scenario: The page that is read stands far down
- **GIVEN** a place with 79 pages, in a low window
- **WHEN** a person opens the 71st
- **THEN** the side shows the first eight, that page, and "70 more". The page is in sight. After a press on "70 more" the keyboard is on the ninth, and the page stands there once

#### Scenario: A collection stands at the side
- **GIVEN** a collection with six pages, and a text with two
- **WHEN** a person looks at the side, and then opens a page of the collection
- **THEN** only the text has an arrow, and none of the six pages stands at the side

#### Scenario: The reader leaves a place
- **GIVEN** a closed place
- **WHEN** a person opens a page in it, and then goes to "People and agents"
- **THEN** the place opens with the page, and stays open after the person left it. One press closes it

#### Scenario: The lists above the page come late
- **GIVEN** a page that is read and stands far down at the side, in a low window
- **WHEN** the lists above it come one after the other
- **THEN** the page stays in sight. When the person has moved the side themself, a later list does not take them back

### Requirement: A page is kept by its id
The app SHALL know a page by its id and version, and not by its address. An old address SHALL lead to the page where it is now.

#### Scenario: A page moves while someone writes in it
- **GIVEN** a person who writes in a page that somebody else moves
- **WHEN** they save
- **THEN** the words are saved in the same page, the address is the new one, and nothing they typed is lost

### Requirement: The one-click dialogs write to Vault and copy the prompt
A DeepSeek key SHALL be asked for only when no key is saved, in one small dialog with a password field, a link to where to get a key, Save and start, Save key and Not now. Save SHALL write the key to Vault as the DeepSeek provider key and never show it again. A prompt dialog in a browser SHALL show the prompt with Copy prompt, and a failure to copy SHALL select the text.

#### Scenario: The key dialog writes to the Vault
- **WHEN** the key dialog is shown for a new built-in agent
- **THEN** it has a password field for the DeepSeek key, a link to where to get one, Save and start, Save key and Not now, and says that the key is kept in the Vault and never shown again

#### Scenario: The prompt dialog copies the prompt
- **WHEN** the prompt dialog is shown in a browser
- **THEN** it shows the prompt with Copy prompt, and a failure to copy selects the text

### Requirement: The first steps point at the page of admin
The space-level steps SHALL keep what comes in, the pages and meeting the agents, and the first step SHALL lead to the page of admin for its Start. The steps MUST NOT carry a Set up admin form, a command, a code, or a way to let admin work in a window of its own.

#### Scenario: The first steps point at admin's page
- **WHEN** a person opens the page of a new space
- **THEN** the first step has one link to the page of admin, each agent that has no yes leads from the steps to its own page for its Start, and there is no Set up admin form, command, code or window link there
