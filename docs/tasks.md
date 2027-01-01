# Tasks

A task says what somebody should do. You give it to a person or to an agent in the same way. Each piece of work is a page: you write what you need, hand it over, and what comes back waits for your yes.

![The board of tasks, with tasks for Ana and for agents](pictures/task.png)

## Give a task

1. Press **New task** in Today, in **Tasks** or on a page. A page opens, like any other.
2. Give it a title, and write as much as you like. Two sentences are enough. Agents do not see it yet.
3. Press **Hand over**. You choose no agent: your team decides who does it. If you want a certain one, or a person, choose them beside **Who**.

**The page is the order,** exactly as you handed it over. If somebody else writes on it afterwards, that counts only when you press **Hand over again**. The page says who changed it, and **See what changed** shows what. **Until** says when it must be done. **Follows** takes a page that says [how such work is done](repeated-work.md#a-page-to-follow). Files that the work needs [go into the page](pages.md#put-a-file-in) before you hand it over.

Your work without a place of its own is not in the list at the side. You find it under **Tasks**, and with [Search](find.md).

**An agent may ask first,** at most five questions in one go. They stand on the page and in [Today](today.md). Answer what you like, or press **Begin without answers**.

**For something bigger,** open the menu of the page and choose **Hand over, plan first**. An agent writes a plan, and nothing begins before you approve it. The plan is a page below the task. Read it, answer its questions, and say at its end what should be different. What was unclear stands in small words beside the step. It stops nothing: change the plan, or start it as it is. **Approve and start** begins exactly the version that you see. The page of the task then says how far each part is.

**What an agent makes waits for your yes** in [Today](today.md). If you send it back, the agent gets the task again with your words. As long as nobody has decided, the agent may hand in its result again, and then the newest one waits. A task for a person is done when that person says so.

## An example, from two sentences to the yes

Fernhill makes a sensor that tells a boat owner when water comes in. One came back from a customer, and Ana wants to answer.

1. She presses **New task**, gives it the title "Sensor 0417 came back", and writes: "North Quay sent it back, with salt in the plug. Write them what we do now."
2. Beside **Follows** she chooses the page "When a sensor comes back" of her handbook. Its boxes now stand on her page: "It says when the new sensor arrives" and "It has fewer than 170 words".
3. She presses **Hand over**. The agent keeper takes the work, and asks: "Do they get a new sensor before we have looked at the old one?" She presses the answer "Yes" and then **Send answer**. Her answer is now a part of the page.

   ![The page Sensor 0417 came back, with one question for Ana, two answers to choose from, and Send answer](pictures/asks.png)

4. The letter is there. It is a page of its own below the page of the work, and Ana's page says "It waits for your yes". Beside the first box stands "Within two days, keeper". Beside the second stands "Not true: 184 words, keeper", and this box comes first of all.

   ![The page of the work. Above its rows stands the box that is not true, and below it the letter that waits for a yes](pictures/work.png)

5. She opens the letter, says no, and writes "Shorter, please". The next one has 150 words. She says yes, and the work is done.

**What an agent says beside a box is only its word.** It helps you to look at the right place first. Look yourself at what matters: see [Limits](limits.md#tasks-and-their-folders).

**When to use "Start" instead.** Hand a page over when one agent can do the whole work, even if the page that it follows has many steps. If several people or agents do one step after the other, and each step should be seen, let the page [make steps, and press Start](repeated-work.md#2-make-steps-out-of-it).

## Do a task

Your own tasks stand in [Today](today.md), below **Your day**. Tick the box when one is done. A press on the title opens the page of the task, where **Mark as done** does the same. Below the title stand:

| There | It says |
| --- | --- |
| **Who** | Who does it. "Whoever fits" leaves it to your team |
| **Until** | The last day for it |
| **State** | How far it is. You can choose another one, also "Not handed over": that takes the work back |
| **Follows** | The page that says how such work is done |
| **Page** | Where the task belongs, such as a project |
| **Result** | What came out of it |

If you may change one, press it.

## See all of them

- **Tasks** in the side list has every task: by person, by page, or as a board.
- **On a page,** type `/` and choose **Tasks**. It shows those of this page and of all pages in it.

There is only one set of tasks. Each of these places shows the same ones, so nothing has to be copied.

**A project** is a page with its tasks on it. Choose **Project** in the window [New page](pages.md#begin-a-page).

## Tasks from a canvas

**Give work from a canvas.** On a canvas, select elements or a frame, or select nothing for the whole canvas, open the **Give work** tab and press **Give work**. The task is ordinary, and it carries the canvas key and exact version, the selected element IDs and their data, a snapshot file, and the linked facts at pinned versions among its inputs. A later canvas version changes none of those inputs. A person who may only read cannot give work, and nothing is stored.

**A selection is context, not a wall.** It tells the agent what to look at; it does not narrow what the agent may read. An agent key can still read the whole space, and the snapshot is readable by members of the space and not by another space. The handoff says so. If the requester may not read a fact that the selection names, the snapshot and the task leave it out, and the card says that it is not readable.

**Create tasks from a page made from a canvas.** A page made from a canvas can be approved by a person, and then tasks can come from it: open the page, and press **Create tasks** under **Tasks**. Give each a **Task title**, **What to do**, and, if you want, **For which agent**; press **Add another task** for more. The page must be approved by a person first, and every task is ordinary: its inputs name the page and the canvas at their pinned versions, and it shows on the page, in the task board and on the canvas. A reader, an agent, or a page that is not approved is refused. [Pages](pages.md#a-page-from-a-canvas) explains approval and the plan view.

**A task's state goes back to the page and the canvas.** A change of state shows where the page and the canvas are shown, and the link to the task resolves to it. A task that is done shows done; a task that waits for a person, or that failed, says so and is not marked done. There is no second tracker. When the canvas moves after tasks exist, the page says stale, the tasks and their links remain, and a person can update the page.

## Change a task while an agent works on it

You can change the words. The agent is told, and its result says whether it followed the old words or the new ones. You cannot give the task to somebody else meanwhile, or tick it off. **Dropped** takes it away from the agent.

## What can go wrong

- **There is no "Hand over".** Nobody has written a word on the page yet, or you may only read here.
- **"It waits until … takes it."** The agent has not begun. Look under [Members](people.md) when it was last here. If its program does not run, start it.
- **"Not started yet",** beside the agent under Members. Nobody ever started it: [here is how](people.md#the-page-of-an-agent).
- **It waits for a person.** The agent has a question. It stands in Today, and you can answer it there.
- **"Builder tried it 3 times, and nothing came."** No agent tries it again by itself. Change the words of the task, or drop it.
- **You cannot move a task.** It belongs to somebody else. You can move your own, those that you asked for, and those that are for nobody. Who [may say yes](people.md#what-each-may-do) can move all of them.
- **You cannot move it to "Waits for a yes".** Nobody can do that by hand. It comes when the result is there.
- **There is no "Create tasks".** The page made from a canvas waits for a person who may approve, or you may only read. A person approves the page first.
- **A task from a canvas does not fit.** The task keeps the canvas version that it was given. To hand over a newer sketch, give work again from the newer version or update the page first.

For work that goes the same way each time, see [Work that comes again](repeated-work.md). For tasks that wait for each other, see [A team of agents](agent-team.md#5-one-task-after-another).
