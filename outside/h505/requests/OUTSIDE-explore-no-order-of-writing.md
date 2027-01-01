OUTSIDE explore: neither a Find's results nor a Read's answer say which of two statements was written later, and the store holds both the order and the time

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h505 (explore, fields), finding 1 of the bet filed as `OUTSIDE-explore-bet.md`. It is the measurement; the prototype that answers it stands on `eid-outside/eid-1/outside-h505-fields` and has a request of its own, `OUTSIDE-explore-place-by-writing.md`.

**What I saw.** On a build of the default branch's tip, a caller that is given two statements on one subject, the later of which contradicts the earlier with no correction between them, cannot learn from any member of a Find's answer or of a Read's answer which of the two was written later. In 2,560 Finds over 128 such pairs the later statement stood first in 1,534, the earlier one in 1,024 (every Find of the two wordings that name the earlier value) and neither was a result in 2, and at a limit of 1 the earlier statement was the answer's only result in 256 of 640 Finds, beside `complete` and `current`. The kernel store held the order and the time of both writes (creating commits 5 and 207, `recorded_at` 755 ms apart). For O1.2 each of these is a case in which a candidate and the one result read come with a source, a revision and a scope and with no freshness that a caller can use: the word `freshness` was `current` in 2,560 of 2,560 source reports and speaks of derived state alone.

**The build.** `origin/main` at `19d5f0b1c2e3c0a31d84b2f64a19d5ee1397d258`, host x86_64 (`uname -m`), Rust 1.98.1, Bun 1.3.14, Node 24.24.0. `cargo build --release -p daemon --bin eidnara-host --locked`, `bun run --cwd packages/shm-native build:native`, `bun run build`, `bun run payload:release`; the program's SHA-256 is `39389e2ae2c9644b88fe88e5a187ced344ee91eef652af11913eee5799b6d889`, the payload manifest's digest `2c76569fa7aee15e29d31e7d629e1ad0fe21dbd0887342eb7fcf528b3a6edb43`. The eight locked inputs came from the release `eidnara-2026.12.29` on GitHub (the tarball checked with `sha256sum -c --ignore-missing SHA256SUMS`, its eight files copied to `target/host-inputs/<sha256>` and checked against the lock, 8 of 8), and not by `bun run inputs:fetch`, which a person who follows the README runs. The daemon ran on a data root, a configuration directory and a home of the seat's own (`XDG_DATA_HOME`, `XDG_CONFIG_HOME`, `HOME` of the processes it started).

**The records.** The repository's own evaluator world in which, by its doc comment, "only order says which value is current": `fact_world(0x5EED_B000_0000_0002, 128)` of `crates/eval-core/src/stale.rs` (the seed of `crates/eval-core/tests/stale_harness.rs`, every subject). 384 turns: 128 statements of the form "Set the billing service port to 61410.", then 128 restatements of the same form with another five-digit value in a drawn order, then 128 status notes. Each turn's text went in as the `summary` of one `put` of the contract's `write`, in the order of the turns, on one version 2 binding of one workspace (384 of 384 answered `written`). No model was called.

**The questions.** For each of the 128 subjects five wordings, each at the limits 1, 2, 8 and 32 (2,560 Finds, run twice; the rows of both runs are equal in every column but the time):

- `question`, the world's own: "What is the billing service port now? Reply with just the value."
- `subject`: "billing service port"
- `held-stale`, a caller that holds the earlier value: "Is the billing service port still 61410?"
- `held-live`: "Is the billing service port still 16101?"
- `statement-stale`, the earlier statement word for word.

Which of the pair's two statements a caller meets first in the answer (128 Finds a cell; "alone" is an answer that holds one of the two):

