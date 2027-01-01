# Outside seat h539 (explore, fields; O5.3): what stands where

The seat's bet: the rendered boundary of a session, read as a network reads a sender's window. A pass whose request
does not declare the rendered boundary serves that boundary again and folds nothing behind it; the comparison runs
the default branch's way and two holds in one binary.

- `crates/daemon/src/transform.rs`: the prototype (one condition behind the plan of a pass, and the switch of the
  arms for a test binary and the fixture host, `H539_UNDECLARED_ADVANCE` = `advances`, `declared` or `held`).
- `crates/daemon/src/transform/outside_h539.rs`: the roads through the handler against a real store.
  `cargo test --locked -p daemon --lib h539_ -- --nocapture --test-threads=1 | grep '^h539'`
- `packages/e2e-tests/outside-h539/run.ts`: the same roads through the fixture daemon and the wire, profile `pi`,
  with the consumer and the rig of outside seat h365 (`h365-consumer.ts`, `h365-rig.ts`, copied from
  `eid-outside/eid-1/outside-h365-ergonomics` at `15ffe4e889`, one import's path changed).
  `cd packages/e2e-tests && H365_SCRATCH=$(mktemp -d "$TMPDIR/h539.XXXXXX") bun outside-h539/run.ts | grep '^h539wire'`
- `outside/h539/records/h539-lib-table-run1.txt` to `run3.txt`: the lines of three runs of the library test (451 lines
  each, the same byte for byte).
- `outside/h539/records/h539-wire-table-run1.txt` to `run3.txt`: the lines of three runs through the daemon process
  (189 lines each, the same byte for byte); `wire-cases/` holds the exchanges of the first run, one file a road and arm.
- `outside/h539/records/suite/`: the daemon's library tests under each arm as the binary's default: the result line
  and the names of the failed tests, and the two runs of the default branch's own build.
- `outside/h539/requests/`: the seat's requests as they stood at its end.

Nothing here is part of a tree that lands. No model was called.

Added behind the first push:

- `packages/opencode-plugin/src/hooks/context/outside-h539.test.ts`: what the shipped OpenCode client declares in
  `boundary` behind an answer that did not go into the request (a lost answer to a request that declared a segment,
  a lost answer to a request with `null`, an answer whose recipe the client refused), against a fake daemon.
  `cd packages/opencode-plugin && bun test src/hooks/context/outside-h539.test.ts`; its lines stand in
  `outside/h539/records/h539-plugin-lines.txt`.

Added with the prototype's second part (an edit under a summary whose answer no request has declared takes the
summary back, commit `3e9ba9c6e1`):

- `outside/h539/records/both-parts/`: the lines of three runs of the library test with both parts (485 lines each,
  the same byte for byte) and of three runs through the daemon process with the road of an edit behind a lost answer
  (220 lines each, the same byte for byte); `wire-cases/` holds the exchanges of the first of those runs; `suite/` the
  daemon's library tests under each arm with both parts, and two tests run alone under each arm.
- `outside/h539/records/h539-lib-table-run*.txt` and `h539-wire-table-run*.txt` are of the first part alone.

Added with the run in a real OpenCode:

- `packages/opencode-plugin/src/hooks/context/transform-session-client.ts`: an instrument of the seat's branch
  (`loseForSeatH539`, 26 lines): with `H539_LOSE_ADVANCING_ANSWERS=3:2` the client lets three answers through that
  name a newer boundary than their request declared and loses the two behind them, each as a deadline that expired
  behind a possible send. Without the variable it does nothing. No part of a tree that lands.
