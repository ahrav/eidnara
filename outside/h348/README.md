# Outside seat h348 (use, usability): the list that cannot be read

The rig and the records of one walk for the source's statement O3.3: a person's own file, or its list
`retention.transient_tools`, is left in 45 ways in which it is not read or not read as written, in Pi and in OpenCode,
and in eight situations around the file (two configuration directories, a file that breaks or is repaired under an open
session, two faulty configuration homes, a linked file, a project's file). Each time a made-up word that a tool printed
is looked for in every file under the data root, the words of every surface are taken down, and the file is repaired by
the words shown. This directory is evidence of an outside seat and lands nowhere. The two commits below it on this
branch are a test and a prototype for one finding (a list that stands twice).

## What was run

- The product: origin/main `3f3e86067` (30 December 2026), built and installed as the README's Install block says
  (`rig/build.sh`, then `npm install` of the five tarballs in a directory of its own); for the prototype's rows, this
  branch's head installed by the README's update steps.
- Host: x86_64 Linux, 96 cores. Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14.
- The model: `rig/peer.ts`, the scripted Bedrock peer of seat h276 (`eid-outside/eid-1/outside-h276-usability`), which
  answers a line `CALL <tool> <json>` with that tool call. No request left the machine.
- One person a harness and a second one for the situations: `rig/penv.sh`, `oenv.sh` (Pi, OpenCode) and `qenv.sh`,
  `renv.sh`, each with its own home, configuration directory, data root and temporary directory.

## How a row is made

`rig/ways.sh break p|o WAY` leaves the person's file in one way (each way is one line there); `rig/walk.sh p|o WAY
[cold|proto]` breaks the file, starts the harness once (`rig/probe.sh`: a shell line that prints a word through `rev`,
a read of a file that holds a second word), asks the doctor, repairs the file and starts the harness again, and writes
`run/<p|o>-<prefix><way>.row`; `rig/series.sh` runs a list of ways. The situations are the functions in `rig/*.fn`
over `rig/steps.sh` and `rig/cfg.sh`. The scripts hold the scratch directory's path of this run at their heads;
`oc-drive.ts` stood in `packages/e2e-tests/h348/` of the build tree so that it finds the OpenCode SDK.

## The records

- `run/p-<way>.row`, `o-<way>.row`: a warm start; `p-c<way>.row`, `o-c<way>.row`: the daemon stopped first;
  `p-x<way>.row`, `o-x<way>.row`: the prototype.
- `run/q-*.record`, `r-*.record`: the situations (w17 two directories, mid a session that is open, home, w40 a link,
  w41 a project's file, w08d two blocks).
- `run/*-tui*.txt`: the real terminals inside tmux, one screen every two seconds; `run/q-fold.record`: three folds of
  Pi sessions and the call lines that the summarizer was sent.
- `run/sessions.tar.xz`: every session's output, scan and status; `doctors.tar.xz`, `dlogs.tar.xz`: the doctor's
  output and the daemon log's lines of each row.
- `run/proto-*`: the prototype's test runs (`proto-rust-tip.log` is the failing run on `3f3e86067`).
- `requests/`: the bet, the findings, the two parts of the table and the result note as they stood at the seat's end.
