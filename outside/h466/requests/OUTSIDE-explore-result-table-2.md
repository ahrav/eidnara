OUTSIDE explore: result table (part 2: the acts around a staged target, the times, the checks)

## What I need

Nothing. This is the second part of the result table of an outside seat's bet, for the lead. Part 1 is `OUTSIDE-explore-result-table`.

## What I have

Seat h466 (explore, fields), O2.6, the word "transferred". Builds, roots and files as in part 1. Each row names the record that holds its command and output, under `outside/h466/runs/` on `eid-outside/eid-1/outside-h466-fields`.

**Table C: the acts around a target, tip against staged.**

| the act | open target, the tip's write path | staged under the archive, the prototype | record |
| --- | --- | --- | --- |
| a cut at 42 of 63 statements, then nothing more | `workspace show`: `{"memories":27,"kept_for_one_person":0,"state":"open"}`; a Find for rule 8 answers revision 1 and a Read gives "wording 0 of rule 8", which the source had corrected; the Find's source reads `"outcome":"complete","freshness":"current"` | not run at 42; at 30 of 63: `{"memories":19,…,"state":"archived","operator":"op-h466","at":…}`, each Find `"results":[]` | `run1/cut-42.txt`, `run1/staged-cut-30.txt` |
| a cut at 3 of 63 | a Read gives rule 15, which the source had retired | as above | `run1/cut-3.txt` |
| the whole file sent again behind a cut | not run | no refusal; the still archived target's export holds 56 lines, the source's in their order; the restore serves 33 of 33 | `run1/staged-cut-then-whole/` |
| the whole file sent a second time | not run (a seeding statement sent again replays, as the README says) | behind a new archive: no refusal, 56 lines, 33 of 33 behind the restore | `run1/staged-again/` |
| the cut target taken away with `workspace delete-memory`, and the same statement sent again | `{"joined":[],"state":"done"}`, then `seeding rejected (invalid: operation_key_reused); nothing was written` | not run: the delete and its receipts are the tip's | `run1/cut-3-deleted-and-sent-again.txt` |
| the daemon ended with SIGKILL 20 s into the bound's replay | not run (a kill is a cut: table B says what a cut serves) | statement 1,314 refused with `daemon_unreachable`; behind `start`: `{"memories":978,…,"state":"archived",…}`, eight Finds `[]`; the whole file again: no refusal, 7,914 lines in the source's order, restore 21.7 ms, 340 of 340 | `run2/staged-kill/`, `run2/staged-kill-then-whole/` |
| the target exported ahead of anyone being served | cannot be: the export needs the archive, and the target was served from its first line | 56 of 56 lines equal the source's file in its order, four runs; 7,914 of 7,914, two runs (apart from the ids, which the stand-in cannot keep) | `target_exported_ahead_of_the_restore` in each staged run's line |
| the step that makes the target served | each statement | `workspace restore`: 13.8, 14.9, 15.4 and 15.5 ms for 33 served records; 21.6 and 21.7 ms for 4,492; 17 ms each for five targets of 8,192 | the runs' `table.jsonl`, `onroute-runs.log`, `onroute-staged.log` |
| a record kept for one person | not run | staged as the first write of the workspace; under the archive `alice` and `bob` find `[]`; behind the restore `alice` finds her own and the shared text, `bob` the shared one | `run1/staged-own.txt` |
| a project that a directory names | not run | archived with `--directory`, a staged statement with the directory, `[]` under the archive, the text behind the restore | `run1/staged-mapped.txt` |
| a staged statement into an open workspace | (the tip knows no such member) | `seeding rejected (invalid: admission_policy); nothing was written`, exit 1 | the first lines of my finding's part 2; the test of `046260bd91` |
| an unstaged statement into an archived workspace | `seeding rejected (invalid: admission_policy); nothing was written` | the same | the README's sentence; the tip's test `a_write_under_an_archive_is_refused_and_an_erase_passes` |
| the file's own keys kept (the probe `handover`: #2304's operations over one held route) | the bound's 8,722 commits of one line in 80.5 s; the target's export, behind an archive, equals the source's file in every byte | 63 commits of one line under the archive; the still archived target's export equals the source's file in every byte (`cmp` equal, both last lines `{"lines":56,"sha256":"804f2b40…"}`); behind the restore the source's own keys and revisions are served | `keyed/e1.txt`, `keyed/e1-restored.txt`, `keyed/keyed-bound.log` |
| #2304's own stop: another workspace of the data root holds one id of the file | `"stopped":{"at_line":22,…,"reason":"already_exists"}`, 21 lines stand; `{"memories":15,…,"state":"open"}`; a binding is served 13 records as the source served them, 2 with a text corrected since, 18 not yet | not run in the middle of a file; under the archive those lines would stand unserved | `keyed/e3.txt` |
| the keyed lines in commits of up to 256 operations | not run | 814 commits in 14.2 s for the bound (28.3 s on a root with some 17,000 earlier commits); the target's export holds the source's lines in another order, equal as sorted lines; a commit that creates a row and ends it is refused whole with `already_exists` | `keyed/keyed-bound.log`, `keyed/e2.txt`, `keyed/e2b.txt`, `keyed/e2b-sets.txt` |