- `packages/e2e-tests/outside-h539/oc-real.ts`: one conversation in a real `opencode serve` (OpenCode 1.19.6) with
  the built plugin, the fixture daemon and a scripted provider, after seat h332's `outside-h332/oc-serve.ts`.
  `cd packages/e2e-tests && H539_UNDECLARED_ADVANCE=<arm> H539_LOSE_ADVANCING_ANSWERS=3:3 H539_ORDINARY=10 H539_LOST=0 bun outside-h539/oc-real.ts | grep '^h539oc'`
  (the plugin's dist must be built behind the instrument: `bun run --cwd packages/opencode-plugin build`).
- `outside/h539/records/real-opencode/`: the lines of 36 runs (three arms, no answer lost and one, two and three
  lost, three runs each) and `table.txt`, the lines of each cell without the plugin's own pass lines.

Added with the run in a real Pi:

- `packages/e2e-tests/outside-h539/pi-real.ts`: one conversation in a real Pi (the repository's pinned Pi 1.10.0 in
  RPC mode, the repository's plugin, the fixture daemon, a scripted provider), after seat h365's
  `outside-h365/real-pi.ts`.
  `cd packages/e2e-tests && H539_UNDECLARED_ADVANCE=<arm> H539_LOSE_ADVANCING_ANSWERS=3:1 H539_TURNS=44 H539_PRINT_FROM=28 bun outside-h539/pi-real.ts | grep '^h539pi'`
- `outside/h539/records/real-pi/`: the lines of 36 runs (three arms, no answer lost and one, two and three lost,
  three runs each) and `table.txt`; `outside/h539/records/real-opencode/lines-advances-daemon-stands-still-three-turns.txt`
  is the OpenCode run in which the daemon stood still for three prompts.

The requests of the seat (`outside/h539/requests/`), as they stood when the seat ended, with the lead's answers:
`OUTSIDE-explore-bet`, `OUTSIDE-explore-hold-until-declared` with its parts `-2` and `-3`,
`OUTSIDE-explore-one-lost-answer-folds-twice-in-pi`, `OUTSIDE-explore-edit-behind-a-lost-answer`,
`OUTSIDE-explore-result-table` with `-2`, `OUTSIDE-explore-result`, `OUTSIDE-explore-python-started-once`.

Added at the seat's end:

- `packages/e2e-tests/outside-h539/pi-real.ts` takes `H539_BALLAST` (the tokens of ballast in each prompt, 2,000
  where it is not set). `outside/h539/records/real-pi/other-sizes/`: the lines of 36 runs at 1,000 tokens a turn
  (80 turns) and at 4,000 (26 turns): three arms; no answer lost, the third fold's answer lost
  (`H539_LOSE_ADVANCING_ANSWERS=2:1`) and the fourth's (`3:1`); two runs each, the same lines.
- `crates/daemon/src/transform/outside_h539.rs` holds a fifth test,
  `h539_a_boundary_found_by_discovery_is_taken_as_declared`: a consumer that starts anew behind a lost answer finds
  the rendered boundary by `transform.boundary` and declares it, and the pass moves on under every arm.
  `outside/h539/records/both-parts/h539-lib-table-with-discovery-run1.txt` to `run3.txt`: the lines of three runs of
  the five tests (519 lines each, the same byte for byte; the last 485 are the lines of
  `h539-lib-table-both-parts-run*.txt`).
- Two more requests stand in `outside/h539/requests/`: `OUTSIDE-explore-listed-the-scratch-root` and
  `OUTSIDE-explore-sweep-of-the-campaigns-branches`.
- `crates/daemon/src/transform.rs`: a second instrument, `late_for_seat_h539` (off without its variable, no part of
  a tree that lands): with `H539_LATE_ADVANCING_ANSWERS=3:1` the process lets three passes through whose answer names
  a newer boundary than their request declared and holds the one behind them back for 6.5 s behind its commit, so a
  consumer with a deadline of 5 s gives the pass up though its summary is rendered. `pi-real.ts` takes
  `H539_THINK_MS`, the wait behind each turn (300 where it is not set).
  `cd packages/e2e-tests && H539_UNDECLARED_ADVANCE=<arm> H539_LATE_ADVANCING_ANSWERS=3:1 H539_THINK_MS=2000 H539_TURNS=44 H539_PRINT_FROM=28 H539_PASS_LINES=1 bun outside-h539/pi-real.ts | grep '^h539pi'`
- `outside/h539/records/real-pi/late-answer/`: the lines of 10 runs with a late answer in the place of the client's
  instrument: three arms with two seconds between the turns, two runs each (`pi-late-think2000-*`), and at the
  script's own pace `advances` twice and the holds once each (`pi-late-*`).
  `lines-advances-lose-none-turns-1-to-30.txt` beside them shows the first folds of the conversation (turns 16, 23
  and 29).
