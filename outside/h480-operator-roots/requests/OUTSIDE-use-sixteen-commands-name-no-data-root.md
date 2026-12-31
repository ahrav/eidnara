OUTSIDE use: sixteen of twenty-six operator commands name no data root, and under the slip `stop`, `restart`, `gateway --seed` and `eidnara daemon stop` act on the other organization and answer byte for byte as for my own

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h480 (use, ergonomics; statement O2.3), host x86_64, default branch at `ea0815e01d`, installed by the README's Install block (inputs from the release `eidnara-2026.12.29`, 8 of 8). Two organizations with a data root and a daemon each and byte-equal names (`acme`, `globex`), a third daemon on the login's default root; `S=/data/tsw/tmp/h480.vCUihk`. Each command was run as acme, as globex, with globex's root in acme's variable, and with the variable left out. Records: `runs/02-walk1-reads.txt`, `03-walk2-gateway.txt`, `04-walk3-writes.txt`, `06-walk4-life.txt`, `07-walk5-rest.txt`; the whole table is the request `OUTSIDE-use-result-table`.

#2487 (30 December) named the data root "in the gateway's log, in `eidnara-host status` and on each `workspace` line". On the installed build of the tip that holds: 10 of the 26 commands I tried name the root. The other 16 do not:

| command | names the root | the slipped run against the right one |
|---|---|---|
| `eidnara-host status` | yes, `"data_root":"…"` in its JSON | differs by the root |
| `eidnara-host probe` | no | byte-equal (526 bytes) |
| `eidnara-host stop` | no | byte-equal (446 bytes); globex's daemon ended |
| `eidnara-host start` | no | byte-equal (621 bytes); globex's daemon started under acme's `HOME` (`runs/09-walk7-stop-start-by-hand.txt`: `pid 20098 serves globex/data with HOME=acme`) |
| `eidnara-host restart` | no | byte-equal (665 bytes); globex's daemon ended and started under acme's `HOME` |
| `eidnara-host search status` | no | byte-equal (273 bytes) |
| `eidnara-host search rebuild` | no | byte-equal (`{"kind":"terminal","terminal":"not_current"}`) |
| `eidnara-host search disable` | no | run with the variable left out alone: `{"kind":"terminal","reason":"replacement contract mismatch: search unavailable; no slice has run","terminal":"refused"}` |
| `eidnara-host workspace show`, `archive`, `restore`, `export`, `erase-record`, `delete-memory` | on standard error, behind the act | standard output byte-equal (see `OUTSIDE-use-workspace-commands-name-the-root-behind-the-deed`) |
| `eidnara-host gateway --seed` | no | byte-equal (`{"object_id":"mem_dce99e97f81a1d38b2e52ef00399bd28","revision":1}`, nothing on standard error); acme's text written into globex's store |
| `eidnara-host gateway --tools` | yes, in the launch line, bound or refused | differs by the root |
| `eidnara-host gateway` (a Bind) | yes where it binds, no where it is refused | see `OUTSIDE-use-refused-bind-names-no-data-root` |
| `eidnara daemon status` | yes, `Data root: …` | differs by the root |
| `eidnara daemon doctor` | no | equal but for `sampled 25 s ago` against `sampled 11 s ago` |
| `eidnara daemon start` | no | byte-equal (358 bytes) |
| `eidnara daemon stop` | no | byte-equal (197 bytes); globex's daemon ended |
| `eidnara daemon restart` | no | byte-equal (410 bytes) |
| `eidnara projects` | no; it says "This data root holds memory for no project." where there is none | byte-equal (268 bytes: two `project:<digest>` lines that are the same digests in both organizations) |
| `eidnara review status` | no | equal but for `Sampled at: <ms>` |
| `eidnara review list --project <dir>` | no | byte-equal (240 bytes) |
| `eidnara doctor` (no harness on `PATH`) | no | byte-equal (355 bytes; nothing was done) |

**The runs that acted on the other organization** (`runs/06-walk4-life.txt`, `04-walk3-writes.txt`):

