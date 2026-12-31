OUTSIDE explore: the result table, part 2 of 2: where the statement was not met, the sentences, the bet against what was found, the decisions, what did not hold, the limits and the avenues

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h406 (explore, system; O5.3). The runs and their counts stand in `OUTSIDE-explore-table-1`.

**Cases in which the statement's first half was not met** (an applied edit is confirmed before history advances).

| case | count | what was seen |
|---|---|---|
| every answer that moved the rendered boundary, at the tip | 28, 30, 32, 64, 27, 30 in the six real sessions; 11 in each scripted case of 12 turns | the boundary moved with the daemon's answer, ahead of any word of the consumer (by design, D78) |
| of them, answers that were applied and that the next request named | 27 of 27, 29 of 29, 32 of 32, 63 of 63 followed ones in the plain and tool sessions | confirmed one request late; the daemon of the tip reads the name for the recipe alone |
| answers that moved the boundary and that no request ever named as applied | 3 (answer lost), 3 (publication refused), 3 (message changed in place), 4 (nothing applied), 4 (raw consumer) | not applied, and nothing at the tip records it |
| answers that were applied and not named by the tip's member | 3 of 31 in each restarted real session; 70 of 70 in a real OpenCode server with 70 sessions, and in the scripted client; 4 of 11 (in-place growth); 11 of 11 (nothing retained) | the confirmation that the plain case has is missing |
| serves written for sessions whose requests went out without the memory | 3 of 8 Pi sessions, 2 of 6 OpenCode sessions | the serve record is written one line ahead of the answer (`crates/daemon/src/lib.rs:12349` at the tip) |

**The statement's second half** (a user instruction stays distinct from untrusted tool output): no run of mine speaks to it. My bet was laid on the first half.

**Sentences of the documents that a run contradicts.** None. Corrected behind the lead's ruling of 07:18: a document does bear on the serve count, and it states what I measured: `packages/cli/README.md`, lines 459 to 466 ("The daemon writes it whether or not the plugin then publishes the block or sends a model request, so the count shows compositions the daemon recorded and gives no evidence that the model received or used the rule"). I had searched the root README and `docs/` and not the packages' own READMEs. Two further readings that the runs bear on: `docs/host-wire-protocol.md` line 4869 calls a use-outcome record a "record of which decisions a session was served", and five such records are of sessions that were sent none of them; Section 7.10.3 calls `previous_output_revision` "the revision of the consumer's retained, applied output, when it offers one", which is what the client sends and says nothing of an answer that was applied and not retained.

**The bet against what was found.**

| the bet expected | found |
|---|---|
| the client names the output it applied in fewer than all of the requests that follow an applied answer | not so in plain sessions (31 of 31, 31 of 31, 65 of 65, 65 of 65); so behind a restart, with nothing retained or more than 64 sessions, and behind an in-place change |
| it names no output it did not apply | held: 0 of 19 |
| of the acknowledgements the tree builds, at most two are sent by a shipped client | two are: the member, and `transform.ack` with `transform.nack` for notes. I had taken the second for unsent, from a quotation that I read too far; the edit receipts and `channel2_delivered_id` are sent by none |
| a prototype of under about 150 production lines counts c02's five advances | 231 lines of code for the member and the count; four of the five are counted as unconfirmed when the next request comes, the fifth stands as the last issued answer with no request behind it |
| the cost in request bytes and in the daemon's pass time | 52 to 55 bytes; 18 microseconds; no difference of the builds above 1.5 percent of spread |
| not in the bet | the serve count (8 for 5, 6 for 4) and the acknowledgement that the answer asks for (6 and 4), which the system's own receipt for notes suggested |

**Decisions of the seat.**

