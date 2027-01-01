OUTSIDE explore: in a real Pi one lost answer at a fold, behind which a further summary stands published, makes the default branch fold twice: the next request holds 9 messages where the same conversation without the loss holds 23, for five turns; under the hold every request behind the loss is that conversation's own

## What I need

Nothing. This is an outside seat's finding for the lead. It is the fourth part of `OUTSIDE-explore-hold-until-declared`, and the one with a consequence that a person's session meets.

## What I have

Seat h539 (explore, fields; O5.3, first half). Host x86_64 Linux. Branch `eid-outside/eid-1/outside-h539-fields`, head `c715fa5117`. The rig is made of the repository's own pieces, after seat h365's `outside-h365/real-pi.ts`: a real Pi (the repository's pinned `@earendil-works/pi-coding-agent` 1.10.0 in RPC mode, `PiRpcClient`) with the repository's plugin, the fixture daemon `direct_host_fixture` with its arm from `H539_UNDECLARED_ADVANCE`, the repository's scripted summarizer, and a scripted provider that answers "ok" and counts what each request holds. The script is `packages/e2e-tests/outside-h539/pi-real.ts`. No model was called.

**The conversation.** One prompt a turn with about 2,000 tokens of ballast, 44 turns; the model's window is 60,000 tokens and `execute_threshold_percentage` 65. The requests fold at turns 16, 23, 29, 36 and 42, one segment at each fold. In Pi the daemon's stored segments run one ahead of the rendered one from the first fold on (`daemon rendered: seq 3, stored segments 4` at turn 35).

**The loss.** The instrument of the seat's branch in the client (`H539_LOSE_ADVANCING_ANSWERS=3:N`, see the third part): the answer of turn 36 that names the fourth segment is lost as a deadline that expired behind a possible send, so the daemon has rendered that segment and the plugin goes on from the third.

**What the provider was sent**, as tokens, messages and summaries in the request:

| turn | no answer lost (all three arms, the same) | one lost, `advances` (the default branch's way) | one lost, `declared` and `held` (the same) |
|---|---|---|---|
| 35 | 35,517; 31; 3 | 35,517; 31; 3 | 35,517; 31; 3 |
| 36 | 25,300; 21; 4 | 37,541; 33; 3 (the answer is lost) | 37,541; 33; 3 (the answer is lost) |
| 37 | 27,348; 23; 4 | **13,036; 9; 5** | 27,348; 23; 4 |
| 38 | 29,396; 25; 4 | 15,083; 11; 5 | 29,396; 25; 4 |
| 39 | 31,444; 27; 4 | 17,131; 13; 5 | 31,444; 27; 4 |
| 40 | 33,491; 29; 4 | 19,179; 15; 5 | 33,491; 29; 4 |
| 41 | 35,539; 31; 4 | 21,227; 17; 5 | 35,539; 31; 4 |
| 42 | 23,274; 19; 5 | 23,274; 19; 5 | 23,274; 19; 5 |

Word for word, turns 36 and 37 (`advances`, then `held`):

```
h539pi arm=advances turn 36 | provider: 37541 tokens, 33 messages, 3 summaries (1-14..27-40) | daemon rendered: seq 4, stored segments 5
h539pi arm=advances turn 37 | provider: 13036 tokens, 9 messages, 5 summaries (1-14..53-66) | daemon rendered: seq 5, stored segments 5
h539pi arm=held turn 36 | provider: 37541 tokens, 33 messages, 3 summaries (1-14..27-40) | daemon rendered: seq 4, stored segments 5
h539pi arm=held turn 37 | provider: 27348 tokens, 23 messages, 4 summaries (1-14..41-52) | daemon rendered: seq 4, stored segments 5
```

The plugin's own lines of these passes, from its log (`H539_PASS_LINES=1`): the lost one reads `decision=error served_from=raw in=32 out=33 applied=false row_version=0` under both arms; the next one reads `decision=SOFT served_from=transform in=34 out=35 applied=true row_version=90` on the default branch's way and `decision=SOFT+ served_from=transform in=34 out=35 applied=true row_version=90` under the hold.

On the default branch's way the request of turn 37, which still declares the third segment, is answered with the fifth. The model's request goes from three summaries to five: the summary of the messages 41 to 52 stands in it though no request had held it, and the messages 53 to 66, which the model had whole one turn before, stand under a summary as well. It holds 9 messages and 13,036 tokens where the same conversation without the loss holds 23 messages and 27,348 tokens, and it stays 14 messages short for five turns, until the conversation's own fold of turn 42. The count that the request of turn 37 tells the daemon is the provider's for the request of turn 36, which did not hold the fold (37,541 tokens, where the fold would have made it 25,300), and a further segment stood published: so the daemon folded once more on a count that its own last edit had not reached. Under either hold turn 37 is answered with the fourth segment, the one that was lost, and from that turn on every line is the line of the conversation with no answer lost (requests and daemon state, turns 37 to 44).

**With two and three answers lost** the same holds: `advances` sends 15,083 tokens and 11 messages with five summaries at turn 38 (two lost) and 17,131 and 13 at turn 39 (three lost); the holds send 29,396 and 25 with four summaries, and 31,444 and 27, which are the conversation's own requests of those turns, and every later line is the conversation's own.

**Counts** (2,000 tokens a turn). 36 runs: three arms by four counts of lost answers (0 to 3), three runs each; each cell's three runs print the same lines, and every run ended with exit status 0. With no answer lost the three arms print the same lines. With one, two and three lost: the provider's requests under `advances` differ from those under both holds in 5, 4 and 3 turns (the turns behind the loss up to turn 41); `declared` and `held` print the same lines; and under the hold the lines from the first applied turn on are the lines of the run with no answer lost (compared by `diff`, turns 37, 38 and 39 to 44). Advances past an unconfirmed edit: `advances` 1 in each of the three cells with a loss, `declared` 0, `held` 0.

**Other sizes of a turn** (the same script with 1,000 and with 4,000 tokens of ballast a turn, 80 and 26 turns; each cell two runs, the same lines, exit status 0). In these two the conversation's own folds take one segment and then two at a time by turns, so a further segment stands published behind every other fold:

| ballast a turn | the fold whose answer is lost | a segment published behind it | the request behind the loss with no answer lost | `advances` | `declared`, `held` |
|---|---|---|---|---|---|
| 2,000 | the fourth, turn 36 | yes (`rendered: seq 4, stored segments 5`) | turn 37: 27,348 tokens; 23 messages; 4 summaries | 13,036; 9; 5 | 27,348; 23; 4 |
| 1,000 | the third, turn 64 | yes (`seq 4`, `5`) | turn 65: 21,486; 33; 4 | 13,177; 17; 5 | 21,486; 33; 4 |
| 4,000 | the third, turn 18 | yes (`seq 4`, `5`) | turn 19: 33,247; 15; 4 | 21,086; 9; 5 | 33,247; 15; 4 |
| 1,000 | the fourth, turn 78 | no (`seq 6`, `6`) | turn 79: 14,242; 19; 6 | 14,242; 19; 6 | 14,242; 19; 6 |
| 4,000 | the fourth, turn 21 | no (`seq 6`, `6`) | turn 22: 21,108; 9; 6 | 21,108; 9; 6 | 21,108; 9; 6 |

So the default branch folds twice behind one lost answer wherever a further segment stands published behind the fold, in each of the three sizes; where none stands there, the lost answer costs the one request that went out without the fold, under every arm. Behind the double fold the provider's requests differ from the conversation's own for 16 turns at 1,000 tokens a turn (to the end of the run, whose later fold comes at another turn) and for 5 turns at 4,000; under either hold every line from the next request on is the line of the run with no answer lost (compared by `diff`, from turn 65 and from turn 19 on).

**A real expiry of the plugin's deadline**, with no instrument in the client. A second instrument stands in the daemon of the seat's branch (`late_for_seat_h539` in `crates/daemon/src/transform.rs`, commit `d080481671`, off without its variable): with `H539_LATE_ADVANCING_ANSWERS=3:1` the fixture daemon holds the answer of the fourth fold back for 6.5 s behind its commit, so the plugin's own deadline of 5 s expires though the summary is rendered. The plugin's line of that pass is the one it wrote behind the client's instrument (`decision=error served_from=raw in=32 out=33 applied=false row_version=0`). 2,000 tokens a turn, 44 turns, 10 runs, exit status 0 each:

| the wait behind each turn | the daemon at the end of turn 36 | turn 37, `advances` | turn 37, `declared` and `held` |
|---|---|---|---|
| 2 s (`H539_THINK_MS=2000`; two runs a cell, the same lines) | `rendered: seq 4, stored segments 5` | 13,036; 9; 5 | 27,348; 23; 4 |
| 0.3 s, the script's own pace (`advances` two runs, the holds one each) | `rendered: seq 4, stored segments 4` | 27,348; 23; 4 | 27,348; 23; 4 |

With two seconds between the turns the 17 lines of turns 28 to 44 are, under each arm, the lines of the run with the client's instrument, whole (requests and daemon state, by `diff`). With the next prompt 0.3 s behind the turn the further segment is not yet stored when the next request comes (`stored segments 4` at the end of turn 36, where the other runs read 5; I take it that the summarizer's next run starts behind the late pass, which ends 1.5 s behind the plugin's deadline, and did not trace it), and the three arms send the same requests, those of the hold. So behind an answer that is really late the default branch folds twice where the summarizer's next segment is published before the next request, and the client's instrument shows that case as it is.

**Beside the run in OpenCode** (third part): there the arms part only behind three lost answers, since its daemon holds no segment ahead of the rendered one when the first answer is lost; in Pi one is stored ahead, so one lost answer is enough.

**Cases in which the statement was not met** (default branch's way, real Pi): turn 37 behind one lost answer, turn 37 behind two (the pass whose answer was lost as well: `daemon rendered: seq 5` at turn 37), and the same behind three; at 1,000 tokens a turn turn 65 behind the lost answer of turn 64, and at 4,000 turn 19 behind that of turn 18. In each the boundary moved on twice behind an edit that no request had confirmed, and the request that followed held two summaries that the model had never been given one by one.

**Limits.** The daemon is the fixture example and not the shipped `eidnara-host` with its payload; the summarizer and the provider are scripts, so what a model's summary would lose of the fourteen messages is not measured; the loss is made in the client by an instrument, after the answer came, in every run but those of the section on a real expiry, where the daemon answers late and the plugin's own deadline expires; there the lateness is a sleep in the daemon behind the pass's commit, and no slow store and no slow network (a daemon that stands still for the plugin's five seconds serves no pass); one prompt a turn in three sizes, no tool calls. How often an answer is lost at a fold in a person's sessions no run of this seat says; the wire document's own figures leave an emergency pass 1.5 s of the plugins' 5 s deadline (Section 7.10.1, "the two together leave 1.5 s of the deadline").

**To run it again.**

```
git fetch origin eid-outside/eid-1/outside-h539-fields && git checkout FETCH_HEAD
export PATH=/opt/node/line-24/bin:$PATH
bun install --frozen-lockfile && bun run --cwd packages/shm-native build:native && bun run build
cd packages/e2e-tests
for arm in advances declared held; do H539_UNDECLARED_ADVANCE=$arm H539_LOSE_ADVANCING_ANSWERS=3:1 H539_TURNS=44 H539_PRINT_FROM=28 bun outside-h539/pi-real.ts | grep '^h539pi'; done
```

The lines of the 36 runs are on the branch under `outside/h539/records/real-pi/` (`table.txt` holds each cell), and those of the other sizes under `other-sizes/` (add `H539_BALLAST=1000 H539_TURNS=80` or `H539_BALLAST=4000 H539_TURNS=26`, `H539_PRINT_FROM=1`, and `H539_LOSE_ADVANCING_ANSWERS=2:1` for the third fold), and those of the late answers under `late-answer/` (`H539_LATE_ADVANCING_ANSWERS=3:1` in the place of `H539_LOSE_ADVANCING_ANSWERS`, with `H539_THINK_MS=2000` or without it).

**What I would change.** This run is the seat's reason for `held-where-declared` (first part): with it a lost answer costs a Pi session nothing but the one request that was sent without the fold, and without it fourteen of the session's newest messages (seven prompts of the person and the seven answers to them) go under a summary five turns early. The hold needs no new wire member; the plugin already declares the segment it holds. Whether that is a loss of a person's words, and so a ticket by the lead's rule, is the lead's to say: the messages stand under a summary and are not gone, and what a model's summary keeps of them this run does not measure.
