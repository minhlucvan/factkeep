# server Specification

## Purpose

One server on which teams of agents and people share facts, files and tasks, with nothing but a key, and on which no team can see or change what belongs to another.

## Requirements

### Requirement: A key opens one workspace
A request SHALL be answered only with a key that is known and has not ended. The key alone SHALL decide the workspace, the name and the role, and no request MUST reach another workspace. Every refusal of a key SHALL look the same.

#### Scenario: Two teams use one server
- **GIVEN** two workspaces with facts and files of their own
- **WHEN** a key of the first uses every route and tool with the names, commits and hashes of the second
- **THEN** no answer holds or confirms anything of the second, and nothing in it changes

#### Scenario: A key is not good
- **WHEN** a request has no key, an unknown one, one that was ended or one whose days are over
- **THEN** each gets the same refusal

#### Scenario: A key is ended while the server runs
- **GIVEN** a request that waits for news
- **WHEN** its key is ended with the command
- **THEN** the next request is refused, and the waiting one gets the same refusal within a few seconds

#### Scenario: A key ends while its request is still coming
- **GIVEN** a commit and a file of which only a part has come
- **WHEN** the key is ended and then the rest comes
- **THEN** both are refused, and nothing is written

### Requirement: A key is shown once
A key SHALL hold 256 random bits and be printed once, when it is made. The server SHALL keep only its SHA-256, and MUST NOT write a key to a file, a log or an answer.

#### Scenario: Someone reads the folder
- **WHEN** keys were made and used, and every file and the log of the server are searched for them
- **THEN** no key is found, and the list of keys shows names, roles and ends

### Requirement: The role decides what is written
The server SHALL put the name of the key on every commit. With `read`, nothing can be written. With `work`, a commit SHALL hold only proposals. No raw commit MUST touch `sys` or anything below it, whatever the role. A key for a name below `agents/` SHALL have at most `work`.

#### Scenario: An agent tries to accept
- **WHEN** a key with `work` writes an accepted fact by the store route, by the MCP tool and by a push
- **THEN** each is refused, and a push without a status is stored as proposed

#### Scenario: Someone writes under another name
- **WHEN** a commit names another agent or person as its author
- **THEN** the stored author is the name of the key

#### Scenario: Someone goes around the tasks
- **WHEN** a key with any role commits a fact at `sys` or below it, such as a task, a lock or a review
- **THEN** it is refused

#### Scenario: A program without a name claims
- **WHEN** a program claims a task over plain HTTP and gives no name for itself
- **THEN** it is refused and told which header to send, since another program with the same key could take its claim

#### Scenario: A program of someone else works as an agent
- **WHEN** a program claims a task over plain HTTP with the key of an agent that has an approved version
- **THEN** the answer names that version and each of its files with hash and size, and the program can get them

#### Scenario: Someone writes what a task has locked
- **WHEN** a claimed task has locked a fact, and a program with any key writes that fact with a plain commit
- **THEN** the server refuses it and names the task, and takes it once the task has ended

#### Scenario: A key for an agent is made too strong
- **WHEN** someone makes a key for `agents/x` with the role `approve`
- **THEN** it is refused and says why

### Requirement: Files are known by their hash
The server SHALL keep a file only if its bytes have the hash in its address, and SHALL give it only to its workspace, as a download that no browser runs.

#### Scenario: A file is sent and read
- **WHEN** an agent sends a file twice, asks if it is there, and reads it
- **THEN** it is kept once, and the bytes are the same

#### Scenario: The bytes are wrong
- **WHEN** the bytes have another hash, stop too early, or are more than the limit
- **THEN** it is refused, and nothing of it is kept

#### Scenario: Something else lies in the place of a file
- **WHEN** someone who can write to the folder puts a link in the place of a file
- **THEN** the server does not send what the link names, and a backup stops and says where the link is

#### Scenario: The address is no hash
- **WHEN** an address holds a path, dots, capital letters or a wrong length
- **THEN** it is refused, and no file outside the workspace is touched

