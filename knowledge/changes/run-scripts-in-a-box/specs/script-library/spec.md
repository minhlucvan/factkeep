# Spec Delta

## Purpose

What scripts can use inside the box, so that short scripts give exact answers with their origin, and go on giving the same ones after an update.

## ADDED Requirements

### Requirement: Helpers are inside the box
Every module that a script can load SHALL run under the same limits as the script and reach nothing more. A script MUST be able to load only the modules of the box and files that lie beside it.

#### Scenario: A helper works for too long
- **WHEN** a script gives a helper so much text that it passes the limit of steps
- **THEN** it ends at that limit, as if the script itself had done the work

#### Scenario: Another module
- **WHEN** a script loads `fs`, an address, or a file outside its folder
- **THEN** it does not start, and the error lists the modules that there are

### Requirement: A script says what it needs
A script SHALL be able to name the fields it wants, facts of other scopes, the time and a start value. Factkeep MUST read all of this before the script starts, with the rights of whoever asks, or of the person who approved it.

#### Scenario: A second source
- **GIVEN** a check that names `shop/supplier` as something it also needs
- **WHEN** it runs for a tea
- **THEN** it has the supplier's facts beside the change, and the answer names their versions

#### Scenario: Without the right
- **GIVEN** an agent whose task lies in `shop`, and a script that also needs `staff/pay`
- **WHEN** the agent asks with it
- **THEN** it does not start, and the error names that scope

#### Scenario: A field that was not named
- **WHEN** a script reads a field that it did not name among its needs
- **THEN** it ends with an error that names the field and says where to add it, and does not go on with nothing

### Requirement: Helpers never guess
A helper that can read its input in two ways SHALL end with an error that names both and says how to choose.

#### Scenario: A comma
- **WHEN** a script reads the number "1,234" without saying what the comma means
- **THEN** it ends with an error that shows 1234 and 1.234 and how to say which

#### Scenario: A day
- **WHEN** a script reads the date "03/04/2026" without a form
- **THEN** it ends with an error that names 3 April and 4 March

### Requirement: Sums are exact
Arithmetic of the box SHALL be that of decimal numbers. A result that JavaScript cannot hold MUST come back as text, and a division MUST ask for the number of places.

#### Scenario: Cents
- **WHEN** a script adds 0.1 and 0.2 with the helper
- **THEN** it gets 0.3

#### Scenario: A third
- **WHEN** a script divides 1 by 3 without a number of places
- **THEN** it ends with an error that asks for it

### Requirement: What is read keeps its words
Whatever a helper reads from a text SHALL come with the exact words and their place. A fact made from it MUST carry these words as its quote.

#### Scenario: A price in a sentence
- **GIVEN** an item that says "Tea now costs 4,00 EUR."
- **WHEN** a script reads the amounts and makes a fact of the first
- **THEN** the fact has the value 4, the unit EUR, and the quote "4,00 EUR"

### Requirement: The box and Factkeep agree
Where a helper does what Factkeep does itself, both SHALL give the same answer.

#### Scenario: Words without accents
- **GIVEN** 1,000 invented words with and without accents
- **WHEN** a search and a script compare them
- **THEN** both find the same pairs

### Requirement: An update changes no answer in silence
A new version of the box SHALL give the same answers as the one before for the scripts that are kept as examples. A mended answer MUST be named in the notes of the release, and the facts made by the older version MUST be listed when someone asks.

#### Scenario: A mistake is mended
- **GIVEN** 3 facts that a script made with a box that rounded wrongly
- **WHEN** the mended box is there
- **THEN** the 3 facts are unchanged, and one command lists them with the version that made them

### Requirement: A deciding script shows its cases
A script that a mandate, a source, a trigger or a playbook uses SHALL have cases that pass. A check MUST have one that says yes and one that does not. Whoever approves it SHALL see the cases before the code.

#### Scenario: A case fails
- **WHEN** someone hands in a check of which one case fails
- **THEN** it is refused, and the message shows what was expected and what came

#### Scenario: Only the good case
- **WHEN** someone hands in a check whose cases all say yes
- **THEN** it is refused, and the message asks for a case that it must stop

### Requirement: The guide is true
Every function of the box SHALL have a description, its types and an example in one place, from which the guide and the help on the command line are made. Every example MUST run and give what stands beside it.

#### Scenario: An agent looks something up
- **WHEN** an agent asks for the help of one module
- **THEN** it gets the functions of that module with an example each, and nothing of the others

#### Scenario: A function without an example
- **WHEN** someone adds a function without an example or without cases
- **THEN** the check of the repository fails and names the function
