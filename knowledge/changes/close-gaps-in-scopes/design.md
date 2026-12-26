# Design

**Refused pages.** `applied` leaves out each version whose last decision is a refusal, and then chooses as before. A proposal that is older than a refused one can so come back. That is right: nobody refused it.

**Asking without a claim.** A program that chose no name can be any instance of its agent. So we cannot say that it holds the task, only that it may. That is why a named scope is enough: a program that holds nothing has no claim to name.

**Claiming what one asked for.** The rule follows the parent of each task, not the name of the agent alone. If it followed the name, an agent with many busy instances could never do the work that it handed to itself, because one of them always holds something.

- It holds only until the first task ends. Then the work is handed over, and anyone may do it.
- Another agent, and another instance with a name of its own, can claim the task at once.
- The inbox leaves such a task out. Else a program would be told again and again that there is work which it cannot have.

**What stays open.** A program without a name can ask for a task in another scope without its claim, and then claim it. The new task has no parent, and to guess one would look like the truth. This goes into `docs/limits.md`.
