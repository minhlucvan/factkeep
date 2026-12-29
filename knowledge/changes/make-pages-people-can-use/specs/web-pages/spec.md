# Spec Delta

## MODIFIED Requirements

### Requirement: A new page opens at once
"New page" SHALL open one window. It says where the page goes, which a person can change there, and offers an empty page and the templates, each with one press. The window MUST know the page beside which someone pressed the plus. With the alt key held, an empty page SHALL open at once, without the window. A page without a title is called "Untitled", and the box for its title is empty. Whoever may only read sees no way to make a page. Nothing is offered that the app cannot do yet.

#### Scenario: An empty page opens at once
- **WHEN** Ana holds the alt key while she presses "New page", and types "Coffee list"
- **THEN** the page is open after that press, nobody asked for a name, and what she types is its title

#### Scenario: Typing at once in a new page
- **WHEN** Ana presses "Empty page" or a kind, and types "Open day", Enter and "We met" without waiting for the page
- **THEN** "Open day" is the title and "We met" is the first line of the text. No letter is lost, and none of them opens or presses anything else

#### Scenario: A line under each heading
- **WHEN** Ana begins a page from a kind whose text has headings with nothing below them
- **THEN** an empty line stands below each heading, and it is there again after a reload. Lines that nobody wrote in are not saved

#### Scenario: A press beside the text
- **WHEN** Ana presses the gap between two headings, or the free space below the text
- **THEN** the cursor is in a line there, and never before the next heading. A press alone saves nothing. It belongs to the place where the button went down, also if something above the text grows before it comes up

#### Scenario: Two brackets ask for a page
- **WHEN** Ana types "[[red"
- **THEN** the pages with this word are offered, as after "@", and Enter puts in a link to the page

#### Scenario: A link from the menu
- **WHEN** Ana types "/link" and presses Enter
- **THEN** she is asked which page to link to

#### Scenario: The menu for a new page
- **WHEN** Ana presses "New page" while she reads the shop
- **THEN** a window says "New page in Shop" and "Begin with", and has "Empty page", "Meeting notes", "Decision", "How we do it" and "Collection", each with a few words that say what it brings

#### Scenario: Kinds are the templates
- **GIVEN** a server that knows kinds of pages, and the place Varieties, whose pages are varieties
- **WHEN** Ana presses the plus of Varieties
- **THEN** the window has "Empty page", "Variety", "Meeting", "Project", "Decision", the other kinds and "Tasks", each kind with its sign and its first three properties. "Meeting" makes a page with the text, the sign and the properties of a meeting

#### Scenario: A page for the handbook
- **GIVEN** a server that knows kinds of pages
- **WHEN** Ana begins a page in the handbook
- **THEN** the window offers "How we do it" too. In every other place it does not

#### Scenario: An empty table
- **WHEN** Ana begins an empty page, and chooses "A list of …" and then "All pages in here" below its text
- **THEN** a table stands on the page that has no pages yet

#### Scenario: The box to find makes a page
- **WHEN** Ana types words there that no page has
- **THEN** "New page" with these words stands below what was found. Enter in the box makes no page before a second Enter

#### Scenario: A person chooses another place
- **GIVEN** the window for a new page in Shop
- **WHEN** Ana presses "Shop", then "Spaces, on its own", and then "Empty page"
- **THEN** the new page lies beside the first places, and not in Shop

#### Scenario: A page did not come to be
- **WHEN** the server refuses the new page
- **THEN** the window stays open and says why

### Requirement: Work that follows a page starts where a person thinks of it
If work can follow a page, a person who may write SHALL be able to start it on that page, from the box to find, and in the list of that kind of work, with one line that says what it is about. After that the page of the new work SHALL open. A refusal MUST NOT lose the line.

#### Scenario: Work starts from its page
- **GIVEN** a page whose steps have a yes
- **WHEN** Ana presses "Start work" there, and writes "Release 14"
- **THEN** the page of the new work opens, the box is gone, and the keyboard is on that page. Before the steps had a yes, "Start work" did not stand there

