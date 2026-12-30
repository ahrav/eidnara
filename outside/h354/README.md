# Outside seat h354 (use, ergonomics; statement O5.1)

What makes two sends of an explicit write one write, read from the documents and run on a build of the default branch
at `e5bbd3833`. Host x86_64, 30 December 2026, 17:41 to 21:41 UTC. No pull request belongs to this branch.

## What stands here

| Path | Holds |
| --- | --- |
| `result-table.md` | every cell: road, what was changed against the first send, the answer word for word, the count |
| `proposed-wire-section.md` | a draft of the section that states a commit's identity, each sentence with its cell or its line of code |
| `records/` | one file a road, as the runs printed them; `e2e-pi-repeat-fail-run*.txt` are the tests at the tip, `e2e-pi-repeat-prototype-run*.txt` at the prototype |
| `rig/env.sh`, `rig/tool.ts` | the seat's driver: the fixture daemon on a data root of its own, and the plugins' own memory tool body and mark command over the plugins' transport, one process a call (after the rigs of seats h249 and h313) |
| `../../packages/e2e-tests/tests/repeated-tool-call-id-pi.test.ts`, `repeated-tool-call-id-opencode.test.ts` | four tests in real Pi and three in real OpenCode under a provider whose tool-call ids repeat |
| commits `e91ca4b1d`, `2bc88232c` | the prototype: a Pi tool call under an id that already has a result is another execution; an OpenCode tool call is named by its id and the message that made it |

## The findings, as filed with the lead

1. Under a provider whose tool-call ids repeat in a session, every memory write after the session's first is refused:
   "Error: The operation key was already used." (first test; cells Z1 to Z10)
2. With Eidnara on, the model is not sent a tool call and its result where the call's id repeats an earlier one; the
   daemon's log alone says so. (second test; cells P3 to P5)
3. A second session note under a repeated id is not saved, and the tool answers "Saved session note #1." (third test)
4. The rule that makes two sends of a write one write stands in no document. (`proposed-wire-section.md`)
5. A mark typed again from another session or the other harness writes a commit that changes nothing and answers
   "Applied"; in its own session it answers "Unchanged". (cells K1 to K8)
7. Of two tool calls of one answer whose ids share the part ahead of the bar (`c1|i1`, `c1|i2`), the daemon leaves
   the second call out and sends its result without it. (fourth test of the Pi file; cells D5 and D6)
6. A write that is absorbed or refused leaves nothing an operator can read, and the store's record of who wrote a
   memory and when is printed by no command. (cells O1 to O7)

## To run the tests

```bash
export PATH=/opt/node/line-24/bin:$PATH          # Node 24 first; Bun 1.3.14
bun install --frozen-lockfile
cargo build --release -p daemon --bin eidnara-host --locked
cargo build --release -p daemon --example direct_host_fixture --features direct-host-fixture --locked
bun run --cwd packages/shm-native build:native && bun run --cwd packages/shm-native build:js
bun run --cwd packages/opencode-plugin build && bun run --cwd packages/pi-plugin build
cd packages/e2e-tests
EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN=$PWD/../../target/release/examples/direct_host_fixture \
  bun test tests/repeated-tool-call-id-pi.test.ts
```

Run them against a release build of the daemon, as above: against a debug build the daemon asserts where the release build leaves the later tool turn out, the pass fails, and Pi's second test passes for that reason (`records/e2e-pi-bash-debug-daemon-log.txt`).

At the tip's plugin source all three of Pi fail, and of OpenCode the first and the third (OpenCode sends the provider both results of `bash`). At this branch's head Pi's second test alone fails: the daemon still leaves the later tool turn out of the provider's request. For OpenCode's file put `opencode` 1.19.6 on the PATH and name it in place of the Pi file.

## To run a cell of the table

`rig/env.sh` names this seat's scratch directory and the checkout by their paths on the seat's host; set `S` and
`REPO` in it and `REPO` in `rig/tool.ts` to yours. Then, in a shell that sourced it: `up <root>` starts the fixture
daemon on a data root, `cell <root> <label> <pi|opencode> <name or -> <project> <session> <call id> <action> '<args>'`
runs one call of the memory tool and prints the count, `markcell` one mark, `seed` one seeding statement, and
`down <root>` ends the daemon.

## Limits

Each cell was run once, but for the three tests (three runs each at the tip and at the prototype). The repeated id
came from the repository's mock provider; no server of another maker was run. OpenCode was run as a process in the three tests and at the tool's body in the cells of the table.
The contract's `write` answers `denied` at the tip, so none of its sentences was run.
