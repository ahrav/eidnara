OUTSIDE use: table, part 2 of 2: "My repository is a monorepo. Which rules does the agent get in which package?" (tasks 6 to 9, counts, limits)

## What I need

Nothing. This is an outside seat's result table for the lead, part 2 of 2. Part 1 (`OUTSIDE-use-table-1`) has the build, the repository and how to read the columns.

## What I have

### Task 6: move a package to another directory and rename one, and find its rules again

`git mv packages/billing services/billing`, `git mv packages/scheduler packages/cron`, one commit.

| harness | surface | steps | typed lines | dead ends | time | what came of it |
|---|---|---|---|---|---|---|
| Pi | a new session at the new place | 0 | 0 | 0 | 0 | 18 of 18 statements at `services/billing` and at `packages/cron` (seq 154, 159): the package never had a memory of its own. |
| Pi | the rules that name a file of the moved package | | | 1: nothing marks them | | 2 of 2 given unchanged in `services/billing`: "The file packages/billing/src/ledger/mod.rs is the only place that defines money types.", "The file packages/billing/Cargo.toml pins every dependency to an exact version." Neither path exists. |
| Pi | the list of files in the block | | | | | The line "packages/billing/src/ledger/mod.rs (the agent used it in 1 earlier session, ...)" left the block with the move; `services/billing/src/ledger/mod.rs` did not come in its place. |
| OpenCode | a new session at the new place; `/eidnara-memory-mark list`; the sidebar | 2 | 2 | 1: the empty list says "The daemon may read memory as off for this project. Its log names your own configuration file ..." with memory on | 9 s a place | 0 of 2 statements of `billing` at `services/billing`, 0 of 1 of `scheduler` at `packages/cron` (seq 157, 162). Sidebar: "Memories 18 / Count of …/work/orchard / Block of …orchard/services/billing". |
| OpenCode | the README's "open the old folder in a session, find it with the list, state it again in the new folder" | 7: `mkdir -p packages/billing`, OpenCode there, the list, `/exit`, OpenCode at the new place, the sentences again, `rmdir` | 9 for two statements | 1: the old folder is gone, and no surface names the old path as a place that holds memory | 69 s | The next session at `services/billing` holds both (seq 173). The two old statements stay stored for `packages/billing`. `scheduler` to `cron` was not walked back; the road is the same. |

Finding: `OUTSIDE-use-moved-renamed-split-package-and-its-rules`.

### Task 7: split a package out into a repository of its own and take its rules along

`cp -r orchard/packages/web-ui ~/work/web-ui`, `git init`, one commit.

| harness | surface | steps | typed lines | dead ends | time | what came of it |
|---|---|---|---|---|---|---|
| Pi | a first session in the new repository; its list | 1 | 2 | 1: ".../work/web-ui has no memory to list ... The daemon may read memory as off for this project" | 27 s | Empty block (seq 175). |
| Pi | the README's road: the list at the old folder (all of `orchard`), the sentences again in the new repository | 3 sessions | 6 list lines (18 rows, three a page), 5 sentences | 1: 11 of the 18 rows say "in this package" or "in this folder" and name none; which five are `web-ui`'s the list does not say | 53 s | The next session in the new repository holds the five (seq 187). |
| Pi | take them out of `orchard`: `/eidnara-memory-mark mark_stale ID` and Enter on "Yes", five times | 5 | 5 and 5 confirmations | 0 | 45 s | `orchard/packages/ingest` then holds 13 (seq 189). Without this step `orchard` goes on giving the split-out package's rules to its seven other packages. In all 21 acts, 2 min 05 s. |
| OpenCode | a first session in the new repository | 1 | 1 | 0 | 21 s | Holds the five that Pi restated there: at a repository's root the two harnesses share one memory (seq 192). |
| OpenCode | the README's road for OpenCode's own statements: two old folders (`packages/web-ui`, `packages/web-ui/src/components`), two new ones | 4 sessions | 13: 2 lists, 3 sentences, 8 starts and exits | 1: a sentence typed at the new root is not given in the new `src/components`, and the other way round | 1 min 29 s | New root: its two and Pi's five; new `src/components`: its one alone; Pi in the new `src/components`: the root's seven (seq 203, 206, 208). The old statements stay under the old folders; no documented command retires them once those are deleted. |

Finding: the same.

### Task 8: start the agent in the nested repository and say what it is given of the outer one

`packages/vendor-kit` has a `.git` of its own; the outer repository ignores it.

| harness | surface | steps | typed lines | dead ends | time | what it is given |
|---|---|---|---|---|---|---|
| Pi | a new session; `/eidnara-status` | 1 | 1 and the status | 0 | under 5 s | "Memory of .../work/orchard/packages/vendor-kit". Block: the 2 sentences typed there, in either harness; 0 of the outer's 12 (seq 64). The outer's `AGENTS.md` is in the request, by Pi itself ("[Context] ~/work/orchard/AGENTS.md"). |
| OpenCode | a new session; the sidebar; the agent's search | 1 | 1; 1 | 0 | 3 s the search | "Memories 1 / Count of …hard/packages/vendor-kit", no "Block of" line. Block: the same 2 (seq 89); the outer's `AGENTS.md` is not in the request. "No results found for "ledger" in the memories of .../work/orchard/packages/vendor-kit." (seq 220) |
| both | the outer's switch: `memory.enabled: false` in the root's file | 1 | 1 file | 0 | 1 min 35 s for four sessions | Does not reach the nested repository: it is still given its 2 (seq 212, 218), while `packages/ingest` gets none in either harness (seq 210, 215). |
| both | `eidnara-host workspace delete-memory --directory packages/vendor-kit/src` (a directory inside the nested repository) | 2 (the command twice) | 2 | 0 | 6 s between the runs | Deletes the nested repository's memory and leaves the outer one's 52 statements (seq 752, 754): "the checkout that holds the directory". With the moved package's old path, which is gone: "delete refused with directory_unresolved; nothing was written". |
| both | a rule for the whole repository, in the nested repository too | | 1 a rule, typed again there | | | no way but to state it again |

