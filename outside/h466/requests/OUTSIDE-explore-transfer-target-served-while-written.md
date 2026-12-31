OUTSIDE explore: the target of a transfer is served while it is written, a line at a time; staged under its archive it is served whole or not at all

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h466 (explore, fields), for the source's statement O2.6 and in it the word "transferred". Host x86_64 (`uname -m`), 96 cores, xfs on one NVMe device. Default branch at `77cc66a206`, release build, `eidnara-host` with sha256 `30193aca…` (the tip's build); the prototype's build is of commit `046260bd91` on `eid-outside/eid-1/outside-h466-fields`, sha256 `822f9c03…`. Two data roots of my own with a daemon each, and a third for the prototype; no harness, no model. The rig and every record named below stand under `outside/h466/` on the branch and under `~/research/outside/h466/`.

**What I saw.** The tip writes the file of a hand-over (`workspace export`, behind an archive that fences the source) and has no command that reads it. #2304, ready and not begun, words that command's write: "Each line becomes one `kernel.commit` of one operation that stands, sent as a seeded statement is sent ... an insert for a record's first line, a supersede of the replaced id for a correction, and a retirement behind the line of a retired head", into a workspace that bindings are served from meanwhile, and it names two answers at which "the import stops and says how many lines are stored and at which it stopped". The file's order is "the order of the commits that created them" (`crates/portable-gateway/src/memory_file.rs`, the module's first lines). So behind each line the target holds an earlier state of the source, and its readers are served it: a rule that the user corrected or retired before the hand-over reads as live in the target until its later line arrives, and for good where the hand-over ends early. I built no import. I sent the lines of a real export's file into a second data root with the tip's own seeding statements (put, correct, retire: the commit that #2304 names), in the file's order, and asked a bound gateway behind every statement.

**The run, at the tip.** Source: data root `a`, workspace `w-src-1`, 40 records by 63 seeding statements with 16 corrections and 7 retirements in a drawn order (`rig/gen.ts 40 466`); a gateway bound to it was served 33 records, one text each. Then:

```
$ eidnara-host workspace archive --workspace w-src-1 --operator op-h466
{"state":"archived","at":"2026-12-31T18:12:25Z"}
$ eidnara-host workspace export --workspace w-src-1 --operator op-h466 --to …/run1/source.mem
{"records":40,"revisions":56,"retired":7,"kept_for_one_person":0,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":0,"joined":0,"daemon_written":0},"state":"written"}
```

