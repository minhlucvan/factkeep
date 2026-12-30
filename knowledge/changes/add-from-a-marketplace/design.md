# Design

- **No entry in the side list.** The owner said so on 30 December 2026: what is rarely used does not stand there. It opens where somebody adds something. Cards in a grid, tabs, a field to search, and a page for each. No stars, no numbers of users: we count nothing.
- **One list, `GET /v1/offers`.** It has `plugins` beside `offers`. What is in the space already is known to the app from its other lists, so the server does not say it twice.
- **Taking a plugin never approves it.** It is written as if somebody handed it in, and its page asks for the yes. Only the setup of an agent approves the program that runs it, as before.
- **A folder comes in by the ways that exist:** each file by `PUT /v1/files`, then one push without a version, so it writes over nothing. Which kind it is, its files say: `plugin.toml` is a plugin, `AGENTS.md` an agent. The server looks into it as into every folder that is handed in.
- **Hidden files and `node_modules` stay out,** and the page says how many. A folder has at most 200 files, so that nobody sends a whole project by mistake.
- **"Ask again now" sends the question that the plugin asks by itself,** or else the last one. While one is open there is no second.

**What would reverse it:** if in the first trials with strangers more than half look for agents under Members and not here, the cards go there.
