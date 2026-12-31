OUTSIDE use: table 1, the decision's ids at every door

## What I need

Nothing. This is the result table of an outside seat's bet, filed ahead of the result note.

## What I have

Seat h429 (use, ergonomics; the source's statement O5.5), host x86_64 by `uname -m`. Build: the default branch at `0826bd0a30d993465cb880482994c2e49a7394cc`, debug profile, built by the header of `packages/e2e-tests/scripts/typed-walk.ts`. Instrument: `packages/e2e-tests/scripts/h429-ids.ts` on `eid-outside/eid-1/outside-h429-ergonomics`: the typed walk's fixture daemon and scripted model, Pi over its RPC mode, OpenCode 1.19.6 over its server, the gateway's tool mode (`eidnara-host gateway --tools`, version 1, `existing_project` true), and the example `resumed_task`. Run 3: `TMPDIR=<dir> H429_OUT=<records> bun scripts/h429-ids.ts`, 10:09 to 10:20 UTC on 31 December, exit 0, four cells (Pi first and OpenCode first; at a checkout's root and in a folder with no repository), 1,200 answers: 784 of the two harnesses, 392 of the tool mode, 24 of the host's task. Records: `~/research/outside/h429/run3/<cell>.json`, every answer whole; the table is `scripts/table-compact.jq` over them. Run 1 (one cell, steps 1 to 6) and the cells of run 2 read the same in the steps they share.

**The steps of a cell.** 1: the decision (value `zq17`) typed in the first harness and stored; the tool mode's Find; the host's task begun and stopped half way. 2: the daemon restarted; the other harness. 3: the correction (`kw83`) typed there and stored. 4: the daemon restarted; the first harness; the host's task started again. 5: a second correction (`pm29`) typed in the first harness. 6: the daemon restarted; the other harness. 7: the ids as a person copies them, in both harnesses. 8: a session two levels below the place (`docs/plans`), in both harnesses, and the tool mode bound there. 9: `mark_stale <newest id> --yes` in OpenCode, the daemon restarted. 10: the decision typed again in OpenCode, the daemon restarted. 11: `explicit_reject <its id> --yes` in OpenCode, the daemon restarted. 12: the way back from the rejection, typed in Pi.

**The ids handed in.** `first`: the id that the first harness's list showed for the decision; it is the `key` of every Find, in 4 of 4 cells and through revisions 1 to 4. `newest`: the id that the lists show behind the last correction. `middle`: the id of the first correction, once a second one stands. `restated`: the id of the decision typed again in step 10. `none`: the bare `list`. A `mark_stale` is typed without `--yes` unless the row says so; Pi's dialog is declined. The tool mode's `memory_read` is sent under each id with every revision that a Find has given so far and with 0 and 1.

**The columns.** `stands`: in how many of the answers the value of the rule that stands at that step is shown (`zq17` in steps 1, 2 and 10 to 12, `kw83` in 3 and 4, `pm29` in 5 to 9), of the answers asked. The last column gives the kind of the answers with their count; "each:" means that every id of the row was answered so.

