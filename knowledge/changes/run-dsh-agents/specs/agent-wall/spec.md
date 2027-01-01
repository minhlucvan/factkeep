# Spec Delta

## Purpose

What an agent that runs by itself can reach and use up, and how the computer that it runs on holds it to that, whatever the program of the agent does.

## ADDED Requirements

### Requirement: Two people's words come before a harness runs
A harness SHALL come in a bundle. The runner MUST start it only if a person approved that version of the bundle and the settings of the computer name the bundle, the folders of its program, and a limit of tokens for each day.

#### Scenario: Approved but not allowed here
- **GIVEN** an approved bundle with a harness, and a runner whose settings do not name it
- **WHEN** a task for one of its agents waits
- **THEN** nothing starts, and the runner names the command that allows it

#### Scenario: Another version of the program
- **GIVEN** an approved bundle whose lock file names the exact version of the program and of all that it needs
- **WHEN** the lock file in the folder of the program on the computer is another one
- **THEN** the agent does not start, and the message names both files

#### Scenario: No limit for the day
- **WHEN** the settings name an agent with a harness and no `tokens_per_day`
- **THEN** the runner refuses it and says which line is missing

#### Scenario: A folder with too much in it
- **WHEN** the settings name the home folder of the person, a folder around it, or one with the settings of the runner as a folder of the program
- **THEN** the runner refuses it and says why

#### Scenario: Not on a Mac
- **WHEN** a runner on Linux or Windows should start an agent with a harness
- **THEN** it refuses and says that this works only on a Mac for now

### Requirement: The agent sees only its own folder
The wall SHALL let the agent read and write its own folder, and only read the folders of its program, the programs of the system, and those of Homebrew. It MUST refuse every other file, also by a link, and every service of the computer, such as the keychain, the clipboard and the other apps. All that the agent starts SHALL stand behind the same wall.

#### Scenario: The agent looks around
- **GIVEN** a file in the home folder of the person who runs the runner
- **WHEN** the agent looks for it, and for the settings of the runner, with a shell
- **THEN** it finds neither

#### Scenario: Keys of other programs
- **GIVEN** a program of the person that was started with a key in its environment
- **WHEN** the agent, or a fault in its proxy, asks macOS for the arguments and the environment of that program
- **THEN** macOS refuses, and `runner check` has tried it

#### Scenario: Two agents on one computer
- **WHEN** one agent looks for the folder of another
- **THEN** it does not find it

#### Scenario: A link out of the folder
- **GIVEN** a file beside the folder of the agent
- **WHEN** the agent makes a link to it in its own folder, and a shell that it started reads the link
- **THEN** it reads nothing

#### Scenario: The next session
- **GIVEN** a session that changed the settings in its home folder
- **WHEN** the next one begins
- **THEN** only what the bundle keeps is still there

### Requirement: All traffic goes through the proxy
The agent SHALL reach the network only through the proxy of the runner, on one port of its computer. The proxy MUST answer only who knows its secret word, which is new at each start. The proxy MUST refuse a host that the settings of the computer do not name, and every private or local address, also if an allowed name leads there.

#### Scenario: An allowed host and another one
- **GIVEN** an agent whose settings allow one host
- **WHEN** it asks that host and another one
- **THEN** the first answers, and the second is refused by name in the log of the runner

#### Scenario: A way around the proxy
- **WHEN** the agent calls an address on the internet directly, or a port on the computer of the runner
- **THEN** no connection comes about

#### Scenario: Another program calls the proxy
- **WHEN** a program on the same computer calls the proxy without its secret word, or with that of another agent
- **THEN** the proxy refuses, and nothing reaches the model or Factkeep

#### Scenario: A fault in the proxy
- **GIVEN** the proxy behind a wall of its own
- **WHEN** something makes it look for the files of the person, start a program, or call another port than those of the allowed hosts, the model and Factkeep
- **THEN** macOS refuses, and a proxy without that wall does not begin to answer

#### Scenario: A name leads to a local address
- **GIVEN** an allowed name that now leads to an address of the local network
- **WHEN** the agent asks for it
- **THEN** the proxy refuses

#### Scenario: The bundle wants more hosts
- **GIVEN** a new version of the bundle that names one more host
- **WHEN** a person approves it and the computer has not allowed it
- **THEN** that host is not reached, and `runner allow` shows it as new

#### Scenario: Another host at the same address
- **GIVEN** an allowed host that shares its address with others
- **WHEN** the agent opens a connection to it and asks for another host inside
- **THEN** the connection ends, and the log of the runner names both

### Requirement: The agent never holds a key
The key for the model and the login for Factkeep SHALL be added by the proxy. They MUST NOT be in what the agent can read, in a message, in the live work or in a log. Over the proxy an agent SHALL reach only its own space, with its own login.

#### Scenario: The agent looks for keys
- **WHEN** the agent reads its environment, its files and the answers that it gets
- **THEN** neither the key nor the login is there, and calls to the model and to Factkeep work

#### Scenario: The agent asks for another space
- **WHEN** the agent asks the server for another space, or for a route other than `/mcp`
- **THEN** the proxy refuses

#### Scenario: The model would fetch or run something
- **WHEN** the agent asks for another model, for a tool that the model runs by itself, or for a picture at an address
- **THEN** the call goes to the model that the computer names, without that tool, and the one with the address is refused

#### Scenario: The prompt holds no key
- **GIVEN** a DeepSeek key saved in Vault and an approved window agent
- **WHEN** the server builds the prompt that joins the program, and records the fixed requests for the desktop app
- **THEN** the prompt and the requests hold no FactKeep key, no provider key and no secret-looking token, and the log of the server has none of them either

