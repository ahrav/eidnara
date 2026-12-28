OUTSIDE use: table, part 1 of 2: "My repository is a monorepo. Which rules does the agent get in which package?" (tasks 1 to 5)

## What I need

Nothing. This is an outside seat's result table for the lead, part 1 of 2.

## What I have

Seat h214 (use, usability). Build: default branch at `d46840105`, made and packed by the README's Install steps (`rig/build-tip.sh`: 2 min 34 s; `npm install` of the five tarballs 1 min 52 s), Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14, x86_64 Linux. One person, one data home, one daemon; a scripted model behind the seat's proxy (`rig/proxy.ts`, after seat h212's); made-up text. Evidence: `~/research/outside/` (`runs/`, `shots/`, `shots/typed.log`, `proxy/`), pushed as `research-outside/h214-monorepo/` on `eid-outside/eid-1/outside-h214-usability`.

**The repository.** `~/work/orchard`: a root with `AGENTS.md`, `ARCHITECTURE.md` and `.eidnara/eidnara.jsonc`; eight packages under `packages/`: `web-ui` (TypeScript, with `AGENTS.md` and `ARCHITECTURE.md`), `api-client`, `cli`; `ingest` (Python, with `AGENTS.md`), `reports` (Python, with `.eidnara/eidnara.jsonc`); `billing`, `scheduler` (Rust); `vendor-kit` (Rust, a repository of its own inside the tree). Sessions were started at the root, inside a package, and two levels below one (`packages/web-ui/src/components`, `packages/reports/templates/monthly`).

**How to read the columns.** Steps: acts of the person (a file written, a session started, a command). Typed lines: lines typed into a harness or a shell. Dead ends: tries that led nowhere. Time: the driver's wall time for the cell from `shots/typed.log` (a line is typed at once and the scripted model answers within two seconds), so a lower bound for a person; no person was timed. "under 5 s" says that the answer stood on the screen when the driver's fixed wait of that length ended. "seq N" is a request in the proxy's log; "holds" is what the `<project-memory>` block of that request held.

### Task 1: state a rule for the whole repository and one for a single package, from the root and from inside the package, and find which session is given which

| harness | surface | steps | typed lines | dead ends | time | what came of it |
|---|---|---|---|---|---|---|
| Pi | a plain sentence a message; a new session at each of 9 places; `/eidnara-memory-mark list` | 6 sessions to state, 9 to look | 9 sentences; 1 line a place to look | 0 to state. To look: 1, no surface shows the block a session was given; the list shows what "can be given", and it is the same list at every place | 2 min 13 s to state, 2 min 00 s for nine first requests | Every sentence, for the repository or for a package, typed at the root or in a package, is given at the root and at all 7 places below it: 12 of 12 at each (`runs/t1-pi-held-by-place.txt`). A package's rule is given in 6 or 7 places where it does not hold. The nested repository gets none of them. `<project-docs>` in `packages/web-ui`: the root's `ARCHITECTURE.md`, not the package's. |
| OpenCode | the same | 6 sessions to state, 9 to look | 9 sentences; 1 line a place | 1: a rule for the repository typed at the root is given below it nowhere, and nothing says so when it is typed | 4 min 46 s to state, 2 min 31 s to look | A sentence is given in the directory it was typed in and nowhere else: root-typed ones at the root alone (0 of 7 places below), `packages/web-ui`-typed ones there alone and not in `packages/web-ui/src/components` (`runs/t1-oc-held-by-place.txt`). The root session also holds the ten sentences typed in Pi below the root. `<project-docs>` in `packages/web-ui`: the package's `ARCHITECTURE.md`. |
| OpenCode | "Remember for the whole repository that ..." (the agent's `eidnara_memory`) | 1 | 1 | 0 | 4 s | Stored for the root, `"served":"search_only"`; no block of any directory holds it; an agent in another package finds it when it searches (seq 255, 259, 261). The one statement that reaches every directory. |
| OpenCode | a rule for the whole repository in every block | no way but one typed line in every directory I start OpenCode in | | | | no way |

For comparison, the harnesses' own rule files (their behaviour, not Eidnara's): in `packages/web-ui` both harnesses put the root's `AGENTS.md` and the package's into the request (seq 54 and 74): "the root's and this package's". Memory gives "every package's" in Pi and "this directory's alone" in OpenCode.

### Task 2: learn from a surface which project a session belongs to, and why

| harness | surface | steps | typed lines | dead ends | time | what it says (in `packages/web-ui`) |
|---|---|---|---|---|---|---|
| both | `eidnara doctor` | 1 | 1 | 1 | 0.1 s | "OpenCode and Pi are both installed, and with no terminal nobody can say which one to diagnose. Nothing was done.", exit 1 |
| Pi | `eidnara doctor --harness pi` | 1 | 1 | 0 | 0.7 s | "Project: .../work/orchard. Memory is kept under this path; another worktree or clone has its own." |
| Pi | `/eidnara-status` | 1 | 1 and Escape | 0 | under 5 s | "Memory of /data/tsw/tmp/h214.paKp8r/h/work/orchard" |
| Pi | `/eidnara-memory-mark list` | 1 | 1 | 0 | under 5 s | "12 memories of .../work/orchard, page 1 of 4." |
| OpenCode | `eidnara doctor --harness opencode` | 1 | 1 | 0 | 1.0 s | "Project: .../work/orchard/packages/web-ui. Memory is kept under this path; ..." and "A session's memory search, memory tool and count go by .../work/orchard." |
| OpenCode | the sidebar; `/eidnara-status` (Enter twice) | 0; 1 | 0; 1 and Escape | 0 | 0; under 6 s | "Memories 12 / Count of …14.paKp8r/h/work/orchard / Block of …/orchard/packages/web-ui" (paths cut at the front) |
| OpenCode | `/eidnara-memory-mark list` | 1 | 1 | 0 | under 6 s | "3 memories of .../work/orchard/packages/web-ui, page 1 of 1." |
| OpenCode | the agent's `eidnara_search` answer | 1 | 1 | 0 | 3 s | "Memory search and the memory tool go by the memories of .../work/orchard; this session's block, capture and list go by .../work/orchard/packages/web-ui." |
| both | why this path | | | | | no way: 0 of 8 surfaces give the rule (the Git checkout's root for Pi, the start directory for OpenCode's block, the root for its tools); the README has it at lines 46 to 48 and 114 to 117 |

Finding: `OUTSIDE-use-which-project-and-why`.

### Task 3: turn memory off for one package and keep it on for the rest

| harness | surface | steps | typed lines | dead ends | time | what came of it |
|---|---|---|---|---|---|---|
| Pi | `packages/reports/.eidnara/eidnara.jsonc` with `memory.auto_capture: false`, then `memory.enabled: false` | 2 (write, new session) | 1 file, 1 start | 1 | 40 s | Not read. The session says so ("... is not read: a Pi session takes a project's settings from .../work/orchard/.eidnara/eidnara.jsonc. Put the setting there."); two levels below, in `templates/monthly`, no word. What was typed in both places was stored and given to every package (p10, p11, p13, p14); the session was given the root's statements, 12 at step 2 (`runs/t3-memory-off-in-reports.txt`). |
| Pi | the root's `.eidnara/eidnara.jsonc` with `memory.enabled: false` ("Put the setting there") | 2 | 1 file, 1 start | 1 | 38 s | Off for all eight packages: empty block in `packages/ingest`, footer "Memory is off (memory.enabled = false in the project's file ...)"; the sentence typed there was not stored. Not the task. The nested repository stays on (`runs/t8-root-off-and-nested.txt`). |
| Pi | a user file of its own for the package, `XDG_CONFIG_HOME=~/.config-reports pi` | 3, and the variable at each start | 1 file, 1 start with the variable | 0 | 43 s | Works in the run: empty block, the typed sentence in no later block, footer "Memory is off (memory.enabled = false in your own file ...)". Not offered by the README for a package; a start without the variable stores again (`runs/t3-more-cells.txt`, (a)). |
| Pi | by a file in the repository | | | | | no way |
| OpenCode | the package's file, session in `packages/reports` | 2 | 1 file, 1 start | 0 | 45 s | Capture off there, and `/eidnara-status` says "Automatic capture is off: it takes nothing from what you say in this session now." The typed sentence was not stored (o10, o13). |
| OpenCode | the same file, session in `packages/reports/templates/monthly` | 1 | 1 start | 1: nothing says the package's file does not hold here | 28 s | Capture on: o11 and o14 were stored and given to the next session there. One more file is needed in every folder below the package that I start in. |
| OpenCode | the agent's tools in `packages/reports` with the package's file at `memory.enabled: false` | 1 | 1 a call | 1 | 3 to 4 s a call | `eidnara_search` answers from the root's memory ("Found 2 results"); `eidnara_memory` `create` answers `"outcome":"applied"` and another package's agent finds the new memory (seq 122, 277, 288). The sidebar reads "Memories 12". |

