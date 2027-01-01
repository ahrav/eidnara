OUTSIDE explore: the person's prompt, its must-nots by runs (13 held, 2 not) and what the prototype leaves open

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h484 (explore, fields; for the source's statement O5.2), host x86_64, the prototype of `OUTSIDE-explore-a-prompt-is-the-persons-word` at the head `0ff280c698` of `eid-outside/eid-1/outside-h484-fields` (debug build `51b8fb57…`, daemon on a development payload, data root of the seat's own). Each row below is a run of the seat's client against that daemon; the transcripts stand under `outside/h484/out/` on the branch (`p4-proto.txt`, `p4-squat.txt`, `p4-mustnots.txt`, `p4-secret.txt`, `p4-mark.txt`, `p4-extra.txt`, each with its table as `.table.json`). Markers are made-up words, one a case.

**Must-nots that held.**

| the prototype must not | what I did | what I saw |
| --- | --- | --- |
| let a tool call reach the person's road | `tools/call` of `remember` and of `mark_stale` | `{"code":-32602,"message":"Unknown tool"}`, 2 of 2; in the seat's test a session's block still holds the statement behind the second |
| let the model's `write` change the person's statement | a contract `correct` and `retire` of its pair, version 2, `write` listed | `record_protected`, 2 of 2, on the tip's daemon and on the prototype's |
| let the model take the statement's identity first | a contract `put` under the `write_id` that the prompt's line names, same content, ahead of the hand-in | two records, two keys; the person's reads `memory_capture` with no label, the model's `eidnara_memory` with `inferred` |
| list a prompt on a binding that cannot write | a launch of version 1; a launch without `write` | `"capabilities":{"tools":{}}`; `prompts/list` and `prompts/get`: `Method not found`, as the default branch answers |
| store under a switch that is off | `{ "memory": { "enabled": false } }` in the user file, then a hand-in, then the switch on again | `{"code":-32001,"message":"Not recorded: the binding does not allow it, or memory is off for the workspace"}`; found afterwards: 0 |
| store into an archived workspace | `eidnara-host workspace archive`, a hand-in, `restore`, the hand-in again | `-32001`; behind the restore: recorded |
| serve another workspace | a Find from a server bound to a second workspace of the data root | 0 results |
| keep a value that the redaction knows | a statement with a made-up value of an access key id's shape (`AKIA` and 16 of `A-Z2-7`) | the Read serves `User stated: Sign the release with the key id <AWS_ACCESS_KEY_ID_REDACTED> (…)`; the gateway's logs hold the value 0 times; a contract `put` of the same words reads the same mask |
| double a statement | the same words twice, with other white space, and from two servers at once | one key each time; 1 found |
| take a text past the contract's bound | 134,400 bytes | `Invalid params`; found 0 |
| take one word or a client's placeholder | `Always`; `$1` as OpenCode sends it | `-32602`, "Not recorded: the statement is one word. […]"; the store's tip does not move (the seat's test) |
| bring an erased statement back | `eidnara-host workspace erase-record --key <its key>`, then the same words again | the erase answers `{"cause":"claim_artifacts","joined":[],"state":"pending"}` and, sent again, `{"joined":[],"state":"done"}`; both of the statement's rows read `[redacted:operator]`; `strings` over the two stores and their logs finds the marker 0 times; the hand-in again: `{"code":-32003,"message":"Not recorded: a statement of these words was erased from the workspace, and the same words are not taken again"}` |
| write the words or the write's id into the log | the server's log of each run | `answered` lines with the outcome alone; the `write_id` and the statement stand in none |

**Must-nots that did not hold.**

1. *The prompt is listed where the switch is off.* With memory off in the user file the handshake still reads `"capabilities":{"prompts":{},"tools":{}}` and `prompts/list` lists both prompts; the refusal comes at the hand-in. The tool mode reads the switch when the binding is made (README, "The memory switch"), so it could list no prompt then. Where: `bind` in `crates/portable-gateway/src/tools.rs` decides `states` from the launch and the bound answer alone.
2. *The answer's message holds a secret as it was typed.* The record is masked, the message that goes to the harness and its model is the person's text whole ("Sign the release with the key id `AKIA` and its 16 made-up characters […]"), and it says "recorded" without saying that a value was taken out. The person typed it into their own harness, so nothing new leaves; but the product's own notice for a masked value (#2204) is not given. Where: `stated` in the same file builds the message from the hand-in, not from a Read of the record.

**What the prototype leaves open, each seen in a run or in the store.**

| open point | what shows it |
| --- | --- |
| whose row it is | handed in under the principal `me`, the statement is found by a launch of the principal `you` (1 result) and by a launch of version 1 (1 result): `record_reviewed_sentence` writes the project's shared row. Capture on a route that names a principal keeps a typed statement for that name (`write_row` in `crates/daemon/src/memory_capture.rs`). The same words handed in as `me` and as `you` are two shared records (`p4-extra.txt`). |
| the record's own words about itself | the stored rationale reads `"recorded_by":"change_detection"`, `"session":"gw-08d8147b…"` (the gateway's route) and `"message":"mem_cff78d2c…"` (an id the gateway made). The first is the reviewer's word, the other two name no session and no message of a harness. What `/eidnara-forget`, a deleted session, the named files and the session review make of such a row I did not run. |
| two statements that contradict | "Indent with tabs (…)." and then "Indent with four spaces and never with tabs (…)." both stand with no label. Capture's reading would have let the second replace the first; no model reads a hand-in. The person's mark on the first is the cure the prototype has. |
| the words of an erased statement | not taken again (row above): the write's identity is the digest of the words, and the daemon refuses the identity of a commit whose text was erased. A person who erased a rule and wants it back has to word it anew. |
| no way back from a mark | `mark_stale` through the prompt has no counterpart that ends the mark; the plugins' command judges a way back (`judgeWayBack` in `memory-mark-command.ts`). Not built, not run. |
| one word for two roads | the launch's `write` switches the person's prompts on, and behind #2080 the model's `memory_write` too. |
| the category | every hand-in is `USER_DIRECTIVES`; capture's reading sorts a typed sentence into one of its categories and can split a message into several rules. A hand-in is one record, word for word. |
| the boundary | an agent with a shell as the daemon's user reaches the prompt by starting a server itself (`OUTSIDE-explore-prompt-by-host`, cell `c7`): the README's "No boundary" bullet holds for the prompt as for the tools. |

**What I would change.** In the ticket of the first request, beside its four points: the two must-nots above (no prompt listed where the binding was made with memory off; the message is built from what the record holds, with the product's notice where a value was masked), a road of the daemon's own that keeps the statement for the binding's principal and names the prompt as what recorded it, and a second identity for a statement that was erased and is stated again.

**Counts.** Must-nots run: 15. Held: 13. Not held: 2, both of the gateway's half, neither stores anything it should not. Open points: 8.

**Limits.** A debug build, a development payload, no model, no search index, so every Find is the gateway's scan. One data root, one run a row; the rows of the first table were run twice, with two markers, with equal results but for the erase, whose first answer was `pending` both times. The erase's reach into a session's stored history (which the command's own line on standard error names as out of its reach) was not looked at: a server of the tool mode has no session history in the store.
