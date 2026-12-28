# Spec Delta

## ADDED Requirements

### Requirement: A mandate is changed where it stands
The page of a mandate SHALL show the sentence made from its properties first, then its properties, one line each, and then its words, with the note that the words decide nothing. Whoever may write SHALL change a property or the words where they stand. Several changes SHALL become one version, and the page MUST NOT send any of them before the person saves. A saved change MUST wait for a yes of its own, also when a person who may approve made it, and all that was not changed MUST stay as it was.

#### Scenario: A person changes a limit where it stands
- **GIVEN** an approved mandate of 20 changes a day
- **WHEN** a person writes 50 at that line and another last day, and saves
- **THEN** one new version with both waits for a yes, and until then the mandate accepts 20 a day

#### Scenario: Somebody else changed it in between
- **GIVEN** a person who changed a line and did not save yet
- **WHEN** an agent hands in a newer version, and the person saves
- **THEN** nothing is written, and the page says that it changed

### Requirement: What was typed stays
What a person typed on the page of a mandate and did not save MUST stay there until they save it or leave it, whatever comes meanwhile. A change MUST be made of the version that the person saw. After another version came, or a person said no to theirs, the page MUST show both values of each limit that they typed, and MUST NOT save before they went on from the version that stands now. After a no, nothing of the refused version MUST come back with that change.

#### Scenario: Both changed the same limit
- **GIVEN** a version that waits, and a person who typed 50 changes a day there
- **WHEN** an agent hands in a newer version with 70 a day
- **THEN** the page shows 70, and 50 as typed and not saved, and saves only after the person went on from the newer one

#### Scenario: Somebody decided in between
- **GIVEN** a person who typed a limit on a version that waits
- **WHEN** another person says yes or no to that version
- **THEN** what was typed is still there. After a yes it can be saved, and after a no it goes on from the approved version

### Requirement: A yes sees each difference
Before the yes to a newer version, the page of a mandate MUST show each difference from the approved version, whoever made it: the limits with what they were, each check that goes or comes, the title, and that the words are others.

#### Scenario: An agent changed it before
- **GIVEN** an approved mandate, and a version of an agent that waits, with another limit and one check less
- **WHEN** a person changes one more limit and saves
- **THEN** before the yes the page shows all that differs from the approved version: both limits with what they were, and the check that goes

### Requirement: Mandates stand in their tree
The list SHALL show an inner mandate below the one around it, those of a plugin together under the name of the plugin, and where each came from. All of that MUST be told of the approved version, or of the one that waits if there is none. A version that a person refused MUST NOT stand there as one that waits. The page of an inner one SHALL show the limits of each one around it, and why one of them holds what it would accept.

#### Scenario: A list with inner mandates
- **GIVEN** a mandate for all prices, one for tea inside it, and two of a plugin
- **WHEN** a person opens the list
- **THEN** the one for tea stands below the one for all prices, and the two stand under the name of the plugin

#### Scenario: Where one came from
- **GIVEN** an approved mandate that an agent wrote
- **WHEN** a person changes one limit, and another person says no to that
- **THEN** the list says before and after it that it came from the agent, and nothing waits

#### Scenario: The limits around an inner one
- **GIVEN** a mandate of 10 changes a day inside one of 100
- **WHEN** a person opens the inner one
- **THEN** the page shows both limits, and says that each of the two has to say yes

### Requirement: A mandate is called by its title
The app SHALL call a mandate by the title of its page as somebody wrote it, wherever it names one, and its address SHALL stay. Whoever may write SHALL change the title where it stands. A new title SHALL be a new version, which waits for its yes. Until then the app MUST show the approved title. Every link to a mandate in the app SHALL lead to its page under `/trust`.

#### Scenario: A mandate is called by its title
- **GIVEN** an approved mandate at `mandates/tea-prices` with the title "Prices from Harbour Roast"
- **WHEN** an agent hands in a version with the title "Only small prices"
- **THEN** the list, Today and each page that it accepted call it "Prices from Harbour Roast" until a person says yes

#### Scenario: A person writes another title
- **GIVEN** the page of an approved mandate
- **WHEN** a person writes another title where it stands, and saves
- **THEN** one new version waits for a yes, its address is the same, and the page says what it is called until then

#### Scenario: A link leads to a mandate
- **WHEN** a person opens a mandate from the list at the side, from a search or by the address of a page
- **THEN** its page under `/trust` opens
