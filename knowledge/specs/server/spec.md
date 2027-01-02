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
A person SHALL sign in once with the own key of a person, sent as a sign-in link or posted to the sign-in page, and get a cookie that scripts cannot read. The sign-in page MUST NOT show a field for a key: it SHALL tell a browser that is not signed in to open or ask for the sign-in link that the space's owner sent. A request with a cookie that could change something MUST have the origin of the server itself.

#### Scenario: A person signs in
- **GIVEN** a person's key and a browser with no session
- **WHEN** the person opens the sign-in link that carries that key behind `#`, uses the page, and signs out
- **THEN** the sign-in page has no field for a key and names no key, requests with the cookie work as with the key until then, and not after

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

### Requirement: A computer gets a login that cannot decide
The server SHALL swap a person's key for a login of one computer, with the same name and workspace, at most the role `work`, and an end after at most 90 days. This login MUST NOT approve, refuse, answer for a person or manage keys, whatever the role of the person.

#### Scenario: Someone who may manage logs in
- **WHEN** a key of a person with the role `manage` is swapped for the login of a computer, and that login is tried with every route and tool
- **THEN** it can read, propose and ask for tasks under the name of the person, and is refused wherever something is decided or keys are managed

#### Scenario: A login is not swapped again
- **WHEN** the login of a computer or the key of an agent asks for the login of a computer
- **THEN** it is refused, so nobody makes a login last longer than its 90 days

#### Scenario: A person looks from their computer at what waits
- **WHEN** the login of a computer asks for the inbox, and its person may approve
- **THEN** it also gets what waits for a person and the address of the page where they decide, and still decides nothing. The login of someone who may only work, and every agent, gets neither

#### Scenario: Two computers of one person
- **WHEN** a person logs in on two computers and gives one of them a name
- **THEN** their list of logins shows that name and the date of each, and nothing about the other computer that they did not type

### Requirement: An agent gets its own name through its owner
With the key or the login of a person who may work, the server SHALL make a key for a name below `agents/`, with at most the role `work` and in the same workspace. It SHALL keep who the owner is. The key of an agent MUST NOT make a key.

#### Scenario: An agent of someone who is logged in
- **GIVEN** the login of a person on a computer
- **WHEN** an agent asks for the free name `agents/researcher`
- **THEN** it gets a key of its own, its work carries that name, and the server names the person as its owner

#### Scenario: The name belongs to someone else
- **GIVEN** an agent `agents/researcher` of one person, whose key may have ended
- **WHEN** another person who may not manage asks for that name
- **THEN** it is refused, and the message says to choose another name

#### Scenario: The name was made by hand
- **GIVEN** a name with a key that was made with the command of the server, or with instructions that someone else put up
- **WHEN** a person who may not manage asks for that name
- **THEN** it is refused, and a person who may manage gets it

#### Scenario: A name is taken while others use it
- **GIVEN** a name with good keys of its owner or made by hand
- **WHEN** a person who may manage takes it
- **THEN** those keys go on, and the answer says whose they are, how many there are and how to end them

#### Scenario: Two ask for one free name
- **WHEN** two people ask for the same free name at the same time
- **THEN** one of them owns it, and the other is refused

#### Scenario: Someone who may only read
- **WHEN** a person with the role `read` asks for the name of an agent
- **THEN** it is refused

#### Scenario: An agent asks for another agent
- **WHEN** the key of an agent asks for a name of an agent, also for its own
- **THEN** it is refused

#### Scenario: Names without end
- **WHEN** a person who owns 200 names asks for one more
- **THEN** it is refused, and the message says so

### Requirement: Logging in again gives no larger share
All logins of one person under one name SHALL share the limits of one key, and all names and computers of one person SHALL have a limit together that leaves room for others. One person MUST NOT have more than 1,000 logins that are good.

#### Scenario: Someone logs in again and again
- **WHEN** a person uses many logins of one name, or many names, at the same time
- **THEN** they get no more than one name, or one person, may have, and another person is answered meanwhile