- `eidnara-host stop` with globex's root in acme's variable printed `{"schema":"eidnara.daemon/v1","command":"stop","ok":true,"state":"stopped","reason":"stopped",…}`, status 0. Behind it: `acme Daemon status: running (healthy); globex Daemon status: stopped (not_running)`. `eidnara daemon stop` the same: `Daemon stop: stopped (stopped)` and three more lines, 197 bytes, the same bytes as acme's stop of its own daemon.
- `eidnara-host gateway --seed '{"workspace":"ws-1","existing_project":false,"write":{"put":{"name":"second",…"summary":"the lighthouse keeper of zorvexa signs at dusk"…}}}'` under the slip printed the same 66 bytes as acme's own send. Behind it, files under globex's root that hold acme's word `zorvexa`: 0 to 1, and globex's own tool-mode Find of `zorvexa` answers `{"results":[{"key":"mem_dce99e97f81a1d38b2e52ef00399bd28","label":"inferred","revision":1,"source":"memory"}],…}`: the second organization is given the first one's memory. The same statement under a name that globex had used (`first`) answered `eidnara-host gateway: seeding rejected (invalid: operation_key_reused); nothing was written`, which names no root either.
- The process list does not tell them apart: `ps -u "$(id -un)" -o pid,stat,args`, which the README gives for finding the daemon, printed `15968 Ssl eidnara-host serve`, `18734 Ssl eidnara-host serve`, `18787 Ssl eidnara-host serve`; the README's `/proc/<process>/fd/1` does (`…/globex/data/.eidnara-coordination/eidnara.log`). Neither daemon's log names its own data root in any line (`grep -c -F <root>`: 0 and 0); it names the user's configuration file.

**Against the statement.** With equal names the only thing that tells two organizations apart in an operator's command is one environment variable, and 16 of 26 commands never say what it resolved to. `stop` and `restart` end the other organization's service, `--seed` writes into its store, and each reads as the right run does.

**Where it stands.** `crates/daemon/src/bin/eidnara-host.rs`: `with_data_root` is applied to `Command::Status` alone (line 3971); `cmd_stop` (3559), `cmd_restart` (3609) and `cmd_start` (3256) return a `DaemonResult` with `data_root: None`; the comment at line 302 gives the reason for `probe` ("the plugins and the CLI read `probe`, and refuse a member that they do not list"). The `search` commands and `--seed` print the daemon's answer alone. `packages/cli/src/commands/daemon.ts` line 353 writes `Data root:` only where the result carries one, which is `status`; `packages/cli/src/commands/projects.ts` and `review.ts` print no root.

**What I would change.** One rule for every command that resolves a data root: say it. For `eidnara-host start`, `stop`, `restart` and `search …` one line on standard error in the words the `workspace` line has (`; data root: <path>`), which leaves each JSON shape as it is; for `eidnara daemon start|stop|restart|doctor`, `eidnara projects` and `eidnara review …` the `Data root:` line that `daemon status` has. The prototype on my branch (`eid-outside/eid-1/outside-h480-ergonomics`, the first two of the three commits that begin "Prototype (outside h480)") does this for `eidnara-host stop`, `start`, `restart` and `search …` and for every `eidnara daemon` action. With it, on a build installed the same way, 20 of the 26 commands name the root, and each of the six slipped `stop`, `start` and `restart` runs named globex's: `Daemon restart: running (started)` / `Data root: /data/tsw/tmp/h480.vCUihk/globex/data`, and `eidnara-host stop: data root: /data/tsw/tmp/h480.vCUihk/globex/data` on standard error (`runs/10-walk8-prototype.txt`). No JSON shape and no exit status changes; the CLI's tests (1,082), the `lifecycle_cli` and `lifecycle_status_query` targets (109) and the program's own tests (110) pass with it, with existing tests extended (two in `lifecycle_cli.rs`, two in the CLI's `daemon.test.ts`). Left without a root: `probe`, `gateway --seed`, a refused Bind's line, `eidnara projects`, `eidnara review …`, and every `--json` form of the CLI (`eidnara daemon stop --json` under the slip is the same 463 bytes as the right one, `runs/11-walk9-json-forms.txt`), so a script still cannot tell.

Limits: one uid (two homes), one run a cell; `install-search-admission` and `eidnara setup` were not run; `search recover`, `search abandon` and the CLI's `--json` forms were run on the prototype build alone (`runs/11-walk9-json-forms.txt`); Pi's and OpenCode's own screens (`/eidnara-status`) were outside this walk, which had no harness.