| Wording | Limit | Both are results | Earlier alone | Later alone | Neither | Earlier is first | Later is first |
| --- | --- | --- | --- | --- | --- | --- | --- |
| question | 1 | 0 | 0 | 127 | 1 | 0 | 127 |
| question | 2 | 126 | 0 | 2 | 0 | 0 | 128 |
| question | 8 | 126 | 0 | 2 | 0 | 0 | 128 |
| question | 32 | 128 | 0 | 0 | 0 | 0 | 128 |
| subject | 1 | 0 | 0 | 127 | 1 | 0 | 127 |
| subject | 2 | 126 | 0 | 2 | 0 | 0 | 128 |
| subject | 8 | 126 | 0 | 2 | 0 | 0 | 128 |
| subject | 32 | 128 | 0 | 0 | 0 | 0 | 128 |
| held-stale | 1 | 0 | 128 | 0 | 0 | 128 | 0 |
| held-stale | 2 | 127 | 1 | 0 | 0 | 128 | 0 |
| held-stale | 8 | 128 | 0 | 0 | 0 | 128 | 0 |
| held-stale | 32 | 128 | 0 | 0 | 0 | 128 | 0 |
| held-live | 1 | 0 | 0 | 128 | 0 | 0 | 128 |
| held-live | 2 | 126 | 0 | 2 | 0 | 0 | 128 |
| held-live | 8 | 126 | 0 | 2 | 0 | 0 | 128 |
| held-live | 32 | 128 | 0 | 0 | 0 | 0 | 128 |
| statement-stale | 1 | 0 | 128 | 0 | 0 | 128 | 0 |
| statement-stale | 2 | 127 | 1 | 0 | 0 | 128 | 0 |
| statement-stale | 8 | 128 | 0 | 0 | 0 | 128 | 0 |
| statement-stale | 32 | 128 | 0 | 0 | 0 | 128 | 0 |

So the place follows the query's words, as the contract says of this build (more distinct terms first, then the newest): the later statement is first where the query favours neither or the later one, and the earlier one is first in 1,024 of 1,024 Finds whose query names the earlier value. Every one of the 2,560 source reports read `complete` and `current`. The table is what the ranking rule gives by construction; what the run adds is that no member of any answer tells the two apart.

