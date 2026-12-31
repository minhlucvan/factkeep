# Design

## What a person sees

A page or view in HTML shows at once, without its scripts, as today. Above it stands one line:

> Penna made this page. Its scripts are off. **Run it**

"Run it" asks once for each version:

> **Do you trust this page?**
> It holds scripts that Penna wrote. Factkeep has not checked what they do.
> - It reads: Stock and Price of all Varieties, as far as you may read them
> - It may call or load: `cdn.example.org`. **What it reads could be sent there**
> - It can send what it reads by making this frame go to another address; browsers do not stop that
> - It cannot get your login, or any other page
>
> Run it for me · Run it for everybody · See the script · No

"For everybody" is there only for somebody who may approve. Then others read "Ana trusted this" and are not asked.

## A view in HTML

```toml
# views/seed-map/view.toml
view = 1
title = "Where our seed grows"
may_reach = ["https://cdn.example.org"]     # nothing, if it is missing

[read.beds]
kind = "bed"
fields = ["title", "Variety", "Row", "Column"]

[[show]]
look = "html"
file = "index.html"
```

```html
<div id="map"></div>
<script type="module">
  const beds = await factkeep.read("beds");
  draw(beds);
  factkeep.on("beds", draw);                 // when something changed
  move.onclick = () => factkeep.do("move", { bed, row });
</script>
```

Three calls, and no more: `read`, `on` and `do`.

## Walls that stay, also with trust

| Wall | How | What it keeps |
| --- | --- | --- |
| Apart from the app | A frame with `sandbox="allow-scripts"`, and never `allow-same-origin` | It cannot read the login, the app, what the browser kept, or another view |
| Only named data | The app answers `read` by the names in `view.toml`, with the rights of whoever looks | It gets no other page |
| Only named addresses | A content policy for each version, made by the server | It calls and loads only there. It can still make its own frame go to another address, with what it reads; browsers allow that, and the question says so |
| It stays in the app's window | The app allows frames only from its own server. No new windows, no downloads, no camera | It cannot turn the app or the window into another site |
| Its name around it | The app draws it outside the frame | One can always see that this is not Factkeep |
| An action asks outside the frame | "Sell 20 g of Deer Tongue?" stands in the app, and the person presses there | A script cannot do something in their name alone |

They cost an author almost nothing: a page that works from a file on a computer works here too, apart from what the browser keeps between visits.

## What the risk is

The question says it in one line, and `docs/limits.md` in full:

- **With an address it may reach, a script can send away all that it reads.** `may_reach = ["anywhere"]` is allowed, and then the question says "It can send what it reads to anyone".
- **It can look like something else,** such as a login. Never type a password in it. Nobody can check this for a page in HTML.
- **It can be slow,** and make the tab slow. "Stop" stands in its line.
- **A script can send what it reads by making its own frame go to another address.** `may_reach` limits calls and loads, not that. Browsers allow it and the app cannot refuse it; the question says so.
- **Browsers have faults.** Without addresses the frame is closed as far as browsers can do it, and nobody can prove that nothing gets out.
- **Not everybody can use it.** Keyboard, screen readers and phones are up to the author. If a view reads rows, "Show as a table" is always there.

## Decisions

1. **Trust is a decision like a yes,** stored beside the page with the person, the version, and whom it is for. So it has a history and can be taken back. It is no approval of what the page says: a page can be trusted and not approved, and approved and not trusted.
2. **An agent can never give it.** A mandate does not cover it either, as for every other code ([D-approve-ahead-of-time](../../decisions/D-approve-ahead-of-time.md)).
3. **All files of the version count.** A changed picture is a new version too, which is strict and simple.
4. **A library can be handed in with the page** instead of loaded from an address. Then no network is needed. The guide for agents says to do this first.
5. **In "as of", scripts stay off,** unless that version was trusted by whoever looks.

## Rejected

| Instead | Why not |
| --- | --- |
| Scripts with the full rights of the app, as plugins of Obsidian have | One bad script would get the login and every space. The owner asked for risk by choice, and nobody can choose this for their team |
| Trust for everything that one agent writes | One page with a hidden order in it would be enough to turn the agent. Look at it again if people say yes ten times a day without reading |
| No network at all | Maps and libraries would not work, and people would take the page out of Factkeep |
| Cleaning the script and running what is left | It looks safe, and is not |

## What would reverse it

A script gets something of the space out to an address, other than by making its own frame go to that address, or it changes something in Factkeep. Then all scripts are switched off with the next version, until it is mended.
