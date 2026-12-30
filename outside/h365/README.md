# Outside seat h365 (use, ergonomics), campaign eid-1: the consumer's side of one history edit, by the wire document alone

For the source's statement O5.3: an applied edit is confirmed before history advances, and a user instruction stays
distinct from untrusted tool output. 30 December 2026, 19:48 to 21:10 UTC, x86_64 Linux, Bun 1.3.14,
Node.js 24.24.0. Build: `origin/main` at `f3f162da0e5cff24c507b4abe6bf6440f40de00e`, the daemon as the example
`direct_host_fixture` (the daemon's own handler with the repository's scripted summarizer).

No part of a tree that lands. The product's tree on this branch is that of the commit it was cut from; the one change
of the product that the seat tried stands as a patch file (`prototype/h-tag.patch`) and is not applied.

## The bet

The seat sat where an engineer sits who must write or change a consumer of `transform` and has
`docs/host-wire-protocol.md` alone (Sections 7.8 and 7.10). It wrote a small consumer from those sections and ran it
against the tip's daemon. The requests that the seat filed stand in `requests/` as it left them.

## The files

- `packages/e2e-tests/outside-h365/consumer.ts`: the consumer. Each rule names the sentence of the document it was
  taken from; each fact taken from anywhere else is marked "OUTSIDE THE DOCUMENT".
- `packages/e2e-tests/outside-h365/rig.ts`: one daemon a case under a scratch directory, the looks behind each pass
  (`transform.boundary`, `session.status`), the record of a case. The transport and the fixture are the repository's.
- `packages/e2e-tests/outside-h365/run.ts`: the 27 cases.
  - `c01` to `c12`: applying and declaring (by the document; nothing applied; a lost answer; a boundary declared and
    the output not applied; a revision never issued; an older revision; no revision; a stale boundary; an unknown
    boundary; a window that does not start at its boundary; one body twice; a step back of the user).
  - `s01`, `s02`, `s03`, `s21`: calm passes with the applied output named; an error behind a fold; four passes at
    once; 1,000 messages in one window.
  - `s10`, `s10b`, `s10c`, `s10d`, `s22`: when the first fold comes with no pressure told; a small window that says
    `suffix_follows`.
  - `errors`: 39 bodies with one member spoiled each, and three of `transform.boundary`.
  - `confirm`: `retrieval.prepare`, `retrieval.apply`, `retrieval.confirm`, `transform.ack`, `transform.nack`.
  - `marks`: eighteen rows with right and wrong marks of what the user typed, with source capture on.
  - `marks2`, `marks3`, `marks-oc`: marked rows under a fold; what the summarizer's model is given of each.
- `packages/e2e-tests/outside-h365/real-pi.ts`: one real Pi session (Pi 1.10.0 in RPC mode, the repository's plugin
  and mock provider): a typed rule, a prompt template, a shell command, then work until Eidnara folds.
- `packages/e2e-tests/outside-h365/real-oc.ts`: one real OpenCode session (OpenCode 1.19.6 as `opencode serve`): a typed
  rule, a prompt with a file attached, a shell command, then work until Eidnara folds.
- `outside/h365/out/cases/<case>.json`: the record of the last of three runs of each case: every request without its
  rows, every answer without its recipe's values, what was applied, the looks. `marks2.prompt-lines.txt` and
  `marks2.system-lines.txt`: the lines of the summarizer's prompt and system text that the finding quotes.
  `real-pi.json`, `real-pi-2.json`, `real-oc.json`, `real-oc-2.json`: the two runs of each real session.
  `c01.daemon.log`: the fixture daemon's log of the seat's first run of `c01` (five passes, four folds), kept for
  what the log says of a fold.
- `outside/h365/out/proto/`: the same marks cases and the real Pi session with the patch applied, and what the
  daemon's unit tests ended with (`unit-test-results.txt`, `failed-with-patch.txt`, `failed-baseline.txt`).
- `outside/h365/prototype/h-tag.patch`: the patch.

## To run

```
export PATH=/opt/node/line-24/bin:$PATH
bun install --frozen-lockfile
cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked
bun run --cwd packages/shm-native build:native && bun run build
cd packages/e2e-tests
H365_SCRATCH=$(mktemp -d "$TMPDIR/h365.XXXXXX") bun outside-h365/run.ts            # all 27 cases, some 25 s
H365_SCRATCH=<dir> bun outside-h365/run.ts c02 confirm                             # some of them
H365_SCRATCH=<dir> TMPDIR=<dir>/t bun outside-h365/real-pi.ts                      # the real Pi session, some 40 s
H365_SCRATCH=<dir> TMPDIR=<dir>/t bun outside-h365/real-oc.ts                      # the real OpenCode session
```

Records go to `$H365_SCRATCH/out/cases/`; a case's data directory is removed when the case ends.

## What the records show, in one line each

- No request of the wire confirms an applied history edit; the daemon's answer says `committed: true` and the rendered
  boundary moves ahead of any word of the consumer (55 of 55 moves; six turns with no answer applied, five advances).
  Each answer is whole by itself: none of the 93 applied outputs lost or doubled a message.
- The document's one "confirm" (`retrieval.*`, Section 7.8) answers `disabled` on every route; nothing installs a
  receipt limit set. `transform.ack` is named once, has no specified body, and answers `{"ok":true,"updated":0}`.
- The transcript from which a fold is written gives `U:` ("`U:` means user") to a row marked `"userTyped": false`, a
  prompt template's body, a shell command's output on Pi, another extension's message and the text of a file attached
  in OpenCode.
- 12 of 15 `bad_request` answers name no member; four malformed marks draw `ok` and leave the row without a source.
- One sentence of Section 7.10.4 is contradicted by three runs: the first fold of a session comes at 0.5 percent of
  the window once the window holds 400 blocks.

## Limits

One host, one build, a fixture daemon with a scripted summarizer and no model of a provider; the profile `pi`, and one
window of `opencode-aisdk`; one real Pi session and one real OpenCode session, each run twice. The paths in the records are those of the
seat's scratch directory, which is gone.
