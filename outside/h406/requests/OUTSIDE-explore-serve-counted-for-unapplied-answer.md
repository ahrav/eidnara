OUTSIDE explore: "Unretired serves" counts a session whose requests went out without the memory: 8 counted where 5 Pi sessions were given it, 6 where 4 OpenCode sessions were; with the word that an answer was applied, 6 and 4 by an acknowledgement, 4 and 2 by the next request

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h406 (explore, system; O5.3). Host x86_64, 96 cores. Plugins: the default branch at `abd710e55c` plus my branch's one member and one call (`eid-outside/eid-1/outside-h406-system`); Pi 1.10.0 run in the test's process as `packages/e2e-tests/tests/pi-rust-delivery.test.ts` runs it (Pi's agent session, the repository's plugin as its extension, a faux provider that keeps every request it is sent), and OpenCode 1.19.6 as `opencode serve` with the repository's mock provider. Daemon: the fixture example, once built from the default branch's own `crates/daemon` (the tip's daemon), and once from my branch.

**What the statement has to do with it.** O5.3 asks that an applied edit is confirmed before history advances. The daemon advances more than the rendered boundary on its own answer. One thing that a person reads later is the count of serves: `review.use_outcome` answers `served_sessions` for a memory, and `eidnara review` prints it as "Unretired serves" beside "Disputed after serve" (`packages/cli/src/commands/review.ts:524`). `docs/host-wire-protocol.md` line 4869 reads such a record as "which decisions a session was served". The daemon writes it from the pass that froze the memory block, one line ahead of preparing the answer (`crates/daemon/src/lib.rs:12349` at the tip, `self.record_use_outcome(env)`), so before any consumer has the answer, and nothing later takes it back.

**The run.** One verified memory ("H406-SERVED Run the linter before every commit.") and thirty more beside it, seeded as the delivery test seeds one (`memorySeed`). Then eight fresh Pi sessions of the project, each asked `review.use_outcome` for that memory behind its last turn. For every request the faux provider was sent, the record holds whether it held `<project-memory>` and the memory's text.

| session | requests that held the memory | what the person was told | `served_sessions` behind it, daemon of the tip |
|---|---|---|---|
| two prompts, a window of 1,000,000 tokens | 2 of 2 | nothing | 1 |
| three prompts | 3 of 3 | nothing | 2 |
| one prompt | 1 of 1 | nothing | 3 |
| two prompts, and a second extension behind the plugin that puts Pi's own messages back | 0 of 2 | nothing | 4 |
| a window of 20,000 tokens, first prompt 30,000 bytes | 2 of 2 | nothing | 5 |
| the same, 40,000 bytes | 1 of 2 (the first went out without) | the notice below | 6 |
| the same, 50,000 bytes | 0 of 2 | the notice below | 7 |
| the same, 60,000 bytes | 0 of 2 | the notice below | 8 |

The notice of the 50,000-byte session, word for word as far as the record keeps it (220 characters; the whole text is `overLimitNotice`, `transform-session-client.ts:1170`): "Eidnara's memory and project documents do not fit this model's context window beside this session: with them the request is about 22,033 tokens, and the model can use 15,000, so its requests go out without them. They com". Its two requests: 1 message of 50,081 bytes and 3 messages of 50,541 bytes, neither with the block. The count went from 6 to 7 all the same.

Five sessions were given the memory in a request; the count says eight. In two of the three others the plugin itself declined the daemon's answer and told the person that the requests go out without the memory; in the third another extension undid the plugin's array, which the plugin cannot see. The denominator of "Disputed after serve" is therefore too large by each session that was never given the memory.

**With the word that an answer was applied (my branch's daemon, started with `EIDNARA_H406_SERVE_AT_CONFIRMATION`).** The serve of a frozen block is held until the consumer says that it applied an answer which carried the block. I built both ways the system suggests and ran the same eight sessions against each:

| session | given the memory | tip | the next request names the answer (`applied_output_revision`, or `previous_output_revision`) | the answer asks (`confirm_wanted`) and the client sends `transform.ack` with the answer's `output_revision` behind the publication |
|---|---|---|---|---|
| two prompts | yes | +1 | +1 | +1 |
| three prompts | yes | +1 | +1 | +1 |
| one prompt | yes | +1 | +0 | +1 |
| the second extension undoes the array | no | +1 | +1 | +1 |
| 30,000 bytes | yes | +1 | +1 | +1 |
| 40,000 bytes | yes, in the second request | +1 | +0 | +1 |
| 50,000 bytes | no | +1 | +0 | +0 |
| 60,000 bytes | no | +1 | +0 | +0 |
| total, where 5 is right | 5 | 8 | 4 | 6 |

The next request can never name a session's last answer, so a session of one request, and one whose only applied answer is its last, are missed (2 of 5). The acknowledgement behind the publication misses none and stays wrong only where the client's own word is wrong (the undone array; seat h266 holds that case). It costs one call for each answer that asks: 6 calls in these 16 passes.

**The same in OpenCode 1.19.6** (`opencode serve`, the repository's plugin and mock provider, which here says that it counted each request at its bytes divided by 3.5; six fresh sessions, four of them behind a restart with a window of 20,000 tokens):

| session | requests of a turn that held the memory | the plugin's pass lines | tip | next request | acknowledgement |
|---|---|---|---|---|---|
| two prompts, a window of 200,000 tokens | 2 of 2 | applied, applied | +1 | +1 | +1 |
| one prompt | 1 of 1 | applied | +1 | +0 | +1 |
| first prompt 30,000 bytes | 2 of 2 | applied, applied | +1 | +1 | +1 |
| 40,000 bytes | 1 of 2 | `declined:invocation_budget`, applied | +1 | +0 | +1 |
| 45,000 bytes | 0 of 2 | `declined:invocation_budget` twice | +1 | +0 | +0 |
| 50,000 bytes | 0 of 2 | `declined:invocation_budget` twice | +1 | +0 | +0 |
| total, where 4 is right | 4 | 6 | 2 | 4 |

The plugin's log of the 45,000-byte session: "pass declined: invocation_budget (20339 charged tokens over 15000, growing from 45384 to 56948 bytes, under opencode-heuristic utf8-bytes-div-3.5-v" (cut at 260 characters by the record); its two requests held 45,092 and 45,250 bytes of messages and no block; the count went from 4 to 5.

**Which answers this concerns.** The pass client has 21 reasons to decline a pass (`PASS_DECLINE_REASONS`, `packages/opencode-plugin/src/shared/log-facts.ts:40`). By my reading of the path between the daemon's answer and the publication, these can come behind an answer that the daemon has committed: `invocation_budget`, `host_container`, `publication_failed`, `source_changed`, `history_unreadable`, `context_changed`, `stopped`, `superseded` and `cleared`, and `answer_late` where the daemon commits behind the client's deadline. I made `invocation_budget` happen in real sessions of both harnesses, and `host_container`, a changed message and a lost answer in scripted ones; the others I did not run. A serve is wrong only where no later request of the session carries the block either, so the sessions it concerns are those of one request and those that keep declining.

**Where it stands in the code.** Tip: `record_use_outcome`, `crates/daemon/src/lib.rs:11919`, called at `11914`, `12086` and `12349`. Branch: the same function builds the serve and either hands it off as before or holds it (`edit_confirmation::HeldServes`, `crates/daemon/src/edit_confirmation.rs`); `note_edit_confirmation` and `acknowledge_answer` in `lib.rs` release it; the client's part is `deliverTransformNotes` and the publication block of `transform-session-client.ts`.

**Cases in which the statement was not met.** Each of the fourteen sessions at the tip: the serve was written ahead of the answer. Five of them wrongly: in Pi the undone array and the first prompts of 50,000 and 60,000 bytes, in OpenCode those of 45,000 and 50,000 bytes.

**Sentences of the documents that the run contradicts.** None. Corrected behind the lead's ruling of 07:18: one document states this limit, and I had not read it: `packages/cli/README.md`, lines 459 to 466, "The daemon writes it whether or not the plugin then publishes the block or sends a model request, so the count shows compositions the daemon recorded and gives no evidence that the model received or used the rule." My runs put figures on that sentence and contradict none. `docs/host-wire-protocol.md` line 1093 defines `served_sessions` as a number of records, and the records were written. Line 4869 calls them a "record of which decisions a session was served"; five of these records (three in Pi, two in OpenCode) are of sessions that were sent none of the decisions.

**To run it again.**

```
git fetch origin eid-outside/eid-1/outside-h406-system && git checkout FETCH_HEAD
export PATH=/opt/node/line-24/bin:$PATH
bun install --frozen-lockfile && bun run --cwd packages/shm-native build:native && bun run build
cd packages/e2e-tests && S=$(mktemp -d "$TMPDIR/h406.XXXXXX")
E="H406_SCRATCH=$S H406_WINDOWS= H406_EXTRA_MEMORIES=30 H406_SCAN_WINDOW=20000 H406_SCAN_BYTES=30000,40000,50000,60000"
env $E H406_NAME=serves-switch-0 bun outside-h406/serves.ts                                     # a serve as at the tip: 8
env $E H406_NAME=serves-next H406_SERVE_AT_CONFIRMATION=next bun outside-h406/serves.ts         # held for the next request's word: 4
env $E H406_NAME=serves-ack H406_SERVE_AT_CONFIRMATION=ack bun outside-h406/serves.ts           # held for the acknowledgement: 6
O="H406_SCRATCH=$S TMPDIR=$S/t H406_SCAN_BYTES=30000,40000,45000,50000"; mkdir -p $S/t
env $O H406_NAME=serves-oc-0 bun outside-h406/serves-oc.ts                                      # OpenCode, as at the tip: 6
env $O H406_NAME=serves-oc-ack H406_SERVE_AT_CONFIRMATION=ack bun outside-h406/serves-oc.ts     # 4; with next: 2
jq -c '.sessions[] | [.name, (.requests|map(.has_block)), .use_outcome.served_sessions, .edit_confirmation.acked]' $S/out/serves-ack.json
```

The switch's value chooses the way: `next` lets no answer ask, so only a later request's word releases a serve; any other value lets the answer ask (records `serves-next.json`, `serves-ack.json`). The tip's column was run with the fixture built from the default branch's `crates/daemon/src/lib.rs` and `transform.rs` (record `serves-tip-daemon.json`), and again with my branch's daemon and no switch (`serves-switch-0.json`, the same eight counts). The OpenCode columns: `serves-oc-tip-daemon.json` (the tip's daemon), `serves-oc-0.json`, `serves-oc-next.json`, `serves-oc-ack.json`. The tip's column was run once more with the pass client's file of the default branch in place of my branch's, so with nothing of mine in either process but the drivers: the same 8 counts for Pi and 6 for OpenCode (`tip-plugins/`, added 06:35). All records stand on the branch under `outside/h406/out/`.

**As a test.** `packages/e2e-tests/outside-h406/serve-count.test.ts` on the branch (outside the lanes) states the property with three of the Pi sessions and takes its expected count from the requests that the faux provider was sent: `bun test outside-h406/serve-count.test.ts` ends with "1 pass, 1 fail"; the test of the daemon as it stands fails with "Expected: 2, Received: 3", and the same test with the daemon started under `EIDNARA_H406_SERVE_AT_CONFIRMATION=ack` passes.

**Limits.** Two runs of each column with the same counts, one memory counted, eight Pi sessions and six OpenCode sessions of one to three turns. The fixture daemon in a debug build; a faux provider for Pi and the mock provider for OpenCode. The held serve stands in the daemon's memory: a daemon that ends drops it, and a serve is then never written, where the tip had written it at once. While a serve waits, the pass itself advances the session's last transform, and the job does so once more when it is released. The switch is a prototype's and off by default: the daemon's library tests ran with it off (4,967 passed, and the 13 that failed under the load of the whole run passed alone), and none ran with it set.

**What I would change.** Write a serve when the consumer has said that it applied an answer with the block, and let the answer ask for that word where something waits on it, as the daemon already does for notes (`note_deliveries`, `transform.ack`). The README of the command says already that a serve is no evidence that the model received the rule; the line that the command prints beside its two counts does not ("Counts cover the project's unretired serves; a serve is counted disputed when a dispute or contradiction committed after it. Where memory is off for the project both are 0.", `packages/cli/src/commands/review.ts:526`).
