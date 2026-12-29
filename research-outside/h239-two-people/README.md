# Seat h239's rig and evidence: two people, one machine, the same names

Outside seat `outside-use-usability` h239 of campaign eid-1, 29 December 2026, 05:52 to 07:35 UTC, host x86_64.
These files drove and recorded the runs behind the seat's requests `OUTSIDE-use-*`. They are a measurement's tools and
its evidence: no ticket lands them, and they change no code of the product. The product was a build of the default
branch at `823552134`, made and packed by the README's Install block, with Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0
and Bun 1.3.14. This branch is cut from where the seat's checkout stood (`ec3143933`) for the seat's files alone.

## The bet

The lead's offered bet, taken as offered: two people on one machine who happen to use the same directory names,
project names and session names, walked in three arrangements (a data root each; one data root for both; one project
directory that both write), each stating rules, correcting, listing, searching and erasing, then looking for the
other's words on every surface a person has.

## What stands where

- `rig/proxy.ts` (Bun): the proxy and scripted model, one process a person. It is seat h208's file
  (`origin/eid-outside/eid-1/outside-h208-ergonomics`, which follows h206's, h198's and h185's) with three additions of
  this seat: the script's `inputTokens`, a typed `FILL <kB> <word>` answered with that much prose, and a summarizer
  answer of one short segment for every five presented lines (for the fold runs). A CONNECT proxy on `127.0.0.1:18391`
  (mira) and `18392` (otto); Bedrock's public host is answered locally by the repository's `BedrockPeer`; every other
  host gets 403. `rig/script.json`: the sentences capture quotes, with the rule each correction replaces, and the rows
  that have the scripted model call a tool of the product.
- `rig/env.sh`: the two people (`as mira <command>`): `env -i` with a home, a configuration home, a Pi directory, an
  install and a temp directory of their own, the repository's fixture key for Bedrock, the proxy variables, a tmux
  server each. `rig/arrangement.sh` says which data home each person has (as it stood last). **Both people are one
  operating-system user**: the worker gave no second one (`sudo -n true`: "The \"no new privileges\" flag is set";
  `unshare -U true`: "No space left on device").
- `rig/drv.sh`: the driver that types into a harness's terminal (`say`, `cmd`, `ocmd`), runs a shell line of a person
  (`shl`), and reads that person's proxy log (`pm` the `<project-memory>` block of a request, `words` the made-up words
  of each person in a text). `rig/walk-pi.sh`, `walk-oc.sh`: one person's walk in one arrangement. `rig/look-pi.sh`,
  `look-oc.sh`: one person's look for the other's words. `rig/named.sh`: two rules under a `principal`. `rig/scan.sh`:
  both people's made-up words in the files an account holds, with modes.
- `shots/typed.log`: every line typed into a harness or a shell, with its second, and each change the rig made (lines
  with `rig:`). Two faults of the rig at 06:12 to 06:16 are named there; what they typed is void. Times inside a
  `rig:` note are the seat's words; the stamp at a line's start is the clock's. `shots/*.txt`: what each terminal showed.
- `runs/`: what each shell command printed, each walk's and look's record (`<arrangement>-<person>-pi.txt`,
  `-look-pi.txt`, `-oc.txt`, `-look-oc.txt`), the scans (`-scan.txt`), `modes.txt`, `fold-store-and-log.txt`.
- `proxy-mira/`, `proxy-otto/`: `connects.jsonl` (every CONNECT with its verdict), `model-requests.digest.jsonl` (every
  model request, cut: sequence number, time, kind, sizes, the headings of the summarized history, the lines of its
  `<project-memory>` block, the last user text cut at 300 bytes, the answer cut at 200), `tool-results.jsonl`.
- `requests/`: the seat's requests to the lead as filed, with the lead's answers that had arrived.

## The arrangements (the prefix of a file's name)

- `a1`: a data root each, a folder each (`~/work/harbor`), Pi session id `standup-notes`.
- `a2`: one data root (`$S/sd`), a folder each, session id `standup-a2`; `a2-*-wait*`, `a2-otto-drop-all*`: the
  waiting messages; `a2-*-note-*`: a note each; `a2x-*`: an id of the other folder.
- `a3`: one folder (`$S/shared/harbor`), a data root each. `a3b`: that folder and one data root; `a3b-*-cross-*`,
  `a3bx-*`: one person's correction and erase of the other's rules; `a3b-restart-*`: the status's advice.
- `a3c`: as `a3b` with a `principal` each; `a3c-sid-*`: the same session id under two names; `a3c-otto-delete-memory*`.
- `a3d`: otto's harness under git's test switch `GIT_TEST_ASSUME_DIFFERENT_OWNER=1`. `cf-*`: `host.connection_file`.
- `moff-*`: mira's user file turns memory off. `fold-*`, `fold2-*`, `fold3-*`, `fold4-*`, `fold5-*`: the fold runs. `a3c-oc-*`: OpenCode under names.

## The made-up words

mira: quillfeather, saltmarsh, umberfall, cinderwick, dovetail, heronsgate, larkspur, mistlethrush, rookwood,
vesperlane, yarrowgate, zephyrmoor. otto: brackenmoor, thistledown, gravelhythe, pewterlow, foxglove, ironbarrow,
nettlecombe, oxlip, sedgewick, wrenfield, wyvernreach, alderwick, birchholt. The fold runs: ashgrove to jedburgh (mira).

## Limits

One run on one host, each cell once. Two homes under one uid, not two accounts. The model is a script: the files show
what reached a request, what was stored and what each surface said, not what an agent did with it. The install is the
standard one, so every search ran by the plugin's scan. The paths in these files are the seat's scratch paths. No
clock was changed, no disk filled, and no process signalled that the seat did not start.
