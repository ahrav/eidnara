OUTSIDE explore: table, part 3: the rows run behind the lead's note of 06:59 UTC (ticket #2669's branch, the census behind a delete, the host's own id, the roads at size, a Bind's time against the project's size)

## What I need

Nothing. This is an outside seat's result table for the lead (part 3; parts 1 and 2 stand as filed, part 2 with its point 5 added).

## What I have

Seat h515 (explore, fields; O2.1), host x86_64, 1 January 2027, 07:13 to 07:44 UTC. Builds: the tip `4f7f3d729b` (debug, and release for the rows C); the head of ticket #2669's branch `fa8c42963b` (debug); the prototype's last commit `7687530432` (debug). One run a row unless it says otherwise. Each row's lines stand whole in `~/research/outside/records/runs.log`, and on my branch in `outside-h515-fields/runs.log`, under the heading that the row's first cell names. The verdicts read as in part 1.

**The branch of ticket #2669 (`fa8c42963b`), the row T7 and what hangs on it.**

| Row | What was done | What was seen | O2.1 |
| --- | --- | --- | --- |
| Q1-T0 | ten seeded memories at `$S/p2669/alpha`, a mapped Bind, a Find and 10 Reads | bound; `complete`, 10; 10 `content` (4,062 bytes) | for |
| Q1-T7 | the folder renamed, an empty folder at the old path, `archive`, `export`, `import --directory <new>` | `{"records":10,"revisions":10,"carried_for_one_person":0,"left_behind":0,"state":"done"}` (the tip: "import stopped at line 2 ... 0 lines are stored") | closed for the texts |
| Q1-B | a mapped Bind at the new path, the same workspace id, principal and session: a Find, and a Read of each of the ten kept pairs | Find `complete`, 10, each under a new key, `"label":"inferred"`, scope `workspace`; the ten kept pairs: 10 `missing` | against for the pairs: a key that a host kept ends |
| Q1-C | a Read of each pair that the Find gave | 10 `content`, the ten texts, provenance as before the rename (`user`, `eidnara_memory`, `inferred`, `workspace`) | for the texts |
| Q1-D | the ticket's rule worked by hand with `sha256sum` | 10 of 10 new keys stand among the Find's results | |
| Q1-PI | a real Pi session in the renamed folder: `get` by the old ids, `get` by the new ids, a search | 0 of 10 with 10 `missingObjectIds`; 10 of 10, each `"labeled":true`; "Found 10 results", all under new ids, `trust=[labeled] (kept for search; no line of its own in <project-memory>)` | as Q1-B and Q1-C |
| Q1-E | the import sent again; `workspace show` at both paths | the same line; 10 at the new path; 10, `archived`, at the old one | for: nothing twice by the command; the ten stand twice until the delete |
| Q1-F | the census of both folders' digests | 44 new rows hold the new digest (4N+4); the old folder's 44 stand with 4 of its archive | the road is a copy |
| Q1-G | `delete-memory` at the old path, then the new path once more | `done`; the new path equal by `cmp` (4,062 bytes); the old path reads 0, still `archived` (I did not run the `restore`) | for |
| Q1-H | a mapped Bind at the old path, as another workspace id, principal and session | `complete`, 0; 10 `missing` (the tip gave this Bind all ten, T3) | for |
| Q1-I | the second memory seeded again under its name and with its text at the new folder | a new id beside the imported one; `workspace show` reads 11 | against: a second record, as the prototype's P6 |
| Q1-J | an existing project of five memories handed to a workspace id of the host's own (`import --workspace ws-stable`, no `--directory`); then its folder renamed | under the host's id: Find 5 under new keys, the five kept pairs `missing`, the five new pairs `content`; behind the rename: equal by `cmp` (2,038 bytes); a mapped Bind at the renamed folder: `complete`, 0 | for, from the hand-over on; against for the five pairs once |

**The tip: what a deleted project's name leaves, and the host's own id.**