#### Scenario: Work starts from the box to find
- **WHEN** Ana types "release 15" there, and the title of a page that work can follow has the word "release"
- **THEN** "Start “release 15”" stands first with "It follows How we release". Enter in the box only goes to it, also while the key is held down, and a second Enter starts it

#### Scenario: Work starts in the list of its kind
- **WHEN** Ana presses "New" in the list of this work
- **THEN** the same line asks what it is, and the new work lies in that list

## ADDED Requirements

### Requirement: The head of a page says how it stands
Below the title of a page SHALL stand one line that says how the page stands, who wrote it, from which work it came, and where it is saved. What needs an answer SHALL stand in one quiet line of its own below that, with the answers at its end, and nowhere else. Neither of the two lines repeats the other. The line MUST NOT say that a page is approved if a person approved only an older version of it.

#### Scenario: One line says how a page stands
- **WHEN** Ana opens a page that Ben approved, one that nobody approved, and one that only she wrote
- **THEN** the line says "Approved by Ben" with the time, "Nobody has approved it yet", and "Draft, only you wrote here". Where she may decide, "Approve" stands beside the last two

#### Scenario: Something new waits for a person
- **GIVEN** a page that Ana approved, and a new value of an agent
- **WHEN** Ana opens it
- **THEN** one line without a ground says who changed what and when, with the name that the page shows, the value that counts now and the new one, and who approved the page before. Behind it stand "Yes, take it", "No" and "See what changed". A reader sees both values, and nothing to decide

#### Scenario: A page is out of date
- **GIVEN** an approved page that rests on Red Kuri
- **WHEN** Grams left of Red Kuri goes from 310 to 140, and the page itself does not change
- **THEN** one line says "Out of date: Red Kuri changed, Grams left 310 → 140." with "Still right" and "Something is wrong". A property has the name that its page shows, a link the title of its page, and no line of the file stands there. The dot of "Approved" is not green

#### Scenario: More changed than a line can hold
- **WHEN** the text of Red Kuri changed too, or more values than the line can hold
- **THEN** the line ends with "and more", and "See what changed" shows the rest. "Still right" cannot be pressed before that

#### Scenario: An own change after a yes
- **WHEN** Ana changes a page that she approved
- **THEN** one line says "You changed this after your yes", what changed, and "Yes, take it". Only if agents still work by the older version, the line says that

#### Scenario: The writer of a page marked it as wrong
- **GIVEN** a page whose writer marked it as wrong, superseded or disputed
- **WHEN** Ben, who only reads, opens it or an older version with that mark
- **THEN** a line above the text says so with that word

#### Scenario: The page of a result in doubt asks
- **GIVEN** a result that was made with a tip, and a person who refused that tip later
- **WHEN** Ana, who may approve, opens that version, also if there is a newer one
- **THEN** a line above the text names the tip and asks whether the result still holds

#### Scenario: A person says no
- **WHEN** Ana presses "No"
- **THEN** a box in the same place asks what is wrong. What she typed is still there after she went to another page, and nothing is sent before "Say no"

#### Scenario: One line says where a page is saved
- **WHEN** Ana opens a page that is a file in a folder
- **THEN** the line says "Saved in the folder larkmoor", and a press shows which file it is. If the two are not the same, or nobody looked at the folder for a while, the line says that instead, and the press says what to do

#### Scenario: A folder that nobody looked at for some hours

- **GIVEN** a page from the folder larkmoor that was the same as its file when somebody last looked, three hours ago
- **WHEN** Ana opens the page
- **THEN** its line says only "Saved in the folder larkmoor", without a mark. After more than a day, or if the page and its file are not the same, the line says that with a mark

### Requirement: A property says who wrote its value
At the end of the line of each value SHALL stand who wrote it and when, and a press there SHALL open a small window with the story of the value. The app MUST NOT guess a writer that the server does not name. A name SHALL open what one can do with the property.

#### Scenario: Each value says who wrote it
- **WHEN** Ana opens a page whose stock an agent counted
- **THEN** the line of Stock ends with "stock, 3 Feb". What someone changed since Ana saw the page also says what it was, until she presses "Mark as seen"

