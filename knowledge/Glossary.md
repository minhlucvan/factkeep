# Glossary

One word for each thing, in code, specs and talk.

| Word | Meaning | Not |
| --- | --- | --- |
| Fact | A value with its kind, status and what it rests on | memory, entry |
| Record | One stored version of a fact | row |
| Key | The name of a fact | id, path |
| Scope | A key and everything below it | namespace, folder |
| Version | The count of a key's records, from 1 | revision |
| Commit | One all-or-nothing write to a store | transaction, save |
| Rests on | The exact versions a fact was built from | depends, cites |
| Stale | Something it rests on has moved | expired, dirty |
| Store | A place that keeps records | backend, database |
| Account | A customer or tenant. Nothing crosses it | workspace |
| Space | The part of an account one agent, team or project writes to | bucket |
| Share | A read-only pointer from one space to another | copy, export |
| Valid date | When a fact was true | effective date |
| Public date | When anyone could have known it | published, released |
| Recorded date | When the store wrote it down. Only the store sets it | created, timestamp |
| Past view | The facts of an earlier point, read-only | snapshot, backup |
| As of | A past view by recorded date: what we knew | |
| Public by | A past view by public date: what anyone could know | |
| Evidence | A source, and its exact words if it has words | citation |
| Due | When someone must look again | expiry |
| Review | The list of facts that need attention, with reasons | audit |
| Work | A document, page, table, data or file that rests on facts. It is a fact itself | artifact, asset |
| Place | A passage, a cell or an element of a work | anchor, position |
| Cite | To say which fact a place comes from | link, reference |
| Lost | A place that is not in this version, or could be more than one | orphaned |
| Decision | An approval or a refusal of one version | sign-off |
| Seal | The mark on a decision that only the holder of the key can make | signature |
| Plugin | A separate program that advises Factkeep: a selector, a processor or a resolver | extension, add-on |
| Selector | A plugin that orders search results and leaves out what does not help | reranker, gate |
| Processor | A plugin that turns a document into proposed facts with quotes | parser, extractor |
| Resolver | A plugin that proposes a new value for a derived fact | hook |
