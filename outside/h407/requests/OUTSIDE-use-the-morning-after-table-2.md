OUTSIDE use: the morning after, table 2 of 3 (the second operator's seven questions and the lines typed for each)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h407 (use, ergonomics), host x86_64, build of the default branch at abd710e55c, as table 1 (`OUTSIDE-use-the-morning-after-table-1.md`) states it; the key of the recurring lines is there (E-READ, E-ARCH, E-OPEN, E-ERASE, E-DEL, OPEN-n). The second operator has a new shell, the README and `docs/portable-contract.md`, and of yesterday the ids that a colleague remembers: `w-stand`, `w-back`, `w-out`, `w-erase`, `w-gone`, `w-again`, the neighbour `w-near`, the two project folders. Nobody remembers `w-stnad`. Records of `morning.log`, first pass; the second pass on `$S/b` printed the same bytes in every record that both passes hold, but for the times, the name of the data root and the commit number in `search status`.

- M00 `host start < /dev/null`: one JSON line, `"state":"running","reason":"started"`, exit 0 (the README: once a build has been started under a data root, `host start` there takes no argument).

### Q1. Which workspaces does this data root hold?

- M01 `host workspace`: err `eidnara-host: workspace takes erase-record --workspace <id> [--directory <dir>] --key <key> --operator <id> [--principal <name>], delete-memory --workspace <id> [--directory <dir>] --operator <id>, show --workspace <id> [--directory <dir>], archive --workspace <id> [--directory <dir>] --operator <id>, restore --workspace <id> [--directory <dir>] --operator <id>, or export --workspace <id> [--directory <dir>] --operator <id> --to <file>` and the 44 lines of usage; exit 2.
- M02 `host workspace list`: the same 45 lines; exit 2.
- M03 `host workspace show`: err `eidnara-host: workspace show requires --workspace` and the usage; exit 2.
- M04 `host workspace show --all`: err `eidnara-host: unknown workspace argument` and the usage; exit 2.
- M05 `host --help 2>&1 | grep -c -i -E 'list|workspaces'; host --help 2>&1 | wc -l`: out `0` and `44`; exit 0.
- M06 `host status`: one JSON line, `"state":"running","reason":"healthy"`, `"data_root":"$S/a"`; no workspace; exit 0.
- M07 `ls $D $D/eidnara $D/eidnara/context $D/eidnara/context/kernel`: `eidnara`; `context harness-closures lifecycle model_execution portable-seeding.marker run sqlite-tmp`; `98cd9ba2453a56b5.lease kernel store.db store.db-shm store.db-wal`; `acknowledged-commits artifacts kernel.sqlite kernel.sqlite-shm kernel.sqlite-wal leases purge-intent.jsonl`. No name of a workspace.
- M08 `grep -r -l -a -e w-stand -e w-back -e w-out -e w-erase -e w-gone -e w-again -e w-near -e w-stnad $D --exclude-dir=lifecycle | wc -l`: out `0`.

Answer: 0 of 8 lines list a workspace. The store names eleven digests (table 3).

### Q2. What state is each in? Q3 to Q5. What was done to it, under which `--operator`, when?

Each line is `host workspace show --workspace <id>`, err E-READ, exit 0.

- M1-w-stand: `{"memories":4,"kept_for_one_person":0,"state":"archived","operator":"opr-ann","at":"2026-12-31T05:04:18Z"}`. State, act, name and time read.
- M1-w-back: OPEN-4. Yesterday: archived by opr-bob 05:04:20, restored by opr-cyd 05:04:22. Read: the state.
- M1-w-out: OPEN-4. Yesterday: archived by opr-dee, written to a file by opr-eve, restored by opr-fay. Read: the state.
- M1-w-erase: OPEN-3. Yesterday: one of four memories erased by opr-gus 05:04:31. Read: the state and a count that does not say what it was.
- M1-w-gone: OPEN-0. Yesterday: four memories deleted by opr-hal 05:04:36. Read: what an id never written reads.
- M1-w-again: OPEN-3. Yesterday: four memories deleted by opr-ida 05:04:42, three new ones written. Read: the state and the count.
- M1-w-near: OPEN-5. Nothing was ordered on it.
- M1-w-nobody (an id never written, the control): OPEN-0, byte for byte the line of `w-gone`.
- M1-proj `host workspace show --workspace any --directory $P/proj`: `{"memories":4,"kept_for_one_person":0,"state":"archived","operator":"opr-kim","at":"2026-12-31T05:04:51Z","root":"$S/p/proj"}`.
- M1-pnear `... --directory $P/pnear`: `{"memories":3,"kept_for_one_person":0,"state":"open","root":"$S/p/pnear"}`.
- M1-w-stnad (typed by the seat, not by the second operator, who has no way to the id): `{"memories":0,"kept_for_one_person":0,"state":"archived","operator":"opr-jon","at":"2026-12-31T05:04:49Z"}`.

The other places that the documents name:

- M20 `wc -lc < $D/.eidnara-coordination/eidnara.log; grep -c -i -E 'archiv|restor|eras|delet|export|opr-|workspace' $D/.eidnara-coordination/eidnara.log`: out `6 660` and `0`.
- M21 `cat` of that log: three lines a start, `daemon: the user's configuration file $S/cfg-a/eidnara/eidnara.jsonc is absent and leaves memory on`, `daemon: memory_reviewer activation gate closed: no activation record`, `daemon: search lifecycle admission closed: runtime-manifest.json is absent`, at 05:03:04 and at 05:06:58.
- M22 `host search status`: `{"admission":{"reason":"no_manifest","state":"refused"},"kind":"status","progress":{"blocked":"admission closed: runtime-manifest.json is absent","checkpoint":null,"lag_commits":null,"rebuilds":{"completed":0,"recorded":0,"renewed":0},"tip":72},"record":{"state":"absent"}}`. Its `tip` is the number of the newest commit, 72, and counts for the whole data root.
- M23 `host workspace show --workspace w-back --history`: `eidnara-host: unknown workspace argument` and the usage, 45 lines.
- M24 `host workspace show --workspace w-back --operator opr-zed`: `eidnara-host: unknown workspace argument: --operator` and the usage, 45 lines (M24b).

Answers. Q2: the state of each id that is asked for, 10 of 10 looks. Q3: an archive that stands (2 of the 11 orders; a third for the misspelled id). Q4: 2 of the 11 names. Q5: 2 of the 11 times. For an archive that a restore ended, a restore and an export: 0 lines on any surface. For an erase and a delete: 0 lines of `show`, of the log and of the status; the one way round is the export's count, typed once at 06:26 UTC behind the first form of this table (M6-*): `archive`, `export --to $X/probe-<id>.mem` and `restore` of each id, under the name `opr-zed`. `w-gone`: `{"records":0,"revisions":0,"retired":0,"kept_for_one_person":0,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":4,"joined":0,"daemon_written":0},"state":"written"}`; `w-nobody`: the same with `"erased":0`; `w-erase`: `"records":3,"revisions":3` and `"erased":1`; `w-again`: `"records":0` and `"erased":7`. So the count of erased texts can be read, with no act, no name and no time, at the price of three lines that take the workspace out of use meanwhile and write a file.

### A host's look through the gateway (`finds.log`)

One `eidnara-host gateway` each, a Bind of version 1 and a Find for `harbor` (a word of every seeded sentence), on the first data root:

- `w-stand` (archived, 4 memories kept), `w-gone` (deleted) and `w-nobody` (never written): the same answer, `{"request_id":"f-1","results":[],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}`. The Bind answers of the four are equal but for the handle and the id.
- `w-near`: five results (`mem_e1767fb5...`, `mem_ca2ddea2...`, `mem_66b76e02...`, `mem_fa4810cd...`, `mem_20c83906...`), each `"label":"inferred"`.

So a host reads an archived workspace, a deleted one and one never written alike, as the contract has it for a workspace served as with memory off; the operator's `show` is the one look that tells an archive.

### The installed product's own command (`cli.log`)

The README's Install block behind its build steps, into a directory of the seat's own, then `eidnara` with the first data root in `XDG_DATA_HOME`:

- C-help `eidnara --help`: eleven commands (`setup`, `doctor`, `daemon start`, `daemon stop`, `daemon restart`, `daemon status`, `daemon doctor`, `review list`, `review show`, `review outcome`, `review status`); the words `workspace`, `archive`, `delete` and `operator` stand in it 0 times. Exit 0.
- C-workspace `eidnara workspace`: err `Unknown command: workspace`, the help on standard output, exit 1. C-projects `eidnara projects`: err `Unknown command: projects`, exit 1 (the branch of ticket #2212 is not on the default branch).
- C-status `eidnara daemon status`: `Daemon status: unknown (native_probe_unavailable)`, `Data root: $S/a`, "This build of Eidnara has not started or stopped a daemon here yet, so it cannot tell whether one runs. [...]", exit 1; as the README says of a root that the installed product has not started. It names no workspace.
- C-doctor `eidnara doctor`: err "No supported harness was detected on PATH (opencode, pi), and with no terminal nobody can say which one to diagnose. Nothing was done. [...]", exit 1.

So every line of a workspace's life and its one look are lines of `eidnara-host`, which the install puts at `node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host` and on no `PATH`; the command that the install does put on the `PATH` has no word for them.

### Q6. Was the neighbour touched?

- What the operator can read: M1-w-near OPEN-5 and M1-pnear with 3, each the same as before the first order (`near.log`, N00). Neither line has a time or a number that moves with a write, so the same line would stand behind an erase and a new memory.
- What the seat read beside it: the lines of a text dump of the Kernel store that hold a neighbour's marked word or one of its eight object ids, 32 lines with the SHA-256 `8850bff0b9048d07` at 17 of 17 looks of the first pass (before the first order, behind each of A01 to A12, around the second operator's own orders). In the second pass 9 looks read 40 lines and 8 looks read 32: the 8 lines that left are the neighbours' own rows of the table `outbox`, which the daemon's own work takes about 28 s behind the write; a control with no order at all (`$S/c`, 25 looks, `out3/near.log`) loses the same 8 lines between its looks at 25 s and at 28 s behind the last seeding statement. The second pass's first look came at once behind the seeding statements, the first pass's 37 s behind them.
- What the store could say: under the digest of `w-near` (`a82cc52f`) the newest row of `commit_log` was its fifth seeding statement of 05:03:21 until the second operator's own `restore` of it (M47, table 3); under that of `pnear` (`032dfca6`) the third seeding statement of 05:03:21 is the newest row to the end.

### Q7. Which workspace does the file that an export left belong to?

- M30 `ls -l $X`: `-rw-------. 1 1300 Dec 31 05:04 w-out.mem`. The name is the first operator's choice; the time of the file is the one trace of when.
- M31 `head -c 300 $X/w-out.mem`: `{"form":"eidnara-workspace-memory","version":1}` and the first memory, `{"object_id":"mem_b59b404961ca1e2c41844b57e3c1a701","decision_id":"dec_b59b404961ca1e2c41844b57e3c1a701","revision":1,"lineage":"eidnara_memory","source_kind":"assistant","category":"FACT","sensitivity":"normal","summary":"zqout1 the harbor of out open...`; `grep -a -c -e w-out -e opr-eve -e 2026-12 -e 05:04 $X/w-out.mem`: `0`; `1300 bytes, mode 600`.

Answer: the file names no workspace, no operator and no time (seat h370's finding `the-file-names-no-workspace` at e39478d2b; the same at this tip), and the data root keeps no row of the export. So for the one act of O2.6's "transferred" that the default branch has, the second operator can say neither that it happened nor to which workspace's memory.

Records: `~/research/outside/out/morning.log` (M00 to M31, M1-*), `near.log`, `out2/` and `out3/` for the second pass and the control. Table 3 has the second operator's own orders, the store's rows by digest, the replay with the prototype, the counts by class, the cases in which O2.6 was not met and the sentences of the documents against the runs.
