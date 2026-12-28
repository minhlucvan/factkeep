# Spec Delta

## ADDED Requirements

### Requirement: A page is its own editor
A person who may write SHALL change a page where they read it. Only the parts that they changed MUST differ in the stored text. A part that the editor does not know SHALL be shown and stay as it is.

#### Scenario: A page begins with its own title
- **GIVEN** a page whose text begins with a heading of the same words as its title
- **WHEN** a person reads it
- **THEN** the title stands there once, and the stored text is as it was

#### Scenario: A page is opened and saved
- **GIVEN** pages with front matter, tables, code, comments, links and HTML that people wrote by hand
- **WHEN** each is opened and nothing is changed
- **THEN** no version is written, and the text that would be written is the same byte for byte

#### Scenario: One line is changed
- **WHEN** a person changes one line in the middle of such a page
- **THEN** the new version differs only in that part

#### Scenario: Someone was faster
- **GIVEN** two people who opened the same version
- **WHEN** both save, one after the other
- **THEN** changes to different parts are joined. For the same part the second one sees both and chooses, and no words are lost

#### Scenario: The connection is lost
- **WHEN** the server cannot be reached while a person types
- **THEN** the page says that it is not saved, keeps the words, and saves them when the server is back

### Requirement: Properties are read as a list
The front matter of a page SHALL stand below its title as a list of names and values, always open. A link in a value SHALL lead to its page. What the list cannot show, such as a value of several levels or a note, MUST stand there as it is written.

#### Scenario: A person reads the properties of a page
- **GIVEN** a page with a number, a day, a list, a link to another page, a value of two levels and a note
- **WHEN** a person opens it
- **THEN** each property stands there with its value, the link leads to that page, and the value of two levels and the note stand there as they are written

### Requirement: Names are written for people
The app SHALL call a person, an agent and a folder as people do, and mark which one is an agent. The name for programs SHALL be one press away. Two names that differ MUST not look the same where both stand. No address and no stored name changes.

#### Scenario: A folder has a name with capitals and spaces
- **GIVEN** pages from a folder that is called "How We Work", and a place `price-lists` that is no folder of anyone
- **WHEN** a person looks at the list at the side
- **THEN** the first is called "How We Work", the second "Price lists", and their addresses are as before

#### Scenario: Two places would be called the same
- **GIVEN** a page with the title "Price lists" beside the place `price-lists`
- **WHEN** a person looks at the list at the side
- **THEN** each of the two also shows its name for programs

#### Scenario: A person and an agent have the same name
- **GIVEN** `people/ana` and `agents/ana`
- **WHEN** a person reads who did what
- **THEN** the person is called Ana, the agent ana with the mark of an agent, and a press on it shows `agents/ana`

### Requirement: The side stays calm
The list at the side SHALL stay in sight while a page moves, and all of it SHALL move by itself. An open folder SHALL show its first pages, and more when a person asks. What a person seldom needs MUST stay closed until they open it.

#### Scenario: A folder with many pages is open
- **GIVEN** a folder of 78 pages between two others
- **WHEN** a person opens a page of it
- **THEN** a few of its pages stand at the side, this page is one of them, and the next folder is still in sight. A press shows more

#### Scenario: Someone looks for a page far down at the side
- **GIVEN** a list at the side that is longer than the window
- **WHEN** a person moves it to its end, with the pointer or with the keyboard
- **THEN** all of the list moves, up to the trash, and what has the keyboard is always in sight and covered by nothing

### Requirement: A page has a face
Each page SHALL have a sign above its title, and the same one at the side. It says what the page is, or it is the one that the field `icon` of the page names. Only signs that the app or a font has MUST be drawn, and nothing is loaded for one.

#### Scenario: A page has a face
- **GIVEN** a page, a folder, a table, an agent, and a page whose field `icon` is one emoji
- **WHEN** a person opens them and looks at the side
- **THEN** each has the sign of what it is, and the last one its emoji. A field `icon` that is no sign changes nothing

### Requirement: Values and names of properties can be read quickly
A short value that is a choice in its folder SHALL have a quiet color, the same one wherever the word stands. The word itself MUST always stand there, and be easy to read on its color in light and in dark. A property SHALL be called in words, and the name as it is written SHALL be one press away.

#### Scenario: A value repeats across a folder
- **GIVEN** a folder where several pages have the status `for sale` and others `sold out`
- **WHEN** a person opens one of them, and then the folder
- **THEN** `for sale` stands on the same color in both, `sold out` on another one, and a number on none

#### Scenario: A property has a name for programs
- **GIVEN** a page with the property `stock_g`, and one with both `stock_g` and `stock-g`
- **WHEN** a person reads them
- **THEN** the first says "Stock g", and a press on it shows `stock_g`. The second shows both names as they are written

### Requirement: Times are told as people say them
What someone did SHALL have a time that people say, and the whole one on hover and for a screen reader. A history and an approval SHALL show the whole time.

