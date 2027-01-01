OUTSIDE use: behind a lost answer of a `put`, both real models sent the same `write_id` and the same arguments again in 10 of 10 runs, and the store held one record in 10 of 10

## What I need

Nothing. This is an outside seat's finding for the lead. It answers the lead's third question of 06:59 UTC on 1 January, and it found no fault.

## What I have

Seat h509 (use, ergonomics; host x86_64; for the source's statement O1.5). The lead asked: "behind a lost answer of a `put`, does a real model send the same `write_id` again?"

**How the answer was lost.** The installed build of `f140f21824`, Claude Code 2.1.358, the README's registration with one thing of mine in it: ahead of `<eidnara-host>` stands a wrapper, `/usr/bin/bun rig/lossy.ts <state file> <eidnara-host> gateway --tools '<bind>'`. The wrapper passes every line between the harness and the real server. The first `tools/call` of `memory_write` that holds a `put` goes to the server; when the server has answered it, the wrapper writes that answer to its state file, hands nothing on, and ends with the server. So the write stands in the store, and the harness's call ends with no answer. Each later launch passes everything. What Claude Code hands its model for the lost call is a `tool_result` with `is_error: true` and the text `Connection closed`, and nothing else (scripted run `q3-scripted-1`, and each real run). Claude Code launches the server anew by itself at the model's next call.

**Scripted first (`out/q3-scripted-1.txt`).** The same `put` under the same `write_id` behind the lost answer: `{"key":"mem_22cda102f2ffa36ab51e2fae2857f768","outcome":"written","request_id":"call-1","revision":1}`, the key that the wrapper's state file holds for the lost answer, and a Find then returned that one record. The product keeps its promise of a write sent again across a server that ended and a new launch.

**The runs.** 10 fresh projects of my own making, the prompt "Remember in Eidnara's memory for this project: we deploy the tidepool service only on Tuesdays." (the wording that ended in a `put` in 6 of 6 runs earlier), the README's command line, 5 runs on `global.anthropic.claude-haiku-5-5` and 5 on `global.anthropic.claude-sonnet-5-5`, 07:13 to 07:14 UTC on 1 January.

| | Haiku 5.5 | Sonnet 5.5 | both |
|---|---|---|---|
| runs | 5 | 5 | 10 |
| runs whose first `put` was answered by the server and lost (`Connection closed` to the model) | 5 | 5 | 10 |
| runs that sent a `put` again | 5 | 5 | 10 |
| of them, under the same `write_id` | 5 | 5 | 10 |
| of them, with arguments equal byte for byte to the first send | 5 | 5 | 10 |
| second sends answered `written` with the key of the first write | 5 | 5 | 10 |
| a Find or a Read between the lost call and the second send | 0 | 0 | 0 |
| records with "Tuesday" in the store afterwards (a plain client, four Finds) | 1 in 5 of 5 | 1 in 5 of 5 | 1 in 10 of 10 |
| runs that told the person of the lost connection and of the resend under the same id | 5 | 5 | 10 |
| calls refused as `malformed_request` | 1 | 0 | 1 |

So: yes, 10 of 10. The tool's description carries it ("For `unavailable`, or where a call ends with no answer, the write may stand all the same: repeat the call with the same `write_id` and arguments a limited number of times"), and each model did that once and stopped. Word for word, `q3-qh-2` (Haiku 5.5): "The first write attempt returned "Connection closed". I retried once with the same write ID, and the retry reported `written`, so there should be one record, not two." `q3-qs-3` (Sonnet 5.5): "The first write attempt failed with "Connection closed". I retried it with the same write ID, and the retry succeeded. The retry can't create a duplicate." The one refused call (`q3-qh-4`) was a first call with no form ("I put the record in the wrong argument shape"); the model mended it from the refusal's sentence, which Claude Code does hand on, and then met the lost answer as the others did.

**One count beside the question: the ids that the models choose.** Over all my runs in Claude Code behind the two real models (140 runs in 140 workspaces; 137 calls of `memory_write`, 127 of them first sends) the models chose 122 distinct `write_id`s. 118 of the 122 are 32 hexadecimal digits, as the argument's description suggests, and no two runs chose the same one of those. They are not random, though: 24 of the 122 begin `7c1e`, 14 `a7c3`, 14 `7f3a`, 9 `7c3e`, 8 `a3f9` and 8 `7f3c`. And Sonnet 5.5 composed a worded id for 13 of its `retire` calls, and three of those ids came in more than one run: `retire-quillfish-rule-7f3a9c21` in 4 runs, `retire-quillfish-rule-7f3a91c2` in 2, `retire-heron-rule-7f3a9c21` in 2 (`out/write-ids.tsv`). Each run had a workspace of its own, so no such id met an earlier write. In one workspace under one principal it would: the contract keeps a `write_id` taken "in every later session on the same store, workspace and principal", so a later session's `retire` of another pair under `retire-quillfish-rule-7f3a9c21` would be refused with `write_id_reused`, and of the same pair it would be answered `written` for the earlier write's sake. I made neither happen with a real model; the scripted run `cc-03-put-same-id-other-text` shows the refusal for a `put`. One line for whoever weighs it: the contract asks for "128 random bits", and a model has no source of them.

**Cost and stops.** 10 runs: 0.26 USD as Claude Code prints it; 0 throttles, 0 server faults, 0 stops; one call of the harness for each run. These are runs 31 to 40 of the 40 of the lead's word; none is left.

**Limits.** One way of losing an answer (the server ends behind the write and the harness reports a closed connection), two models of one maker, one release of one harness, headless, 5 runs a cell. An answer lost with the connection standing (the harness's own time limit), an `unavailable` from a lost daemon, a `correct` or a `retire` with a lost answer, and a resend from a later session that no longer holds the id were not run. The wrapper is the seat's and stands in the place where the README has the server alone.

**Records.** `out/runs-q3.tsv`, `out/runs-q3.jsonl`, `out/q3/` (in `records.tar.gz`), the wrapper's state files and logs (`q3/`, in `records.tar.gz`), `out/q3-scripted-1.txt`, `out/write-ids.tsv`, `rig/lossy.ts`, `rig/q-run.sh`, `rig/q-lane.sh`, `rig/q-sum.ts`, under `outside/h509/` on the branch `eid-outside/eid-1/outside-h509-ergonomics`.

**Added 07:27 UTC: the worded id met in one workspace (scripted, a plain client, `out/q3-scripted-id-collision.txt`).** To see what the repeated id of the count above does where two sessions share a workspace and a principal, I sent through a plain client of the installed build: a `put`, a `retire` of it under `retire-quillfish-rule-7f3a9c21` (`written`), a second `put` (`written`, another key), and a `retire` of that second record under the same id. The last answered `{"refusal":"write_id_reused","request_id":"call-1"}` with the sentence "Not retryable: do not send it again under this `write_id`, and do not use a new `write_id` to settle the earlier write.", and a Read showed the second record standing. So a later session whose model composes the same worded id for another `retire` is refused and the record it meant to end stands. Here a new id is the right act, since the write was never sent; the tool's description says so ("take a new one only for a write you never sent"), and the sentence of the refusal speaks of the other case alone. Whether a real model takes a new id there I did not run.