Target: data root `b`, workspace `w-dst-1`, written by `rig/replay.ts` (63 statements: 40 puts, 16 corrections, 7 retirements, in the file's order; 0.88, 0.90 and 0.89 s in three runs). Behind each statement a version 1 binding of `w-dst-1` was asked a Find for each of the 40 records' markers and a Read of each result, and each text was laid beside what the source served for that record before its archive.

- At 55 of 63 cuts the target served at least one text that the source no longer served; at most 6 of 40 records at one cut. Three runs gave the same count at every cut.
- Behind the last statement the target served the source's 33 texts and nothing else.
- With each record's lines sent together (`--order record`, a record at the place of its first line), 23 of 63 cuts served one such text each.

The table, a cut a line. Columns: the statement just sent; records served with the source's text; served with a text that the source had corrected since; served though the source had retired the record; not yet served. Left the file's order, right each record's lines together.

```
 0 none 0 0 0 33     | none 0 0 0 33         32 retire 19 0 0 14  | retire 19 0 0 14
 1 put 1 0 0 32      | put 1 0 0 32          33 put 19 0 1 14     | put 19 0 1 14
 2 put 2 0 0 31      | put 2 0 0 31          34 retire 19 0 0 14  | retire 19 0 0 14
 3 put 2 0 1 31      | put 2 0 1 31          35 put 19 1 0 13     | put 19 1 0 13
 4 retire 2 0 0 31   | retire 2 0 0 31       36 put 19 2 0 12     | correct 19 1 0 13
 5 put 3 0 0 30      | put 3 0 0 30          37 put 19 3 0 11     | correct 20 0 0 13
 6 put 3 1 0 29      | put 3 1 0 29          38 put 20 3 0 10     | put 20 1 0 12
 7 put 3 2 0 28      | correct 4 0 0 29      39 put 20 4 0 9      | correct 20 1 0 12
 8 put 4 2 0 27      | put 4 1 0 28          40 put 21 4 0 8      | correct 21 0 0 12
 9 put 4 2 1 27      | correct 5 0 0 28      41 put 21 5 0 7      | put 21 1 0 11
10 retire 4 2 0 27   | put 6 0 0 27          42 put 21 5 1 7      | correct 22 0 0 11
11 put 4 3 0 26      | put 6 0 1 27          43 retire 21 5 0 7   | put 23 0 0 10
12 put 5 3 0 25      | retire 6 0 0 27       44 put 21 5 1 7      | put 23 1 0 9
13 put 6 3 0 24      | put 6 1 0 26          45 retire 21 5 0 7   | correct 24 0 0 9
14 put 6 4 0 23      | correct 7 0 0 26      46 correct 21 5 0 7  | put 25 0 0 8
15 put 6 4 1 23      | put 8 0 0 25          47 correct 22 4 0 7  | put 25 1 0 7
16 retire 6 4 0 23   | put 9 0 0 24          48 put 23 4 0 6      | correct 26 0 0 7
17 put 7 4 0 22      | put 9 1 0 23          49 put 23 5 0 5      | put 26 0 1 7
18 put 7 5 0 21      | correct 10 0 0 23     50 correct 24 4 0 5  | retire 26 0 0 7
19 put 8 5 0 20      | put 10 0 1 23         51 put 25 4 0 4      | put 26 0 1 7
20 put 9 5 0 19      | retire 10 0 0 23      52 put 25 5 0 3      | retire 26 0 0 7
21 correct 10 4 0 19 | put 11 0 0 22         53 correct 26 4 0 3  | put 27 0 0 6
22 correct 11 3 0 19 | put 11 1 0 21         54 put 27 4 0 2      | put 27 1 0 5
23 put 12 3 0 18     | correct 12 0 0 21     55 put 28 4 0 1      | correct 28 0 0 5
24 correct 13 2 0 18 | put 13 0 0 20         56 put 28 5 0 0      | put 29 0 0 4
25 put 14 2 0 17     | put 14 0 0 19         57 correct 28 5 0 0  | put 29 1 0 3
26 put 15 2 0 16     | put 15 0 0 18         58 correct 28 5 0 0  | correct 30 0 0 3
27 correct 16 1 0 16 | put 16 0 0 17         59 correct 29 4 0 0  | put 31 0 0 2
28 put 17 1 0 15     | put 17 0 0 16         60 correct 30 3 0 0  | put 32 0 0 1
29 put 18 1 0 14     | put 18 0 0 15         61 correct 31 2 0 0  | put 32 1 0 0
30 correct 19 0 0 14 | put 19 0 0 14         62 correct 32 1 0 0  | correct 32 1 0 0
31 put 19 0 1 14     | put 19 0 1 14         63 correct 33 0 0 0  | correct 33 0 0 0
```

**A cut, word for word** (`rig/cut.ts b w-dst-1cut <file> 42 …`: the first 42 of the 63 statements, then nothing more, as an import that was ended or stopped). The source served rule 8 as "rq00008x wording 1 of rule 8: the harbor closes at 9" at revision 2. The target says:

```
$ eidnara-host workspace show --workspace w-dst-1cut   (behind 42 of 63 statements)
{"memories":27,"kept_for_one_person":0,"state":"open"}
eidnara-host workspace: read; nothing was written; data root: /data/tsw/tmp/h466.Y7dddt/b
find "rq00008x" -> {"request_id":"f-2","results":[{"source":"memory","key":"mem_2129778f84bbea1662e97e7e75534022","revision":1,"label":"inferred"}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}
read -> {"request_id":"r-3","outcome":"content","revision":1,"content":{"category":"FACT","summary":"rq00008x wording 0 of rule 8: the harbor opens at 8","rationale":""},"provenance":{"source_kind":"assistant","lineage":"eidnara_memory","label":"inferred","scope":"workspace"}}
```

and behind 3 of 63 statements it serves rule 15, which the source had retired: `read -> {"request_id":"r-2","outcome":"content","revision":1,"content":{"category":"FACT","summary":"rq00015x wording 0 of rule 15: the lighthouse opens at 15","rationale":""},…}`. No member of an answer and no word of `workspace show` says that the workspace is half-written: the Find reads `complete` and `current`, and the state reads `open`.

**At the export's bound.** Source `w-src-2`: 5,300 records by 8,722 seeding statements (2,614 corrections, 808 retirements; `rig/gen.ts 5300 4662`; 135.68 s), 4,492 served; the export wrote `{"records":5300,"revisions":7914,"retired":808,…,"state":"written"}` (one export carries 8,192 revisions at most). The replay into `w-dst-2` of root `b` took 136.3 s for its 8,722 statements on the tip's path of one process a statement (64 a second). At 24 cuts a sample of 400 records was asked (340 of them served by the source). Columns: cut; seconds of statements so far; served with the source's text; served though corrected since; served though retired since; not yet served.

```
   0   0.0    0  0 0 340      2907  43.1  80 58 5 202      5815  88.3 193 66 4  81
 363   4.9    9 11 0 320      3271  48.7  91 57 6 192      6178  94.0 202 66 4  72
 727  10.3   14 21 1 305      3634  54.3 109 54 7 177      6542 100.5 224 63 4  53
1090  15.7   24 22 1 294      3998  60.4 121 57 9 162      6905 106.9 245 57 4  38
1454  21.1   33 30 1 277      4361  66.0 133 63 9 144      7268 112.6 265 51 3  24
1817  26.6   47 33 3 260      4724  71.4 146 63 8 131      7632 118.2 282 48 2  10
2181  32.1   52 43 3 245      5088  76.5 161 64 7 115      7995 123.7 298 42 1   0
2544  37.6   59 53 5 228      5451  82.7 173 69 6  98      8359 130.3 323 17 1   0
                                                           8722 136.3 340  0 0   0
```

At 23 of 24 cuts the target served a text that the source no longer served; from 37.6 s to 106.9 s, 58 to 75 of the 400 sampled records (15 to 19 in 100) were served so. An import that holds one route would send its lines faster than one process a statement does; the cuts stay the same, and so does what a stopped import leaves.

**The neighbour stayed as it was.** `w-nb-1`, 50 records in the target's data root, was bound through a gateway of its own for the whole replay. Its 50 markers' Finds and Reads were equal to before at each of 9 checks in the 40-record run and 5 in the bound's run; `workspace show` read `{"memories":50,"kept_for_one_person":0,"state":"open"}` before and behind; one Find with its Read took 1.37 to 2.82 ms during the 63 statements (2.82 ms ahead of the first) and 1.65 to 3.51 ms during the 8,722 (2.11 ms ahead). So these runs show for O2.6 in its own words: writing a transfer's target did not touch the other workspace's answers. (A version 1 binding; seat h435 measured what a version 2 Find pays for another workspace's rows.) What the runs show against it is the transferred workspace itself, which is served states that its source never handed over.

