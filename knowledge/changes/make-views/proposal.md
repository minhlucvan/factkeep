# Views that anybody can make, and that agents can build

## Why

Since 0.2.0 a company describes its own kinds of pages. How they look is still ours: five layouts of a table, and three parts that a page can hold. Who wants three numbers on top of every Variety, a chart of the stock, or one screen for the morning has to wait for us.

The owner asked on 29 December 2026 for a system that stands on two strong legs, the data model and views that can be put together freely, bound to the data, and made and looked after by agents. [D-a-space-is-code-underneath](../../decisions/D-a-space-is-code-underneath.md) holds the whole idea. This change is the first step: **views without code.**

## What Changes

- **Views, under Company, beside Kinds.** Each view is a page with its own history, comments and yes.
- **A view says three things:** what it reads, what it works out, and how it looks. Nothing in it is code, so an agent can write one in seconds, and it can do no harm.
- **Four sizes of the same thing:** a block on a page, the layout of a kind, a page made of blocks, and later an app. A bigger one is made of smaller ones.
- **Looks that we make:** number, table, board, cards, list, calendar, bars, line, progress, text, and columns to put others side by side.
- **Values that are worked out,** as part of a kind: a formula of its own properties, or a count or sum over the pages that lead to it.
- **What a view shows is what the reader may read.** Two people can see two different sums, and each is right for them.
- **An agent makes it from a sentence.** The draft stands on the page at once for who asked, with real data. Others see it after a yes.
- **One switch turns a view off** everywhere.

## Capabilities

### New Capabilities

- `views`: what a view is, where it lies, who can change it, its yes, its switch
- `view-reading`: how a view is bound to the data, and whose rights count
- `view-looks`: the looks, how they are put together, and what each must do for everybody
- `computed-values`: properties whose value is worked out

### Modified Capabilities

None. The views of a table and the parts in a page stay as they are. A part can now also show a view.

## Impact

- **Who owns it:** the shapes go to `crates/contract`, the reading, sums and formulas to `crates/core` as pure rules, the rights and the answer to `crates/app`, the doors to `crates/server` and `crates/mcp`, the looks to `web/`. No new crate and no new import rule.
- **Built-in kinds** get one more: `view`.
- **An outside library for charts** is not planned. Bars and lines are drawn by us, because the first load of the app has 15 kB left.

## Not in this change

- **Scripts, buttons and apps:** [build-apps-in-a-space](../build-apps-in-a-space/proposal.md).
- **Editing it all as files:** [keep-a-space-as-code](../keep-a-space-as-code/proposal.md).
- **HTML and JavaScript of your own:** [run-html-you-trust](../run-html-you-trust/proposal.md). It comes right after this, at the risk of whoever trusts it.
- **Showing Office files and PDFs:** [look-at-files-in-the-app](../look-at-files-in-the-app/proposal.md).
- **Views across several spaces,** and data that is not in Factkeep.
- **Views for people without a login.**
