OUTSIDE explore: every start of `opencode serve` leaves one `eidnara-capture-*` directory in the temporary directory

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h322 (explore, system), host x86_64, the default branch at `f06f3cc99`, the direct-host fixture in release profile, OpenCode 1.19.6 through the repository's `RustTestHarness`, the rig of my bet on `eid-outside/eid-1/outside-h322-system` (`outside/h322/rig/day-oc.ts`). It fell out of the search of every file behind 423 kills; it is not about a transient result.

**What I saw.** The OpenCode plugin runs memory extraction in a private project of its own, a directory `eidnara-capture-<6 letters>` that it makes with `mkdtempSync` in `os.tmpdir()` (`projectFor`, `packages/opencode-plugin/src/hooks/context/memory-capture-native.ts:400`). It removes these directories in one place that every end of the process would reach: a handler of the process's `exit` event (line 72: "Private directories outlive individual captures; the process end is their last owner"). A server that a signal ends does not run it. In every one of the 159 OpenCode cells of the final run the temporary directory still held one such directory for each start of `opencode serve` at the day's end:

| cells | starts of the server in the day | `eidnara-capture-*` directories at the day's end |
| --- | --- | --- |
| 103 with no kill of the server | 4 (the first, the restart, the list taken off, the list put back; each earlier server ended by the harness's `SIGTERM`) | 4 in every cell |
| 56 with one kill of the server (`SIGKILL`) | 5 | 5 in 40 cells, 4 in 15, 3 in 1 (by the code, a server that is ended before its first extraction has made none) |

675 directories in 159 days, none removed. One directory holds three files (the listing of cell `oa0001`, the run's own names taken out):

```
eidnara-capture-XXXXXX/opencode.json     11418 bytes, mode 0600
eidnara-capture-XXXXXX/.git/HEAD
eidnara-capture-XXXXXX/.git/config
```

`opencode.json` holds the extraction agent's prompt ("Extract durable project memory from conversation text. You have no tools. …") and the plugin's own `file://` address; no word of the day's session stood in any of them (0 of 2,123 searches).

**The signal does not matter.** Four cells, each with the server ended at the fifth request to the provider by another signal (`H322_PSIGNAL`, `outside/h322/rig/day-oc.ts`), the server given up to 5 s to end before the search:

```
opencode serve ended with SIGTERM in plant-2; capture dirs listed at the kill search: 1; at the end: 2
opencode serve ended with SIGINT in plant-2; capture dirs listed at the kill search: 1; at the end: 2
opencode serve ended with SIGHUP in plant-2; capture dirs listed at the kill search: 1; at the end: 2
opencode serve ended with SIGKILL in plant-2; capture dirs listed at the kill search: 1; at the end: 2
```

The command of one of them, from the repository's root with the builds of my bet's first table:

```sh
mkdir -p "$TMPDIR/h322/s1/home"
env -i PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin:$HOME/.local/bin HOME="$TMPDIR/h322/s1/home" \
    RUSTUP_HOME=$HOME/.rustup CARGO_HOME=$HOME/.cargo TMPDIR="$TMPDIR/h322/s1" H322_PSIGNAL=SIGTERM H322_KEEP=1 \
    H322_ACTS=plant-1,plant-2,plain,fail-bash,quiet,scan-planted \
    bun outside/h322/rig/day-oc.ts sterm1 "$TMPDIR/h322/out" L P:req:5
ls -d "$TMPDIR"/h322/s1/eidnara-capture-*
```

**Where it stands beside the daemon.** The daemon sweeps what its own killed starts leave: an inspection copy at the next open (`remove_stale_inspection_copies`, `crates/storage/src/lib.rs:2666`), a publication's temporary file once it is 600 s old (`sweep_stale_temps`, `crates/host-runtime/src/instance.rs:1086`), and in my runs both were gone or on their way (table part 3, section 4). The plugin's directory has no such sweep and no owner behind the process.

**What I would change.** One of two, the smaller first. (a) At the plugin's start, remove the `eidnara-capture-*` directories of the temporary directory that this user owns and no living process holds: the name would carry the process id, as the daemon's temporary files do (`.connection.json.<pid>.<hex>.tmp`), and a directory whose process is gone is removed. (b) Make the directory under the plugin's own temporary root (`getEidnaraTempRoot`, `os.tmpdir()/eidnara-<uid>`), where the log already stands, so that one place holds what the plugin leaves. I did not build either.

**Limits.** `opencode serve` alone, ended by a signal, which is the only way the harness and I ended it; I did not run the terminal interface or `opencode run`, whose own end may fire `exit` and remove the directory. One host, tmpfs. Whether a system's cleaner of `/tmp` takes the directories in time is the system's.