**The way back from a cut closes the road for the file.** The one command that takes a half-written target away is `workspace delete-memory`, and behind it the same statements are refused (the target `w-dst-1cut3`, which held 3 of the 63 statements):

```
$ eidnara-host workspace delete-memory --workspace w-dst-1cut3 --operator op-h466
{"joined":[],"state":"done"}
$ eidnara-host workspace show --workspace w-dst-1cut3
{"memories":0,"kept_for_one_person":0,"state":"open"}
$ (the same first statement, sent again)
eidnara-host gateway: seeding rejected (invalid: operation_key_reused); nothing was written
```

#2304 makes each line's operation key from the line's id and says of a memory erased in the target that it "answers `operation_key_reused` and stays erased". So a target that was deleted to undo a cut import cannot take that file again under that data root, and until it is deleted it is served as the cut left it.

**Where it stands.** #2304, Scope, "The write" and "A limit" (the order of the lines, one commit a line, the two stops); `crates/portable-gateway/src/memory_file.rs` (the file's order); `crates/portable-gateway/src/seed.rs`, `seed_on` (one route and one `kernel.commit` a statement); `crates/daemon/src/kernel_routes/commit.rs`, `run` and `apply` (a commit of decisions stands for every binding of the project at once). No sentence of the README or of `docs/portable-contract.md` is contradicted by a run of mine: the reading command is not built, and the README says so ("the command that reads one into another data root is not in it yet"). The sentence that the runs speak to is #2304's Outcome, "stores each record of the file under its key with every revision", which says nothing of what a reader of the target is given before the last line, or behind a stop.

