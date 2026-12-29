# What people dislike in Notion, and where we stand

The owner asked on 29 December 2026: "mine what people dont like about notion, will we solve them all", and then "from data modeling to views". Answer: no, not all. Looked up on that day. **[N]** is written by Notion itself, **[R]** comes from sums of reviews, **[V]** from people who sell something else, so it weighs less. No thread of users was read directly.

"0.3" and "later" are plans. Only "0.2" can be used.

## Data

| What people meet | Source | We |
| --- | --- | --- |
| A sum over sums is refused, and needs a detour | [N](https://www.notion.com/help/relations-and-rollups) | 0.3: allowed, and a circle is refused. Test it by name |
| A relation shows less after 10,000 references from the other side | [N](https://www.notion.com/help/optimize-database-load-times-and-performance) | Not measured |
| Slow with many pages, or when sorted by formulas | N, [R](https://checkthat.ai/brands/notion-labs-inc/reviews) | Table with 5,000 pages in under half a second in our last runs. 0.3 aims at 10,000. **Notion allows 250,000 rows, and we have not tried that** |
| Changing or deleting a property breaks views of others by accident | [R](https://aws.amazon.com/marketplace/reviews/reviews-list/prodview-eoc4gcvwcs3a6?page=1000) | 0.2: values stay, and an agent cannot take one away. 0.3: a view keeps its property after a new name, and says what is gone |
| Export loses relations, and gives one view at a time | [N](https://www.notion.com/help/export-your-content) | 0.2: a folder of Markdown that is kept in step. 0.3: kinds and views as files too |
| Rules for a value | Not found as a frequent complaint | 0.2: needed, from and to, choices, where a link leads. 0.3: checks over several values. **Missing: "each number only once", such as for invoices** |

## Views

| What people meet | Source | We |
| --- | --- | --- |
| A chart cannot show a sum over a relation | [V](https://dev.to/benarikutai/you-cant-chart-a-notion-rollup-you-cant-roll-up-a-rollup-either-8cb) | 0.3: every worked-out value can be drawn |
| One change moves the view of everybody | R | 0.2: the page says so after the change. **Missing: "only for me" for somebody who may write** |
| Views are hard to understand | R | 0.3: say it in words, and an agent makes it. Shown only by a trial |
| Looks are fixed | Our own reading | 0.3: looks put together freely, and HTML of one's own at one's own risk |
| How a number went over time | Our own reading | **Every version is kept, and still our plan for views says that a stock chart over time is not possible. This is the first thing to add** |

## All else

| What people meet | Source | We |
| --- | --- | --- |
| Hard to learn, the most frequent one | [R](https://checkthat.ai/brands/notion-labs-inc/reviews) | **Open. Nobody but us has tried it.** Ready spaces are the plan |
| Weak without a network | [V](https://saasprobe.com/insights/notion-2026-controversies/) | It runs on your own computer. For a team, the folder stays readable, and the app needs the server |
| Weak on a phone | R | **Not solved.** Never tried on a real phone |
| Agents cost credits on top of the seat | [N](https://www.notion.com/help/custom-agent-pricing) | Your own agent and account. No seats |
| Agents obey orders hidden in pages | V | Nothing counts without a yes. 3 of 3 orders were not obeyed, in one trial |
| Renewals, bills, support | R | No bills. There is no support either |

## Where Notion is better, and will stay so for a while

Phone apps, many people typing in one page at once, ready connections, thousands of templates, no setup, and a company that answers.

## What follows for the plan

1. **0.3:** a view can read how a value went over time, from the versions that we keep. This is where we can do what Notion cannot.
2. **0.3:** sums over sums and charts of them, tested by name.
3. **0.3:** "only for me" for a view.
4. **Next:** "each only once" for a property. Moving in from Notion with its relations. Speed with 100,000 pages.
5. **Before going public:** five strangers begin with it, and it is tried on a real phone.
