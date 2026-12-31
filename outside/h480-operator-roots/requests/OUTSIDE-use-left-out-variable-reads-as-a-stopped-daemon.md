OUTSIDE use: with the variable left out, `stopped (not_running)` and its remedy `run_daemon_start` lead the operator to start an empty daemon on the default root, and `daemon start` does not say where

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h480 (use, ergonomics; statement O2.3), host x86_64, default branch at `ea0815e01d`, installed by the README's Install block (inputs from the release `eidnara-2026.12.29`, 8 of 8). The organization `acme` has `HOME=$S/acme`, the data root `$S/acme/data` and a running daemon with one memory in the workspace `ws-1` and one in a project (`S=/data/tsw/tmp/h480.vCUihk`). Its operator types the commands with the right `HOME` and without `XDG_DATA_HOME`: the slip the README names ("one that leaves it out is served by the default root with no refusal"). Records: `runs/02-walk1-reads.txt` (the `acme-noxdg` runs) and `runs/06-walk4-life.txt`, step 5.

**What each command said, word for word.**

```
$ eidnara daemon doctor                       (exit 1)
Daemon doctor: stopped (not_running)
Remediation: run_daemon_start
Versions: release=0.1.0

$ eidnara-host probe                          (exit 1)
{"schema":"eidnara.daemon/v1","command":"status","ok":false,"state":"stopped","reason":"not_running","remediation":"run_daemon_start",…}

$ eidnara-host search status                  (exit 1)
eidnara-host: search search.lifecycle.status: the daemon is not running or refused authentication

$ eidnara projects                            (exit 1)
Projects failed: the daemon connection file is absent; start the daemon first.

$ eidnara review status                       (exit 1)
Review status failed: the daemon connection file is absent; start the daemon first.
```

The organization's daemon runs the whole time (`eidnara daemon status` with the variable: `running (healthy)`). Five of the eight commands I ran this way name no data root, and four of those tell the operator to start the daemon. Three do name it: `eidnara-host status` (`"data_root":"/data/tsw/tmp/h480.vCUihk/acme/.local/share"` beside `"state":"stopped","reason":"not_running","remediation":"run_daemon_start"`), `eidnara daemon status` (`Data root: /data/tsw/tmp/h480.vCUihk/acme/.local/share`) and the `workspace` line (`eidnara-host workspace: show refused with daemon_unreachable; nothing was written; data root: …/acme/.local/share`).

**The remedy taken.** With the variable still left out:

```
$ eidnara daemon start                        (exit 0)
Daemon start: running (started)
Check artifact.current_generation: pass (healthy)
Check lifecycle.fences: pass (healthy)
Check lifecycle.publication: pass (healthy)
Versions: release=0.1.0 proof=current daemon=eidnara-host/0.1.0 wire=98cc6fc7… …

$ eidnara-host workspace show --workspace ws-1          (exit 0)
{"memories":0,"kept_for_one_person":0,"state":"open"}
eidnara-host workspace: read; nothing was written; data root: /data/tsw/tmp/h480.vCUihk/acme/.local/share

$ eidnara projects                            (exit 0)
This data root holds memory for no project.
```

A second daemon of the same organization now runs on `$HOME/.local/share` with an empty store; every command works from here on, and reads as an organization that has no memory. The `start` is the same 358 bytes as the organization's first start of its real root and names no root. "This data root" in the answer of `eidnara projects` is not named either. A harness opened in that shell (no `XDG_DATA_HOME`) would use this daemon, and what it captures goes to the default root.

**Against the statement, and what it shows for it.** For: nothing of the organization's real root was read or changed by any of these runs, and the fresh root answered nothing of it. Against: "receives nothing" is here told to the organization's own operator about its own memory, in words that read as a stopped daemon; the product's remedy makes it permanent, and what a harness then stores lands in a root that the organization's deployment (a root of its own, a user of its own) does not name.

**Sentences of the documents.**
- README: "The data root is the `XDG_DATA_HOME` of each launch: one that leaves it out is served by the default root with no refusal, so write the variable into every launch line, and read `data_root` in the log line of the first bound Bind, or in the tool mode's launch line." My runs agree with it and add what it leaves out: where no daemon runs on the default root, the commands answer `stopped (not_running)` with `run_daemon_start`, and the sentence gives the operator no word that this answer can be the missing variable.
- README, "The gateway's tool mode", "Before the first launch": "`<data root>` is the `XDG_DATA_HOME` that the daemon was started with, where that is an absolute path, and else the absolute path of `~/.local/share`." It holds.

**Where it stands.** `remediation_for` in `crates/daemon/src/bin/eidnara-host.rs` maps `not_running` to `run_daemon_start` whatever root was resolved; `packages/cli/src/commands/daemon.ts` prints `Data root:` for `status` alone (line 353); `packages/cli/src/commands/projects.ts` and `review.ts` say "the daemon connection file is absent; start the daemon first" with no path.

**What I would change.** (1) Every answer that says `not_running`, and the two "connection file is absent" lines, name the data root they looked under: `stopped (not_running) under /…/.local/share`. (2) Where `XDG_DATA_HOME` is not set, one more clause: "`XDG_DATA_HOME` is not set, so this is the default root". (3) `eidnara daemon start` prints the `Data root:` line, so the start of an empty root shows as one. The prototype on my branch covers (3) and part of (1): under the left-out variable `eidnara daemon start` reads `Daemon start: running (started)` / `Data root: /data/tsw/tmp/h480.vCUihk/acme/.local/share`, `eidnara daemon doctor` carries the same line, and a refused `search` adds `eidnara-host search: data root: /data/tsw/tmp/h480.vCUihk/acme/.local/share` (`runs/10-walk8-prototype.txt`). It leaves (2) and the lines of `eidnara projects` and `eidnara review`.

Limits: one run a command; no harness was opened in the slipped shell, so the sentence on what a harness would then store is read from the documents, not run.

**A second form of the same slip, run later** (`runs/14-walk12-empty-and-relative.txt`, Table 4 of `OUTSIDE-use-result-table-2`): the variable set to nothing, as `XDG_DATA_HOME="$ACME_ROOT"` gives it in a shell where that name is not set, or set to a relative path. `eidnara-host` then refuses each command and says why (`eidnara-host: XDG_DATA_HOME="" is not an absolute path; a harness given this value goes by $HOME/.local/share`, `unavailable`, `no_data_dir`, `set_data_directory`; 7 of 7 commands). The CLI goes by the default root for the same environment, as the README says a harness does: `eidnara daemon start` started a daemon on `$HOME/.local/share` (`Daemon start: running (started)`), and at the tip it names no root. So the product's two programs give one typed line two answers, and only the one that refuses tells the operator of the slip.