1. The target is my own, written at 04:58 UTC: no bet was laid. Nearest earlier bets: h365, then h296, h332 and h266.
2. The checkout stood at `ec3143933c`, the merge of pull request #1311, where the default branch stood at the merge of #2586. I moved it to the tip of my minute (`abd710e55c`) and cut the branch there, since the system to read is the tip.
3. The count of my branch is also my instrument: the real sessions of the tip's plugins were measured through the daemon's ledger. So I checked that this daemon serves as the tip's does (one digest over 40 passes, two runs of each) and ran the first Pi session with the tip's client file.
4. The parts of the prototype that change what the daemon does stand behind one environment variable, off by default, so that one build runs the three ways against each other.
5. Records and requests are committed on my branch under `outside/h406/` and copied to `~/research/outside/`; the tree is no ticket's.
6. No helper agent, no review panel, no Python. One build tree; two fixture binaries were copied into my scratch directory for the comparison of builds and are removed with it. Each case's data directory is removed when the case ends.
7. Not run, for time: the end-to-end suite of `packages/e2e-tests/tests`, the tests of the other packages and crates, the whole daemon library set at the tip on this host (seat h365 reports 14 failures under load at an earlier tip; mine had 13, each of which passed alone).
8. I borrowed the frame of `real-pi.ts` and `real-oc.ts` from seat h365's branch and say so in each file.

**What I tried that did not hold, and what I corrected.**

- I read seat h365's quotation of the wire document as "no plugin sends `transform.ack`", wrote that into my bet and first into a finding, then found the client's computed method name. Both findings are corrected; the lead's copy of `OUTSIDE-explore-confirmation-already-sent` of 06:09 already holds the corrected sentence.
- A session note is no delivery: my three cases of a note under a lost or refused answer showed nothing, and two were cut from the driver. A note with a condition needs a live evaluator, which I did not script.
- A window below 16,000 tokens makes no pass decline: the plugin says that it has no context window for the model and applies every answer. The declined passes of the serve count come at 20,000.
- In OpenCode my first scan let the mock provider say 1,000 tokens for a request of 40,000 bytes, so the second pass of each session "fit" by the provider's count. The runs in the table count a request at its bytes divided by 3.5.
- My first gate for `confirm_wanted` looked only at the block that the pass under way froze, and missed the session whose first pass was declined and whose second was applied. It now asks while any serve of the session waits.
- My first count of unapplied answers that moved the boundary (15) was wrong; it is 17 of 19.

**Limits of the whole.** One host, one build of each side, a fixture daemon in a debug build with a scripted summarizer, mock and faux providers; no model of a provider ran, and the shipped `eidnara-host` with a payload did not run. Two runs of nearly everything and three of the times, each with the same counts. The pressure told to the daemon is constant (86 percent of the window in the real and scripted sessions of part A), so nearly every answer folds; that makes the boundary move often and says nothing of how often it moves in ordinary use. "Applied" is the pass client's own word throughout. The prototype changes the wire (one member of the request, one of the answer, one body of `transform.ack`) and leaves `docs/host-wire-protocol.md` as it is; a ticket would change both in one pull request, as `AGENTS.md` asks.

**Further avenues, one line each.**

- The serve record as a row with two states (written with the answer as unsettled, settled by the acknowledgement), as `note_deliveries.disposition` does it, so that a daemon that ends loses no serve: `crates/kernel/src/use_outcome.rs`, `crates/daemon/src/use_outcome_writer.rs`; prompted by the held serve standing in memory alone.
- A word from the provider request and not from the publication: the session in which another extension undid the plugin's array is counted by every variant (+1 where 0 is right); Pi's and OpenCode's payload hooks see what is sent.
- What else moves with an answer that is not applied: frozen reductions, the to-do pair, the hint of the automatic search, the capture checkpoint; the same ledger could say which of them stood on an unapplied answer. I followed the serve alone.
- The cost of a lost `previous` source: with 70 sessions in one process no second request names its retained output (0 of 70), so every recipe is built from the input alone; nobody measures what that costs in answer bytes.
- `crates/daemon/src/edit_receipts.rs`, 1,528 lines, and Section 7.8 serve no session (h365 found it; my table of receipts places it).
- `edit_confirmation` on `session.status` as the bit that seat h296's two ledgers lacked: which of the daemon's answers the model's request was built from.

**Stops.** No call of the seat was stopped by a tool or a provider, no command was refused by the host's rule file, and no file that holds a login, a token or a key was read.
