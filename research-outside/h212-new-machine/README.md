# Seat h212's rig and evidence: "I got a new machine. How do I take what it knows with me?"

Outside seat `outside-use-ergonomics` h212 of campaign eid-1, 28 December 2026, 19:30 to about 21:40 UTC. These files
drove and recorded the runs behind the seat's requests `OUTSIDE-use-*`. They are a measurement's tools and its
evidence: no ticket lands them, and they change no code of the product. The product was a build of the default branch
at `7622ca9cf`, made and packed by the README's Install steps, with Pi 1.10.0, Node.js 24.24.0 and Bun 1.3.14 on
x86_64 Linux. This branch is cut from the seat's checkout (`ec3143933`) for the seat's files alone.

## What stands where

- `rig/proxy.ts` (Bun): the proxy and scripted model, one process a machine. It is seat h208's file as it stands on
  `origin/eid-outside/eid-1/outside-h208-ergonomics` (which follows h206's, h198's and h185's), run with this seat's
  ports, directories and script: a CONNECT proxy on `127.0.0.1:18291` (the old machine) and `18292` (the new one);
  Bedrock's public host is answered locally by the repository's `BedrockPeer`; every other host gets 403.
- `rig/gen.ts` (Bun): this seat's generator of the made-up text: the script of the scripted model (`rig/gen/script.json`,
  and `script-capture-fails.json`, under which capture gets no JSON so that messages wait) and the typed lines of the
  five projects (`rig/gen/turnsA-*.txt`, 34 lines a project; `turnsB-*.txt`, the two that wait).
- `rig/env.sh`: the two machines (`as mara <command>` on the old one, `as mkessler <command>` on the new one): `env -i`
  with a `HOME`, data home, configuration home, Pi directory and temp dir of their own, the repository's fixture key for
  Bedrock, the proxy variables, a tmux server on a socket of their own, a git configuration of their own.
- `rig/drv.sh`, `rig/layA.sh`: the driver that types (`say`) or runs a product command (`cmd`) in a harness's terminal,
  runs a shell line of a person (`shl`), waits for the request in that machine's proxy log and prints the
  `<project-memory>` block of a request (`block <who> N`).
- `runs/`: what each surface said, numbered by task: `0x` the old machine before the move; `1x` install and task 1;
  `2x` to `9x` tasks 2 to 9; `10x` to `12x` the variants (a whole copy of the root, a copy from a running daemon, the
  carried sessions, `drop-waiting all`); `13x` to `14x` the fork behind a stale mark, a correction and a rejection, across
  two machines and on one; `15x` the evening with capture off; `16x` the same evening in OpenCode; `17x` the fork in one folder; `18x` the carried user file with `host.connection_file`; `19x` step 4 with a plain `mkdir`.
- `shots/`: what each terminal showed (tmux captures), and `typed.log`, every typed line with its time and each change
  the rig made between cells (lines that begin `rig:`).
- `proxy-mara/`, `proxy-mkessler/`: `connects.jsonl` (every CONNECT with its verdict), `model-requests.digest.jsonl`
  (every request, cut), `tool-results.jsonl` (each tool result a harness sent back).
- `requests/`: the seat's requests to the lead as filed: the bet, seven findings, the table in two parts, the result.

## The two machines

Old: home `.../m1/home/mara`, five clones of made-up repositories under `~/work` (`tidewatch`, `ledgerbook`,
`quillpress`, `harborlight`, `saltmarsh`), 30 rules each with two corrections, one rejected approach and one note, two
waiting messages a project, `source_capture.enabled` on while `harborlight` was worked. New: home
`.../m2/home/mkessler`, clones under `~/src` (one renamed, `saltmarsh` not cloned, `saltmarsh2` in its place), the
product installed by the README, the old home's `.local`, `.config`, `.pi` and `work` as a directory beside it. While
one machine was walked the other's home was renamed away; `typed.log` says when.

## Limits

One run on one host, each cell once; Pi for every cell of the nine tasks, OpenCode 1.19.6 for one cell (`runs/16x`). The model is a script: the files show what
reached a request, what was stored and what each surface said, not what an agent did with it. Both machines are one
operating-system user. No clock was changed. The paths in these files are the seat's scratch paths.
