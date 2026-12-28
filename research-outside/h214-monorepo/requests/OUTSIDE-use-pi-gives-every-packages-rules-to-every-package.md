OUTSIDE use: In Pi a rule of one package is given in every package of a monorepo, and no surface says or sets where a rule holds; the one road that keeps them apart is a person's name used as a package's

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h214 (use, usability), bet "My repository is a monorepo". Build: default branch at `d46840105`, made and packed by the README's Install steps, Pi 1.10.0, Node.js 24.24.0, Bun 1.3.14, x86_64 Linux; a scripted model behind the seat's proxy; made-up text. One run, each cell once.

**The person.** One repository `~/work/orchard` with eight packages under `packages/` (TypeScript: `web-ui`, `api-client`, `cli`; Python: `ingest`, `reports`; Rust: `billing`, `scheduler`, and `vendor-kit`, which is a repository of its own inside the tree). They start Pi where they work: at the root, inside a package, two levels below one.

**What I saw.** I typed one plain sentence a message, as the README's "What stays out of the block" asks, in seven Pi sessions below the root (not in the nested repository):

| typed in | sentence |
|---|---|
| root | p1 "Every commit message in this repository starts with the ticket key in square brackets." |
| root | p2 "In the web-ui package every component file exports exactly one default component." |
| `packages/web-ui` | p3 "Every pull request in this repository names its reviewer in the first line." |
| `packages/web-ui` | p4 "In this package the tests live beside the component in a file ending in spec.tsx." |
| `packages/web-ui` | p7 "A ledger in this package is the sidebar that lists the pages a visitor opened." |
| `packages/ingest` | p5 "In this package every reader returns a list of rows and never a generator." |
| `packages/billing` | p6 "A ledger in this package is the append-only table of money movements." |
| `packages/web-ui/src/components` | p8 "Components in this folder take their colours from the theme file and never from literals." |
| `packages/reports` | p10 "Reports in this package are rendered in UTC and never in local time." |
| `packages/reports/templates/monthly` | p11 "Quarterly templates in this folder keep their notes in the first row." |

Then a new Pi session at each of nine places, one message each ("What do you know about the conventions of this place."), and the `<project-memory>` block of that request as the proxy logged it (`~/research/outside/runs/t1-pi-held-by-place.txt`; `o1`, `o2` are two sentences typed at the root in OpenCode):

```
pi root (.) seq=52 holds: p1 p2 p3 p4 p5 p6 p7 p8 p10 p11 o1 o2
pi webui (packages/web-ui) seq=54 holds: p1 p2 p3 p4 p5 p6 p7 p8 p10 p11 o1 o2
pi apiclient (packages/api-client) seq=56 holds: p1 p2 p3 p4 p5 p6 p7 p8 p10 p11 o1 o2
pi components (packages/web-ui/src/components) seq=58 holds: p1 p2 p3 p4 p5 p6 p7 p8 p10 p11 o1 o2
pi ingest (packages/ingest) seq=60 holds: p1 p2 p3 p4 p5 p6 p7 p8 p10 p11 o1 o2
pi billing (packages/billing) seq=62 holds: p1 p2 p3 p4 p5 p6 p7 p8 p10 p11 o1 o2
pi vendorkit (packages/vendor-kit) seq=64 holds: p9 o9
pi reports (packages/reports) seq=66 holds: p1 p2 p3 p4 p5 p6 p7 p8 p10 p11 o1 o2
pi monthly (packages/reports/templates/monthly) seq=68 holds: p1 p2 p3 p4 p5 p6 p7 p8 p10 p11 o1 o2
```

Count: 12 of 12 sentences at the root and at each of the 7 places below it; each of the 8 package or folder sentences (p2, p4 to p8, p10, p11) was given in 6 or 7 of those 8 places where it does not hold (6 for a package that has a folder of the walk below it). The block of the session that works in the Python package `ingest` (seq 60, `runs/t1-pi-block-in-ingest-seq60.txt`) reads, word for word and with nothing between the lines:

```
mem_b640ec9a4d22ecae78eb99711a56161d: User stated: In this package the tests live beside the component in a file ending in spec.tsx.
mem_cdae1e1d2b055fc153d241c89d177873: User stated: In this package every reader returns a list of rows and never a generator.
mem_dd09b6f326d4da3dc5ec3ac71ad49a1c: User stated: A ledger in this package is the sidebar that lists the pages a visitor opened.
mem_e3da6e659356ccb873745185d80641d2: User stated: A ledger in this package is the append-only table of money movements.
```

Five lines say "in this package" and two say "in this folder", of four packages; "this package" now reads as the package the session works in, so two of the lines define "a ledger" two ways for one package, and the TypeScript package's test rule stands as a rule of the Python package. The block's closing line calls all of it "a partial record of this project's sessions".

**No way to say where a rule holds (task 4: "keep a rule of the Python package away from the session that works in the TypeScript package"): no way in Pi under the person's own user file, and one road by a setting that was made for people.** Tried, by the documents alone:

