OUTSIDE use: the morning after, table 1 of 3 (how to read it, the first operator's orders, and what each left)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h407 (use, ergonomics), host x86_64 by `uname -m`, 31 December, for the source's statement O2.6. Release build of the default branch at abd710e55c590ff6dfe68aa80c9acd2e256b50ca by the README's Install block; `eidnara-host --version` prints `sha256: f1e576e40030868e4dc192456b1683921ec95429dfb7653ae958849c67239931`. No harness, no model. One daemon under the data root `$S/a` (first pass), one under `$S/b` (second pass, every line again), each with a home, a configuration directory and a temporary directory of the seat's own. `host` is the README's shell function (`XDG_DATA_HOME=<root> eidnara-host "$@"`), `$P` holds two Git checkouts (`proj`, `pnear`), `$X` is where the export wrote, `$D` is the data root.

### How to read a row

A record has an id, the line as typed, standard output, standard error and the exit status, word for word but for the recurring standard error lines, which the key holds. Under a record of the first operator stand three things: what the two streams name of the act (the receipt), what the Kernel store holds behind it (read with `sqlite3` from a copy of the store's three files; the commit's number, the first eight digits of the project's digest in its key, the producer, the cause, the actor, the time in UTC), and what the second operator's `show` printed the next morning. Times are of the first pass.

### The key

- E-ARCH: `eidnara-host workspace: the workspace is archived; its memory is kept and its people are served as with memory off, but a mark of theirs is refused as well; `workspace restore` ends it; data root: $S/a`
- E-OPEN: `eidnara-host workspace: the workspace is open again; the memory that it holds is served as before the archive; data root: $S/a`
- E-EXP: `eidnara-host workspace: the file holds this workspace's memories and nothing of another; keep it as you keep the data root; data root: $S/a`
- E-ERASE: `eidnara-host workspace: the erase is applied; it does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites and that its session or another memory still holds, or a page that an earlier build freed; data root: $S/a`
- E-DEL: `eidnara-host workspace: the delete is applied; it does not reach the stored history and prompt text of a session, the project's notes, a stored source message of a session that stands, a page that an earlier build freed, or a copy of a waiting message's text in a gap of the Memory Store's file; data root: $S/a`
- E-READ: `eidnara-host workspace: read; nothing was written; data root: $S/a`
- OPEN-n: `{"memories":n,"kept_for_one_person":0,"state":"open"}`

### What stood before the first order

36 memories by the README's seeding statement, each with a made-up word of its workspace (`zqstand1 the harbor of stand opens at 1`): `w-stand` 4, `w-back` 4, `w-out` 4, `w-erase` 4, `w-gone` 4, `w-again` 4, the neighbour `w-near` 5, the project `$P/proj` 4 (`"directory":"$P/proj","existing_project":true`), the neighbour project `$P/pnear` 3. All 36 statements exit 0 (`seed.log`). The daemon's log then held 3 lines, 330 bytes. A count of `opr-` in the files of the data root: 0.

### The first operator's orders (records A01 to A14, `acts.log`)

- A01 `host workspace archive --workspace w-stand --operator opr-ann`: out `{"state":"archived","at":"2026-12-31T05:04:18Z"}`, err E-ARCH, exit 0.
  - receipt: the state, the time, the data root; neither the workspace nor the operator.
  - store: 39 `c7daa97f` eidnara-host `workspace_archive` actor `operator` 05:04:18; 40 `c7daa97f` eidnara-daemon/kernel-archive actor `opr-ann` 05:04:18. `opr-ann` in the files: 1.
  - next morning (M1-w-stand): `{"memories":4,"kept_for_one_person":0,"state":"archived","operator":"opr-ann","at":"2026-12-31T05:04:18Z"}`. Act, operator and time read.
- A02 `host workspace archive --workspace w-back --operator opr-bob`: out `{"state":"archived","at":"2026-12-31T05:04:20Z"}`, err E-ARCH, exit 0.
  - store: 41 `52ddeaa2` eidnara-host `workspace_archive` 05:04:20; 42 kernel-archive actor `opr-bob` 05:04:20. `opr-bob` in the files: 1.
- A03 `host workspace restore --workspace w-back --operator opr-cyd`: out `{"state":"open"}`, err E-OPEN, exit 0.
  - receipt: the state and the data root; no time, no workspace, no operator.
  - store: 43 `52ddeaa2` eidnara-host `workspace_restore` 05:04:22; 44 kernel-archive actor `opr-cyd` 05:04:22. `opr-cyd` in the files: 1.
  - next morning (M1-w-back): OPEN-4. Nothing of the archive, of the restore, of opr-bob, of opr-cyd or of a time.
- A04 `host workspace archive --workspace w-out --operator opr-dee`: out `{"state":"archived","at":"2026-12-31T05:04:24Z"}`, err E-ARCH, exit 0.
  - store: 45 `83c360d9` eidnara-host `workspace_archive`; 46 kernel-archive actor `opr-dee` 05:04:24. `opr-dee` in the files: 1.
- A05 `host workspace export --workspace w-out --operator opr-eve --to $X/w-out.mem`: out `{"records":4,"revisions":4,"retired":0,"kept_for_one_person":0,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":0,"joined":0,"daemon_written":0},"state":"written"}`, err E-EXP, exit 0.
  - receipt: the counts and the data root; no workspace, no operator, no time, no name of the file.
  - store: no row (the wire document's Section 7.23 says that the read "appends nothing to the Kernel's commit log"). `opr-eve` in the files: 0. The name that the command requires is kept nowhere; seat h370 filed that at e39478d2b, and it stands at this tip.
  - next morning: nothing on the data root says that a file went out. The file (M30, M31): 1,300 bytes, mode 600, first line `{"form":"eidnara-workspace-memory","version":1}`; `grep -a -c -e w-out -e opr-eve -e 2026-12 -e 05:04` over it prints 0.
- A06 `host workspace restore --workspace w-out --operator opr-fay`: out `{"state":"open"}`, err E-OPEN, exit 0.
  - store: 47 `83c360d9` eidnara-host `workspace_restore`; 48 kernel-archive actor `opr-fay` 05:04:29. `opr-fay` in the files: 1.
  - next morning (M1-w-out): OPEN-4. Nothing of opr-dee, opr-eve, opr-fay.
- A07 `host workspace erase-record --workspace w-erase --key mem_dabb12cd49c507597a2ea908d2d2f735 --operator opr-gus`: out `{"joined":[],"state":"done"}`, err E-ERASE, exit 0 (3,547 ms).
  - receipt: `done` and the data root; no key, no workspace, no operator, no time.
  - store: 49 `1c6cdd6f` eidnara-host `workspace_erase_record` 05:04:31, with one `change_event` of the kind `operator_remediation` whose payload holds `"audit":{"operator_id":"opr-gus","remediated_at":1798693471341,...}`; 51 and 52 the daemon's `erased record retirement`. `opr-gus` in the files: 1. `zqerase2` (the erased sentence's word) in the files: 0.
  - next morning (M1-w-erase): OPEN-3. That a fourth memory stood, who erased it and when: not read by `show`; the export's line counts `"erased":1` behind an archive (table 2, M6, added at 06:27 UTC).
- A08 `host workspace delete-memory --workspace w-gone --operator opr-hal`: out `{"joined":[],"state":"done"}`, err E-DEL, exit 0 (2,937 ms).
  - receipt: `done` and the data root; no workspace, no operator, no time, no count of what was taken (the same bytes as A07's line and as A09's).
  - store: 53 `4cae7582` eidnara-host `workspace_delete_memory` 05:04:36; 54 `4cae7582` eidnara-daemon/kernel-erase `deleted project's records` actor `daemon` with four `operator_remediation` events, `"operator_id":"opr-hal"`; 56, 57. `opr-hal` in the files: 4. `zqgone` in the files: 0.
  - next morning (M1-w-gone): OPEN-0, the same 53 bytes as `show --workspace w-nobody`, an id never written (M1-w-nobody); the export's line counts `"erased":4` against 0 behind an archive (table 2, M6, added at 06:27 UTC).
- A09 `host workspace delete-memory --workspace w-again --operator opr-ida`: out `{"joined":[],"state":"done"}`, err E-DEL, exit 0 (2,919 ms).
  - store: 58 `90a95d5e` eidnara-host `workspace_delete_memory` 05:04:42; 59 kernel-erase with four events, `"operator_id":"opr-ida"`; 61, 62. `opr-ida` in the files: 4.
- A10 three seeding statements for `w-again` (`anew-1` to `anew-3`), each exit 0: commits 63 to 65 `90a95d5e` plugin `portable_seed`.
  - next morning (M1-w-again): OPEN-3. That four other memories stood there and were deleted: not read.
- A11 `host workspace archive --workspace w-stnad --operator opr-jon` (the slip: `w-stand` was meant, which A01 had archived): out `{"state":"archived","at":"2026-12-31T05:04:49Z"}`, err E-ARCH, exit 0.
  - store: 66 `a1203958` eidnara-host `workspace_archive`; 67 kernel-archive actor `opr-jon` 05:04:49. `opr-jon` in the files: 1. The digest `a1203958` has no other row.
  - next morning: read by nobody who does not type the misspelling; typed (R1-w-stnad of the replay, and by the default branch's build in the first pass's check), it reads `{"memories":0,"kept_for_one_person":0,"state":"archived","operator":"opr-jon","at":...}`.
- A12 `host workspace archive --workspace any --directory $P/proj --operator opr-kim`: out `{"state":"archived","at":"2026-12-31T05:04:51Z"}`, err E-ARCH, exit 0.
  - store: 69 `e0c06f97` eidnara-host `workspace_archive`; 70 kernel-archive actor `opr-kim` 05:04:51. `opr-kim` in the files: 1.
  - next morning (M1-proj): `{"memories":4,"kept_for_one_person":0,"state":"archived","operator":"opr-kim","at":"2026-12-31T05:04:51Z","root":"$S/p/proj"}`. Act, operator and time read.
- A13 `host stop`: one JSON line with `"state":"stopped","reason":"stopped"`, exit 0. A14 `host status`: `"state":"stopped","reason":"not_running","remediation":"run_daemon_start"`, `"data_root":"$S/a"`, exit 1.
  - the daemon's log behind the stop: 3 lines, 330 bytes, the bytes that stood before the first order. The 36 seeding statements, the eleven orders and the stop added 0 bytes.

### The counts of table 1

- Eleven orders, eleven names, all exit 0. In the receipts (both streams of the eleven): the workspace's id 0 times, the operator's name 0 times, a time 5 times (the five archives), the data root 11 times, a count of what was taken 1 time (the export). Seat h357 filed the receipt at efdde66b3 (no stream named the workspace, the folder, the root or a count); since then the line names the data root, and the rest stands.
- In the files of the data root, the daemon stopped (`truth.log`, T01): opr-ann 1, opr-bob 1, opr-cyd 1, opr-dee 1, opr-eve 0, opr-fay 1, opr-gus 1, opr-hal 4, opr-ida 4, opr-jon 1, opr-kim 1, every one in `eidnara/context/kernel/kernel.sqlite`; each of the eight ids (`w-stand`, `w-back`, `w-out`, `w-erase`, `w-gone`, `w-again`, `w-stnad`, `w-near`) 0 times, since the store holds a workspace as a digest.
- In `commit_log`: 10 rows of the producer `eidnara-host` (one an order but for the export), 7 rows of `eidnara-daemon/kernel-archive` whose actor is the operator's name, and 9 `operator_remediation` events in three commits whose payload holds the operator's name. So ten of the eleven orders can be told from the store with act, name and time.
- The next morning, `show` of the ids that the second operator was told printed 2 of the eleven names (opr-ann, opr-kim) and the act and time of 2 of the eleven orders (A01, A12); of the other nine orders it printed nothing.
- The second pass on `$S/b` (`out2/acts.log`): all 13 records equal to the first pass's but for the times and the name of the data root, and the same counts in the files (`out2/truth.log`) but for opr-ida, 8 where the first pass read 4: the daemon's own table `outbox` still held a copy of the four events when that pass stopped its daemon, 14 s behind the delete where the first pass stopped 49 s behind it. The rows of `change_event` are four in both.

Records: `~/research/outside/out/acts.log`, `seed.log`, `truth.log`, `ledger.txt`, `ledger-rows-a.txt`, `out2/` for the second pass; the rig is `~/research/outside/rig/` (`host.sh`, `seed.sh`, `t.sh`, `first.sh`, `truth.sh`, `ledger.sh`, `near.sh`). Tables 2 and 3 follow in `OUTSIDE-use-the-morning-after-table-2.md` and `-3.md`.
