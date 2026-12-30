OUTSIDE use: result table, part 2 of 2: the path, the tool mode, the host's own pointer, the typed walk, and each sentence held against a run

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h375 (use, usability; for the source's statement O3.2). The builds, the host and the records are those of part 1 (`OUTSIDE-use-result-table-1.md`). Everything below was run on this host between 21:56 and 22:40 UTC on 30 December; the files are under `~/research/outside/` and on the branch `eid-outside/eid-1/outside-h375-usability` under `research/outside-h375/`.

**A. The documented path to the example's first result** (`OUTSIDE-use-readme-names-the-example-and-no-way-to-it.md`).

| Step | Typed | In the README | What it printed |
| --- | --- | --- | --- |
| the README's walk up to the reference client | 1 block, 2 lines, 1 line | yes | as the README says, status 0 |
| find and build the example | `cargo build -p portable-conformance --example resumed_task` | no (the line names `reference_client`; the archive holds no `resumed_task`) | built |
| learn its arguments | the program with no argument | no | `usage: resumed_task [--principal <name>] <state file> <directory> <query> <gateway program> [<gateway argument>...]`, status 2; the same for a relative directory |
| first try | state file, an absolute directory, `harbor`, the README's gateway | no | `resumed_task: the Find named no result`, status 1 |
| a memory behind the directory | the README's statement with `"directory":...,"existing_project":true` | the members are listed, no such statement | `{"object_id":"mem_cefe584a13a17a566a9fad06efc3f132","revision":1}` |
| first start | as the first try | no | `half way; the state is in ...`; it then reads its input to the end |
| second start | the same line | no | the result line, `told: content`, status 0 |

6 typed lines for the example, 0 in the README, 4 stops.

**B. The tool mode: what a model that holds a pair from an earlier server is told** (`eidnara-host gateway --tools`, build T, the handshake of the protocol and one call each; `tools-lines.sh`, `out/tool.*.answers`).

| The pair's record | The answer | The text block behind it, word for word |
| --- | --- | --- |
| stands, unchanged | `{"request_id":"call-1","outcome":"content","revision":1,...}` | "Use the content; it is current at the revision asked for." and "inferred: No verification or approval stands behind the record in the store now. Use it as a claim: show the caution with it, and check what it says before an act rests on it." |
| corrected | `{"request_id":"call-1","outcome":"changed","key":"mem_9a8d0e74908b6059a00ed199b0d57a2f","revision":2}` | "Read again with the key and revision it names, at most three times for one Read." |
| stands; the workspace archived | `{"request_id":"call-1","outcome":"missing"}` | "Drop the key stored for that source; the record is gone, never was that source's, or is hidden from the binding." |
| the same, behind `workspace restore`, a new server | `content`, revision 1 | as the first row |
| a pointer of the host's own (`host_records`) | `{"request_id":"call-3","outcome":"denied"}` | "Do not resend; the binding does not allow the request." |

The third row is the tool mode's form of the finding on `missing`: the model is told to drop a key whose record is read again after the restore.

**C. A pointer of the host's own** (`OUTSIDE-use-no-published-path-for-a-pointer-of-the-hosts-own.md`): published for it, 2 sentences of the contract, 0 of 3 examples, 0 mentions in the README; the example given such a pair, "the Read was not served; see the gateway's log" on both builds; the example's rule over a mixed Find took the pointer past the memory that ranked first in 4 of 4; six states of the host's record walked with a host of 62 lines, with 0 requests of the contract in the recheck itself; 0 of 5 markers of the pointer (key, title, tag, the query's own word, the body) in 44 files of the data root.

**D. The repository's typed walk** (`OUTSIDE-use-typed-walk-is-red-at-the-tip.md`): 8 of 10 cells as expected, the host's task right in 6 of 6 (it printed the correction, told `changed`), 2 of 10 cells failed in 4 of 4 runs with a showing that is neither the row's limit nor its goal; the tool mode's Find there gives the old decision first with `inferred` and the correction second with no label.

**E. Each sentence held against a run.**

| Where | The sentence | The run | Verdict |
| --- | --- | --- | --- |
| `resumed_task.rs` line 265 | "the record is gone or marked outdated; finding again" | rows c7, t7, t15, t8b (twice), c11, and t8c (twice) and `stale` beside them: the record stood, with no `outdated` mark | contradicted, 9 of 19 times the line was printed |
| README line 1105 | "The example `resumed_task` takes a directory and reaches it." | on the walk's own data root the first try reached nothing | misleads as a person reads it; true of a project that a harness wrote (the typed walk, 6 of 6) |
| `resumed_task.rs` lines 11 to 12 | "writes the record's source, key and revision and the query to the state file, and no text of the record" | row q1: the query was the record's words, and the file holds them, also behind the erase | contradicted for a query that quotes the record; held in the other 34 files |
| `typed-walk.ts` lines 142 to 146 | the limit of ticket 1678 shows "nothing", "the decision", "the decision" | 4 of 4 runs: "nothing", "the correction", "the decision and the correction" | contradicted at the tip and at the merge of #2520 |
| `resumed_task.rs` lines 7 to 8 | "under another binding the saved pair can read `missing` though its record stands" | rows t20 and b1: it can also read `content`, of another text | incomplete |
| README, the way back | "Right behind the start a Find can answer `unavailable` until the store is read: send it again." | row w1: a Read too, 5 of 5 on P, and the example does not send again | incomplete; the example parts from the contract's row for `unavailable` |
| contract, client rules | "On `missing`, it drops the key for that source" | rows c7, t7, t15: the key is good again an hour later | holds as a rule; costs the pointer in a state that ends |
| contract, client rules | "If it still needs the current fact, it may send a Find with the saved query. It reads any replacement it means to use and follows the caller's action for any label" | rows c4 to t8c: the example reads no replacement that has a label | the example is stricter than the rule, 7 of 7 |
| `resumed_task.rs` lines 12 to 14 | "reads its standard input to the end, so a kill there leaves no process behind. The file takes its name once it is whole" | rows k1, k2 | held |
| `resumed_task.rs` line 14 | "It is its owner's alone" | 35 of 35 files of mode 0600 | held |
| contract, records the host owns | "keeps nothing: no candidate, field or result enters a log, a file or a store" | part C, 0 of 5 markers as bytes | held as far as a search for UTF-8 bytes shows |
| contract, keys and revisions | "a key and revision pair outlives a restart of the host, the gateway and the daemon within one store" | rows c9, t9, w1, t17 | held |

**F. For and against the statement.** O3.2: "a reference-only source leaves identifiers and permitted metadata alone in the store, and the host rechecks access and fetches the current revision when needed."

- *For.* The published pattern does what the second half asks, for the product's own memory: 35 state files hold source, key, revision and query and no text; in every row where the record was corrected the task printed the current revision (c1, c2, t1b, and 6 of 6 cells of the typed walk); in every row where the reader had no access (another name, memory off, an archive) the task printed nothing of the record; no start printed a kept text; a start writes nothing under the data root.
- *Against, the first half.* At the tip no source keeps an identifier of the host's: a `host_records` pointer leaves 0 bytes, so "identifiers and permitted metadata alone in the store" is met by nothing being there, and the pointer's only home is a file of the host's. That stands until the three tickets of #2433 land.
- *Against, the second half.* Four kinds of case in which a host that copies the pattern does not end with the current revision for its reader: a replacement that is not taken (7 of 7), a pointer dropped in a state that ends (4 states), another text told as unchanged (2 of 2), and a first start that is not sent again (5 of 5 on the pinned build behind the way back). And where the pointer is the host's own, the kit gives no path at all.
- *What is kept beyond identifiers.* The query. It is the reader's words as a rule, and the record's words where a caller makes its query from what it read; an operator's erase does not reach it, and the README's list of what an erase does not reach does not name a host's state.

**G. Not established.** A store that a harness wrote was walked by the repository's script alone, not by hand. No record marked `outdated` or `disputed` was made by hand. No copy of a store that a harness wrote was put back. Every count is of one run unless it says otherwise; no time is claimed. The scans read bytes as UTF-8 and file times, and see no other encoding, no digest and no free page. I read no pull request and ran no panel.

**H. Added at 23:17 UTC, behind the first filing of this table.**

- *A second run.* 22 of the cases of part 1 (c2, c3, c4, c4u, c5, c7, c9, c10, c11 on P; t0, t1b, t4, t5a, t5b, t6, t7, t8a, t8b, t8c, t9, t15, t17 on T) once more, on a second daemon of each build under a fresh data root, with fresh project directories and state files (`bin/run2/`, `logs/run2-pinned.log`, `logs/run2-tip.log`). 60 starts of the example compared with the first run by status, by the example's lines on standard error and by the printed `told`, revision, label and summary: 60 of 60 equal.
- *The window of row w1, measured* (`w2`, `logs/pinned-run6.log`): three more times on P behind the put-back copy, with starts one after the other until one was served: at the first start once (45 ms behind the end of `start`), at the third twice (47 ms, two `unavailable` before it). So the window lasts some tens of milliseconds, and a script meets it where a person does not.
- *The lines proposed for the README, run as written* (`logs/part1-proposed-block.log`): one build line, one seeding statement that names the directory, and one line typed twice gave the half-way line and then the result with `"told":"content"`, each with status 0.
- *Where the typed walk turned red* (`OUTSIDE-use-typed-walk-first-red-merge.md`): good at `37c95f5311`, bad at `774783badd`, the merge of #2308, 12:28 UTC on 30 December; 10 commits run beside the tip, 6 good and 4 bad.
