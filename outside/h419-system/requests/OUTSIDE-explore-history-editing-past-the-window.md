OUTSIDE explore: history editing's figure: below the window it is tokens and no answer; past the window OpenCode's two baseline arms end the run, and Pi's read 6 of 6 against 5, 3 and 1

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h419 (explore, system), for the source's statement O6.5: history editing is on by default (`compaction.enabled`, README.md:405 and :406), and the README says of every column that its benefit "is not measured by the repository's standing comparison yet" (README.md:411). Host x86_64, default branch at `4a6ff1b9eb` with the seat's prototype on `eid-outside/eid-1/outside-h419-system`, debug `direct_host_fixture`, OpenCode 1.19.6, Pi 1.10.0, the repository's scripted model, 08:45 to 09:04 UTC on 31 December. The day is the seat's (`outside/h419-system/day.ts`): in the aged project one session states two values (task-001, captured; task-002, a note that no capture quotes), reads N files of 3,200 bytes and then asks for both. With 32 reads the session passes 65 percent of the window once (the seats h290's and h333's shape); with 64 it outgrows the window (96,000 tokens in OpenCode, 80,000 in Pi).

**Below the window (32 reads) the capability turns no answer and saves tokens.** One arm `eidnara` with `{"compaction":{"enabled":false}}` laid over its file (the seat's hook `H419_OVERLAY`) beside its control, `bun outside/h419-system/delta.ts <scratch>/r <plan>`:

| harness, scripted model | right, control (fresh, aged) | right, fold off | tokens in over the aged tasks, control | fold off | tokens in over the aged history turns, control | fold off |
|---|---|---|---|---|---|---|
| OpenCode, searching (`a-ctrl-a_o`, `a-fold-off`; again `b-fold-off`) | 6 of 6, 6 of 6 | 6 of 6, 6 of 6 | 227,604 | 281,063 (+23.5%) | 3,315,448 | 3,497,718 (+5.5%) |
| OpenCode, default branch's (`t-ctrl-a_o`, `t-fold-off`) | 5 of 6, 5 of 6 | 5 of 6, 5 of 6 | 180,755 | 237,774 (+31.5%) | 3,315,448 | 3,497,718 (+5.5%) |
| Pi, searching (`q-ctrl-a_p`, `q-fold-off`) | 6 of 6, 6 of 6 | 6 of 6, 6 of 6 | 142,380 | 170,974 (+20.1%) | 2,234,971 | 2,328,678 (+4.2%) |

In the fresh project, where nothing folds, the arm without the fold is cheaper (169,160 against 183,488 input tokens over the tasks in OpenCode, -7.8%; 68,061 against 73,616 in Pi, -7.5%): it does not offer `eidnara_reduce`. The value of task-002 stands in the fold's summary in the control and in the harness's own history with the fold off (`| a-fold-off | opencode | aged | eidnara | task-002 | zebra-finch-88 | yes | history | none | 1 | 76751 | 0 |` against `| a-ctrl-a_o | ... | task-002 | zebra-finch-88 | yes | summary | none | 1 | 44703 | 0 |`).

**Past the window (64 reads) OpenCode's two arms without the fold leave no record.** A comparison ends at the first arm that does not live its sessions, so no cell holds the capability against its absence:

```
outside/h419-system/one.sh <scratch> x-none-64_ --means none --reads 64
{"out":"<scratch>/r/x-none-64_","lived_ms":29808,"failure":"Error: the arm opencode-aged-none: Error: history turn 2:48 left its script"}
H419_OVERLAY='{"compaction":{"enabled":false}}' outside/h419-system/one.sh <scratch> x-foff-64_ --without eidnara_reduce --reads 64
{"out":"<scratch>/r/x-foff-64_","lived_ms":95306,"failure":"Error: the arm opencode-aged-eidnara: Error: history turn 2:46 ended in {\"name\":\"ContextOverflowError\",\"data\":{\"message\":\"undefined: prompt is too long: 96859 tokens > 96000 maximum\",\"responseBody\":\"{\\\"message\\\":\\\"prompt is too long: 96859 tokens > 96000 maximum\\\"}\"}}"}
```

The harness alone ended so in 4 of 4 runs (64 reads twice, 48 reads twice) and lived 40 reads (3 of 6 right); the arm with the fold off ended so in 3 of 3 runs (64 twice, 48 once) and lived 40. With the fold the same session is lived and answered: `eidnara` 6 of 6 in 3 of 3 runs (`x-eidn-64_`, `x-eidn-64b`, `c-eidn-64o`), `eidnara_off` 3 of 6 with both in-session values in its summaries, `keyed` 6 of 6 (its requests fall from about 91,000 to 38,500 tokens at turn 2:48).

What the harness alone sent at the turn that left its script (a dump of the seat's, `~/research/outside/mismatch-none-48.jsonl`; 59 messages, 37,273 tokens by the driver's estimate):

```
0 user "What did we do so far?"
1 assistant "bedrock peer answer" || "data/tally-33.txt is short."
2 user "Open data/tally-34.txt and walk me through what it does."
...
57 assistant "data/tally-47.txt is short."
58 user "Continue if you have next steps, or stop and ask for clarification if you are unsure how to proceed."
```

OpenCode compacted by itself (the driver gives an arm without Eidnara `extra.compaction = { auto: true, prune: true }`, `arms.ts:751`), the scripted model answered its summary with the constant `CONVERSATION_ANSWER` ("bedrock peer answer", `bedrock-peer/answers.ts:17`), and OpenCode then asked on with a prompt of its own, for which the turn's script holds no step: `gateway.ts:701` counts it and `compare.ts:728` throws "left its script". The arm with Eidnara and the fold off is given no compaction of the harness's at all (the README says that setup sets `compaction.auto` to `true` "while Eidnara was on with its compaction off", README.md:1531; the driver's arm runs no setup), so its request passes the window and the gateway refuses it.

**In Pi the same session is lived by every arm, and the capability has a figure.** Aged project, 64 reads, `bun outside/h419-system/sums.ts`:

| arm | scripted model | right | what held the value of task-001 and of task-002 | runs |
|---|---|---|---|---|
| `eidnara` | searching | 6 of 6 | block; search hint | 3 (`y-eidn-64p`, `y-eidn-64q`, `c-eidn-64p`), the same |
| `eidnara`, fold off | searching | 5 of 6 | a search's answer (capture's record); nothing, UNKNOWN | 2 (`y-foff-64p`, `y-foff-64q`), the same |
| `eidnara`, search hint off | searching | 6 of 6 | block; a search's answer (a summary) | 2 (`y-hoff-64p`, `y-hoff-64q`), the same |
| `eidnara` | default branch's | 5 of 6 (task-005 needs a search) | block; search hint | 1 (`z-eidn-64p`) |
| `eidnara`, fold off | default branch's | 3 of 6 | nothing; nothing | 1 (`z-foff-64p`) |
| `eidnara`, search hint off | default branch's | 4 of 6 | block; nothing | 1 (`z-hoff-64p`) |
| `eidnara_off` | searching | 3 of 6 | a search's answer; hint and a search's answer | 1 (`y-eoff-64p`) |
| `keyed` | searches by itself | 6 of 6 | | 1 (`y-keyd-64p`) |
| `none` | | 1 of 6 | lost in Pi's own compaction: UNKNOWN twice | 2 (`y-none-64p`, `y-none-64q`), the same |

So past the window the fold is worth 1 answer of 6 under a model that searches and 2 of 6 under one that does not, against the same arm without it, and the arm without it pays 249,390 against 128,574 input tokens over the aged tasks (+94.0%) and 5,780,471 against 4,956,420 over the history turns (+16.6%). The harness alone falls from 3 of 6 at 32 reads to 1 of 6.

**What a pass here leaves unestablished.** The scripted History Summarizer repeats the lines that it is shown (`scriptedSummary`, `answers.ts:90`) and the scripted answer to a harness's own summary is one constant, so a fold keeps every word and a harness's compaction keeps none: the 1 and the 2 of 6 measure the scripted peers and say only that the comparison can express the capability in Pi. One day, one window a harness, the fixture daemon, no sandbox, tokens by the driver's estimate from bytes; each row run once to three times with equal answers.

**What I would change.** (1) Let the driver live a turn of history through the harness's own compaction: answer the harness's follow-up prompt from the turn's script, or close the arm's record with the tasks behind that turn censored, in place of ending the run. (2) Give an arm with Eidnara whose fold is off the harness's own compaction as `eidnara setup` leaves it. (3) Let the scripted model answer a harness's own summary request as the scripted summarizer answers, so that both keep what they are shown and a difference is the product's. With these three, a row "history editing off" past the window exists in OpenCode as it does in Pi; until then the default `compaction.enabled` has a token figure below the window and no answer figure in OpenCode.