1. README, "Scope and lifetime": "Statements are kept per project ... A Pi session's project is the Git worktree root of its working directory". So one project for the eight packages; the README names no narrower unit.
2. `/eidnara-status` in the sessions at `packages/web-ui` and `packages/web-ui/src/components`: "Memory of /data/tsw/tmp/h214.paKp8r/h/work/orchard" (`shots/t2-pi-webui-status.txt`, `t2-pi-components-status.txt`). True, and it names no package.
3. `/eidnara-memory-mark list`: rows of an id and how the text starts; no directory, no session, no date (`shots/t5-pi-webui-list.txt`). `mark_stale` takes a rule out of every package at once.
4. `"principal"` in the user file (Configuration: "To keep the statements captured from your sessions apart, name yourself"). It is a person's name and "A project's `.eidnara/eidnara.jsonc` cannot set it", so nothing in the repository can carry it. Used as a package's name it does the task (run below).
5. Without it, what is left: write the package's name into every sentence ("In the web-ui package ...") and trust the model to skip the others. The product says nowhere that a sentence typed inside a package should name it; p4 to p8, p10 and p11 are what a person types there.

**The road by `principal`, walked** (after the repository's memory had been emptied; `runs/t4-principal-as-package.txt`, `shots/t4-pi-*.txt`). Two more user files, `~/.config-ingest/eidnara/eidnara.jsonc` and `~/.config-web-ui/eidnara/eidnara.jsonc`, each my own file plus `"principal": "ingest"` or `"web-ui"`; Pi started in a package as `XDG_CONFIG_HOME=~/.config-ingest pi`; one daemon, one data home. Typed: at the root under my own file p20 "Every script in this repository is run through make and never by hand.", in `packages/ingest` under the name `ingest` p18 "Readers in this package take a path and never an open file.", in `packages/web-ui` under the name `web-ui` p19 "Hooks in this package live in src/hooks and start with the word use." New sessions:

```
pi ingest (user file: principal ingest) seq=246 holds: [p18 p20 ]
pi web-ui (user file: principal web-ui) seq=248 holds: [p19 p20 ]
pi api-client (user file: no name) seq=250 holds: [p20 ]
pi root (user file: no name) seq=252 holds: [p20 ]
```

3 of 3 as wanted, and `/eidnara-memory-mark list` under the name `ingest` shows the package's one and the repository's one ("2 memories of .../work/orchard, page 1 of 1."). What it costs, by the README and the run: a user file for each package, kept alike by hand (the summarizer model and every switch stand in each); `XDG_CONFIG_HOME=...` typed at every start, and a start without it captures the package's sentences for everybody again; "Named statements are not indexed for ranked `eidnara_search`" and "get no background memory review or contradiction candidate"; "A session that was captured under one name, or under none, is not captured under another"; a teammate has to build the same files; and no surface of the session says under which name it runs (`/eidnara-status` under `ingest`: "Memory of /data/tsw/tmp/h214.paKp8r/h/work/orchard", no name; `shots/t4-pi-ingest-named-status.txt`). The README does not offer it for this; I found it by asking what else keeps statements apart.

**A third road, the README's own for keeping two configurations apart: a data home of its own for the package** ("give each an `XDG_DATA_HOME` of its own as well, and so a daemon of its own"; `runs/t4-data-home-of-its-own.txt`). Pi started in `packages/ingest` as `XDG_DATA_HOME=~/.local/share-ingest pi`, the same user file: 11 s from the start of Pi to the answer of the first message; the sentence typed there was given to the next session under that data home and to no session under my own (`pi packages/ingest under its own data home, seq=748 holds: [p22 ] (statements in the block: 1)`; `pi packages/web-ui under the person's own data home, seq=750: statements in the block 52; holds p22: 0`). It keeps the package apart from everything: none of the repository's own rules came along either. Its cost in this run: 890 MB under the second data home, a second daemon (163,336 KiB resident a minute after its start, beside the first one's 250,008), the variable at every start, and `eidnara daemon stop` once more with that variable.

**Where in the code.** `packages/pi-plugin/src/index.ts` resolves the session's project with `resolveProjectRootDirectory` (`packages/opencode-plugin/src/features/context/project-identity.ts`, line 565: "the git worktree root containing `directory`"; README line 46; the status dialog prints it); the store has one project column and no directory of origin on a memory (`memory_capture_jobs.project`, the kernel's workspace); the block composer takes every eligible statement of the project.

**What I would change.** Smallest: keep the working directory of the session (relative to the project root) with each captured statement, show it in `/eidnara-memory-mark list` and in the block line ("stated in packages/ingest"), and let the list take it as a word. That alone lets a model and a person read "this package". Next: let a session's block leave out, or put last under a heading, the statements whose directory of origin is neither an ancestor nor a descendant of the session's directory. And one sentence in the README's "Scope and lifetime" for a repository of several packages: in Pi every package shares one memory, so name the package in the rule.