| step | reader | door | id handed in | stands | answers |
|---|---|---|---|---|---|
| 1 | Pi, OpenCode | list | first, none | 8/8 | each: the row 4 |
| 1 | Pi, OpenCode | mark_stale | first | 4/4 | asks to confirm 4 |
| 1 | Pi, OpenCode | show | first | 4/4 | the row and its source 4 |
| 1 | host's task | first start | none | 0/4 | stopped half way 4 |
| 1 | tool mode | memory_find | none | 0/4 | one result 4 |
| 1 | tool mode | memory_read | the Find's key | 4/8 | changed, with key and revision 4; content 4 |
| 2 | Pi, OpenCode | list | first, none | 8/8 | each: the row 4 |
| 2 | Pi, OpenCode | mark_stale | first | 4/4 | asks to confirm 4 |
| 2 | Pi, OpenCode | show | first | 4/4 | the row and its source 4 |
| 3 | Pi, OpenCode | list | first | 4/4 | earlier version, answer for the newest 4 |
| 3 | Pi, OpenCode | list | newest, none | 8/8 | each: the row 4 |
| 3 | Pi, OpenCode | mark_stale | newest | 4/4 | asks to confirm 4 |
| 3 | Pi, OpenCode | mark_stale | first | 4/4 | replaced, needs no mark 4 |
| 3 | Pi, OpenCode | show | first | 4/4 | earlier version, answer for the newest 4 |
| 3 | Pi, OpenCode | show | newest | 4/4 | the row and its source 4 |
| 3 | tool mode | memory_find | none | 0/4 | one result 4 |
| 3 | tool mode | memory_read | newest | 0/12 | changed, with key and revision 12 |
| 3 | tool mode | memory_read | the Find's key | 4/12 | changed, with key and revision 8; content 4 |
| 4 | Pi, OpenCode | list | first | 4/4 | earlier version, answer for the newest 4 |
| 4 | Pi, OpenCode | list | newest, none | 8/8 | each: the row 4 |
| 4 | Pi, OpenCode | mark_stale | newest | 4/4 | asks to confirm 4 |
| 4 | Pi, OpenCode | mark_stale | first | 4/4 | replaced, needs no mark 4 |
| 4 | Pi, OpenCode | show | first | 4/4 | earlier version, answer for the newest 4 |
| 4 | Pi, OpenCode | show | newest | 4/4 | the row and its source 4 |
| 4 | host's task | second start | none | 4/4 | status 0, a result 4 |
| 4 | tool mode | memory_find | none | 0/4 | one result 4 |
| 4 | tool mode | memory_read | newest | 0/12 | changed, with key and revision 12 |
| 4 | tool mode | memory_read | the Find's key | 4/12 | changed, with key and revision 8; content 4 |
| 5 | Pi, OpenCode | list | first, middle | 8/8 | each: earlier version, answer for the newest 4 |
| 5 | Pi, OpenCode | list | newest, none | 8/8 | each: the row 4 |
| 5 | Pi, OpenCode | mark_stale | newest | 4/4 | asks to confirm 4 |
| 5 | Pi, OpenCode | mark_stale | first, middle | 8/8 | each: replaced, needs no mark 4 |
| 5 | Pi, OpenCode | show | first, middle | 8/8 | each: earlier version, answer for the newest 4 |
| 5 | Pi, OpenCode | show | newest | 4/4 | the row and its source 4 |
| 5 | host's task | second start | none | 4/4 | status 0, a result 4 |
| 5 | tool mode | memory_find | none | 0/4 | one result 4 |
| 5 | tool mode | memory_read | the Find's key | 4/16 | changed, with key and revision 12; content 4 |
| 5 | tool mode | memory_read | middle, newest | 0/32 | each: changed, with key and revision 16 |
| 6 | Pi, OpenCode | list | first, middle | 8/8 | each: earlier version, answer for the newest 4 |
| 6 | Pi, OpenCode | list | newest, none | 8/8 | each: the row 4 |
| 6 | Pi, OpenCode | mark_stale | newest | 4/4 | asks to confirm 4 |
| 6 | Pi, OpenCode | mark_stale | first, middle | 8/8 | each: replaced, needs no mark 4 |
| 6 | Pi, OpenCode | show | first, middle | 8/8 | each: earlier version, answer for the newest 4 |
| 6 | Pi, OpenCode | show | newest | 4/4 | the row and its source 4 |
| 7 | Pi, OpenCode | list | the key in capitals | 8/8 | earlier version, answer for the newest 8 |
| 7 | Pi, OpenCode | list | an id that no memory has, the first twelve characters of the key, the key and its revision, the key in backquotes, the key in the quotes of the task's line, the key with the comma of the task's line, the key without mem_, the message that show named, the newest id with the period of the sentence that names it, the newest id with the semicolon of the sentence that names it, the session that show named | 0/88 | each: no memory has it 8 |
| 7 | Pi, OpenCode | list | the first twelve characters of the newest id, the newest id in capitals | 16/16 | each: the row 8 |
| 7 | Pi, OpenCode | mark_stale | an id that no memory has, the first twelve characters of the key, the first twelve characters of the newest id, the key in backquotes, the key in capitals, the key in the quotes of the task's line, the key with the comma of the task's line, the key without mem_, the message that show named, the newest id in capitals, the newest id with the period of the sentence that names it, the newest id with the semicolon of the sentence that names it, the session that show named | 0/104 | each: refused, not_found 8 |
| 7 | Pi, OpenCode | mark_stale | the key and its revision | 0/8 | usage 8 |
| 7 | Pi, OpenCode | show | an id that no memory has, the first twelve characters of the key, the first twelve characters of the newest id, the key in backquotes, the key in capitals, the key in the quotes of the task's line, the key with the comma of the task's line, the key without mem_, the message that show named, the newest id in capitals, the newest id with the period of the sentence that names it, the newest id with the semicolon of the sentence that names it, the session that show named | 0/104 | each: no memory has it 8 |
| 7 | Pi, OpenCode | show | the key and its revision | 0/8 | usage 8 |
| 8 | OpenCode | list | first, newest, none | 0/12 | each: no memory to list 4 |
| 8 | OpenCode | mark_stale | first, newest | 0/8 | each: refused, not_found 4 |
| 8 | OpenCode | show | first, newest | 0/8 | each: no memory has it 4 |
| 8 | Pi | list | first | 2/4 | earlier version, answer for the newest 2; no memory to list 2 |
| 8 | Pi | list | newest, none | 4/8 | each: no memory to list 2; the row 2 |
| 8 | Pi | mark_stale | newest | 2/4 | asks to confirm 2; refused, not_found 2 |
| 8 | Pi | mark_stale | first | 2/4 | refused, not_found 2; replaced, needs no mark 2 |
| 8 | Pi | show | first | 2/4 | earlier version, answer for the newest 2; no memory has it 2 |
| 8 | Pi | show | newest | 2/4 | no memory has it 2; the row and its source 2 |
| 8 | tool mode | memory_find | none | 0/4 | no result 2; one result 2 |
| 8 | tool mode | memory_read | the Find's key | 2/16 | changed, with key and revision 6; content 2; missing 8 |
| 8 | tool mode | memory_read | middle, newest | 0/32 | each: changed, with key and revision 8; missing 8 |
| 9 | OpenCode | mark_stale --yes | newest | 0/4 | applied 4 |
| 9 | Pi, OpenCode | list | first, middle | 16/16 | each: earlier version, answer for the newest 8 |
| 9 | Pi, OpenCode | list | newest, none | 16/16 | each: the row 8 |
| 9 | Pi, OpenCode | show | first, middle | 16/16 | each: earlier version, answer for the newest 8 |
| 9 | Pi, OpenCode | show | newest | 8/8 | the row and its source 8 |
| 9 | host's task | second start | none | 0/4 | status 1 4 |
| 9 | tool mode | memory_find | none | 0/4 | one result, labelled outdated 4 |
| 9 | tool mode | memory_read | the Find's key | 4/16 | changed, with key and revision 12; content, labelled outdated 4 |
| 9 | tool mode | memory_read | middle, newest | 0/32 | each: changed, with key and revision 16 |
| 10 | Pi, OpenCode | list | first, middle, newest | 24/24 | each: earlier version, answer for the newest 8 |
| 10 | Pi, OpenCode | list | none | 12/12 | the row 12 |
| 10 | Pi, OpenCode | list | restated | 8/8 | the row 8 |
| 10 | Pi, OpenCode | show | first, middle, newest | 24/24 | each: earlier version, answer for the newest 8 |
| 10 | Pi, OpenCode | show | restated | 8/8 | the row and its source 8 |
| 10 | host's task | second start | none | 4/4 | status 0, a result 4 |
| 10 | tool mode | memory_find | none | 0/4 | one result 4 |
| 10 | tool mode | memory_read | the Find's key | 4/20 | changed, with key and revision 16; content 4 |
| 10 | tool mode | memory_read | middle, newest, restated | 0/60 | each: changed, with key and revision 20 |
| 11 | OpenCode | explicit_reject --yes | restated | 0/4 | applied 4 |
| 11 | Pi, OpenCode | list | first, middle, newest, none, restated | 0/40 | each: no memory to list 8 |
| 11 | Pi, OpenCode | show | first, middle, newest, restated | 0/32 | each: no memory has it 8 |
| 11 | host's task | second start | none | 0/4 | status 1 4 |
| 11 | tool mode | memory_find | none | 0/4 | no result 4 |
| 11 | tool mode | memory_read | middle, newest, restated, the Find's key | 0/80 | each: missing 20 |
| 12 | Pi | list | none | 4/4 | the row 4 |
| 12 | Pi | mark_stale | restated | 0/4 | applied 4 |
| 12 | Pi | mark_stale | first | 0/4 | refused, not_found 4 |
