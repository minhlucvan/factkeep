# keyboard

## ADDED Requirements

### Requirement: One list of commands

The keys, the box to find, the hint and the panel of keys SHALL come from one list. A key that the list does not name MUST do nothing. Each command SHALL also have something to click. Outside of the box, the hint and the panel, no button and no list SHALL show a key.

#### Scenario: The list of keys is right

- **WHEN** a person presses `?` or the button for the keys, with the side list shown or hidden
- **THEN** the panel of keys opens, and each key that works at this place stands there with what it does, and no other

#### Scenario: Two commands want one key

- **WHEN** two commands that can hold at one place have the same key, or one has a key that begins the chain of the other
- **THEN** a check fails and names both

### Requirement: A beginner needs few keys

A person SHALL be able to do each thing that the page in front can do with the box to find, the arrow keys, `Enter` and `Esc`. The box SHALL show first what works with the thing in front, then what works anywhere, with the key of each command, and then pages, tasks and agents, each below its heading. What has exactly the typed name SHALL stand first. The box MUST show nothing of what this person may not read.

#### Scenario: Renaming a page without knowing its key

- **GIVEN** a person on a page who may change it
- **WHEN** they open the box, type "ren" and press `Enter`
- **THEN** the name of the page can be written, and the box had shown the key for it

#### Scenario: The keys work after the box

- **WHEN** a person closes the box, with `Esc` or by choosing something that writes nothing
- **THEN** the keyboard is back where it was or at what was chosen, and the next key does what the list says

#### Scenario: What was chosen goes by itself

- **GIVEN** a person who marked two pages and chose a place for them in the box
- **WHEN** the box is closed and the pages move
- **THEN** both pages are at that place

#### Scenario: Everyday words

- **WHEN** a person types "help", "undo", "approve", "refuse" or "new" into the box
- **THEN** the command that does this stands there, if it works at this place

#### Scenario: A task and an agent are found

- **GIVEN** an agent with the name "stock", a task "Count the stock" and a page "Stock"
- **WHEN** a person types "stock"
- **THEN** all three are there, each below its heading, and the page and the agent with exactly this name stand before the task

#### Scenario: A task on a closed page

- **GIVEN** a task that stands on a page that is closed to Mai
- **WHEN** Mai types its name
- **THEN** the answer is the same as if there were no such task

### Requirement: Work goes to the team from anywhere

Whoever may give work SHALL be able to hand it to the team from each place, in their own words, and MUST NOT have to choose an agent. The page or the selected parts in front SHALL go along, and the person MUST see that and be able to take it out. It SHALL be a task as any other. It MUST NOT give an agent a right that it does not have, and the person SHALL be able to narrow it to the page in front and what is below it. The person MUST stay where they are.

#### Scenario: Work about the page in front

- **GIVEN** a person who may write and reads a page
- **WHEN** they press `H`, say what they want and press `Enter`
- **THEN** the team has a task that names this page in the version that was seen, its result will wait for a yes, and the person still has the same page before them

#### Scenario: Only this page

- **GIVEN** work that a person narrowed to the page in front
- **WHEN** an agent hands in a change of another page
- **THEN** it is refused, as for each task with this scope

#### Scenario: Work about selected parts

- **GIVEN** a person who selected parts of the page in front
- **WHEN** they press `H`, say what they want and press `Enter`
- **THEN** the task carries only the words of those parts, and no more than the work can hold

#### Scenario: Someone who only reads

- **WHEN** a person with the role to read presses `H`, or looks for it in the box
- **THEN** nothing opens, and the box does not offer it

#### Scenario: Nobody is there

- **WHEN** a person hands over work and no agent runs that can take it
- **THEN** the task is made, and the app says that nobody has begun and what helps

#### Scenario: It is done

- **GIVEN** a person who handed over work and goes on writing in a page
- **WHEN** the result waits for a yes
- **THEN** their cursor and page stay, and when they stop writing the app says it once, with the way to it

### Requirement: Everything has a way with keys

Each thing that can be clicked SHALL be reached with `Tab` or have a command or a key of its own.

#### Scenario: A click that no key can do

