OUTSIDE explore: a project's name stands by value in 4N+4 rows, so the tip cannot rename a project and has no command that does

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h515 (explore, fields; O2.1), host x86_64, 1 January 2027. Build: `cargo build --locked -p daemon --bin eidnara-host` (debug profile, stripped) at the default branch's `4f7f3d729b`, sha256 `fba3181a06ee...`. `$S` is my scratch directory; `host` is that build's `eidnara-host` under `XDG_DATA_HOME=$S/k` with a configuration home and a home of its own. Every line below stands whole in `~/research/outside/records/runs.log` under the heading named, and on my branch under `outside-h515-fields/`.

**The idea behind the question.** A database, a kernel and a linker each keep a thing's name in one place and refer to the thing by an identifier that the name does not produce: PostgreSQL's `ALTER TABLE ... RENAME` rewrites one row of `pg_class`, since every reference is the table's OID; `rename(2)` rewrites one directory entry and leaves the inode; a linker moves code through one relocation table. So the first question of a rename is a count: in how many places does the name stand? Nobody had taken that count for a project of this product.

**What I saw: the count (headings `CENSUS at N=10`, `CENSUS at N=100 ... once more`, `CENSUS at N=100 (delta) and N=1,000 (gamma)`).** A project written through the gateway's seeding statement under a mapped statement (`{"workspace":...,"directory":"$S/p/alpha","existing_project":true,"write":{"put":...}}`), N memories, then `census.sh <root>`, which dumps both SQLite files read-only and counts the rows that hold the root's path or the lower-case SHA-256 of its bytes, as text or inside a blob, and greps every other file under the data root:

| N | rows that hold the digest | tables | rows that hold the path | other files |
| --- | --- | --- | --- | --- |
| 10 (alpha) | 44 | 8 of 16 | 0 | 0 |
| 100 (delta) | 404 | 8 of 16 | 0 | 0 |
| 1,000 (gamma) | 4,004 | 8 of 17 | 0 | 0 |

That is 4N+4. Per memory, four rows: `decisions.scope_id` and `observations.scope_id` (`project:<digest>`), `commit_log.operation_key` and `operation_receipts.operation_key` (`<digest>:commit:<key>`). Once a project, four rows: `scopes.scope_id`, `scope_term.exact_value`, and the scope's own row in `object_registry` and `change_event` (heading `which column holds the digest`). Word for word at N=1,000: `eidnara/context/kernel/kernel.sqlite: 8 tables of 17 hold it, 4004 rows (path 0, digest 4004)`. The Memory Store (`store.db`) holds nothing of a project that a gateway alone wrote: `0 tables of 3 hold it`.

So the name is a natural key stored by value. A rename by rewriting would touch 4N+4 rows. The schema's own triggers refuse it in two of the eight tables (`commit_log_no_update`: "commit_log is append-only"; `object_registry_append_only_update`), and it would change `commit_log.operation_key`, which the receipts answer by and over which each commit's `transaction_id` is taken (`operation_identity`, `crates/kernel/src/envelope.rs:3450`: the SHA-256 of the producer, the operation key and the request digest). "No stored id is derived again" (#1622, NM1) forbids it too.

**What I saw: what the tip does with a renamed folder (headings `T0` to `T7`).** One run a row; `answers` sends one gateway a mapped Bind, a Find of "rule" and a Read of each of the ten kept pairs, and `cmp` compares the answers behind the Bind's own byte for byte.

| Row | Act | Bind | Find | Reads of 10 kept pairs | against T0 |
| --- | --- | --- | --- | --- | --- |
| T0 | nothing moved | bound | `complete`, 10 | 10 `content` | (4,062 bytes) |
| T1 | `mv $S/p/alpha $S/p/alpha-renamed`, Bind at the new path | bound | `complete`, 0 | 10 `missing` | differs |
| T2 | Bind at the old path, where nothing stands | `directory_unresolved` | | | |
| T3 | `mkdir -p $S/p/alpha/.git` (a new, empty folder at the old path), Bind there as workspace `ws-other`, principal `bob`, session `s-9` | bound | `complete`, 10 | 10 `content` | equal, 4,062 bytes |
| T5 | `cp -a alpha-renamed alpha-copy`, Bind at the copy | bound | `complete`, 0 | 10 `missing` | differs |
| T4 | the rename taken back, Bind at the old path | bound | `complete`, 10 | 10 `content` | equal |
| T6a | the neighbour `beta` behind the rename | bound | `complete`, 3 | 3 `content` | equal to its own T0, 1,266 bytes |
| T7 | the documented road tried inside one data root: empty folder at the old path, `workspace archive`, `workspace export`, then `workspace import --directory $S/p/alpha-renamed` | bound | `complete`, 0 | 10 `missing` | differs |

T7's import, word for word: `eidnara-host workspace: import stopped at line 2: this data root already holds that memory's id, in another workspace or in a record that is hidden here; 0 lines are stored; data root: $S/k` (exit 1). T1's Find, word for word: `{"request_id":"f-1","results":[],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}`.

**Cases in which O2.1 was not met.** T1 and T7: a project that exists and was renamed reaches 0 of its 10 memories, by a Bind whose workspace, principal and session are the ones that wrote them, and the one road the documents give ends at the ids that the store still holds. T3: a folder that did not exist when the memories were written is given all 10, byte for byte, under another workspace id, another principal and another session: the identity of the project that exists passed to whatever stands at its old path, while the project itself stood beside it with none. T5 is the tip's rule and I count it for neither side.

**Sentences of the documents against the runs.** None is contradicted; two say what the runs show, and a third is weaker than its reader will take it. README line 162: "A project is the path of a folder, not a repository", and "A new project at the path of an earlier one is given the earlier one's statements" (T3). README line 453: "A project that is moved or renamed ... begins without its statements; they stay in the store, within one data root no command moves them" (T1, T7). The contract's Bind, on a mapped directory: "the binding reaches the memory of the project at that root, under the identity the project already has": behind T1 the project at that root already has an identity and ten memories, and the binding reaches neither; the sentence holds only with the README's reading that the project is the path.

**Where in the code.** `ProjectBinding::new` (`crates/daemon/src/kernel_routes/project.rs:54`): `digest = root_digest(&canonical_root(root))`; `scope_id_of`, `operation_key` and `scope_term` in the same file carry it into the rows. The gateway computes the same digest a second time (`shared_scope`, `crates/portable-gateway/src/identity.rs:61`), the projects list a third (`crates/daemon/src/projects.rs:74`) and the reviewer's later-statement commit a fourth (`crates/daemon/src/memory_reviewer/review_cycle.rs:1924`).

**What I would change.** Keep the rows as they are and give the name one place: the finding `OUTSIDE-explore-rename-is-one-commit` holds a prototype that does it in the Kernel's own log, with no table, column or index, and the rows of this table again on it.

**Limits.** One host, one run a row, debug builds. The records were written by the seeding statement, which commits as the memory tool does; what a Pi session's project leaves in the Memory Store's `project_path` columns (40 mentions in `crates/memory-store/baseline.sql`) is in `OUTSIDE-explore-table-1` where I reached it, and otherwise not counted. T3's new folder was bound by a gateway, not by a harness.
