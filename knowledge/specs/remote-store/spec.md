# remote-store Specification

## Purpose

Facts on a server, with every promise that a local store makes.

## Requirements

### Requirement: A server is a store like the others
A store at an `https://` address SHALL pass the shared tests of all stores, and every command that reads or writes facts SHALL work with it. Its refusals MUST be the same as those of a local store.

#### Scenario: Another computer writes first
- **GIVEN** two clients of one server that both read version 1
- **WHEN** both write version 2
- **THEN** one is written, and the other gets the conflict with the version that is there

#### Scenario: The server is not there
- **WHEN** a command names a server that does not answer
- **THEN** it ends with an error that names the address, and does not say that there are no facts

### Requirement: A key goes only to its server
The client MUST NOT send a key over an open connection to another computer, to another address than the one it was given for, or into an error or a file that others can read.

#### Scenario: The server sends the client elsewhere
- **WHEN** a server answers with a redirect
- **THEN** the client stops with an error, and the other address gets no request

#### Scenario: The connection is open
- **WHEN** the address begins with `http://` and is not this computer
- **THEN** nothing is sent, and the error says to use `https://`

#### Scenario: A project names another server
- **GIVEN** a project file or the folder of a task that names a server where the person never logged in
- **WHEN** a command runs there, also with a key in the environment
- **THEN** that server gets no request, and the error says how to log in

#### Scenario: An answer would be too large
- **WHEN** the server refuses a question because its answer is too large
- **THEN** the client asks for fewer keys at a time, all at one moment, and only a single fact that is too large is an error

#### Scenario: Others write while many facts are read
- **GIVEN** programs that write to the server without a pause
- **WHEN** a client reads more facts than fit into one question
- **THEN** all parts show the moment at which it began, and it does not wait for the writers to stop
