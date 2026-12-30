OUTSIDE use: moving house, the table, part 2 of 2: moved, deleted, created again, and the three lists

## What I need

Nothing. This is an outside seat's result table for the lead (the bet `OUTSIDE-use-bet.md`, the source's statement O2.6).

## What I have

The setting, the build (f5f554ed3, x86_64) and the way the neighbour was read stand in part 1 (`OUTSIDE-use-moving-house-table-1.md`).

### Moved to another data root

The documents offer one road: the README's five steps "To take the memory to another machine" (close every OpenCode and Pi, `eidnara daemon stop`, see `stopped (not_running)`, copy `context` whole, open the harness). The contract: "A transfer is the host's change of who reaches the id, or a whole data root moved to another place while its daemon is stopped." No command moves one workspace.

| # | Act, moment | Typed | What was said | The neighbour |
|---|---|---|---|---|
| 4.0 | step 2 and 3 with the four sessions still open | `eidnara daemon stop`; `eidnara daemon status` | "Daemon stop: stopped (stopped)"; "Daemon status: stopped (not_running)", exit 1 (14:46:21) | **Touched**: its daemon was stopped under it. It typed one message in each of its sessions (14:46:22, 14:46:23): both answered and captured, no notice; `eidnara daemon status` at 14:46:23: "Daemon status: running (healthy)". Nothing told the operator |
| 4.2 | by the book | every session closed, `eidnara daemon stop`, `eidnara daemon status`, `mkdir -m 700 -p $r2/eidnara`, `cp -a $r1/eidnara/context $r2/eidnara/context` | "stopped (not_running)"; the copy's row dump is equal to r1's (4,676 rows, `cmp` exit 0) | **Touched**: its two sessions had to be closed, and all it holds went into the copy |
| 4.3 | step 5 on the "new machine" (a new home, `XDG_DATA_HOME` at r2, the same paths) | a new Pi and a new OpenCode session in alpha | Pi's first request: no block, and the notice "This request went out without the project's memory: Eidnara's daemon is not up yet."; OpenCode next: 1,158 bytes cf1a1627188bbcde, byte-equal to r1's; `show`: `"memories":8` | On r2: `show` `"memories":12`, its next session is given its 12 rules (1,505 bytes ab170bb4c3cd79bc) |
| 4.4 | the neighbour taken out of the copy | on r2: `eidnara-host workspace delete-memory --workspace any --directory $S/w/beta --operator ops-h342`, twice | first `{"cause":"claim_artifacts","joined":[],"state":"pending"}` exit 1, 5 s later `{"joined":[],"state":"done"}` exit 0; alpha's 696 rows on r2 byte-equal before and after | **Left behind on r2**: all 12 of beta's typed sentences, in 12 rows of `store.tags` and 24 of `store.cache_state`; `/eidnara-forget` there: "Eidnara knows no session of this project whose file is gone."; no documented way takes them out but deleting all |
| 4.5 | the project at another path on r2 (a clone) | a new Pi and OpenCode session there; then the README's seeding `put` for two of the rules | 0 bytes of block, `show` `"memories":0` ("no command moves them"); behind the two `put`s `show` `"memories":2`, block 0 bytes, the list: "not in block (written with the memory tool; a search finds it)" | - |
| 4.6 | back on r1, the four sessions opened again | `pi --session <id>`, the same OpenCode sessions | the first Pi started the daemon; its request carried a block | Rows changed by its own two turns alone; next session 1,505 bytes ab170bb4c3cd79bc, equal to what the copy serves |
| 8 | an archived workspace moved by the five steps | `archive` on r1, every session closed, stop, status, `mkdir`, `cp -a` to a further root, `eidnara daemon start` there | on the new root `show`: `{"memories":5,"kept_for_one_person":0,"state":"archived","operator":"ops-h342","at":"2026-12-30T15:40:02Z",...}`: the archive comes along; a new Pi session there is given no block; `restore --operator ops-new` there prints `{"state":"open"}` and the next request carries the block | On the new root: `"memories":94,"state":"open"` |

Findings: `no-move-of-one-workspace`, `put-back-is-not-back`.

### Deleted

