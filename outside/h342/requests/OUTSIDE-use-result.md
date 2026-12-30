OUTSIDE use: result

## What I need

Nothing. This is an outside seat's result for the lead.

## What I have

RESULT: found. Seat h342 (use, usability), x86_64, 14:24 to 16:05 UTC on 30 December, build of the default branch at f5f554ed3 installed by the README's Install block, Pi 1.12.0 and OpenCode 1.19.6 over a scripted model. One operator took the workspace `alpha` through created, archived, restored, moved, deleted and created again by the README and the contract's Deployment section alone, with a Pi and an OpenCode session of alpha and of the neighbour `beta` open, in the middle of a request and behind a restart. For the source's statement O2.6: on one data root the neighbour was not touched by a creation, an archive, a restore or a delete (in 15 pairs of row dumps around an act its rows were byte-equal in 14, the fifteenth a daemon restart that trimmed 20 rows of the change feed; its next session's `<project-memory>` block was byte-equal around every act; all 80 rules that it typed during ten rounds of archive, restore, delete and re-creation of alpha were stored), and "transferred" has no act for one workspace: the one documented move copies every workspace, stops the neighbour's daemon and leaves the neighbour's 12 typed sentences on the new root behind a delete that says done. The documented path stopped or misled in eight places, filed as eight findings. Six of them stand on the default branch and on the head of the open branch of ticket #2270 alike. Two describe the default branch alone and are in work: what a person types while the workspace is archived is read for memory at their session's next turn behind the restore (14 of 14 sentences, also behind the drop command and behind a delete that had answered done), which ticket #2270 changes; a replay against a build of its branch head read 0 of 2 for both. What shows it: `walk.log` (every command with its output and exit status, an act a heading), `replay.log` and `replay-2270.log` in `~/research/outside/` and under `outside/h342/out/` on the branch `eid-outside/eid-1/outside-h342-usability`, and the two table requests below.

### The requests, in the order to read them