**Table D: the export, at its bound.** `eidnara-host workspace export --workspace w-src-2 --operator op-h466 --to <file>` on the archived source of 7,914 revisions: 0.21, 0.20 and 0.20 s; the three files and the first export are equal in every byte (sha256 `bdbc551b…`; the last line of each `{"lines":7914,"sha256":"29987904…"}`). So the look at a staged target ahead of its restore costs 0.2 s at the bound.

**Table E: the seconds of the statements, one process a statement (`eidnara-host gateway --seed`).**

| the file | the tip | staged |
| --- | --- | --- |
| 40 records, 63 statements | 0.88, 0.90, 0.89 (the file's order); 0.87 (a record's lines together) | 0.82 and 0.86 (the first build); 0.83, 0.75, 0.89 (`046260bd91`) |
| the bound, 8,722 statements, in turn on a host that ran nothing else of mine | 154.12, then 156.15 | 153.98, then 155.96 |
| the bound, beside other work of mine on the host | 135.68 (the source), 136.30 (the file's order), 138.27 (a record's lines together) | 143.78 (the first build), 133.38 (behind the kill) |

Within a round the two builds differ by 0.1 in 100. The rounds on the idle host were the slower ones by up to 15 in 100, and I did not find why.

**Table F: one held route, and a neighbour that writes.** These tables stand whole in `OUTSIDE-explore-one-commit-a-line`. Their heads: the bound's 8,192 lines over one held route took 52.6 to 151.3 s at one line a commit (six runs, four daemons) and 0.74 to 0.88 s at 256 lines a commit (six runs, three daemons; 4.9 and 10.3 s on one daemon that had just taken some 8,700 and 17,400 single commits); for 1,024 lines the daemon made 2,318 `fsync` and 221,170 `pwrite64` calls at one line a commit against 9 and 5,982 at 256; a neighbour workspace's writes had a median of 14.2 ms alone, 43.3 ms beside the single-line import for its 83.8 s (148 of 510 over 100 ms, the longest 1,247 ms) and 14.6 ms beside the import of 256 lines a commit (none over 43.5 ms).

With the file's own lines and keys, a neighbour that writes and reads every 100 ms, each form on a daemon and a store of its own (the last table of `OUTSIDE-explore-one-commit-a-line`):