#### Scenario: A person reads when something was done
- **WHEN** a person reads in the journal what was done five minutes ago, two hours ago, the day before and nine days before
- **THEN** it says "5 min ago", "2 h ago", "yesterday" with the hour, and the date. The history of a page shows the day, the year and the hour

### Requirement: Folders are collections
Pages below one place SHALL be shown as a collection with their properties, as a table, a board, a gallery, a list or a calendar. A person SHALL be able to filter, sort, group and hide, and the view SHALL be there again for everybody.

#### Scenario: A large collection
- **GIVEN** a collection of 5,000 pages
- **WHEN** a person opens it, and searches in it
- **THEN** the first pages are there within a second, and so is what was found

#### Scenario: A table is wider than the window
- **GIVEN** a table with more columns than fit, and one that is empty on each page
- **WHEN** a person looks at it
- **THEN** the table shows that it goes on to the right, the name of each page stays in sight, and the empty column is there only after a press that says its name

#### Scenario: A view is changed
- **WHEN** a person who may write there sorts a view, filters it or hides a property
- **THEN** it is kept for everybody at once. Who may only read has it so for themself, in the address, and nothing is written

#### Scenario: A link brings a changed view
- **GIVEN** an address that asks for another order than the view has
- **WHEN** a person who may write opens it and filters
- **THEN** only this person sees both, until they take them back. What someone else put into an address is not kept for everybody

#### Scenario: A property is changed
- **WHEN** a person moves a page on a board from one group to another
- **THEN** that field of the front matter has the new value, and every other byte of the page is the same

### Requirement: The trash loses nothing
A page in the trash SHALL be in no list and in no search. Its address SHALL say that it is in the trash, and a person who may write SHALL be able to bring it back as a new version.

#### Scenario: A page in the trash
- **GIVEN** a page that was moved to the trash
- **WHEN** a person lists, searches, and then opens its address
- **THEN** only the address shows it, with all its versions. It cannot be changed there before it is brought back, and then its text is the same byte for byte

#### Scenario: A page goes to the trash from the side
- **WHEN** a person who may write moves a page to the trash in the menu of its row, and then presses "Undo"
- **THEN** the page is back as a new version. If someone changed it meanwhile, nothing is undone, and the message says so

#### Scenario: Someone looks for what is in the trash
- **GIVEN** pages and files that were moved to the trash
- **WHEN** a person opens the trash
- **THEN** each stands there with who moved it and when, the newest first. A person who may write brings it back from there, and it leaves the list

#### Scenario: A page is moved to the trash by hand
- **GIVEN** a page that is also a file of a folder
- **WHEN** a person who may write opens the menu of the page
- **THEN** it says before the press that this file moves to the trash of that computer too, and names it. After the press the page has one more version with the same text

### Requirement: A page says what still holds
A page SHALL mark a value that others changed, and say what it was, who changed it and when. An approved page that changed SHALL ask for a new look, but not the person who approved it and made every change since. That person SHALL be told that nobody approved the newest version.

#### Scenario: A price moves below an approved page
- **GIVEN** an approved page that shows a price from another page
- **WHEN** the price changes
- **THEN** the page shows the new price with a mark, and says that it changed since the approval

#### Scenario: Still right
- **WHEN** a person who may say yes confirms that page
- **THEN** exactly this version is approved, and the history shows both decisions. For that person the marks of what they read are gone too, and for others they stay

#### Scenario: A person changes what they approved
- **GIVEN** a page that a person approved, and that rests on nothing that moved
- **WHEN** the same person changes it, or puts an answer into it
- **THEN** neither the page nor Today asks them to look again. The page says that the newest version has no yes yet, and offers one. Everyone else who may approve is asked, and the version that counts is still the approved one
- **AND** Today tells this person in one quiet line how many pages these are, and leads to each. The line asks for nothing and is not counted in what needs their yes. A page leaves it when its newest version is approved

#### Scenario: Nobody else can say the missing yes
- **GIVEN** a page that a person approved and changed since, and no other person who may approve
- **WHEN** this person looks at the page or at a list with it
- **THEN** the list says quietly that the newest version has no yes. The page says which version agents get: of the handbook and of `how-we-work` the approved one, and of every other page the newest one

#### Scenario: A change is not surely their own
- **GIVEN** a page that a person approved
- **WHEN** a version after it was written by an agent, by someone who is not known, or by the program of a folder, also if that program works under the name of this person
- **THEN** it counts as the change of someone else, and this person is asked to look again

#### Scenario: The folder brings a change
- **WHEN** a change comes into a page from a file of the folder
- **THEN** its mark and its line in the history say that it came from the folder, and which login brought it. They name no person, because nobody knows who changed the file

