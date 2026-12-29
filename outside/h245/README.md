# Outside seat h245 (use, usability), campaign eid-1: the rig and the records of the walk

This directory stands on the seat's own branch and is no part of any tree that lands. It holds what the seat's requests
(`OUTSIDE-use-*.md`, copied under `requests/`) cite. It changes no code of the product, opens no pull request and is no
test of the repository.

The bet (the lead's, of 06:29 UTC on 29 December 2026, taken 07:44 UTC): the same ten things in two houses. One person,
one project, made-up text, on a release build of `origin/main` at `012d425fa`, built and installed by the README's
Install block alone: once in Pi 1.12.0 as the native host, once in Claude Code 2.1.358 as the harness that can call
tools and nothing else, with the tool mode registered by the README's section "The gateway's tool mode" word for word.
Host x86_64, Node.js 24.24.0, Bun 1.3.14. Walked from 07:39 to 08:50 UTC, and the ten things once more on a fresh data
root from 08:57 to 09:00 UTC (`rig/walk2.sh`; runs named `w2pi-…` and `w2cc-…`, records under `out/w2/`).

## What is here

- `rig/peer.ts`: the scripted model, after seat h229's (which is after h225's). It answers Amazon Bedrock's
  `converse-stream` under Bedrock's host name behind a CONNECT proxy (Pi and the daemon), and, new here, Anthropic's
  Messages API in plain HTTP on the next port (Claude Code, by `ANTHROPIC_BASE_URL`). No provider, keys of no account.
  Every request is written whole to one file a run. A question gets the house's search tool; a typed line
  `CALL <tool> <json>` gets that call; a tool's answer is read back as `TOOL SAID: …`; where Claude Code defers a tool,
  the script calls `ToolSearch` for it first; an extraction request gets each plain sentence on three made-up topics.
- `rig/lib.ts`, `rig/tty.ts`: h229's (a Pi session over `pi --mode rpc`, the pseudo terminal for `eidnara setup`), with
  the paths of this seat. `rig/pi-run.ts`: one Pi session typed line by line. `rig/cc-run.sh`: one headless run of Claude
  Code by the README's command line. `rig/cc-open.ts`: one open run of Claude Code across acts of the person's shell.
  `rig/plain.sh`, `rig/plain2.sh`: a plain client of the tool mode, for what the server sends before a harness chooses.
  `rig/person-env.sh`, `rig/claude-env.sh`: the person's shell in each house. `rig/build.sh`: the README's Install block
  with the time of each step; `rig/steps-setup.json`: the keys typed at `eidnara setup --harness pi`.
- `out/`: what each surface printed. `out/pi/<run>.jsonl` and `.summary.json`: each Pi session; `out/pi-*.txt`: the same
  in short; `out/cc/<run>.out`: what each run of Claude Code printed; `out/plain-*.txt`: the plain client;
  `out/setup-*.txt`, `out/doctor-pi-off.txt`, `out/daemon-*.txt`: the product's commands; `out/cc-system-prompt.txt`:
  the system text Claude Code sent; `out/claude-mcp-logs/`: two of the files in which Claude Code keeps the server's
  standard error; `out/build.log`: the build.
- `peer-logs.tar.gz`: every request the scripted model was sent, `logs/<run>.jsonl`; the requests cite these files as
  `peer-a/logs/<run>.jsonl`. Runs named `pi-NN-…` and `cc-NN-…` follow the ten things in order; 11 and up are the
  checks beside them; `w2…` is the second walk.
- `requests/`: the seat's requests to the lead as filed.

## What it is not

No benchmark, no prototype and no change to the product. The paths in the rig are those of the seat's scratch directory.
The rig starts a daemon under a data root of its own and uses no login, no provider and no key. The model is a script:
the records show what each harness and the product send a model and print for a person, and not what a real model does.
