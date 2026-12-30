OUTSIDE use: a comparison that is stopped by a signal to its command alone leaves the arm's daemon and OpenCode's server running

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

**What I saw.** An operator who ends a running comparison with `kill <pid>`, or whose job runner ends the command's process alone, is left with the arm's daemon (`direct_host_fixture`) and the arm's `opencode serve` still running, with no parent, and no line says so. 60 s later both still ran; I ended them myself. Ctrl-C, which reaches the whole foreground group, ends everything within 8 s. Neither case prints a line of its own, and the run's directory keeps its `.claimed`, `arms/`, `records/` and `results/`.

**The run that shows it.** Clone at `bd29b007b` (the head of pull request #2366), a trial of my own workflow with the scripted model, means `none,eidnara`, on the seat's worker (x86_64). The command is started in a session of its own with the default signal handling (`setsid env --default-signal=INT,TERM,QUIT bun <wrapper> ... --means none,eidnara --out .../runs/int-2`). Once the daemon of the first arm with Eidnara is seen:

```
$ kill -TERM 71310                      # the command alone
sent SIGTERM to the command alone (71310) at 01:01:58
--- processes of the run 10 s later:
  PID    PPID   PGID
  71868     1  71310  .../target/release/examples/direct_host_fixture --state-root .../runs/int-2/arms/0-fresh-eidnara/host-data --harness-runtime ...
  71903     1  71310  /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe serve --port 36189 --hostname 127.0.0.1
--- 01:03:14, 60 s behind the SIGTERM: the same two, 83 s and 82 s old
--- the command's last lines: the bundle's build, and nothing of the signal
```

The same start, with the signal sent to the group as a terminal's Ctrl-C does (`kill -INT -70321`): 8 s later no process of the run was left (three stood before: the command, the daemon, `opencode serve`), and the command had printed nothing of it. A second run into either directory is refused as it should be: `eval:compare: .../runs/int-2 already holds entries from an earlier run; pass a fresh --out`.

**Where it stands.** `packages/e2e-tests/scripts/eval-compare.ts` and `scripts/eval-ab.ts` set no handler for a signal (`grep -n -E 'SIGTERM|SIGINT|SIGHUP|process\.on\(' scripts/eval-compare.ts scripts/eval-ab.ts src/ab-eval/compare.ts src/ab-eval/arms.ts src/ab-eval/command-arm.ts` prints nothing; `src/ab-eval/procs.ts:161` sends SIGTERM to an arm's processes at its teardown). The teardown of an arm runs when the driver's own code ends the arm, and a signal that ends Bun runs none of it. `scripts/eval-ab.ts` on the default branch is built the same way, and the stop shows there too (below).

**On the default branch too, with `eval:ab`.** A clone at the default tip `4b1fc29ab` (02:26 UTC, 30 December), the release fixture built there, and the standing comparison started through a wrapper of eight lines that gives its `main` the scripted model (`main(argv, { upstream })` of `packages/e2e-tests/scripts/eval-ab.ts`; its answers are no answers of a model, and the arm lives all the same): `--tier s --seed 21 --arms oc-on --out .../runs/ab-2 --pace-ms 0 --sandbox off`. Log q05:

```
--- before the signal, processes of the group 237046:
 237046       1  237046 bash -c bun .../ab-with-scripted-model.ts --tier s --seed 21 --arms oc-on ...
 237048  237046  237046 bun .../ab-with-scripted-model.ts --tier s --seed 21 --arms oc-on ...
 237224  237048  237046 .../target/release/examples/direct_host_fixture --state-root .../runs/ab-2/arms/oc-on/host...
 237262  237048  237046 /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe serve --port 45485 --hostname 127.0.0.1
SIGTERM to the command alone (237048) at 02:29:33
--- 20 s later, processes of the group:
 237224       1  237046      26 .../target/release/examples/direct_host_fixture --state-root .../runs/ab-2/...
 237262       1  237046      25 /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe serve --port 45485 --hostname 127.0.0.1
--- the command's last lines:
[oc-on] started
status 143
```

So this is a fault of the code that is landed, and a ticket for it need not wait for #2258.

**What it costs an operator.** The orphaned daemon holds its data root under the stopped run's directory and the server holds a port; a `rm -rf` of the directory leaves both running over deleted files. On a shared host each stopped run adds two processes that nothing ends. The README says nothing of how to stop a run.

**What I would change.** One handler in the command for SIGTERM, SIGHUP and SIGINT that ends the arms that stand (the teardown that `procs.ts` already holds) and prints one line that says which arm was stopped and that the directory is of a stopped run; and one sentence in the README's "A comparison of record": how to stop a run, and that a directory with `.claimed` and no `report/` is a stopped run's.

**A prototype, and the same stop with it and without it.** The patch `outside/h304-usability/patches/0001-end-the-arms-where-a-signal-ends-the-command.patch` on my branch `eid-outside/eid-1/outside-h304-usability` applies to the pull request's newer head `323874e21` (48 lines, one file, `packages/e2e-tests/scripts/eval-compare.ts`): `endArmsOnSignal` takes SIGTERM, SIGHUP and SIGINT, sends SIGTERM to every process below the command (`ownedProcesses` of `procs.ts`), kills what still runs behind 5 s, prints one line and ends with 128 plus the signal's number. With it `bunx biome check scripts/eval-compare.ts` and `bunx tsc --noEmit -p tsconfig.json` are clean and `bun test scripts/eval-compare.test.ts` reads 33 pass, 0 fail. The same trial at `323874e21`, stopped in its first arm with Eidnara, once each (logs p01, p02, p03):

```
with the patch, SIGTERM to the command alone:
  12 s later, processes of the group: none
  eval:compare: stopped by SIGTERM; 2 processes of the run were ended, 0 of them by SIGKILL, and --out is of a stopped run
  status 143
with the patch, SIGINT to the group:
  12 s later: none
  eval:compare: stopped by SIGINT; 2 processes of the run were ended, 0 of them by SIGKILL, and --out is of a stopped run
  status 130
without it, SIGTERM to the command alone:
  12 s later: direct_host_fixture --state-root .../runs/int-7/arms/0-fresh-eidnara/host-data ... and opencode.exe serve --port 43815 --hostname 127.0.0.1, parent 1
  no line; status 143
```

A first form of the patch that sent SIGTERM and ended at once left `opencode serve` running 10 s later (it ended on a second SIGTERM); the wait is what ends it, so the grace belongs to the fix. What the patch does not cover: a signal that arrives while the command waits in `spawnSync` on the isolation target or on `eval_runner` is handled when that step returns, and SIGKILL of the command leaves the arm's processes as before. It has no test of its own; the three runs above are its evidence.

**The same prototype for the default branch.** The patch `outside/h304-usability/patches/0004-end-the-arms-of-eval-ab-where-a-signal-ends-it-default-branch.patch` applies to the default tip `4b1fc29ab` (two files, `packages/e2e-tests/src/ab-eval/procs.ts` and `scripts/eval-ab.ts`, 53 lines of patch): `endStartedOnSignal` in `procs.ts`, beside `stopOwnedTree` and of its parts, and one call in `eval:ab`'s start. With it the stop of the block above reads (log q07):

```
SIGTERM to the command alone (237792) at 02:32:25
--- 20 s later, processes of the group: none
eval:ab: stopped by SIGTERM; 2 processes of the run were ended, 0 of them by SIGKILL, and --out is of a stopped run
status 143
```

`bunx biome check` and `bunx tsc --noEmit -p tsconfig.json` are clean with it, and `bun test scripts/eval-ab.test.ts src/ab-eval/procs.test.ts` reads 66 pass, 4 skip, 0 fail with it and without it, twice each (the four skipped need the sandbox). It carries no test of its own: a test that starts a child, sends the command SIGTERM and looks for the child is what a ticket would add. `eval:compare` would take the same function once #2258 stands on it.