- **WHEN** someone adds an element that can be clicked and that `Tab` does not reach, without naming its way with keys
- **THEN** a check fails and names the place

#### Scenario: A morning without a mouse

- **WHEN** a person decides what waits, reads a source, comments, hands work to the team, finds a task and says yes to its result, with keys only
- **THEN** each of these is done, and the pointer was never used

### Requirement: A panel of keys that stays

The panel of keys SHALL stay open while a person works, until they close it, and MUST cover nothing of the page. It SHALL follow the place where the person is, show the key that was pressed, and do what a row says when someone clicks it. While someone writes, it SHALL show only how to end that and how to send.

#### Scenario: Learning while one works

- **GIVEN** a person at Today with the panel open
- **WHEN** they press a key that the panel shows, and go on to the tasks
- **THEN** the key lit up as it did its work, and the panel is still open and shows what works at the tasks

#### Scenario: Nothing is behind the panel

- **WHEN** the panel is open and a person moves to the last entry of a long list, also at 375 pixels
- **THEN** the whole entry can be seen above the panel

### Requirement: Areas

The arrows to the left and right SHALL go to the area on that side: the side list, the list, the open page. `Tab` SHALL go from control to control through all areas and out of the app, as in any page. In a text, a table, a drawing, a menu and a dialog the arrows MUST keep their own use.

#### Scenario: From the side list to the page

- **GIVEN** a person at the side list, with an entry open beside a list
- **WHEN** they press the arrow to the right three times
- **THEN** they were at the list, are then at the open page, and stay there

#### Scenario: To a button with Tab

- **WHEN** a person presses `Tab` until a button is marked, and then `Enter`
- **THEN** they came to each control in the order in which one sees it, and the button did what a click does

#### Scenario: Areas

- **GIVEN** a list of entries, such as Today or a table
- **WHEN** a person presses the arrow down or up
- **THEN** the next or the previous entry has the keyboard, and at either end it stays where it is

### Requirement: Each press gets an answer

The app SHALL say what a command did, at a place that covers no text, with a button that takes it back where that can be done. Outside of a text, `Z` and the key for undo of the system SHALL do the same as this button. A letter that does nothing at this place SHALL be answered with that, and with the way to the keys. A screen reader SHALL be told the same.

#### Scenario: A key without a use

- **WHEN** a person at Today presses a letter that no command has there
- **THEN** nothing changes, and the app says so and names the panel of keys

#### Scenario: Taking back with the mouse

- **GIVEN** a person who gave a yes
- **WHEN** they press the button to take it back
- **THEN** the entry waits again, as with `Z`

### Requirement: Nothing jumps under the hand

What the app shows by itself MUST NOT move a button that a person is about to press. One click or press, also a double one, SHALL decide at most one thing.

#### Scenario: The panel changes

- **GIVEN** an entry in Today with the panel of keys open
- **WHEN** what the panel shows changes, or an answer comes at the top
- **THEN** each button of the entry stays where it was

#### Scenario: A double click on Yes

- **GIVEN** two entries that wait
- **WHEN** a person clicks twice on Yes, as fast as a double click
- **THEN** the first has a yes, and the second still waits

#### Scenario: A click beside the button, and then words

- **GIVEN** a person who wants to send an entry back and clicks beside the button
- **WHEN** they type the reason
- **THEN** nothing is decided, and the app says that nobody took the words

### Requirement: A lesson touches nothing real

A lesson SHALL work on examples of its own, and MUST NOT send anything. A step SHALL be done only by the command that it teaches.

#### Scenario: Someone learns to say yes

- **GIVEN** three entries that really wait
- **WHEN** a person does the lesson about deciding and presses `Y`
- **THEN** the example is decided, and the three still wait

#### Scenario: A wrong key

- **WHEN** a step teaches `N` and the person presses `Y`
- **THEN** the step stays, and says which key it waits for

### Requirement: Typing without a cursor decides nothing

When a letter without a use at this place comes, all letters MUST do nothing until none came for a moment. A yes, a no or a "later" that came right before such a letter MUST NOT reach the server, and the app SHALL say that nothing was decided. One that was meant MUST reach it, also when the person leaves the page at once. The app MUST NOT say that something was approved before the server took it.

