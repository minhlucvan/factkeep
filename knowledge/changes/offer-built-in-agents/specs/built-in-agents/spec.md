# Spec Delta

## Purpose

Which agents come with the program, how a person takes one, how it runs unless someone chooses otherwise, and what is asked before the first one runs.

## ADDED Requirements

### Requirement: Agents come with the program
The program SHALL offer templates for admin, a researcher, a writer and a builder. An agent made from one MUST be an ordinary agent, whose handbook a person approves and can change.

#### Scenario: A person takes a template
- **GIVEN** a space without a researcher
- **WHEN** a person takes that template and gives it a name
- **THEN** its handbook waits for a yes, and nothing runs before

#### Scenario: The name is taken
- **WHEN** a person takes a template under the name of an agent that exists
- **THEN** it is refused, and the handbook of that agent stays as it is

#### Scenario: A researcher tries to write
- **GIVEN** an agent from the template researcher
- **WHEN** it hands in a page
- **THEN** the server refuses it

#### Scenario: A newer program
- **GIVEN** an agent from a template, whose handbook a person changed
- **WHEN** a newer program brings another text for that template
- **THEN** the handbook of the agent stays as it is

#### Scenario: A template that nobody knows
- **WHEN** someone takes a template that does not come with the program
- **THEN** it is refused, and the templates that there are are named

### Requirement: dsh runs them unless a person chooses otherwise
An agent from a template SHALL run on a runner with the harness that its template names, which is `dsh` unless it says otherwise. A person SHALL be able to choose another harness that comes with the program, with the same yes. A person SHALL be able to choose a window of their own instead, for each agent and at any time. An agent that existed before MUST keep the way it runs.

#### Scenario: The default
- **GIVEN** a runner that allows `dsh`, and an approved agent from a template
- **WHEN** a task for it waits
- **THEN** it is done without a window and without a pasted text

#### Scenario: A person chooses a window
- **WHEN** a person chooses "in a window of my own" for an agent
- **THEN** no runner starts it, and its page shows the text to paste

#### Scenario: A person chooses the program that runs it
- **WHEN** a person says yes to an agent and names the harness that shall run it
- **THEN** its settings name that one. A harness that did not come with the program is refused, and nothing is written

#### Scenario: An agent from before
- **GIVEN** an agent that works in a window
- **WHEN** the program is updated and a runner allows `dsh`
- **THEN** the runner does not start it

#### Scenario: No runner allows it
- **GIVEN** an approved agent from a template, and no runner that may start it
- **WHEN** a task for it waits
- **THEN** its page says what is missing and offers the window, and no other model is used in its place

### Requirement: A person knows what it costs and where the words go
Before the first agent runs with `dsh`, a person SHALL have given a key and a limit for a day, and SHALL have been told that the pages it reads are sent to DeepSeek. The key MUST NOT reach the server.

#### Scenario: The first setup
- **WHEN** a person sets up the first agent that runs by itself
- **THEN** they see where the pages go, and what the limit is in tokens and money, before they say yes

#### Scenario: A yes to more than the handbook
- **GIVEN** an agent whose folder has a file or a setting that neither came with Factkeep nor has a yes already
- **WHEN** a person is about to say this yes, or the one to a window
- **THEN** each such file is named there with a way to read it, and a folder without one says that it came with Factkeep

#### Scenario: Settings that are written in another way
- **GIVEN** settings that name another harness in any way that TOML has
- **WHEN** a person says this yes
- **THEN** that harness is never replaced in silence, and settings that cannot be read are refused

#### Scenario: One yes for all of it
- **GIVEN** a space with admin, and a computer that is set up for it
- **WHEN** a person who may approve says yes in the app
- **THEN** the handbook of admin, its round each morning and the program that runs it are approved in their name, each as a version of its own that can be taken back alone

#### Scenario: Who may say this yes
- **WHEN** an agent, a login of a computer, or a person who may not approve sends this yes
- **THEN** it is refused, and nothing is written

#### Scenario: A handbook that a person changed
- **GIVEN** an admin whose handbook a person changed
- **WHEN** a person says this yes
- **THEN** their words stay, and only what runs it and the skills that were missing are added

#### Scenario: Without a yes
- **WHEN** a person gives no key or no yes
- **THEN** nothing is sent to DeepSeek, and the agent can work in a window

#### Scenario: Where the key is
- **WHEN** a person gives the key at the computer of the runner
- **THEN** no request to the server, no page and no log has it. When the agent's access has a model route and a saved key, the key is not given there at all: the server keeps it sealed in its vault and the computer gets an agent token

### Requirement: One command sets up the computer
A person SHALL set up a Mac for an agent with one command, which asks for each thing in its own terminal. Apart from the login that the person let in, it MUST change nothing on that computer before the first yes there, and MUST NOT take an answer from an agent.

#### Scenario: The questions
- **WHEN** a person runs the command on a Mac that is let in
- **THEN** it asks in this order whether the pages may go to the model of the agent's route, whether it may download the harness and how large that is, for the key only when no model route with a saved key answers for the agent, and for the limit of a day, and then tries the walls

#### Scenario: A no
- **WHEN** the person answers no to one of the first two questions
- **THEN** it ends, downloads nothing after that, writes no settings and says how the agent can work in a window

#### Scenario: No key yet
- **WHEN** the person gives no key
- **THEN** no agent can start, nothing is sent to the model, and the same command goes on from there later. With an agent whose model has a route and a saved key, no key is asked at all

#### Scenario: Another system
- **WHEN** the command runs on Linux or Windows
- **THEN** it changes nothing, and says that a Mac is needed and that a window works everywhere

#### Scenario: An agent runs the command
- **WHEN** an agent runs the command
- **THEN** it is refused before the first question

#### Scenario: Another harness than the approved one
- **WHEN** what was downloaded has another lock file than the program brings
- **THEN** the walls are not tried, and no agent starts

#### Scenario: The Mac starts again
- **GIVEN** a Mac that was set up
- **WHEN** the person logs in on it again
- **THEN** the runner starts by itself, and the command said before how to end that

#### Scenario: A second agent on the same Mac
- **GIVEN** a Mac on which admin was set up
- **WHEN** a person sets up another agent there
- **THEN** one runner serves both, and admin goes on with its round each morning

### Requirement: admin sees only what a person let in
admin SHALL work without a file of the person. The runner SHALL look at a folder that a person named there and keep it in step. A file MUST NOT reach a model before a person said yes to the part that it lies in.

#### Scenario: A folder comes in
- **GIVEN** a folder that a person named at the runner
- **WHEN** admin prepares what comes in
- **THEN** it gets names and counts and no content, and a person says yes to each part

#### Scenario: A part that stays out
- **GIVEN** a part that the person left out
- **WHEN** admin looks for it
- **THEN** it finds neither the files nor their words

#### Scenario: A folder that nobody named
- **WHEN** admin asks the runner for another folder of the computer
- **THEN** it is refused
