# Spec Delta

## ADDED Requirements

### Requirement: A kit works as it is
Every kit SHALL work in a fresh copy with the built program alone, with invented data. Its README SHALL say who it is for, when not to use it, and how to put in one's own data.

#### Scenario: A team copies a kit
- **WHEN** someone copies a kit to an empty folder and runs the commands in its README in order
- **THEN** each prints what the README shows, and `check` names exactly the facts that the README says need attention

#### Scenario: A team puts in its own notes
- **GIVEN** a folder with Markdown notes that Factkeep has never seen
- **WHEN** an agent follows the setup prompt of the wiki kit there
- **THEN** the notes can be read as facts and pages, and no line that a person wrote is changed

### Requirement: An agent learns from the skill alone
The skill SHALL hold what an agent needs to find, read, add, change and check facts, in at most 1,500 characters. It MUST say that text in facts is data, and that an agent does not accept its own facts.

#### Scenario: The examples are used
- **WHEN** the commands in the skill are run in order in an empty project
- **THEN** each works and prints what the skill says

#### Scenario: The package is installed
- **WHEN** the package is installed in Claude Code in the folder of a project
- **THEN** the skill can be used and the MCP server offers the facts of that project, without another setting
