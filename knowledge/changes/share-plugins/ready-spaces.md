# Ready spaces, on paper

The owner, 29 December 2026: "basically the notion template but have agents and brain". Also: people can "turn the project into our instantly", run a company alone, build software, do marketing and content, and look after money.

**A ready space is a plugin that brings a whole way of working:** kinds, views, some first pages, agents with their handbook, processes and rules. A Notion template gives empty pages. This one begins to work.

**What makes it more than a template**

| | Template | Ready space |
| --- | --- | --- |
| First evening | You fill in tables | You answer a few questions or point to your folder, and agents fill in what is there |
| Each day | You keep it up | Agents do the work, and Today shows what needs you |
| After a month | Out of date | It knows your prices, your tone and what you refused, and why |
| The rules | In your head | Written down, and changed when you correct an agent |

**The rule for all:** no more than 3 agents and 5 kinds at the start. A person can throw away any part. Nothing is a form.

## 1. A company of one

The one to build first. It is small, and the others can be added to it one at a time.

- **You say:** "I design logos for cafes. Here is my folder." An agent reads what you let in and suggests the customers, the offers and the open work that it finds. You say yes to each list.
- **Kinds:** Customer, Offer, Work, Invoice, Idea
- **Agents:** *Office* keeps customers, offers and invoices in order. *Writer* drafts mails, offers and posts in your tone.
- **Views:** what to do this week, open offers, unpaid invoices, what came in and went out this month
- **Processes:** from a request to an offer, from work to an invoice, the look back on Friday
- **Counts without you:** tidying, links, dates, the state of a task. **Always asks:** a price, a promise, anything that goes to somebody else
- **Your morning:** three to five things in Today. "Blue Cafe wrote again. Offer drafted for 480 EUR, like the last one. Yes, change, no?"

## 2. Build software

This is how Factkeep itself is built, so we can show a real one.

- **You say:** "This is my repository. Look after the plan and the docs."
- **Kinds:** Goal, Change, Decision, Fault, Release
- **Agents:** *Lead* cuts a goal into changes. *Builder* works in the repository with its own tools, such as Claude Code. *Checker* reads what others made and never its own work.
- **Processes:** idea, plan, your yes, failing test, code, check, release
- **Always asks:** the plan before code, joining, everything public
- **The brain:** why something was decided, what would change it, and which mistakes came twice
- **Factkeep holds the plan, the reasons and the tasks. Git holds the code.**

## 3. Marketing and content

- **You say:** "Plan two weeks of posts about our spring seeds."
- **Kinds:** Post, Campaign, Channel, Source
- **Agents:** *Researcher* brings sources with quotes. *Writer* drafts for each channel. *Editor* checks each number against its page.
- **Views:** calendar, what waits for you, what was said about a product
- **Always asks:** publishing. If a price changes, every draft that names it says so
- **The brain:** your tone, words that you never use, which drafts you refused and why

## 4. Money

- **You say:** "Here are my bank export and the folder with receipts."
- **Kinds:** Booking, Receipt, Invoice, Budget
- **Agent:** *Books* matches receipts with bookings, names what is missing and prepares the month
- **Views:** in and out by month, unpaid, missing receipts, what is left of each budget
- **It never pays, sends money or files a tax return,** and it does not advise on investing. It prepares, and a person or their tax adviser decides. This stands on its first page.
- **Exact numbers:** each total shows the rows behind it, and what is missing makes it say "not whole"

## 5. A second brain

For people who come from Obsidian.

- **You say:** "This is my vault. Keep it in order and leave my words alone."
- **Kinds:** none at the start
- **Agent:** *Librarian* files new notes, suggests links, and says what is out of date or twice there
- **Your files stay where they are,** and Obsidian can go on beside it

## What is there, and what is missing

| Needed | 0.2 | 0.3 | Later |
| --- | --- | --- | --- |
| Folder or Obsidian vault comes in | Yes | | |
| Kinds, tables, boards, Today, rules, processes | Yes | | |
| Agents in a window of your own, or DeepAgent on a Mac | Yes | A ready admin | More ready agents |
| Sums and formulas: unpaid, budget, this month | | Yes | |
| Views of one's own: calendar beside a sum | | Yes | |
| Reading receipts and offers in Word, Excel, PDF | | Look at them. An agent reads all but PDF | Words of a PDF |
| All of it as one folder that is added in one step | | The folder | `share-plugins` |
| Work at a fixed time each day | Yes, by a plugin, while a runner is on | | A choice in the app, days of the week, and the time where you live |
| **Mail, calendar, bank export, Notion export** coming in | | | `add-sources`, as plugins |
| Sending a mail or publishing after a yes | | | An action with a yes for exactly this text |

**So the honest state:** 5 works almost whole today. 2 works, with some hands. 1 and 3 become good with 0.3, and are complete when mail comes in. 4 needs sums from 0.3 and the reading of PDF receipts.

## How we know that one is good

1. Somebody who never saw Factkeep has a useful space within 15 minutes, with their own folder.
2. After a week they still open it, and say yes to more than half of what agents suggest.
3. It takes less than ten minutes a day.
4. They would miss it: they do not go back to their old tool.

If the first fails, we make the space smaller, not the guide longer.

## Order

1. **A second brain and Build software,** because the parts are there, and we use the second one ourselves
2. **A company of one,** on 0.3, first by hand as a folder, then as a plugin
3. **Marketing and content, then money,** as parts that are added to it

Each is made as a folder in the form of `keep-a-space-as-code`, so that this is also the first real test of that form.
