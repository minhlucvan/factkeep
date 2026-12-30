# Spec Delta

## ADDED Requirements

### Requirement: One folder holds everything
A plugin SHALL be one folder that can hold agents, tools, connectors, mandates, kinds, views and playbooks, in the same forms that a space uses.

#### Scenario: From one space to another
- **WHEN** a person takes the kind Order and its view out of a space as a plugin and adds it to an empty one
- **THEN** both work there, and no page and no name of the first space came along

#### Scenario: Only a kind
- **WHEN** a plugin brings a kind and has no tool
- **THEN** it can be added like any other

#### Scenario: A rule names somebody
- **GIVEN** a plugin was taken out of a space where a rule makes a task for Ana
- **WHEN** a person adds it to another space
- **THEN** they are asked who gets the task there, Ana is not named, and nothing of the plugin begins before each open place has a name

### Requirement: A person knows before the yes
Before a plugin counts, a person who may approve there SHALL read what it brings, reads, changes, sends out and runs, in plain words. Nothing of it MUST run or count before.

#### Scenario: It runs a program
- **WHEN** a plugin has a connector that runs as a program
- **THEN** this stands first, with the sentence that it has the rights of the person, and the connector is off until it is turned on by itself

#### Scenario: More than it says
- **WHEN** a view of a plugin reads a kind that is not listed
- **THEN** the plugin is refused, and the message names the view and the kind

#### Scenario: A mandate comes along
- **WHEN** a plugin brings a mandate
- **THEN** the yes to the plugin does not approve it, and it waits by itself

### Requirement: The yes is for exactly this content
A plugin SHALL be known by its address and the sum of its content. An update MUST wait for a new yes that shows what changed, new rights first.

#### Scenario: The maker was robbed
- **WHEN** somebody puts a harmful version at the same address and with the same number
- **THEN** a space that has the plugin goes on with what was approved

### Requirement: Taking it out harms no page
Taking a plugin out SHALL stop all that it brought and leave the pages of people readable and unchanged.

#### Scenario: Its kind has pages
- **WHEN** a plugin with the kind Order is taken out of a space with 40 orders
- **THEN** the 40 pages keep their words and values, and the page says which kind is missing

### Requirement: It works without us
Adding, updating and making a plugin MUST work with a folder or a Git address alone, without an account or a server of the makers of Factkeep.

#### Scenario: A company of its own
- **WHEN** a company points its space to its own list
- **THEN** people there find those plugins, and nothing asks the public list
