# Spec Delta

## Purpose

How agents write, test and look after the scripts of a space, and which changes reach a person.

## ADDED Requirements

### Requirement: A script and its tests are one version
A stored script SHALL lie in a bundle of its space, beside its rules in plain words, its cases and its sample data. All of them MUST have one version, and an older version MUST keep the cases that it had.

#### Scenario: The code and a case change together
- **GIVEN** version 3 of a bundle
- **WHEN** an agent hands in new code with one case more
- **THEN** version 4 has both, and version 3 still has its own code and cases

#### Scenario: Another space
- **WHEN** someone in another space asks for a script of this one
- **THEN** the answer is the same as for a script that does not exist

### Requirement: Factkeep runs the tests itself
When a version is handed in, Factkeep SHALL run every case in the box. What the author says about the tests MUST NOT count. A version with a case that fails MUST NOT be used anywhere, and the one before MUST go on.

#### Scenario: An agent says that all is well
- **GIVEN** a version with one case that fails
- **WHEN** an agent hands it in and says that all cases pass
- **THEN** it is refused, and the message shows the case, what was expected and what came

### Requirement: A case is not lost unseen
Adding a case SHALL be free. A version that changes or removes a case, or changes the rules in plain words, MUST wait for a person, who sees the old and the new side by side.

#### Scenario: A case is in the way
- **GIVEN** a script that may update by itself
- **WHEN** an agent hands in new code and removes the case that it fails
- **THEN** the version waits for a person, and the removed case stands first

### Requirement: A new version is compared with the approved one
Before a new version of a script that a source uses goes live, it SHALL run on up to 200 recent inputs beside the last version that a person approved. Each answer that differs MUST be listed. With fewer than 20 inputs the version MUST wait for a person.

#### Scenario: Three answers differ
- **GIVEN** 200 recent inputs
- **WHEN** a new version answers 3 of them in another way
- **THEN** whoever looks sees "3 of 200" and the three, with the old and the new answer

#### Scenario: Many small steps
- **GIVEN** a limit of 2 in 100, and an update that changed 1 in 100 since the yes of a person
- **WHEN** the next update changes 2 in 100 others
- **THEN** it is counted as 3 in 100 and waits for a person

### Requirement: Some scripts update without a person
A person MAY allow, with the yes to a bundle, that its cleaning and extracting scripts update by themselves. Such an update SHALL go live only if every case passes, enough planted mistakes are caught, and no more answers differ than the person allowed. It MUST be shown as accepted and never as approved. It MUST NOT change an answer that a person approved or corrected.

#### Scenario: A supplier writes prices in a new way
- **GIVEN** an extracting script whose bundle a person approved with this permission
- **WHEN** an agent hands in a version that adds a case, passes all, and changes 1 of 200 answers with a limit of 4
- **THEN** it goes live, no person is asked, and "Today" has one line about it

#### Scenario: The script asks for more
- **WHEN** a version names another scope or field in `needs`, or changes `plugin.toml`
- **THEN** it waits for a person, also if all cases pass

#### Scenario: A person corrected this price
- **GIVEN** a price that a person corrected to 4
- **WHEN** a new version would read 40 from the same words
- **THEN** it waits for a person, and that price is named

#### Scenario: A bundle that reaches the outside
- **WHEN** someone asks for this permission for a bundle with a tool that has `run` or `agent`
- **THEN** it is refused, and the message says to put the script in a bundle of its own

#### Scenario: A person takes it back
- **WHEN** a person goes back to the version before
- **THEN** that one is live again, no update comes by itself until a person allows it, and the facts that the other version made are listed

### Requirement: A script that decides always needs a person
A new version of a script that a mandate, a trigger or a playbook uses to decide MUST wait for a person. Before that, an agent with another name than the author SHALL write cases from the rules in plain words, without being given the code. The person SHALL see the rules first, then the cases, the answers that differ, and the code last.

#### Scenario: The code and its cases share a mistake
- **GIVEN** rules that say "at most 20 percent, up or down", and a check that looks only at rises
- **WHEN** a second agent writes a case with a fall of 50 percent
- **THEN** that case fails, and the version does not reach a person as ready

#### Scenario: The author writes both
- **WHEN** the author of the code also hands in the second cases
- **THEN** they do not count as the second cases

### Requirement: Weak tests are found
Factkeep SHALL plant small mistakes in a script, such as a comparison turned round, and run its cases against each. It MUST name the mistakes that no case caught.

#### Scenario: Nothing tests the limit
- **GIVEN** a check with a limit of 20 and cases of 1 and 90 percent
- **WHEN** the limit is changed to 40 as a planted mistake
- **THEN** no case fails, and the answer names that line and asks for a case near the limit

### Requirement: A correction becomes a case
When a person corrects a fact that a script made, Factkeep SHALL offer a case with that input and the right answer. If the live version fails it, one task to mend the script MUST be made, and the live version MUST go on until a better one is there.

#### Scenario: A wrong price
- **GIVEN** a price that a script read as 1234 from "1,234 EUR"
- **WHEN** a person corrects it to 1.234
- **THEN** a case with these words and 1.234 waits in one task, with the script and its version

#### Scenario: Nobody can mend it
- **WHEN** three versions in a row fail for the same task
- **THEN** no fourth is asked for, and a person sees the three with their reasons

### Requirement: Cases point to private data
A case SHALL be able to name a fact and its version in place of a copy. The fact MUST be read with the rights of whoever looks at or runs the case. A copy of a script for another space MUST leave out these cases and name them.

#### Scenario: Without the right
- **GIVEN** a case that names a fact which the caller may not read
- **WHEN** the caller runs the tests
- **THEN** that case is counted as not run, its value is not shown, and the whole is not called passed

#### Scenario: Into another space
- **WHEN** a person copies a script with 5 invented cases and 2 that name facts
- **THEN** the copy has the 5, says from where and which version it is, and that 2 cases were left out

### Requirement: A copy outside has no power
A bundle SHALL be able to lie in a folder outside, also in Git. What comes back from there MUST be a new version under the same rules as any other, also if it was merged there.

#### Scenario: Merged in Git
- **GIVEN** a check that was changed and merged in a repository
- **WHEN** the folder is handed in
- **THEN** its cases run, and it waits for a person like every new version of a check
