# Design

The page of the board already asks `/api/home` for the artifacts that wait. The same answer now names the facts that wait. Both use `standing` from the core, as the inbox does, and a test compares the page with the inbox.

A pulse that finds a change while the person's own act runs, or while a page is drawn, waits for that to end and then asks. A change by someone else is still found, because it asks afterwards.
