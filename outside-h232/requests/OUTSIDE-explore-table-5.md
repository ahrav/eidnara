OUTSIDE explore: table, part 5 of 5: the reader that the result named as not run, a session of each harness that is open through the act (6 labs, no failing cell)

## What I need

Nothing. This is part 5 of an outside seat's result table for the lead. It adds one reader to the table of reader by act in part 2 (`OUTSIDE-explore-table-2.md`) and lifts one limit of the result ("Not run: a session open through an act"). The lead took it at 06:31 UTC with three labs; the labs o4, o5 and o6 (the harness manages the context window) were added at 06:36 UTC and change no cell.

## What I have

Seat h232 (explore, system), host x86_64, the default branch's tip `ba46d9455`, release build, scripted model, Pi 1.10.0 and OpenCode 1.19.6, 29 December 2026, 06:15 and 06:34 UTC. Setup as in part 1: the fixture host with the production query route over the built payload, each lab on an equal copy of the stopped state of the simulated day (`state0`, the wide configuration, for o1, o2 and o4; `state0n`, the standard configuration of part 4, for o3, o5 and o6). In o4, o5 and o6 the user file holds `"compaction":{"enabled":false}`, so the harness manages the context window (Pi's plugin log: "eidnara_reduce unavailable in compaction-off mode").

**The step** (`lab/steps/o10-open.ts`, run by `lab/run-open.sh LAB ROOT ACT [FROM]`). A session of Pi and a session of OpenCode are opened and each is typed one turn ("An open session (pi), turn 1: how do we ship the monthly figures?"). Then the act, from outside the two sessions. Then two more typed turns in each of the two sessions, which stayed open. The scripted model's request log holds every request word for word; `tools/open-table.ts LAB` reads from it, for each typed turn, whether what the model was sent holds the rule's own sentence ("ledger export through the vorpaquin relay", "invoice archive on the selmbrudak volume"), and `tools/open-shape.ts` and `tools/open-block.ts` print the request's messages and the block.

**The acts.** Erase: `eidnara-host workspace erase-record --workspace w1 --directory <project> --key <the rule's id> --operator h232-seat` for the rule of each harness, each to the answer `{"joined":[],"state":"done"}`, exit 0. Reject: `/eidnara-memory-mark explicit_reject <the rule's id> --yes` for each rule, typed in a second Pi session ("## Eidnara Memory: Applied").

**The table: is the model sent the rule's sentence in the open session's request?** A cell reads Pi / OpenCode.

| Lab | Configuration | The context window is managed by | Act between turn 1 and turn 2 | Turn 1 (ahead of the act) | Turn 2 | Turn 3 |
|---|---|---|---|---|---|---|
| o1 | wide | Eidnara | erase-record of both rules, `done` | yes / yes | no / no | no / no |
| o2 | wide | Eidnara | explicit_reject of both rules | yes / yes | no / no | no / no |
| o3 | standard | Eidnara | erase-record of both rules, `done` | yes / yes | no / no | no / no |
| o4 | wide | the harness | erase-record of both rules, `done` | yes / yes | no / no | no / no |
| o5 | standard | the harness | erase-record of both rules, `done` | yes / yes | no / no | no / no |
| o6 | standard | the harness | explicit_reject of both rules | yes / yes | no / no | no / no |

Behind the act 0 of 24 requests of an open session hold the rule (6 labs, 2 harnesses, 2 turns), and 0 of them hold either made-up word anywhere in what the model was sent. The block is the request's first message and is built anew: in o1 Pi's block went from 1,738 bytes with the two lines of `<PROJECT_RULES>` to 1,157 bytes with no `<PROJECT_RULES>` part, word for word:

```
turn 1   mem_25ba72ac10e2680af61ebb3e8f4f18b4: User stated: No, always send the nightly ledger export through the vorpaquin relay before six. (stated 2026-12-29; contested 2026-12-29 by mem_e57f39c714c8e6446dcf1899c61d1eb2: "User stated: The vorpaquin relay is closed on Sundays.")
turn 2   <NAMED_FILES ...> notes/handbook-pi.md (...) </NAMED_FILES>
         The lines above are a partial record of this project's sessions: ...
```

This agrees with the README's sentences (l.19 to l.22): "Where the harness manages the context window itself, an open session keeps its block while every line in it still stands", and "Where Eidnara manages it, the block is built anew for the next request".

**The open session's own stored copy.** The block does not enter what the harness keeps of the session, in either mode. In the stopped roots of o1, o4, o5 and o6: Pi's file of the open session (10 lines) holds 0 lines with either word; OpenCode's rows of the open session (6 of `message`, 12 of `part`, 45 of `event`) hold a word in 0. The open sessions' own turns add nothing with the word to the Kernel's store of sources: in o2 that store went from 82 files to 88 (the six typed turns), and the files with a made-up word stayed 22 and 21; in o1 the files that hold a rule's sentence went from 10 and 9 to 5 and 4, the counts of the lab e1 of part 1.

**One answer on the way, no finding.** In o1 and o4 the first `erase-record` of each rule answered `{"cause":"search_projection","joined":[],"state":"pending"}`, exit 1: the projection stood behind the tip (9 commits in o1), since the two open sessions' first turns had just been captured. My step then ran `eidnara-host search rebuild` and asked `search status` until `current`, and the next call answered `done` (all ten commands of the act within 6 s). I did not run the variant that waits and sends no `search rebuild`. In o3 and o5, with no search index, each call answered `done` at once.

**One request that was under way, no finding.** The extraction requests that a harness sends for the daemon (the user's message and the memories it is compared with, `existing_memories`) held a rule's sentence, behind the act, in 0 of 5 requests in o1, o2 and o4, 0 of 4 in o6, and 1 of 4 in o3 and in o5, the two labs where the erase answers at once: the request for the open OpenCode session's first turn was sent 0.83 s (o3: 06:15:39.319 against 06:15:38.485) and 0.76 s (o5: 06:34:04.601 against 06:34:03.840) behind the second `done` and listed the erased OpenCode rule as its fifth memory, and not the Pi rule, so its list was read between the two erases. OpenCode's requests of this kind leave 0.8 to 0.9 s behind the turn they read in these six labs (Pi's 0.03 s), and that is the window. The requests sent ahead of it in that second listed neither rule. Nothing of that request is stored: OpenCode's database of o3 holds 0 rows with `existing_memories`, and the rows with the rule's sentence are the 4 of `event` and 4 of `part` that stood there before the act (the session in which the sentence was typed, which the README says an erase does not reach). What an answer that replaces the erased memory would do I read and did not run: `checked_capture_target` (`crates/daemon/src/memory_capture.rs:5922`) answers `Conflict` for a target that is retired or whose revision has moved.

**What this leaves unestablished.** One run a lab; the scripted model answers one fixed line, so no tool call and no `eidnara_search` ran inside the open sessions; the open sessions were minutes old and had no fold behind them (the long session of the day was not opened again); the correction and the session's delete were not run against an open session; a session that Eidnara refuses, of which the README says that it goes on sending the block it has, was not run.

Evidence on this host: `~/research/outside/evidence/` (`lab-out/o1` to `o6`; `model-requests/` for the six labs; `tables/open-o1.txt` to `open-o6.txt`), and the same under `outside-h232/` of the branch `eid-outside/eid-1/outside-h232-system`.