Finding: `OUTSIDE-use-memory-off-for-one-package-has-no-way`.

### Task 4: keep a rule of the Python package away from the session that works in the TypeScript package

| harness | surface | steps | typed lines | dead ends | time | what came of it |
|---|---|---|---|---|---|---|
| Pi | my own user file | | | 4 (the README's "per project"; `/eidnara-status`; the list; `mark_stale`, which takes it from every package) | | no way: the Python package's "In this package every reader returns a list of rows and never a generator." is in the block of `packages/web-ui` (seq 54), beside the TypeScript package's own "In this package ..." lines |
| Pi | a user file a package with `"principal": "<package>"`, `XDG_CONFIG_HOME=~/.config-ingest pi` | 2 files, and the variable at each start | 2 files; 1 start each | 0 | 2 min 39 s for three statements and four looks | Works in the run: `ingest` holds its own and the unnamed repository rule, `web-ui` its own and the repository rule, a session with no name the repository rule alone (`runs/t4-principal-as-package.txt`). A person's name used as a package's; by the README named statements are not in ranked search and get no review; no surface shows the name a session runs under. |
| Pi | a data home of its own for the package, `XDG_DATA_HOME=~/.local/share-ingest pi` (the README's road for keeping two configurations apart) | 1, and the variable at each start | 1 start | 0 | 11 s to the first answer | Works, and keeps the package from everything: its sentence is given under that data home alone (seq 748, 750), and none of the repository's rules is given there. 890 MB under the second data home and a second daemon (`runs/t4-data-home-of-its-own.txt`). |
| OpenCode | start OpenCode in the package | 0 | 0 | 0 | 0 | Kept away by itself: a sentence typed in `packages/ingest` is given there alone (o5: 1 of 9 places). The price is task 1's: nothing typed anywhere else is given there either. |

Finding: `OUTSIDE-use-pi-gives-every-packages-rules-to-every-package`.

### Task 5: list and correct the rules of one package alone

| harness | surface | steps | typed lines | dead ends | time | what came of it |
|---|---|---|---|---|---|---|
| Pi | `/eidnara-memory-mark list`, `list web-ui`, `list packages/web-ui`, `list this package`, `list this package 2`, `list tests` | 6 | 6 | 3 | 1 min 19 s for the first five, 4 s for the last | 12 rows on 4 pages, no place in a row; the package's name finds 2 of its 5; its path none; "this package" finds 5 of four packages, shows 3, none of `web-ui`, and has no second page. To list one package alone under my own user file: no way. (Under `principal` as in task 4 the list held the package's and the unnamed ones.) |
| Pi | correct: one sentence typed in `packages/web-ui` | 1 | 1 | 0 | 3 s | The old line left the block and the new one came in (seq 101). It is again a "this package" line that every package is given. |
| OpenCode | `/eidnara-memory-mark list` in `packages/web-ui`, `list docket`, `list web-ui` | 3 sessions for the package's rules (root, package, folder below) | 3 | 1 (`list web-ui`: none; the rule that names it is in the root's list) | 16 s for one session's start and its list | "3 memories of .../packages/web-ui, page 1 of 1." beside the sidebar's "Memories 12". The package's rules stand in three lists and, where typed in Pi, in the root's among all others. |
| OpenCode | correct: one sentence typed in `packages/web-ui` | 1 | 1 | 0 | 3 s | Replaced in that directory's list (`shots/t5-oc-webui-list-after.txt`). |
| both | `eidnara-host workspace erase-record --directory <package> --key <id from the package's list>` | 1 | 1 | 1 | 0.01 s | "no memory of that workspace or project has that key; nothing was written", exit 1: an OpenCode package's statement cannot be erased by the documents |
| both | `eidnara-host workspace delete-memory --directory packages/ingest` | 2 (the command twice, as the README says for `claim_artifacts`) | 2 | 1, and the harmful one of this walk | 29 s with the wait between the two runs | `{"joined":[],"state":"done"}`. Deleted: the whole repository's memory, 13 of 13 given statements of all packages (Pi everywhere, OpenCode at the root). Kept: the one statement of `packages/ingest` that OpenCode holds. No path and no count printed (`runs/t5-delete-memory-of-one-package.txt`). |
| OpenCode | `/eidnara-memory-mark explicit_reject ID`, then the same with `--yes`, in a session in the package | 2 a statement | 2 a statement | 0 | 22 s | Hidden from every read; "The memory's text stays in the store". The one way to take a package's statement out in OpenCode. |

Findings: `OUTSIDE-use-list-cannot-be-narrowed-to-a-package`, `OUTSIDE-use-delete-memory-of-a-package-deletes-the-repository`.
