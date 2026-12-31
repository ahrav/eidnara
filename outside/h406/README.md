# Outside seat h406 (explore, system), campaign eid-1: the word that an answer was applied

For the source's statement O5.3: an applied edit is confirmed before history advances, and a user instruction stays
distinct from untrusted tool output. 31 December 2026, from 04:52 UTC, x86_64 Linux (`uname -m`), 96 cores,
Bun 1.3.14, Node.js 24.24.0, Pi 1.10.0, OpenCode 1.19.6. Cut from the default branch at
`abd710e55c590ff6dfe68aa80c9acd2e256b50ca`.

No part of a tree that lands, and no pull request. The branch holds a prototype in the product's tree (the daemon
and the pass client), drivers under `packages/e2e-tests/outside-h406/`, and the records and requests of the seat
under `outside/h406/`.

## The bet

The acknowledgement of an applied history edit that the built system already half holds. Both plugins run their
passes through one client, which knows in one place whether an answer was applied and names the applied output in
the next request (`previous_output_revision`); the daemon reads that name for a recipe's keep source alone. The seat
measured how exact that name is, built the count that the daemon does not keep, and followed one thing that the
daemon advances with its answer and that a person reads later: the count of serves.

## What the records show, in one line each

- The next request names every applied answer in plain sessions of both harnesses (31 of 31, 31 of 31; 65 of 65
  with tool calls), names none of 19 answers that were not applied, and misses where the process was begun anew
  (3 of 31 in each real session), where the client retains nothing or serves more than 64 sessions (11 of 11, 70 of
  70) and where a retained message changed in place (4 of 11).
- Notes have a receipt (`transform.ack`, `transform.nack`, sent by both plugins); the history edit of the same
  answer has none; the edit receipts of Section 7.8 serve no session.
- "Unretired serves" (`review.use_outcome`) counts sessions whose requests went out without the memory: 8 where 5
  Pi sessions were given it, 6 where 4 OpenCode sessions were.
- With the prototype: a count of what no request named on `session.status`; one member that closes two of the
  three kinds of miss; an acknowledgement that the answer asks for, which brings the serve count to 6 (Pi; one
  session in which another extension undid the plugin's array stays wrong) and 4 (OpenCode), where the next
  request's word alone gives 4 and 2.

## The prototype

- `crates/daemon/src/edit_confirmation.rs` (new), `crates/daemon/src/lib.rs`, `crates/daemon/src/transform.rs`:
  the ledger and its line `eidnara-edit-confirmation`, `edit_confirmation` on `session.status`, the request's
  `applied_output_revision`, the answer's `confirm_wanted`, `transform.ack` with an `output_revision`, and the serve
  that waits. The serve waits only where the daemon is started with `EIDNARA_H406_SERVE_AT_CONFIRMATION`: the value
  `next` releases it by a later request's word alone, any other value lets the answer ask for an acknowledgement.
  Without the variable a serve is written as at the tip.
- `packages/opencode-plugin/src/hooks/context/transform-session-client.ts`: the member in every request, and the
  acknowledgement behind the publication where the answer asks.

## The drivers (`packages/e2e-tests/outside-h406/`)

- `scripted.ts`: the shipped pass client over the plugins' own transport against the fixture daemon, with a source
  of the seat's own in a harness's place and a tap that can lose an answer, refuse a publication, change a message
  in place, begin the process anew; also a raw consumer that names nothing, and many sessions in one process.
- `real-pi.ts`, `real-oc.ts`: one real session of each harness (plain, with tool calls, with restarts), and the
  ledger behind it. Their frame is borrowed from seat h365's runners.
- `serves.ts`, `serves-oc.ts`: one seeded memory, fresh sessions of the project, and `review.use_outcome` behind
  each.
- `ledger.ts`: readers of the daemon's lines and of the plugins' pass lines.
- `serve-count.test.ts`: the serve count as a test, outside the lanes. It fails as the daemon stands ("Expected: 2,
  Received: 3") and passes where a serve waits for the acknowledgement.

## To run

```
export PATH=/opt/node/line-24/bin:$PATH
bun install --frozen-lockfile
cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked
bun run --cwd packages/shm-native build:native && bun run build
cd packages/e2e-tests && S=$(mktemp -d "$TMPDIR/h406.XXXXXX") && mkdir -p $S/t
H406_SCRATCH=$S bun outside-h406/scripted.ts                                   # every scripted case
H406_SCRATCH=$S bun outside-h406/scripted.ts many-sessions-70 raw-nothing-applied
H406_SCRATCH=$S TMPDIR=$S/t H406_NAME=real-pi bun outside-h406/real-pi.ts
H406_SCRATCH=$S TMPDIR=$S/t H406_NAME=real-oc H406_TOOLS=3 H406_TURNS=16 bun outside-h406/real-oc.ts
E="H406_SCRATCH=$S H406_WINDOWS= H406_EXTRA_MEMORIES=30 H406_SCAN_WINDOW=20000 H406_SCAN_BYTES=30000,40000,50000,60000"
env $E H406_NAME=serves-switch-0 bun outside-h406/serves.ts
env $E H406_NAME=serves-ack H406_SERVE_AT_CONFIRMATION=ack bun outside-h406/serves.ts
H406_SCRATCH=$S TMPDIR=$S/t H406_SCAN_BYTES=30000,40000,45000,50000 bun outside-h406/serves-oc.ts
```

Records go to `$S/out/`; a case's data directory is removed when the case ends.

## The records (`outside/h406/out/`)

`real-*.json` and `scripted-*.json`: the first run of each session and case; `second/`: a second run; `ack/`: the
scripted cases with the acknowledgement; `times/`: the same scripted session against the tip's daemon and the
branch's, three runs each; `ack-times/`: with and without the acknowledgement, three runs each; `serves*.json`: the
serve counts (`serves-tip-daemon.json` and `serves-oc-tip-daemon.json` against a fixture built from the default
branch's `crates/daemon`). `outside/h406/requests/` holds the seat's requests as it left them.

## Limits

One host and one build. The daemon is the fixture example in a debug build with the repository's scripted
summarizer; no provider's model ran, and the shipped `eidnara-host` did not run. The measure of "applied" is the
pass client's own word. The count and the serve that waits stand in the daemon's memory and end with it. The paths
in the records are those of the seat's scratch directory, which is gone.

## Added behind the first table

- `real-oc-many.ts`: 70 sessions in one real OpenCode server, two prompts each in turn: the tip's member names 0 of
  70 first answers (140 of 140 passes applied), this branch's 70 of 70; with 60 sessions both name 60 of 60.
- `scripted.ts paged`: requests that go out in pages carry the member (11 of 11).
- `H406_USAGE=size` for `real-pi.ts` and `real-oc.ts`: the mock provider counts each request at its size; over 72
  prompts 10 answers of the Pi session and 6 of the OpenCode session moved the boundary, and each was acknowledged.

## The fourth part: the word from Pi's last hook

- `packages/pi-plugin/src/index.ts`, `packages/pi-plugin/src/transform/pi-transform.ts` and the pass client
  (`confirmLater`, `notSent`, `acknowledgeAnswer`): Pi's plugin keeps an applied answer's revision until
  `context_with_system`, which Pi fires behind every `context` handler, and acknowledges only where the first message
  is the one that the pass published (compared as JSON text); else the client forgets the answer. The serve count of the eight Pi
  sessions is then 5 where 5 is right (tip 8; an acknowledgement behind the publication 6). Records: `out/hook/`.
- `serve-count.test.ts` holds the session in which a second extension undoes the plugin's array as its fourth: as
  the daemon stands, "Expected: 2, Received: 4".
