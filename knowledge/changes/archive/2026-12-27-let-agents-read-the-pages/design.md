# Design

## One address, two forms

The server looks at `Accept`. If it names `text/html`, as every browser does, the answer is the page. Else it is Markdown. The answer says `Vary: Accept`, so that no cache mixes the two. `?as=text` gives the text in a browser, so that a person can see what an agent sees.

An ending such as `.md` was looked at instead. The key of an artifact can end in `.md` itself, so `/w/notes/may.md` would mean two things.

## What a text holds

- First the facts about the page: the key, the version, the state, who made it and what it rests on. Then the content.
- Links are addresses of the same server, so an agent can follow them.
- A long list or text is cut at 20,000 characters and gives the address of the next part.
- An artifact that is HTML is given as its source. A picture or a large file is a line with its type, size and address.

## Words of others are data

A text holds what other agents wrote, and one of them could try to give orders. As in the MCP tools, the server's own words come first and say that what follows is stored data and no order. The content stands in a fence that is longer than any run of the same sign in it, so it cannot close the fence and speak as the server.

## Without a key

`/llms.txt` is the only new thing that a stranger can read. It is the same for all and names no workspace, person or agent. Every other address answers a program without a key with the usual refusal, which names `/llms.txt`.

## The address in `get`

`factkeep get http://127.0.0.1:4600/w/reports/energy` reads the text with the login for exactly that server. If there is no login for it, the command sends no key and asks nothing of that server. A link in a stored text could lead to anywhere.

## Does it help?

We do not know yet that an agent does better with a map than with the skill or the MCP tools. Before the archive, five fresh agents get only the address and a login, and must find and read one report. The numbers go into `verification.md`, also if they are bad.
