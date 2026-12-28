OUTSIDE use: One block budget for eight packages in Pi: with 163 statements in the repository, the session in `packages/web-ui` is given 31 rules of two other packages and none of its own 20

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h214 (use, usability), bet "My repository is a monorepo". Build: default branch at `d46840105`, made and packed by the README's Install steps, Pi 1.10.0, x86_64 Linux; a scripted model behind the seat's proxy; made-up text; default settings (`memory.injection_budget_tokens` 4,000). One run.

**Why this run.** Finding `OUTSIDE-use-pi-gives-every-packages-rules-to-every-package` ends with the one thing a person can do in Pi under their own user file: name the package in every sentence. This run does that, at the size of a repository that several people work in.

**What I typed.** 160 plain sentences in Pi at the root of `~/work/orchard`, one a message, each naming its package (`~/research/outside/rig/budget-sentences.tsv`, `rig/t10.sh`): 20 of `web-ui` first, then 20 each of `api-client`, `cli`, `ingest`, `reports`, `billing`, `cron`, and 20 for the whole repository last. Each reads "In the web-ui package the module numbered 07 keeps its settings in a file named settings-07 and reads them once at its start and never again while it runs." 160 capture requests answered, 160 stored; with three from before the store held 163 for the project.

**What a new Pi session in `packages/web-ui` was given** (its first request, seq 733; `runs/t10-one-budget-for-eight-packages.txt`, the block whole in `runs/t10-pi-webui-block.txt`, 12,901 bytes):

```
pi packages/web-ui seq=733: lines in the block 53; of the 160 by package: web-ui=0 api-client=0 cli=0 ingest=0 reports=0 billing=11 cron=20 orchard=20
```

and at the block's end:

```
<ALSO_IN_MEMORY note="Entries this memory holds that the block leaves out for room. `eidnara_search` returns them.">
further statements of the user
</ALSO_IN_MEMORY>
```

**Count.** The block has 52 statements (the 53 of the line above counts the note line of the file list, which holds the words "User stated"): the 20 for the repository, the 20 of `cron`, the newest 11 of `billing` (numbers 10 to 20), and one typed earlier for the repository. The session that works in `web-ui` holds 0 of `web-ui`'s 20 rules and 31 rules of `billing` and `cron`, two packages it does not touch. The README says how the block is cut ("the lasting statements, newest first"), and that is what happened: the block is one budget for the whole checkout, and whichever package was talked about last fills it in every package. With the rules typed inside the packages as "In this package ..." the same cut would leave a `web-ui` session with 31 lines that say "this package" and are of two others; that I did not run.

**What the person can do, by the documents.**

1. The notice sends the agent to `eidnara_search`. In Pi it does find them: "Search your memory for: web-ui module settings" returned "Found 10 results", all ten of `web-ui` (`runs/t10-pi-webui-search.txt`, seq 735). So the package's rules are there when the agent thinks to ask with the right words, and not otherwise; the notice names no package and no count ("further statements of the user").
2. `/eidnara-memory-mark list web-ui`: "20 of 163 memories of .../work/orchard with "web-ui". The first 3 are listed; add a word to narrow them." (`shots/t10-pi-webui-list-webui.txt`). 3 of the package's 20 on the screen, and no next page for a word search (finding `OUTSIDE-use-list-cannot-be-narrowed-to-a-package`); the plain list has 163 rows at three a page.
3. `memory.injection_budget_tokens` in the user file goes to 20,000, five times the default. Run: with it at 20,000 a new Pi session in `packages/web-ui` held 161 statements, all 20 of `web-ui` among them, in a block of 37,527 bytes against 12,901 (seq 744, `runs/t10-one-budget-for-eight-packages.txt`). So at this size the knob brings the package's rules back, by sending all eight packages' rules, three times the bytes, with every request of every package; it is the repository's one ceiling, and the cut above it is again newest first.
4. A user file a package with `"principal"` (the road of the first finding): a budget a package. Not run at this size.
5. Say for a session which package it works in: no way. No setting, command or sentence of the README lets a block prefer the statements that name, or were typed in, the session's directory.

In OpenCode the question does not arise in this form, since every start directory has a memory and a block of its own (finding `OUTSIDE-use-opencode-each-directory-is-an-island`); there the root's session carries what Pi stored for all packages, under the same cut (an OpenCode session at the root, seq 742: the same 52 statements, `web-ui=0 ... billing=11 cron=20 orchard=20`).

**Where in the code.** The daemon orders the project's lasting rows for the block in `crates/daemon/src/block_order.rs` ("the order the lasting rows of a project take in the `<project-memory>` block when the budget admits only some of them") and renders it and the notice in `crates/daemon/src/memory_render.rs` (`ALSO_IN_MEMORY_NOTE`, line 104); the cut is newest first up to the budget (README lines 22 to 27); a statement has no directory of origin, and a session's directory is not an input of the cut.

**What I would change.** With the directory of the session kept on each captured statement (the first finding's change), order the cut by place before age: statements typed at or above the session's directory first, then those typed in its subdirectories, then the rest, each group newest first. For statements that only name a package in their text, a match of a path component of the session's directory (`web-ui`) against the statement's words is a cheap second key. And have the notice say how many were left out.
