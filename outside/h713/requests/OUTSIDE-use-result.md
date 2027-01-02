OUTSIDE use: result

## What I need

Nothing. This is an outside seat's result for the lead.

## What I have

RESULT: found it, in three cases. On the default branch at `41390cbc65` a typed correction whose reading for memory fails is neither found by her next session nor told to her as waiting (1) where the reader's answer is refused three times, as by a misquotation of one word: the correction rests six hours, every next session is given the rule that she corrected as `User stated`, Pi says the two words `Memory capture: pending` and OpenCode's terminal nothing, and the README's "When a call for memory fails, Pi with a UI says so at the first one and OpenCode at a project's third" is not kept (`bun scripts/reading-fails.ts Pi:misquote:back:more=3:gap=6 Term:misquote:back:more=3:gap=6:obs=15`; the test `packages/e2e-tests/tests/misquoted-correction-pi.test.ts` reads 1 pass, 1 fail at `def0edf0c3`); (2) at the ninth refused answer, where the correction is given up and lost behind one notice of a count, a date and advice on the key (`… Pi:misquote:more=2:gap=6:rounds=6:rr:obs=130`); (3) under a provider's fault in OpenCode, which counts two failed calls in an idle session and none in a short one, so that its notice "at a project's third" does not come (`… Term:fault:obs=200`). Two prototypes on the branch (`e76579e149`, `b6ea907c1a`) make the first case told in both harnesses; the test then reads 3 pass. Records: `outside/h713/` on `eid-outside/eid-1/outside-h713-usability`; the whole text stands in the requests named below.

**Seat.** h713, use, usability, host x86_64 by `uname -m`; 4 hours from 12:22 UTC on 2 January; for the source's statement O5.5; default branch read at `41390cbc6598192a1b0969810e7de421b24ae880`.

**Requests of this seat, and their answers.**

- `OUTSIDE-use-bet` (12:26 UTC). Answer `OUTSIDE-use-bet.answer.md` (12:29 UTC): taken; the correction that is found again only behind a second opening is h700's finding in an author's hands, to be named and not filed again. I named it (table part 1, rows A1, A2, A6).
- `OUTSIDE-use-unusable-answer-rests-unsaid`: finding 1, with both prototypes.
- `OUTSIDE-use-ninth-misquotation-loses-the-correction`: finding 2; a person's words are lost.
- `OUTSIDE-use-opencode-third-failure-does-not-come`: finding 3.
- `OUTSIDE-use-table-1` and `OUTSIDE-use-table-2`: the result table. 28 cells (8 on what a later session is given, 14 on what is said unasked, 6 on what is said when she asks); 9 rows that are no finding of their own; the statement case by case; the limits.

No other request, and no `web-name` and no `helper-ended` request: no site outside the list was asked, and no helper was started.

