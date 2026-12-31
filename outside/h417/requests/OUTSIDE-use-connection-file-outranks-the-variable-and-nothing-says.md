OUTSIDE use: on a login whose user file names a daemon with `host.connection_file`, the second organization's `XDG_DATA_HOME` on a Pi launch line changes nothing, and no surface says so: the first's rule is in its block, its own rule is stored under the first's root, and `eidnara daemon status` reads "stopped" for the root on the line

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h417 (use, usability; O2.7), host x86_64, the default branch at `0674f79024`, installed by the README's Install block, Pi 1.12.0 behind a scripted model (the rig of seat h339 with this seat's paths), one login.

**What the documents tell the operator.** README, behind the isolation target: "The data root is the `XDG_DATA_HOME` of each launch … so write the variable into every launch line, and read `data_root` in the log line of the first bound Bind, or in the tool mode's launch line" and "What keeps two organizations apart is a data root each". Elsewhere, under Configuration: "A file with `host.connection_file` goes by the daemon that is named there, whatever the data home: name another daemon in it." The two stand 1,050 lines apart (lines 775 and 1825 of the README at this commit), and the first has no word of the second.

**The story walked.** A login had one organization, acme, and its user file names acme's daemon (`"host": {"connection_file": "$S/pa-w4/eidnara/run/connection.json"}`), as a person sets it who starts the daemon by hand. A second organization, globex, is added as the organization paragraph says: a data root of its own on every launch line. One folder for both, since the two chose the same path. `bun rig/pi-walk4.ts w4`, record `runs/pi-w4.log`:

```
# the login's user file: "host": {"connection_file": "$S/pa-w4/eidnara/run/connection.json"}
$ XDG_DATA_HOME=$S/pa-w4 eidnara daemon start
Daemon start: running (started)
# 1. acme: XDG_DATA_HOME=$S/pa-w4 pi, types its rule
  captured: true; acme's root: {"memories":1,"kept_for_one_person":0,"state":"open","root":"$S/w/w4/app"} | … data root: $S/pa-w4
# 2. globex: XDG_DATA_HOME=$S/pb-w4 pi   (a new session, the same folder)
  <project-memory> of its first request: 497 bytes; acme's rule zq417a4: true
  told by the product: ["[setStatus] eidnara: 0 (0%)","[notify] For its model calls, Eidnara's daemon runs Pi 1.10.0, 1.11.0 or 1.12.0 under Node.js 24.24.0 alone and has no copy, so it cannot fold history or sort memories for this session. Take `host.connection_file` out of your settings, so that Pi starts its own daemon. Then start again. Or let Pi compact by itself: set `compaction.enabled` to `false` in eidnara.jsonc, and start again.","[setStatus] eidnara: 0 (0%) · on","[setStatus] eidnara: 20 (0%) · on"]
  /eidnara-status: 25 lines; hold $S/pb-w4: 0; hold $S/pa-w4: 0
  typed globex's rule; captured: true
  acme's root:   {"memories":2,"kept_for_one_person":0,"state":"open","root":"$S/w/w4/app"} | … data root: $S/pa-w4
  globex's root: eidnara-host workspace: show refused with daemon_unreachable; nothing was written; data root: $S/pb-w4
$ XDG_DATA_HOME=$S/pb-w4 eidnara daemon status
Daemon status: stopped (not_running)
Data root: $S/pb-w4
Remediation: run_daemon_start
Versions: release=0.1.0
$ XDG_DATA_HOME=$S/pb-w4 eidnara doctor --harness pi   (lines that hold a root's path, a connection file or the word daemon)
    | ●  INFO Your host.connection_file names a daemon. No session brings that one the files of this Pi or its Node.js, so doctor did not look at them
    | ●  INFO Last plugin log line: [2026-12-31T08:14:42.445Z] fact connection_let_go {"how":"release"}
    | ●  INFO Daemon storage is not checked for an explicit connection (host.connection_file).
```

**The counts.** Of acme's 1 rule: 1 in the block of globex's first request, as `User stated:`. Of globex's 1 typed rule: 1 stored under acme's root (1 memory before, 2 behind), 0 under its own, where no daemon ever ran. Lines that name the root that served globex's session: 0 of 25 in `/eidnara-status` (`runs/pi-w4-status-b.txt`), 0 in the session's notices, 0 in `eidnara doctor --harness pi`. The one command that the README's later sections give for reading a root back, `eidnara daemon status` with the launch's variables, names globex's root and reads `stopped (not_running)` with the remediation `run_daemon_start`, while the session of the same variables has memory, acme's.

The one notice that names `host.connection_file` in the session is about another matter (the daemon has no copy of the harness for its model calls) and came because acme's daemon was started by hand; under a daemon that a harness started first it would not come.

**Which sentence a run parts from.** README: "The data root is the `XDG_DATA_HOME` of each launch". For a Pi launch on such a login it is not: the root is that of the daemon the user file names. The sentence holds for a gateway ("A gateway binds only through the publication of its own data root", the contract's Deployment section), which is the launch its paragraph begins with; the paragraph's "every launch line" reads wider than that. The same paragraph's "What keeps two organizations apart is a data root each" was done to the letter on this login and kept nothing apart in Pi.

**Where it stands.** The plugin's connection goes by the user file's `host.connection_file` ahead of the data home (`packages/opencode-plugin/src/shared/host-lifecycle/`, the explicit connection; README, Configuration); the commands of `eidnara daemon` go by the data home alone (README, the update steps: "`eidnara daemon stop` does not go by that file"). The status dialog of Pi (`packages/pi-plugin/src`, `/eidnara-status`) prints the project's path and the count of its memories and neither the data root nor that the connection is an explicit one.

**What I would change.** (a) Have `/eidnara-status`, in Pi and OpenCode, print one line with the data root of the daemon that serves the session, and where the connection comes from the user file, that it does and from which file: the daemon knows its root (the gateway's bound Bind already logs `data_root`). (b) Have `eidnara daemon status` say, where the user file of its environment sets `host.connection_file`, that the harness's sessions go by that file and not by the root it prints. (c) In the README's organization paragraph, one clause: "and no `host.connection_file` in the user file that names one daemon for both", as the section "Two people on one machine" has it for people.

**Limits.** One host, one build, one run, Pi alone. A scripted capture model. The user file was written by the seat; `eidnara setup` writes no `host.connection_file`. With a login each (which this host cannot give) each organization has its own user file, and the case does not arise unless the second copies the first's.
