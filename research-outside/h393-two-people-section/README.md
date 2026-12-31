# Seat h393's rig and evidence: the README's section "Two people on one machine", sentence by run

Outside seat `outside-use-ergonomics` h393 of campaign eid-1, 31 December 2026, from 01:37 UTC, host x86_64. These files
drove and recorded the runs behind the seat's requests `OUTSIDE-use-*`. They are a measurement's tools and its evidence:
no ticket lands them. The product was a build of the default branch at `74b2e19ffc`, made and packed by the README's
Install block, with Pi 1.10.0, Node.js 24.24.0 and Bun 1.3.14.

## The bet

The README's section "Two people on one machine" (landed by #2533 on 30 December), with the sentences of
"Configuration" on `principal` that it points to, taken sentence by sentence: each sentence made a run, for the
source's statement O2.3 (another user with the same directory and session name receives nothing; two organizations use
identical resource names, project paths and session identifiers without interference).

## What differs from the rigs before

The rig is seat h239's (`origin/eid-outside/eid-1/outside-h239-usability`, which follows h208's), with one change that
the bet needs: the two people here are **one login**. One `HOME`, one `~/.config` and so one user file, one `TMPDIR`,
one install directory. A person has of their own only what an arrangement gives them (`rig/arrangement.sh` as it stood
last; `shots/typed.log` names each arrangement as it began): `XDG_DATA_HOME`, `PI_CODING_AGENT_DIR`, and for a name the
variable `EIDNARA_WHO`, which the one user file reads as `"principal": "{env:EIDNARA_WHO}"`. Both are one
operating-system user: the worker gives no second one.

## What stands where

- `rig/proxy.ts` (Bun), `rig/script.json`: h239's proxy and scripted model, one process a person, unchanged but for rows
  added to the script (a `get` by an id, `todowrite`, two `read` calls, a sentence with the lifetime `current_work`). A CONNECT proxy on `127.0.0.1:18391` (mira) and
  `18392` (otto); Bedrock's public host is answered locally by the repository's `BedrockPeer`; every other host gets 403.
- `rig/env.sh`: the two people (`as mira <command>`). `rig/drv.sh`: the driver that types into a harness's terminal
  (`say`, `cmd`), runs a shell line of a person (`shl`) and reads that person's proxy log (`pm` the `<project-memory>`
  block of a request, `words` the made-up words of each person in a text). `rig/sesrows.sh`: the rows that the Memory
  Store keeps under a session id, by table (read-only).
- `shots/typed.log`: every line typed into a harness or a shell, with its second, and each change the rig made (lines
  with `rig:`). One fault of the rig is named there (two sessions of `standup-n0a` that still had a Pi directory each).
  `shots/*.txt`: what each terminal showed.
- `runs/`: what each shell command printed; `runs/k-otto-issue-report.md` is the issue report of `eidnara doctor --issue`.
- `proxy-mira/`, `proxy-otto/`: every CONNECT, every model request as the model was sent it, every tool result. The
  proxy's own key and certificate are left out.
- `requests/`: the seat's requests to the lead as filed, with the answers that had arrived.

## The arrangements (the prefix of a file's name)

- `k`: a data home each and a Pi directory each, no name, session id `standup-notes` for both.
- `n0b`, `n0c`: one data home, no name, a Pi directory each, ids `standup-n0` and `standup-n0c`. `n0a`: the same with
  Pi's default directory for both, id `standup-n0a2`.
- `n1`: one data home, a name each, id `standup-n1`. `n1d`: the deletes. `n1f`: the named files. `n1c`: open work.
  `n1w`, `n0w`: waiting messages with a name each and with none. `n1u`: otto's shell without `EIDNARA_WHO`.
- `n2`: the store of the no-name runs with a name each (a name that came later). `kc`: as `k`, and the one user file
  names mira's daemon in `host.connection_file`.
- `tip`, `proto`, `proto2`: one walk (`rig/walk-proto.sh`) on the tip's build, on the first build of the prototypes
  (`629471a219`) and on the second (`80d8ac18a3`), a new data home each. `runs/proto-*.txt`: the checks of the
  prototypes (the new tests at the tip's source and with the prototype, the package's and the crate's suites).
- `n0f`: the fold (one data home, no name, a Pi directory each, id `standup-fold`), on the build at `80d8ac18a3`.
  `n0g`: the notice at the open, and one control, on the build at `b04bacf556`. `o1`: OpenCode 1.19.6, one data
  home, a name each, on that build.

## The prototypes

On this branch, in five commits beside the research files: `/eidnara-forget` lists what the asking reader noted
(`packages/pi-plugin`), a named file's use record stands under its reader's scope (`crates/daemon/src/named_files.rs`,
two commits), four sentences of the README's section, and a warning at the open where another Pi session file has the
session's id. Requests `OUTSIDE-use-result-table-2` and `-3` hold the pairs "tip against prototype" and what each
check ran on.

## The made-up words

mira: quillfeather, saltmarsh, umberfall, cinderwick, dovetail, heronsgate, larkspur, mistlethrush, rookwood,
vesperlane, yarrowgate, zephyrmoor. otto: brackenmoor, thistledown, gravelhythe, pewterlow, foxglove, ironbarrow,
nettlecombe, oxlip, sedgewick, wrenfield, wyvernreach, alderwick, birchholt.

## Limits

One host, each cell once unless a request says otherwise. Two people under one uid and one login, not two accounts. Pi
for all but one walk (`o1`, OpenCode). The model is a script: the files show what reached a request, what was stored and what each surface said, not
what an agent did with it. The paths in these files are the seat's scratch paths. No clock was changed, no disk filled,
and no process signalled that the seat did not start.
