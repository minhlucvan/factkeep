# Spec Delta

## Purpose

What stands around every page of the web app: the list at the side, its menus, the settings, and the ways from one place to another.

## ADDED Requirements

### Requirement: One menu for each page and folder
The web app SHALL offer the same menu for a page wherever it stands at the side, with the three dots and with a right click, and SHALL offer it for a folder without a text too. It MUST leave out what this person may not do, and say why. Moving a place and putting it into the trash MUST each have an undo.

#### Scenario: One menu for a page everywhere
- **GIVEN** a page at the side
- **WHEN** a person who may write presses its three dots, or presses it with the right button
- **THEN** the menu has favourites, rename, move to, duplicate, copy link and the trash, in this order

#### Scenario: A folder has the menu too
- **GIVEN** a folder in which pages lie and that has no text of its own
- **WHEN** a person who may write opens its menu
- **THEN** they can rename it, move it and put it into the trash

#### Scenario: Someone who only reads
- **GIVEN** a person who may only read
- **WHEN** they open the menu of a page
- **THEN** it has nothing that the server would refuse, and it says that they can read but not change

#### Scenario: A page moves to another place
- **GIVEN** a page in a folder
- **WHEN** a person chooses "Move to"
- **THEN** they can choose each first place but the one where it is, and never the page itself

### Requirement: Short names with a page of their own
The side list SHALL name Policies, Mandates and Members each as one entry, and each MUST lead to a page of its own.

#### Scenario: Policies and mandates are two places
- **GIVEN** the web app
- **WHEN** a person opens Policies, and then Mandates
- **THEN** each has its own page, and its own row at the side is marked

#### Scenario: The page of the mandates
- **GIVEN** a space with a mandate, and a person who may approve
- **WHEN** they open the page of the mandates
- **THEN** a button there begins a new one, and the menu of the page stops all of them

#### Scenario: Kinds stand in Company
- **GIVEN** a server that knows kinds of pages, one from Factkeep and one that a person made
- **WHEN** a person opens Kinds at the side
- **THEN** both stand below it with their own signs, and the menu of the one from Factkeep offers no other name and no trash

#### Scenario: The side waits for its pages
- **GIVEN** a server that still prepares the lists of a space
- **WHEN** a person opens the space
- **THEN** a quiet line at the side says that their pages are being opened, after a few seconds it says what the server says, and only a space without pages says that there are none

### Requirement: Several pages at hand
The web app SHALL keep several pages open as tabs of its own, and SHALL show them only when there is more than one. They MUST be there after a reload of the same tab of the browser, and MUST NOT be kept anywhere else.

#### Scenario: Several pages stay open
- **GIVEN** a page that is read
- **WHEN** a person presses a link with ⌘ or Ctrl, or chooses "Open in a new tab"
- **THEN** that page stands in a tab beside it, and the page that is read stays

#### Scenario: A tab closes
- **GIVEN** two open tabs
- **WHEN** a person closes the one that is read
- **THEN** the other one is read, and the row of tabs is gone

#### Scenario: The tabs are there after a reload
- **GIVEN** two open tabs
- **WHEN** the page is loaded again
- **THEN** both are there, with the same one in front

### Requirement: Find does things too
The box to find SHALL show the last pages and what one can do before a word is typed. It MUST NOT offer what the role of this person never allows.

#### Scenario: Recent pages
- **GIVEN** a person who read three pages
- **WHEN** they open the box to find
- **THEN** it lists them, the last one first, without the page that is read now

#### Scenario: Go on where one was
- **GIVEN** a person who looked at one page as a board, as a table and with another page beside it
- **WHEN** they come back to Today
- **THEN** the page stands once under "Go on where you were", and leads to it as they saw it last

#### Scenario: A command that begins with the words comes first
- **GIVEN** a space with pages whose text has the word "set" somewhere
- **WHEN** a person types "set" in the box to find
- **THEN** Settings stands above those pages, and what only fits by another word stands below them

#### Scenario: Find does things too
- **GIVEN** a person who may write
- **WHEN** they type the first letters of "settings"
- **THEN** the settings stand below the pages that have the word

### Requirement: Bringing in people, agents and tools
The web app SHALL have one window to invite a person and one page to bring in an agent, and SHALL show each plugin as a card that says what it may read, who used it and where it runs.

#### Scenario: Invite in one window
- **GIVEN** a space with several logins
- **WHEN** a person copies the line for a computer or for an agent that they already have
- **THEN** the line names this space

#### Scenario: Plugins as cards
- **GIVEN** a plugin of which a newer version waits for a yes
- **WHEN** a person looks at the plugins
- **THEN** its card says what it does and that it is connected, and its page says that a version waits

#### Scenario: A plugin that stopped by itself
- **GIVEN** a plugin that asks by itself, and whose last five questions failed
- **WHEN** a person who may approve opens it in the settings
- **THEN** it says why it stopped and how its last questions ended, and one press starts it again

