OUTSIDE explore: the hold until declared, third part: in a real OpenCode 1.19.6 the default branch gives, behind three lost answers, a request with two summaries that no request had held, and either hold gives the lost one again; behind none, one and two lost answers all arms give the same requests

## What I need

Nothing. This is an outside seat's finding for the lead, the third part of `OUTSIDE-explore-hold-until-declared`.

## What I have

Seat h539 (explore, fields; O5.3, first half). Host x86_64 Linux. Branch `eid-outside/eid-1/outside-h539-fields`, head `0eb22c3762` for these runs. The rig is the repository's own `RustTestHarness` (`packages/e2e-tests/src/rust-harness.ts`): a real `opencode serve` of OpenCode 1.19.6 (`opencode --version`: `1.19.6`) with the built plugin, the fixture daemon `direct_host_fixture` with its arm from `H539_UNDECLARED_ADVANCE`, the repository's scripted summarizer, and a scripted provider that answers "ok" and counts what each request holds. The script is `packages/e2e-tests/outside-h539/oc-real.ts`, after seat h332's `outside-h332/oc-serve.ts`. No model was called.

**The conversation.** One prompt a turn with about 2,000 tokens of ballast; the model's window is 60,000 tokens (51,808 beside the answer) and `execute_threshold_percentage` 65. A summary takes twelve messages; the first comes at turn 17 (`decision=HARD`, `row_version=1`), and the requests fold again at turns 18, 24 and 30, that is at each sixth turn from there; so three answers that named a newer boundary stand ahead of the fold of turn 30.

**How an answer is lost.** Two ways were tried.

1. The daemon stands still (SIGSTOP) for the prompt and goes on behind it, as in h332's script. The plugin's pass ends without an answer after about 5,045 ms (`decision=error served_from=last_applied applied=false`), and the daemon serves no pass for it: over three such turns its rendered boundary and its stored segments stayed as they were (`daemon rendered: seq 3, stored segments 3` behind each, at 35,857, 37,906 and 39,954 tokens, where with the daemon up the second of these turns folds). So a daemon that stands still renders nothing, and that way shows no answer that was lost behind a render.
2. An instrument in the client on the seat's branch (`loseForSeatH539` in `transform-session-client.ts`, 26 lines, off without its variable): with `H539_LOSE_ADVANCING_ANSWERS=3:N` the client lets three answers through that name a newer boundary than their request declared and throws in the place of the N behind them, as a deadline that expired behind a possible send. The daemon has then served the pass and rendered its summary, and the client goes on as behind a lost answer. The table below is of this way.

