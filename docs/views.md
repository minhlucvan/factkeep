# Views

A **view** shows numbers, rows and charts from the pages of a space, always as they are now, and always with the rights of whoever looks. It stands under **Views**, below **Company**, as soon as you may read one. A view is a page of its own, with a file that says what it reads, works out and shows. It can use Factkeep's looks, or HTML whose scripts stay off until a person trusts that version: [Trusted HTML](trusted-html.md).

A **plan page** made from a canvas is not one of these views. It is an ordinary page with a plan template and a **Sources** part, shown at its own address above its own text. [Pages](pages.md#a-page-from-a-canvas) explains it.

## Make a view

1. Open **Views** and press **New view**. The button stands there when the space has an agent that can work.
2. Say what you want to see, in your own words, such as "Which varieties are below 100 g, and what should we order?"
3. An agent gets a task. It asks for the guide of views, tries its file until nothing is wrong, and saves it as `views/NAME`.
4. Read the draft on the page of the view, with real pages of the space, and press **Approve** if it is right.

A view below `views/NAME` has two files: `view.toml`, which decides, and `README.md`, which says in words what it is for. Its file names what it `read`s, what it `work`s out and what it `show`s. For example:

```sh
mkdir -p views/what-to-order
cat > views/what-to-order/view.toml <<'END'
view = 1
title = "What to order"

[can_set.below]
type = "number"
unit = "g"
start = 100

[read.low]
kind = "variety"
only = [{ property = "Stock", test = "under", value = "{below}" }]
fields = ["title", "Stock", "Supplier"]

[work.count]
of = "low"
how = "count"

[[show]]
look = "number"
value = "{count}"
label = "to order"

[[show]]
look = "table"
rows = "low"
END
```

**It shows with looks that Factkeep has:** a number, a table, a board, cards, a list, a calendar, bars, a line, progress or text, or a file in HTML. **Columns** and **stack** put looks beside or above each other, and a view can hold another view. It reads pages of a kind or below a place, the open page, one property of the page that a property leads to, tasks, the journal, facts, and another read of itself. It works out a count, sum, average, smallest, largest or share, by a property or by day, week, month or year. The looks other than HTML hold no code, and nothing that a page or a value says can run. An HTML look runs its scripts only after a person trusts that exact version.

**An agent reaches a view through four doors:**

| Door | What it does |
| --- | --- |
| `view.guide` | Says how to write a view, the looks, and the kinds and properties that this agent may read, with examples |
| `view.try` | Takes the text of `view.toml`. It gives each fault with its line, or what the view would show in words with its first rows. It stores nothing |
| `view.save` | Saves a view at `views/NAME`, with the text of `README.md` as `words` and `saw` for the version it changes. It waits for a person's yes |
| `view.answer` | Gives what a view shows to you now. With `draft: true` it gives your waiting version, and with `file: true` the text of `view.toml` and the version to change |

Only a person says yes to a view or switches it off. `view.approve` and `view.switch` are refused to an agent, whatever its key allows.

## Look at a draft, and say yes

Every new version of a view waits for a yes. On the page of the view, **This view waits** names who made or changed it. Whoever asked for it, who wrote it, and those who may approve see the draft there with real data; **Look at it** and **Show the approved one** go between it and the version that is approved. Everybody else sees the last approved version and nothing of the draft. If there was no yes yet, they see no view at all.

**Approve** stands there for a person who may approve. The question says what the view reads, and names a property when the new version reads one that the approved version did not. An agent cannot say yes. The approved version keeps showing everywhere until the yes, and then all pages show the new one at once.

**To change a view,** ask an agent, or give an agent the file that `view.answer` gives with `file: true` and save it again with `saw`. The new version waits for its own yes, and the approved one goes on until then. A person who may write can also keep a change only for themselves: see [A view only for you](#a-view-only-for-you).

**If what a view needs is gone,** such as a property that was taken off a kind, the view says which one is missing and the rest of the page still opens. It also stands in [Today](today.md) under **Views that no longer work** for whoever may approve, with the reason and a link.

## Put a view on a page

Type `/` in the text of a page and choose **A view**, or press **Add to this page** below the text. Only views that have a yes and are on stand in the list. The view becomes a link in the Markdown of the page, such as `[What to order](/views/what-to-order "part: view")`. Another program that opens the page sees a link. **What is set there counts on that page alone:** a link can carry a value for the view, such as `[What to order](/views/what-to-order "part: view; below: 600")`. Then that page shows its own rows, the view itself has no new version, and whoever compares two versions of the page sees what each of them set.

Where a view has settings, they stand above it and you can turn them for yourself there. The menu on the view block moves it up or down, or takes it off this page. **Take it off this page** removes only the block: the view stays.

## Put a view on top of a kind

In `view.toml`, write `top_of` with the word of the kind, such as `top_of = "variety"`. After a person says yes, the view stands at the top of every page of that kind, with the values of the open page, and the text stays below. A view that says `top_of` cannot also say `on`. Only one approved view stands on top of a kind; if several say `top_of` for it, the first by its address stands there.

`on` names the kind of the pages where people put a view by hand, one by one. It lets the view read `{this.Stock}` there, and puts it nowhere by itself.

## Switch it off

On the page of a view, **More** has **Switch it off** for a person who may approve. It is off everywhere at once: each page shows its name as a plain link, and nothing is read for it. No version is lost. **Switch it on** in the same menu puts it back. **See the file** in that menu opens the stored text of the view.

## A view only for you

A person who may write in the space can keep a change of a view only for themselves, on their own desk. Wherever the view or its draft stands — beside its title on the view's page, on a page where it is placed or on top of a kind, and in the **This view waits** box — that person sees **Only for me** until they have their own copy. Press it to keep the version that is shown as your own copy. It needs no yes and is not a draft for everybody: only you see it. When you already have your own copy, **Only for me** is not offered again: you see **Yours**, and **Look at mine** when you are looking at the one for all. An agent cannot keep one; it makes a draft for all as before. A person who may only read is not offered it.

**Yours.** While you have one, your copy lies over the view for all: in the list, on its own page, on a page where it is placed, and on top of a kind. **Yours** stands beside its title. **Look at the one for all** shows the view for all; **Look at mine** returns to yours. Other people see the view for all, or nothing, and cannot tell that yours exists.

**A view in HTML is not kept in full.** A personal copy holds only `view.toml` and `README.md`, and no HTML, CSS, JavaScript or other files. Its HTML look is not yours: it uses the view for all at the version number of your copy, so that version may be missing, or it may be another for-all version than the one your copy came from, and it shows that one's HTML. What you change only in your copy, such as its reads, counts for its other looks and its table, not for its HTML frame; the frame's HTML, its reads and its `may_reach` are the for-all version's. So **Yours** marks your copy, but its HTML look is not yours. Keep a view in HTML for all when its HTML matters to you.

**The view for all changed.** Your copy never follows the one for all by itself. When the view for all gets a new approved version after yours was made, yours says **The view for all changed on 3 December 2026.** with two buttons. **Take it** replaces yours with the new one for all and stops the notice. **Keep mine** keeps yours and stops the notice. If you made yours before there was a view for all, a later one for all does not show this notice.

**One switch for both.** A view only for you has no switch of its own. When somebody switches the view for all off, yours is off too and reads nothing; when it is on again, yours shows again. A view that only you ever made cannot be put on top of a kind or offered in **Add to this page**, because that would name it to others; it stands on its own page and in your list with **Yours**.

**The one for all is used everywhere else.** A past view, asked as of a day or public by a day, uses the view for all. So do a view inside another view, a rule, a mandate, a guide, a try, and files that go out. Yours stays on your desk. If you save your own version as a normal change for all, it becomes a draft that waits for a yes; others see it only after the yes, and you still have yours with **Yours**.

[Limits](limits.md#views) has the rest.

## What it shows, and what it leaves out

- **Each read goes through the rights of whoever looks.** Two people can see two different sums, and each is right for them. A page that one may not read changes no value, no count and no order, and is told to them as no more than a page that is not there. An answer that was kept for one person is never given to another.
- **A value that is gone is not zero.** A sum leaves it out and says how many pages have none. Two units are never added, and a view names both instead. When nobody can say whether a page belongs in the rows, it leaves that page out and says so.
- **It goes one step away.** A view can read a property of the page that a property leads to, such as `Grower.Hours`, and no further. For that page too, the rights of the reader count.
- **A past day shows only what was known then.** A view asked as of a day, or public by a day, reads only what that view shows, and `{today}` is that day. It says that the view itself is the one of today.
- **A view can show how a value went.** A line or bars can follow a value by day, week or month. Each point is what the same read would have shown on that day. A value that only waits does not count, and the view says someone waits. A value that is empty is not zero.

## What can go wrong

- **"This needs Stock, which was taken off Variety."** Add the property back, or ask an agent to change the view. The page still opens, and [Today](today.md) lists the view for whoever may approve.
- **A file with a mistake.** `view.try` and `view.save` name the line, what is wrong and what would fit. A view that would show itself, directly or through another, or that stands more than three deep, is refused and names the circle.
- **A new version is not right.** Ask an agent to change it. The approved version goes on, and the waiting version does not count for anybody else.
- **A view is off, and you expected it.** Whoever may approve switches it on again on its page.
- **A draft is visible in the space.** A page shows it only to whoever asked for it and to whoever may approve, but it is a stored page, as every draft is. [Limits](limits.md#views) has this and the other limits of views.

An agent reads more about the file in [the manual](manual/views.md).
