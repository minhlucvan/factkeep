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

### Requirement: Mandates stand in their tree
The list SHALL show an inner mandate below the one around it, those of a plugin together under the name of the plugin, and where each came from. The page of an inner one SHALL show the limits of each one around it, and why one of them holds what it would accept.

#### Scenario: A list with inner mandates
- **GIVEN** a mandate for all prices, one for tea inside it, and two of a plugin
- **WHEN** a person opens the list
- **THEN** the one for tea stands below the one for all prices, and the two stand under the name of the plugin

#### Scenario: The limits around an inner one
- **GIVEN** a mandate of 10 changes a day inside one of 100
- **WHEN** a person opens the inner one
- **THEN** the page shows both limits, and says that each of the two has to say yes