| # | Act, moment | Typed | What the command said | alpha's sessions | The neighbour |
|---|---|---|---|---|---|
| 5.1 | a request of each of the four sessions under way (README: "Close the project's harness sessions first") | `eidnara-host workspace delete-memory --workspace any --directory $S/w/alpha --operator ops-h342` | `pending` with `claim_artifacts`, exit 1; `show` `"memories":0`; the second run about 35 s later `{"joined":[],"state":"done"}`, exit 0 | The two sentences in flight were taken as waiting messages (`last_error` "project_deleted"); once the held answers came, the capture was sent the assistant's reply alone and stored nothing. Next requests without block, 0 notices; next session 0 bytes | Rows 1254 6353cbe475ab64f6 = 1254 6353cbe475ab64f6. Its held requests answered and captured (`"memories":14`) |
| 5.3 | behind a restart, four sessions open | `eidnara daemon restart` | running (started); `show` `"memories":0,"state":"open"` | went on; next session 0 bytes | Rows 1342 0d968e07b8304667 = 1342 0d968e07b8304667. Next session 1,682 bytes d39b2bc83a1777ea |
| 5.4 | what stands of alpha on r1 | `grep -r -l -a -E 'zq1a[0-9]+'` over the root; a row dump | `store.db` and its log | **Left behind**: all 12 sentences typed in alpha, in 12 rows of `store.tags` and 9 of `store.cache_state` (the README says so: "a delete leaves its sessions' history") | - |
| 5.5 | a capture of two of alpha's sentences at the model | the delete command | `pending` twice (4 s apart), `done` at the third run | The captures' answers, released behind the delete, stored nothing: `"memories":0` 10 s later; next session 0 bytes | Rows 1522 1988e134f918b5fc = 1522 1988e134f918b5fc. Next session 1,682 bytes d39b2bc83a1777ea |
| 5.7 | four sessions open and idle | the delete command | `pending`, then `done` about 10 s later | Next requests without block, 0 notices | Rows 1642 e669a4fbf848ea58 = 1642 e669a4fbf848ea58. Next session 1,682 bytes d39b2bc83a1777ea before and after |
| 5.10 | archived first, a sentence typed in each open session, then deleted, then restored | the three commands | delete: `{"joined":[],"state":"done"}` at its first run; `show` `"memories":0,"state":"archived"` | **Left behind**: behind the restore and one turn of each session `show` read `"memories":4`: the two sentences typed before the delete are memories of the workspace that is created again. Finding `delete-behind-an-archive-keeps-what-was-typed` | not dumped |
| 7 | the neighbour types 80 rules (40 in Pi, 40 in OpenCode, about ten a second) while the operator archives, restores, deletes and re-creates alpha in 10 rounds | the four commands in a loop | every archive and restore exit 0; the first round's delete took 4 runs, the nine others 1 | - | All 80 stored: `show` `"memories":14` to `"memories":94`, 40 of 40 marks of each harness in `kernel.decisions`, and its next session's block (9,886 bytes) holds all 80 |

Findings: `every-delete-answers-pending-first` (8 of 8 first runs on a workspace that held memories, the two on r2 and one on a control root among them), `delete-behind-an-archive-keeps-what-was-typed`.

### Created again under the same path

| # | Act, moment | Typed | What was said | The neighbour |
|---|---|---|---|---|
| 6.1 | the neighbour idle, alpha's two sessions from before the delete still open | in Pi "We always review alpha pull requests in pairs zq1a20.", in OpenCode the first rule's words again, "We always run the alpha linter before a commit zq1a1." | both captured; `show` `"memories":2`; the repeated sentence is a new memory under a new id (`mem_224eea99...`, the deleted one was `mem_8858c0de...`); next session 596 bytes with these two and nothing of the eight deleted | Rows 1462 321ac15517db6207 = 1462 321ac15517db6207. Next session 1,682 bytes d39b2bc83a1777ea before and after |
| 6.2 | a request of each of the neighbour's sessions under way | two new rules in alpha's sessions | captured, `"memories":2` | Rows 1736 d9180af369009d4c = 1736 d9180af369009d4c; its held requests answered; next session 1,682 bytes d39b2bc83a1777ea |
| 6.3 | behind a restart | `eidnara daemon restart` | `show` `"memories":2`; next session of alpha 572 bytes bd738f108e320329 | Rows 1830 a23ffb6ccfa32e79 = 1830 a23ffb6ccfa32e79; next session 1,682 bytes d39b2bc83a1777ea |

