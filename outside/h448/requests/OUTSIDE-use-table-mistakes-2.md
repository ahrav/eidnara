OUTSIDE use: table of mistakes, part 2: 39 mistakes in the steps that version 2 adds (write, again, reach, end)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h448 (use, ergonomics; O4.4), host x86_64 by `uname -m`, default branch at `0c8b9e4804`, debug build, 31 December at 16:35 UTC. The first table (`OUTSIDE-use-table-mistakes`) drew its mistakes in a case of version 1 and named that as its limit. This one takes two shared-case files of version 2's directory as they stand in the tree and changes one thing a row: W is `shared-case-2-second-harness-write.json` (10 steps: a `write` and its second send), E is `shared-case-3-fresh-run-behind-an-end.json` (25 steps: two `reach` and an `end`). Each row is one `sed` line of `outside/h448/mistakes-v2.sh` on the branch, loaded by `load_cases` and, where the loader takes it, run on `ScriptedProvider::optional_operations().with_write()` (`h448-author <dir> write`, built from the tip's crate). Each row ran once. Words word for word: `outside/h448/records/mistakes-v2/<id>.txt`; the table: `table.tsv` there; the same on the prototype: `records/mistakes-v2-prototype/`.

**Counts.** 39 mistakes and the two files as they stand. The loader refused 38 and took 1 (w19, a `put` with no author, which the grammar allows; it passes).

- Of the 38 refusals every one names the file; 11 give a line and a column, 26 a step, and 1 gives no place (e08). 6 list the words that would be right (w01, w07, w16, w18, e01, e07).
- 13 refusals are one sentence for six causes: `no answer to this `write` (or `reach`, `end`), which the binding does not allow, is Written { memory: "template" }` (or `Reached`, `Ended`). The cause is a gateway that no Bind names (w17, e18, e19), a Bind that does not ask the operation (w03, e05, e09), the other gateway (w04), a misspelled source or alias (w12, e04, e15), a Bind of version 1 (w14, e16), or the `end` that the case itself sent (e14). None of the 13 names its cause, and three speak of "the binding" where there is none. This is the class of `OUTSIDE-use-refusal-names-a-source-where-a-gateway-is-wrong`, wider under version 2; the expectation stands in them as Rust prints it (`Written { memory: "template" }`), not as the file writes it (`{"written": {"memory": "template"}}`).
- e08: the `end` names the alias `shard` where the `reach` mapped `shared`. The loader takes the `end` and refuses the case with `a Find of an alias that a `reach` mapped joins no other Find`: no step, and the two Finds that it means stand at steps 11 and 19 of 25, behind the `end` at step 10, which is the line that is wrong.
- e17 is refused twelve steps behind its cause (the `end` sent on the gateway that keeps the grant, step 10; the refusal names a Read at step 22), with words that are true of that Read.

**Columns.** As in the first table: id | the mistake | refused or taken | five marks (names the entry; line and column; step; holds the wrong word; holds the right word) | the words behind the entry's path.

