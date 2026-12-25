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
| Past view | What was known at an earlier point, read-only | snapshot, backup |
| Resolver | Host code that recomputes a derived fact | hook |
