# Properties and kinds

A **property** is one thing that you know about a page: a price, a date, a supplier. A **kind** says which properties all pages of one sort have. Varieties have a germination, suppliers have an address. You need no kind to begin.

![140 days at a supplier were not taken, with the reason above the page](pictures/kind.png)

## Give a page a property

1. Press **Add a property** below the title, and choose what it holds: text, a number, a choice, a date, a person, a link to a page, or a checkbox.
2. Give it a name.
3. Press the value to write it. A page or a person you pick from a list: type a part of the name, and press Enter. **Choose several** takes more than one.

A property of a kind belongs to all pages of that kind. "Take it off" removes it for all of them, and each page keeps the value that it had.

A **canvas page** has the same property rows under its title. They are kept in the canvas version, and a board save keeps them; a view that reads the pages below `canvases` reads them as columns.

**Who wrote this number?** At the end of the line stands who wrote it and when. Press there to see where it comes from, what stood before, and which pages use it. If an agent proposed another value, you can take or refuse it right there, and nothing else of its proposal comes along.

## Make a kind

**Kinds** stands in the side list, below **Company**. **Map** shows how the kinds hang together, and **List** shows them one below the other.

1. Press **New kind**, and give the page a title, such as "Supplier".
2. Say it in one sentence: "A supplier has an address, a contact person and a next visit." The properties come out of that. You can also add them one by one.
3. Press what stands beside a property to say what is allowed:
   - **choices,** such as sown, growing, sold out
   - **from and to,** for a number
   - **where it leads:** a variety leads to its supplier
   - **needed**
4. Open **How a new one begins**, and write the text that each new page of the kind starts with.

**More** at the top right has sets of kinds for an agency, a software team and a shop. They are only a start. "Take back" puts back what nobody used or changed yet.

Six kinds come with Factkeep: Task, Project, Decision, Policy, Mandate and Meeting. You can add to them, but not rename them or throw them away.

## Use it

- **A new page of the kind** stands among the choices of [New page](pages.md#begin-a-page).
- **A list of the kind** can stand on any page: type `/` and choose "A list of …".
- **Both ends fill themselves.** If a variety names its supplier, the page of the supplier lists that variety.
- **The small word below a title** says of which kind a page is, and leads there.

## Look at many pages

A list has views: a table, a board, cards, a list and a calendar. The plus beside them adds one. **Filter**, **Sort** and **Properties** change what it shows. If you may write here, everybody sees the view as you leave it, and "Everybody sees this view so." stands there after your change. If not, "Only you see this view." stands there.

**New** above the list, or **+ New** below its last row, makes a page here of the same kind as the others. It opens beside the list, and you write its title first. Enter goes on to the text.

Press the name of a page, and it opens beside the list, where you can read it and write in it. "Open as a page" makes it large.

## What a kind does by itself

Below **What it does** you can write a sentence, such as "When Stock falls below 100, make a task: order again". It is a note at first, and the page says so. Press **Ask an agent** beside it, and choose one: it makes a rule of your sentence, and the page then shows this rule in plain words. **Nothing happens before a person said yes to exactly this rule,** with **Yes, do this**. A switch beside it turns it off again. A rule makes a task or tells somebody. It never changes a page.

## Values that are worked out, and checks

**A value can come from others.** "Good" is then Stock times Germination, or a supplier has the sum of all its orders. Nobody can write such a value by hand. When a number changes, it is right at the next look. If one is missing, it stays empty and says what is missing.

**A check looks at several values together,** such as "It ends later" for a beginning and an end. Who writes something else reads this sentence, and the value from before stays.

The app shows both and has no button that makes one. A program, or an agent that can send requests to the server, does it with [`/v1/do/kind.change`](server.md#the-routes). A check waits in [Today](today.md) and on the page of its kind, until somebody presses **Yes, check this**. Before that it keeps nobody from writing. Pages that do not hold it stay as they are until somebody changes one of these values.

![The kind Supplier. A check of two dates waits for a yes, with Yes, check this beside it](pictures/check.png)

## What can go wrong

When a value does not fit, it is not taken, and the value from before stays. The message says what fits:

| It says | Do this |
| --- | --- |
| "Germination goes from 0 to 100" | Write a number between the two. "Is at least" and "is at most" name one end |
| "Price is a number, without its unit EUR" | Write 3, and not 3 EUR |
| "State is one of these: Ready, Growing" | Choose one of them. For a new word, add it to the kind first |
| "Tested is a day, such as 2026-02-06" | Write the day like this, or choose it |
| "Grower leads only to pages of the kind Grower" | Choose such a page, or make one |
| "Grower is needed" | Fill it in. You can change it, and not empty it |

- **"1 page does not fit",** beside a property of the kind. You set the limit later than that value was written. The value stays until somebody changes it, and everything else on the page can be changed meanwhile.
- **"3 pages cannot be compared, because a value there does not fit its property."** A list leaves these pages out of a filter such as "is more than". Correct the values.
- **"Someone else wrote “42” here. Save again to put yours in its place, or press Escape."** Two people changed one value.
- **A kind went to the trash.** Its pages keep everything that stands in them. They have their kind again when you bring it back.
- **An agent cannot change what a kind allows.** It can add something new. Only a person takes away or changes what is there.
