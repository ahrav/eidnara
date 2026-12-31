OUTSIDE explore: the next request already says whether an answer was applied, and the daemon reads it for the recipe alone: 31 of 31 in a plain Pi session, 31 of 31 in OpenCode, 0 false in 19 answers that were not applied, 3 kinds of miss

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h406 (explore, system; O5.3). Host x86_64 (`uname -m`), 96 cores. Build: the default branch at `abd710e55c590ff6dfe68aa80c9acd2e256b50ca` for both plugins; the daemon is the example `direct_host_fixture` of my branch `eid-outside/eid-1/outside-h406-system` (commit `41f9db8eb5`), which serves each pass as the tip does and adds one count and one log line (the ledger of the finding `OUTSIDE-explore-prototype-applied-revision`). Bun 1.3.14, Node.js 24.24.0 first on the PATH.

**The statement.** O5.3, first half: an applied edit is confirmed before history advances.

**What I looked for.** Seat h365 showed that the wire has no request that confirms an applied history edit, and that the daemon's rendered boundary moves with its own answer. I asked what the shipped plugins already send that could be that confirmation, and how exact it is. Both plugins run their passes through one client (`createTransformSessionClient`, `packages/opencode-plugin/src/hooks/context/transform-session-client.ts`; the Pi plugin imports it in `packages/pi-plugin/src/transform/pi-transform.ts:519`). That client decides in one place that an answer was applied (the publication block, lines 3155 to 3232 at the tip, ending in `finishPass(true)`), keeps the applied output under its revision, and names that revision in the next request: line 2755, `previousOutputRevision: previousApplied?.revision`, which goes out as `previous_output_revision`. The daemon reads the member in two places of one function, `crates/daemon/src/lib.rs:12442` to `12449` for the native profiles and `12501` to `12507` for the others at the tip, each under the comment "The retained output stays a keep source only for the revision the caller says it applied", and by nothing else: no count, no log line, no member of `session.status`.