All of this is as the README says ("a submodule" starts empty, line 100; "The next `.git` on the way up ends it", Configuration). No finding. The one thing a person may not expect: in Pi the nested repository gets the outer's rule file and none of the outer's memory.

### Task 9: search for a word that two packages use for two things

| harness | surface | steps | typed lines | dead ends | time | what came of it |
|---|---|---|---|---|---|---|
| Pi | "Search your memory for: ledger" in `packages/web-ui` | 1 | 1 | 1: nothing in a hit says which package it is of | 3 s | 2 results, both "A ledger in this package is ...", both score 1.00; the other package's first (seq 98). |
| Pi | the same in `packages/billing` | 1 | 1 | 1 | 2 s | The same two in the same order (seq 101). |
| OpenCode | "Search your memory for: docket" in `packages/web-ui`, whose block holds a "docket" line | 1 | 1 | 1 | 3 s | "No results found for "docket" in the memories of .../work/orchard." (seq 107) |
| OpenCode | "Search your memory for: ledger" there | 1 | 1 | 1 | 3 s | The two Pi-typed "ledger" lines of the root's memory, neither in this session's block (seq 110). |
| OpenCode | `/eidnara-memory-mark list docket` there | 1 | 1 | 0 | under 6 s | "1 of 3 memories ... with "docket"": the package's own; the other package's meaning is in another directory's list. |
| OpenCode | both meanings by one search | | | | | no way |

Finding: `OUTSIDE-use-one-word-two-packages-search`.

### Beside the nine tasks: one block for eight packages (Pi)

| harness | surface | steps | typed lines | dead ends | time | what came of it |
|---|---|---|---|---|---|---|
| Pi | 160 sentences at the root, each naming its package, 20 a package and 20 for the repository, `web-ui`'s first; then a new session in `packages/web-ui` | 1 | 160; 1 to look | 2 (`list web-ui`: "20 of 163 memories ... The first 3 are listed"; no setting says which package a session works in) | 4 min 22 s to type | The block holds 52 statements: 0 of `web-ui`'s 20, the newest 11 of `billing`, 20 of `cron`, 21 for the repository, and the notice that `eidnara_search` returns what was left out (seq 733). The agent's search for "web-ui module settings" finds ten of them (seq 735). |
| Pi | `memory.injection_budget_tokens` at 20,000 in the user file, a new session in `packages/web-ui` | 2 | 1 file, 1 start | 0 | 11 s | 161 statements in the block, all 20 of `web-ui`, 37,527 bytes against 12,901 (seq 744): the package's rules are back because every package's rules are sent. |
| Pi | have the block prefer the package the session works in | | | | | no way |

Finding: `OUTSIDE-use-one-block-budget-for-eight-packages`.

### Counts over the walk

- Typed into a harness or a shell, tasks 1 to 9: 194 lines in `shots/typed.log`, in 102 sessions (51 of Pi, 51 of OpenCode), from 22:05 to 23:10 UTC; the 160 of the last table came after.
- Model requests at the proxy for tasks 1 to 9: 290 (135 of a conversation, 109 of memory capture, 46 for a title), every one answered by the script; 450 connections to three other hosts (`pi.dev`, `models.opencode.ai`, `registry.npmjs.org`) refused (`proxy/connects.jsonl`).
- One repository, how many memories: at 23:10 UTC the capture queue of the one data home held 13 project keys for OpenCode (one for each directory OpenCode was started in with capture on) and 3 for Pi under the person's own user file (the repository, the nested repository, the split-out one), 5 with the two names of task 4 (`runs/store-project-keys.txt`).
- "No way" cells: Pi, a block that prefers the package the session works in; OpenCode, a repository-wide rule in every block; Pi, memory off for one package by a file in the repository; Pi, a package's rule kept from another package under the person's own user file; Pi, a list of one package alone under that file; both, why a session belongs to its project; both, erase or delete of what OpenCode holds for a package; OpenCode, one search for both meanings; both, a repository-wide rule in the nested repository without typing it again.
- Findings filed: 10 (`OUTSIDE-use-pi-gives-every-packages-rules-to-every-package`, `-opencode-each-directory-is-an-island`, `-memory-off-for-one-package-has-no-way`, `-one-word-two-packages-search`, `-list-cannot-be-narrowed-to-a-package`, `-moved-renamed-split-package-and-its-rules`, `-delete-memory-of-a-package-deletes-the-repository`, `-which-project-and-why`, `-readme-project-sentences-in-a-monorepo`, `-one-block-budget-for-eight-packages`).

### Limits

One run on one host, each cell once. The model is a script: the files show what reached a request, what was stored and what each surface said, not what an agent did with it; the target of a correction is chosen by the script. The install is the standard one, so every search ran by the plugin's scan ("the fused search route is unavailable (no_manifest)"), not by ranked search. Pi 1.10.0 in its terminal and OpenCode 1.19.6 in its terminal alone; no web app, no `opencode run`, no `pi -p`. The two Python packages hold their packaging files and no Python source, by the lead's bound. Times are the driver's. The delete was run once, on the seat's own data root. Not walked: the way back for the renamed package in OpenCode; `opencode <dir>` beyond one start (`opencode packages/web-ui` typed at the root made a session of `packages/web-ui`); a data home of its own for more than one package.