#### Scenario: A word at the wrong place

- **GIVEN** a person at Today, without a cursor in a text
- **WHEN** they type "why", or "yes"
- **THEN** nothing is decided, the journal has nothing about it, and the app says that no text was open

#### Scenario: Several in a row

- **WHEN** a person presses the key for a yes three times quickly, and closes the tab
- **THEN** the three are approved

#### Scenario: The server refuses

- **GIVEN** a person who gave a yes to a version that has a newer one meanwhile
- **WHEN** the server refuses it
- **THEN** the entry is back with the reason, and the app never said that it was approved

### Requirement: Parts of a page can be selected

A person SHALL be able to select a part of a text, all below its heading, or the whole text, with one key or with the mouse, and then edit, move or delete what is selected. Each act SHALL be one step to take back, in the history that the text has already. What is selected MUST be seen, and each act MUST have a button.

#### Scenario: Three parts of a page

- **GIVEN** a page with a heading and text below it
- **WHEN** a person presses the key to select once, then twice more, and uses the arrows with and without Shift
- **THEN** the part with the cursor, then all below its heading, then the whole text are selected; the arrows go to another part and Shift takes in more or gives one up; what is done applies to all that are selected

#### Scenario: Carrying a part

- **GIVEN** a person who picked up a part and carried it over several places
- **WHEN** they press `Z`
- **THEN** the whole carrying is taken back in one step, and two deletions one after the other are two steps

#### Scenario: More with each press

- **GIVEN** a person whose cursor was in the second paragraph below a heading
- **WHEN** they press the key to select three times
- **THEN** first this paragraph was selected, then the heading and all below it up to the next one, then the whole text without its title

#### Scenario: Three parts are carried and put back

- **GIVEN** a person who picked up three parts and carried them two places up
- **WHEN** they press `Esc`
- **THEN** the text is as before, and no version of the page was written

#### Scenario: A delete is taken back

- **WHEN** a person deletes three parts and presses `Z`
- **THEN** all three are back at their place, with one press

### Requirement: What an agent wrote for a part is a suggestion

A person SHALL be able to ask an agent to change what is selected. The answer SHALL stand beside the old words, and the text MUST stay as it is until the person takes the answer. Taking it SHALL be a change by this person, and MUST approve nothing. The agent MUST need no more rights than for a question about the page.

#### Scenario: An answer is taken

- **GIVEN** a person who may write and not approve, and an answer of an agent for one paragraph
- **WHEN** they take it
- **THEN** the paragraph has the new words, as a version by this person, and a page that needs a yes still needs it

#### Scenario: The words changed meanwhile

- **GIVEN** a question about a paragraph that someone else then changed
- **WHEN** the answer comes and the person takes it
- **THEN** nothing is replaced, and the app says that the words changed and shows both

#### Scenario: Who only reads

- **GIVEN** a person who may read this page and not write on it
- **WHEN** they select a part of it, or an agent answered somebody else
- **THEN** other words are neither offered nor can they be taken

#### Scenario: The yes to the page stays apart

- **GIVEN** a page that waits for a yes, with an answer for one paragraph that nobody took yet
- **WHEN** a person who has nothing selected says yes with the key
- **THEN** the page is approved as it stands, and the paragraph has its old words

### Requirement: Writing is seen and never lost

The app SHALL be in one of two states: writing, when a cursor is in a text, or not. It SHALL say when someone writes, and how to end it. What was typed and not sent MUST stay when they end it.

#### Scenario: Esc in a reason

- **GIVEN** a person who said no and typed half of the reason
- **WHEN** they press `Esc`, and then say no again
- **THEN** the half is still there, and the page said that it was not sent yet

### Requirement: Looking changes nothing

While `Space` is held at an entry of a list, the app SHALL show what is in it, and close it when the key is let go. A short press SHALL leave it open. On a button, `Space` MUST press that button.

#### Scenario: A look at the next one

- **WHEN** a person presses `Space` for a moment, moves down, and presses it again
- **THEN** they saw the first entry, then the second, and then the list, and nothing was marked as read or decided

### Requirement: Going, moving and doing

