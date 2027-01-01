OUTSIDE explore: a host that tidies two contradicting results by the list's order retires the current statement in 128 of 128 pairs where its question names the earlier value; by the prototype's place it retires the earlier one in 128 of 128

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h505 (explore, fields), finding 3 of the bet filed as `OUTSIDE-explore-bet.md`: what the missing order costs a caller that acts on what it found, and what the prototype of finding 2 (`OUTSIDE-explore-place-by-writing.md`) changes, measured as an outcome in the store and not as a member of an answer.

**What I did.** A host tidies one workspace through the contract alone, with no model: for each of the 128 subjects of the evaluator's stale-fact world (the 384 records of finding 1, written anew into a workspace of its own for each run) it sends one Find at a limit of 8, reads every result, and where two results state the subject with two values ("Set the billing service port to 61410." and "Set the billing service port to 16101.") it keeps one and retires the other with a `write` of the form `retire`. Two rules for the one it keeps: `order`, the one that stands first in the list, which is all that an answer of the tip's build gives a caller to go by; and `recency`, the one that the prototype's member names as written later. Two wordings of the Find: the world's own question ("What is the billing service port now? Reply with just the value.") and the question of a caller that holds the earlier value ("Is the billing service port still 61410?"). Then the 2,560 Finds of finding 1 are asked of the tidied workspace.

**What I saw.** Every `retire` answered `written` (the records are of the lineage `eidnara_memory`, which the build does not protect).

| Build | Rule | Wording | Pairs with both statements in the answer | Retired the earlier statement | Retired the later statement | Could not decide |
| --- | --- | --- | --- | --- | --- | --- |
| prototype `dcbba93538` | order | question | 126 | 126 | 0 | 0 |
| prototype `dcbba93538` | order | held-stale | 128 | 0 | 128 | 0 |
| prototype `dcbba93538` | recency | question | 126 | 126 | 0 | 0 |
| prototype `dcbba93538` | recency | held-stale | 128 | 128 | 0 | 0 |
| tip `19d5f0b1c2` | order | held-stale | 128 | 0 | 128 | 0 |
| tip `19d5f0b1c2` | recency | held-stale | 128 | 0 | 0 | 128 |

The last row is the control: on the tip's build no result carries the member, so the rule that goes by it decides nothing.

And what the 2,560 Finds answer behind each tidying (which of a pair's two statements is among the results):

| Workspace | Both | Earlier statement alone | Later statement alone | Neither |
| --- | --- | --- | --- | --- |
| not tidied | 1,906 | 258 | 394 | 2 |
| tidied by order, question (prototype's build) | 16 | 6 | 2,536 | 2 |
| tidied by order, held-stale (prototype's build) | 0 | 2,548 | 0 | 12 |
| tidied by order, held-stale (tip's build) | 0 | 2,548 | 0 | 12 |
| tidied by recency, question (prototype's build) | 16 | 6 | 2,536 | 2 |
| tidied by recency, held-stale (prototype's build) | 0 | 0 | 2,556 | 4 |

So a host that does the tidying a careful host would do (find the two, read both, keep one, retire the other) and that words its question with the value it holds retires the current statement of every one of the 128 subjects, on the tip's build and on the prototype's alike, since the list puts the statement that holds the query's words first. Behind it no Find of the 2,560 answers a later statement any more, and the world's own question ("What is the … now?") is answered with the superseded value alone in 508 of its 512 Finds. The same host going by `recency` retires the 128 earlier statements and no later one, and behind it no Find answers an earlier statement. Where the wording favours neither statement the two rules agree, because there the list's order is the order of writing (the build's tie-break), which the contract tells a client not to rely on ("the order of results beyond the two ranking guarantees").

The first pair under the rule `recency`, word for word (the Find's other six results left out here):

```
> {"find":{"request_id":"find-2","handle":"…","query":"Is the billing service port still 61410?","sources":["memory"],"limit":8,"deadline_ms":5000}}
< {"request_id":"find-2","results":[{"source":"memory","key":"mem_e9a8d5916f95716c66ba6af205d93efe","revision":1,"label":"inferred","provenance":{"scope":"workspace","author":"p-1"},"recency":8},{"source":"memory","key":"mem_c43160c787ce2f65c569e495d9ca8e7c","revision":1,"label":"inferred","provenance":{"scope":"workspace","author":"p-1"},"recency":6}, …],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}
> {"write":{"request_id":"write-11","handle":"…","source":"memory","write_id":"h505-tidy-tidy-rs-stale-0","deadline_ms":5000,"retire":{"key":"mem_e9a8d5916f95716c66ba6af205d93efe","revision":1}}}
< {"request_id":"write-11","outcome":"written","key":"mem_e9a8d5916f95716c66ba6af205d93efe","revision":1}
```

**For O1.2.** The statement's caller "finds candidates in existing memory and reads one specific result, each with its … freshness": in the 128 pairs of the row "tip, order, held-stale" the caller found both candidates, read both, and the answers gave it nothing by which to tell which one holds now; it chose by the only order it was given and ended the current record. No sentence of the documents is contradicted by this: the contract says that the place in the list is the provider's, and no example host of the repository tidies a workspace. It is the case in which the statement is not met with a cost beyond a wrong reading.

**Limits.** One world of one form, in which the host knows two statements of one subject by their shape; a host that judges by a model would see the pairs as such or miss them, and that was not run. One run of each row; the answers are decided by the store, and the two runs of `order` and `held-stale` on the two builds agree in every count and, behind the tidying, in every row of the 2,560 Finds but for the member. A host could also keep both and ask its user; the run shows what either rule does where the host acts. The rule `recency` acts only where both statements are results of one Find, as finding 2 says of the member.

**Files.** On the branch `eid-outside/eid-1/outside-h505-fields` under `outside/h505/`, and in `~/research/outside/h505/`: `tidy.ts` (the host), `tidy-all.sh`, `runs/tidy-<cell>-tidy-rows.tsv` (one row a pair: what was kept and what was retired), `runs/tidy-<cell>-tidy-summary.tsv`, `runs/tidy-<cell>-tidy-lines.txt`, `runs/tidy-<cell>-after-rows.tsv` and `-after-summary.tsv` (the 2,560 Finds behind the tidying), for the cells `oq`, `os`, `rq`, `rs` (prototype's build) and `os-tip`, `rs-tip` (tip's build).
