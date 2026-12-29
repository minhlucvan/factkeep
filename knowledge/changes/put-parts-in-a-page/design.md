# Design

## A part in the file

A paragraph that holds one link and nothing else, whose title begins with `part:`.

```markdown
[All varieties](/varieties "part: table; kind: variety; view: Board")
```

| Piece | Means |
| --- | --- |
| The words of the link | What stands above the part |
| The address | The place whose pages or tasks it shows. `#` is the page itself |
| `part: table`, `tasks` or `pages` | What it shows |
| `kind: variety` | Only pages of this kind. Only for `table` |
| `view: Board` | The view that is open first |
| `whole` | This page is the page of this part. So it is no row of the table |

**Any other word in the title, or one that is there twice, makes it a plain link.** So a program that is older than a new word shows a link, and never a part that means something else.

**Rejected:** `![[varieties/All]]`, which describe-properties had planned. It can name only a saved view, so tasks, a kind and a page of its own would need more signs, and programs without wiki links show raw brackets. A block of code was rejected too: other programs show code to a person.

- A `;` in a kind or a view is written as `%3B`, because it ends a word of the title.
- A part stands by itself in the page. In a list, a box or a quotation the same signs are a link, and those of a tab a heading.

## A tab in the file

A heading of any level that ends with `<!-- tab -->`. The first one begins the tabs, and each goes to the next one or to the end of the page. The text before the first one stands above the tabs.

## What the editor gets

| In the file | In the document |
| --- | --- |
| A part | `{"type": "part", "attrs": {"show": "table", "to": "/varieties", "title": "All varieties", "kind": "variety", "view": "Board", "whole": false}}`. `kind` and `view` are `null` if they are missing |
| A tab | `{"type": "heading", "attrs": {"level": 2, "tab": true}, "content": […]}`. Any other heading has no `tab` |

- Where a part leads stands in `links` of the page under the `to` of the part, as for every link. If it is not there, or its page is gone, the app says so and shows nothing of it.
- A part is one piece of the document. `same`, `was` and `node` work as for every other piece.
- A new part writes its address as `/` and the key. A page that moves is still found by its old address.

## The page of a part

`whole` is all that a program needs to find it: among the pages below the place, the one whose text has a part with `whole` and the same `show`. Lists of rows leave such pages out. The side list shows them.
