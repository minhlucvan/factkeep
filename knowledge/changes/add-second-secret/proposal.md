# Proposal

Not started. The lead asked on 26 December 2026 to write this down and not to build it before the first release.

## Why

A browser sends the cookie of `127.0.0.1:4600` to every other port of that computer. A test of the web app showed it in a real browser: a program on another port got the cookie and read the workspace with it. `HttpOnly` and `SameSite` do not help, because for a browser all ports of one computer are one site. People who run agents on their own computer run programs there that they did not write.

Until then a session without TLS ends after 8 hours without use, and `SECURITY.md` says to use the proxy with TLS where programs run that one does not trust. This limits the harm and does not prevent it.

## What Changes

- **Each request with a cookie needs a second secret, in a header.** The page's own script holds it in the storage of the browser. That storage belongs to one port, so a program on another port gets the cookie and never the secret.
- **The server gives the secret once,** in the answer to the sign-in with the key, and never again. **This is the trap:** if it stood in the page at `/`, or came from any address that the cookie alone opens, a program with the stolen cookie would fetch it there.
- **The sign-in page gets a short script** that stores the secret. Today its policy allows none.
- **What the browser loads by itself gets a ticket.** Frames with documents, images and links to files cannot send a header. The page asks for a ticket with both secrets, and puts it in the address. A ticket opens one file or document, once, and for a few seconds. It must not stand in the log, which leaves out the query already.
- **Keys and TLS stay as they are.** A request with a key in `Authorization` needs no second secret.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `server`: how people sign in with their key

## Impact

`crates/server` owns the change: the session, one check where the cookie is read, and the tickets. No new import rule and no new dependency. Most of the work is in the web app, which must send the header with each request and use tickets for what it shows in frames.

To decide first:

- **One tab or all.** A secret kept for one tab means a sign-in for each new tab. Kept for all tabs, a fault in the page's own script could read it for longer. It is of no use without the cookie, which scripts cannot read.
- **With TLS too, or only without.** Behind TLS the cookie has a name that other hosts and plain HTTP cannot get. One way for both is less code.

Out of scope: a program that runs under the person's own account and reads the files of the browser or of Factkeep. No page can prevent that.
