# Design

```text
read  reports/may                         version 3, Excel, sheets May and June, one chart
read  reports/may  part May!A1:C20        the cells
edit  reports/may  saw 3  May!B7 = 443    version 4: B7 was 440 and is 443. Waits for a yes
edit  shop/map     saw 2  file app.js  "zoom = 2" -> "zoom = 3"
put   shop/terms   terms.docx  rests on policies/shipping@4
```

- **`saw` is always there for a change.** If somebody was faster, nothing is written, and the answer says what changed since, so that the agent can go on in one more call.
- **An edit that does not fit says why and shows the nearest place,** as `artifact edit` does today.
- **The address for bytes** holds for one key, one document, one size and ten minutes. It gives no right to read, and stands in no log.
- **The same checks as for every other way in:** keys and passwords, kinds, rights, scopes, locks and mandates. In an Office file also the words in comments and charts are looked at for keys. A part that cannot be read is named.

**Rejected:** a tool for each kind of file. An agent would pay for ten descriptions in each conversation, and choose the wrong one.

**What would reverse it:** in the trial of task 3.1 our way needs more than a quarter more calls or tokens than Claude artifacts for the same work. Then we look at the answers and the guide before the release.
