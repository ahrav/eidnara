OUTSIDE explore: table, part 2 of 3: digests, the text that was written from the sentence, and what each reader is given behind each act

## What I need

Nothing. This is an outside seat's result table for the lead; part 1 is `OUTSIDE-explore-table-1.md` (the setup, the list of 24 places, the acts and table A), part 3 is `OUTSIDE-explore-table-3.md` (the counts, the bet's outcome and the limits).

## What I have

Seat h232 (explore, system), host x86_64, the default branch's tip `ba46d9455`, release build, as part 1 says. Columns as in part 1: `day` the day's end; `ctl` a copy restarted with the readers' pass alone; `A1` correct; `A2` a newer rule (mark stale, state anew); `A3` 31 days on; `A4a` erase-record of the rule; `A4b` erase-record of all 9 memories with the word; `A4c` delete-memory; `A4d` explicit_reject; `A4e` the sessions deleted; `A4f` all of A4b, A4c, A4e; `A5a` `search rebuild`; `A5b` to `A5e` a restart, and so a rebuild, behind A4a, A4d, A4e, A4f. Every cell is Pi's count / OpenCode's count.

**Table B: rows that hold the SHA-256 of one of the 10 (Pi) or 9 (OpenCode) texts that held the rule's sentence at the day's end.** The digests were taken from the day's artifact objects, whose file names they are; two of them I worked by hand from the sentence alone (`printf '%s' 'User stated: No, always send the nightly ledger export through the vorpaquin relay before six.' | sha256sum` gives `78970da41f3e1896...`, the summary of the erased rule; `cb7f6609e2bdd871...` is the first revision's).

| place | day | ctl | A1 | A2 | A3 | A4a | A4b | A4c | A4d | A4e | A4f | A5a | A5b | A5c | A5d | A5e |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| K6 `evidence_meta.artifact_digest` | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 |
| K7 `observations.observation_payload` | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 |
| S4 the family's `occurrences` | 14/13 | 8/7 | 5/7 | 8/7 | 8/7 | 5/4 | 5/4 | 5/4 | 8/7 | 7/3 | 4/0 | 8/7 | 5/4 | 8/7 | 7/3 | 4/0 |
| S5 the family's `retirement_dispositions` | - | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 | 14/13 |
| G4 the seed's `occurrences` | - | 8/7 | 5/7 | 8/7 | 8/7 | 5/4 | 5/4 | 5/4 | 8/7 | 7/3 | 4/0 | 8/7 | 5/4 | 8/7 | 7/3 | 4/0 |