| the import of the bound's file | commits | seconds | the neighbour's writes meanwhile (alone: median 12.8 to 14.3 ms, none over 100 ms) | behind the import |
| --- | --- | --- | --- | --- |
| tip, one commit a line, open target | 8,722 | 90.2 | median 45.3 ms, 191 of 791 over 100 ms | as before at once |
| tip, at most 256 a commit, the file's order, open target | 814 | 13.1 | median 35.3 ms, 24 of 116 over 100 ms | slow for 45 s more (114 of 396 over 100 ms) |
| staged, at most 256 a commit, the file's order | 814 | 12.5 | median 38.4 to 45.1 ms, 24 of 117 and 29 of 112 over 100 ms | restore in 18 and 28 ms; slow for 45 s more (113 of 392 over 100 ms) |
| staged, at most 256 a commit, by level | 35 | 1.73 | median 21.2 ms, none over 100 ms | restore in 16 ms; 25 of 107 over 100 ms in the first 15 s, then 6 of 597; all 4,492 records served as the source served them |
| tip, at most 256 a commit, by level, open target (a control) | 35 | 1.67 | median 27.7 ms, none over 100 ms | 24 of 111 over 100 ms in the first 15 s, then 2 of 448; all 4,492 served at the end; an open target that holds the first lines alone serves 1,822 records in a corrected wording and 808 retired ones (`keyed/level0.txt`) |

The neighbour's Find with its Read stayed under 10 ms in every phase of every form and gave the record's own text each time. The row of the insert-only table that reads "none over 43.5 ms" beside 256 lines a commit watched for 3 s; a control that watched for 75 s saw 23 of 120 writes over 100 ms in the first 15 s behind that import.

**Table G: the prototype's checks** (the production change is of `046260bd91`; `4d8407949d` and `27acb47f4d` change the test file alone, and the commits behind them files under `outside/h466/` alone).

| check | result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy -p daemon -p portable-gateway --all-targets --all-features --locked -- -D warnings` | exit 0 at the head (its first run, ahead of `046260bd91`, named one variant's size, which that commit boxes) |
| `scripts/forbid-comment-markers.sh` | exit 0, before each commit |
| `cargo nextest run --profile ci -p portable-gateway --all-features --locked` | 45 of 45 (at `046260bd91`) |
| `cargo nextest run --profile ci -p daemon --all-features --locked --test workspace_lifecycle` | 231 of 231 at the head (229 of the tip and the prototype's two) |
| `cargo nextest run --profile ci -p daemon --all-features --locked --test portable_gateway` | 383 of 383 (at `046260bd91`) |
| three wrong builds, each one edit of `commit.rs` taken back again | each fails one of the two tests: a staged commit taken in an open project; no scope for a person's own record; the route asked alone and not the commit's transaction (`mutants.log`) |
| `bun scripts/check-doc-anchors.ts origin/main` | `doc anchors: no citation fails (259 notices)`, exit 0, at the head; it reads the changed Markdown, and the citations of unchanged property records into the lines of `commit.rs`, `archive.rs` and `seed.rs` behind the prototype's insertions were not moved |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | exit 0, at `87f4b2b3b0` |
| `cargo nextest run --profile ci --workspace --all-features --locked` | 14,265 of 14,266 passed, 184 skipped, 1,071 s, at `87f4b2b3b0`, with `CARGO_INCREMENTAL=0` and `CARGO_PROFILE_DEV_DEBUG=0`; the one that failed, `daemon::aws_credential_transaction sticky_shared_ancestors_admit_only_private_descendants`, fails the same at the tip's source under this host's temporary directory (`tip-one-test.log`) |
| not run | the TypeScript checks (the branch changes no TypeScript); GitHub ran no check on the branch (0 check runs, no pull request) |

**What the tables leave unestablished.** One host; seeded records of about 60 bytes of text; unmapped workspaces but for one row; version 1 bindings but for one row; no harness session, so what a Pi or OpenCode session's block holds at a cut is not run; the seeding stand-in keeps no key, and the probe that keeps them names no person, so #2304's `--principal` and a keyed line that is kept for one person are not run; the bound's cuts ask 400 of 5,300 records; each time but those of table E's second row is one run.