### Requirement: A page gets its yes where it is read
A person SHALL read a page, say yes or no to it and comment on it in one place, in words. What a yes covers and the page does not show MUST stand beside the yes. A yes, a no and a comment SHALL pass the same checks as in the view of versions, and a page that waits for nothing SHALL ask for nothing.

#### Scenario: An ordinary page waits
- **GIVEN** a page with properties and links, and nothing hidden
- **WHEN** a person who may approve opens it from Today
- **THEN** one line above its words says who wrote it and that it waits for a yes, with yes and no beside it, on the page itself and without a warning. The yes counts for exactly the version that was read

#### Scenario: A yes covers more than the words
- **GIVEN** a page with a hidden note, a title of a link, evidence and a source that moved
- **WHEN** it asks for a yes
- **THEN** the note is open, and the others are named beside the yes

#### Scenario: A person scrolls past the yes
- **GIVEN** a long page with a yes and questions below it
- **WHEN** a person scrolls through it, in a wide window or on a phone
- **THEN** the yes and what was said about the page move with the text, and never lie on what stands below them

#### Scenario: Only the program wrote the words beside a page
- **GIVEN** a version that a folder brought, with the words that its program always writes
- **WHEN** a person reads what their yes covers
- **THEN** these words are not named. Any other words are, and so are the same words on a version that no folder brought

#### Scenario: What a yes names is called as people call it
- **GIVEN** a page that was made from the answer of an agent, and rests on another page
- **WHEN** a person reads what their yes covers
- **THEN** the question, the agent and the page stand there with their titles and names, and the names for programs are one press away. A source that is no thing of this space stands as it is written

#### Scenario: A property that changed is told on its line
- **GIVEN** two properties that someone else changed, and one that is gone
- **WHEN** a person opens the page
- **THEN** each changed one says on its own line what it was and who changed it. The one that is gone has no line, so a box below the properties says it

#### Scenario: A person says no to a page
- **WHEN** a person says no without a reason, and then with one
- **THEN** the first writes nothing and asks what is wrong. The second refuses this version, and the page shows the reason

#### Scenario: A comment on some words
- **WHEN** a person selects words of a page and comments on them
- **THEN** the comment stands under the page with these words, until someone settles it

#### Scenario: A page waits for its first yes
- **GIVEN** a page of which no version was approved
- **WHEN** a person who may approve opens it, and then someone who may only read
- **THEN** the first has yes and no in the line above its words, and no way to an older text. The second reads that it waits for a person, and has neither

#### Scenario: Nothing waits
- **WHEN** a person opens a page that is approved and did not change, or that needs no yes
- **THEN** nothing asks for a decision, and yes, no and comments are one press away: a yes, or taking one back, in the menu of the page, and a comment in the box at its end

### Requirement: A link between pages leads there
A link that is written as `[[Name]]`, `[[Name|words]]` or `[[Name#Heading]]`, or as a Markdown link to a path beside the page, SHALL lead to that page of the same space. The name is that of the file, of the page or its title. Of several pages with the name the nearest one is meant. If that is not clear, or there is none, the page MUST say so. The stored text MUST stay as it is.

#### Scenario: A name leads to its page
- **GIVEN** pages of a folder that name each other, with capitals, accents, paths, other words and headings
- **WHEN** a person opens one and presses a link
- **THEN** the page with that name opens, at that heading, and saving the first page without a change writes nothing

#### Scenario: Several pages have the name
- **GIVEN** two pages with one name in different places
- **WHEN** a page names it
- **THEN** the link leads to the one that is nearer. If both are equally near, it says how many there are and leads to a search for them

#### Scenario: No page has the name
- **GIVEN** a name that no page of this space has, but one in the trash, a draft, or a page of another space
- **WHEN** a person opens the page that names it
- **THEN** the words stand there with "no page yet", and nothing tells of the others

### Requirement: Nothing in a page is hidden in silence
An HTML comment SHALL not stand among the words of a page. The page MUST say how many hidden notes it has, and show them in their place when a person asks, because agents read them.

#### Scenario: An order in a comment
- **GIVEN** a page with a comment that gives agents an order
- **WHEN** a person reads the page
- **THEN** one line says that it has a hidden note, and one press shows its words as text

### Requirement: What others wrote can do nothing
Text, names and links from anyone SHALL be shown as text. The rules for scripts and styles of the server MUST stay as strict as they are, and no page SHALL load anything from another address.

#### Scenario: A page tries to act
- **GIVEN** pages with scripts, event attributes, `javascript:` links, styles and pictures from elsewhere
- **WHEN** a person opens and edits them
- **THEN** nothing runs, and the browser asks no other address for anything

### Requirement: Nobody needs a mouse
Everything in the editor and the menus SHALL work with the keyboard and at a width of 375 pixels.

#### Scenario: A phone and a keyboard
- **WHEN** a person makes, moves and changes a page at 375 pixels, and another one with keys only
- **THEN** both can do it, and nothing is cut off