**What I measured.** For each transformed answer of a session: did a later served request of the session name it (the daemon's line `eidnara-edit-confirmation`, which holds the revision issued before and both named revisions), and did the client apply it (its own pass line `rust pass: ... applied=true`, or its outcome in the scripted sessions).

Real sessions (the repository's runners, mock provider, scripted summarizer; 32 prompts, or 18 prompts with three `bash` tool calls in each of 16; the count told to the daemon is 60,200 of 70,000 tokens at every request, so most answers fold):

| session | answers | followed by a served request | applied by the plugin's pass lines | named in `previous_output_revision` | answers that moved the boundary and were followed | of them named |
|---|---|---|---|---|---|---|
| Pi 1.10.0, plain, client of the tip | 32 | 31 | 32 of 32 | 31 | 27 | 27 |
| Pi, plain, client of my branch | 32 | 31 | 32 of 32 | 31 | 27 | 27 |
| OpenCode 1.19.6, plain | 32 | 31 | 32 of 32 | 31 | 29 | 29 |
| Pi, 48 tool calls | 66 | 65 | 66 of 66 | 65 | 32 | 32 |
| OpenCode, 48 tool calls | 66 | 65 | 66 of 66 | 65 | 63 | 63 |
| Pi, the process ended and begun anew three times on the session file | 32 | 31 | 32 of 32 | 28 | 26 | 24 |
| OpenCode, `opencode serve` ended and begun anew three times | 32 | 31 | 26 of 26 lines (a killed server loses its unflushed lines) | 28 | 29 | 26 |
| OpenCode, 70 sessions in one `opencode serve`, one prompt each and then a second one (added 06:27) | 140 | 70 | 140 of 140 | 0 | 0 | 0 |
| OpenCode, 60 sessions the same way | 120 | 60 | 120 of 120 | 60 | 0 | 0 |

The three answers not named in each restarted session are the three whose next request came from the new process (answers 10, 18 and 26; the lines of the answers behind them, 11, 19 and 27, read `applied_named=- previous_named=- verdict=named_none`).

Scripted sessions of the same client (the plugins' own transport `HostModuleTransport`, a source of my own in a harness's place: 201 Pi rows that grow by two a turn, 12 turns, 11 followed answers; a tap writes down each request's members and each answer; every third turn is disturbed):

| case | applied / not applied, by the client's outcome | applied and named (hit) | applied and not named (miss) | not applied and named (false) |
|---|---|---|---|---|
| plain | 11 / 0 | 11 | 0 | 0 |
| the answer lost behind the daemon's commit (the transport's error `outcome_unknown` in the answer's place) | 8 / 3 | 8 | 0 | 0 |
| the publication refused behind the answer (`publicationRejection`) | 8 / 3 | 8 | 0 | 0 |
| a message of the window changed in place while the daemon worked | 8 / 3 | 8 | 0 | 0 |
| no answer applied (6 turns, each publication refused) | 0 / 5 | 0 | 0 | 0 |
| a raw consumer that names nothing (h365's c02; 6 turns) | 0 / 5 | 0 | 0 | 0 |
| the newest message of the turn before grown in place ahead of the pass | 11 / 0 | 7 | 4 | 0 |
| the process begun anew ahead of the pass (a new client, a new transport) | 11 / 0 | 7 | 4 | 0 |
| the client may retain nothing (`retainedOutputBudgetBytes: 0`) | 11 / 0 | 0 | 11 | 0 |
| 70 sessions in one process, one pass each and then a second one (70 followed answers; the client retains outputs for 64 sessions) | 70 / 0 | 0 | 70 | 0 |
| the same with 60 sessions | 60 / 0 | 60 | 0 | 0 |

One disturbed turn word for word (the case of the lost answer, turns 2 to 4; the columns are the turn, the client's outcome, the boundary sent, `previous_output_revision` sent, the revision the daemon issued, its action and its boundary):

```
2  applied   null  44f4-18f63ed956f3bf44-1  44f4-18f63ed956f3bf44-2  HARD  m64
3  declined  m64   44f4-18f63ed956f3bf44-2  44f4-18f63ed956f3bf44-3  SOFT  m128
4  applied   m64   44f4-18f63ed956f3bf44-2  44f4-18f63ed956f3bf44-4  SOFT  m182
```

Answer 3 moved the rendered boundary from m64 to m128 and was lost; the request of turn 4 names answer 2. The daemon of the tip takes that as "no keep source" and nothing else.

**What it comes to.**

1. The member is sound in these runs: of 19 followed answers that the client did not apply (3 + 3 + 3 + 5 + 5), a later request named none.
2. It is complete in the plain sessions of both harnesses, with and without tool calls: 31 of 31, 31 of 31, 65 of 65, 65 of 65.
3. It misses in three cases, and the code says why. (a) A process begun anew holds no output: 3 of 31 in each real session, 4 of 11 scripted. (b) The client drops the member where a value of the retained output changed in place (lines 2725 to 2742 at the tip, `previousApplied = undefined`): 4 of 11 scripted; in the real sessions with tool calls it did not occur (0 of 130). (c) The client names the output only while it retains it, and it retains it only where it could reserve room (line 3125, `const applied = reserved && {...}`) and for 64 sessions a process within 64 MiB (`RETAINED_OUTPUT_SESSION_CAPACITY`, `RETAINED_OUTPUT_BUDGET_BYTES`): 11 of 11 with a budget of 0, and 70 of 70 where one process served 70 sessions in turn (0 of 60 with 60 sessions), in the scripted client and in a real `opencode serve` alike.
4. So at the tip the statement's first half is met one request late and unread: in the plain sessions every answer that advanced history (27, 27, 29, 32, 63) was named as applied by the next request, and the daemon did nothing with the name; the 19 answers that were not applied advanced history all the same (the boundary moved in 17 of them), and nothing at the tip records that they were not applied.

**Cases in which the statement was not met.** Every answer that moved the rendered boundary moved it ahead of any confirmation (by design, D78): 28, 28, 30, 32, 64, 27 and 30 answers in the seven real sessions. Of the scripted ones, the answers that moved it and that no request ever named as applied: 3 (lost), 3 (refused), 3 (changed in place), 4 of 5 followed (none applied), 4 of 5 followed (raw consumer).

**Sentences of the documents that a run contradicts.** None. Section 7.10.3 says of the member "the revision of the consumer's retained, applied output, when it offers one", and that is what the client sends. My bet counted `transform.ack` among the acknowledgements that no client sends; that was my misreading of a quotation, and both plugins send it for their notes (see `OUTSIDE-explore-two-receipts-one-answer`).

**To run it again.**

```
git fetch origin eid-outside/eid-1/outside-h406-system && git checkout FETCH_HEAD
export PATH=/opt/node/line-24/bin:$PATH
bun install --frozen-lockfile
cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked
bun run --cwd packages/shm-native build:native && bun run build
cd packages/e2e-tests && S=$(mktemp -d "$TMPDIR/h406.XXXXXX") && mkdir -p $S/t
H406_SCRATCH=$S bun outside-h406/scripted.ts                                     # the scripted cases, about 7 s each
H406_SCRATCH=$S TMPDIR=$S/t H406_NAME=real-pi bun outside-h406/real-pi.ts        # about 40 s
H406_SCRATCH=$S TMPDIR=$S/t H406_NAME=real-oc H406_TOOLS=3 H406_TURNS=16 bun outside-h406/real-oc.ts
H406_SCRATCH=$S TMPDIR=$S/t H406_NAME=real-pi-restart H406_RESTART_AT=8,16,24 bun outside-h406/real-pi.ts
H406_SCRATCH=$S TMPDIR=$S/t H406_SESSIONS=70 bun outside-h406/real-oc-many.ts              # about two minutes
jq -c .summary $S/out/real-pi.json; jq -c .table $S/out/scripted-lost-answer.json
```

The records of my runs stand on the branch under `outside/h406/out/` (`real-*.json`, `scripted-*.json`).

**Limits.** One host, two runs of each real session and of each scripted case, with the same counts in both. The daemon is the fixture example in a debug build with the repository's scripted summarizer, not the shipped `eidnara-host`; no provider's model ran. The client's own word is the measure of "applied": a harness or another extension that throws the plugin's array away behind the publication is not seen by the client, so not by this count (seat h266 holds that). The scripted source is mine and stands for no harness; the in-place growth and the empty retention are made by it and were not seen in a real session. The 70 sessions were run in a real OpenCode server as well, with the same 0 of 70.

**What I would change.** Count it where it already arrives: hold the revision issued last for each session against the revision the next request names, and say on `session.status` how many answers, and how many that moved the boundary, no request named. That needs no change of the wire for the plain case. For the three misses the client has to name what it applied also where it holds nothing of it; my branch does that with one member and counts both (`OUTSIDE-explore-prototype-applied-revision`).
