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

### Requirement: Folders are collections
Pages below one place SHALL be shown as a collection with their properties, as a table, a board, a gallery, a list or a calendar. A person SHALL be able to filter, sort, group and hide, and the view SHALL be there again for everybody.

#### Scenario: A large collection
- **GIVEN** a collection of 5,000 pages
- **WHEN** a person opens it, and searches in it
- **THEN** the first pages are there within a second, and so is what was found

#### Scenario: A property is changed
- **WHEN** a person moves a page on a board from one group to another
- **THEN** that field of the front matter has the new value, and every other byte of the page is the same

### Requirement: The trash loses nothing
A page in the trash SHALL be in no list and in no search. Its address SHALL say that it is in the trash, and a person who may write SHALL be able to bring it back as a new version.

#### Scenario: A page in the trash
- **GIVEN** a page that was moved to the trash
- **WHEN** a person lists, searches, and then opens its address
- **THEN** only the address shows it, with all its versions. It cannot be changed there before it is brought back, and then its text is the same byte for byte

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

#### Scenario: The folder brings a change
- **WHEN** a change comes into a page from a file of the folder
- **THEN** its mark and its line in the history say that it came from the folder, and which login brought it. They name no person, because nobody knows who changed the file

### Requirement: A page gets its yes where it is read
A person SHALL read a page, say yes or no to it and comment on it in one place, in words. What a yes covers and the page does not show MUST stand beside the yes. A yes, a no and a comment SHALL pass the same checks as in the view of versions, and a page that waits for nothing SHALL ask for nothing.

#### Scenario: An ordinary page waits
- **GIVEN** a page with properties and links, and nothing hidden
- **WHEN** a person who may approve opens it from Today
- **THEN** its words come first, then what the yes means, then yes and no, on the page itself and without a warning. The yes counts for exactly the version that was read

#### Scenario: A yes covers more than the words
- **GIVEN** a page with a hidden note, a title of a link, evidence and a source that moved
- **WHEN** it asks for a yes
- **THEN** the note is open, and the others are named beside the yes

#### Scenario: A person says no to a page
- **WHEN** a person says no without a reason, and then with one
- **THEN** the first writes nothing and asks what is wrong. The second refuses this version, and the page shows the reason

#### Scenario: A comment on some words
- **WHEN** a person selects words of a page and comments on them
- **THEN** the comment stands under the page with these words, until someone settles it

#### Scenario: Nothing waits
- **WHEN** a person opens a page that is approved and did not change, or that needs no yes
- **THEN** nothing asks for a decision, and yes, no and comments are one press away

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
