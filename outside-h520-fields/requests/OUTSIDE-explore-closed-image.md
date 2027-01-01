OUTSIDE explore: the prototype's closed image fails 19 of the tree's tests and refuses a step of the README, and a keep-out domain closes the same roads without it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h520 (explore, fields; statement O2.2). The prototype of `OUTSIDE-explore-narrowed-key` has three pieces. This finding is the measurement that parts them: what each costs the tree's own tests and documents. Branch `eid-outside/eid-1/outside-h520-fields`, commits `121ac44b3f` and `7785d6ea4e`; host x86_64, debug profile, `--all-features`, `cargo nextest run --locked --no-fail-fast` behind `cargo build --workspace --all-features --locked --example direct_host_fixture`; `strace` 6.12 on the path; one run of each set.

**The third piece** is 13 lines of `crates/daemon/src/bin/eidnara-host.rs`: `eidnara-host serve` and a serving gateway set `PR_SET_DUMPABLE` to 0 at their start, as `ssh-agent` does. The kernel then gives `/proc/<pid>/mem`, `maps`, `fd`, `environ`, `exe` and `smaps_rollup` to root, refuses an attach, and writes no core file, for every process of the same user, the one that started it included.

**What the tree's tests say.**

| Set | Result on `7785d6ea4e` |
| --- | --- |
| `-p host-runtime` | `1401 tests run: 1401 passed, 23 skipped` |
| `-p portable-gateway` | `48 tests run: 48 passed, 0 skipped` |
| `-p daemon --test portable_gateway` | `476 tests run: 474 passed (2 slow), 2 failed, 0 skipped` |
| `-p daemon -E 'binary(~portable) & !binary(=portable_gateway)'` (17 files) | `174 tests run: 157 passed (3 slow), 17 failed, 11 skipped` |
| The 19, with the prototype's one condition turned so that the image stays open | `36 tests run: 36 passed` (the six files of the 17 whole, and the 2) |

The same three first sets on `121ac44b3f` gave the same counts. The 19:

- `portable_gateway`, 2: `process::a_started_gateway_holds_no_huge_page` and `process::a_hosts_huge_page_option_stands_in_any_case_of_its_name`, at `process.rs:990:70`: `the process's memory: Os { code: 13, kind: PermissionDenied, message: "Permission denied" }`. They read the gateway's `/proc/<pid>/smaps_rollup`.
- `portable_gateway_descriptor_shortage`, 3: `the daemon holds /proc/572249/fd/255: Err(PermissionDenied)`, `the daemon's descriptors: Os { code: 13, kind: PermissionDenied, ... }`.
- `portable_gateway_start_read_fault`, 4: `no daemon runs, or no read of eidnara/context/kernel/kernel.sqlite failed` (and of `eidnara/context/store.db`). The fault is made by `strace -f -P <file>` around `start`; a tracer finds no descriptor's path in a process whose image is closed, so it fails no read.
- `portable_gateway_full_volume_log`, 4: `the log met not all of ["daemon: kernel store open failed after "]` and three more of that form.
- `portable_gateway_power_cut`, 3: `no kill ended the daemon, or its tracer wrote no whole record`.
- `portable_gateway_thread_shortage`, 2: `the daemon ended ahead of the shortage`.
- `portable_release_root`, 1: `this build's daemon runs`.

With `EIDNARA_KEEP_IMAGE_OPEN=1` in the test's own environment the two gateway tests still fail: the tests start the gateway, as `start` starts the daemon, with an environment that does not carry it. The failed tests left three daemons of their own running, which I ended with `kill -TERM`.

So of the 2,099 tests that I ran, the narrowed key and the overwrite of the key fail none, and the closed image fails 19. What this leaves unestablished: the daemon's other 136 test files, the other crates, the TypeScript packages and `bun run check:repo` were not run; one run, so a test that fails one time in many is not seen.

