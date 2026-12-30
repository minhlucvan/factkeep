# Design

- **The server reads the file, and the browser gets words and cells.** So a harmful Office file never reaches a parser in the browser, search and views use the same text, and the reader's rights are asked once. A PDF is the exception: it goes to PDF.js, in a frame apart from the app and without network.
- **One large file at a time, with a limit.** Above it the app says so and offers the download. The limit is measured in task 1.1 and not guessed.
- **"Simple view" stands above Word and PowerPoint.** Pictures, colours and places are missing. What the reader could not read, such as comments and charts, is named, because a person says yes to it.
- **What is read is kept beside the version and can be thrown away.** It is no fact.
- **One address shows a part of a file:** `GET /v1/page/look`. It asks for the right to read each time, for the version and for the older one. Whoever may not hears the same as if there were no such page. An answer has at most 5,000 cells or paragraphs, and `next` says where the rest begins.
- **What is not shown is a list and no sentence,** so that the app can put it into its own words. A part that nobody knows is named as it stands in the file. So a new kind of thing in Office is told too.
- **What changed without a mark is a second list,** `unseen_changes`, of kinds with a count. The app puts them into words. Empty means that both files were compared and nothing else changed. If nothing was compared, the list is missing. A part that nobody knows, and something that only moved, is `other`.
- **It compares what a part says, not its bytes.** Office gives styles, links and parts new numbers at each save, so equal files would differ. What Office only notes for itself is left out by name, in one place: `is_noise` and `kind_of` in `crates/office/src/unseen.rs`. Everything else counts.
- **Each file is made into sums on its own.** So two files are never in memory together. The key of the sums is new each time the program starts, so nobody can make two parts that look the same to it. If a file is too large for the sums, the list says `other`.
- **A search never waits for a file.** A page is in the index at once. Its files are read later on another thread, one page at a time, and `files_wait` says how many pages are still to come. When a page is saved again, its files are read again, and for this short time their words are not found.
- **A search looks into Office files, Markdown, plain text and CSV.** Not into programs, or a word such as `const` would find every app. It keeps 1 MB of words of each page. Inside a number of a file nobody finds a part, only its beginning.
- **Not in this step:** the files of drafts, which no index has, and `find` over MCP. An agent reads the parts of a document.

**Rejected:** an office suite on the server, such as LibreOffice, to make pictures of pages. It would look right, but is a very large program that opens files of strangers. A service of somebody else would get the files of the company.

**What would reverse it:** in a trial, people download the Word file anyway in more than half of the cases. Then we try docx-preview.
