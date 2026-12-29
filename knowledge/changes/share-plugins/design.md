# Design

```toml
# plugin.toml
name = "shop-orders"
version = "1.2.0"
about = "Orders, suppliers and what to buy next"
needs = "factkeep 0.3"

[brings]                 # folders beside this file
kinds = ["Order", "Supplier"]
views = ["what-to-order"]
mandates = ["small-orders"]
agents = ["buyer"]

[asks]                   # all else is closed
reads = ["Product"]
writes = ["Order"]
sends_to = []
runs_programs = false
```

**Levels of trust, by what the system can hold:**

| Level | Parts | What a person sees |
| --- | --- | --- |
| Closed | kinds, views, playbooks, scripts in the box | "It can only do what is listed here" |
| Asks each time | agents and mandates: what they make waits for a yes, or counts within the limits of a mandate that a person approved by itself | "It works in your name within these limits" |
| Your own risk | tools and connectors that run as programs, HTML that you trust | "This runs as a program with your rights. We cannot hold it back" |

- **A mandate of a plugin is never approved together with the plugin.** It would let a stranger decide what needs no yes.
- **A plugin is named by its address and its sum,** never by its name alone. Names that look alike are the usual trick: [77 false copies](https://www.techrepublic.com/de/article/news-open-vsx-extension-risk/) stood in one directory in summer 2026.
- **The yes holds for the exact content.** A stolen account of a maker can then not reach spaces that have the plugin.
- **A plugin that brings others names them,** and each is shown and asked for by itself.
- **Texts in a plugin are read by agents,** so they can hold orders to them. They are shown before the yes, and an agent gets no right through them.
- **Checks of the directory help and prove nothing.** [Harmful skills passed such checks](https://unit42.paloaltonetworks.com/openclaw-ai-supply-chain-risk/). So the page never says "safe". It says what was looked at.
- **Taking a bad one back:** the list can mark a version as harmful. A space that looks at the list shows a warning. It takes nothing out by itself.

**What makes a community grow, in this order**

1. **Useful on the first evening, alone.** Ten plugins of our own for real work: a personal vault, tasks of a team, a small shop, customers, meeting notes, a reading list, a content calendar, projects of a studio, invoices, a research desk.
2. **An hour from idea to a working plugin,** also by asking an agent. That line stands in the Vision, so it is tested with strangers.
3. **Bring your own things along:** Obsidian and Markdown folders are there. Notion exports and CSV come next, as plugins.
4. **A link that adds a plugin in one step,** so that people can show each other their work.
5. **Steady forms.** A plugin made for 0.4 works in every 0.x after it, or the change is named one release before.

**Rejected:**
- *Any code inside the app, as in Obsidian and VS Code.* It gives the most freedom, and nobody can then say what a plugin does. Our promise is that you can.
- *A store on a server of ours.* It costs money, can fail, and makes a private tool depend on us.

**What would reverse it:** in the trial, fewer than 6 of 10 ideas of strangers can be made without a program of one's own. Then the closed level is too tight, and we widen the box before we open the directory.
