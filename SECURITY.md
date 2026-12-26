# Security

## Report a problem

Please report privately. Open this repository's **Security** tab on GitHub and choose **Report a vulnerability**. Do not open a public issue.

Say which version you use, what an attacker can do, and the smallest steps that show it. Please use invented facts, not real ones.

## Supported versions

Only the newest release gets security fixes. Before 1.0 there are no fixes for older versions.

## What Factkeep trusts

- **Stored text is not trusted.** A fact, a note or a quote may hold anything, including text written to steer an AI agent. Factkeep returns it as data and never runs it. An agent that reads it should treat it the same way.
- **Whoever may give tasks can steer your agents.** An agent program follows the goal of a task with the rights that you gave it, and Factkeep does not limit those. Every key with `work` can give tasks to every agent of its workspace. If you do not trust all who write tasks, give the agent program a computer or a container of its own.
- **The folder of a vault is trusted.** For a store in Markdown notes, Factkeep runs the `git` on your `PATH`, and Git runs the hooks and settings of that repository. Do not use it on a repository you would not run `git commit` in.
- **No network access that you did not ask for.** Factkeep sends no usage data. It connects only to a [server](docs/server.md) that you named, or that the project or the task folder you are in names. Your key goes only to a server that you named yourself. `factkeep server run` and `factkeep review` wait for connections, and the second only on your own computer. A Git hook of yours can still do more.
- **Without a server, your file rights are the only wall.** Anyone who can read the store can read every fact in it, and nothing is encrypted. Whoever can write to it can write any name, status or approval. Keep each customer in a store of its own.
- **Your own settings folder holds secrets.** That is `~/.config/factkeep`, or `%APPDATA%\factkeep` on Windows. It has the logins of this computer and its agents as plain text, and the key that seals what you decide in `factkeep review`. Every program that runs as you can read both. With a login, an agent can propose and ask for tasks as you, or as another agent there. It cannot approve, answer or manage. With the seal it can decide in your name in a store without a server, so keep that folder out of its reach. A folder from before this version can still hold your own key: log in again, and it is replaced.

- **A copy of a server has no keys and no roles.** [`factkeep edge`](docs/edges.md) writes facts with every old version, the writers and the decisions into a Git folder or a SQLite file. Whoever can open that place, or the repository it is pushed to, reads all of it, and the server cannot take it back. The command asks before the first copy. It needs a key that may only read, never writes that key into the copy, and pushes without force, with the login that Git already has.

## What the server protects

- **A key opens one workspace, under one name, with one role.** The server takes all three from the key and never from a request. A key with `work` can only propose, and only `approve` and `manage` accept. A key for an agent never gets more than `work`. The server keeps a hash of each key, not the key.
- **Whoever has a key can do all that it allows.** Give each agent and person their own, and end one as soon as it is lost: `factkeep server key end`. It then stops within two seconds, also for a request that is still coming or waits.
- **An agent can use more than one name.** Whoever is logged in on a computer can give agents names there, so an agent can also log in under a second name and confirm its own work. Both show the same owner, and only a person approves.
- **An agent that finds your own key, or uses your open browser, can decide as you.** Keep the key in a password manager, and do not let an agent use the browser where you are signed in.
- **A name that is taken keeps its earlier keys.** They stay good until someone ends them.
- **All instances with one key are one name.** They can read each other's work, and history shows that name for all of them.
- **The server speaks plain HTTP, so other computers may reach it only through a proxy with TLS.** Without the proxy, keys and facts cross the network in the open. So the server refuses an address that others can reach, unless you say `--behind-tls-proxy`. It believes you and cannot check that the proxy is there. The proxy must pass on the `Host` header and take no cookie or `Authorization` header into its own log.
- **Without TLS, the page is for a computer where you trust every program.** A browser sends the cookie of `127.0.0.1` to every port of that computer, so another program there that your browser opens can get it and use it. Such a session ends after 8 hours without use, which limits the harm and does not prevent it. Where programs run that you do not trust, open the page only through the proxy with TLS.
- **Clients without a key cannot take every place.** If all are taken, the server closes the one that has waited longest without a good key. It cannot see addresses behind a proxy, so a limit for each address belongs in the proxy.
- **Whoever can read the folder of the server can read all of it:** every workspace, fact and file. Nothing there is encrypted, and a backup is the same. Whoever can write to the folder can change it. On macOS and Linux, the server opens the folder to its owner only. On Windows it does not change the rights, so check them yourself.

A way around any of these is a security problem. So is showing a fact in a view of the past before it was recorded or public.

## Check a download

Each release has a `SHA256SUMS` file and a signed record of the build. With the GitHub command line, `gh attestation verify <file> --repo <owner>/<name>` shows that the file was built from this repository. Use the owner and name in this page's address.
