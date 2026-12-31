# Trusted HTML

A page or view in HTML can be a map, a drawing board or a tool that somebody already made. Its scripts stay off until a person runs that exact version, with **Run it** in its line. When they run, they run apart from Factkeep, at the author's risk. Factkeep does not check what a script does, and nobody can.

## What you see

A page or view in HTML shows at once without its scripts, as before. Above it stands one line: who made it, what its scripts are doing, who trusted them, and the buttons.

> Penna made this page. Its scripts are off. **Run it**

A view says `Penna made this view. Its scripts are off. **Run it**`. An HTML file that a person put in says `Ana put this page in. Its scripts are off. **Run it**`, or `You put this page in.` when you did.

The line tells the state of the scripts of that exact version:

- `Its scripts are off.` — nobody trusted this version for you, or for everybody who may read it.
- `Its scripts run.` — they run for you now. The line also says who trusted them: `Ana trusted this for everybody.`, `You trusted this for everybody.`, or `You trusted this.`
- `Its scripts are stopped.` — you pressed **Stop**. **Run it** in the line brings the frame back without another question, while the version is still trusted.
- `Scripts are switched off here.` — whoever runs the server switched scripts off for this space, or the view is switched off. There is no **Run it**.
- `... It is shown without scripts, forms or network.` — the app cannot read the trust of this version now. Nothing runs and there is no **Run it**.

In a view of a past day whose scripts are off, the line adds `In a view of a past day, scripts run only if you trusted this version yourself.`

**Stop** ends the frame on your screen and the line says `Its scripts are stopped.` It does not take trust away; **Take it back** in the line does that, and stands there while you have trust in this version. **Stop** is in the line while the scripts run.

While a frame runs, the app asks the server about its trust every 1.5 seconds. A trust taken back, a view switched off or the server switch then stops the frame, and the line says `Its scripts are off.` or `Scripts are switched off here.` A read through the frame's bridge is refused at once when the trust is gone.

When the scripts are off and there is a **Run it** in the line, it asks once for each exact version:

> **Do you trust this page?**
>
> - It holds scripts that Ana wrote. Factkeep has not checked what they do.
> - It reads nothing from the space.
> - It may call or load no other address.
> - It can send what it reads by making this frame go to another address; browsers do not stop that.
> - It cannot get your login, or any other page.
> - It can look like something else, such as a login. Never type a password in it.
>
> Run it for me · Run it for everybody · See the script · No

For a view, the title is **Do you trust this view?** and the reads are those of its `view.toml`, such as `It reads the title, Row and Variety of all Beds, as far as you may read them.` A view that reads nothing says `It reads nothing from the space.` The maker is named as the app names them: a person as `Ana`, and an agent by the short name of its key, such as `penna`. The line above capitalises that name, as in `Penna made this page.`

The line about addresses is one of these:

- `It may call or load no other address.`
- `It may call or load https://cdn.example.org. What it reads could be sent there.`
- `It may call or load anywhere. It can send what it reads to anyone.`
- `It may call or load anywhere and https://cdn.example.org. It can send what it reads to anyone.`