```
w00 | W as it stands in the tree | taken | ----- | scripted provider: pass 
w01 | the member write_id written writeid | refused | yynyy | unknown field `writeid`, expected one of `gateway`, `source`, `write_id`, `deadline_ms`, `form`, `handle_of`, `name`, `expect` at line 10 column 360
w02 | a write with no write_id | refused | yyn-y | missing field `write_id` at line 10 column 321
w03 | the Bind of the writing gateway does not ask write | refused | ynyyy | step 6: no answer to this `write`, which the binding does not allow, is Written { memory: "template" }
w04 | the write sent on the gateway whose Bind asks no write | refused | ynyny | step 6: no answer to this `write`, which the binding does not allow, is Written { memory: "template" }
w05 | again names a write that no step names (corection) | refused | ynyyn | step 7: "corection" names no earlier `write` of `memory` that was written, and whose workspace no delete took since, which alone is sent again
w06 | the first write has no name, and again names it | refused | ynyyy | step 7: "correction" names no earlier `write` of `memory` that was written, and whose workspace no delete took since, which alone is sent again
w07 | the form correct written corect | refused | yynyy | unknown variant `corect`, expected one of `put`, `correct`, `retire`, `refer` at line 10 column 360
w08 | the content of the write has no rationale | refused | yyn-y | missing field `rationale` at line 10 column 304
w09 | the write expects written and names no memory | refused | yyn-y | missing field `memory` at line 10 column 341
w10 | the write expects written of a memory no step states (templat) | refused | ynyyn | step 6: the `write` sends the key of another memory than "templat"
w11 | the write corrects a memory no step states (templat) | refused | ynyyn | step 6: "templat" is not declared before this step
w12 | the write names the source memroy | refused | ynyny | step 6: no answer to this `write`, which the binding does not allow, is Written { memory: "template" }
w13 | a write with no deadline_ms | refused | yyn-y | missing field `deadline_ms` at line 10 column 340
w14 | the writing gateway binds version 1 | refused | ynyyy | step 6: no answer to this `write`, which the binding does not allow, is Written { memory: "template" }
w15 | the Read behind the write expects content at the first pair | refused | ynyyn | step 8: content names the memory read at its latest pair
w16 | the expectation written spelled writen | refused | yynyy | unknown variant `writen`, expected one of `written`, `changed`, `written_reference`, `changed_reference`, `missing`, `denied`, `unavailable`, `refused` at line 10 column 360
w17 | the write names a gateway that no Bind names (secnd) | refused | ynyny | step 6: no answer to this `write`, which the binding does not allow, is Written { memory: "template" }
w18 | the second send states a deadline of its own | refused | yynyy | unknown field `deadline_ms`, expected one of `gateway`, `again`, `expect` at line 11 column 126
w19 | the put names no author | taken | ----- | scripted provider: pass 
w20 | the second send one step ahead of the write it names | refused | ynyy- | step 6: "correction" names no earlier `write` of `memory` that was written, and whose workspace no delete took since, which alone is sent again
e00 | E as it stands in the tree | taken | ----- | scripted provider: pass 
e01 | a reach expects reach, not reached | refused | yynyy | unknown variant `reach`, expected one of `reached`, `denied`, `refused` at line 8 column 106
e02 | an entry of a reach names no workspace | refused | yyn-y | missing field `workspace` at line 8 column 65
e03 | a reach names a workspace no step states (taem) | refused | ynyyn | step 4: "taem" is not declared before this step
e04 | a reach maps the alias shard, and the calls ask shared | refused | ynyny | step 4: no answer to this `reach`, which the binding does not allow, is Reached
e05 | the Bind of the reaching gateway does not ask reach | refused | ynyyy | step 4: no answer to this `reach`, which the binding does not allow, is Reached
e06 | the reach left out, the Find of the alias expects a result | refused | ynyyy | step 4: "pump" lies in another workspace than the binding's, and no alias reaches it
e07 | an end expects end, not ended | refused | yynyy | unknown variant `end`, expected one of `ended`, `denied`, `refused` at line 18 column 66
e08 | the end names the alias shard | refused | ynnny | a Find of an alias that a `reach` mapped joins no other Find
e09 | the Bind of the ending gateway does not ask end | refused | ynyyy | step 10: no answer to this `end`, which the binding does not allow, is Ended
e10 | the Find behind the end expects the alias complete | refused | ynyyy | step 11: a source the binding does not allow answers denied
e11 | a Read behind the end expects content | refused | ynyyn | step 13: content names the memory read at its latest pair
e12 | equal_to names a call that no step names (deneid) | refused | ynyyn | step 13: "deneid" is not declared before this step
e13 | two Reads state the name denied | refused | ynyyn | step 15: "denied" is declared twice
e14 | the reach behind the end expects reached | refused | ynyyn | step 17: no answer to this `reach`, which the binding does not allow, is Reached
e15 | the Bind of the reaching gateway asks memory alone | refused | ynyyn | step 4: no answer to this `reach`, which the binding does not allow, is Reached
e16 | the reaching gateway binds version 1 | refused | ynyyn | step 4: no answer to this `reach`, which the binding does not allow, is Reached
e17 | the end sent on the gateway that keeps the grant | refused | ynyny | step 22: a Read the binding does not allow answers denied
e18 | the end names a gateway that no Bind names (rnu) | refused | ynyny | step 10: no answer to this `end`, which the binding does not allow, is Ended
e19 | the reach names a gateway that no Bind names (rnu) | refused | ynyny | step 4: no answer to this `reach`, which the binding does not allow, is Reached
```

**On the prototype** (`OUTSIDE-use-prototype`, as it stands at the seat's end): 16 of these 41 rows change and no other. The 13 rows of the one sentence end in their cause, e.g. w17 `…: "secnd" holds no binding at this step`, w03 `…: the binding of "second", of version 2, holds ["find", "read"] of ["memory"] at this step`, w14 `…: the binding of "second", of version 1, holds ["find", "read", "write"] of ["memory"] at this step`; e10 and e17 gain the same clause; e08 reads `a Find of an alias that a `reach` mapped joins no other Find: the Finds at steps 11, 19`.

**What a pass leaves unestablished.** Two base files; no mistake in a `capture` step or in `host_references`; a refused file reaches no provider. The taken rows ran on the scripted provider alone: the real build of the tip lists no `write`, so it does not serve W at all, and E as it stands passes there (`records/tip/shared-cases.tsv`).
