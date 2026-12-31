OUTSIDE use: `eidnara projects` names no data root: under another data home it says "start the daemon first", and its list reads alike for every data home

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h422 (use, ergonomics; statement O5.1). Build of the default branch at `4a6ff1b9eb`, host x86_64, 31 December 2026. `eidnara` is `packages/cli/dist/index.js` under Node 24.24.0, run from a shell whose environment holds `PATH`, `HOME` and `XDG_DATA_HOME` alone. Records: `phase-e-down.txt`, `phase-e-status.txt`, `phase-e-root.txt`, `phase-e-usage.txt`.

**What I saw.** The README's one instruction for this command's reach is: "It asks the daemon of the shell's own data home: for a harness that has another `XDG_DATA_HOME`, set the same one". A person who has not done that gets one of two things, and neither names a data root:

1. Where no daemon runs under the shell's data home, the refusal is "Projects failed: the daemon connection file is absent; start the daemon first." It names neither the data root that was asked nor the file, and its advice is the wrong act for this person: it sends them to start a daemon on the shell's data home, where none of their projects is. A daemon on a data root that holds nothing answers "This data root holds memory for no project." with status 0 (my run on a fresh root, `phase-c-pi.txt`, its first cell); I did not run the managed `eidnara daemon start` itself, which needs an installed payload.
2. Where a daemon does run under the shell's data home, the list is printed with status 0 and no line says of which data root it is. The JSON has `kind`, `projects` and `more`, and no root either.

`eidnara daemon status` prints `Data root: <path>` in both cases, and the lines of `eidnara-host workspace` and of the gateway's log end in `data root: <path>`; this command is the one that leaves it out.

**The run.**

```
## E10 a data home where no daemon ever ran
$ XDG_DATA_HOME=/data/tsw/tmp/h422.yRZDYV/none eidnara projects
stderr: Projects failed: the daemon connection file is absent; start the daemon first.
status: 1
## E14 a relative XDG_DATA_HOME (d2, which holds a running daemon, from the directory above it)
Projects failed: the daemon connection file is absent; start the daemon first.
[status 1]
## E13 no XDG_DATA_HOME and no HOME
Projects failed: no data directory could be resolved.
[status 1]
## E16 the same data home, the neighbouring command
$ XDG_DATA_HOME=/data/tsw/tmp/h422.yRZDYV/none eidnara daemon status
Daemon status: stopped (not_running)
Data root: /data/tsw/tmp/h422.yRZDYV/none
Remediation: run_daemon_start
## E17 the list of two data roots, as printed
$ XDG_DATA_HOME=.../d3 eidnara projects | head -1
project:002f03b08701a070e2fe2dec4c03e9e52e1a7f4c4ddda612824955b5b59388fe  (no path is kept for it)  memories stored: 1  waiting: none
$ XDG_DATA_HOME=.../d2 eidnara projects | head -1
/data/tsw/tmp/h422.yRZDYV/outer/inner  directory: here  memories stored: 1  waiting: none
$ XDG_DATA_HOME=.../d2 eidnara projects | grep -c -e d2 -e 'data root' -e 'Data root'
0
## E18 --json with the daemon away
status: 1
stdout bytes: 0
stderr: Projects failed: the daemon connection file is absent; start the daemon first.
```

In E14 the relative value is passed over without a word and the command asks `$HOME/.local/share`; the person who typed `XDG_DATA_HOME=d2` is told to start a daemon.

Three smaller things of the same command, each one run:

- `eidnara projects --help` and `-h` print `Usage: eidnara projects [--json]` on standard error and exit 2, as a wrong argument does (`phase-e-usage.txt`). The one sentence that says what the command does stands in `eidnara help` alone.
- In `eidnara help` the entry is a sentence in backquotes inside the two-column table of commands ("`eidnara projects [--json]`: show up to 256 projects of this data root, ..."), the only one of twelve entries of that form, and the block "Usage:" below has no line for it.
- With `--json`, two failures are a JSON object on standard output with status 1 (`{"kind":"incompatible",...}`, `{"kind":"unavailable"}`, by `answerOf` in the source) and every other failure is plain text on standard error with nothing on standard output (E18): a script that reads the output has two forms of failure to take.

**The sentences.** README lines 871 to 873: "It asks the daemon of the shell's own data home: for a harness that has another `XDG_DATA_HOME`, set the same one, and a daemon that `host.connection_file` names is asked only where that daemon has this data home." The run contradicts none of it; the command's own words leave the person who missed it with advice that leads away from it.

**Where it stands.** `packages/cli/src/commands/projects.ts`: `runProjectsCommand` takes the failure's words from `failureText("Projects", error)` and `rootFailureText` of `review.ts`, which name no root, and `listText` begins with the first project's line. `packages/cli/src/commands/daemon.ts` has the `Data root:` line that this command lacks.

**What I would change.** In text mode a first line `Data root: <path>` as `eidnara daemon status` prints it, and in JSON a member `data_root`; and where the connection file is absent: "Projects failed: no daemon runs under the data root <path> (no connection file there). Where your harness has another XDG_DATA_HOME, set the same one; otherwise start the daemon with `eidnara daemon start`." A prototype of these two stands on the seat's branch (the commit is named in the result). `--help` could print the help's sentence on standard output and exit 0.
