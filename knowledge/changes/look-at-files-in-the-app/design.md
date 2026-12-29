# Design

- **The server reads the file, and the browser gets words and cells.** So a harmful Office file never reaches a parser in the browser, search and views use the same text, and the reader's rights are asked once. A PDF is the exception: it goes to PDF.js, in a frame apart from the app and without network.
- **One large file at a time, with a limit.** Above it the app says so and offers the download. The limit is measured in task 1.1 and not guessed.
- **"Simple view" stands above Word and PowerPoint.** Pictures, colours and places are missing. What the reader could not read, such as comments and charts, is named, because a person says yes to it.
- **What is read is kept beside the version and can be thrown away.** It is no fact.

**Rejected:** an office suite on the server, such as LibreOffice, to make pictures of pages. It would look right, but is a very large program that opens files of strangers. A service of somebody else would get the files of the company.

**What would reverse it:** in a trial, people download the Word file anyway in more than half of the cases. Then we try docx-preview.
