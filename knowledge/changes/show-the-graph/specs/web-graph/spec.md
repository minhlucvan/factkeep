## ADDED Requirements

### Requirement: A person moves around a space as a graph
The app SHALL have a page "Graph", below "Today" in the list at the side, that draws the things of a space and the lines between them. It draws only what the server sent, and the server sends only what this reader may see. It SHALL load only when it is opened.

#### Scenario: Opening the graph
- **WHEN** a person opens "Graph"
- **THEN** the pages and the values stand near the others of their place, with a line for each "rests on" and each link, and the page says how many things and lines are shown

#### Scenario: Looking for one thing
- **WHEN** a person types a part of a name and presses Enter
- **THEN** the first thing that was found is chosen, stands in the middle, and what is known of it stands beside the graph

#### Scenario: Someone without a mouse or without the picture
- **WHEN** a person uses only the keyboard or a screen reader
- **THEN** every thing can be found and chosen, and what it rests on, what follows from it and where it leads stand as lists of buttons beside the graph

#### Scenario: The address of the graph
- **WHEN** a person opens a page from the graph and goes back
- **THEN** the same thing is chosen, in the same view

#### Scenario: A page has a sign of its own
- **WHEN** someone gave a page a sign
- **THEN** the page has this sign in the lists, in a trace, and on the map as soon as it is large enough there, in the colour that it would have as a dot

### Requirement: The graph shows what needs a look
The graph SHALL have five views: everything, what waits for this person, what is out of date, what is not approved yet, and what is not connected. Each says how many things it has. For what waits, the graph and Today SHALL use the same words and show the same number.

#### Scenario: What waits and what is out of date
- **WHEN** a person who may say yes opens the view "Waits for you", and then "Out of date"
- **THEN** the first holds what waits, together with all that rests on it, and its number counts only what waits. The second holds all that is out of date, also what waits too

#### Scenario: The graph and Today say the same
- **GIVEN** a person who changed a page after their own yes, so that Today says that nothing waits, and an agent that asks them something
- **WHEN** they look at the graph
- **THEN** the page does not wait there and says that nobody approved this version, the number beside "Waits for you" is the one of Today, and the view says how much of it is in Today alone

#### Scenario: A value that nobody is asked about
- **GIVEN** a value that an agent changed after a yes, and about which Today asks nobody
- **WHEN** a person looks at it in the graph
- **THEN** it does not say that it waits for them. It stands in the view "Not approved yet" with the approved number and the new one, and a person who may approve can say yes or no there

#### Scenario: Names and no addresses
- **GIVEN** a page with a link to a supplier and with a person in its properties
- **WHEN** somebody chooses it in the graph
- **THEN** the title of the supplier and the name of the person stand there, and no address

#### Scenario: Nothing leads there
- **WHEN** no line of the kinds that are shown begins or ends at a thing
- **THEN** that thing stands in the view "Not connected"

#### Scenario: A kind of thing is hidden
- **WHEN** a person hides tasks, a place or a kind of line, and then chooses a hidden thing from a list
- **THEN** that thing is shown again, because nobody can look at what is not there

### Requirement: A trace shows both ways from one thing
The graph SHALL show one thing in the middle, what it rests on to the left and what follows from it to the right, up to three steps each way. Each thing stands there once.

#### Scenario: Things that rest on each other in a circle
- **WHEN** the lines lead back to the thing in the middle
- **THEN** each thing stands in the trace once, and the trace ends

#### Scenario: More than fit in a column
- **WHEN** more than eight things stand in one step
- **THEN** the first eight are shown, those that need a look before the others, and a press shows the rest

### Requirement: A yes in the graph is the yes of the page
A person SHALL say yes or no to a waiting value in the graph with the same act as on its page, for exactly the version that stands before them. A no SHALL need words, and SHALL be offered also where a yes cannot be given yet. The graph SHALL offer neither to a page, because a person reads a page before they decide about it.

#### Scenario: Yes to a value
- **WHEN** a person who may say yes chooses a value that waits and presses "Yes"
- **THEN** the server gets the version and the mark of what was shown, and the graph is drawn with what the server says after it

#### Scenario: No to a value
- **WHEN** a person who may say yes chooses a value that waits, presses "No" and says what is wrong
- **THEN** the server gets the no with these words for that version, as from its page, and the value leads to its page, where a yes can still be given

#### Scenario: A newer version came meanwhile
- **WHEN** the graph shows one version and the value has a newer one
- **THEN** there is no button for the yes or the no until both speak of the same version

#### Scenario: Something below the value moved
- **WHEN** a value that waits rests on something that has a newer version
- **THEN** there is no button for the yes, and the words say why

#### Scenario: What a value that waits has done already
- **GIVEN** a page that rests on the version before the one that waits
- **WHEN** a person chooses the value
- **THEN** the page and all that rests on it stand there as out of date already, and nothing says that the yes would make it so

#### Scenario: The way of a new version is red
- **WHEN** a page rests on an older version than the newest, and another page rests on that page
- **THEN** both lines are red, before and after a yes, and a line that holds the newest version is not

#### Scenario: Why a page is out of date
- **WHEN** a person chooses a page that is out of date
- **THEN** it says which value it holds and which is the newest, or, if the change is further below, what changed there

### Requirement: A graph has a size that people can read
The app SHALL draw no part of a graph as if it were the whole.

#### Scenario: A space with too many things
- **WHEN** the server says that the answer is not complete
- **THEN** the page says how many things there are and lets the person choose a place, and draws nothing until they did

#### Scenario: A place is tied to too much elsewhere
- **WHEN** the server gives a place without what it is tied to in other places
- **THEN** the page draws the place and says that these ties are not shown