| Row | What was done | What was seen | O2.1 |
| --- | --- | --- | --- |
| Q2 | `census.sh` before and behind `workspace delete-memory` on a project that a gateway wrote (10 memories) | the digest in 45 rows before, 48 behind (the 44 that stood and the delete's 4); the path in 0; Find `complete` 0 and 10 Reads `missing` behind it | not a case; `OUTSIDE-explore-answer-2-census-behind-delete` |
| Q2b | the same on a project that two Pi sessions worked in (4 memories) | the digest in 39 rows before, 43 straight behind; the path in 4 rows before and behind (`transform_session_roots`); the memories' words in 4 files before and 0 behind | not a case |
| N | one Pi session writes a session note (`eidnara_note`); the census | `notes` and `changefeed` hold the root's path by value, one row each a note; a second session in the same folder reads "No session notes or conditional notes" | not a case: a note is its session's, and the path is one more natural key |
| U1 | a workspace of the host's own id with no statement, ten memories; the host's folder renamed; Bind's `directory` naming the new folder, then the old path | 10 of 10 each time, equal by `cmp` (3,933 bytes); with the statement at the renamed folder: `complete`, 0 | for: the lead's ground, run |

**The roads at size (debug builds, each on its own data root).**

| Row | What was done | What was seen | O2.1 |
| --- | --- | --- | --- |
| R-B big | #2669's road for a renamed project of 1,000 memories, each act timed | archive 33 ms, export 182, import 5,842, delete-memory 5,554, restore 36: 11,647 ms; `workspace show` reads 1,000 at the new folder and 0 at the old | closed for the texts |
| R-B huge | the same for 8,200 memories | "the workspace holds more than one export can carry (8192 revisions at most); nothing was written" (exit 1) | against: past 8,192 revisions no command brings a project to a renamed folder |
| R-A big | the prototype's act for 1,000 memories | 41 ms; a Find and 20 sampled pairs equal by `cmp` (9,545 bytes) | closed |
| R-A huge | the same for 8,200 memories, then ten more acts there and back | 62 ms, then 60 to 63 ms; equal by `cmp` (9,607 bytes) before, behind and at the end | closed |

**A Bind's time against the project's size (rows C; the tip's release build; for candidate 433).** Four projects of 10, 100, 1,000 and 10,000 seeded memories on one data root; the `duration_us` of the gateway's own line for a bound mapped Bind of version 2, medians of three sets of 30, two rounds with the daemon restarted between them; the operator's `workspace show`, median of 20.

| Memories | A bound Bind, six medians | `workspace show`, two medians |
| --- | --- | --- |
| 10 | 2,819, 2,723, 2,770, 2,840, 2,812, 2,861 µs | 8.8, 8.7 ms |
| 100 | 2,816, 2,789, 2,800, 2,945, 2,925, 2,870 µs | 9.1, 9.0 ms |
| 1,000 | 3,594, 3,518, 3,586, 3,660, 3,651, 3,625 µs | 10.8, 10.8 ms |
| 10,000 | 11,187, 11,092, 11,142, 11,126, 11,182, 11,264 µs | 27.4, 27.6 ms |

The same build against itself spreads 5.1 percent at 10 memories and 1.6 percent at 10,000. From 10 to 10,000 memories a Bind grows by 8.4 ms, 0.84 ms a thousand, and the fit meets the 1,000 row (3.6 ms). It is the count of the project's memories that `kernel.project.show` takes: the gateway sends that read behind every route's open to compare two roots (`Route::held`, `crates/portable-gateway/src/route.rs`) and uses none of its numbers, and `workspace show` takes the count twice (1.9 ms a thousand). Bind has no deadline, so nothing is missed; a Bind of a project of 50,000 memories would take about 45 ms by this line, which I did not run.

**Cases in which O2.1 was not met, added by these rows.** On #2669's branch: Q1-B and Q1-PI (the ten pairs that a host kept answer `missing` though the texts arrive), Q1-I (a second record) and R-B huge (no road past 8,192 revisions). **Cases for it:** Q1-C, Q1-G, Q1-H, Q1-J from the hand-over on, U1, R-A.

**Sentences of the documents against these runs.** None is contradicted. The contract's Deployment says it in one sentence that I had not quoted in part 1: "a mapped workspace is reached only while its project keeps its path" (T1, U1's last Bind). The README of #2669's branch says what Q1-B shows ("a key that a host saved for it ends there") and states the file's bound without an act for a workspace above it (R-B huge).

**What a pass leaves unestablished.** One host; one run a row but the times. Seeded memories of about 300 bytes; no captured statement, no correction chain and no memory kept for one person went over #2669's road here. OpenCode was not run. The rows R compare debug builds; the rows C are of seeded projects with no other load on the daemon.
