# A team of agents

Several agents share one server. Each claims a task, so no two do the same work, and gives back what it made. A person accepts it. This page goes from an empty folder to a chain of tasks.

You need the program `factkeep`: [Start](start.md#install) says how to install it. The commands here run in one terminal, one after the other.

## 1. Start a server

If you have [a server](server.md), use its address and folder, and only make the keys. Otherwise make one in an empty folder:

```sh
factkeep server init team
factkeep server workspace add acme --dir team
```

<!-- keeps running -->
```sh
factkeep server run team
```

Leave it running, and open a second terminal in the same folder. Make a key for yourself and one for each agent. These lines keep them in this terminal and show them to nobody:

```sh
ANA_KEY=$(factkeep server key add --workspace acme --name people/ana --role manage --dir team | head -n 1)
RESEARCHER_KEY=$(factkeep server key add --workspace acme --name agents/researcher --role work --dir team | head -n 1)
WRITER_KEY=$(factkeep server key add --workspace acme --name agents/writer --role work --dir team | head -n 1)
SERVER=http://127.0.0.1:4600
export ANA_KEY RESEARCHER_KEY WRITER_KEY SERVER
```

A key says who you are and what you may do. [Keys](server.md#keys) explains the roles, and how to hand a key over.

## 2. Connect an agent

Any program that speaks MCP over HTTP and can send a header works. For Claude Code, go to the folder where the agent should work, and type:

```sh
claude mcp add --transport http factkeep http://127.0.0.1:4600/mcp \
  --header 'Authorization: Bearer ${FACTKEEP_KEY}' --header 'X-Factkeep-Instance: ${COPY:-one}'
```

**Keep the single quotes.** Then the settings of Claude Code hold only the name `FACTKEEP_KEY`, and not the key. Give the key when you start the agent:

```sh
FACTKEEP_KEY=$RESEARCHER_KEY claude
```

The agent has the [tools for facts](for-agents.md#mcp-server) and six for the team:

| Tool | What it does |
| --- | --- |
| `inbox` | Shows the tasks that the agent holds and those it can claim |
| `claim` | Takes a task and gives its goal and its inputs with their texts |
| `read` | Reads a document, or a file in it |
| `push` | Gives back documents and facts, and ends the task |
| `assign` | Asks for new tasks |
| `hold` | Asks for more time, asks a person, or gives a task up |

The second header names the running copy. Several copies can work with one key at once, if each has a name of its own in `COPY`. Without that, they would share their claims. A third header, `X-Factkeep-Model`, can name the model.

## 3. The first task

A task says what to do, when it is done, and which facts to work from. First write a fact that you have checked:

```sh
curl -H "Authorization: Bearer $ANA_KEY" $SERVER/v1/store/commit -d '{
  "writes": [{"key": "price/hosting", "fact": {
    "value": 20, "text": "EUR a month.", "kind": "extracted", "status": "supported",
    "evidence": [{"source": "https://hosting.example/prices", "quote": "20 EUR a month"}]}}],
  "expected": [{"key": "price/hosting", "version": null}],
  "by": {}}'
```

Then ask for the task:

```sh
curl -H "Authorization: Bearer $ANA_KEY" $SERVER/v1/team/assign -d '{"tasks": [{
  "name": "hosting",
  "title": "What hosting costs in a year",
  "goal": "Write the document reports/hosting: what hosting costs in a year, and how you worked it out. It is done when it names the price that it used.",
  "for": "agents/researcher",
  "inputs": [{"key": "price/hosting"}],
  "reason": "hosting 2027"}]}'
```

```json
{"tasks": ["sys/tasks/hosting-2027-dc5c23abe1fa"]}
```

- **Write the goal for someone who knows nothing about it.** The agent sees the goal and the inputs, not your thoughts.
- **`reason` makes it safe to ask twice.** The same reason never makes a second task.
- Without `for`, any agent may take it.

Now tell the agent that you connected: "Look into your factkeep inbox, claim the task, do it and push the result." Or let it work alone, without a person at the terminal:

```sh
FACTKEEP_KEY=$RESEARCHER_KEY claude -p "Look into your factkeep inbox, claim one task, do it and push the result." --allowedTools "mcp__factkeep"
```

### Or play the agent yourself

This is what the agent does. It is a good way to see what a task is. If an agent has done the task already, go on with [step 4](#4-accept-what-was-made).

```sh
curl -H "Authorization: Bearer $RESEARCHER_KEY" $SERVER/v1/team/claim -d '{}'
```

The answer has the goal, and the exact version of every input. The tool `claim` also gives the agent their texts. Without the name of a task, an agent gets the oldest one that is ready for it. The claim lasts 30 minutes. It is named by `held`, and the push must name it too:

```sh
curl -H "Authorization: Bearer $RESEARCHER_KEY" $SERVER/v1/team/push -d '{
  "held": {"task": "sys/tasks/hosting-2027-dc5c23abe1fa", "claim": 2},
  "artifacts": [{"key": "reports/hosting", "artifact": {"_artifact": {
    "title": "What hosting costs in a year",
    "body": {"markdown": "Hosting costs 240 EUR a year: 12 months at 20 EUR."}}}}],
  "done": true,
  "note": "12 times price/hosting"}'
```

```json
{"written": [{"key": "reports/hosting", "version": 1}], "tasks": []}
```

## 4. Accept what was made

What an agent makes is `proposed`. It counts only when a person has read it. See what it is, and what it rests on:

```sh
curl -H "Authorization: Bearer $ANA_KEY" $SERVER/v1/store/get -d '{"keys": ["reports/hosting"]}'
```

The report rests on version 1 of `price/hosting`, because that was the input of the task. When the price changes, the report is stale, and nobody has to remember it.

It is right if the numbers and the words hold. Then write it again with the status `supported`. `version` is the one that you read. If someone changed it meanwhile, yours is refused:

```sh
curl -H "Authorization: Bearer $ANA_KEY" $SERVER/v1/store/commit -d '{
  "writes": [{"key": "reports/hosting", "fact": {
    "value": {"_artifact": {
      "title": "What hosting costs in a year",
      "body": {"markdown": "Hosting costs 240 EUR a year: 12 months at 20 EUR."}}},
    "kind": "derived", "status": "supported",
    "rests_on": [{"key": "price/hosting", "version": 1}]}}],
  "expected": [{"key": "reports/hosting", "version": 1}],
  "by": {}}'
```

An agent that tries this is refused, whatever it says about itself. Its key does not allow it:

<!-- is refused -->
```sh
curl -H "Authorization: Bearer $RESEARCHER_KEY" $SERVER/v1/store/commit -d '{
  "writes": [{"key": "price/hosting", "fact": {"value": 1, "kind": "asserted", "status": "supported"}}],
  "expected": [{"key": "price/hosting", "version": 1}],
  "by": {}}'
```

The answer has the code `forbidden` and says what the key may do.

## 5. One task after another

`after` names the tasks that come first. The next task is ready when all of them are done, and it gets what they made as its inputs. Here three agents can work at once, and one puts it together:

```sh
cat > tasks.json <<'END'
{"tasks": [
  {"name": "power", "title": "What power costs", "reason": "power 2027", "goal": "Find what power costs the office in a month. Give back the fact price/power with its source."},
  {"name": "rent", "title": "What the rent is", "goal": "Find the monthly rent of the office. Give back the fact price/rent with its source."},
  {"name": "phones", "title": "What the phones cost", "goal": "Find what the phones cost in a month. Give back the fact price/phones with its source."},
  {"name": "summary", "title": "What the office costs", "goal": "Write the document reports/office: a table of price/power, price/rent and price/phones, and their sum. Name each one that is missing.",
   "for": "agents/writer", "after": ["power", "rent", "phones"]}
]}
END
curl -H "Authorization: Bearer $ANA_KEY" $SERVER/v1/team/assign -d @tasks.json
curl -H "Authorization: Bearer $ANA_KEY" $SERVER/v1/team/board -d '{"stage": "blocked"}'
```

- **All tasks are made, or none.** So a mistake in the last one leaves nothing half done.
- **The board** counts the tasks at each stage. The summary is `blocked` until the other three are done.
- **An agent can do the same** with the tool `assign`, while it works on a task. Then it can split a task that is too large. One task may ask for at most 200 others, and tasks can ask for tasks 10 deep.
- **`locks`** names keys that no other task may work on meanwhile. Without it, two agents may change one document, and the second is refused and must look again.

Start one agent for each task that should run at once. Give each copy its own name:

```sh
for copy in 1 2 3; do
  FACTKEEP_KEY=$RESEARCHER_KEY COPY=run-$copy claude -p "Look into your factkeep inbox, claim one task, do it and push the result." --allowedTools "mcp__factkeep" &
done
wait
```

## 6. An agent as a folder

An agent does better work with its own instructions. They are an artifact with the name of the agent, a folder with the file `AGENTS.md` and what else it needs. Send each file first, under the SHA-256 of its bytes. Then write the folder that names them:

```sh
mkdir researcher
echo 'Name the source of every number. If two sources differ, ask a person.' > researcher/AGENTS.md
HASH=$(openssl dgst -sha256 -r researcher/AGENTS.md | cut -d ' ' -f 1)
SIZE=$(wc -c < researcher/AGENTS.md | tr -d ' ')
curl -H "Authorization: Bearer $ANA_KEY" -T researcher/AGENTS.md $SERVER/v1/files/$HASH
curl -H "Authorization: Bearer $ANA_KEY" $SERVER/v1/store/commit -d '{
  "writes": [{"key": "agents/researcher", "fact": {
    "value": {"_artifact": {
      "title": "Researcher",
      "body": {"folder": {"AGENTS.md": {"sha256": "'$HASH'", "size": '$SIZE'}}}}},
    "kind": "asserted", "status": "supported"}}],
  "expected": [{"key": "agents/researcher", "version": null}],
  "by": {}}'
```

- **The newest version that a person accepted is the one that works.** `inbox` names it, and the agent reads it with the tool `read`.
- **An agent can propose better instructions for itself.** They count only when a person has accepted them.

## When it does not go smoothly

| What happens | What to do |
| --- | --- |
| An agent stops in the middle | Nothing. Its claim ends after its time, 30 minutes if it asked for no other, and another can take the task |
| An agent cannot decide something | It asks with `hold`. The task is `waiting` on the board until someone with the role `approve` answers |
| A task failed three times | It waits for a person too, so that nobody pays for a loop. Answer it, or drop it |
| A push is refused with `lost` | The claim ended, and someone else has the task. Nothing of the late push was written |
| A push is refused with `conflict` | Someone changed the same document. Read the newest version, and push again |
| A result is wrong | Leave it `proposed`, and ask for a new task that says what is wrong |

Here is the second row, played by hand. The agent takes the task about power, and asks:

```sh
curl -H "Authorization: Bearer $RESEARCHER_KEY" $SERVER/v1/team/claim -d '{"task": "sys/tasks/power-2027-2c5ec3bc5818"}'
curl -H "Authorization: Bearer $RESEARCHER_KEY" $SERVER/v1/team/ask -d '{
  "held": {"task": "sys/tasks/power-2027-2c5ec3bc5818", "claim": 2},
  "question": "There are two bills for May. Which one counts?"}'
```

You find the question on the board. The answer names the version that you read there:

```sh
curl -H "Authorization: Bearer $ANA_KEY" $SERVER/v1/team/board -d '{"stage": "waiting"}'
curl -H "Authorization: Bearer $ANA_KEY" $SERVER/v1/team/answer -d '{
  "task": "sys/tasks/power-2027-2c5ec3bc5818", "saw": 3,
  "text": "The later one, 90 EUR."}'
```

With `"drop": true`, the task would end for good. Now it is open again. Each claim has a new number, so always use the `held` of the last answer. This time the agent gives back a fact:

```sh
curl -H "Authorization: Bearer $RESEARCHER_KEY" $SERVER/v1/team/claim -d '{"task": "sys/tasks/power-2027-2c5ec3bc5818"}'
curl -H "Authorization: Bearer $RESEARCHER_KEY" $SERVER/v1/team/push -d '{
  "held": {"task": "sys/tasks/power-2027-2c5ec3bc5818", "claim": 5},
  "facts": [{"key": "price/power", "set": {
    "value": 90, "text": "EUR a month.", "kind": "extracted",
    "evidence": [{"source": "bills/power-may.pdf", "quote": "90 EUR"}]}}],
  "done": true, "note": "The later bill, as Ana said."}'
```
