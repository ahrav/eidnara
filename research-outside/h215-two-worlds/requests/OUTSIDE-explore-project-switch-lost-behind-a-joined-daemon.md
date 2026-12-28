OUTSIDE explore: A project's switch in its own file is not followed for a session that joined a daemon of another world, and the doctor there says that it is

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h215 (explore, system), cell (b) of the bet: the host's data root mounted into a second world at its own path, one daemon outside, none inside. Build: the default branch's tip `d46840105`, release build, packed and installed by the README's Install steps (payload `eidnara-host` SHA-256 `d641e536...`), Pi 1.10.0, Node.js 24.24.0, host x86_64, 28 December 2026, 22:35 to 22:37 UTC. Scripted model of my own behind my proxy, made-up text.

**How the second world was laid.** This worker allows no user, mount or process namespace (`unshare -U true`: "unshare failed: No space left on device"; `unshare -m true` and `unshare -p --fork true`: "Operation not permitted"; `bwrap`: "Creating new namespace failed: nesting depth or /proc/sys/user/max_*_namespaces exceeded (ENOSPC)"; the session itself is inside a `bwrap` sandbox). So each world is a tmux server under a supervisor of my own, `~/research/outside/rig/twoworld.c` (seccomp user notification, 230 lines, no product code): a path under a named prefix answers ENOENT for the world, as a path of another mount namespace does, and with `-P` a process outside the world answers ESRCH and `/proc/<pid>` ENOENT. The host world cannot see `<scratch>/i` (the box's home and its `/workspace`); the box cannot see the host's home but for `.local/share`, the data root, which both name by one path. The repository inside is a hard-link copy at `<scratch>/i/workspace` (a bind mount is not to be had here), with the project's file `.eidnara/eidnara.jsonc` as one inode in both trees. Limit: the process numbers stay the host's, and the two trees share no later edit but for that file.

**The run.** The host's daemon (pid 15019) was started by a host Pi session. The project's file at the repository's root, the same file in both trees:

```
{
  "enabled": false
}
```

A Pi session on the host in `<host home>/repo`, one typed line; then a Pi session in the box in `<scratch>/i/workspace`, one typed line. Both sessions reach the one daemon: `eidnara daemon status` reads `Daemon status: running (healthy)` on each side.

| | host session | box session |
|---|---|---|
| `<project-memory>` block in the request | none (request 19 of the proxy's log, `hasBlock: false`) | 6 lines: `mem_e40acf8468e9694377e5056ed43d3fe1: User stated: Run the linter named quibble before each lanternquay push.` (request 20) |
| the typed line read for memory | no (rows of `memory_capture_jobs` for its project stay 6) | yes (rows for its project go 4 to 6; request 21 is `memory_capture` with the line) |
| `/eidnara-status` | `Counts: 0 history_segments · memories 0` and `Automatic capture is off: it takes nothing from what you say in this session now.` | `Counts: 0 history_segments · memories 2` and `Capture is on: Eidnara takes in what you say in this session for memory.` |
| `eidnara doctor --harness pi` | `WARN [project config] Ignoring enabled from project config (...). The daemon turns this project's memory off where the value is not true.` and `Summary: PASS 10 / WARN 1 / FAIL 0` | the same two lines, word for word |
| the daemon's log | `daemon: config warning: config file .eidnara/eidnara.jsonc of the bound project: "enabled" counts as false (the switch is /memory/enabled)` (3 lines, one a route) | no line |

So in the box the doctor says that the daemon turns this project's memory off, the status says that capture is on, and the person's typed sentence is stored and given back, in a project whose own file says no. Nothing on either side says that the daemon does not see the project.

**Why.** The daemon reads the project's file by the path that the route names, in its own world. The supervisor of the host world counted what the daemon asked of the box's path in those two minutes, each answered ENOENT: `statx` of `<scratch>/i/workspace` 14 times, of `.../workspace/.eidnara` 13, of `.../.eidnara/eidnara.jsonc` 12 and `eidnara.json` 12, `open` of `.../.eidnara/eidnara.jsonc` 2, `.git` 4, `docs` 2 (`~/research/outside/runs/tw-host-before-prototype.log`, where 144 lines name the box's `.eidnara` directory or a file in it by then). `read_tier_cached` (`crates/daemon/src/config.rs`) takes `NotFound` for a missing tier unless `leads_nowhere` finds a link without a target ("An opt-out can lie behind that link, on a disk that is not mounted for one, so the file does not count as missing"). A project root that is not there at all is the same case one step up: the opt-out lies in a file system that the daemon does not see.

**What holds all the same.** `memory.enabled: false` and `memory.auto_capture: false` in the project's file are followed in the box as on the host, since the plugin reads them itself (runs of 22:32 and 22:34 UTC: no block, no row; with `auto_capture` the box's status prints no capture line at all, where the host's prints `Automatic capture is off`). What is lost is every switch that the daemon alone follows: the product's switch `enabled` in a project's file and the other spellings that README's Configuration lists ("They ignore a project's `enabled` with a warning and go on, while the daemon keeps that project's memory off unless the value is `true`"), and for a gateway the whole switch, which README already bounds ("Map a directory only where the gateway and the daemon see one file system").

**Where it is reachable.** A data root on a volume that two worlds mount at one path, with the repository at another path in one of them: host and container, or two containers, in either order of start. README says of it "Run one container at a time on a volume, since a second one can join the daemon of the first, which reads the project files in its own container"; it does not say that a project's no is then not followed, and the doctor says the opposite.

**What I would change, and what I tried.** Two prototypes, both run in this cell at the same commit on this host; the rows are in `OUTSIDE-explore-table-2.md`.

Prototype 1, the daemon's side, was my first thought and is taken out again: in the daemon's read of a project's tier, a `NotFound` whose cause is that the project's root itself is not there does not read as a missing file but takes the road of a file that cannot be read (`REFUSED_FILE`), as a link without a target does. In the run it closed the cell (no block, nothing read for memory, `Automatic capture is off`, and the log's `config warning: config file .eidnara/eidnara.jsonc of the bound project cannot be looked up: the project's directory is not there for this daemon ...`). But a root that is no directory is ordinary in the daemon's world: 30 of the daemon crate's 7,143 tests failed under it (14 of `config`, 10 of `eval_surface_ledger`, 3 of `portable_gateway`, 2 of `direct_host`, 1 of `derived_state_crash_cut`), and a joined session with no opt-out at all lost its memory. The patch stands as `~/research/outside/prototype-1-daemon-root-out-of-sight.patch` for the record.

Prototype 2, the plugins' side, is on my branch `eid-outside/eid-1/outside-h215-system` as commit `d2eb7f81a`: `keepMemorySwitchOptOuts` (`packages/opencode-plugin/src/config/project-security.ts`, where both plugins settle each tier's no to a memory switch) takes a project's `enabled` that is not `true` as that project's no to `memory.enabled`, and the row `project: enabled false at the top` leaves `PLUGIN_DIFFERS`. The plugin reads the file where the session runs, so the no holds in either world. Before and after, the box's session with `{ "enabled": false }`: a block of 6 lines and the line read for memory, against no block, nothing read and `Memory is off (memory.enabled = false), and nothing you say in this session is stored as a memory while it is off.`; with no project file the box's session keeps its memories. The tests of the touched packages pass (`packages/opencode-plugin` 6,553 pass and 2 skipped, `packages/pi-plugin` 1,418, `packages/cli` 953 pass and 3 skipped, 0 failures; typecheck, lint). It trades the one recorded difference between the plugins' and the daemon's reading that could leave memory on; it leaves the gateway to the daemon's read, and the status names `memory.enabled` and no file.

Files: `~/research/outside/shots/b-host-status-switch.txt`, `b-box-status-switch.txt`, `p2-box-status-switch.txt`, `~/research/outside/runs/b-30-host-doctor.txt`, `b-31-box-doctor.txt`, `tw-host-before-prototype.log`, `~/research/outside/proxy/model-requests.jsonl` (requests 19 to 21, 53 and 54, 68 to 70), `~/research/outside/shots/typed.log`.

**Added 23:38 UTC: the same through the gateway's tool mode, with the documented key.** A gateway has no plugin, so there the daemon's read is all there is, also for `memory.enabled`. The project's file (one file in both trees): `{ "memory": { "enabled": false } }`. The launch is README's, `eidnara-host gateway --tools '{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"me","host_session":"tools-<side>","sources":["memory"],"operations":["find","read"],"directory":"<the side's path of the repository>","existing_project":true}'`, with the tip's `eidnara-host` (`d641e536...`) against the tip's daemon on the host; one `memory_find` for `lanternquay linter quibble logger marrow commit`, limit 8.

| | launched on the host, `directory` `<host home>/repo` | launched in the box, `directory` `<scratch>/i/workspace` |
|---|---|---|
| the launch's line | `"outcome":"bound"`, `"mapped":true` | `"outcome":"bound"`, `"mapped":true` |
| `memory_find` | `"results":[]`, `"outcome":"complete"` | three results: `mem_28e864c101f985428268f13fee68234f`, `mem_e40acf8468e9694377e5056ed43d3fe1`, `mem_ff487d3a92d5fe69082f83bc4653a02c`, `"outcome":"complete"` |

README bounds this ("Map a directory only where the gateway and the daemon see one file system") and also promises "A gateway bound while one of them turns memory off reaches none of the project's memory". The launch that breaks the bound is not refused and says `mapped: true`; the gateway, which resolves the directory itself, sees the file that the daemon cannot. My prototype 2 does not reach this road. Files: `~/research/outside/runs/gw-01-host.txt`, `gw-02-box.txt`.