### Requirement: One thing after the other
Today SHALL lead a person through all that waits for them, one thing after the other, and SHALL show what a yes changes before it can be said. A yes MUST name the version that is shown.

#### Scenario: Before and after stand in the row
- **GIVEN** a page in which an agent changed 88 % to 61 %
- **WHEN** a person looks at Today
- **THEN** its row says who did it and "88 % → 61 %"

#### Scenario: A row keeps its reason
- **GIVEN** a report that an agent finished, which goes to Trials with a yes, and a price that a mandate left to a person
- **WHEN** the person reads Today, and the details of both come a moment later
- **THEN** the row of the report reads as before, with where it goes. The row of the price still says why it waits, and what changed is added behind that

#### Scenario: A page that nobody approved was changed
- **GIVEN** a page that a person wrote and nobody approved, and that an agent changed
- **WHEN** the person looks at Today, and opens it there
- **THEN** its row says that it was changed and not "a new page", and the open page says that it was there before. A draft is a new page until a yes puts it somewhere

#### Scenario: Why something waits
- **GIVEN** a page that somebody changed after a yes, and said nothing about it
- **WHEN** a person comes to it
- **THEN** below its name stands who changed it and when, and no "Why". What its writer or a mandate gave as a reason stands there as "Why"

#### Scenario: What a change has reached already
- **GIVEN** a page that rests on the version before the one that waits
- **WHEN** a person comes to the one that waits
- **THEN** it names that page as out of date already, and nothing says that the yes would make it so

#### Scenario: A value changed after a yes
- **GIVEN** a value of 88 that a person approved, and an agent that writes 61, with no mandate for it
- **WHEN** the person looks at Today
- **THEN** a line above the other quiet ones names the value with 88 and 61 and says that nobody approved the new one. By the rule of what waits for a yes it is not in the number, and Today does not say of it that nobody ever approved it

#### Scenario: Pages that went out of date
- **GIVEN** two pages that are out of date, one approved by this person and one by somebody else
- **WHEN** this person looks at Today
- **THEN** one quiet line below what waits names the first, and it is not in the number of what waits

#### Scenario: Going through what waits
- **GIVEN** a value that a mandate left to a person, a question of an agent and two changed pages
- **WHEN** the person goes through them and answers each
- **THEN** the value comes first, then the question, then the pages, what they put off comes last, and at the end it says how they answered

#### Scenario: A newer version comes while someone reads
- **GIVEN** a page that waits for a yes, and a person who has it before them
- **WHEN** a newer version of it comes
- **THEN** the one that was shown stays there, the app says that a newer one came, and no yes can be given before the person had it shown

#### Scenario: All that a yes covers stands before it
- **GIVEN** a new page of an agent, and a changed page in which only the place where a link leads is different
- **WHEN** a person comes to each of them
- **THEN** all of the new page and the new address of the link stand there with what the yes covers besides, and no yes can be given before that

#### Scenario: The server does not know a part yet
- **GIVEN** a server that is older than the app
- **WHEN** a person opens a page with a part that this server does not know
- **THEN** the part is not there, and no words tell of an address that is missing

#### Scenario: What allows something
- **GIVEN** a handbook, a mandate, the rule of a folder or the steps of a page that wait
- **WHEN** a person comes to it
- **THEN** no yes stands there, but the way to the page where all of it can be read

#### Scenario: The days of a week
- **GIVEN** a task of this person that ends the day after tomorrow
- **WHEN** they look at Today
- **THEN** a dot stands at that day, and the day shows the task

#### Scenario: Something is put aside until a day
- **GIVEN** a page that waits for a yes
- **WHEN** a person chooses Later and a day
- **THEN** it goes from what waits to a line below it with that day, and one press brings it back

#### Scenario: A result in doubt comes back
- **GIVEN** a result that was made with a tip, and a person who refused that tip later
- **WHEN** a person who may approve looks at Today
- **THEN** the result stands there once with the name of the tip, and its page asks whether that version still holds

#### Scenario: A value that nobody decided on
- **GIVEN** twelve values that an agent proposed, and that nobody approved or refused
- **WHEN** a person who may approve looks at Today
- **THEN** one quiet line below what waits says that there are twelve, opens to all of them, and each is gone after a decision

#### Scenario: The day before
- **GIVEN** a day on which this person said yes and no, and a mandate accepted a change
- **WHEN** they look at yesterday
- **THEN** they read what they decided, what they finished and what went without them, and nothing of another day

#### Scenario: A task for today
- **GIVEN** a task of this person that comes up later
- **WHEN** they choose to do it today
- **THEN** it stands in their day, a press on "Not today" puts it back among what comes up, and the last day of the task stays as it was for everyone

#### Scenario: A link in what changes

- **GIVEN** a change that waits, and what stood there or would stand there is a link to a page
- **WHEN** a person reads the change in Today
- **THEN** the link has the name of its page, without brackets
- **AND** if the link has words of its own that name something else, the name of its page stands behind them

