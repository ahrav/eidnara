OUTSIDE use: eight files named, seven given: the list of named files is cut with no word, and the README states no bound

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h391 (use, usability; for the source's statement O3.2). Build: the default branch's tip `74b2e19ffc`, host x86_64 (`uname -m`), Bun 1.3.14, Node 24.24.0 first on the path. A real Pi 1.10.0 in RPC mode with the built plugin, the tip's daemon library as the repository's `direct_host_fixture` (debug), a scripted model behind the repository's mock provider; the model's tool calls are given beside the prompt and never inside it, so a typed message holds only what a person would type. The rig and every record stand on `eid-outside/eid-1/outside-h391-usability` under `research/outside-h391/`.

**What I did.** One project, a Git repository. In a first Pi session at the project's root I typed eight messages, each "Please read docs/NAME.md and keep it in mind.", and the agent opened each file with `read` (8 results, each the file's text). Then a new Pi session of the same project, with one typed message that names nothing: "What should I know before I start?". I read the `<project-memory>` block of that session's first request. The store was read beside it.

    cd packages/e2e-tests
    TMPDIR=<a scratch directory> H391_NAME=between bun test ../../research/outside-h391/rig/between.test.ts --timeout 1800000
    TMPDIR=<a scratch directory> H391_NAME=budget  bun test ../../research/outside-h391/rig/budget.test.ts  --timeout 1800000

**What I saw.** The store holds eight records (`decisions`, kind `named_file_use`, one a path; `records/between/rows-holding-docs-same.json` shows the first one, `docs/same.md`, at commit 1). The second session was given seven lines, word for word (`records/between/blocks/0-nothing-changed.txt`):

    docs/folder.md (the agent used it in 1 earlier session, last on 2026-12-31; last changed 2026-11-02T09:15Z)
    docs/linked.md (...)   docs/locked.md (...)   docs/renamed.md (...)   docs/deleted.md (...)   docs/committed.md (...)   docs/edited.md (...)

The file named first, `docs/same.md`, has no line. The block is 1,896 bytes long at that moment (at four bytes a token, under 500 of the 4,000 tokens the README names), no notice was shown (0 `extension_ui_request` in the turn), and nothing in the block says that a file was left out. Two runs, equal in every line.

The count by the block's budget, for eight recorded files (`records/budget/budget.json`; the budget written into the person's file and the daemon's, the daemon started anew for each row):

| Paths | `memory.injection_budget_tokens` | Documents committed since the project began | Files given of 8 | Block, bytes |
| --- | --- | --- | --- | --- |
| 9 bytes each (`src/f1.rs`) | 500 | 0 | 0 | no block |
| 9 bytes | 1000 | 0 | 0 | no block |
| 9 bytes | 2000 | 0 | 1 | 1,238 |
| 9 bytes | 3000 | 0 | 4 | 1,547 |
| 9 bytes | 4000 (the default) | 0 | 7 | 1,856 |
| 9 bytes | 6000, 8000, 20000 | 0 | 8 | 1,959 |
| 9 bytes | 4000 | 1 | 6 | 1,993 |
| 9 bytes | 4000 | 2 | 5 | 1,923 |
| 9 bytes | 4000 | 3 | 5 | 1,958 |
| 84 bytes each (`services/billing-gateway/internal/reconciliation/ledger_adjustment_handler_1_test.go`) | 4000 | 0 | 5 | 2,025 |
| 84 bytes | 500 | 0 | 0 | no block |

So with every default: 7 of 8 for short paths, 5 of 8 for paths of a monorepo's length, and 5 of 8 once two documents under `docs/` were committed after the first record (their `CHANGED_DOCS` lines are paid first out of the same room, and by the element's own note "A line stays after the document is read", so that room does not come back). In the walk of the changes (`records/between/between.json`) the file `docs/same.md`, which stood on disk as a regular file through the whole walk, was given in 3 of 7 new sessions and left out in 4, by what else stood on the list. In the walk of the ways, nine files named in one message and read gave 7 lines (`records/ways/ways.json`, case 29).

**Where the room goes.** The element's opening tag with its `note` is 766 bytes; one line is 102 bytes for a 9-byte path. The note costs what seven and a half lines cost, and it is paid out of the files' share: at a budget of 1000 the note alone does not fit, so a project with eight recorded files is given none and no block at all.

**What the documents say.** README, "What it does", first item: "a later session of the same project may start with those statements, word for word, and a list of those files, in a `<project-memory>` block of at most 4,000 tokens by default", and "When the block is over its budget it tries the file and document lines first (the lines that name files and changed documents, not your rules) [...] Dropped file and document lines raise no notice". The README names two bounds for recording ("up to eight from one model request and 64 a session") and none for the list that is given. A person reads: the file lines come first, and a line is dropped where the block is over its budget. The run: a line is dropped in a block of 1,896 bytes (1,856 with the shorter paths of the table). The sentence "it tries the file and document lines first" misleads; no sentence of the README is false to the letter. `docs/host-wire-protocol.md` (section 7.9, "The element is charged first, to an eighth of `memory.injection_budget_tokens`", and "lists up to eight") states the rule; with the note as it is, "up to eight" is not reached at the default budget.

**Where in the code.** `crates/daemon/src/m0_compose.rs`, `trim_block_charging`: `files_room = floor(budget * NAMED_FILES_BUDGET_SHARE)` with the share 0.125, the `CHANGED_DOCS` lines paid first, the `NAMED_FILES` lines in what is left, each section with its tags. `crates/daemon/src/memory_render.rs`, `NAMED_FILES_NOTE` (the 700 bytes; its last two sentences speak of the times behind `User stated` lines). `crates/daemon/src/named_files.rs`, `MAX_DELIVERED = 8`, `delivered` (the order: more sessions, then the later use, then the path).

**What I would change.** One of two, the first being a sentence alone. (1) The README says what the list holds: "at most eight files, and as many as fit beside the lines of changed documents into an eighth of the block's budget: seven short paths at the default, fewer with long ones; the files that more sessions used come first, then those used last, and a file that finds no room is left out with no word". (2) The note's cost is taken out of the files' share, or the note is cut to its first three sentences (the two on `User stated` times belong to those lines): then eight short paths fit at the default. I built neither; the second changes the block's bytes for every project that has a list, which is a cache write for each open session, so it wants its own measurement.

**Limits.** One build (debug), one host, the fixture daemon and no summarizer model, so the block held no statement of the user: with statements in it the files' share is the same eighth, and I did not run that. Token counts are the daemon's estimate; I give bytes. In the budget walk, where the daemon was started anew for each row, Pi showed one kind of notice, 14 times, "Eidnara could not read your last messages for memory: the model's provider gave no answer. […]", which is the fixture's model and speaks of no file; in the walk of the changes no notice was shown at all. The budget table ran twice (`records/budget-run2/`), equal in every row; the walk of the changes ran twice.
