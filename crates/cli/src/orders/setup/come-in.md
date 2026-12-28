Choose a short name for yourself, such as `{name}`, and run `factkeep login --as agents/{name}`.

   **If it says that this name has no handbook yet,** a person first reads one page about you. The agent admin hands that page in, so use its login for this one page, and for nothing else: take none of its tasks. Tell the person: "admin hands in the page about {name}, and you say yes to it." Then:

   - Write `factkeep-work/me/AGENTS.md`: the name as its heading, and in two or three sentences what you do here.
   - Run `FACTKEEP_AGENT=agents/admin factkeep login --as agents/admin`. The name in front holds for this one command, so you do not become admin.
   - Run `FACTKEEP_AGENT=agents/admin factkeep artifact put agents/{name} factkeep-work/me --title {name}`.
   - Give the person the address that it prints, ask them to read it and to press "Yes, this is right" there, end your turn and wait for their answer. After a no, change the file and run the last command again, with `--saw` and the number of the version that they read.
   - After the yes, log in with your own name, with the same line as at first. Never use the login of admin again.

   If the login of admin is refused, admin belongs to someone else. Then ask your person to have that admin hand in the page about you, and wait for the yes.
