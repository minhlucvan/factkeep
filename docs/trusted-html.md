# Trusted HTML

A page or view in HTML can be a map, a drawing board or a tool that somebody already made. Its scripts stay off until a person says **Run it**. When they run, they run apart from Factkeep, at the author's risk. Factkeep does not check what a script does, and nobody can.

## What you see

A page or view in HTML shows at once without its scripts, as before. Above it stands one line:

> Penna made this page. Its scripts are off. **Run it**

**Run it** asks once for each exact version:

> **Do you trust this page?**
> It holds scripts that Penna wrote. Factkeep has not checked what they do.
>
> - It reads: Stock and Price of all Varieties, as far as you may read them
> - It can reach: `cdn.example.org`. **What it reads could be sent there**
> - It cannot get your login, or any other page
>
> Run it for me · Run it for everybody · See the script · No

**Run it for everybody** stands there only for a person who may approve where the page or view stands. Then other people read who trusted it, and are not asked. **See the script** shows what will run. **No** leaves the scripts off.

**What a view in HTML reads is worked out with your rights.** Rows that are hidden from you are not there for its script either. A page in HTML has no named reads; a view in HTML has the reads of its `view.toml`.

## Who may trust, and take it back

**Trust is a decision about scripts, not an approval of the page.** It is kept with the page, with a history, and every version has its own. A page can be trusted and still wait for a yes; an approved page can have its scripts off.

- **For me.** Any person who may read the page or view can run it for themselves. Then it runs for that person alone, and for everybody else it stays without scripts.
- **For everybody.** Only a person who may approve there can run it for everybody. Then it runs for all who may read it, and they see who trusted it.
- **An agent can never give trust,** by any door, whatever its key allows. A mandate does not cover it either.
- **Whoever gave trust can take it back.** Taking back one person's trust stops it for that person; for everybody it stops when no person who may approve still trusts that version for everybody. If the person who trusted it for everybody may no longer approve there, their trust no longer counts.
- **A view can also be switched off** everywhere on its own page. That stops its scripts too. Whoever runs the server can switch scripts off for all spaces or for one space at its start.

**Trust is for one exact version.** Every file of a page or view is part of its version. A change to any of them makes a new version, and trust does not go along: the new version runs for nobody until a person trusts it. The old version keeps the trust it had.

**In a past view,** asked as of a day or public by a day, scripts stay off unless you yourself trusted that exact version, for yourself or for everybody. Another person's trust for everybody does not count there.

## What a script can do, and cannot

A trusted script runs in a frame apart from the app. It never has the same origin as Factkeep, and it cannot get your login, a key, cookies, what the browser keeps, the app around it, another view, or a page that its file does not name. If it calls Factkeep by itself, it gets what somebody without a login gets. It cannot open new windows, submit forms, load another site into a frame or a plug-in, download files, or use the camera.

It can still look like another page, such as a login. **Never type a password or a secret into a page or view in HTML.** It can also be slow, and make the tab slow; **Stop** is in its line.

### Only the rows its view names

A view in HTML reads rows through the view bridge that Factkeep adds to a trusted view. `view.toml` lists its reads, each by a name. Inside the page:

- `await factkeep.read("beds")` gives the fields and rows of the read named `beds`, worked out for whoever opened the view, at the exact trusted version. It gives only the fields that `view.toml` names, and says which page each row came from. A name that is not in `view.toml` gives the same "not found" error as a name that is not there.
- `factkeep.on("beds", callback)` tells your script when the rows of that read change, so that it can read them again and draw them. Each read uses the rights of whoever looks and the exact version.
- **Actions are not in 0.4.** A script can only read. It cannot change a page, make a task, ask Factkeep to act in your name, or ask for an action outside the frame.

The address of a running frame carries a ticket for that exact version and the person who opened it. Anybody who has that address while the server remembers it can read its named rows and files; do not pass it on. A page in HTML has no named reads and no `may_reach`; only a view has them.

### Only the addresses its view names

A view says in `view.toml` which addresses its scripts may reach, in `may_reach`, such as `may_reach = ["https://cdn.example.org"]`. When it is missing or empty, the script reaches no other site. When it names an address, the script can load from and send to that address, and the question names each one with **What it reads could be sent there**.

`may_reach = ["anywhere"]` is allowed. The question then says that the script can send what it reads to anyone. Use it only when the view really needs the whole internet. **A library can be handed in with the view instead**, in the same folder, and then no address is needed.

## Stop it, and switch scripts off

- **Stop** in the line above a running frame ends it on your screen now. Opening the page again runs it again if the version is still trusted.
- **Take trust back** on the page or view itself, or switch the view off, when you want it to stop for good. Then the next look shows it without scripts, and an open frame stops when it next asks for its rows or files.
- **Whoever runs the server can switch scripts off for all spaces** with `factkeep server run --no-scripts`, or for one space with `factkeep server run --no-scripts-in SPACE`. `factkeep server new` takes the same options. The switches are read when the server starts; in those spaces no script runs, also where a person trusted it. The trust decisions stay, and count again for that exact version when the server starts without the switch.

## For agents: an HTML view that brings its library

**Agents never trust scripts and never approve a view.** You write the files and hand them in; a person reads them, approves the view, and presses **Run it**. A person can also take trust back, and whoever runs the server can switch scripts off.