#### Scenario: One login of a busy name ends
- **GIVEN** two logins of one name, of which one asks without a pause
- **WHEN** the other one is ended
- **THEN** it is refused within a few seconds, and the first goes on

#### Scenario: Logins without end
- **WHEN** a person who has 1,000 good logins asks for one more, for a computer or an agent
- **THEN** it is refused, the message says how to make room, and after one is ended there is room again

### Requirement: What came from a key ends with it
A key SHALL be good only as long as the key that it came from.

#### Scenario: A person leaves
- **GIVEN** a person with a login on two computers and agents on both
- **WHEN** their own key is ended
- **THEN** every login and every agent that came from it is refused within a few seconds, also a request that waits

#### Scenario: One computer is lost
- **WHEN** the login of one computer is ended
- **THEN** the agents of that computer are refused, and those of the other go on

### Requirement: Only people sign in to the page
The page for signing in SHALL take only the own key of a person. It MUST NOT show a field for a key: a browser that is not signed in is told to open or ask for the sign-in link that the space's owner sent.

#### Scenario: An agent tries the page
- **WHEN** the key of an agent or the login of a computer is sent to the page for signing in
- **THEN** it gets no cookie, and the page says how an agent logs in

### Requirement: Old keys stay good
A server SHALL bring the keys of an older version to the new format at its first start, and each SHALL keep its name, role and end.

#### Scenario: A server is updated
- **GIVEN** a folder with good and ended keys from the version before
- **WHEN** the new version starts on it
- **THEN** the good keys work, the ended ones do not, and none has an owner

### Requirement: A space and a person can be renamed
A person who may manage a space SHALL be able to rename it, with the title rule of the first space. A person SHALL be able to change their own name with their own key only; an agent or the login of a computer MUST be refused. A taken or unfit name MUST be refused. A rename SHALL move every key, owner reference and personal state row of the person in one step, keep key ids, and leave the author on old facts.

#### Scenario: The space is renamed
- **GIVEN** a space and a person who may manage it
- **WHEN** the person renames the space
- **THEN** `/v1/me` and `/v1/spaces` give the new name to everyone in it, a workspace made by hand has one too, and a title that the first space would not take is refused in those words

#### Scenario: Someone who may not manage renames no space
- **GIVEN** a person who may only read or work, and an agent
- **WHEN** each tries to rename the space
- **THEN** each is refused, and the name stays

#### Scenario: A person renames themselves
- **GIVEN** a person with keys, a computer login, an agent and another person in the space
- **WHEN** they rename themselves
- **THEN** `/v1/me`, `/v1/spaces`, `/v1/members`, the owners of the agents and the logins show the new name, every key of theirs has it, and a person who may only read can do the same for their own name

#### Scenario: Only the person changes their own name
- **GIVEN** the login of a computer and the key of an agent
- **WHEN** each tries to rename the person that they belong to
- **THEN** each is refused, and the name stays

#### Scenario: A name that is already taken is refused
- **GIVEN** another key in the workspace with a name, also one that ended, and a key with that name in another workspace
- **WHEN** a person tries to rename themselves to it
- **THEN** a name that another key here has is refused and nothing changes, a name that only another workspace has is free here, and the same name again changes nothing

#### Scenario: A name that does not fit is refused
- **WHEN** a person types a name that the first person would not take
- **THEN** it is refused in those words, and the name stays

#### Scenario: A rename keeps what the person had
- **GIVEN** a person with a favourite, a task put aside, a task taken for a day and what they saw
- **WHEN** they rename themselves
- **THEN** what they keep at hand and put aside is still theirs under the new name, and every row that named them, including what they saw, what they took for a day and when they were heard, has moved

#### Scenario: A rename keeps the old author in history
- **GIVEN** a page that a person wrote before they renamed themselves
- **WHEN** anyone reads its versions
- **THEN** the author is the name that stood on it when it was written

#### Scenario: The old key and session go on after a rename
- **GIVEN** a person with a key and a signed-in browser
- **WHEN** they rename themselves
- **THEN** both still work with the same key id, the browser's `/v1/me` gives the new name, and it still reads and writes
