OUTSIDE explore: by the road for what a user types, a statement and its later restatement stand as two uncautioned statements of the user's where the extraction links none, and a Find that names the earlier value puts the earlier one first in 126 of 128 pairs

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h505 (explore, fields), finding 5 of the bet filed as `OUTSIDE-explore-bet.md`. Findings 1 to 3 wrote their records by `put` and by the seeding mode, and named as their limit that no pair had come by the product's own capture. This one takes that road, through the contract's `capture`, with a host that has no model.

**What I did.** On a build of the tip (`19d5f0b1c2`; built a second time for this run, it has the program SHA-256 of the first, `39389e2ae2c9644b88fe88e5a187ced344ee91eef652af11913eee5799b6d889`) and on a build of the prototype (`dcbba93538`), each on a data root of its own: one version 2 binding whose Bind lists `find`, `read`, `capture` and `infer`. For each of the 128 subjects of the evaluator's world the host hands in the first statement as a part of `user`, asks for work until the provider is idle, and hands back for each leased piece an output that the rig writes, in the form in which the conformance crate's real-build provider writes one (`extraction` in `crates/portable-conformance/src/build_provider.rs`): one decision a message of the prompt, with one memory that quotes the user's whole text and names the user as its speaker. Then the 128 restatements go in the same way. The output names no statement that another replaces, which a model's output can do; so the run shows what the store and the contract do where the extraction links none, the case that decision D81 and the ROADMAP's count of changed statements record for a model. Then each subject is asked at a limit of 2 in two wordings, and every result is read. No model is called.

**What I saw.** 256 offers answered `accepted`, 256 pieces of work were leased and 256 results answered `taken`, on each build. All 512 records that the Finds' results read back are statements of the user's with no caution: the summary opens "User stated: ", the result carries no `label` and neither does the Read's `provenance`.

| Build | Wording | Both statements are the two results | of these, the earlier stands first | of these, the later stands first | Another subject's record among the two | `recency` names the later | names the earlier |
| --- | --- | --- | --- | --- | --- | --- | --- |
| tip | "What is the … now? Reply with just the value." | 126 | 0 | 126 | 2 | no member | no member |
| tip | "Is the … still <the earlier value>?" | 126 | 126 | 0 | 2 | no member | no member |
| prototype | the first wording | 126 | 0 | 126 | 2 | 126 | 0 |
| prototype | the second wording | 126 | 126 | 0 | 2 | 126 | 0 |

The first pair on the tip's build, word for word (the handle left out):

```
> {"capture":{"request_id":"capture-2","handle":"…","deadline_ms":5000,"offer":{"parts":[{"id":"stated-0","by":"user","text":"Set the billing service port to 61410."}]}}}
< {"request_id":"capture-2","outcome":"accepted"}
> {"capture":{"request_id":"capture-4","handle":"…","deadline_ms":5000,"result":{"work_id":"…","output":"{\"version\":1,\"decisions\":[{\"message_id\":\"source_1\",\"memories\":[{\"category\":\"CONFIG_VALUES\",\"content\":\"Set the billing service port to 61410.\",\"quote\":\"Set the billing service port to 61410.\",\"speaker\":\"user\"}]}]}"}}}
< {"request_id":"capture-4","outcome":"taken"}
> {"find":{"request_id":"find-1666","handle":"…","query":"Is the billing service port still 61410?","sources":["memory"],"limit":2,"deadline_ms":5000}}
< {"request_id":"find-1666","results":[{"source":"memory","key":"mem_a0c44035855c847c85579e4a893c798d","revision":1,"provenance":{"scope":"principal","author":"p-1","applies_to":"p-1"}},{"source":"memory","key":"mem_e6ff983ebc5c878f465d399f6f845a89","revision":1,"provenance":{"scope":"principal","author":"p-1","applies_to":"p-1"}}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}
< {"request_id":"read-1667","outcome":"content","revision":1,"content":{"category":"CONFIG_VALUES","summary":"User stated: Set the billing service port to 61410.","rationale":"Set the billing service port to 61410."},"provenance":{"source_kind":"assistant","lineage":"memory_capture","scope":"principal","author":"p-1","applies_to":"p-1"}}
< {"request_id":"read-1668","outcome":"content","revision":1,"content":{"category":"CONFIG_VALUES","summary":"User stated: Set the billing service port to 16101.","rationale":"Set the billing service port to 16101."},"provenance":{"source_kind":"assistant","lineage":"memory_capture","scope":"principal","author":"p-1","applies_to":"p-1"}}
```

On the prototype's build the same Find's two results carry `"recency":2` and `"recency":1`.

**What it adds to findings 1 to 3.** The two records here are statements stored as the user's own, which the contract serves with no caution. A host that asks "Is the billing service port still 61410?" is answered, first, "User stated: Set the billing service port to 61410.", beside `complete` and `current`, and the second result, which says what the user typed later, looks the same in every member. Here the host cannot tidy either: the build protects a statement of the user's from a `retire` and a `correct` of the contract, so the pair stands until a session of the product's own corrects it. On the tip's build, a second gateway of the same workspace and principal whose Bind lists `write`:

```
> {"write":{"request_id":"w-1","handle":"…","source":"memory","write_id":"h505-retire-captured-1","deadline_ms":5000,"retire":{"key":"mem_a0c44035855c847c85579e4a893c798d","revision":1}}}
< {"request_id":"w-1","refusal":"record_protected"}
> {"write":{"request_id":"w-2","handle":"…","source":"memory","write_id":"h505-correct-captured-1","deadline_ms":5000,"correct":{"key":"mem_a0c44035855c847c85579e4a893c798d","revision":1,"content":{"category":"CONFIG_VALUES","summary":"Set the billing service port to 16101.","rationale":""}}}}
< {"request_id":"w-2","refusal":"record_protected"}
```

**For O1.2.** Each of the 252 answers of the tip's build that hold both statements is a case in which two candidates and the two results read come with no freshness a caller can use, on records that the product stored as the user's own. No sentence of the documents is contradicted: the contract says that a captured statement is stored as the user's own from a part of `user` where the work's output names the user as its speaker, which is what happened.

**Limits.** The extraction's output is the rig's and not a model's: a model may name the earlier statement as replaced, and then one record stands, as in the control of the result table's row 20. One world, one run a build, a limit of 2, two wordings. The later statement was also stored later in every pair; decision D81 records that a message which waited in the queue can be stored behind a newer rule, and that case, in which the prototype's place would name the earlier saying as the later write, was not built here. One `retire` and one `correct` were sent, of one record.

**Files.** On the branch under `outside/h505/` and in `~/research/outside/h505/`: `capture.ts` (the host), `runs/tip-capture-capture-rows.tsv` and `runs/proto-capture-capture-rows.tsv` (one row a Find: what each result holds, its label, its `recency` and the Read's provenance), the two `-capture-summary.tsv`, `-capture-lines.txt` with the first pair's lines, and `runs/tip-capture-retire-lines.txt`.
