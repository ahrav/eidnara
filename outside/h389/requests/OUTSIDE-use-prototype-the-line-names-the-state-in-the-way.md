OUTSIDE use: prototype: a line of a workspace names the state in the way, and `status` tells a full daemon from a silent one

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

A prototype for the lead to weigh; no pull request. Seat h389 (use, ergonomics), host x86_64 by `uname -m`, for the source's statement O2.6. The branch `eid-outside/eid-1/outside-h389-ergonomics`, cut from the default branch at 74b2e19ffc49872457d1832683178f0392c4f977 and pushed; its first commit, 0bfb2a070ae13641ba1067cef39ed36fdf54f575, is the prototype (`eidnara-host --version` of its release build: `sha256: 42c6da83c8e5b0626bd8454dc5198403e6cf9839e26f2456dd491b8ef2a569ea`). It answers the three findings `OUTSIDE-use-sixteen-neighbours-and-no-line-of-a-workspace-runs.md`, `OUTSIDE-use-ctrl-c-behind-enter-the-delete-is-applied-and-no-stream-says-so.md` and `OUTSIDE-use-a-refused-line-says-one-word-for-six-states.md` as far as words can: 100 lines of product code added and 35 removed in three files, tests in eight files (185 added, 38 removed), 9 lines of the README added and 2 removed. The daemon, the wire, the seeding statement and the TypeScript packages are untouched.

**What it changes.**

1. `eidnara-host status` beside a daemon that authenticated the connect and had no connection left prints the check `readiness.transport` as a warning with the reason `connections_full` and the remediation `close_a_terminal`, the two words that `stop` has for that state, in place of `host_status_unobserved` and `inspect_daemon_process`. A daemon that gives no answer keeps the old pair. `Runtime::host_status` answers why it has no reply (it goes through `connect_by`, which told a full daemon apart already), and `cmd_status` picks the reason. No new word enters the result's schema.
2. A `workspace` line whose route did not open keeps its word up to the first `;`, where `refused_unwritten` of `crates/portable-conformance/src/build_provider.rs` reads it, and says behind it: for `daemon_busy`, "every connection of the daemon is in use, so end a gateway or close a harness session under this data root and run the same command again"; for `daemon_unreachable`, the cause that the gateway's log has for a Bind ("the cause is handshake_timeout, so read `eidnara-host status`"); for `another_build`, the step that the seeding statement prints. One function, `not_opened` in `crates/portable-gateway/src/delete.rs`, which the erase now uses too.
3. An archive, a restore, a delete and an erase take SIGINT and SIGTERM while they are at the daemon (`Runtime::unless_signalled`; the handlers stand before the act is first polled), print one line on standard error ("delete ended by a signal; the delete may have begun, and nothing takes it back, so read the workspace with `workspace show`"; for an erase "the erase may be applied, so run the same command again") with the data root, and exit with 128 and the signal's number. Nothing is taken back: the line says so.
4. The README's sections "Erasing one memory" and "Deleting one project's memory" gain the three cases (seven lines and two).

**Its lines, typed against the default branch's daemon** (`out/replay.log`, 16 records; the key of part 1 of the table holds; a record's id is the first pass's with a `p`; `[THE-STEP]` is "every connection of the daemon is in use, so end a gateway or close a harness session under this data root and run the same command again"):

