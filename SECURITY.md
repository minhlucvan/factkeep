# Security

## Report a problem

Please report privately. Open this repository's **Security** tab on GitHub and choose **Report a vulnerability**. Do not open a public issue.

Say which version you use, what an attacker can do, and the smallest steps that show it. Please use invented facts, not real ones.

## Supported versions

Only the newest release gets security fixes. Before 1.0 there are no fixes for older versions.

## What Factkeep trusts

TODO(lead): confirm each line against the merged stores and commands, then remove this line.

- **Stored text is not trusted.** A fact, a note or a quote may hold anything, including text written to steer an AI agent. Factkeep returns it as data and never runs it. An agent that reads it should treat it the same way.
- **The folder you point it at is trusted.** The Markdown store runs the `git` on your `PATH`, and Git runs the hooks and settings of that repository. Do not use it on a repository you would not run `git commit` in.
- **No network access that you did not ask for.** Factkeep sends no usage data. It connects only to a [server](docs/server.md) that you named, and `factkeep server run` and `factkeep review` wait for connections. A Git hook of yours can still do more.
- **Your file rights are the only wall.** Anyone who can read the store can read every fact in it, and nothing is encrypted. Keep each account in its own store.

## What the server protects

- **A key opens one workspace, under one name, with one role.** The server takes all three from the key and never from a request. A key with `work` can only propose, and only `approve` and `manage` accept. The server keeps a hash of each key, not the key.
- **Whoever has a key can do all that it allows.** Give each agent and person their own, and end one as soon as it is lost: `factkeep server key end`. It then stops at once, also for a request that is under way.
- **All instances with one key are one name.** They can read each other's work, and history shows that name for all of them.
- **The server speaks plain HTTP, so other computers may reach it only through a proxy with TLS.** Without the proxy, keys and facts cross the network in the open. The proxy must pass on the `Host` header and take no cookie or `Authorization` header into its own log.
- **Without TLS, the page is for a computer where you trust every program.** A browser sends the cookie of `127.0.0.1` to every port of that computer, so another program there that your browser opens can get it and use it. Such a session ends after 8 hours without use, which limits the harm and does not prevent it. Where programs run that you do not trust, open the page only through the proxy with TLS.
- **Clients without a key cannot take every place.** If all are taken, the server closes the one that has waited longest without a good key. It cannot see addresses behind a proxy, so a limit for each address belongs in the proxy.
- **Whoever can read the folder of the server can read all of it:** every workspace, fact and file. Nothing there is encrypted, and a backup is the same. Whoever can write to the folder can change it. The folder is for its owner only.

A way around any of these is a security problem. So is showing a fact in a view of the past before it was recorded or public.

## Check a download

Each release has a `SHA256SUMS` file and a signed record of the build. With the GitHub command line, `gh attestation verify <file> --repo <owner>/<name>` shows that the file was built from this repository. Use the owner and name in this page's address.
