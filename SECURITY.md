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
- **No network access.** Factkeep opens no connection and sends no usage data. A Git hook of yours still can.
- **Your file rights are the only wall.** Anyone who can read the store can read every fact in it, and nothing is encrypted. Keep each account in its own store.

A way around any of these is a security problem. So is showing a fact in a view of the past before it was recorded or public.

## Check a download

Each release has a `SHA256SUMS` file and a signed record of the build. With the GitHub command line, `gh attestation verify <file> --repo <owner>/<name>` shows that the file was built from this repository. Use the owner and name in this page's address.
