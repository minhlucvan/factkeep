# Design

The owner approved a drawing of each screen, with an invented company. It lies in the shared notes of the team and not in the repository, as the design of the app does. It decides words, order and spacing.

## The window for a new page

`useNewPage()` in `web/app/new-page.tsx` gives one function to every plus and every "New page": `open(below?, { isAtOnce? })`. Whoever may only read gets none, so they see no button. The window itself loads later.

- **The place** is where the person pressed. Without one it is the first place above the page that is read, as before. The chip in the window changes it.
- **What one can begin with** are the templates that the app has. When the server knows kinds of pages, they take the place of the templates, those of the place first.
- **The words for an agent** come above them, as soon as the server can propose pages before it writes. Until then nothing stands there, because nothing may be offered that does nothing. The same holds for a file.
- **Starting work** leaves this window. It is on the page that work follows, in the box to find, and in the list of that work, which is where a person thinks of it.

## The page

- **One line of state** below the title replaces the lines about the file, the program and the yes. What needs an answer stands in one box below it, with its buttons.
- **Who wrote a value** comes with each value from the server. Until it does, the end of the line says what is known already: the last change.
- **The panel** takes the place of the list of versions and of the links at the foot. It is the same on each page, and stays open while one goes from page to page.
- **A row opens beside its table** at an address of its own, `?beside=`, so that a reload and the way back work. It is the same page, drawn smaller.
