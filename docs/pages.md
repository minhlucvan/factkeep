# Pages

Everything that you write in Factkeep is a page: a note, a plan, a list of products, a project. People and agents write on the same pages.

![The page North Quay Marina with its properties, and the side list beside it](pictures/pages.png)

## Begin a page

1. Press **New page** in the list at the side, or the plus beside a page to begin one inside it.
2. Choose how to begin:
   - **Say what you need,** and press **Send**. An agent writes it: see [Let an agent write](brief.md).
   - **Empty page,** or one of the [kinds](kinds.md) of your company. A kind brings its own text and properties.
   - **Tasks,** a page that is only a list or a board of [tasks](tasks.md).
   - **A blank canvas,** press **New canvas** below the list of pages.
   - **From a canvas,** open the **Pages** tab of the canvas and press **New page**: see [A page from a canvas](#a-page-from-a-canvas).
3. "in", at the top of the window, says where the page goes. Press it to choose another place.

Hold Alt while you press the plus, and an empty page opens at once.

## A page from a canvas

A canvas is a versioned artifact of elements and frames. From it you can make an ordinary page: open the canvas, choose the **Pages** tab, and press **New page**. Give it a **Title**, a **Page key**, and **What the page is for**: **Plan**, **Summary**, **Decision**, **Brief** or **Free page**.

What you selected on the canvas is pinned with the page; if you selected nothing, the whole canvas is pinned. Making a page never makes a task and never changes the canvas. The page opens at its ordinary address and tab, with its own history, comments, links, search and permissions.

**The page says where it came from.** It names the canvas at the version it used and lists the element IDs it came from, such as "From the canvas Launch sketch at version 7. Elements used: s1, s2." Its **Sources** part links to that version of the canvas, and the canvas's **Pages** tab lists the page, so the links resolve both ways. The page names the canvas version and its elements as a whole. A passage cannot cite a canvas element: the existing citation place is not a place in the page, so there is no per-passage provenance. [Limits](limits.md#canvas) has the rest.

**A plan page is a page with the plan view.** **Plan** shows the goal, what is known, the approach, open questions, sources, tasks and the human check as its page content. It is not a new kind of page, body or overlay: it stands at the page's own address and tab, you edit its text and tasks as on any page, and each save is a new page version. **Summary**, **Decision**, **Brief** and **Free page** make ordinary pages and no plan.

**When the canvas moves, the page is stale.** A newer canvas version marks the page stale, and its sources still name the old version. A banner says "The canvas moved on to version 8. This page pins version 7 and still names it." Someone who may write can press **Update to version 8**. That makes a new page version naming version 8, the old page version stays, and the page is no longer stale from that change.

**A person approves the page, and then tasks can come from it.** Only a person who may approve sees **Approve page**; an agent cannot approve the page, and the page waits for a person who may approve. Only after a person approved the version can a person who may work or approve press **Create tasks** on the page. Every task is ordinary, names the page and the canvas at their pinned versions in its inputs, and shows on the page, in the task board and on the canvas. [Tasks](tasks.md#tasks-from-a-canvas) has the details. A person who may only read opens the page with its page features, but is not offered New page, Approve page or Create tasks; asking for one is refused.

## Write

Click into the text and type. It is saved while you type. Others can write in the same page at the same time.

| Type | To get |
| --- | --- |
| `/` at the start of a line | All that you can put in: headings, lists, a to-do list, a table, a box, a tab, tasks, a new page inside |
| `@` and a name, or `[[Name]]` | A link to a page |
| Choose some words | A bar to make them bold, make a link of them, or [comment](comments.md) on them |

To move, delete or change a whole part, press the handle beside it, or [`X`](keys.md#change-a-part-of-a-page).

**A page can show other things.** Press "Add to this page" below the text, or type `/`:

- **Tasks:** those of this page and of all pages in it.
- **A list of …:** pages as a table, a board, cards, a list or a calendar. You can choose one [kind](kinds.md).
- **Pages in here:** only their names.

Such a part shows what is there and holds nothing itself. Its menu moves it up or down, shows what belongs to another page, or makes it a page of its own. "Take it off this page" removes only the view: the pages and tasks in it stay.

**Tabs** hold longer texts of one page. Type `/`, choose **A tab** and give it a name. Its menu renames it, moves it, or takes it away: its text then stays on the page.

## Put a file in

Pull files from your computer onto a page, or type `/` and choose **File**. Each becomes a page of its own inside this one, and a link to it stands in the text. Folders are not taken: open the folder and pull the files.

Press the link, and the file opens in the app:

![The workbook What we buy, open in the app. Two cells show the old and the new number, with Next change above them](pictures/file.png)

| File | What you see |
| --- | --- |
| Excel, CSV | A table, with the sheets of a workbook |
| Word, PowerPoint | Headings, words and tables, in a simple view |
| PDF | Its pages |
| Text | Its lines |
| A web page in HTML | The page in a closed frame. Its scripts stay off until you trust that version: [Trusted HTML](trusted-html.md) |
| Another kind | "This file cannot be shown here." Download it |

What the app leaves out it names, such as "Not shown here: 1 chart".

**When an agent changes a file,** it changes a few cells or words, or hands in a whole new one. Each time that is a new version. What is different from the version that you approved is marked, and **Next change** goes from one to the next. The app also names what changed without a mark, such as a chart that is gone.

**More** at the top right has **Download**, **Rename** and **Move to the trash**. A new name keeps the ending, such as `.pdf`. A file that comes from [a folder in step](folder.md) gets its name there.

## Keep it in order

The three dots beside a page in the side list open its menu, and so does a right click. There you add it to your favourites, open it in a tab or beside the page that you read, rename it, move it, duplicate it, copy its link, or move it to the [trash](history.md).

- **Move to** takes all pages inside along, and links to them go on working. "Take back" brings them back.
- **The order in the side list** is the same for everybody. Pull a page up or down, or press Alt and an arrow key on it.
- **The look:** the three dots on the page itself have the font, the width and "Lock the page", so that nobody changes it by accident. "Add a cover" stands above the title.
- **The panel** opens with the button at the top right. It shows the headings, the comments, what the page links to and rests on, and its history.

## What can go wrong

- **"Someone else changed the same part. Nothing is saved until you choose."** Two people wrote in one paragraph, and both texts stand there. Press **Keep mine**, or take theirs.
- **"Your last words are not saved yet, because no answer came."** The server does not answer. Your words stay in this window and are saved when it is back, so leave it open. If you have to sign in again, copy a long text first.
- **"What you wrote last is not saved, and nobody can write here now."** The page was locked, or thrown away, while you wrote. Copy your words from there.
- **"This page can only be read now."** The sentence after it says why. Load the page again.
- **"This page is locked. Unlock it in the menu with three dots."** Someone did that so that nobody changes it by accident. You can unlock it.
- **"(no page yet)" behind a link.** No page has this name. Make it, or correct the name.
- **"2 hidden notes in this text, which agents read."** Someone put words into the file that the page does not show. Press **Show them**, and read them before you say yes to the page.
- **"This browser takes files only at an address that begins with https."** Open Factkeep there, or on the computer on which the server runs.
- **"It is too large: 120 MB, at most 100 MB."** Make the file smaller, or split it.
- **"The server did not answer. Put it in again when it is back."** The file is not there. Your text is.
- **"This file has a password, so it cannot be shown here."** Download it, or put it in without the password.
