# Spec Delta

## ADDED Requirements

### Requirement: A place can be strict for facts
In a place whose approved rule has a shape for facts, a new value that is no page MUST be refused if it does not fit, with the field and what to do. Stored facts MUST NOT change. Without such a rule every value SHALL be accepted.

#### Scenario: An agent writes a wrong unit
- **GIVEN** the place `prices`, strict with the unit `EUR`
- **WHEN** an agent writes a price in `USD`, over the command line, MCP and the calls of the server
- **THEN** each is refused, names the unit and the rule, and nothing is written

#### Scenario: The shape gets one more field
- **GIVEN** 200 prices without a field that the next version of the rule requires
- **WHEN** a person tries the rule, approves it, and asks for a check
- **THEN** the try says 200, no price has a new version, and the check lists exactly these

#### Scenario: The rule changes at the same moment
- **WHEN** a rule is approved between the check of a fact and its commit
- **THEN** the fact is checked again before anything is written

#### Scenario: The place is seen in the past
- **WHEN** someone checks the place as of a date before the rule
- **THEN** nothing is listed because of the rule

#### Scenario: A fact moves into the place
- **GIVEN** a price in `USD` outside of `prices`, alone or below a page
- **WHEN** a person or an agent moves it into `prices`
- **THEN** the move is refused and names this fact, and nothing has moved. Facts that fit move

### Requirement: A page is never stopped by a shape
A shape MUST NOT refuse the save of a page, also in a strict place.

#### Scenario: A page stands in a strict place
- **WHEN** someone saves a page with values that do not fit in the place `prices`
- **THEN** it is stored, and the answer has hints

### Requirement: A yes can wait for properties
An approved rule SHALL be able to name properties that a page needs before a yes. A yes to a page without them MUST be refused and name them. A property that is empty on purpose SHALL count as filled only if the rule says so.

#### Scenario: A property is missing
- **GIVEN** a rule that asks for a grower before a yes
- **WHEN** a person says yes to a page without one, in the app, in the review app and over the server
- **THEN** each is refused, says what is missing, and the page still waits. After it is filled the yes counts

#### Scenario: A page was approved before the rule
- **WHEN** the rule comes after the yes
- **THEN** the page is still approved, and the next version needs the property

### Requirement: A move is no way around a gate
An approved page that moves to a place whose rule it does not fulfil SHALL keep its yes, and MUST say what is missing. The person SHALL be told before the move. An agent MUST NOT make such a move.

#### Scenario: An approved page comes into a place with a rule
- **GIVEN** a page that was approved without a supplier, and a folder whose rule asks for one
- **WHEN** an agent, and then a person, moves the page there, alone and with the folder around it
- **THEN** the agent is refused with the reason. The person is told what is missing, and after the move the page is approved, says so, and its next version needs the supplier

### Requirement: A type can ask for properties before a yes
The approved rule of a type SHALL count for all its pages. If the folder has one too, both SHALL count. The page MUST show beside the yes which type it has, where from, and whether that differs from the last yes.

#### Scenario: Both ask
- **GIVEN** a type that asks for a price, and a folder that asks for a supplier
- **WHEN** a person says yes to a product there that has neither
- **THEN** it is refused, and names the price for the type and the supplier for the folder

#### Scenario: An agent takes the type away
- **GIVEN** a page that was approved as a product
- **WHEN** an agent writes `type: note` into it, or changes what its folder gives
- **THEN** the rule of the folder still holds, and the page says beside the yes that it was approved as a product

### Requirement: Only a person makes a rule
A rule SHALL count only in a version that a person approved. Until the next version is approved the one before MUST hold. A place that moves SHALL keep its approved rule without a new yes. A rule MUST read a property by a description that a person approved with it or later.

#### Scenario: An agent opens the wall
- **GIVEN** a strict place
- **WHEN** an agent writes a new version of the rule without the shape, moves the rule or its whole place away, begins the place anew, or puts the rule into the trash, and then writes a value that does not fit
- **THEN** the value is refused, and a person is asked about the change of the rule

#### Scenario: An agent goes around the gate by the description
- **GIVEN** an approved rule that asks for a supplier, and a page without one
- **WHEN** an agent gives the property supplier an older word that the page has, marks it as removed, changes its kind, or describes that word for the first time, and a person then says yes to the page
- **THEN** the yes is refused as before. If a description that differs got there in any way, the person is told so

#### Scenario: A person changes the word
- **WHEN** a person changes the word of that property, and approves the description
- **THEN** a page with the new word gets its yes, and the rule needed no new one

#### Scenario: The place moves
- **WHEN** a person moves the place with its rule elsewhere and back
- **THEN** the rule holds all the time, and nobody is asked for a new yes