### Requirement: The limit of the day is held outside
Before each call to the model the proxy SHALL set aside the most tokens that it can use, and MUST refuse the call if the sum of the day would be over the limit. The count SHALL last through a new start of the runner.

#### Scenario: The limit is reached
- **GIVEN** an agent with little left for the day
- **WHEN** it makes a call that could go over the limit
- **THEN** the call does not reach the model, the agent stops, its task is given back, and Today says why

#### Scenario: Many calls at one time
- **GIVEN** an agent with room for one more call
- **WHEN** it makes five at the same moment
- **THEN** one reaches the model

#### Scenario: The runner starts again
- **GIVEN** an agent that used its limit today
- **WHEN** the runner starts again on the same day
- **THEN** the limit is still used up

#### Scenario: One call is too large
- **WHEN** a single call could use more than half of the limit of the day
- **THEN** that call is refused, and the agent goes on with smaller ones

#### Scenario: The model gives no count
- **WHEN** an answer of the model has begun, and comes without a count or breaks off
- **THEN** all that was set aside for it counts as used

### Requirement: Failed calls have a limit of their own
A call that fails at the model before an answer begins SHALL use no tokens of the day, and SHALL count as a failed call. After three in a row the proxy SHALL wait before each further call, up to one minute, until one succeeds. After 100 on one day the agent MUST stop until the next day in UTC. This count SHALL last through a new start of the runner.

#### Scenario: The model asks to wait
- **WHEN** the model answers that there were too many calls, and says how long to wait
- **THEN** the next call goes out after that time, and after one minute at the latest

#### Scenario: A call fails at the model
- **WHEN** the model answers with an error of its own, takes the call and gives no answer, or takes no calls of this account now, such as for too many calls or for money that is missing
- **THEN** no tokens are counted for that call, and it counts as failed

#### Scenario: The model refuses one call
- **WHEN** the model refuses a call for what stands in it
- **THEN** no tokens are counted for it, it is no failed call, and the next one goes out without a wait

#### Scenario: This computer has no network
- **WHEN** a call never leaves this computer, because no connection to the model comes about
- **THEN** no tokens are counted for it, and it is no failed call of the day, but further calls wait as after a failure

#### Scenario: Stop while a call waits
- **WHEN** a person stops the agent while one of its calls waits
- **THEN** the agent stops at once, and that call never goes out

#### Scenario: Several calls fail in a row
- **GIVEN** three calls in a row that failed
- **WHEN** the agent makes the next one
- **THEN** it goes out only after a wait, which grows with each further failure and ends with the first success

#### Scenario: Too many calls failed today
- **GIVEN** an agent with 100 failed calls today
- **WHEN** it makes another one
- **THEN** the call does not reach the model, the agent stops, its task is given back, and its page says that its model failed too often

### Requirement: A refused account ends the work
If the model refuses the key or says that the account has no money, no further call SHALL go out, and the agent MUST stop until a person lets it go on.

#### Scenario: The key is refused or the money is gone
- **WHEN** the model answers for the first time that it does not take the key, or that the account has no money left
- **THEN** no further call goes out, the agent stops by itself, its task is given back, and its page says which of both it was

### Requirement: The computer stays usable
The runner SHALL look about once a second at the memory and the number of programs of an agent, and often at the size of its folder. An agent that goes over a limit MUST be stopped without harm to the runner or to other agents. The runner MUST NOT start one if the disk has less left than its settings say.

#### Scenario: Too much memory or too many processes
- **WHEN** an agent uses more memory than allowed, or starts processes without end
- **THEN** only that agent is stopped, its task is given back with the reason, and another agent goes on

#### Scenario: Too much on the disk
- **WHEN** the folder of an agent grows over its limit
- **THEN** its session is stopped within two minutes, its files stay, and Today says why

#### Scenario: The disk is almost full
- **GIVEN** a computer with less space than the settings want to keep free
- **WHEN** a task waits
- **THEN** no agent starts, and the runner says how much is missing

### Requirement: The walls can be tried
`factkeep runner check` SHALL try each wall from behind it without starting an agent, and say for each whether it held. A wall that did not hold, or that cannot be put up, MUST keep agents with a harness from starting.

#### Scenario: Everything holds
- **WHEN** a person runs the check on a computer that is set up well
- **THEN** each wall is named with what was tried, and nothing was sent to a model

#### Scenario: The network is open
- **GIVEN** a computer whose wall lets the internet through past the proxy
- **WHEN** the check runs, and then a task waits
- **THEN** the check names this wall, and no agent starts

#### Scenario: No wall on this computer
- **GIVEN** a Mac without the program that puts up the wall, or one that does not say which programs stand behind it
- **WHEN** a task waits
- **THEN** no agent starts, and the runner says what is missing

### Requirement: The end takes everything along
When a session ends, for a Stop or by itself, the runner SHALL first close the proxy, and then end all that stands behind the wall of this agent, also what left its group. Right before each signal it MUST make sure that this is still the same program behind the same wall. It MUST NOT end anything else, and a Stop counts as done only when nothing is found there any more. If the runner is killed, another program of ours SHALL do the same.

#### Scenario: Children that left
- **GIVEN** an agent that started a program with a session of its own, without its parent and with an empty environment
- **WHEN** its session ends
- **THEN** that program is gone too, and a program of another agent goes on

#### Scenario: One that was missed
- **GIVEN** a program of the agent that goes on although its session ended
- **WHEN** it calls the model, Factkeep or an allowed host
- **THEN** nobody answers, because the proxy ended first, and the page says that the agent has not stopped yet

#### Scenario: The number of a program is given again
- **GIVEN** a program of the agent that ended after it was found
- **WHEN** the system gave its number to another program before the signal
- **THEN** that one gets no signal
