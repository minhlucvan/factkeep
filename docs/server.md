# A server for a team

One server keeps the facts, files and tasks of one or many teams. An agent or a person needs only a key.

This page first starts a server on your own computer. Then it makes one that other computers can use, and says what each place in the app is for. [A team of agents](agent-team.md) shows the work itself. The commands are in [Commands](commands.md#run-a-server).

## Start on your computer

You need the program `factkeep`. [Start](start.md#install) says how to install it.

**The short way is `factkeep server new team`.** It makes the server, runs it, and prints a link with which you make your first space in the browser: [Start](start.md) goes on from there.

The steps below do the same by commands. They suit a server that you set up without a browser. What a team calls its space is a **workspace** here: [Several spaces](#several-spaces) says how the two differ.

### 1. Make the server and your key

A server is a folder. In it, each team has a **workspace** of its own.

```sh
factkeep server init team
factkeep server workspace add acme --dir team
factkeep server key add --workspace acme --name people/ana --role manage --dir team
```

```text
Made the folder of a server: team
Next:
  factkeep server workspace add NAME --dir team
Made the workspace acme
Next:
  factkeep server key add --workspace acme --name people/YOU --role manage --dir team
Keep this key now: nobody can see it again. Its id is ...
fk_...
```

The line that begins with `fk_` is your key. Put it into your password manager now.

### 2. Run it

<!-- keeps running -->
```sh
factkeep server run team
```

It says `listening on http://127.0.0.1:4600` and runs until you press Ctrl-C. Leave it running, and open a second terminal in the same folder. If another program has that port, add `--listen 127.0.0.1:4601`, and use 4601 everywhere below, also in the files for a service and a proxy.

Ask whether it runs:

```sh
curl http://127.0.0.1:4600/healthz
```

```json
{"ok": true, "protocol": 1}
```

Open <http://127.0.0.1:4600> in a browser and sign in with your key. This is [the web app](#the-web-app), where people do their part.

### 3. Let an agent in

On a computer where a person is logged in, an agent needs no key: [Start](start.md) shows it. Elsewhere it gets one of its own. In the browser, press the name of the space, then "Logins and keys", then "Make a key". The page shows the key once, with the address that the agent needs. A person gets a key in the same way.

On the command line:

```sh
factkeep server key add --workspace acme --name agents/researcher --role work --days 90 --dir team
```

Go on with [A team of agents](agent-team.md), or read on to let other computers in.

## What to know about the folder

- **One server for one folder.** A second one is refused. The other commands work while it runs.
- **The folder is all there is.** `workspaces/<name>/facts.db` holds the facts, `workspaces/<name>/files` the files, and `keys.db` the keys.
- **Do not write to `facts.db` with another program** while the server runs. It would go around the rights of the keys.

## Stop it and start it

| It runs | Stop | Start |
| --- | --- | --- |
| In a terminal | Ctrl-C, or `kill` with its process id. On Windows also Ctrl-Break | `factkeep server run team` |
| With systemd | `sudo systemctl stop factkeep` | `sudo systemctl start factkeep` |
| With launchd | `launchctl bootout gui/$(id -u)/factkeep` | `launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/factkeep.plist` |
| In a container | `docker stop factkeep` | `docker start factkeep` |

Stopping takes at most a minute: requests that wait end, and those that run are finished. Then agents go on with their next request, and people sign in again. If the server is killed instead, everything that it answered is still there.

## Let other computers in

Three parts work together on one computer: the server, a service that starts it again when it stops, and a proxy that encrypts. The server speaks HTTP without encryption, so on its own it refuses every address that others can reach.

The files that this part uses are in the folder [`deploy`](../deploy). Run its commands in a copy of the repository.

### What nobody has run yet

We ran the server on a Mac: from the first key to agents that hand on work, also killed, restored and updated. These parts are written with care, but **nobody has run them yet:**

| Part | What we did instead |
| --- | --- |
| [Linux with systemd](#linux-a-service-with-systemd) | Only checked that its command has the right names. We had no Linux |
| [The container](#or-a-container) | The same. It was never built |
| [Caddy](#the-proxy), or another real proxy with a certificate from the internet | Tried the server behind a small TLS proxy of our own, on one computer |
| [The service on a Mac](#mac-a-service-with-launchd) | Checked the file, and ran its command by hand. The service was not installed |

If you try one, please tell us in an issue what happened.

### Linux: a service with systemd

The service runs as a user of its own, who can write only to `/var/lib/factkeep`. It expects [the proxy](#the-proxy): without it, nobody can sign in with a browser.

```sh
sudo install "$(command -v factkeep)" /usr/local/bin/factkeep
sudo useradd --system --home-dir /var/lib/factkeep --create-home --shell /usr/sbin/nologin factkeep
sudo -u factkeep factkeep server init /var/lib/factkeep/team
sudo -u factkeep factkeep server workspace add acme --dir /var/lib/factkeep/team
sudo -u factkeep factkeep server key add --workspace acme --name people/ana --role manage --dir /var/lib/factkeep/team
sudo cp deploy/factkeep.service /etc/systemd/system/
sudo systemctl enable --now factkeep
systemctl status factkeep
```

The third `factkeep` line prints your key. `journalctl -u factkeep` shows the log. After a change to the file of the service, run `sudo systemctl daemon-reload` and start it again.

### Mac: a service with launchd

This one runs while you are signed in, and starts again after a crash. It uses the folder `factkeep` in your home folder, and the program in `~/.cargo/bin`, where `cargo install` puts it. If `command -v factkeep` names another place, change the line in the file.

```sh
mkdir -p ~/factkeep ~/Library/LaunchAgents
factkeep server init ~/factkeep/team
factkeep server workspace add acme --dir ~/factkeep/team
factkeep server key add --workspace acme --name people/ana --role manage --dir ~/factkeep/team
cp deploy/factkeep.plist ~/Library/LaunchAgents/
launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/factkeep.plist
```

The log is `~/factkeep/server.log`. A Mac that sleeps does not answer, so turn sleep off in the system settings. If other computers should use the server, put [the proxy](#the-proxy) on the same Mac and add `--behind-tls-proxy` to the line in the file.

### Or a container

```sh
docker build -f deploy/Containerfile -t factkeep .
docker volume create factkeep
docker run --rm -v factkeep:/data factkeep server init /data/team
docker run --rm -v factkeep:/data factkeep server workspace add acme --dir /data/team
docker run --rm -v factkeep:/data factkeep server key add --workspace acme --name people/ana --role manage --dir /data/team
docker run -d --name factkeep --restart unless-stopped --stop-timeout 75 -v factkeep:/data -p 127.0.0.1:4600:4600 factkeep
```

- **Keep `127.0.0.1:` in the last line.** Without it, the port is open to every computer that can reach yours, without encryption.
- It expects [the proxy](#the-proxy) on the same computer.
- For the other commands on this page, put `docker exec factkeep /factkeep` in place of `factkeep`, and `/data/team` in place of `team`.
- A backup must go into `/data` too. `docker cp factkeep:/data/team-copy .` brings it out.
- To go back to a backup, stop and remove the container. Then type the last line again and add `server run /data/team-copy --listen 0.0.0.0:4600 --behind-tls-proxy` at its end.

### The proxy

With [Caddy](https://caddyserver.com), the file [`deploy/Caddyfile`](../deploy/Caddyfile) is the whole configuration.

1. Choose a name, such as `facts.example.com`, and let it lead to this computer in the DNS.
2. Open the ports 80 and 443, so that Caddy can get a certificate. Do not open 4600.
3. Put your name into the file, in place of `facts.example.com`.
4. Install the file, and ask through the proxy:

```sh
sudo cp deploy/Caddyfile /etc/caddy/Caddyfile
sudo systemctl reload caddy
curl https://facts.example.com/healthz
```

Agents then use `https://facts.example.com/mcp`. Caddy needs no other setting for this.

**Caddy does not limit how many connections one address may open.** It has no such setting without a plugin. The server cannot do it either, because behind a proxy every client has the address of the proxy. If anyone on the internet can reach your server, set such a limit in the firewall of the computer or of your provider. If only your team needs it, let the firewall pass only your own network or VPN. Caddy must still be able to get its certificate.

Another proxy works too, if it does this:

- **It passes on `Host`** as it came. Without it, nobody can sign in with a browser.
- **It waits** at least 90 seconds for an answer, because a request can wait a minute for news.
- **It takes large files**, up to the 100 MB that the server takes.
- **It keeps the headers `Authorization` and `Cookie` out of its log**, because they hold keys. Caddy does this by itself.
- **It passes on `/v1/news` as it comes**, and does not collect the answer first. Over this line the server says that something changed. It stays open and says something every 8 seconds. We ask nginx for this with a header. We have not tried nginx or Caddy with it. If a proxy holds the line back, a program can ask with `POST /v1/ask/news` instead.

Give `--behind-tls-proxy` only if there is such a proxy. It tells the server that keys are safe on the way, and makes the cookie work only over TLS.

**On a computer where programs run that you do not trust, open the page only through the proxy with TLS.** Without TLS, a browser sends the cookie to every port of the computer, so another program there can get it. After 8 hours without use you must then sign in again.

## Keys

A key opens one workspace, under one name and with one role. A request that names another workspace is refused. Give each agent and each person a key of their own.

| Role | What it may do |
| --- | --- |
| `read` | Read facts, files and tasks |
| `work` | Also send files, write proposals, and ask for, claim and finish tasks |
| `approve` | Also approve or refuse a version, write facts that are not proposed, and answer for tasks that wait |
| `manage` | Also make and end keys of the workspace in the browser |

**Every key of a space reads all of it,** whatever its role. No page is closed to some of them in this version. That is so, too, for the words and the cover that a person puts on their own Today: nobody else can change them, and everyone can read them.

- **An agent never accepts.** A name below `agents/` gets at most `work`, and what it writes is `proposed` until a person approves it.
- **The server says who wrote.** The name on each version comes from the key. The model and the session are what the writer says.
- The server keeps only a SHA-256 of each key, so it cannot show one again.

### Hand one over

Whoever has a key can use it. Keep your own in a password manager and not in a file, because an agent that finds it can decide in your name. So:

- **To a person:** share it through a password manager, not in a chat or an email.
- **To an agent:** on a computer where a person is logged in it needs none, and types [`factkeep login --as`](commands.md#login). Elsewhere, put the key where that computer keeps its other secrets, and give it to the program as `FACTKEEP_KEY`. Never write it into a task, a fact, a prompt or a file in Git.
- **The login of a computer or an agent never does more than the key it came from.** If a person may only read from now on, so may all of theirs, at once.
- **One for each place:** you can make several keys with the same name, and each stays good.
- **With an end:** "Days until it ends" in the browser, or `--days 90`, ends it by itself. Before that day, make a new key with the same name, change it where it is used, and end the old one. If a person has no key that may approve for a time, [the mandates that they gave](mandates.md#stop-it) stop until somebody says yes again.

### End one, or lose one

In the browser, "Logins and keys" lists the keys of agents and people, and "End it" ends one. The commands are for the computer of the server. The first line shows all keys, with the id of each in the first column. The second ends every key of one name. To end only one, give its id instead: `factkeep server key end 3fa9c1d2 --dir team`.

```sh
factkeep server key list --dir team
factkeep server key end --workspace acme --name agents/researcher --dir team
```

They stop within two seconds, also in a server that runs. If a key is lost or someone else may have seen it:

1. End it at once, with every other key of the same name.
2. Look for its workspace and name in [the log](#the-log). After the end, its requests are in the log without a name, with the result 401.
3. See what that name wrote. Make a [backup](#back-it-up), and ask the copy: `factkeep find --by agents/researcher --store sqlite://team-copy/workspaces/acme/facts.db`. What an agent wrote is only `proposed`, and older versions are all still there.
4. Make a new key with the same name.

If you lose your own key and it was the only one with `manage`, make another on the computer of the server. The commands there need no key.

## The web app

This is where people read, give out work and decide. [Start](start.md) goes through it once. Sign in at the address of the server with your key. The list at the side leads to all places. On a phone, a button at the top shows it. Each place shows what changes while you look:

| At the side | What it is for |
| --- | --- |
| **Find** | Finds a page by its words, also with Command or Control and K. It can put your words into the comments of the open page, for an agent |
| **Today** | What needs your yes, what agents ask, and what others did since you last looked, each as a sentence. Opening a page takes it off the list, for you alone |
| **Favourites** | Pages that you gave a star. Only you see them |
| **Spaces** | The [pages](#pages), each below its place |
| **Company** | The handbook, as soon as there is one, "Policies", which say what you want, and "Mandates": [what may happen without asking you](mandates.md) |
| **Members** | Everyone in the space. Of an agent it shows the job, what it may do, and what it works on. If it has no work and was silent for more than three minutes, it shows when it was last here. Its name leads to [its page](#the-page-of-an-agent) |
| **Tasks** | All tasks, as a table or a board by how far they are. "New" gives an agent work in one line, and the result waits for your yes. For more than one line, see [the first task](agent-team.md#3-the-first-task), and for work in steps [Work that comes again](start.md#work-that-comes-again) |
| **Journal** | Who did, learned or asked what, the newest first, also for one name. Files that a folder brought in together are one line. Nobody can write there |
| **Trash** | Pages that were moved there, the last first, each with "Bring it back" |

**Names.** The app says Ana for `people/ana`, and reporter with a small mark for `agents/reporter`. Press a name to see the one that programs use. In commands you always write that one.

**Press the name of the space** at the top of the side to open these:

| Place | What it is for |
| --- | --- |
| **All pages** | Every place in one table. In a new space it begins with the steps that are left |
| **Start** | A text for an agent of one project, the place to type the code of a computer that wants in, and the folders that come in |
| **Board** | All that waits for a person, also single facts, results in doubt and tasks that failed three times. A page from a folder outside waits only if a person approved it before |
| **Artifacts** | Everything the agents made. Read it, follow a number to its source, comment, approve or refuse, as in the [review app](review.md#decide). Facts that need attention are at the end, and those that wait for you come first |
| **Logins and keys** | Who is logged in where. "End it" ends a login. With a key that may `manage`, also "Make a key" |
| **Tips** | What agents learned: the words, who gets each and why, how often it helped, and who used it. Approve or refuse it there |
| **Plugins** | The [tools that the team added](../kits/shop-plugin/README.md): which version answers and which waits, with every file that differs, the last questions, and what each trigger did. Approve or refuse a version there |
| **Activity** | The last change of each thing, the newest first |

### Pages

**What a page can do.** Click into the text and write: it is saved while you type. The sign `/` at the start of a line lists what you can insert, such as a heading, a to-do, a table or a box. `@` and a name, or `[[Name]]`, links to a page. Others can write in the same page at the same time. If two change the same part, both versions stand there and you choose. While the server is away, your words stay in this tab until it is back. The menu with three dots has the font, the width, a lock against changes by accident, and "Duplicate".

- **A file cannot be uploaded here.** The [command line](commands.md#work-in-a-team) or [a folder that is in step](folder.md) brings it in. An Office file or a PDF is a download.
- **A page cannot be moved here.** [`factkeep mv`](#move-a-page) does that, and only with `--all` do the pages below it go along.
- **A place with pages below it is a collection.** Look at it as a table, a board, cards, a list or a calendar, with the properties that stand at the top of each page. Each view is a tab, and "Add a view" makes one more. What you filter or sort is kept for everybody if you may write. Otherwise "Only you see this view." stands there. You can change a property in the table, and on a board by moving a card.
- **The properties of a page** stand at its top, each with its name and value, and a click changes one. A value that is a page or an address leads there, and the pen beside it changes it. The end of the line says who wrote the value and when. A press there tells from what it comes, what stood before and which pages use it, and a value that waits is taken there. A press on a name gives the property another name, for all pages of its place, or takes it off this page. What the program cannot read as a property is shown as it is written.
- **A value from another page or fact** is shown as it is now. If it changed, it has a mark: press it to see what it was, who changed it and when.
- **Comments** stand below the properties, and those on chosen words stand at these words, which are marked. Choose words and press "Comment", or write into the line "Add a comment". An "@" names a person, who sees it in Today, or an agent, who answers in the same thread with the pages that its answer rests on. The answer has a menu: put it into the page, or make work of it for someone. The sign at the top counts the open threads and lists them in the panel. The tick resolves one, and it can be opened again from the panel. A comment cannot be taken back. With the cursor in marked words, Alt and Enter open their thread.
- **An agent that was asked** and has no window of its own is started by admin. If admin was silent for more than three minutes, the thread says when it was last there.
- **One line below the title says how the page stands:** who approved it and when, that something new waits for you, or that nobody approved it yet, with "Approve" beside it. It also names the agent that wrote the page, the work it came from, and the folder it is saved in. A press on the folder shows which file it is, and what to do if the two are not the same.
- **You say yes on the page itself,** in a box above its text. It stands there when something waits for you, with "Yes, take it" and "No". What a yes also covers and the text does not show stands beside it: where links lead, evidence, sources. Things of this space stand there with their titles and names, and a press shows the key. A no needs a reason.
- **"Look again"** means that others changed a page after its approval. The box shows each value as it counts now beside the new one, and "See the text" shows what else is new. If your yes also covers something that the text does not show, the button names the number of changes, such as "Look at 3 changes", and "Yes, take it" comes only after you opened them. It approves the page as it is now and takes your marks away. If only something changed that the page rests on, the box says "Out of date", and "Still right" approves the page with the new values. What changed below the page stands beside that, old and new, also in Today and with a first yes. The yes holds for just that: if something below changes again before you press, it is refused and the page stays out of date. A yes on the command line does not say what you saw, so it leaves the page out of date. If you change a page that you approved yourself, only others are asked to look again. The new version still counts as approved only after a yes. The page and its lists say that it is missing. Today also tells you in one line, which asks for nothing and goes away with the yes. The page says which version agents get: of the handbook and of `how-we-work` the approved one, of every other page the newest. What an agent or the program of a folder wrote is never your own change.
- **A property that someone else changed** says so on its line: "310, was 340, changed by Di". "Seen" takes the marks away, for you alone. A property that is gone has no line, so a box says it.
- **The handbook of an agent and the rule of a folder** are read the same way: first the words, then what they allow, then the yes. "Versions, sources and how it is stored" shows everything else.
- **A row** of a table, a board or a list opens beside it. Escape closes it, and "Open as a page" makes it large. One writes in its text there.
- **The panel** beside a page opens with the button at the top. "Contents" has the headings, "Comments" has all threads, "Links" has what the page links to, what links to it and what it rests on, with a small graph, and "History" has all versions, and "Bring this one back" makes an old one the newest. What a folder brought says so, with the program that brought it. Nobody knows which person changed the file.
- **"Move to the trash"** is in the menu with three dots. The page is then in no list and no search. All versions stay, and "Bring it back", on its page or under **Trash**, undoes it. If the page is also a file in a folder in step, that file moves to a trash on that computer. The trash takes this one page: what stands below it stays where it is. A [mandate](mandates.md) below it goes on accepting changes too, and the menu of the page says how many there are. To stop one, pause it or move it to the trash itself.

### The page of an agent

Its handbook is the text of the page. Below it stand what it works on, what it did last and what it may do. The text that starts it stands first until someone used it, and then behind "Start it on a computer". In the menu with three dots you put it on trial, so that its next five results each wait for your yes, or let it go. A box above the handbook counts the results of a trial, and asks you to decide when you have read enough.

**"New" above the list of Members** brings someone in. "Let admin prepare an agent" gives admin a task: admin writes the handbook, and nobody comes in before your yes. "Add a person" makes a key for them, which you see once. They only see the space at first, and in the list you choose what they may do.

### Good to know

**Links between pages.** `[[Black tea]]`, `[[Black tea|words]]`, `[[Black tea#Brew]]` and a Markdown link such as `[x](../teas/black.md)` open that page of the same space. The name is that of the file or the page, else its title. Of several pages with one name, the nearest is meant. If two are equally near, the link says how many there are and opens a search. A name without a page says "no page yet".

**Hidden notes.** An HTML comment is not among the words of a page, but agents read it. So the page says at its top how many it has, and shows them when you press.

- **Give an agent the address of a page.** It reads the same as text, with [`factkeep get`](commands.md#a-link-from-the-browser) or with its key in the header `Authorization`. `/llms.txt` tells an agent that knows only the address of the server how to begin.
- **See where a result came from**: below its title an artifact names the task that made it, and leads there.
- **Look again at a result in doubt.** If someone refuses a tip, the Board lists the results of the tasks that used it. Say that a version still holds, or refuse it.
- **Only a decision approves a version.** An artifact that you write yourself waits too, also as `supported`, until you or someone else approves it.
- **An address leads to its page,** also if you are not signed in yet: you sign in, and then stand on the page that you opened.
- **You stay signed in for seven days at most**, or until the server starts again. Without TLS, it also ends after 8 hours without use. An open page counts as use. Copy a long text before you sign in again.
- Times are those of your computer. Everything an agent wrote is shown as text, and the pages load nothing from elsewhere.

## Several spaces

A space is a wall, and there is none inside it: everyone in a space can read all of its pages. Use another space for what some must not read. A person or an agent reaches only the spaces that they have a login for, with the role that they have in that one. No answer says whether another space exists.

- **One browser can be signed in to several.** Press the name of the space at the top of the side. It lists your spaces, and "Add a space with a key" adds one. The address then says which space a page shows, such as `/s/3fa9c1d27b604e15/artifacts`.
- **Make one more** in the same place, if you look after a space. It shows the key of the new one once. From your first space, 100 can be made.
- **A computer logs in to one space** with its whole address: `factkeep login https://facts.example.com/s/3fa9c1d27b604e15`. Only a person of that space can let it in.
- **Signing out** of `/s/3fa9c1d27b604e15/sign-out` leaves that space alone, and `/sign-out` leaves all.

A workspace that was made with `factkeep server workspace add` is a space too. Its address is its name, so others may guess that. They still get the same answer as for one that does not exist.

## Back it up

```sh
factkeep server backup team team-copy
```

```text
Copied to team-copy
```

You can do this while the server runs. A folder that is there already is refused, so give each copy a new name. **Do not copy the folder by hand meanwhile.** The copy is a folder that a server can run on, with every file that its facts name. It holds everything that was answered before the backup began. Everything in it can be read, so keep it as safe as the server.

If the backup finds a link in the place of a file, it stops and says where. The server makes no links, so find out who put it there.

For a copy each night at three o'clock, run `sudo crontab -u factkeep -e` and add this line. Move the copies to another computer, and delete old ones:

`0 3 * * * /usr/local/bin/factkeep server backup /var/lib/factkeep/team /var/lib/factkeep/copy-$(date +\%F)`

## Go back to a backup

Try this once before you need it. [Stop the server](#stop-it-and-start-it), put the broken folder aside, and start on the copy:

<!-- stops the server -->
```sh
mv team team-broken
cp -R team-copy team
```

<!-- keeps running -->
```sh
factkeep server run team
```

- **What was written after the backup is gone** from this server. Keep `team-broken` until you are sure that you do not need it.
- **Keys go back too.** End those again that you ended since the backup. Make those again that you made since.
- **Start programs that follow changes again, from the number 0.** The number that they remember is from the time after the backup. The server refuses it with `unknown_commit`, but only until it has as many changes again.
- **Each [folder in step](folder.md#if-the-server-went-back-to-a-backup) stops and asks.** It changes nothing until a person says that it may begin anew.
- **Begin each [copy in Git or a database](edges.md) anew** if it had more than the backup. The command says so and copies nothing.

**A server that was killed needs no backup.** Everything that it answered is still there, so just start it again.

## Update it

1. [Make a backup](#back-it-up) with the program that you have now. A newer one can change the folder even when it only makes a backup of it, and the older one then refuses both.
2. Stop the server.
3. Put the new program in place of the old one, in the way you installed it. For a container, build it again and run `docker rm factkeep`.
4. Start the server. For a container, that is the last `docker run`.

If a newer version changes how the folder is kept, the older program refuses it. To use that one again, stop the server, install it, and [go back to your backup](#go-back-to-a-backup). [Save your facts](backup.md) says the same for a store without a server.

The file `keys.db` has format 10 in 0.1. An older build refuses it, and says that it is from a newer Factkeep.

## The log

The server writes one line for each request to standard error: the time, the route, the result, how long it took, and the workspace and name of the key. It never writes a key, a query or content. If the storage is damaged, a line can name the fact.

## The routes

Every path can begin with a space, as in `/s/3fa9c1d27b604e15/v1/me`. With a key this must be the space of the key, else the answer is `no_space`. A browser that is signed in to several spaces must name one, else a route refuses with `which_space`, and a page leads to the space that it signed in to last.

Everything below `/v1` takes and gives JSON, with the header `Authorization: Bearer` and your key:

```sh
FACTKEEP_KEY=$(factkeep server key add --workspace acme --name agents/reader --role read --dir team)
export FACTKEEP_KEY
```

```sh
echo "Authorization: Bearer $FACTKEEP_KEY" | curl -H @- http://127.0.0.1:4600/v1/store/get -d '{"keys": ["team/spend"]}'
```

```json
{"records": [null]}
```

| Route | What it does |
| --- | --- |
| `GET /healthz` | Says that the server runs. It needs no key |
| `GET /v1/openapi.json` | The description of these addresses in OpenAPI 3.1, the same as [openapi.json](openapi.json). It needs no key. The older addresses below `/v1/team` and `/v1/login`, `/v1/members`, `/v1/start` and `POST /v1/spaces` are not in it. A later version can replace them, so do not build on them |
| `POST /v1/join`, `/v1/join/wait` | A computer without a key asks for a code, and then whether a person let it in. They need no key |
| `GET /v1/me` | Your workspace, what people call it (`title`), your name and role, and when your key ends |
| `GET /v1/spaces` | The spaces that this browser or key opens, each with `address`, `name`, `role`, and in `you` your own name there |
| `POST /v1/members` | Everyone with a good key here: `name`, `role`, and for an agent how it `stands` |
| `POST /v1/members/role` | Says what a person may do from now on: `name` and `role`. It needs `manage` and your own key. All their computers and agents follow at once. The place of an agent stands in its handbook instead |
| `POST /v1/start` | The text that a person pastes to start an agent: `agent` gives `agent` and `text`. It holds no key |
| `POST /v1/spaces` | Makes a space from `{"name": "..."}`, for a person with `manage` and their own key. It answers `address`, `name`, `you` and, once, your key as `secret`. A browser is then signed in to it |
| `GET /begin`, `POST /begin` | The page of the link, and its form with `code`, `name` and `space`. The code stands behind `#` in the link, so it is in no log. Once it is used or older than 10 minutes, both answer 410 |
| `GET /sign-in`, `POST /sign-in`, `POST /sign-out` | The page for a key, the form of it with `key` and `to`, and the way out |
| `POST /v1/store/get`, `history`, `scan`, `changed`, `commit` | The calls of a store. The shapes are in `crates/contract/src/wire.rs` |
| `PUT`, `GET`, `HEAD /v1/files/<sha256>` | A file, named by the SHA-256 of its bytes |
| `POST /v1/team/inbox`, `claim`, `renew`, `assign`, `push`, `ask`, `answer`, `give_up`, `review`, `outbox`, `tips`, `playbooks`, `playbook`, `runs`, `run`, `start`, `skip`, `stop`, `task`, `board`, `changed`, `tools`, `query`, `queried`, `trigger` | The tasks, and the questions to tools. The shapes are in `crates/team/src/shapes.rs`. `claim` also gives `you`: the approved version of the agent, the first part of its `AGENTS.md`, and its files with hash and size. `inbox`, `changed` and `queried` take `wait`, up to 60 seconds, and then answer as soon as there is news |
| `POST /v1/team/ask_page`, `under`, `reply`, `keep`, `make_work`, `close` | [Questions under a page](#questions-under-a-page). The shapes are in `crates/team/src/shapes/spaces.rs` |
| `POST /v1/team/agents`, `member` | [The place of an agent](#the-place-of-an-agent). The shapes are in the same file |
| `POST /v1/team/today`, `seen`, `journal`, `beginning` | [Today and the journal](#today-and-the-journal). The shapes are in the same file |
| `GET /v1/mandates`, `mandate`, `accepted`, `left`, `way`, `POST /v1/ask/mandate`, `POST /v1/do/mandate.pause`, `mandate.resume`, `mandate.undo`, `mandate.ask`, `mandate.change` | What was [approved ahead of time](mandates.md): all mandates, one in words, what it accepted and what it left to a person, and how one accepted version came. `mandate.ask` makes a task from `words`. `mandate.undo` takes `saw`, the `upto` of the answer that the person looked at: what was accepted later stays, and if something that would go back changed since, nothing is written. The shapes are in `crates/team/src/shapes/mandates.rs` |
| `POST /mcp` | The tools, over MCP |

**The number of the protocol** is 1. Each answer has it in the header `X-Factkeep-Protocol`, and a program sends the one it was made for. Without the header it is served like the newest. A new field in an answer does not change the number, so pass over fields that you do not know. In a request, an unknown field is refused.

A refusal is `{"code": "...", "message": "..."}`. The codes are those of the [commands](commands.md#errors), and these:

| Status | Code | What to do |
| --- | --- | --- |
| 400 | `invalid` | Read the message. `claim` needs a name for the running copy in the header `X-Factkeep-Instance`. The tools over MCP do not |
| 400 | `old_client`, `old_server` | Your program and the server were not made for the same `X-Factkeep-Protocol`. Nothing was done. The message says which of the two to update, and `protocols` which numbers the server speaks |
| 400, 404 | `unknown_name` | Something that you named is not there. `name` says what, `kind` whether it is an action, a field, a page, a property, a view, a choice or a tool, and `nearest` up to three names that are like it. The status is 400 for a field or a word that a request does not have. For an address that no page can have, such as `reports/café`, the message says that too. The older addresses say `invalid` or `not_found` |
| 400 | `which_space` | Begin the path with `/s/` and the address of a space. `/v1/spaces` lists yours |
| 404 | `no_space` | You have no login for this space, or there is none. The answer does not say which |
| 401 | `no_key` | Ask for a new key. The answer does not say whether yours is wrong or has ended |
| 403 | `forbidden` | Your key may not do this. One with `work` may only write what is `proposed`. Or a task holds the fact that you want to change, and the message names it |
| 403 | `only_sees`, `out` | [The place of an agent](#the-place-of-an-agent) does not allow it, and the message says so. A plain fact gets `forbidden` with the same message |
| 403 | `needs_yes` | In a space, an agent gets a login only after a person approved its handbook. If that changed before the first login, the yes is asked again. The message names the page to read. A workspace from `factkeep server workspace add` does not ask for this |
| 403 | `outside_scope` | You hold a task with a `scope`, and what you push is outside. Leave it out, or ask for a task there, as the message shows. A plain fact gets `forbidden` with the same message |
| 403 | `withdrawn` | A person refused every version of this agent that they had approved. Ask them to approve one |
| 408 | `slow` | Send the request again, over a better line |
| 409 | `lost` | Someone else has your task now. Keep what you made, and claim the task again |
| 409 | `locked` | Another task holds what you push to. Wait until it is done, and push again |
| 409 | `last_one` | Nobody else looks after this space. Give someone else the role `manage` first. The message names one, if there is one |
| 409 | `taken`, `not_ready` | Claim another task |
| 409 | `place_taken` | Something stands where a yes would put a draft. Read it, then name another `place`, or use `leave` |
| 404 | `unknown_commit` | The server went back to a backup. Follow the changes again from 0 |
| 413 | `too_large` | Send less, or ask for less. What you send as JSON can have 8 MB, and an answer with facts 64 MB. The person who runs the server sets the limit for files with `--max-file` |
| 429, 503 | `busy` | Wait as long as `Retry-After` says, then try again |
| 503 | `behind` | The lists of this space are being prepared, for example after an update, or cannot be read now. `upto` and `last` say how far they are. Pages can be opened and saved meanwhile. Wait as long as `Retry-After` says, then try again |

### Questions under a page

A person asks an agent under a page, and only that agent gets the question. The answer is words, and it changes no page. All of these need `work`, and `under` needs `read`.

| Route | Who | Takes | Gives |
| --- | --- | --- | --- |
| `ask_page` | A person | `page` with key and version, `for`, `question` | `question`, the key of its task |
| `under` | Anyone | `page`, its key | `questions`, the newest first and at most 100, `total`, and `newest`, the version that the page has now. Each says in `about` which version it is about |
| `reply` | The agent that claimed it | `held`, `text`, and `rests_on`: the pages that it rests on, at the versions that were read | The task, which is done. A page or a version that is not there is refused by name |
| `keep` | A person | `question`, `saw`, `page` as the version that was read, and `text`, the whole new text of the page | The new version. It names the question and the agent as evidence, and rests on what the answer rested on |
| `make_work` | A person | `question`, `saw`, `for`, `title`, `goal`, `needs_yes` | The task. Its inputs are the page and the answer, and `under` names it in `work` |
| `close` | A person | `question`, `saw` | Nothing. The question no longer stands there, and stays in the history. One without an answer is over |

### Results with a name

A task in `assign` can say what it must give: `"gives": [{"key": "results/east", "form": "one line, only the number"}]`. A `push` with `done` is refused while one of them was not written under this claim, unless its `note` names the missing key and says why. The task then ends, and its line in `outbox` has the key in `missing`, and the `note`.

`claim` with the `task` that the same instance holds and with `minutes` corrects the time: the claim ends that long from now, also earlier than before. It gives a new number for the claim, and counts as no new try.

### A result that needs a yes

A task in `assign` or `make_work` can say `"needs_yes": true`. It then cannot end without a result, and `decide` in its line names what waits for a person. What comes after it begins when a person approved exactly these versions, or later ones. A no with `review` opens the task again in the same commit, with the words of the person as its note.

- `review` then gives `opened_tasks`: the tasks that are open again.
- If a task after it has begun, nothing opens, and `begun_tasks` names that task.
- The rule is the one that a step of a [playbook](commands.md#playbook) has, whose steps stand in `opened` and `begun`.

**A new page of such a task is a draft first.** It is in no list and no search, and only its task shows it. The same holds for each new page of an agent on trial, from its first `push`. A task with an open draft needs a yes, whoever ends it, also when the trial is over. A step of a playbook gives no draft: the playbook that a person approved says where its page stands, so it stands there as a proposal, and the next step waits. The answer of a tool stands where its question says.

- The agent hands it in at the key where it should stand. `push` answers with the key of the draft in `written`, and with both keys in `drafts`. Handed in again, under either key, it is the next version of the same draft. No other write can change it.
- `review` with `approve` writes the page there in the same commit, with the same words, and approves its first version. The page names the agent, the task and the version of the draft as evidence. `stands` in the answer says where it is, and the task names the page from then on.
- `place` in `review` names another key, and `leave: true` lets the draft stay with its task. Both also let the next task begin.
- **A yes replaces nothing.** If something stands at the place, nothing is written: 409 `place_taken`. A draft of a task that is not finished cannot get a yes.
- A page that stood there before the task gets a new version instead, as `proposed`. A yes to that is about this version.

### Small edits

`push` also takes `edits`, to change a page without sending all of it: `{"edits": [{"key": "reports/may", "saw": 3, "edits": [{"old": "440 pots", "new": "443 pots"}]}]}`.

- [The command](commands.md#artifact-edit) uses this, and the same rules hold. An edited page counts as a page that was handed in whole, so all else on this page holds for it too. It can go together with `artifacts`, `facts` and the end of a task, all in one commit.
- `edited` in the answer has the key, the new version, and for each edit the line and both words, cut after 80 letters.
- Words that are not there, or there twice, give 400 `invalid`. A newer version gives 409 `conflict`, with the newest one in `moved`.
- `"dry_run": true` makes every check of a push and gives the same answer, but writes nothing, makes no task and keeps your claim as it is.
- The tool `push` over MCP takes neither.

### Move a page

A page moves with `factkeep mv` on a project that uses this server. It keeps its versions, and its comments, its decision and the views of a collection go along. A write to `/v1/store/commit` that would leave one of them behind is refused.

- **The task goes on.** A task, a run, a question under the page and a tip all name the page where it stands now. Whoever took the task before the move can still push to the old key. If another page stands there by then, the push is refused and says so.
- **A move needs the right at both keys.** While a task holds one of them, only that task moves the page. An agent with a scope moves nothing out of it or into it.
- **Some moves need a person who may approve:** of a page that ever got a yes, and out of or into a place that agents work by, such as `handbook` or `policies`. An agent hears which command a person should run.
- **A yes goes along, but not into such a place.** There the page waits for a new one.
- **A new page at the old key** begins with no yes and no comments, and needs a word for it: `factkeep add KEY --anew`, or `"anew": true` in the write.
- A draft whose place was taken, by a page that has moved away since, waits until a person names a place.

### The place of an agent

The folder of an agent, such as `agents/reader`, can hold a file `agent.toml` beside its `AGENTS.md`. Each line can be left out:

| Line | Says |
| --- | --- |
| `place = "sees"` | It reads and answers questions, and nothing else. `"writes"`, or no such line, means that it also does tasks |
| `window = false` | It is answered beside another agent. Without this line it has a window of its own |
| `tools = { email = "no" }` | What it may do with a tool on its own computer: `"no"`, `"asks"` or `"alone"` |

- **Only the version that a person approved counts.** An agent that changes its own folder goes on as before, until a person approves that.
- **The server holds the place.** An agent that only sees reads everything, and may `claim`, `renew`, `reply` to and `give_up` a question under a page. All else is refused, over HTTP, MCP and the command line, and nothing is stored.
- **Nobody can give it a task.** `assign`, the start of a playbook and a yes to the steps of a page refuse that, and say what to do. If its place is lowered later, its tasks wait for a person, who gives them to another agent or gives it back its place.
- **If a person takes back every approval,** the last place stays, so nobody gains by it.
- **Nobody can enforce the tools from here.** The agent is told them.
- **A file that nobody can read** is refused when it is handed in. If one gets in another way and is approved, that agent writes nothing until a better one is approved.
- **A decision about an agent can be taken back.** The line of an agent names its newest decision in `decided`. Send that as `undo` instead of `stands`, and the agent stands as before it. A trial counts on from where it was. If someone decided meanwhile, nothing changes: 409 `conflict`. A new `stands` with a trial begins at zero. If it was the first decision, the agent is in the team again.

| Route | Needs | Takes | Gives |
| --- | --- | --- | --- |
| `agents` | `read` | Nothing | Each agent with a folder, a login or work: `approved` and `waits`, two versions of its folder, `seat`, `stands`, `decided`, `trial`, `heard_at` and `quiet` |
| `member` | `approve` | `agent`, and `stands`: `"team"`, `{"trial": {"results": 5}}` or `"out"`. Or `undo`, the version in `decided` | The line of that agent |

- **On trial,** each result waits for a yes, as [above](#a-result-that-needs-a-yes). `trial` counts the `good` ones and those that were `sent_back` since the person said so. A result is all that one task gave. When `decide` is true, a person chooses: into the team, as many again, or out. Until then the next results wait too. A new page in a task is a draft until the yes. Pages that it writes outside a task are proposals, and do not wait for a yes.
- **Out** means that it gets no work and writes nothing. From its next question on, the server also tells it nothing: each is refused with `out`, and only `/v1/me` still answers. If it is taken in again, the same login works again.
- **`heard_at`** comes from its requests, to the minute, and stands beside the keys. `quiet` means that this is more than 26 hours ago, or never. A question under a page says both of the agent that shall answer.

### Today and the journal

Both are worked out from versions, tasks and decisions. There are no messages, so nobody can write one, and there is no route that changes the journal.

| Route | Needs | Takes | Gives |
| --- | --- | --- | --- |
| `today` | `read`, and a person | Nothing | `yes`, what needs their approval, and nothing if they may not approve. `own`, approved pages that only this person changed since: they ask for nothing. `questions`, what agents ask. `news`, what others changed since this person looked. Each has a `_total`, because a list ends after 50, or 100 for the news. And `upto` |
| `seen` | `read`, and a person | `upto`, as `today` gave it, and `page` for only one | Nothing. It is kept beside the keys for this person, and is no fact |
| `journal` | `read` | `by`, such as `agents/writer`, `before` and `limit`, 1 to 200 | `entries`, the newest first: who, when, and `did`, `learned` or `not_sure`, with the words and the pages. `next` is the `before` of the next part |
| `beginning` | `read` | Nothing | `is_new`, for 14 days after the space got its admin, and `folders`, empty after that: each with `key`, `approved` and how many `pages` came in |

- **What needs a yes:** results of tasks that ask for one, the folders of agents, the rules of folders outside, playbooks, and pages that changed after a person approved them. **Any other proposal waits for nobody** and stands under `news`.
- **New pages from a folder outside** need no yes. Under `news`, all of one folder are one line. `pages` says how many it brought or changed since this person looked, also those that they opened or approved meanwhile, and `changed` how many of them were here before. In the journal, `folder` names the folder if all pages of an entry came from it. Once a person approved such a page, each change of it waits for a yes, also one that the folder brought.
- **The trash:** what was moved to the trash has `trashed`, in all three lists of `today` and in the journal. For a folder it is their number. If a person approved the page, it waits for a yes. Pages in the trash are in no list and no search, and whoever names one can still read it.
- **An entry of the journal is one act.** The pages of a task stand with its end, and all pages of one commit are one entry. Those that it moved to the trash are another one, also if a task did it. How a collection is shown is an entry without pages, with words such as `changed how teas is shown`, and never stands under `news`. Whoever claims, renews or gives back a task has no entry for that. A long text is cut after 2,000 characters.

### The rule of a folder

It is written with `/v1/store/commit` at `sys/folders/NAME`, as `proposed`, which is the only key below `sys` that this takes, and approved with `/v1/team/review` like anything else. It names in `kept_by` the login that keeps the folder in step, such as `agents/admin`. Only that login may say in `from_file` which file a page is, and only once a person approved the rule. A person who may approve can take `from_file` away.

**Whether a page is the same as its file** only that login knows, so it tells after each round that ended: `/v1/do/folder.round` with `folder`, `rule` (the version that counts), `upto` (the commit that it had read) and `apart`, the addresses of up to 1,000 pages that are not the same. With more it leaves `apart` empty and says `cut`. Everyone else gets the same refusal as for a folder that is not there. What was told is no fact and makes no commit.

The newest version of a page of text then has `round`, with `at`, when that was told, and `is`:

| `is` | Meaning |
| --- | --- |
| `same` | The page and its file were the same when the round ended |
| `apart` | They were not. `factkeep folder status NAME` says why, on the computer of the folder |
| `changed` | The page changed or moved after the round |

`silent` stands there too if that is more than an hour ago. There is no `round` if nobody told of one by the rule that counts now, if it was `cut`, or if the rule does not name this file any more.

## Limits

What the server protects, and what it leaves to you, is in [Security](../SECURITY.md#what-the-server-protects).

- **One computer.** The folder must be on a disk of the server, not on a network drive.
- **Up to 4,096 clients at once,** if the system allows the server about 8,500 open files. It says at the start how many it can take.
- **People do not wait for agents.** In each space 32 requests work at once. 8 of these places are only for people, 8 only for programs, and 16 for whoever comes. A person has 16 places with all agents and computers together, and 4 more alone. A person is whoever comes with their own key or a signed-in browser. A computer that logged in counts as a program.
- **Searches of agents leave room on the processor.** In all spaces together, as many searches and tables of agents and computers work at once as the server has cores, less two, and at least one. The others wait for their turn, each space in a line of its own, so that a busy space does not hold up the others. The tools `find`, `check` and `explain` over MCP count as searches, because each reads the whole space. A person's own searches do not wait for them.
- **When all places are taken,** the server closes the client that has waited longest without a good key, so that a new one gets in.
- **No limit for a workspace.** Each file has a limit, but many files can fill the disk. Watch it.
- **No sign-in through another service.** Programs that need OAuth, such as a connector on claude.ai, cannot use it.
- After a new start of the server, people sign in again. Agents notice nothing.