**The idea, from another field.** A database does not serve the target of a restore before it is whole. A database under restore takes no reader until its recovery has ended; a standby answers queries only once its replay has reached a consistent point; a bulk load is one transaction, or an ingest of finished files; and a file is written beside its name and linked in whole, which is how `workspace export` itself places its file (`crates/portable-gateway/src/export.rs`, `place`). The reason is the one above: every prefix of a replayed log is a past. Eidnara already has the state "kept, and served to nobody": the archive. The README says "An id under which nothing is stored is archived as well", a binding of an archived workspace is served as with memory off, also one made before the archive, and `workspace restore` ends that in one step, the daemon's own commit of the state. One rule stands in the way: an archived workspace refuses every write but the operator's three orders.

**The prototype** is that rule, opened for one case (commit `046260bd91` on `eid-outside/eid-1/outside-h466-fields`; 112 production lines added and 9 removed in four files, one test, one paragraph of the wire document; no new operation, table, column, file or state; a second commit, `4d8407949d`, extends the test to a record kept for one person). A `kernel.commit` that carries the member `under_archive`, the operator's id, and holds decisions alone is taken only while the project is archived. It makes the project's scope where the store holds none, is served to nobody while the archive stands, and is served whole behind the restore. An open project refuses it with `admission_policy`, at the request and again inside the commit's transaction, so a restore that comes between the two leaves nothing half-written where readers are served. The seeding statement carries the member through. The walk of a hand-over's target is then: `workspace archive` of the target id, the staged statements, a look at the still archived target, `workspace restore`.