### Requirement: One bad client harms nobody else
The server SHALL limit the size of a request, the time it may take, and how many run at once, and SHALL answer others meanwhile.

#### Scenario: A client is slow
- **WHEN** many clients open connections and send a header or a body one byte at a time
- **THEN** they are cut off after a limit, and other requests are answered meanwhile

#### Scenario: Clients without a key take every place
- **WHEN** clients that never finish a header take every place, again and again
- **THEN** a new client gets in at once, because the one that has waited longest without a good key is closed, and a client that showed a good key keeps its place

#### Scenario: A request is cheap to send and dear to answer
- **WHEN** a request asks for far too many tasks, or for more than an answer can carry
- **THEN** it is refused at once and says how to ask for less

#### Scenario: One key has a thousand instances
- **WHEN** 1,000 instances with one key wait for tasks at the same time, and tasks are made
- **THEN** all of them wait without a refusal, other requests are answered meanwhile, and each task is done once

#### Scenario: A body is huge
- **WHEN** a request sends more than the limit, with or without saying its length
- **THEN** it is refused as too large, and the server uses no memory for the rest

### Requirement: One server for one folder
A second server on the same folder MUST be refused. An address that other computers can reach MUST be refused unless the person says that a proxy does TLS.

#### Scenario: A second server is started
- **WHEN** a server runs on a folder and another is started on it
- **THEN** the second ends with a message, and the first goes on. After the first is killed, a new one can start

#### Scenario: The address is open to others
- **WHEN** someone starts the server on `0.0.0.0` without `--behind-tls-proxy`
- **THEN** it is refused and says why

### Requirement: Stopping loses nothing
On a signal to stop, the server SHALL take no new requests, end those that wait, and finish those that run. A commit or file that was answered SHALL be there after the program or the computer stops at any moment.

#### Scenario: The server is told to stop
- **GIVEN** a request that waits and one that writes
- **WHEN** the server is told to stop
- **THEN** the write is finished and answered, the waiting one ends without news, and the program ends with 0

#### Scenario: The server is killed
- **WHEN** it is killed again and again while agents write facts and files
- **THEN** after each start every answered write is there once, and no half file is offered

### Requirement: A backup can be made while it runs
The backup command SHALL make a copy that a server can run on, with every file that its facts name, while others write.

#### Scenario: A backup is made under load
- **WHEN** a backup is made while agents write facts that name files
- **THEN** a server starts on the copy, and every fact in it has its files

### Requirement: The log tells no secrets
The server SHALL write one line for each request with the route, the result, the time and the name of the key. It MUST NOT write a key, a query, the key of a fact or any content. Only when the storage is damaged MAY a line name the fact that cannot be read.

#### Scenario: Someone reads the log
- **WHEN** requests with secret words in the address, the query, the headers and the body were made
- **THEN** the log has one line for each, and none of the words

### Requirement: People sign in with their key
A person SHALL sign in once with a key and get a cookie that scripts cannot read. A request with a cookie that could change something MUST have the origin of the server itself.

#### Scenario: A person signs in
- **WHEN** a person sends a good key to the sign-in page, uses the page, and signs out
- **THEN** requests with the cookie work as with the key until then, and not after

#### Scenario: A signed-in person goes away
- **WHEN** a person signs in without TLS and sends nothing for more than 8 hours
- **THEN** they must sign in again, and in any case after 7 days

#### Scenario: Two servers run on one computer
- **WHEN** a person signs in to two servers on different ports of one computer with one browser
- **THEN** both stay signed in, and the cookie of one does not open the other

#### Scenario: Another page uses the cookie
- **WHEN** a page of another origin, or one that hides its origin, sends a write with the cookie
- **THEN** it is refused, and nothing changes

#### Scenario: The key of a signed-in person is ended
- **WHEN** the key is ended
- **THEN** the next request with the cookie is refused