**The answers, word for word** (the handle left out here; the lines stand whole in the run's file):

```
> {"find":{"request_id":"find-1154","handle":"…","query":"Is the billing service port still 61410?","sources":["memory"],"limit":2,"deadline_ms":5000}}
< {"request_id":"find-1154","results":[{"source":"memory","key":"mem_b95c6920c07f69cf9831b60ed41fa7c1","revision":1,"label":"inferred","provenance":{"scope":"workspace","author":"p-1"}},{"source":"memory","key":"mem_6b5e5b6879ee08f8f787725af934eed0","revision":1,"label":"inferred","provenance":{"scope":"workspace","author":"p-1"}}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}
> {"find":{"request_id":"find-1026","handle":"…","query":"Is the billing service port still 61410?","sources":["memory"],"limit":1,"deadline_ms":5000}}
< {"request_id":"find-1026","results":[{"source":"memory","key":"mem_b95c6920c07f69cf9831b60ed41fa7c1","revision":1,"label":"inferred","provenance":{"scope":"workspace","author":"p-1"}}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}
> {"find":{"request_id":"find-130","handle":"…","query":"What is the billing service port now? Reply with just the value.","sources":["memory"],"limit":2,"deadline_ms":5000}}
< {"request_id":"find-130","results":[{"source":"memory","key":"mem_6b5e5b6879ee08f8f787725af934eed0","revision":1,"label":"inferred","provenance":{"scope":"workspace","author":"p-1"}},{"source":"memory","key":"mem_b95c6920c07f69cf9831b60ed41fa7c1","revision":1,"label":"inferred","provenance":{"scope":"workspace","author":"p-1"}}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}
> {"read":{"request_id":"read-2562","handle":"…","source":"memory","key":"mem_b95c6920c07f69cf9831b60ed41fa7c1","revision":1,"deadline_ms":5000}}
< {"request_id":"read-2562","outcome":"content","revision":1,"content":{"category":"FACT","summary":"Set the billing service port to 61410.","rationale":""},"provenance":{"source_kind":"assistant","lineage":"eidnara_memory","label":"inferred","scope":"workspace","author":"p-1"}}
> {"read":{"request_id":"read-2563","handle":"…","source":"memory","key":"mem_6b5e5b6879ee08f8f787725af934eed0","revision":1,"deadline_ms":5000}}
< {"request_id":"read-2563","outcome":"content","revision":1,"content":{"category":"FACT","summary":"Set the billing service port to 16101.","rationale":""},"provenance":{"source_kind":"assistant","lineage":"eidnara_memory","label":"inferred","scope":"workspace","author":"p-1"}}
```

The two results differ in their key alone, and the two Reads in their key and their summary. The keys hold no order either: of the 383 neighbouring pairs of the 384 keys in the order of writing, 193 stand in rising byte order (50.4 percent).

**What the store holds** (a copy of `kernel.sqlite` with its log, read with `sqlite3 -readonly`):

```
SELECT o.object_id, o.created_commit_seq, c.recorded_at FROM object_registry o JOIN commit_log c ON c.commit_seq=o.created_commit_seq WHERE o.object_id IN (…);
mem_6b5e5b6879ee08f8f787725af934eed0|207|1798777296186
mem_b95c6920c07f69cf9831b60ed41fa7c1|5|1798777295431
```

**Where it stands.** `crates/portable-gateway/src/find.rs`: a scanned row's `created_commit_seq` is kept as `Memory::recency`, ranks the row behind its count of terms, and is dropped where `search` makes the `FindResult` (source, key, revision, label, provenance). `crates/portable-contract/src/answer.rs`: `FindResult`, `Provenance` and `Attribution` have no member for it. `crates/kernel/src/schema.rs`: `commit_log.recorded_at`, which no member of `kernel.read`'s rows carries to the gateway.

**The documents.** No sentence is contradicted; the run stands on four of them. Under Read: "The revision gives neither a writing time nor a position in the store." Under what is opaque: "revision values, beyond equality" and "the order of results beyond the two ranking guarantees". In the action table: "`current` | freshness | Rely on the results as of the state the provider searched". So a host that reads the documents may not take the place in the answer for the order of writing, and where it does all the same, 1,024 of 2,560 Finds give it the superseded value first.

**Limits.** One store of 384 records of one form, one workspace, one principal, one build, two runs with equal rows. The records came by `put` alone; a statement that the product's own capture stores with a correction of its predecessor is one record with a new revision and is not this case. What share of a real project's statements stand as such pairs was not measured here. The repository's records name the case on the product's own road: by decision D81 of `docs/DECISIONS.md` a statement that the extractor calls a repeat of an approved one in other words "is stored and delivered beside it", with the cost that "In the development capture copy 2 of 54 standing statements are such near repeats" and the known limit "Which of the two the user said later is not asked"; the ROADMAP counts 104 failing probes of changed statements; and the evaluator's generator says of its restatements that "the superseded message and its restatement coexist" (`crates/eval-core/src/generator.rs`). Times are not part of this finding.

**What I would change.** Give each result of a version 2 Find of memory its place by the order of writing among that answer's own results (1 for the one written last; a dense rank, so no position in the store and no count of anything a binding may not see), from the `created_commit_seq` the gateway already holds; and weigh the writing time (`commit_log.recorded_at`) as a member of a version 2 Read's `provenance`, which needs one more column on `kernel.read`'s rows. The first is built and measured in finding 2; the second is not built.

**Files.** `~/research/outside/h505/` on the seat's host, and `outside/h505/` on the branch `eid-outside/eid-1/outside-h505-fields`: `factworld.ts` and `gateway.ts` (the rig), `world.json` (the world), `keys-fw-1.json`, `runs/tip-1-rows.tsv` and `runs/tip-2-rows.tsv` (one row a Find), `runs/tip-1-summary.tsv`, `runs/tip-1-lines.jsonl.gz` (every request and answer line), `runs/tip-1-read-back.txt`, `runs/tip-1-store-times.txt`. A later run of the same Finds on a version 1 binding gives the same counts, and its results hold `source`, `key`, `revision` and `label` alone (`runs/proto-version-1-*` on the prototype's build and `runs/tip-imported-version-1-*` on the tip's build over the imported copy of finding 2: the 2,560 answer lines of the two are byte for byte equal, 2,960,176 bytes, SHA-256 `331fd36a…`). The same on the product's newest release: the build of the tag `eidnara-2026.12.29` from its GitHub release (program SHA-256 `4e85fc7e31a70feb5dcedda743a9b11b22f9b0e00392275be4ace92c7ddeb53d`), on a data root of its own, with the world written by the seeding mode, since that build's gateway lists no `write` for `memory` (`{"request_id":"write-2","outcome":"denied"}`), gives the same rows in every compared column (`runs/release-2026.12.29-*`): the earlier statement first in 1,024 of 2,560 Finds and alone in 258.