```
K01p | prototype's program; sixteen gateways of the neighbour beta are bound
  $ host workspace show --workspace alpha
  exit 1, 1012 ms | stdout: (none) | stderr: eidnara-host workspace: show refused with daemon_busy; [THE-STEP]; nothing was written; data root: $S/a
K02p | prototype's program; sixteen gateways of the neighbour beta are bound
  $ host workspace archive --workspace alpha --operator op-1
  exit 1, 1013 ms | stdout: (none) | stderr: eidnara-host workspace: archive refused with daemon_busy; [THE-STEP]; nothing was written; data root: $S/a
K04p | prototype's program; sixteen gateways of the neighbour beta are bound
  $ host workspace export --workspace alpha --operator op-1 --to $X/alpha-kp.mem
  exit 1, 1012 ms | stdout: (none) | stderr: eidnara-host workspace: export refused with daemon_busy; [THE-STEP]; nothing was written; data root: $S/a
K05p | prototype's program; sixteen gateways of the neighbour beta are bound
  $ host workspace erase-record --workspace alpha --key mem_0123456789abcdef0123456789abcdef --operator op-1
  exit 1, 1012 ms | stdout: (none) | stderr: eidnara-host workspace: erase refused with daemon_busy; [THE-STEP]; nothing was written; data root: $S/a
K06p | prototype's program; sixteen gateways of the neighbour beta are bound
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 1, 1012 ms | stdout: (none) | stderr: eidnara-host workspace: delete refused with daemon_busy; [THE-STEP]; nothing was written; data root: $S/a
K08p | prototype's program; sixteen gateways of the neighbour beta are bound
  $ host status
  exit 0, 1012 ms | stdout: "command":"status","ok":true,"state":"running","reason":"healthy","remediation":null,checks: fences pass, publication pass,{"id":"readiness.transport","status":"warn","reason":"connections_full","remediation":"close_a_terminal"}] [versions],"data_root":"$S/a"} | stderr: (none)
K08q | prototype's program; the sixteen gateways ended
  $ host status
  exit 0, 12 ms | stdout: "command":"status","ok":true,"state":"running","reason":"healthy","remediation":null,checks: fences pass, publication pass] [versions],"data_root":"$S/a"} | stderr: (none)
I-del-p | the operator's Ctrl-C (SIGINT to the line's process) 0.3 s behind its start
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 2 (128+2 is an end by SIGINT) | stdout: (none) | stderr: eidnara-host workspace: delete ended by a signal; the delete may have begun, and nothing takes it back, so read the workspace with `workspace show`; data root: $S/a | show: alpha=6o beta=4o -> alpha=6o beta=4o 
    serve
        (the daemon's own process: start runs it with its envelope on standard input; by hand, run start)
    start [--payload-dir <dir>] [--payload-manifest-digest <sha256>]
    stop
    restart [--payload-dir <dir>] [--payload-manifest-digest <sha256>]
        (start and restart: a release build takes --payload-dir only with the digest)
    status
        (the lifecycle observation; also asks a running daemon's host.status once)
    probe [--payload-manifest-digest <sha256>]
        (the lifecycle observation alone; with the digest, a daemon of another payload is named)
    release-info
    input-lock-digest
    build-profile
    install-search-admission <runtime-manifest.json> <campaign-evidence.json>
    search <status|rebuild|disable>
    search recover --authorization <ref>
    search abandon --operator <id> --reason <text>
    workspace erase-record --workspace <id> [--directory <dir>] --key <key> --operator <id> [--principal <name>]
        (erases one memory's text; --directory names an existing project, which is then meant)
        (--principal also reaches the memories kept for that principal, by its name in Bind or the user file)
        (prints a line only where the erase is applied, and exits 0 only where that line says done)
    workspace delete-memory --workspace <id> [--directory <dir>] --operator <id>
        (erases every memory of one workspace; --directory names an existing project, which is then meant)
        (prints a line only where the delete has begun, and exits 0 only where that line says done)
    workspace show --workspace <id> [--directory <dir>]
        (prints how many memories one workspace holds and how many of them are kept for one person)
        (writes nothing)
    workspace archive --workspace <id> [--directory <dir>] --operator <id>
        (takes one workspace's memory out of use and keeps it; its people are served as with memory off,
         but a mark of theirs is refused as well)
    workspace restore --workspace <id> [--directory <dir>] --operator <id>
        (ends the archive; the workspace is served the memory that it holds)
    workspace export --workspace <id> [--directory <dir>] --operator <id> --to <file>
        (writes one archived workspace's memories to a file with their keys and revisions)
        (changes nothing in the store)
    gateway [--scan-bound <rows>]
    gateway --tools <bind> [--deadline-ms <ms>] [--scan-bound <rows>]
        (the options in this order)
    gateway --seed <statement-json> [--seed <rest of it>]...
        (the parts joined as given, with nothing between them)
    --version
    --help | -h (also behind gateway)
I-arch-p | the operator's Ctrl-C (SIGINT to the line's process) 0.005 s behind its start
  $ host workspace archive --workspace alpha --operator op-1
  exit 130 (128+2 is an end by SIGINT) | stdout: (none) | stderr: eidnara-host workspace: archive ended by a signal; the archive may have been written, so read the workspace with `workspace show`; data root: $S/a | show: alpha=6o beta=4o -> alpha=6o beta=4o 
W04p | prototype's program; connection.json is open to group and others (644; the daemon runs)
  $ host workspace show --workspace alpha
  exit 1, 9 ms | stdout: (none) | stderr: eidnara-host workspace: show refused with daemon_unreachable; the cause is discovery_insecure, so read `eidnara-host status`; nothing was written; data root: $S/a
Z03p | prototype's program; the daemon's process is stopped by a signal
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 1, 2012 ms | stdout: (none) | stderr: eidnara-host workspace: delete refused with daemon_unreachable; the cause is handshake_timeout, so read `eidnara-host status`; nothing was written; data root: $S/a
E02p | prototype's program; the daemon was ended with no stop (SIGKILL)
  $ host workspace archive --workspace alpha --operator op-1
  exit 1, 10 ms | stdout: (none) | stderr: eidnara-host workspace: archive refused with daemon_unreachable; the cause is dial_failed, so read `eidnara-host status`; nothing was written; data root: $S/a
D04p | prototype's program; the daemon was stopped with host stop
  $ host workspace export --workspace alpha --operator op-1 --to $X/alpha-dp.mem
  exit 1, 10 ms | stdout: (none) | stderr: eidnara-host workspace: export refused with daemon_unreachable; the cause is discovery_failed, so read `eidnara-host status`; nothing was written; data root: $S/a
V03p | prototype's program; the daemon of release 1's pinned build runs under the root
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 1, 13 ms | stdout: (none) | stderr: eidnara-host workspace: delete refused with another_build; stop the daemon under this data root and start this build's; nothing was written; data root: $S/c
C01p | prototype's program; control
  $ host workspace show --workspace alpha
  exit 0, 12 ms | stdout: {memories 6, open} | stderr: [READ] | show: alpha=6o beta=4o -> alpha=6o beta=4o 
I-erase-p | the operator's Ctrl-C (SIGINT to the line's process) 0.3 s behind its start
  $ host workspace erase-record --workspace alpha --key mem_4faa66dbbc6748a895b3ff565ec0a7e7 --operator op-1
  exit 130 (128+2 is an end by SIGINT) | stdout: (none) | stderr: eidnara-host workspace: erase ended by a signal; the erase may be applied, so run the same command again; data root: $S/a | show: alpha=7o beta=4o -> alpha=6o beta=4o 
```