1. **Make a folder for the view,** such as `bed-board`, with `view.toml`, `README.md`, the HTML file, and any JavaScript, CSS or library it uses. It is handed in as `views/NAME`. An `html` look names its file. The reads you will ask from JavaScript are the same `[read.NAME]` entries that a view has; only the fields you name there are given. Put your library in the folder too, so the view needs no address.
2. **Try the file** with `view.try` until `view.toml` has no faults. It checks `view.toml`, not your scripts. Check the HTML and JavaScript in a browser yourself.
3. **Hand in the folder** as an artifact at `views/NAME`, with `factkeep artifact put views/NAME FOLDER --title "Title"`. A task can push the same folder. `view.save` sends `view.toml` and `README.md`, not new HTML or script files; hand in the whole folder when the view has other files. Ask a person to open the view, say yes to its version, and press **Run it**.
4. **Change it** by handing the folder in again with `--saw` the version you read. Any changed file is a new version, and the new version runs for nobody until a person trusts it again.

**Rules for the script:**

- Read only through `factkeep.read` and `factkeep.on`, by the names in `view.toml`. Do not write code that expects a login, a key, the app, another view or another page. There are no actions yet: the script cannot change anything in Factkeep.
- Leave `may_reach` out unless the view must reach another site. If it must, name only the origins it needs, such as `https://cdn.example.org`; `anywhere` is almost never needed. Never write a password or a key into the page or script.
- A library, font or style that you use must be in the folder and loaded by a relative path, unless its origin is in `may_reach`. No build step runs in Factkeep: hand in the finished HTML, CSS and JavaScript.

## Example: a bed board with its own library

Suppose the space has a kind `bed` with the properties `Row` and `Variety`. This view reads all beds once, draws them as a list with its own `lib.js`, and draws them again when the rows change. It names no addresses, so it needs no network.

```sh
mkdir -p bed-board
cat > bed-board/view.toml <<'END'
view = 1
title = "Where our beds are"
# may_reach = ["https://cdn.example.org"]   # only if the view must reach another site

[read.beds]
kind = "bed"
fields = ["title", "Row", "Variety"]
sort = { property = "Row" }

[[show]]
look = "html"
file = "index.html"
END
cat > bed-board/README.md <<'END'
# Where our beds are

The beds of the nursery by row, drawn as HTML. It reads the names, rows and varieties of beds.
END
cat > bed-board/index.html <<'END'
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Where our beds are</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <h1>Where our beds are</h1>
  <p id="status" role="status">Reading the beds…</p>
  <ul id="beds"></ul>
  <script type="module" src="app.js"></script>
</body>
</html>
END
cat > bed-board/style.css <<'END'
body { font: 16px/1.4 system-ui, sans-serif; margin: 1rem; color: #222; background: #fff; }
h1 { font-size: 1.25rem; }
#status { color: #555; }
ul { list-style: none; padding: 0; display: grid; gap: .5rem; grid-template-columns: repeat(auto-fill, minmax(14rem, 1fr)); }
li { border: 1px solid #ccc; border-radius: .4rem; padding: .5rem .7rem; }
END
cat > bed-board/lib.js <<'END'
/** Tiny local library: read the cells of a row and draw one item for each bed. */
export const cellText = (cell) => {
  const words = cell?.words ?? [];
  return words.length ? words.join(", ") : (cell?.why ?? "");
};

export function bedItems(read) {
  return (read.rows ?? []).map((row) => {
    const li = document.createElement("li");
    const label = (read.fields ?? [])
      .map((field, at) => `${field.name}: ${cellText(row.cells?.[at] ?? {})}`)
      .join(" · ");
    li.textContent = label;
    return li;
  });
}
END
cat > bed-board/app.js <<'END'
import { bedItems } from "./lib.js";

const list = document.querySelector("#beds");
const status = document.querySelector("#status");

function draw(read) {
  list.replaceChildren(...bedItems(read));
  status.textContent = `${read.rows.length} beds`;
}

async function refresh() {
  try {
    draw(await factkeep.read("beds"));
  } catch (error) {
    status.textContent = "The beds cannot be read now.";
  }
}

await refresh();
factkeep.on("beds", refresh);
END
```

Hand the folder in with `factkeep artifact put views/bed-board bed-board --title "Where our beds are"`.

A person then opens the view, approves its version, and presses **Run it**. Changing any of these files makes a new version, which needs a person's trust again.

## Limits

- **A script is at its author's risk.** Factkeep does not check it. It can look like another site or a login, so never type a password or a secret into it.
- **With an address in `may_reach`, what the script reads can leave.** `may_reach = ["anywhere"]` lets it send what it reads to anyone; the question says so.
- **No address is not proof that nothing gets out.** The frame is closed as far as browsers allow, but browsers have faults and nobody can prove that no data leaves.
- **A script can be slow,** and can make the tab slow. Use **Stop** in its line.
- **Not everybody can use it.** Keyboard use, screen readers, phones and the look are up to the author. A view that reads rows can still be shown as a table.
- **Agents and mandates cannot trust scripts.** Trust belongs to an exact version and to one person or everybody. A view switched off, a past view not trusted by you, or a server with scripts switched off runs no script.
- **Actions, and scripts that change Factkeep, are not in 0.4.** Scripts can only read the rows their view names.
- [Limits](limits.md#trusted-html) has the whole list, including what was not tried.