#### Scenario: A value says where it comes from
- **WHEN** Ana presses the end of that line
- **THEN** a small window says who wrote the value and when, from what it comes, what stood there before with who and when, and which pages use it

#### Scenario: A waiting value is taken in its window
- **GIVEN** an agent proposes 61 for Germination, which is 88
- **WHEN** Ana opens the page, presses "61 waits for you", and then "Yes, take it"
- **THEN** Germination is 61, nothing else of the proposal is taken, and she can undo it. Whoever may not decide sees that it waits, and no button

#### Scenario: A value that is a page leads there
- **WHEN** Ana presses the supplier of a variety
- **THEN** the page of the supplier opens. The pen beside the value changes it, and a reader has the link and no pen

#### Scenario: A property leads to several pages
- **GIVEN** a page that rests on Ardent Cells, Lowfield Sensors, Kiteline Cases and Marlow Cartons
- **WHEN** Ana opens it, on a wide screen, on a phone, or beside a table
- **THEN** each name stands in one piece with its comma, and one that does not fit goes to the next line as a whole. A name breaks only between its words

#### Scenario: The name of a property has what one can do with it
- **WHEN** Ana presses the name "Stock"
- **THEN** a small window has the name to write in, "Where it comes from" and "Take off". It says that a new name holds for all pages of the place. A name that is taken is refused with the reason, Escape leaves the name as it was, and to take off can be undone

### Requirement: What there is to know about a page stands in a panel beside it
A button in the bar SHALL open a panel beside every page, with its contents, its links and its history. The panel MUST NOT take the place of the page, except where the screen is too small for both. It stays as it was on the next page.

#### Scenario: The panel shows the headings of a page
- **WHEN** Ana opens the panel of a page with the headings "Sowing" and "Notes", and presses "Notes"
- **THEN** the page moves to that heading, and the keyboard is there. On a phone the panel closes, because it lies over the page

#### Scenario: The panel shows what is tied to a page
- **WHEN** Ana presses "Links" on a variety whose property leads to its supplier, and which a page of last week names
- **THEN** the panel has the supplier below "This page links to" and the week below "Pages that link here". A small graph shows both around the page, and says nothing that the lists do not say

#### Scenario: The panel shows who changed a page
- **WHEN** Ana presses "History"
- **THEN** all versions stand there, the newest first, with who and when, and a press opens one. Escape closes the panel, and the keyboard is on its button again

### Requirement: A row opens beside its table
A press on a row of a table, a board, a list, cards or a calendar SHALL open its page beside them, with how it stands, its properties and its text. The address SHALL name both, so a reload and a link show the same. A new tab gets the page itself.

#### Scenario: A row opens beside its table
- **WHEN** Ana presses "Black Krim" in the table of the varieties
- **THEN** its page opens beside the table, which stays where it was. The keyboard is in the page. Another row takes its place, and Escape or the way back closes it, with the keyboard on the row again. "Open as a page" makes it large

### Requirement: A table has the room that it needs
A page with a table SHALL take the whole width. Each page in the table MUST have one line, and what is longer is cut. On a phone it has as many lines as it needs, and nothing is cut. A table that is still wider moves by itself, with a soft edge where more of it is.

#### Scenario: A table of pages with values

- **WHEN** Ana opens the varieties, a folder with many properties and no text of its own
- **THEN** the page is as wide as the window lets it be, one quiet line is there to write in, and the search is a sign that opens. The yes to a page is a sign that says who gave it, and when

#### Scenario: A folder without words opens beside a table

- **WHEN** Ana opens the suppliers, a folder without a text, beside the varieties
- **THEN** she sees the pages in it, and nobody tells her that there is no page

### Requirement: People and agents talk on the page

A page SHALL show its open threads below its properties, and those about words at these words. Whoever has the role to work SHALL begin one, reply, and name a person or an agent in it. What a person typed SHALL stay until it was sent.

#### Scenario: A thread on the page

- **WHEN** a person writes a comment below the properties, and another one replies
- **THEN** both stand there in one thread, the oldest first, with who wrote each and when

#### Scenario: A thread on marked words

