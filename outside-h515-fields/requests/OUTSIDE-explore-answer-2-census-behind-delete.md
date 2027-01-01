OUTSIDE explore: answer to the lead's question 2: behind `workspace delete-memory` every row that held a project's digest still holds it, and four more; the path stays in the rows of its sessions

## What I need

Nothing. This is an outside seat's answer to the lead's second question of 06:59 UTC.

## What I have

Seat h515 (explore, fields; O2.1), host x86_64, 1 January 2027, 07:13 to 07:15 UTC. Build: the tip's debug build of `4f7f3d729b` (sha256 `fba3181a06ee...`), a data root of its own (`$S/kdel`). `census.sh <root>` dumps both SQLite files read-only and counts the rows that hold the root's path or the lower-case SHA-256 of its bytes, as text or inside a blob, and greps every other file under the data root. Each census was taken once the daemon's own consumer stood at the log's tip. The lines stand whole in `~/research/outside/records/runs.log` under the headings `Q2 ...` and `Q2b ...`, and on my branch in `outside-h515-fields/runs.log`; the scripts are `q2.sh` and `q2b.sh` there.

**The two projects.** `gwproj`: a folder with a `.git` entry, ten memories by the gateway's seeding statement under a mapped statement. `piwork`: a folder with a `.git` entry in which two real Pi sessions worked (the built extension, the e2e package's scripted model): the first wrote three memories of the project and one of alice's own with the memory tool, the second read the four by id and searched them. Then, as the usage gives it: `eidnara-host workspace delete-memory --workspace <id> --directory <root> --operator op1`, which answered `{"joined":[],"state":"done"}` for each at its first run.

**The answer.**

| Project | | Rows that hold the digest | Rows that hold the path |
| --- | --- | --- | --- |
| a gateway wrote it (10 memories) | before the delete | 45: the 44 of `OUTSIDE-explore-name-in-4n-rows` and the scope's row in `outbox`, which the daemon had not yet cleared | 0 |
| | behind the delete | 48: the same 44 and 4 new ones | 0 |
| Pi worked in it (4 memories, 2 sessions) | before the delete | 39: 37 in the Kernel store (2 of them in `outbox`), 2 in the Memory Store | 4 |
| | straight behind the delete | 43: the same 39 and 4 new ones | 4 |
| | behind one more Pi session | 46: `outbox` cleared (2 fewer), and 5 more of the session | 6 |

So a delete takes away no row that holds the digest and adds four: the operator's order and the daemon's batch, each a row of `commit_log` and one of `operation_receipts`, with the keys `<digest>:erase:delete-<digest of the operator's id>` and `<digest>:erase_batch:<seq>@<seq>`. No other file under the data root held the digest or the path, before or behind.

**By table, behind the delete.**

| Table | Column | gateway's project | Pi's project |
| --- | --- | --- | --- |
| `decisions` | `scope_id` = `project:<digest>`, for alice's own `project:<digest>:principal:<digest of her name>` | 10 | 4 |
| `observations` | `scope_id` | 10 | 6 |
| `commit_log` | `operation_key` | 12 (10 and the delete's 2) | 8 (6 and 2) |
| `operation_receipts` | `operation_key` | 12 | 8 |
| `scopes`, `scope_term`, `object_registry`, `change_event` | the scope's own row, and that of alice's scope | 1, 1, 1, 1 | 2, 3, 2, 2 |
| `outbox` | the scopes' rows, until the daemon clears them | 0 | 2 |
| `use_outcome_sessions`, `use_outcomes` (Kernel store) | the project's digest, one row a session | 0 | 2, 2 |
| `cache_state` (Memory Store) | the digest, one row a session | 0 | 2 |
| `transform_session_roots` (Memory Store) | the root's path by value, two rows a session | 0 | 4 |

The rows of `decisions` stand, each ended: `select scope_id, count(*), sum(invalidated_commit_seq is not null)` reads `project:<gwproj>|10|10`, and for the first Pi project `project:<piproj>|3|3` and `project:<piproj>:principal:87e9eb5e...|1|1`.

**What the delete did reach (the same runs).** A mapped Bind at the gateway's project behind it: Find `complete` with 0 results, 10 Reads `missing` (10 `content` before). `workspace show`: `{"memories":0,"kept_for_one_person":0,"state":"open",...}` for both. A new Pi session: `"memories":[]` with four `missingObjectIds`, and the search "No results found". The words of the Pi project's memories stood as plain bytes in 4 files under the data root before the delete (three artifact objects and the Kernel store's write-ahead log) and in 0 behind it; that search reads plain bytes only.

**What it means for a project's name.** The digest is the SHA-256 of the path's bytes with nothing mixed in, so whoever holds the store's file can confirm a guess of a deleted project's path from any of these rows, and for a project that a harness worked in can read the path itself from `transform_session_roots`. The README's paragraph on what a delete does not reach names the sessions, their histories and summaries, the notes and the record of which memories each session was shown; it does not say that the project's path and its digest stay. And since the digest stays with ten ended rows under it, a folder made at that path later is the same project to the store: the rows P3 and T3 of `OUTSIDE-explore-table-1` show what that gives while the memories live.

**Limits.** One run a project (the Pi project twice: the first run, `piproj`, took its census behind a third session, so `piwork` was made for the census straight behind the delete; the two agree row for row where they overlap). Debug build. Four and ten memories. OpenCode was not run. The Pi sessions were two tool turns long under a scripted model, with no typed rule captured and no fold, so tables that only a longer session fills were not reached: the count of 4 path rows is a lower bound for a project with real sessions.