**What the provider was sent**, turn by turn, as tokens and the count of summaries in the request (the plugin's own pass lines are left out; the records hold them):

| answers lost at the fold of turn 30 | arm | turn 30 | 31 | 32 | 33 | 34 | 35 |
|---|---|---|---|---|---|---|---|
| 0 | all three, the same | 25,645, 4 | 27,695, 4 | 29,745, 4 | 31,795, 4 | 33,845, 4 | 35,898, 4 |
| 1 | all three, the same | 37,905, 3 | 27,695, 4 | 29,745, 4 | 31,795, 4 | 33,845, 4 | 35,898, 4 |
| 2 | all three, the same | 37,905, 3 | 39,951, 3 | 29,745, 4 | 31,795, 4 | 33,845, 4 | 25,671, 5 |
| 3 | `advances` | 37,905, 3 | 39,951, 3 | 41,997, 3 | **21,568, 5** | 23,618, 5 | 25,671, 5 |
| 3 | `declared`, `held` (the same) | 37,905, 3 | 39,951, 3 | 41,997, 3 | **31,795, 4** | 33,845, 4 | 25,671, 5 |

The daemon's side of the row with three lost answers, word for word (`advances`, then `held`):

```
h539oc arm=advances ordinary turn 8, daemon up | provider: 41997 tokens, 27 messages, 3 summaries (1-12..25-36) | ... | daemon rendered: seq 4, stored segments 5
h539oc arm=advances ordinary turn 9, daemon up | provider: 21568 tokens, 7 messages, 5 summaries (1-12..49-58) | ... | daemon rendered: seq 5, stored segments 5
h539oc arm=held ordinary turn 8, daemon up | provider: 41997 tokens, 27 messages, 3 summaries (1-12..25-36) | ... | daemon rendered: seq 4, stored segments 5
h539oc arm=held ordinary turn 9, daemon up | provider: 31795 tokens, 17 messages, 4 summaries (1-12..37-48) | ... | daemon rendered: seq 4, stored segments 5
h539oc arm=held turn 1 behind the lost answers | provider: 25671 tokens, 11 messages, 5 summaries (1-12..49-58) | ... | daemon rendered: seq 5, stored segments 5
```

("ordinary turn 8" is turn 32 of the conversation, and "turn 1 behind the lost answers" is turn 35.) Through turn 32 the model's requests hold three summaries: the answers that named the fourth were lost, and the daemon had rendered it at turn 30 (`daemon rendered: seq 4`). By turn 32 a fifth segment is stored. At turn 33 the client, which still declares the third, is answered on the default branch's way with the fifth: the request jumps from three summaries to five, and the summary of the messages 37 to 48 stands in it though no request had held it and no request had declared it. Under either hold the same request is answered with the fourth, the one that was lost, and the fifth comes two turns later, where the scheduler next asks for a fold; from turn 35 on the arms send the same request (25,671 tokens, 11 messages, 5 summaries).

**Counts.** 36 runs: three arms by four counts of lost answers, three runs each; each cell's three runs print the same lines (provider requests and daemon state), and every run ended with exit status 0. Advances past an unconfirmed edit: `advances` 1 (turn 33 behind three lost answers), `declared` 0, `held` 0. With no answer lost, and with one and with two, the three arms print the same lines, so the hold changes nothing there, also in a real harness.

**What the run adds to the first two parts.** (1) The case in which the statement was not met is seen in a real OpenCode, and the hold ends it there. (2) It is narrower in a conversation than on the seat's roads: the default branch moves on behind an unapplied answer only where a further segment was published before the consumer applied one, which here took three lost answers in a row at a fold; the roads of the first part publish a segment at every turn. A turn of many tool calls, in which "a turn of many small messages can publish history segments that stay above the rendered coverage" (Section 7.10.4), holds several published segments as well; I did not run one. (3) The request behind the losses is larger under the hold (31,795 tokens against 21,568); it is the request that the conversation with no answer lost sends at that turn.

**Limits.** The daemon is the fixture example and not the shipped `eidnara-host` with its payload; the summarizer and the provider are scripts; OpenCode alone ran in this part (a real Pi ran behind it: `OUTSIDE-explore-one-lost-answer-folds-twice-in-pi`, where one lost answer is enough); the loss is made in the client by an instrument and not by a timeout of the transport (the daemon that stands still renders nothing); a real expiry of the plugin's deadline behind a render was produced later in the real Pi alone, by a daemon that answers late, with the lines of the instrument's run (fourth part). One conversation shape, one prompt a turn.

**To run it again.**

```
git fetch origin eid-outside/eid-1/outside-h539-fields && git checkout FETCH_HEAD
export PATH=/opt/node/line-24/bin:$PATH
bun install --frozen-lockfile && bun run --cwd packages/shm-native build:native && bun run build
cd packages/e2e-tests
for arm in advances declared held; do H539_UNDECLARED_ADVANCE=$arm H539_LOSE_ADVANCING_ANSWERS=3:3 H539_ORDINARY=10 H539_LOST=0 bun outside-h539/oc-real.ts | grep '^h539oc'; done
```

The lines of the 36 runs and of the run with the standing daemon are on the branch under `outside/h539/records/real-opencode/` (`table.txt` holds each cell).