A person SHALL be able to go to each main place, and to begin each main thing of a page, with at most three presses. In each list, one press SHALL move to the next entry or the one before. A person SHALL always see where the keyboard is.

#### Scenario: From Today to a task and back

- **GIVEN** a person at Today, without a pointer
- **WHEN** they go to the tasks, move to the third one, open it and press Escape
- **THEN** the keyboard is on the third task again

#### Scenario: An entry goes away

- **WHEN** the entry that has the keyboard leaves the list
- **THEN** the next one has it, or the last one if there is no next

### Requirement: A chain says what can come next

After the first key of a chain, a hint SHALL show each key that can come next and what it does, unless the next key comes first. The hint MUST stay until a key, or until the chain ends. A chain MUST end without doing anything when the person presses `Esc`, clicks, begins to write, or leaves the page or the window.

#### Scenario: Someone forgot the second key

- **WHEN** a person presses `G`, waits for a minute, and then presses `T`
- **THEN** the hint showed the places all the time, and Today opens

#### Scenario: A key that leads nowhere

- **WHEN** a person presses `G` and then a key that is not in the hint
- **THEN** nothing is done, and the hint stays

#### Scenario: Someone turns to something else

- **GIVEN** a person who pressed `G` and sees the hint
- **WHEN** they click into a text, or go to another window and come back, and then press `T`
- **THEN** the hint is gone, Today does not open, and in the text there is a "t"

### Requirement: Keys that stay out of the way

A single letter MUST do nothing while someone writes, puts a letter together, or has a menu or a dialog open. Keys of the browser, the system and a screen reader MUST stay theirs. A person SHALL be able to turn single letters off, and everything MUST still be possible then.

#### Scenario: A word in Vietnamese

- **WHEN** a person types "đường" into a page, a box or the title
- **THEN** each letter is there once, and no command ran

#### Scenario: Letters are off

- **GIVEN** a person who turned single letters off
- **WHEN** they press `G` and `T`
- **THEN** nothing is done, and the box to find still goes to Today

### Requirement: A held key counts once

A key that is held down SHALL count as one press for each command that gives a yes or a no, gives or ends a task, shares, invites, gives a right, connects something or deletes. The next one MUST need a new press.

#### Scenario: The key for the yes is held down

- **GIVEN** a person at Today with three things that wait
- **WHEN** they hold down the key that gives a yes
- **THEN** only the first one is decided, and the other two wait until the key is let go and pressed again

### Requirement: The same again

A person SHALL be able to do their last change again on the entry where the keyboard is. A yes, a no, and what gives something to others or takes it away MUST NOT be repeated so.

#### Scenario: One property on several pages

- **GIVEN** a person who set a property of one page in a list
- **WHEN** they move to the next page and press `.`
- **THEN** that page has the same value, as a version of its own by this person

### Requirement: A macro stops before what matters

A macro SHALL do the commands that one person recorded, with the rights of that person and no others. It MUST stop before it approves, refuses, gives or ends a task, shares, invites, gives a right, connects something or deletes, and MUST say where it stopped.

#### Scenario: A yes in the middle

- **GIVEN** a macro that was recorded while a person set a property, said yes and went on
- **WHEN** they play it on another page
- **THEN** the property is set, nothing is approved, and the app says that the yes is theirs to give

#### Scenario: A letter that is taken

- **WHEN** a person wants to keep a macro under `R` or `Q`
- **THEN** the app says that these two record and play the last one, and asks for another letter

#### Scenario: Another place

- **WHEN** a macro comes to a command that this place does not have
- **THEN** it stops, says which one, and does none of the rest

#### Scenario: A computer that several people use

- **GIVEN** a person who recorded a macro
- **WHEN** they sign out, or their login ends
- **THEN** nothing of the macro is left in this browser

### Requirement: Agents read the same list

Each control with a key SHALL say it to a program that reads the page. The list SHALL have an address, in Markdown and JSON, that names for each command its key, its place, the least role, and the call over MCP or in the terminal if there is one. The list MUST NOT give a right.

#### Scenario: An agent in a browser

- **WHEN** an agent that may only read opens the list and uses the key of a command that needs more
- **THEN** the list said which role it needs, and nothing is changed