**A sentence of the README that the closed image contradicts.** README, in the section on the contract release's pinned build: "Find the daemon among your own processes with `ps -u "$(id -un)" -o pid,stat,args`: its command is `eidnara-host serve`, and its standard output, `/proc/<process>/fd/1`, is `.eidnara-coordination/eidnara.log` under its data root."

```
tip daemon: readlink /proc/56145/fd/1 -> /data/tsw/tmp/h520.1OLYNs/t2/.eidnara-coordination/eidnara.log
prototype daemon: ls: cannot access '/proc/210245/fd/1': Permission denied
prototype daemon: ls: cannot read symbolic link '/proc/210245/exe': Permission denied
```

The evaluator reads a daemon's `/proc/<pid>/exe` to tell its build (`packages/e2e-tests/src/ab-eval/compare.ts:922`: "the daemon runs another build than the manifest states"; `arms.ts:378`; `rust-runner/hermetic-host.ts:231`). I did not run it against the prototype; the link it reads is the one refused above.

**The same roads, closed from the other side.** A process inside a Landlock domain cannot read or trace a process outside it. Against the tip's unchanged daemon and gateway (`domain-tip-gateway.txt`, `keyless-2.log`):

```
cell domain reads the tip daemon's image: memscan pid=56145: maps refused (Permission denied (os error 13))
cell domain attaches to the tip daemon: /usr/bin/strace: attach: ptrace(PTRACE_SEIZE, 56145): Operation not permitted
cell domain, the tip gateway's descriptors: /usr/bin/ls: cannot read symbolic link '/proc/657609/fd/0': Permission denied
cell domain, the tip gateway's image: memscan pid=657609: maps refused (Permission denied (os error 13))
cell domain, attach to the tip gateway: /usr/bin/strace: attach: ptrace(PTRACE_SEIZE, 657609): Operation not permitted
```

and outside a domain the same gateway lists `2 memfd`. The domain closes the roads 2 to 5 of `OUTSIDE-explore-key-roads` for the process tree that is not trusted, and leaves the operator's own `strace`, the README's step, the evaluator's look and the 19 tests as they are.

**What I would change.** Not the third piece as the prototype has it. Two smaller forms remain, and I would take the second:

1. The closed image for a serving gateway alone. No document sends a person to a gateway's `/proc`; the two tests of `process.rs:990` need another source for their figure, since the flag has to stand before the gateway reads a key.
2. No flag. The overwrite of the key (the second piece, about 15 lines, no test fails) takes the key's text out of a gateway's image, and the keep-out domain of `OUTSIDE-explore-keyless-gateway` is the documented means against a process that is not trusted.

A daemon that closes its image would first need `host status` to print what the README's step reads (the process and its log), a door for the tree's tracers, and the evaluator's check moved off `/proc/<pid>/exe`.

**Added at 09:04 UTC: the branch's last commit does this.** `73240e48fd` takes the flag out of the daemon and leaves it to a serving gateway whose launch's environment holds `EIDNARA_CLOSE_IMAGE=1` (the first of the two forms above, by choice); `EIDNARA_KEEP_IMAGE_OPEN` is gone. On it, the same four sets: `1401 tests run: 1401 passed, 23 skipped`; `48 tests run: 48 passed, 0 skipped`; `476 tests run: 476 passed (2 slow), 0 skipped`; `174 tests run: 174 passed (3 slow), 11 skipped` (`tests-branch-3.log`): 2,099 of 2,099. A release build of it, three gateways on the prototype's daemon (`final-gateway-cells.txt`): as started, `bound`, `raw=0 text=0`, `2 memfd listed`; with `EIDNARA_GATEWAY_SCOPE=bind`, the same; with `EIDNARA_CLOSE_IMAGE=1` beside it, `bound`, `maps refused (Permission denied (os error 13))`, `ls: cannot open directory '/proc/1005164/fd': Permission denied`. Every cell of a closed image in the seat's tables is of the two commits before it.