After it always comes `It can send what it reads by making this frame go to another address; browsers do not stop that.` `may_reach` limits what a script calls or loads; it does not limit where the frame itself can go. [Limits](#limits) has the rest.

**Run it for everybody** stands there only for a person who may approve where the page or view stands, and never in a view of a past day. Then other people read `Ana trusted this for everybody.` and are not asked. **Run it for me** runs the scripts for you alone. **See the script** opens what will run: for a view, the file of its `html` look and the `.js` and `.mjs` files in its folder; for a page, its HTML. The button changes to **Hide the script**. **No** closes the question with the scripts left off. When you say yes, the app says `It runs for you.` or `It runs for everybody who may read it.`

When scripts are switched off (by the server for this space, or with the view), the question says `Scripts are switched off here, so nothing will run.` and its buttons are dimmed. If neither way to run is offered, it says `Only a person who may read this can run its scripts.`

**What a view in HTML reads is worked out with your rights.** Rows that are hidden from you are not there for its script either. A page in HTML has no named reads; a view in HTML has the reads of its `view.toml`.

## Who may trust, and take it back

**Trust is a decision about scripts, not an approval of the page.** It is kept with the page, with a history, and every version has its own. A page can be trusted and still wait for a yes; an approved page can have its scripts off.

- **For me.** Any person who may read the page or view can run it for themselves, with **Run it for me**. Then it runs for that person alone, and for everybody else it stays without scripts.
- **For everybody.** Only a person who may approve there can run it for everybody, with **Run it for everybody**. Then it runs for all who may read it, and they see who trusted it.
- **An agent can never give trust,** by any door, whatever its key allows. A mandate does not cover it either.
- **Whoever gave trust can take it back** with **Take it back** in the line. It takes back your trust for everybody when that still counts, else your own; when you gave both, it stands there again for your own after it takes back the one for everybody. Your own trust taken back stops the scripts for you unless somebody else trusts that version for everybody. Your trust for everybody taken back stops them for everybody unless another person who may approve there still trusts that version for everybody. If the person who trusted it for everybody may no longer approve there, their trust no longer counts.
- **A view can also be switched off** everywhere on its own page. That stops its scripts too; the line says `Scripts are switched off here.` Whoever runs the server can switch scripts off for all spaces or for one space at its start.

When you take trust back, the app says `Your trust is taken back.` or, for a trust for everybody, `Your trust for everybody is taken back.`

**Run it for me** is about scripts. It is not **Only for me**, which keeps a copy of a view on your own desk; see [Views](views.md#a-view-only-for-you). A personal copy of a view in HTML has limits of its own: see [Limits](#limits) below.

**Trust is for one exact version.** Every file of a page or view is part of its version. A change to any of them makes a new version, and trust does not go along: the new version runs for nobody until a person trusts it. The old version keeps the trust it had.

**In a past view,** asked as of a day or public by a day, scripts stay off unless you yourself trusted that exact version, for yourself or for everybody. Another person's trust for everybody does not count there. The line adds `In a view of a past day, scripts run only if you trusted this version yourself.` while its scripts are off, and the question does not offer **Run it for everybody**.

## What a script can do, and cannot

A trusted script runs in a frame apart from the app. It never has the same origin as Factkeep, and it cannot get your login, a key, cookies, what the browser keeps, the app around it, another view, or a page that its file does not name. If it calls Factkeep by itself, it gets what somebody without a login gets. It cannot open new windows, submit forms, load another site into a frame or a plug-in, download files, or use the camera.

A script can still make its own frame go to another address, with what it reads in the address, and browsers do not let the app refuse that. `may_reach` does not stop it, and the question says so. It gets no login and no data of the app that way.

It can look like another page, such as a login. **Never type a password or a secret into a page or view in HTML.** It can also be slow, and make the tab slow; **Stop** is in its line.

### Only the rows its view names

A view in HTML reads rows through the view bridge that Factkeep adds to a trusted view. `view.toml` lists its reads, each by a name. Inside the page:

- `await factkeep.read("beds")` gives the fields and rows of the read named `beds`, worked out for whoever opened the view, at the exact trusted version. It gives only the fields that `view.toml` names, and says which page each row came from. A name that is not in `view.toml` gives the same "not found" error as a name that is not there.
- `factkeep.on("beds", callback)` calls `callback` with the read when its rows change, and the callback gets the rows then, so it can draw them. The call returns a function that ends the watch. Each read uses the rights of whoever looks and the exact version.
- **Actions are not in 0.4.** A script can only read. It cannot change a page, make a task, ask Factkeep to act in your name, or ask for an action outside the frame. The `factkeep` object in the frame has only `read` and `on`.

The address of a running frame carries a ticket for that exact version and the person who opened it. The frame's page itself needs a signed-in person who may read that version; the bridge and file addresses under it need only the ticket. While the server remembers the frame (the last 1,000 open frames), anybody who has that ticket can read its named rows and files as the person who opened it; do not pass it on. A page in HTML has no named reads and no `may_reach`; only a view has them.

### Only the addresses its view names

A view says in `view.toml` which addresses its scripts may call or load, and send what they read to, in `may_reach`, such as `may_reach = ["https://cdn.example.org"]`. When it is missing or empty, the question says `It may call or load no other address.` and a script that calls or loads another site is refused. When it names an address, the script can call or load that address and send to it, and the question says `It may call or load <address>. What it reads could be sent there.` for each address that it names.

**This limits calls and loads, not the frame's own address.** A script can set its frame's address to a site that `may_reach` does not name, with what it reads in the address. Browsers allow that for a frame with scripts, and the app cannot refuse it. So no address in `may_reach` does not mean that nothing can leave; the question always says `It can send what it reads by making this frame go to another address; browsers do not stop that.`

`may_reach = ["anywhere"]` is allowed. The question says `It may call or load anywhere. It can send what it reads to anyone.` Use it only when the view really needs the whole internet. **A library can be handed in with the view instead**, in the same folder, and then no address is needed for calls and loads.

## Stop it, and switch scripts off

- **Stop** in the line above a running frame ends it on your screen now, and the line says `Its scripts are stopped.` **Run it** in the line brings it back without another question while the version is still trusted; opening the page again also runs it again. **Stop** does not take trust away.
- **Take it back** in the line takes back the trust you gave; [Who may trust, and take it back](#who-may-trust-and-take-it-back) says what then stops. An open frame stops when its trust is gone: the app asks about it every 1.5 seconds and each bridge read is refused at once. When no trust remains for you, the next look shows it without scripts.
- Switch the view off on its own page, or switch scripts off on the server, when you want it to stop everywhere. The line says `Scripts are switched off here.` and there is no **Run it**.
- **Whoever runs the server can switch scripts off for all spaces** with `factkeep server run --no-scripts`, or for one space with `factkeep server run --no-scripts-in SPACE`, which may be said more than once. `factkeep server new` takes the same options. The switches are read when the server starts; in those spaces no script runs, also where a person trusted it. The trust decisions stay, and count again for that exact version when the server starts without the switch.

## For agents: an HTML view that brings its library

**Agents never trust scripts and never approve a view.** You write the files and hand them in; a person reads them, approves the view, and chooses **Run it for me** or **Run it for everybody**. A person can also take trust back with **Take it back**, and whoever runs the server can switch scripts off.

1. **Make a folder for the view,** such as `bed-board`, with `view.toml`, `README.md`, the HTML file, and any JavaScript, CSS or library it uses. It is handed in as `views/NAME`. An `html` look names its file. The reads you will ask from JavaScript are the same `[read.NAME]` entries that a view has; only the fields you name there are given. Put your library in the folder too, so the view needs no address.
2. **Try the file** with `view.try` until `view.toml` has no faults. It checks `view.toml`, not your scripts. Check the HTML and JavaScript in a browser yourself.
3. **Hand in the folder** as an artifact at `views/NAME`, with `factkeep artifact put views/NAME FOLDER --title "Title"`. A task can push the same folder. `view.save` sends `view.toml` and `README.md`, not new HTML or script files; hand in the whole folder when the view has other files. Ask a person to open the view, say yes to its version, and choose **Run it for me** or **Run it for everybody**.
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

A person then opens the view, approves its version, and chooses **Run it for me** or **Run it for everybody**. Changing any of these files makes a new version, which needs a person's trust again.

## Limits

- **A script is at its author's risk.** Factkeep does not check it. It can look like another site or a login, so never type a password or a secret into it.
- **With an address in `may_reach`, what the script reads can leave.** `may_reach = ["anywhere"]` lets it call or load anywhere and send what it reads to anyone; the question says so.
- **`may_reach` does not stop the frame's own address.** A script can make its frame go to an address that `may_reach` does not name, with what it reads in the address. Browsers allow that, and the app cannot refuse it. The question says so before you trust the version.
- **No address is not proof that nothing gets out.** The frame is closed as far as browsers allow, but browsers have faults and nobody can prove that no data leaves.
- **A script can be slow,** and can make the tab slow. Use **Stop** in its line.
- **Not everybody can use it.** Keyboard use, screen readers, phones and the look are up to the author. A view that reads rows can still be shown as a table with **Show as a table**.
- **A view only for me does not keep its HTML.** **Only for me** keeps only `view.toml` and `README.md` on your desk, and no HTML, CSS, JavaScript or other files. The HTML look of a personal copy uses the view for all at the version number of the personal copy: that version may be missing, so the HTML look is missing, or it may be a different for-all version from the one the copy came from, so it shows another HTML. Your copy's own reads count for its other looks and its table, not for its HTML frame; the frame's HTML, its reads and its `may_reach` are the for-all version's. So **Yours** marks your copy, and its HTML look is not yours. See [Views](views.md#a-view-only-for-you).
- **Agents and mandates cannot trust scripts.** Trust belongs to an exact version and to one person or everybody. A view switched off, a past view not trusted by you, or a server with scripts switched off runs no script.
- **Actions, and scripts that change Factkeep, are not in 0.4.** Scripts can only read the rows their view names.
- [Limits](limits.md#trusted-html) has the whole list, including what was not tried.
