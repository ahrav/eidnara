OUTSIDE explore: behind a retirement the store still reads out each revision that was handed in and the millisecond of each hand-in

## What I need

Nothing. This is an outside seat's finding for the lead. It is beside the bet, and it touches a sentence that #2443 will make the real build claim; I read nothing of #2443 beyond its commit subjects.

## What I have

Seat h497 (explore, fields; O3.2). Build: the branch `eid-outside/eid-1/outside-h497-fields` with the prototype off, so the rows are the tip's (`479679e536`); x86_64.

**What I ran.** `h497_what_a_retired_key_leaves_to_read` in `crates/daemon/tests/workspace_lifecycle/outside_h497.rs`: one key, `ledger-0`, is handed in for the principal `alice` at the revisions 41, 42 and 43 (orders 1, 2, 3; one field each, `the lanternquay chart, draft N`), 50 ms apart, and then retired; each answer is `done`. A read-only connection then reads the last four rows of `commit_log` with their receipts, and the rows of the domain `host-references`; the suite's scan looks for `lanternquay` under the data root.

`H497_ARM=landed cargo test --release --locked -p daemon --all-features --test workspace_lifecycle h497_what_a_retired_key_leaves_to_read -- --ignored --nocapture --test-threads=1`

**What I saw, word for word** (the newest commit first; the first column is `commit_log.operation_key`, the second `commit_log.recorded_at`, the third `operation_receipts.result_payload`):

```
0f53f6e4a9c3a2199217f410a3c6faf5573dc62991882fa9553ed51abd61bdf9:principal:87e9eb5ef64cbb861e3b6fdc4ccbc203a68960f1c4335dc2bbbed534c7a63fc5:commit:retirement	1798775125336	{"touched":[],"merged":[],"reference":{"outcome":"done","order":3}}
0f53f6e4...:principal:87e9eb5e...:commit:hand-in-3	1798775125274	{"touched":[],"merged":[],"reference":{"outcome":"done","revision":43,"order":3}}
0f53f6e4...:principal:87e9eb5e...:commit:hand-in-2	1798775125211	{"touched":[],"merged":[],"reference":{"outcome":"done","revision":42,"order":2}}
0f53f6e4...:principal:87e9eb5e...:commit:hand-in-1	1798775125144	{"touched":[],"merged":[],"reference":{"outcome":"done","revision":41,"order":1}}
```

and the rows of the domain (`object_registry.object_id`, its `source_revision`, whether the decision is live, `decisions.decision_payload`):

```
hrp_2f0f8f00f3dc01f56abd0b1bddb971d9aecaf3913a4b6826686e41b9acfebc1b_1	1	false	{"summary":"[redacted:operator]","rationale":""}
hrp_2f0f8f00f3dc01f56abd0b1bddb971d9aecaf3913a4b6826686e41b9acfebc1b_2	2	false	{"summary":"[redacted:operator]","rationale":""}
hrp_2f0f8f00f3dc01f56abd0b1bddb971d9aecaf3913a4b6826686e41b9acfebc1b_3	3	false	{"summary":"[redacted:operator]","rationale":""}
```

`lanternquay` stands in no file under the data root. (In the first block I shortened the two digests of the three older lines by hand; the record holds them whole.)

So behind the retirement, under a digest of the project, the principal and the key, the store's file still gives: that the key was handed in three times; the revision of each hand-in (41, 42, 43); the millisecond of each hand-in and of the retirement; and the caller's own operation keys. No field and no key in clear, as the landed tests hold.

**Which sentences.** The portable contract, on what a provider of a `reference` source keeps: "Behind a `retire` a provider keeps the workspace, the principal, the key or a digest of it, and the order, and nothing else of the reference, for as long as the store stands." The revision is a member of the reference ("the key, the revision, the order and the fields as the host handed them in"), and the real rows keep every one of them behind the `retire`. The wire document says as much of the daemon ("the receipts keep the revisions that were answered", Section 7.22), so the two documents state different things of the same rows; the contract's sentence is the one a host reads. Neither document speaks of the times. `commit_log` and `operation_receipts` take no delete (`commit_log_no_delete`, `operation_receipts_no_delete` in `crates/kernel/src/schema.rs`), so this is for as long as the store stands. The gateway of the tip serves the source to no binding, so no build claims the contract's sentence yet.

**Why it can matter.** A host's revision is the host's own number. Where it is a counter it tells little; where a host takes it from the record's time of change, or from a count that other records share, the store keeps, behind the end of a principal's access, when and how often that record changed while the principal could see it. That is more than "identifiers and permitted metadata" only if the owner reads a revision and a time of hand-in as neither; I cannot settle that reading, so this is a question for the lead's ruling and not a fault I claim.

**What I would change, by the cheapest first.** (1) One clause in the contract's sentence: "... and the order, the revisions that were handed in and the time of each hand-in, and nothing else of the reference". (2) Or a receipt of these two operations that names no revision (the answer to the caller can still carry it; the stored `result_payload` need not), which leaves the order, the count and the times. (3) A vacuum of a key's dead revisions, as a database has one, would take the rows of the domain but not the receipts and the commit log, which are append-only by their triggers; see `OUTSIDE-explore-a-changed-pointer-costs-three-first-hand-ins.md` for what those rows weigh.

**For and against O3.2.** Against, on a strict reading of "alone": the revisions and the times are neither identifiers of the record nor metadata that the host permitted as fields. For, on the reading that a revision is part of the identifier: nothing else of the record is there.

**Limits.** One run, one key, four operations; the rows are as the tip writes them, read by SQL from the store's file and not through any route. I did not look at what an `erase_project` leaves of these rows (Section 7.22 says it "reaches the rows as it reaches every decision").

**Record.** `~/research/outside/left-landed-run1.tsv`; on the branch under `outside/h497/` with the seat's last commit.
