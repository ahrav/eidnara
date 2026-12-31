OUTSIDE use: result table of the seat h480, part 2 (the prototype's counts, two more forms of the slip, the limits)

## What I need

Nothing. This is an outside seat's result table for the lead, the second part of `OUTSIDE-use-result-table`.

## What I have

Seat h480 (use, ergonomics; statement O2.3). The arrangement, the build and Table 1 stand in `OUTSIDE-use-result-table`; the records under `outside/h480-operator-roots/` on the branch `eid-outside/eid-1/outside-h480-ergonomics` and under `~/research/outside/h480/`.

### Table 2: the prototype's names (branch head; the two commits "Prototype (outside h480): every `eidnara daemon` action prints the data root" and "… `eidnara-host stop`, `start`, `restart` and `search` name the data root on standard error")

The CLI prints `Data root:` for every `eidnara daemon` action; `eidnara-host stop`, `start`, `restart` (behind a result that says `ok`) and each `search` command write one line on standard error, `eidnara-host <command>: data root: <path>`. No JSON shape, no exit status and no line on standard output changes. Record: `runs/10-walk8-prototype.txt`, on a build installed the same way (launcher sha256 `e0202ae7…c231`).

| count | tip | prototype |
|---|---|---|
| commands whose output names the data root | 10 of 26 | 20 of 26 |
| of the slipped runs that acted on the other organization's daemon (`stop`, `start`, `restart`, by the CLI and by `eidnara-host`): runs that named globex's root | 0 of the 5 that I ran at the tip (the CLI's `start` under the slip was not run there) | 6 of 6 |
| left without a root | 16 | 6: `probe` (its reader refuses a member it does not list), `gateway --seed` (test support), `eidnara projects`, `eidnara review status`, `eidnara review list`, `eidnara doctor` with no harness; and, as at the tip, the line of a Bind that is refused (a tested rule, case 5) |

Word for word under the slip on the prototype: `Daemon restart: running (started)` / `Data root: /data/tsw/tmp/h480.vCUihk/globex/data`; `eidnara-host stop: data root: /data/tsw/tmp/h480.vCUihk/globex/data`; with the variable left out: `Daemon start: running (started)` / `Data root: /data/tsw/tmp/h480.vCUihk/acme/.local/share`. This part names the root behind the act, as the `workspace` line does: it lets the operator see the slip, and does not prevent it. The CLI's `--json` forms name no root on either build (`eidnara daemon stop --json` and `start --json` under the slip are byte-equal to the right ones, 463 and 638 bytes, `runs/11-walk9-json-forms.txt`).

### Table 3: the prototype's stated root (`--data-root` on the `workspace` commands; the commit "Prototype (outside h480): a `workspace` command can state the data root that is meant")

Acme's lines, each ending in `--data-root /data/tsw/tmp/h480.vCUihk/acme/data`; record `runs/12-walk10-stated-root.txt`, build launcher sha256 `668f4a40…f079`.

| run | lines | refused ahead of the act | `workspace show` of acme / globex / login, before and behind |
|---|---|---|---|
| globex's root in the variable | `show`, `archive`, `export`, `restore`, `erase-record`, `delete-memory` | 6 of 6, status 1, nothing on standard output | 2 / 3 / 1 and 2 / 3 / 1 |
| the variable left out (the login's root) | the same six | 6 of 6 | 2 / 3 / 1 and 2 / 3 / 1 |
| acme's own variable | `show`, `erase-record` | 0 of 2: both ran (the erase answered `pending` with the cause `claim_artifacts`, "run the same command again in a few seconds", right behind the daemon's start; the text was replaced) | 2 / 3 / 1 and 1 / 3 / 1 |

The refusal, word for word: `eidnara-host workspace: refused: the data root is not the one that --data-root names; nothing was written; data root: /data/tsw/tmp/h480.vCUihk/globex/data`. At the tip the same six slipped lines (without the option, which the tip does not have) all ran: Table 1, rows 9 to 14.


### Table 4: two more forms of the slip (the variable set to nothing, as behind an unset shell variable, and set to a relative path)

Run under acme's `HOME` on the prototype build; record `runs/14-walk12-empty-and-relative.txt`. The two programs of the product answer the same environment in two ways, as the README says of a harness ("Where it was not set, empty or relative, the harness went by `~/.local/share`", Taking Eidnara out) and the contract of the host command (Deployment: "A value that is set and is no absolute path, the empty value among them, names no data root").

| command, with `XDG_DATA_HOME=""` | answer, word for word |
|---|---|
| `eidnara-host status`, `probe`, `stop` | `eidnara-host: XDG_DATA_HOME="" is not an absolute path; a harness given this value goes by $HOME/.local/share` and `"state":"unavailable","reason":"no_data_dir","remediation":"set_data_directory"`, status 1 |
| `eidnara-host search status` | `eidnara-host: search search.lifecycle.status: XDG_DATA_HOME="" is not an absolute path; …`, status 1 |
| `eidnara-host workspace show`, `workspace delete-memory` | `eidnara-host workspace: no data directory; nothing was written`, status 1 |
| `eidnara-host gateway --tools '<bind>'` | `eidnara-host gateway: no data directory (XDG_DATA_HOME="" is not an absolute path; …), so Bind answers daemon_unreachable`, status 3 |
| `eidnara daemon status` | `Daemon status: unknown (native_probe_unavailable)` / `Data root: /data/tsw/tmp/h480.vCUihk/acme/.local/share`, status 1 |
| `eidnara daemon stop` | `Daemon stop: stopped (already_stopped)` / `Data root: …/acme/.local/share`, status 0 |
| `eidnara daemon start` | `Daemon start: running (started)` / `Data root: …/acme/.local/share`, status 0: a daemon on the default root (on the tip the first line alone, `runs/19-walk12-on-the-tip.txt`) |
| `eidnara projects` | `This data root holds memory for no project.`, status 0 |

With `XDG_DATA_HOME="acme/data"` the answers are the same, the CLI's `status` then reading `running (healthy)` on the default root that the run before had started. So for this form of the slip `eidnara-host` refuses each of its commands and says why (7 of 7 that I ran), which is for the statement: no workspace command reaches a root that nobody named. The CLI takes the default root (4 of 4), and at the tip its `start` and `stop` say nothing of it (the `Data root:` lines above are the prototype's). No sentence of the documents is contradicted; the operator of two organizations who reads `no_data_dir` from one program and `running (healthy)` from the other has to know both sentences.

### Limits

One uid: two organizations are two homes, where the contract's Deployment asks for a user each; with users the other root is closed by mode and the slip is a wrong name behind `sudo -u`. One run a cell, on one host; no timing is claimed. No harness and no model ran, so nothing here speaks of Pi's or OpenCode's own screens or of a model call under another `HOME`. `install-search-admission` and `eidnara setup` were not run; `search recover`, `search abandon` and the CLI's `--json` forms were run on the prototype build alone (`runs/11-walk9-json-forms.txt`), and are not among the 26. The runs with provider keys, with the variable set to nothing and of the other root's bytes (`runs/13` to `runs/16`) were made on the prototype build and then again on a build of the tip (`runs/17` to `runs/20`; the tip built anew gave the first build's digests, payload-manifest `dd71dbc5…2f91` and launcher `d85c4ba8…5316`): the answers are the same less the prototype's `Data root:` lines, and on the tip 0 of 29 files under globex's root differ behind acme's 25 commands. File counts are files that hold a word, with the daemons running, not rows.
