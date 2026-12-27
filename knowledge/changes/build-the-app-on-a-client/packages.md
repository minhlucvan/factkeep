# Packages for the trial

Read on 27 December 2026 on the registry's own pages, `https://registry.npmjs.org/<name>`. The owner allowed these 72 on the same day, and they were installed. What the check reads is `web/packages.json`. The rule was: the newest version that is at least seven days old, so nothing from 20 December or later. Sizes are unpacked, as the registry says them. What a browser loads is much less, and only the trial can measure it.

"Signed" means that the registry has a proof of which source and which build made the package. The proof itself was not checked.

## Asked for by name

| Package | Version | Licence | Size | Since | Signed | For |
| --- | --- | --- | --- | --- | --- | --- |
| react | 19.3.1 | MIT | 179 kB | 14 Oct | yes | Browser |
| react-dom | 19.3.1 | MIT | 8,068 kB | 14 Oct | yes | Browser |
| @base-ui/react | 1.10.0 | MIT | 11,113 kB | 18 Dec | yes | Browser: menus, search boxes, dialogs |
| @tiptap/core | 3.35.3 | MIT | 3,320 kB | 18 Dec | yes | Browser: the editor |
| @tiptap/pm | 3.35.3 | MIT | 15 kB | 18 Dec | yes | Browser: names the ProseMirror packages below |
| typescript | 7.1.2 | Apache-2.0 | 4,297 kB | 17 Dec | no | Builders |
| vite | 8.4.4 | MIT | 2,612 kB | 15 Dec | yes | Builders |
| @vitejs/plugin-react | 6.3.1 | MIT | 48 kB | 2 Dec | yes | Builders |
| vitest | 5.1.2 | MIT | 2,903 kB | 25 Nov | yes | Builders: tests of `client` and `views` |
| @types/react | 19.3.4 | MIT | 408 kB | 14 Dec | no | Builders |
| @types/react-dom | 19.3.0 | MIT | 33 kB | 9 Sep | no | Builders |

`@tiptap/react` is left out. We connect the editor to React ourselves, in about 50 lines, because the ready one brings menus that we do not use.

## What they bring into the browser

All are MIT. 30 packages with the five above, 27.5 MB unpacked.

| Brought by | Packages |
| --- | --- |
| react-dom | scheduler 0.28.0 |
| @base-ui/react | @base-ui/utils 0.6.0, @babel/runtime 8.1.8, @floating-ui/react-dom 2.1.10, @floating-ui/dom 1.8.1, @floating-ui/core 1.8.1, @floating-ui/utils 0.2.13, reselect 5.3.0, use-sync-external-store 1.7.0 |
| @tiptap/pm | prosemirror-changeset 2.4.7, -commands 1.7.2, -dropcursor 1.8.4, -gapcursor 1.4.1, -history 1.5.3, -inputrules 1.7.0, -keymap 1.2.3, -model 1.25.13, -schema-list 1.6.1, -state 1.4.4, -tables 1.8.5, -transform 1.13.0, -view 1.44.4, then orderedmap 2.1.1, rope-sequence 1.3.4, w3c-keyname 2.2.8 |

Only `prosemirror-tables` is signed among those of ProseMirror. On 22 December five of them got newer versions, which are too young.

## What the builders' tools bring

42 packages on this Mac, 76 MB unpacked. On Linux and Windows the three marked with * have another file for that system, of 10 to 31 MB each.

| Licence | Packages |
| --- | --- |
| MIT | rolldown 1.5.1, @rolldown/binding-darwin-arm64 1.5.1 * (21.8 MB), @rolldown/pluginutils 1.1.2, @oxc-project/types 0.163.0, postcss 8.5.35, nanoid 3.3.20, tinyglobby 0.2.17, fdir 6.5.0, picomatch 4.0.7, fsevents 2.3.3, @vitest/mocker 5.1.2, @vitest/spy 5.1.2, chai 6.3.0, @types/chai 5.2.3, @types/deep-eql 4.0.2, @types/estree 1.0.11, assertion-error 2.0.1, es-module-lexer 2.3.2, estree-walker 3.0.3, magic-string 1.5.1, @jridgewell/sourcemap-codec 1.6.0, @jridgewell/trace-mapping 0.3.31, @jridgewell/resolve-uri 3.1.3, obug 3.0.0, std-env 4.3.0, tinybench 6.2.5, tinyexec 1.6.0, why-is-node-running 3.2.1, csstype 3.2.4 |
| Apache-2.0 | @typescript/typescript-darwin-arm64 7.1.2 * (30.2 MB), detect-libc 2.1.2, expect-type 1.4.0 |
| ISC | picocolors 1.1.1 |
| BSD-3-Clause | source-map-js 1.3.0 |
| **MPL-2.0** | lightningcss 1.33.0, lightningcss-darwin-arm64 1.33.0 * (8.5 MB). It asks for the source of its own files if someone passes them on. We only run it, and nothing of it is in the app |

- **One package has an install script:** `fsevents` 2.3.3, only on a Mac, brought by Vite. pnpm does not run it, and Vite then watches files in another way.
- **`tinyexec` 1.6.0 is from 19 December,** just inside the rule.

## Later, each with its own yes

| Package | Version | Licence | Brings | For |
| --- | --- | --- | --- | --- |
| @tanstack/react-table | 9.3.1 | MIT | table-core 9.3.1, react-store 0.11.4, store 0.11.3 | Tables |
| @tanstack/react-virtual | 3.15.4 | MIT | virtual-core 3.22.2 | Long lists |
| @atlaskit/pragmatic-drag-and-drop | 4.0.1 | Apache-2.0 | @babel/runtime **7**.29.20, a second one beside 8, bind-event-listener 3.0.0, raf-schd 4.0.3 | Moving with the pointer |

## If the trial fails

| Package | Version | Licence | Size | Brings |
| --- | --- | --- | --- | --- |
| react-aria-components | 1.23.0 | Apache-2.0 | 7,416 kB | react-aria 3.54.0 (15,848 kB), react-stately 3.52.0 (5,926 kB) and at least five small ones |
| preact | 11.3.0 | MIT | 634 kB | nothing |

## Before the install

1. The owner says yes to this list.
2. Look at each version on its page again: is it still there, not withdrawn, and without a warning? Run `pnpm audit` after the lock is made and before the first build.
3. `pnpm-workspace.yaml` gets `minimumReleaseAge: 10080` (minutes, seven days) and an empty list of packages that may run scripts. Then pnpm holds the rule, and not our memory. Whether these two names are right for pnpm 12 is checked first.
4. Every version is written exactly, and CI installs only from the lock.