**Its checks, each run once on this host at that commit:** the `workspace_lifecycle` target 200 of 200 (199 that stood and `a_delete_that_a_signal_ends_behind_its_request_says_that_it_may_have_begun`; ahead of the change of the tests that held the old lines, 9 of them failed, each on the line that changed); `lifecycle_status_query` 39 of 39 (38 that stood and `status_says_that_each_connection_of_the_daemon_is_taken`); the `eidnara-host` unit tests 110 passed and 2 ignored; `portable-gateway` 45 of 45; `lifecycle_cli` 71 passed and 9 ignored and `portable_isolation` 34 of 34, the two other targets that run a `workspace` command; ahead of the last edit of comments also `portable_build` 57 of 57 and the `portable-conformance` package 314 passed; `cargo clippy --locked -p daemon -p portable-gateway --all-targets --all-features -- -D warnings` and `cargo fmt --check` for the two crates clean; `scripts/forbid-comment-markers.sh`; `bun test ./scripts` 307 pass; the TypeScript test files that read the README (438 pass in `packages/opencode-plugin`, `packages/cli`, `packages/pi-plugin` and `packages/e2e-tests`). Not run: the whole workspace's tests and clippy, `bun run check:repo`. GitHub's checks on the branch's head are named in the result note.

**What the two new tests reject.** The status test takes each connection of a fixture daemon, as the test of `stop` beside it does, and holds `status` to the probe's verdict with the warning `connections_full` and `close_a_terminal`, then gives one connection back and holds the next `status` to no warning: a `status` that reads every query without a reply alike fails (the default branch's does). The signal test puts a host in the daemon's place that holds the delete's one request, sends SIGINT to the command once the request has come, and holds the command to the status 130, an empty standard output and the line: a command that keeps the signal's default end fails, and so does one whose handlers are set behind the request.

**What it leaves, for tickets.**

- `eidnara daemon status` of the TypeScript command prints `running (no report)` for a full daemon and for a halted one (records T01 and T06): `withoutReport` in `packages/opencode-plugin/src/shared/host-lifecycle/policy.ts` is reached by a readiness probe that was refused and by one that got no answer. The prototype changes the Rust command alone.
- The seeding statement's `daemon_unreachable` beside a full daemon, which the comment on `seed` holds as meant; the README calls the mode test support.
- The README's paragraph "A daemon that makes no progress" still leads from the warning to `kill -KILL`. With the first change the Rust `status` no longer prints that warning for a full daemon; the paragraph could say that a daemon which serves its clients is not meant.
- The contract's Deployment sentence on connections ("keeps one connection free where it stops the daemon by command") could name an operator's `workspace` command beside `stop`. I did not touch `docs/portable-contract.md`.
- A connection kept for an operator's command, and a delete that asks before it takes: both change the daemon's admission or the command's grammar, and the first also the contract.

**Its cost.** The line of a refused route is longer (up to 215 bytes ahead of the data root). A signal's line is printed where the signal came ahead of the request as well (the archive ended 0.005 s behind its start wrote nothing and now reads "may have been written"): the command cannot tell, and says "may". Tests that hold a refused line by its whole text name the cause now: two constants in `scene.rs` (`NO_DAEMON`, `OTHER_BUILD`) hold it for the eleven places.