- **WHEN** a person chooses words in the text and writes a comment on them
- **THEN** the words are marked, and the thread opens at them, also with the keyboard
- **AND** once these words are gone from the text, the thread stands below the properties and says what they were

#### Scenario: To name somebody asks them

- **WHEN** a person types "@" in a comment
- **THEN** they choose a person or an agent from a list, and with the comment that one is asked
- **AND** an agent that has not answered stands in the thread with what the answer waits for

#### Scenario: An answer goes on

- **WHEN** an agent answered in a thread
- **THEN** the menu of the answer puts it into the page, or gives work that comes of it to someone

#### Scenario: A thread is resolved

- **WHEN** a person resolves a thread
- **THEN** it leaves the page and the count, and stands in the panel among those that are resolved, where it can be opened again
- **AND** a message offers to open it again at once

#### Scenario: The panel lists the threads

- **WHEN** a person presses the button for comments
- **THEN** the panel shows all open threads, and those about words lead to these words

#### Scenario: Someone who only reads

- **WHEN** a person who may only read opens a page with threads
- **THEN** they read them, and nothing offers to reply or to resolve

### Requirement: Other pages and tasks stand in the text of a page

A person SHALL put a table, tasks or a list of pages between two paragraphs, with "/" or with "Add to this page". Such a part shows what belongs to a place, and is no copy. Taking it off MUST NOT change what it showed.

#### Scenario: A table between two paragraphs

- **WHEN** Ana opens the page of the varieties, whose text has a part with a table between two paragraphs
- **THEN** the table stands between them with its title, its views and "New", and the list below the text is not shown a second time

#### Scenario: A person puts tasks into a page

- **WHEN** Ana types "/" in an empty line and takes "Tasks"
- **THEN** the tasks of this page stand there, with a line below them to write on, and one undo takes them away again

#### Scenario: A part shows what belongs to another page

- **WHEN** Ana opens the menu of a part and takes another page below "Show what belongs to"
- **THEN** the part shows the pages or tasks of that one, and says from where they are

#### Scenario: A part is taken off

- **WHEN** Ana takes a part off the page
- **THEN** the app says that what is in it stays, and brings it back with "Undo"

#### Scenario: A part whose place is gone

- **WHEN** nothing stands any more where a part leads, or this person may not see it
- **THEN** the part says so in its place, and the rest of the page is as before

### Requirement: A page has tabs

The tabs of a page SHALL stand below its title. The first one has the properties, the comments and the text before the first heading that is a tab. Whatever a person does in one tab MUST NOT change the text of another.

#### Scenario: A page with two tabs

- **WHEN** Ana opens a page with the tabs "Lots" and "Germination tests"
- **THEN** it begins at "About". A press on "Lots", or the arrow keys, shows only the text of that tab, and a reload and a link show the same tab

#### Scenario: A new tab

- **WHEN** Ana presses the plus behind the tabs, or takes "A tab" from "Add to this page"
- **THEN** she gives it a name and writes in it at once

#### Scenario: The text of another tab stays

- **WHEN** Ana chooses all in one tab and deletes it
- **THEN** the text of the other tabs is as before

#### Scenario: A tab is taken away

- **WHEN** Ana takes a tab away
- **THEN** its text stands at the end of the tab before it, below a heading with its name, and she can undo it

### Requirement: A person says what they need, and an agent suggests the pages

The window for a new page SHALL take the words of a person, and SHALL show which pages an agent would write before it writes one. The person SHALL change that list as they like. Nothing SHALL count before a yes. As long as the server does not know this, the window SHALL not offer it.

#### Scenario: An agent suggests pages

- **WHEN** Ana writes what she needs, chooses an agent and presses "Suggest pages"
- **THEN** the window shows the pages that the agent would write, each with a title that she can change, and no page exists

#### Scenario: Nobody said where the pages go

- **WHEN** Ana presses "Suggest pages" for a page that goes into no other
- **THEN** the agent is asked, and the first page that it suggests stands on its own beside the first places

#### Scenario: The words of a brief are changed