### The three lists

**What touched the neighbour.** In 15 pairs of dumps on r1 around an archive, a restore, a delete, a creation or a restart, beta's rows were byte-equal in 14; in the fifteenth, a restart, 20 rows of the change feed (`kernel.outbox`) that named beta's own commits were gone and no row of a record had changed. In every pair of probes around an act beta's next session was given the same bytes before and after. Its two open sessions were told nothing through the whole walk (0 notices in Pi, 0 toasts from OpenCode's server), four daemon restarts and one stop among it, and under load (row 7) all 80 of its rules were stored while alpha went through ten rounds. Two things did touch it: (1) the move, which by the documents stops its daemon, needs its sessions closed, and carries everything it holds to the new place, where a delete leaves its 12 typed sentences; (2) a restart of the daemon, which trimmed those 20 rows of the change feed, once in four restarts. The statement O2.6 held for created, archived, restored and deleted on one data root. For "transferred" the documents have no act that leaves another workspace out.

**What was left behind of the workspace that was moved or deleted.** On the old root behind the delete's `done`: its 12 typed sentences (21 rows), as the README says. On the new root, of the neighbour that came along and was deleted there: 12 sentences (36 rows), with no documented way out. Of the slip at 2.0: four rows under the operator's name for an id that never held anything. Of the put-back: 8 memories that `show` counts and no session's block holds. In the capture queue: nothing of alpha; the sentences in flight at a delete were taken, and the captures in flight stored nothing. But where the workspace was archived when its people typed, the delete took none of those sentences, and 2 of 2 were memories of the re-created workspace (5.10).

**The sentences that led wrong or left no next step.**

1. README 1349, "archive it: `eidnara-host workspace archive --workspace <id> --operator <id>`": for a Pi or OpenCode project this form archives an empty id and says "archived" (2.0).
2. README 1350, "Its people are then served as with memory off": what they type while archived is read behind the restore where their session was open at the archive (12 of 12 once their session took a turn behind a restore, two of them behind the drop command), and they are told nothing (3.1, 3.2, 2.9; 6 new and 4 open Pi sessions, 0 notices).
3. README 1350, "`eidnara-host workspace restore` with the same arguments": another `--operator` restores as well (3.4).
4. README 1353 to 1354, "add `--directory` with the project's root to `show`, `archive` and `restore`: the directory alone then says whose memory is meant": `--workspace` must still be typed; a folder that is gone answers `directory_unresolved` with no next step; an OpenCode session started below the root has a memory that the root's archive does not reach and that no command archives (2.6, 2.8).
5. README, step 3 of the move, "A harness that you open now starts the daemon again": an open session of any project does so at its next message, two seconds behind `stopped (not_running)` here (4.0).
6. README, step 5 of the move, "Open the harness on the new machine": the first Pi request there goes out without the project's memory (4.3); the copy holds every project's memory and typed text (4.4).
7. README 1582, "To put a deleted workspace's memory back from your own records": what is put back stands in no block; the mode it uses is "test support and is to be removed" and needs a marker file (4.5, and the same on a deleted workspace: `show` 8, block 0 bytes where it was 1,158).
8. The delete's line at `pending`, "with another cause a file that the cause names may still hold a text": the cause is `claim_artifacts`, the line names no step, every first run answered so (5.1, 5.5, 5.7, 4.4).

**Steps an operator types for one workspace's life, as walked:** created 0 commands; archived 2 (`show`, `archive`); restored 1; moved 6 on two machines and every session of the data root closed; deleted 3 (`show`, `delete-memory` twice); created again 0.

**Limits.** One host, one build, one run of each row, a scripted model, small stores (at most about 10,000 rows); the seven findings were then walked a second time, each from its start, on a fresh data root with a fresh home and fresh checkouts (`replay.log`), with the same outcome in each, and the neighbour's rows (152 and 171) and next block (587 bytes) byte-equal around that root's archive and delete. A row dump does not see a freed page or a file's unused bytes; seat h287 read below the row for the same acts with no session open. OpenCode ran without its terminal. The rig, the 47 dumps, the block files, the sessions' records and `walk.log` stand under `outside/h342/` on the branch `eid-outside/eid-1/outside-h342-usability` and in `~/research/outside/`.
