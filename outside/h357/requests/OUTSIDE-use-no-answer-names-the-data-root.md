OUTSIDE use: no answer of `eidnara-host` names the data root that a line acted on; the same line in the shell of another root, or in a shell with no XDG_DATA_HOME, archives and deletes the workspace of the same name there (6 of 6)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h357 (use, ergonomics), host x86_64, for the source's statement O2.6. Build: the default branch at efdde66b39fda33d8e1c8f6b65875d3486300b73 (release build, `eidnara-host --version`: `sha256: 54e2ea1f0d2309b6867ec0a58ddf355bd84fc4e22e325d5be6cca6f78972f09e`). Three data roots under one user, each with a daemon of its own, as the documents have a person keep them: `a` (the root the operator means), `b` (a second root, as a host's daemon "started with an `XDG_CONFIG_HOME` and an `XDG_DATA_HOME` of its own" has one, README "Turning Eidnara off"), and `c` = `$HOME/.local/share` (what the contract's Deployment section calls "the installed product's root": "a launch that names none runs under `$HOME/.local/share`"). Each holds a workspace `alpha` and a project at `$P/alpha`, with 5 and 6, 9 and 10, 11 and 12 memories. Records: `~/research/outside/slips.log` and `outside/h357/` on the branch `eid-outside/eid-1/outside-h357-ergonomics`.

**What ran.** The operator means root `a` and types the line right; only the shell is another one.

```
G01 (shell of b)   $ host workspace show --workspace alpha
    {"memories":9,"kept_for_one_person":0,"state":"open"}                              exit 0
G02 (shell of b)   $ host workspace archive --workspace alpha --operator op-1
    {"state":"archived","at":"2026-12-30T18:01:41Z"}                                  exit 0   moved: b:alpha 9 open -> 9 archived
G03 (shell of b)   $ host workspace delete-memory --workspace alpha --directory $P/alpha --operator op-1
    {"cause":"claim_artifacts","joined":[],"state":"pending"}                         exit 1   moved: b:P/alpha 10 -> 0
G09 (no XDG_DATA_HOME) $ host workspace show --workspace alpha
    {"memories":11,"kept_for_one_person":0,"state":"open"}                             exit 0
G10 (no XDG_DATA_HOME) $ host workspace archive --workspace alpha --operator op-1
    {"state":"archived","at":"2026-12-30T18:03:27Z"}                                  exit 0   moved: c:alpha 11 open -> 11 archived
G11 (no XDG_DATA_HOME) $ host workspace delete-memory --workspace alpha --directory $P/alpha --operator op-1
    {"cause":"claim_artifacts","joined":[],"state":"pending"}                         exit 1   moved: c:P/alpha 12 -> 0
H07 (shell of b)   $ host gateway --seed '{"workspace":"alpha","existing_project":false,"write":{"put":{...}}}'
    {"object_id":"mem_0934d1c9c375db473c7dec6730ddad47","revision":1}                  exit 0   moved: b:alpha 9 -> 10
```

In each row root `a` stood as it was and the workspace of the same name in another root changed; the lines on standard error are those of root `a`'s own acts, byte for byte. The README's own example for an erase (`node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host workspace erase-record --workspace any --directory /home/you/project ...`) shows no `XDG_DATA_HOME` in its block (the sentence ahead of it says to run the command "with the `HOME` and `XDG_DATA_HOME` that the daemon was started with"), so a person whose host runs a daemon on a root of its own and who types the block as it stands reaches root `c`.

**Nothing says which root.** I searched the output of every command of the host that reports on the daemon for the data root's path (record G07):

```
status: 526 bytes, lines that hold the path of the data root: 0
probe: 526 bytes, lines that hold the path of the data root: 0
--version: 113 bytes, lines that hold the path of the data root: 0
release-info: 12290 bytes, lines that hold the path of the data root: 0
```

`workspace show` names none either. Where no daemon runs under the root that the shell names, the refusal names none: `eidnara-host workspace: show refused with daemon_unreachable; nothing was written` (G04, with no `XDG_DATA_HOME`, before root `c` had a daemon); with a relative or an empty `XDG_DATA_HOME`: `eidnara-host workspace: no data directory; nothing was written` (G06, G08), which is right and names the cause. `start`, `stop` and `status` do name a directory on standard error where the root is refused (README, "A start that is refused"); where it is accepted, nothing does.

**For the statement O2.6.** The contract keeps organizations apart by data root ("a host that serves two organizations gives each a data root of its own"), and an operator of two roots tells them apart by one environment variable of the shell, which no answer repeats. The look-first that the README advises does not catch it: `show` in the wrong shell prints a count (9 or 11 where 5 was expected) and no place.

**Where it stands.** `admitted_paths` in `crates/daemon/src/bin/eidnara-host.rs` (line 1040 at efdde66b3) resolves the root (`host_runtime::managed_dir_path`, `data_dir_path` in `crates/host-runtime/src/instance.rs`, line 162); `show_workspace`, `order_memory` and `erase_record` (lines 1133, 1095, 1065) print lines that hold nothing of it. The lifecycle result `eidnara.daemon/v1` (members `checks`, `command`, `effects`, `ok`, `reason`, `remediation`, `schema`, `state`, `versions`) has no member for it.

**What I would change.** `workspace show` prints the data root that it read (`"data_root":"<path>"`), and so do the lines of an archive, a restore and a delete; the prototype on the seat's branch does both (commit 78e8f260f; `OUTSIDE-use-prototype-the-line-names-what-it-took.md`, records RG02, RG10 and RG11). `daemon_unreachable` at these commands adds the root that was looked under on standard error, as `start` names a refused directory. A member for the root in `eidnara.daemon/v1` would serve `eidnara daemon status` too; it changes a schema that the TypeScript packages read, so it is a ticket of its own and not in the prototype.

**Limits.** One host, one user, one build, one run of each line. Two organizations held apart by two system users, as the contract asks, cannot make this slip with a shell variable alone: the other root does not open. I did not run the installed `eidnara` command (`eidnara daemon status`), only `eidnara-host`.

**The second pass.** Every record of this finding was typed a second time on fresh data roots of a second build of the same commit (`~/research/outside/slips-2.log`, `outside/h357/out/slips-2.log`): the same exit status, the same lines but for the times, and the same workspaces moved.