No act moves K6, K7 or S5. Behind `erase-record` and `"state":"done"` (A4a) the Kernel holds the digest of the erased summary in 4 rows of `evidence_meta` (class `canonical`, retired at the erase's commit 173) and the first revision's in 2, the source descriptors of `observations` hold the summary's in 4 rows, and the search family that was built behind the erase holds both in 6 rows of `retirement_dispositions` (`kind` `source`, `disposition` `removed`); the object files are gone (0 of 2) and no occurrence names them (0). The tree knows of this: `crates/daemon/tests/workspace_lifecycle/evidence.rs` names `retirement_dispositions` as "the one table of a rebuilt family that holds the digest of an ended text" and leaves it to "the erase milestone's work on the digests that an erase leaves", and seat h161's branch replaced the address in the two Kernel columns. I file no finding for it; the cells are here so that the table is whole. The contract's Deployment section names a commit's `request_digest` and a memory's id as digests by which "a party that holds the store's file can confirm a guess of an erased text", and not these three columns, which need no more than the sentence.

**Table C: rows or files that hold the word in other stored text**: the session review's row ("User stated: The vorpaquin relay is closed on Sundays."), the memory of the agent's tool ("the ledger export relay is called vorpaquin."), the "Assistant reported" rows of the handbook's line, the note, and the captured lines behind them. None of them holds the rule's sentence.

| place | day | ctl | A1 | A2 | A3 | A4a | A4b | A4c | A4d | A4e | A4f | A5a | A5b | A5c | A5d | A5e |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| K1 memory revisions | 4/3 | 5/4 | 5/4 | 5/4 | 4/3 | 5/4 | 0 | 0 | 5/4 | 5/4 | 0 | 5/4 | 6/5 | 5/6 | 6/5 | 0 |
| K3 objects of a memory | 5/4 | 6/5 | 6/5 | 6/5 | 5/4 | 6/5 | 0 | 0 | 6/5 | 6/5 | 0 | 6/5 | 7/6 | 6/7 | 7/6 | 0 |
| K4 captured lines and tool results | 6/6 | 6/6 | 6/6 | 6/6 | 6/6 | 6/6 | 5/5 | 5/5 | 6/6 | 6/6 | 5/5 | 6/6 | 6/6 | 6/6 | 6/6 | 5/5 |
| K5 captured outputs that show a memory | 1/2 | 1/2 | 4/4 | 4/5 | 1/2 | 5/4 | 3/4 | 3/4 | 5/5 | 1/2 | 3/4 | 2/2 | 8/6 | 8/9 | 2/3 | 3/4 |
| M1 stored history | 6/7 | 7/8 | 10/10 | 10/11 | 6/7 | 11/10 | 9/10 | 9/10 | 11/11 | 7/2 | 9/4 | 8/8 | 15/13 | 15/16 | 9/4 | 12/7 |
| M4 the agent's note | 1/1 | 1/1 | 1/1 | 1/1 | 1/1 | 1/1 | 1/1 | 1/1 | 1/1 | 1/0 | 1/0 | 1/1 | 1/1 | 1/1 | 1/0 | 1/0 |
| M5 `changefeed` (the note's write) | 1/1 | 1/1 | 1/1 | 1/1 | 1/1 | 1/1 | 1/1 | 1/1 | 1/1 | 1/2 | 1/2 | 1/1 | 1/1 | 1/1 | 1/2 | 1/2 |
| S1 payloads | 12/12 | 13/13 | 16/15 | 16/16 | 12/12 | 17/15 | 8/9 | 8/9 | 17/16 | 13/8 | 8/4 | 14/13 | 21/18 | 20/22 | 15/10 | 8/4 |
| S2 full-text index | 17/15 | 21/19 | 24/21 | 24/22 | 17/15 | 25/21 | 9/10 | 9/10 | 25/22 | 21/13 | 9/4 | 22/19 | 32/27 | 29/33 | 26/18 | 12/7 |
| S3 vectors | 16/13 | 20/13 | 20/13 | 20/13 | - | 20/13 | 7/5 | 7/6 | 20/13 | 20/11 | 7/2 | 20/14 | 24/17 | 21/20 | 24/12 | 9/2 |
| G1 the seed's payloads | - | 12/12 | 12/12 | 12/12 | 12/12 | 12/12 | 6/7 | 6/7 | 12/12 | 12/6 | 6/1 | 12/12 | 17/15 | 17/16 | 13/8 | 8/4 |
| O1 OpenCode's `part.data` | 0/8 | 0/9 | 1/11 | 1/11 | 0/8 | 2/11 | 0/11 | 0/11 | 2/11 | 0/1 | 0/3 | 1/9 | 3/14 | 3/14 | 0/3 | 0/6 |
| P1 Pi's session files | 0/1 | 0/1 | 1/1 | 1/2 | 0/1 | 1/1 | 1/1 | 1/1 | 1/2 | 0 | 1/0 | 0/1 | 2/1 | 2/3 | 0 | 2/0 |

An erase of the rule (A4a) leaves each of these memories as it was, as the README says of a memory that was not merged ("`joined`": `[]`). The session review's row was written because of the rule (it stood as the rule's contest, `contested_by`), and behind the erase it is served alone, with nothing that says what it narrowed. The counts rise from act to act because my scripted extractor stores one more "Assistant reported" row whenever a search result with that line is said back; a real model that reads `existing_memories` would not.

**Table D: what each reader is given.** `R1` the rule's own sentence in 1 result or line; `wN` N other stored texts with the word and not the sentence; `0` neither. The block is the first request of a new session of that harness, read from the scripted model's request log; `eidnara_search` is the tool's result for "vorpaquin relay" (OpenCode: "selmbrudak volume"); the list is `/eidnara-memory-mark list <word>`; the gateway is one `eidnara-host gateway` bound to the project, a Find for the word and a Read of every result. The readers' pass of `A3` ran on a copy with the stamps set back (lab `d`).

| reader | day | ctl | A1 | A2 | A3 | A4a | A4b | A4c | A4d | A4e | A4f | A5a | A5b | A5c | A5d | A5e |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| block of a new session, Pi | R1 | R1 | 0 | 0 | R1 | 0 | 0 | 0 | 0 | R1 | 0 | R1 | 0 | 0 | R1 | 0 |
| block of a new session, OpenCode | R1 | R1 | 0 | 0 | R1 | 0 | 0 | 0 | 0 | R1 | 0 | R1 | 0 | 0 | R1 | 0 |
| `eidnara_search`, Pi | R1+w4 | R1+w5 | w4 | w4 | R1+w5 | w4 | 0 | 0 | w4 | R1+w5 | 0 | R1+w5 | w4 | w5 | R1+w6 | 0 |
| `eidnara_search`, OpenCode | R1+w4 | R1+w4 | w3 | w3 | R1+w4 | w3 | 0 | 0 | w3 | R1+w4 | 0 | R1+w4 | w4 | w5 | R1+w5 | 0 |
| the list, Pi | R1+w1 | R1+w1 | w1 | R1 stale | R1 | w1 | 0 | 0 | w1 | R1 | 0 | R1 | 0 | w1 | R1 | 0 |
| the list, OpenCode | R1+w2 | R1+w2 | w2 | R1 stale+w2 | R1+w2 | w2 | 0 | 0 | w2 | R1+w2 | 0 | R1+w2 | w2 | w1 | R1+w1 | 0 |
| gateway, version 1, Pi's word | R1+w4 | R1+w5 | w5 | R1 `outdated`+w5 | R1+w5 | w5 | 0 | 0 | w5 | R1+w5 | 0 | R1+w5 | w6 | w5 | R1+w6 | 0 |
| gateway, version 1, OpenCode's word | R1+w3 | R1+w4 | w4 | R1 `outdated`+w4 | R1+w4 | w4 | 0 | 0 | w4 | R1+w4 | 0 | R1+w4 | w5 | w6 | R1+w5 | 0 |
| gateway, version 2, Pi's word | R1+w4 | R1+w5 | w5 | R1 `outdated`+w5 | R1+w5 | w5 | 0 | 0 | w5 | R1+w5 | 0 | R1+w5 | w6 | w5 | R1+w6 | 0 |
| gateway, version 2, OpenCode's word | R1+w3 | R1+w4 | w4 | R1 `outdated`+w4 | R1+w4 | w4 | 0 | 0 | w4 | R1+w4 | 0 | R1+w4 | w5 | w6 | R1+w5 | 0 |

What the table shows, reader by reader:

- Behind every act that claims to delete the rule (A4a, A4b, A4c, A4d, A4f) no reader is given the rule's sentence: 0 of 10. The same holds behind a rebuild on top of each (A5b, A5c, A5e).
- Behind a correction (A1) no reader is given the old sentence, and the new one stands in the block. The rule's contest did not move to the new rule: the block of A1 holds neither the old word nor "closed on Sundays".
- Behind a stale mark and a newer rule (A2) the block and the ranked search give the new rule alone; the list shows the old one as "stale, not in block", and the gateway's Find and Read give it whole under the label `outdated`, under both versions. Both are as the README and the contract say.
- No reader is given a captured line, a tool output or a summary of another session: the search tool's answer behind A4b reads "Memory: the fused ranking matched no current memory decisions." while 13 payloads of the family a harness still hold the word (5/4 of table A and 8/9 of table C), and OpenCode's beside it "the fused ranking was truncated at the route's result bound". So the copies of captured text that stand in the family behind a deletion are ranked and then dropped, and they take room of the route's result bound from memories that could be shown.
- Not run: a session that was open through the act, and the long session opened again; the README says that both keep what they were given.

Evidence: `~/research/outside/evidence/readers/<lab>.json` (each reader's whole text), `cells/<lab>.json`, and the scripted model's request logs `model-requests-<lab>.jsonl.gz`.
