OUTSIDE use: six lines of the host's task and of the gateway's log that name no cause, or one cure of two

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h412 (use, ergonomics), statement O5.5, host x86_64. Build: the default branch at `3e3647d13c315b07269661fe9cf0387a148b221d`, debug profile; the instrument `packages/e2e-tests/scripts/h412-second-start.ts` on `eid-outside/eid-1/outside-h412-ergonomics`; records `~/research/outside/h412/out/run1/`, `run2/` (the tip), `p1/`, `p2/` (the tip with my prototype) and `pinned-by-hand/`. Each of these is a second start of the example `resumed_task` behind the typed walk's story, with one thing that a supervisor's line gets wrong; none of them prints a wrong result, and each costs the operator a search that one word would save. The counts are of four tellings in two runs.

1. **A relative directory gives the usage line and nothing else** (`b6`, 8 of 8). `resumed_task <state> . "<query>" <eidnara-host> gateway`, run from the directory itself, ends with 2 and `usage: resumed_task [--principal <name>] <state file> <directory> <query> <gateway program> [<gateway argument>...]`. The line is right and names none of the four faults that `Task::of` answers alike (`crates/portable-conformance/examples/resumed_task.rs`, line 150: an option, a missing argument, a directory that is no absolute path, text that is not UTF-8). That the directory has to be absolute stands in the header alone. I would say the fault ahead of the usage line.

2. **`directory_unresolved` for a directory that resolves** (`b9`, 8 of 8). With `HOME` set to the workspace, as for an account whose home is the project or a container started with `HOME=/workspace`, the task ends with 1 and `resumed_task: the Bind was refused; see the gateway's log`, and the log holds `{"event":"answered","request_id":"c1","outcome":"directory_unresolved","duration_us":449,"wait_us":796}`. The same line, but for the times, stands for a directory that does not exist (`b7`, 8 of 8). The contract's refusal table puts five cases under the word ("its path does not resolve, its real path is no directory or is not UTF-8, its real path or its project root is the home directory's real path, or ... its project root differs from the one resolved first"), and the log line has a `cause` for `daemon_unreachable` alone. A `cause` here (`not_found`, `not_a_directory`, `home_directory`, `moved`) holds no value of the request and tells the operator of `b9` that his directory is in order and his `HOME` is not.

3. **`the gateway did not start`** (`e1`, 8 of 8): the program named by its bare name, which cron's `PATH` does not hold. The line names neither the program nor the system's error, so "not found" and "not executable" read alike. The README says that no install puts `eidnara-host` on `PATH`; the line could carry the error's kind.

4. **`the state file was not read`** (`d5`, 8 of 8): a state file that this start may not read, as where another account wrote it with the mode 0600 that the task gives it. No path, no error's kind.

5. **A gateway of another build is told one cure of the contract's two.** Seat h288 filed this on 29 December (`OUTSIDE-use-another-build-loop.md`, one telling by hand, with the advice followed); it stands at the tip, and `OUTSIDE-use-older-gateway-told-to-stop-the-newer-daemon.md` holds my run of it in the direction that an update has. By hand, the tip's gateway against the running daemon of release 1's pinned build (`pinned-by-hand/`, the second start "the tip's gateway against the pinned daemon"):

```
{"event":"answered","request_id":"c1","outcome":"daemon_unreachable","cause":"another_build","duration_us":5412,"wait_us":776}
{"event":"another_build","message":"the daemon under this data root is of another build: stop it and start this build's"}
{"event":"input_ended"}
resumed_task: the Bind was refused; see the gateway's log
```

The message is a constant (`crates/portable-gateway/src/serve.rs`, line 36) and the README's bullet says the same ("stop that daemon, start the daemon of the gateway's own build"). The contract's row for `daemon_unreachable` has a second way: "or bind through a gateway of the daemon's build". For a host's task that is the usual one: the person updated Eidnara into another directory, as the README allows, the harnesses and the daemon are of the new build, and the unit still names the old program. The operator who does what the line says stops the daemon that the open Pi and OpenCode sessions use and starts the older one under them. I would have the message name both ways, the gateway's own first only where nothing else uses the daemon. The other direction I ran in every telling: the pinned build's gateway against the tip's fixture daemon binds and prints the correction, told `changed` (`e3`, 8 of 8), since release 1 makes no such check.

6. **Another query than the saved one is passed over without a word** (`g1`, 8 of 8 on the prototype build, whose code on this point is the tip's; the tip's own test `a_stopped_task_prints_the_correction_and_its_state_file_holds_no_text` holds the same with the query `zulu` and an empty standard error). A unit whose query was changed while its state file stands prints the record of the old question, here the correction, told `changed`, with status 0. The header says so ("finds again by the saved query, not by the one it was given"). One line that the given query is not the saved one would tell an operator who reused a state file's name.

**For the statement.** None of the six is the statement not met in the store's sense; (5) is where following the product's own words can break the story's other half, the harnesses' sessions, which I did not run.

**What this leaves unestablished.** For (5), the other direction (the gateway of the release of 29 December against the tip's daemon, 4 of 4) is in the request named there. The fixture daemon for the rest. One host.