#### Scenario: Small changes with a tick each
- **GIVEN** three pages in which one agent changed only the same property
- **WHEN** a person goes through what waits
- **THEN** the three stand in one place with what each of them changes, each can be left out, and the yes counts only for those that are ticked, each for the version that was shown

#### Scenario: What waits for an answer
- **GIVEN** a comment that names this person, and pages that an agent would make for them
- **WHEN** they look at Today
- **THEN** both stand among what waits and in its number, one leads to the page, and the other opens the window that says which pages these are
- **AND** the page opens at the comment: at its words with what was said there, or at its place below the title

#### Scenario: All that is counted is gone through
- **GIVEN** a changed page, a comment that names this person, and pages that an agent would make for them
- **WHEN** they go through what waits
- **THEN** there are as many steps as Today counts. The comment comes with all that was said there, and can be answered or resolved in its place, and the pages of the agent open in their window
- **AND** "That is all" stands at the end only when nothing more waits

### Requirement: Tasks that people can read and move
The web app SHALL show all tasks by who does them, by their page and on a board. It MUST NOT offer a move that the server refuses.

#### Scenario: Tasks by person, by page and as a board
- **GIVEN** tasks of a person, of an agent and of nobody
- **WHEN** a person looks at Tasks
- **THEN** their own stand first and those of nobody last, and each says how far it is and what came out of it

#### Scenario: Moving a task
- **GIVEN** a task on which an agent works, and one of the person themself
- **WHEN** they look at what can be done with each
- **THEN** the first one can only be dropped, and the second one can be moved, with a way back

#### Scenario: Giving work in one's own words
- **GIVEN** a person who wants something done
- **WHEN** they write it down and choose nothing else
- **THEN** their first sentence is the title, all of their words are the goal, and whoever fits can take it

### Requirement: Words of people
The journal, the activity and what was found MUST NOT show an address that the program made for itself, or the signs of a form.

#### Scenario: No raw key in the words of the app
- **GIVEN** a yes to the steps of a page, and a ruling of a mandate
- **WHEN** a person reads the journal and the activity
- **THEN** they read "the steps of a page", and the name of the page that the mandate was asked about

#### Scenario: The journal by days
- **GIVEN** acts of today, of yesterday and of last week
- **WHEN** a person reads the journal
- **THEN** each day has its own heading

#### Scenario: Found lines without signs
- **GIVEN** a line "Weather.** Frost until March"
- **WHEN** it is found
- **THEN** it reads "Weather. Frost until March"

#### Scenario: A value by its words
- **GIVEN** a value without a title, of which its writer said "Price of Black Krim, in euros"
- **WHEN** a mandate accepts it and a person looks at Today
- **THEN** it stands there with those words, and not with a name made from its address

### Requirement: One app at every address
Every address of a page SHALL be drawn by the web app, also those of before. The app MUST show anything that is stored so that a person can read it, compare it and decide.

#### Scenario: The plain address leads to Today
- **GIVEN** a person who is signed in
- **WHEN** they open the plain address, or one of the pages of before
- **THEN** they come to the page that took its place, with what the address asked for

#### Scenario: An address that leads nowhere
- **GIVEN** a person who is signed in, and a program with a key
- **WHEN** each opens an address that is no page
- **THEN** the person reads that there is nothing here, with the ways to Find and to Today, and the program gets the reason in JSON

#### Scenario: A stored value is called by its words
- **GIVEN** a handbook, the rule of a folder and a value without a title
- **WHEN** a person opens each
- **THEN** its heading is what people call it

#### Scenario: An older version is only read
- **GIVEN** a version that is not the newest one
- **WHEN** a person with the right to approve opens it
- **THEN** no yes stands there, but the way to the newest version

#### Scenario: All files of a handbook
- **GIVEN** a new version of a handbook with a new, a changed and a removed file
- **WHEN** a person opens it
- **THEN** every file is named with what became of it, the text for the agent and its settings come first, and the yes comes after they were read

#### Scenario: What an agent may do is read in words
- **GIVEN** the folder of an agent that waits for a yes
- **WHEN** a person opens it
- **THEN** after the words of its handbook they read whether it may write, and what each of its tools may do, before they say yes

#### Scenario: A page or a file that is no text
- **GIVEN** a page of HTML that an agent made, a picture, and a file of Excel
- **WHEN** a person opens each
- **THEN** the page stands in a closed frame without scripts, forms or network, the picture is shown, the file is named with its type and size and can be downloaded, and no yes can be given before what can be shown stands there

#### Scenario: What a folder brings in
- **GIVEN** a newer rule of a folder on a computer
- **WHEN** a person opens it
- **THEN** they read which parts come in, where they go, what stays out, and each change in a sentence

#### Scenario: The page that a code leads to
- **GIVEN** a computer that shows a code
- **WHEN** a person opens the page that it names
- **THEN** they can type the code there, and copy a text that names this space and holds no key