- **WHEN** Ana presses "Change what I said" and sends other words to the same agent and the same place
- **THEN** it is the same brief, with the new words, and no second one waits

#### Scenario: A brief is opened from elsewhere

- **WHEN** Ana presses the row of suggested pages on Today
- **THEN** the window opens with that list, as she left it

#### Scenario: The list is changed

- **GIVEN** three suggested pages
- **WHEN** Ana ticks one off, renames one and adds one
- **THEN** the button says "Write these 3", and the agent writes just those

#### Scenario: The window is closed meanwhile

- **WHEN** Ana closes the window before the agent answers, or loads the page again
- **THEN** the next window leads back to what she asked, and what she changed in the list is there until she leaves the app

#### Scenario: The computer of the agent is off

- **WHEN** the server has not heard of the agent for more than a day
- **THEN** the window says that it begins later

#### Scenario: Other words

- **WHEN** Ana presses "Change what I said"
- **THEN** her words stand in the box again, and the agent suggests anew when she sends them

### Requirement: A page says what kind it is
If a page has a kind, the line below its title SHALL begin with it, and a press there SHALL open the kind. The page SHALL show each property of its kind, also those that it does not have yet. What a person changes about a property of a kind holds for all its pages, so the window of that property MUST say so, and each such act can be undone. A value that does not fit SHALL say what fits, in words. What a person typed MUST NOT be lost by a refusal. On a server without kinds, a page is as before.

#### Scenario: The line below the title names the kind
- **WHEN** Ana opens Black Krim, which is a variety
- **THEN** the line below its title begins with "Variety", with its sign, and a press there opens that kind

#### Scenario: A page lacks something of its kind
- **GIVEN** varieties have a supplier, and Deer Tongue names none
- **WHEN** Ana opens Deer Tongue
- **THEN** the row Supplier is there and empty, and she writes in it like in any other

#### Scenario: A property for all pages of a kind
- **WHEN** Ana presses "Add a property" on a variety, chooses "Number" below "For all varieties", and types "Height"
- **THEN** each variety has Height, and one press on "Undo" takes it back. If the server refuses it, the name that she typed is still there

#### Scenario: The name of a property of a kind
- **WHEN** Ana presses the name "Stock" of a variety
- **THEN** the window has "All about Variety", and says that a change here holds for all varieties. "Take off" takes it off all of them, and can be undone. Whoever may not change the kind sees neither the box for the name nor "Take off"

#### Scenario: A value does not fit
- **GIVEN** Germination goes from 0 to 100
- **WHEN** Ana writes 140 there
- **THEN** nothing is written, and the app says "Germination goes from 0 to 100" and what to do, without the address of the page. A page that already says 140 shows this beside the value

#### Scenario: The right value comes after a wrong one
- **GIVEN** the app says that 960 does not fit
- **WHEN** Ana writes 96 there, or presses Escape
- **THEN** the words about 960 are gone. What something else said meanwhile stays

#### Scenario: A refusal is closed
- **GIVEN** the app says that 960 does not fit, and 960 still stands in the box
- **WHEN** Ana closes these words, or presses elsewhere
- **THEN** 960 is not sent again, and stays in the box until she changes it

#### Scenario: What a page rests on has its title
- **GIVEN** a page that rests on Black Krim, which has changed
- **WHEN** Ana opens it
- **THEN** it says "Black Krim, which it rests on, has changed", with the title as the link

#### Scenario: Pages that lead to this one by their kind
- **WHEN** Ana opens Saltwater Farm, which two varieties name as their supplier
- **THEN** below its text stands "Varieties" with these two, and a press opens one

### Requirement: A space from before opens as it was
A space that an earlier release made SHALL open with all its pages, versions, comments, answers, tasks and its trash. To open it MUST NOT store anything, and people SHALL go on where they stopped.

#### Scenario: A space from before
- **GIVEN** a space made by 0.1 with a page that was approved and changed, a comment on marked words, a no with a reason, a page in the trash, and a task
- **WHEN** Ana opens it with the new program
- **THEN** all of it is there, the comment is a thread that she can answer and resolve, and no version was added by looking