| The same file, the same cuts | the file's order, open target (tip) | a record's lines together, open target (tip) | staged under the archive (prototype) |
| --- | --- | --- | --- |
| 40 records: cuts of 63 that served a text the source no longer served | 55 (same in 3 runs) | 23 | 0 |
| most such records at one cut | 6 of 40 | 1 of 40 | 0 |
| the bound, 400 records sampled: cuts of 24 that served such a text | 23 | 1 (the sample holds 400 of 5,300 records; 3,422 of the 8,722 statements stand inside a record's lines, as 23 of 63 do in the small file) | 0 |
| most such records at one cut | 75 of 400 | 1 of 400 | 0 |
| served behind the last statement | the source's 33 of 33 (340 of 340) | 33 of 33 | nothing, then the source's 33 of 33 (340 of 340) behind the restore |
| the step that makes it served | each statement | each statement | `workspace restore`: one command, 13.8 to 15.5 ms in four runs, 21.6 ms at the bound |
| the neighbour's 50 answers and `show` | equal | equal | equal |

Three things the staged form gave beside the zeros, each run:

- The target can be checked before anyone is served. `workspace export` of the still archived target wrote 56 lines (7,914 at the bound) that equal the source's file line for line, in the file's order, apart from the ids, which my seeding stand-in cannot keep (`target_exported_ahead_of_the_restore` in each run's line: `"equal_in_order":true`). An import that keeps keys would give the two files one `sha256` in their last lines: a check of the whole hand-over by two commands, ahead of the restore.
- A cut is visible to the operator and to nobody else. Behind 30 of 63 staged statements: `{"memories":19,"kept_for_one_person":0,"state":"archived","operator":"op-h466","at":"2026-12-31T18:29:15Z"}`, and each Find answered `"results":[]`. The whole file sent again behind that cut stored nothing twice (56 lines in the export) and the restore served the 33.
- The whole file sent a second time into a target that had been restored, behind a new archive, stored nothing twice (56 lines) and left 33 served.

**What I would change.** (1) Let #2304 write its target under the target's archive: the import refuses an open target, or archives it and says so; it sends its lines staged; it prints the count and tells the operator to run `workspace restore`, or restores as its last step. The read ahead that #2304 already makes through the export's read then also serves as the check before the restore. (2) If the staged form is not taken: send each record's lines together, which cuts the cuts that serve a wrong text from 55 to 23 of 63 and the records from 6 to 1, at the price of #2304's test 1, which expects the file's order in the target's export; and say in the README that no host binds the target until the import has printed its last line. (3) Either way, the line that an import prints at a stop should say that the target is served as it stands.

**What staging costs in time: nothing that these runs can see.** The bound's 8,722 statements, sent with no cut on a host that ran nothing else of mine, tip and staged in turn, each pair on stores of equal size: 154.12 s at the tip against 153.98 s staged, then 156.15 s against 155.96 s on the stores that held the first pair's records (`runs/run2/timing.log`). The two rounds of one build differ by 1.3 in 100, the two builds within a round by 0.1 in 100. The same statements took 135.7 s (the source), 136.3 s (the tip, the file's order), 138.3 s (the tip, a record's lines together) and 143.8 s (staged, the first build) in runs beside which other work of mine used the host, the third of them on the store that already held both timing rounds; so the rounds on the idle host were the slower ones, by up to 15 in 100, and I did not find why (one short process a statement on idle cores is my guess, untested). The comparison that I rest on is the one within a round.

**The price and the limits.** A target that already holds memory is out of use for the time of a staged import (136 to 156 s at the bound on this host's path of one process a statement; an empty target loses nothing). A staged statement sent again behind the restore is refused with `admission_policy`, so a second run archives first; I took that as the rule's meaning and did not soften it. The stand-in keeps no key and no revision of the source's ids and sends no `own` or `author`; it shows what the tip's write path serves at each cut and is no test of #2304's code. One host, version 1 bindings, unmapped workspaces, no harness session: what a Pi or OpenCode session's block holds at a cut is not run. The bound's staged run with its 24 cuts used the prototype's first build (sha256 `5e47e08b…`, the commit's source before `cargo fmt` and before one boxed variant); the 40-record runs and the timing were made again with the commit's build. Checks at `046260bd91`: `cargo fmt --all -- --check`, `cargo clippy -p daemon -p portable-gateway --all-targets --all-features --locked -- -D warnings`, `scripts/forbid-comment-markers.sh` (each exit 0); `cargo nextest run --profile ci --all-features --locked` for `-p portable-gateway` (45 passed), `-p daemon --test workspace_lifecycle` (230 passed) and `-p daemon --test portable_gateway` (383 passed). Not run: the rest of the workspace's tests, the TypeScript checks, and `bun scripts/check-doc-anchors.ts`, whose citations into the three changed source files the prototype does not move.

**Added 18:55 UTC: a record kept for one person, and two wrong builds.** A hand-over carries records that one person alone reads (#2304's `--principal`), so I ran the staged form for one (`rig/who.ts`, version 2 bindings, the prototype's build of `046260bd91`): behind `workspace archive --workspace w-own`, a staged statement with `"author":"alice","own":true` as the first write of the workspace and a staged shared one were stored (`{"memories":2,"kept_for_one_person":1,"state":"archived",…}`); under the archive `alice` and `bob` each found `[]`; behind the restore `alice` found both texts and `bob` the shared one alone (`runs/run1/staged-own.txt`). The branch's second commit, `4d8407949d`, holds that case in the test. Two wrong builds, each one edit of `commit.rs` that was taken back again, fail the test (`runs/mutants.log`): a build that takes a staged commit in an open project ("an open workspace takes no staged statement": the statement was stored), and a build that makes the workspace's scope alone (the person's own statement answered `seeding outcome unknown (unavailable: store_busy)`).