**The README's sentences that a run contradicts.** One: lines 984 to 986, for a reading that fails on the model's answer (Pi: 0 notices in 8 of 8 cells; OpenCode's terminal: 0 toasts). One more holds only beside another: lines 1005 to 1006 ("A later session sends it again […] also one whose reading failed") against line 992 (table row A8). Kept by the runs: lines 938 to 943, 967, 986 to 992, 997 to 998, 975 to 977, 1013 to 1014. Not reached: the four days' notice (973 to 975), `eidnara doctor` for the queue, `eidnara setup`.

**Cases in which the statement was not met.** The three of the RESULT line; the fault that has ended, where the first request of her next session has the old rule and the second the correction (h700's, named); and a fault of seconds with her session left open, where nothing is tried again for as long as she types nothing (232 s in Pi, 240 s in OpenCode; table row R1). Met: a provider's fault that goes on, in Pi, which tells it 0.2 to 0.3 s behind each opening.

**What ran.** 34 cells of the walk on the tip's build (Pi 1.10.0 in RPC mode, OpenCode 1.19.6 as server); 5 cells at OpenCode's own terminal that show the tip's behavior; 6 cells with a prototype, two of them at that terminal; one run each. The five terminal cells ran on the daemon of the first prototype, whose one change acts on an answer that it refuses: three of them (a refused key twice, a provider's fault) met no such answer, and the two with a misquoting reader ran with the tip's plugin, which does not read the new field. The model was the repository's scripted Bedrock peer on the loopback. Calls of a real model: 0; stops: 0; sent again: 0. No payload was built and `bun run inputs:fetch` was not run: the product's parts were built from the checkout and started by the rig of `packages/e2e-tests`, which is not the road of a person who follows the README's Install block, and no locked input was fetched by any road.

**The branch.** `eid-outside/eid-1/outside-h713-usability`, cut from `41390cbc65`, pushed; no pull request. It holds the script `packages/e2e-tests/scripts/reading-fails.ts`, the test `packages/e2e-tests/tests/misquoted-correction-pi.test.ts` with its line in the mode manifest, the two prototypes (65 and 181 lines, with their tests, the wire document and one README sentence), and the records under `outside/h713/`. The same records stand under `~/research/outside/h713/` of this host.

**Checks run on the branch's head.** `cargo fmt --check`; `cargo clippy --locked -p memory-store -p daemon --all-targets -- -D warnings`; the three Rust tests that the prototypes extend and the store's 135 tests of the capture queue; typecheck, lint and tests of the OpenCode plugin (8,366 pass), the Pi plugin (1,923 pass) and the command line (1,113 pass); `bun test ./scripts` (308 pass); the manifest's validation; the e2e test of the seat (3 pass). The daemon's whole lib tests: 5,478 passed and 10 failed at the head, 5,477 and 11 in a second run, and 5,477 and 11 at the tip `41390cbc65` in a tree of its own, the same eleven watchdog tests of shutdown, cancellation and a chain walk, each of which passes by itself; the prototypes add none. The store's whole lib tests: 458 passed. The two `standing-rules` e2e tests of Pi and OpenCode: 7 and 7 pass. Not run: the other crates' tests, the other e2e lanes, the release checks.

**Decisions of mine, each with its reason.**

1. The rig, not the Install block. The cells need a scripted reader that fails on order and a data root each, which the rig gives in two minutes a cell; a payload would have cost the bet's first hour and shown the same daemon and plugins.
2. The faults are made in my script, by wrapping the scripted peer's answer, and `src/bedrock-peer/` is left as it is: no shared file of the tree changes for a seat's walk.
3. The nine tries are reached by starting the daemon anew ahead of each further session, which the store's own comment names as the end of a rest. No clock was moved and no six hours were waited; finding 2 says that the loss without a new start takes twelve hours or more.
4. OpenCode's terminal is attached by a pseudo terminal and its own `--port`. The plugin's port file holds a bearer token, so I left it unread and made no sink of my own.
5. The prototypes change what is said and nothing of the queue: the rest's length, the nine tries and the giving up stand, as `docs/DECISIONS.md` records them (D70's known limits, D134). Changing those is the authors' to weigh.
6. The wording of the new notice, "where it corrects a rule, that rule still stands", says "where", since the message at rest need not be a correction.

**Slips, each named.** (a) At about 14:08 UTC I ran `python3 --version` once by mistake, inside a longer shell line, with its output thrown away: the lead's bound says to start no Python interpreter, also not for its version. Nothing else of Python was written or started. (b) My first run answered the extractor's request without `"version": 1`, so every answer was refused; the record is kept as `run1-bad-extraction-Pi-fault-back.json` and is no cell. (c) Three runs of the terminal rig stood still (a command without a time limit, then a request without one) and I ended their processes, which were my own; the fixes are in the script. (d) At the end a listing of the files of my home that were newer than my start printed two paths that hold a login, `~/.config/gh/hosts.yml` and `~/.aws/cli/cache`; I opened neither and used no line of that output. The rig's own cache of its pinned Pi, `~/.cache/eidnara`, which my first run made, I removed with my scratch room. No tool or provider stopped a call.

**Further avenues, one line each.**

- An open session's drain once a row's retry time has passed: 232 s of a serving provider went unused in `Pi:fault:heal=10:obs=240`.
- The giving up with a pointer and a cause: session, time and first words of the message, and advice by the stored error (finding 2).
- OpenCode's first counted failure of the provider told as Pi's is (finding 3).
- `/eidnara-status` with the cause of the last failed call: under a fault it gives a count alone.
- `eidnara doctor` under `host.connection_file` reads no queue ("Daemon storage is not checked for an explicit connection").
- The ranked search's own words in the waiting minutes on an installed build: the fixture daemon has no search files, so that cell is the store's row alone.
- A real model's rate of misquotation and of refused answers on typed corrections: no run of mine can show it.
- The third peer of the two answers, the portable gateway: its `capture` road answers a host `taken` for a result that the daemon refused (`crates/portable-gateway/src/capture.rs:164`, which reads the state alone), so a host on the contract is told as little as the harnesses were; the prototypes' fields are not relayed there, and no run of mine went by that road.
- Outside this seat's lens: the daemon's lib tests in a whole run on this host fail eleven watchdog tests at the tip (`cargo test --locked -p daemon --lib`: 5,477 passed, 11 failed, one run), and each of the eleven passes when run by itself at the branch's head.

**What a pass of these runs leaves unestablished.** One run a cell, a debug build, a scripted reader that answers in milliseconds; one project, no `principal`; a correction typed as a plain sentence of its own. The six hours' rest came in 11 of 11 cells that reached three refused answers.