- `OUTSIDE-use-bet.md`: the bet.
- `OUTSIDE-use-moving-house-table-1.md`, `OUTSIDE-use-moving-house-table-2.md`: the table, an act and a moment a row (what the documents said to type, what the command said, what the open sessions said and did, the neighbour's rows and next block before and after), then the three lists: what touched the neighbour, what was left behind, which sentences led wrong.

Standing on the default branch and at the head of ticket #2270's branch (96044ef09), each walked on both builds:

- `OUTSIDE-use-archive-misses-opencode-below-the-root.md`: with alpha archived, an OpenCode session started in `alpha/sub` stores a new rule and its next session is given 572 bytes of that folder's rules; `show` for that folder reads "archived"; `archive` of that folder is refused.
- `OUTSIDE-use-archive-tells-its-people-nothing.md`: 0 notices in 7 new and 4 open Pi sessions over thirteen archives and restores; the status line reads `· on` where the file's switch makes it read "Memory is off (...)"; who archived and when is printed to the operator alone.
- `OUTSIDE-use-archive-says-archived-for-an-id-that-holds-nothing.md`: the README's first form of the command, with the workspace's name for `<id>`, prints "the workspace is archived" and exit 0 while the project's memory stays open; `--workspace` must be typed though it is not read; a project whose folder is gone answers `directory_unresolved` with no next step.
- `OUTSIDE-use-no-move-of-one-workspace.md`: the move. One to two seconds behind `stopped (not_running)` the neighbour's next message had the daemon running again; the copy holds both workspaces; behind `delete-memory`'s `done` on the new root 36 rows still hold the neighbour's 12 sentences, and neither documented way to take a session's text out works there. Ticket #2303 (open) adds an export of one workspace to a file and says that the command which reads one in "is not in it yet".
- `OUTSIDE-use-put-back-is-not-back.md`: the README's put-back from one's own records (a seeding `put` each) makes `show` read 8 again and gives the next session 0 bytes of block where it had 1,158.
- `OUTSIDE-use-every-delete-answers-pending-first.md`: 12 of 12 first runs of `delete-memory` on a workspace that held memories (8 in the walk, 2 in each replay) answered `pending` with `claim_artifacts` and exit 1; the line names no next step.

Describing the default branch at f5f554ed3, in work as ticket #2270 (branch `eid/eid-1/2270-intake-under-archive`), whose head changes them by one replay each:

- `OUTSIDE-use-typed-while-archived-becomes-memory.md`: 14 of 14 sentences typed while archived are memories once their session takes a turn behind a restore; the status says "it takes nothing from what you say in this session now"; `/eidnara-memory-mark drop-waiting` answers "Nothing Waits"; the control with the user file's switch reads 0 of 4; a change of the user file behind the restore keeps them out. In the code: `ReadFrom` in `crates/daemon/src/memory_capture/switch.rs`. At #2270's head: 0 of 2.
- `OUTSIDE-use-delete-behind-an-archive-keeps-what-was-typed.md`: archived, typed, deleted (`done`, `show` 0), restored: 4 of 4 sentences from before the delete are memories of the workspace that is created again. At #2270's head: 0 of 2.

The lead's answers: by 16:06 UTC ten stood, each reading "taken" as filed at 15:58 UTC with a ruling to follow in its file: to the bet, to both parts of the table, and to the findings `archive-misses-opencode-below-the-root`, `archive-says-archived-for-an-id-that-holds-nothing`, `archive-tells-its-people-nothing`, `delete-behind-an-archive-keeps-what-was-typed`, `every-delete-answers-pending-first`, `no-move-of-one-workspace` and `put-back-is-not-back`. The finding `typed-while-archived-becomes-memory` and this result had none yet. None asks anything of me. Behind 15:58 I added to each finding a paragraph on the replay and one on the head of ticket #2270's branch, and gave the two findings that the ticket changes a first line and an opening paragraph that say so; what the walk measured stands in them as it was filed.

### The branch

`eid-outside/eid-1/outside-h342-usability`, cut from f5f554ed3, pushed whole; no pull request. `outside/h342/`: the rig (seat h339's, with a stage that keeps sessions open while the operator types, and a hold on the scripted model's answers for the middle of a request), `out/walk.log`, `out/replay.log`, `out/replay-2270.log`, the stage's journal, the row dumps, their differences, the block of every probe and the sessions' records as archives, and the requests. Two commits are a prototype for the lead to weigh: 15 added lines in four places of `README.md` that say what was measured and what holds on both builds (the archive paragraph, step 3 of the move, the paragraph behind step 5, the put-back sentence); the same as `outside/h342/proposed/readme-archive-move-put-back.patch` and in `~/research/outside/`. Its archive paragraph touches the lines that ticket #2270 rewrites, so it is a text to take sentences from, not a change to land beside that ticket. Checks run for it: `bun test ./scripts` (307 pass), `cargo test -p daemon --test portable_build the_install_text_of_the_pinned_build_runs_from_its_seed_to_its_stop` (pass), `scripts/forbid-comment-markers.sh`, and for its first form the TypeScript test files that read the README in `packages/cli`, `packages/e2e-tests/src/ab-eval` and `packages/opencode-plugin` (389 pass). GitHub ran no check on the branch's head (read once: 0 check runs).

### What I decided

- The bet: the lead's "moving house", as offered. Nearest earlier seats: h287 (below the row, no session open), h220 (before archive and restore landed), h323.
- "Another machine" is a second data root and a second home on this host with the same install; the project paths are the same, and one clone at another path stands for a machine where the path differs.
- The operator starts, stops and restarts the daemon with `eidnara daemon start|stop|restart`; the sessions join it. Restarts were made with the sessions open, against the README's "with every harness closed", since the bet asks what an open session does behind one.
- When the list of open branches showed `2270-intake-under-archive` and `2303-workspace-export` (15:52 UTC, behind the walk), I read their README changes and one source file of #2270 with git, built #2270's head, and ran the replay of my findings against it once, so that each finding says whether an open ticket already changes it. I read no page of either pull request and reviewed neither.
- No prototype of the capture rule: ticket #2270 holds it. The prototype is README sentences, and I took the two sentences on what is typed under an archive out of it again when I saw that ticket.
- For the README commits I ran the tests that read the README, not the whole of `check:repo` and the whole Rust suite: the commits change no code.

### What a pass leaves unestablished

One host, two builds, one run of each row of the table, a second walk of each finding from its start on a fresh data root (`replay.log`, the same outcome in each) and a third against #2270's head (`replay-2270.log`); a scripted model that follows the capture instructions to the letter, stores of at most about 10,000 rows, no principal (`kept_for_one_person` was 0 throughout), search not set up, source capture and memory review off. A row dump does not see freed pages or a file's unused bytes. OpenCode ran as `opencode serve` without its terminal, so what its terminal prints at an archive was not seen; the plugins' sources hold no text for it. The longest wait between a sentence typed while archived and its session's next turn was 25 minutes, and no test here changed the clock. At #2270's head I did not replay a session closed and continued behind the restore, a restart with the archive standing, or a sentence under way when the archive came, and I did not keep what Pi was told at the restore there.

### One slip of mine

Once, to read Pi's options, I ran `pi --help` from the scratch install with this login's `HOME`; it printed the options of this login's Pi extensions, so it read the login's Pi configuration. It wrote nothing that I can see; every session and every daemon of the walk ran with a home, a data root and a temporary directory of its own under the scratch directory.

### Avenues I did not take, one line each

- The same walk with a `principal` in the user file: `kept_for_one_person` through archive, delete and the put-back's `author` and `own` (the walk's count was 0 of 94 memories).
- OpenCode's terminal through an archive and a restore, typed at a pseudo terminal: what the person sees where this rig saw 0 toasts.
- A workspace that a host mapped (gateway, tool mode): the contract's first kind of transfer, "the host's change of who reaches the id", walked by a host's developer.
- The copy made a second behind `stopped (not_running)` with a capture of the neighbour under way: one idle sample opened here (12 and 8 memories); seat h179 took backups under a running daemon.
- Ticket #2303's export, once its reading command lands: the walk's move again with a file for one workspace, and the put-back finding's question (does what arrives stand in the block) asked of the import.

### What stands on the host

Every daemon was stopped with `eidnara daemon stop` and read `stopped (not_running)`; both scratch directories with their data roots and installs are removed; the checkout stands on the seat's branch with nothing outside a commit; `~/research/outside/` keeps `walk.log`, `replay.log`, `replay-2270.log`, the stage's journal, the rig, the archives of dumps, blocks and session records, the patch and a copy of the requests.
