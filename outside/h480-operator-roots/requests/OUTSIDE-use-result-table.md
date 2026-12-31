OUTSIDE use: result table of the seat h480 (the operator's commands across two data roots of equal names)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h480 (use, ergonomics; statement O2.3), 20:27 UTC on 31 December onward, host x86_64 (`uname -m`), default branch at `ea0815e01d`. Build: the README's Install block, with the eight locked inputs taken from the release `eidnara-2026.12.29` (`gh release download`, tarball checked against `SHA256SUMS`, each input copied to `target/host-inputs/<sha256>`, 8 of 8 by `sha256sum -c`) and not by `bun run inputs:fetch`; a person who follows the README takes them by `inputs:fetch`. Payload-manifest digest `dd71dbc5…2f91`, launcher sha256 `d85c4ba8…5316`. Bun 1.3.14, Node 24.24.0. No harness, no model, no Python.

**The arrangement.** One uid. `acme`: `HOME=$S/acme`, `XDG_DATA_HOME=$S/acme/data`. `globex`: `HOME=$S/globex`, `XDG_DATA_HOME=$S/globex/data`. The login: `HOME=$S/login`, no variable, so `$S/login/.local/share`. `S=/data/tsw/tmp/h480.vCUihk`. A daemon each, by `eidnara daemon start`. Equal in all three: workspace `ws-1`, memory name `first`, project directory `$S/proj/harbor`, launch line of the gateway (`principal` `me`, `host_session` `tools-1`), operator `op-1`; so also the keys (`mem_0f636002085af83afb14462a82143fda`, `mem_ebcde632aec0435d99a610d538d16f56`) and the two project digests that `eidnara projects` prints. Each text holds one made-up word: `zorvexa`, `quimbly`, `plorfin`.

**The runs.** Each command as acme, as globex, with globex's root in acme's variable ("slip"), and with the variable left out ("left out": under acme's `HOME` an empty default root, under the login's `HOME` the login's daemon). Scripts and records: `outside/h480-operator-roots/` on the branch `eid-outside/eid-1/outside-h480-ergonomics` (`rig.sh`, `walk1.sh` to `walk8.sh`, `runs/00` to `runs/10`), the same files under `~/research/outside/h480/`.

### Table 1: the tip, 26 commands

"Root named" is where the command's own output names the data root it resolved. "Slip against right" compares the whole output (standard output and standard error) of the slipped run with acme's own.

| # | command | root named | slip against right | what the slipped run did |
|---|---|---|---|---|
| 1 | `eidnara-host status` | standard output, `"data_root"` | differs by the root | read |
| 2 | `eidnara-host probe` | no | byte-equal, 526 bytes | read |
| 3 | `eidnara-host start` | no | byte-equal, 621 bytes | started globex's daemon under acme's `HOME` |
| 4 | `eidnara-host stop` | no | byte-equal, 446 bytes | ended globex's daemon |
| 5 | `eidnara-host restart` | no | byte-equal, 665 bytes | globex's daemon ended and started under acme's `HOME` |
| 6 | `eidnara-host search status` | no | byte-equal, 273 bytes | read |
| 7 | `eidnara-host search rebuild` | no | byte-equal, 45 bytes | answered `not_current` in both |
| 8 | `eidnara-host search disable` | no | left out alone: answered `refused` (`search unavailable; no slice has run`) | nothing |
| 9 | `eidnara-host workspace show` | standard error, last words | standard output byte-equal (54 and 101 bytes) | read |
| 10 | `eidnara-host workspace archive` | standard error, behind the act | standard output byte-equal | globex's workspace archived under the operator id `op-1` |
| 11 | `eidnara-host workspace restore` | standard error, behind the act | standard output byte-equal | globex's archive ended |
| 12 | `eidnara-host workspace export` | standard error, behind the act | standard output byte-equal, 170 bytes | acme's operator holds a file with globex's memory (729 bytes, `quimbly` 1 line) |
| 13 | `eidnara-host workspace erase-record` | standard error, behind the act | standard output byte-equal, `{"joined":[],"state":"done"}` | globex's memory of the equal key erased |
| 14 | `eidnara-host workspace delete-memory` | standard error, behind the act | standard output byte-equal, `{"joined":[],"state":"done"}` | globex's project memory deleted; left out: the login's |
| 15 | `eidnara-host gateway --seed` | no | byte-equal, 66 bytes, nothing on standard error | acme's text written into globex's store; globex's Find answers it |
| 16 | `eidnara-host gateway --tools` | launch line, bound or refused | differs by the root | bound globex's memory |
| 17 | `eidnara-host gateway` (a Bind) | log line where bound; none where refused | bound: differs by the root; refused: no root | bound globex's memory |
| 18 | `eidnara daemon status` | `Data root:` line | differs by the root | read |
| 19 | `eidnara daemon doctor` | no | equal but for `sampled N s ago` | read |
| 20 | `eidnara daemon start` | no | byte-equal, 358 bytes (acme's own, globex's own and the run with the variable left out; the slip itself was run on the prototype alone) | left out: started an empty daemon on the default root |
| 21 | `eidnara daemon stop` | no | byte-equal, 197 bytes | ended globex's daemon |
| 22 | `eidnara daemon restart` | no | byte-equal, 410 bytes | globex's root served under acme's `HOME` and configuration |
| 23 | `eidnara projects` | no ("This data root" unnamed) | byte-equal, 268 bytes | read |
| 24 | `eidnara review status` | no | equal but for `Sampled at: <ms>` | read |
| 25 | `eidnara review list --project <dir>` | no | byte-equal, 240 bytes | read |
| 26 | `eidnara doctor` (no harness on `PATH`) | no | byte-equal, 355 bytes | nothing was done |

**The four counts of the bet, at the tip.**
- Commands tried: 26.
- Commands whose output names the data root: 10 (1, 9 to 14, 16, 17 where it binds, 18); 16 do not.
- Commands whose slipped output is byte-equal to the right one: 13 of those 16 (2 to 7, 15, 20 to 23, 25, 26), 2 more equal but for a sample time (19, 24), and 1 run with the variable left out alone (8). For the six `workspace` commands standard output is byte-equal and the root stands in the last words of standard error.
- Commands that, under the slip, changed something of the other organization: 11 of the 26 (3, 4, 5, 10 to 15, 21, 22). Two removed its memory for good (`erase-record` and `delete-memory`: files with `quimbly` under globex's root 3 to 2 to 0, table below; the same delete with the variable left out took the login's, `plorfin` 3 to 2). Two ended its daemon (`stop`, by both programs). Three left its root served under acme's `HOME` (`eidnara-host start`, and `restart` by both programs). One took its memory out of use (`archive`), one ended an archive (`restore`), one handed its text to acme's operator (`export`), and one wrote acme's text into its store (`--seed`).

**The made-up words under each root** (`grep -rlaF <word> <root> | wc -l`, the daemons running; `runs/04-walk3-writes.txt`):

| moment | `zorvexa` under acme / globex / login | `quimbly` under acme / globex / login | `plorfin` under acme / globex / login |
|---|---|---|---|
| behind the seeding (`runs/01-seed.txt`) | 1 / 0 / 0 | 0 / 1 / 0 | 0 / 0 / 1 |
| before the writes | 3 / 0 / 0 | 0 / 3 / 0 | 0 / 0 / 3 |
| behind the slipped `--seed` | 3 / 1 / 0 | 0 / 3 / 0 | 0 / 0 / 3 |
| behind the slipped `erase-record` | 4 / 2 / 0 | 0 / 2 / 0 | 0 / 0 / 3 |
| behind acme's own `erase-record` | 3 / 2 / 0 | 0 / 2 / 0 | 0 / 0 / 3 |
| behind the `delete-memory` with the variable left out | 3 / 2 / 0 | 0 / 2 / 0 | 0 / 0 / 2 |
| behind the slipped `delete-memory` | 3 / 2 / 0 | 0 / 0 / 0 | 0 / 0 / 2 |
| behind acme's own `delete-memory` | 2 / 2 / 0 | 0 / 0 / 0 | 0 / 0 / 2 |

At the end globex's root holds none of globex's word and two files with acme's; globex's own Find of `zorvexa` answers the key `mem_dce99e97f81a1d38b2e52ef00399bd28` and its Find of `quimbly` answers `"results":[]` (`runs/05-finds-behind-walk3.txt`).

### For and against the statement

**For O2.3:** in every run in which a command carried its own organization's variable, nothing under the other's root changed (rows "acme's own" above: the other columns stand), each organization's `workspace show`, Bind and Find answered its own memory, and the Bind's log line named its own root. With a data root each, equal workspace ids, project paths, keys, sessions and operator ids did not interfere by themselves.

**Against it, five cases, each a request of its own:**
1. `OUTSIDE-use-restart-under-the-slip-serves-the-other-root-under-my-home`: a slipped `eidnara daemon restart` reads byte for byte like the right one; behind it `pid 19522 serves globex/data with HOME=acme`, the daemon reads acme's configuration, and globex's own Find goes from 1 result to 0.
2. `OUTSIDE-use-workspace-commands-name-the-root-behind-the-deed`: erase, delete, archive and export reach the other organization's memory of the equal name and answer `done`; the root is named on standard error behind the act.
3. `OUTSIDE-use-sixteen-commands-name-no-data-root`: the 16 commands, with the slipped `stop` and `--seed`.
4. `OUTSIDE-use-left-out-variable-reads-as-a-stopped-daemon`: `stopped (not_running)`, `Remediation: run_daemon_start`, and the start of an empty daemon on the default root.
5. `OUTSIDE-use-refused-bind-names-no-data-root`: the gateway's log line of a refused Bind, against the tool mode's.

### Sentences of the documents

- README, two organizations: "one that leaves it out is served by the default root with no refusal, so write the variable into every launch line, and read `data_root` in the log line of the first bound Bind, or in the tool mode's launch line." Held in my runs for a launch. It has no word for the operator's commands, which take the same variable, and none for a Bind that does not bind (case 5).
- README, "Erasing one memory": "behind it one line on standard error that says what an erase leaves; that line is no error." The line also ends with the data root, which no sentence of the three sections on erase, delete and export says (case 2).
- README, "Deleting one project's memory": "read the workspace first with `eidnara-host workspace show`, which prints how many memories it holds". With equal names the count and the whole JSON line are equal in both organizations (101 bytes); only standard error tells.
- README, the update steps: "`eidnara daemon restart`, run with the `HOME`, `XDG_DATA_HOME`, `XDG_CONFIG_HOME`, API keys, AWS variables and proxy and certificate variables that the harness has, ends the old daemon and starts the daemon of the build that is installed now." Held, and it is the road of case 1: the restart gives the root's daemon whatever `HOME` it is run with, and says nothing of a `HOME` that differs from the old daemon's.
- No sentence that a run of mine contradicts outright.

### Table 2: the prototype's names (branch head; the two commits "Prototype (outside h480): every `eidnara daemon` action prints the data root" and "… `eidnara-host stop`, `start`, `restart` and `search` name the data root on standard error")

The CLI prints `Data root:` for every `eidnara daemon` action; `eidnara-host stop`, `start`, `restart` (behind a result that says `ok`) and each `search` command write one line on standard error, `eidnara-host <command>: data root: <path>`. No JSON shape, no exit status and no line on standard output changes. Record: `runs/10-walk8-prototype.txt`, on a build installed the same way (launcher sha256 `e0202ae7…c231`).

| count | tip | prototype |
|---|---|---|
| commands whose output names the data root | 10 of 26 | 20 of 26 |
| of the slipped runs that acted on the other organization's daemon (`stop`, `start`, `restart`, by the CLI and by `eidnara-host`): runs that named globex's root | 0 of the 5 that I ran at the tip (the CLI's `start` under the slip was not run there) | 6 of 6 |
| left without a root | 16 | 6: `probe` (its reader refuses a member it does not list), `gateway --seed` (test support), a refused Bind's line (a tested rule, case 5), `eidnara projects`, `eidnara review …`, `eidnara doctor` with no harness |

Word for word under the slip on the prototype: `Daemon restart: running (started)` / `Data root: /data/tsw/tmp/h480.vCUihk/globex/data`; `eidnara-host stop: data root: /data/tsw/tmp/h480.vCUihk/globex/data`; with the variable left out: `Daemon start: running (started)` / `Data root: /data/tsw/tmp/h480.vCUihk/acme/.local/share`. This part names the root behind the act, as the `workspace` line does: it lets the operator see the slip, and does not prevent it. The CLI's `--json` forms name no root on either build (`eidnara daemon stop --json` and `start --json` under the slip are byte-equal to the right ones, 463 and 638 bytes, `runs/11-walk9-json-forms.txt`).

### Table 3: the prototype's stated root (`--data-root` on the `workspace` commands; the commit "Prototype (outside h480): a `workspace` command can state the data root that is meant")

Acme's lines, each ending in `--data-root /data/tsw/tmp/h480.vCUihk/acme/data`; record `runs/12-walk10-stated-root.txt`, build launcher sha256 `668f4a40…f079`.

| run | lines | refused ahead of the act | `workspace show` of acme / globex / login, before and behind |
|---|---|---|---|
| globex's root in the variable | `show`, `archive`, `export`, `restore`, `erase-record`, `delete-memory` | 6 of 6, status 1, nothing on standard output | 2 / 3 / 1 and 2 / 3 / 1 |
| the variable left out (the login's root) | the same six | 6 of 6 | 2 / 3 / 1 and 2 / 3 / 1 |
| acme's own variable | `show`, `erase-record` | 0 of 2: both ran (the erase answered `pending` with the cause `claim_artifacts`, "run the same command again in a few seconds", right behind the daemon's start; the text was replaced) | 2 / 3 / 1 and 1 / 3 / 1 |

The refusal, word for word: `eidnara-host workspace: refused: the data root is not the one that --data-root names; nothing was written; data root: /data/tsw/tmp/h480.vCUihk/globex/data`. At the tip the same six slipped lines (without the option, which the tip does not have) all ran: Table 1, rows 9 to 14.

### Limits

One uid: two organizations are two homes, where the contract's Deployment asks for a user each; with users the other root is closed by mode and the slip is a wrong name behind `sudo -u`. One run a cell, on one host; no timing is claimed. No harness and no model ran, so nothing here speaks of Pi's or OpenCode's own screens or of a model call under another `HOME`. `search recover`, `search abandon`, `install-search-admission`, `eidnara setup` and the CLI's `--json` forms were not run. File counts are files that hold a word, with the daemons running, not rows.
