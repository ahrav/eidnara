# Outside seat h374 (explore, system), campaign eid-1: the hook program, the rig and the records

This directory stands on the seat's own branch, `eid-outside/eid-1/outside-h374-system`, and is no part of any tree that
lands. It holds what the seat's requests (`OUTSIDE-explore-*.md`, copied under `requests/`) cite. It opens no pull
request, is no test of the repository and changes no file of the product.

The bet (taken 21:43 UTC on 30 December 2026, for the source's statement O5.2): the hooks of the README's third harness,
Claude Code 2.1.358, as the host's own line for automatic capture and for context selection, with no plugin, no capture
tool and no change of the product. Host x86_64, default branch read at `225fe36e0c`; the product that ran is the head of
the open branch `eid/eid-1/2167-gateway-serves-capture` (`cd8a1ac191`), built and installed by the README's Install
block; Node.js 24.24.0, Bun 1.3.14, Claude Code 2.1.358 from npm.

## What is here

- `rig/hook.ts`: the hook program. Claude Code starts it for each hook event that the user's settings name and writes
  the event on its standard input. At `UserPromptSubmit` it hands the typed text in as a part of `by: user` through the
  contract's `capture` (`H374_CAPTURE=1`) and prints the records that a Find for the typed text returns
  (`H374_SELECT=1`); at `Stop` it asks for the leased work and runs it on the harness's own model (`H374_WORK=stop`).
  Its head names the switches and the hook's own must-nots.
- `rig/gw.ts`: the line client that the hook and the plain probe share: it starts `eidnara-host gateway`, binds and
  sends one request a line.
- `rig/settings-hooks.json`: the registration, the user's `~/.claude/settings.json` in the rig's HOME.
- `rig/peer.ts`: the scripted model behind Anthropic's Messages API in plain HTTP on this host alone, after seat h352's.
  No provider, keys of no account. Leased work of a capture is answered by one fixed rule: each sentence of a source
  message that holds a word `h374…` is one memory, quoted whole, with `speaker: user` for a source of role `user`.
- `rig/plain.ts`: a plain probe over the contract's lines (offer, work, result, find, read, all).
- `rig/cc-run.sh`, `rig/cc-register.sh`, `rig/show.sh`: one headless run of Claude Code, the README's registration of
  the tool mode, and what one cell left (the hook's lines, the model's calls by caller, a Find and its Reads).
- `rig/time-series.sh`, `rig/stats.sh`: the wall time of one headless run under seven arms, and its medians.
- `rig/fill.sh`: rules typed one a run with the capture hook on.
- `rig/build-rest.sh`, `rig/install.sh`, `rig/env.sh`, `rig/claude-env.sh`: the README's Install block and the shells,
  after seat h352's.
- `records/hooklog/<cell>.jsonl`: one line for each hook event of a cell: the event whole as the hook was handed it,
  its byte count and SHA-256, what the hook bound, offered and selected, each piece of leased work with its prompt, the
  output and the harness's accounting of the run. `fill-300.jsonl.gz` is the same for the 300 runs of the cost curve.
- `records/cc/`: what each run printed. `records/time-1.tsv`: the timing table. `records/table-reads.txt`: what a Read
  answers for each cell's marked word. `records/leased-system.txt`: the system prompt of a leased piece (11,043 bytes).
- `records/peer-logs-cited.tar.gz`: every request the scripted model was sent in the cells that the requests cite,
  whole. `records/peer-bulk-nobody.jsonl.gz`: the calls of the fill and timing cells without their bodies.
- `records/broken/`: a run under a hook program that did not parse, and a run while the scripted model was down.
  `records/runaway/`: the first subagent cell, in which the seat's own script answered each task notification with the
  same call (371 submits in one session, 370 of them written by the harness); it is cited for what the hook is handed.
- `requests/`: the seat's requests to the lead as filed.

## What it is not

No benchmark of the repository and no change for a pull request. The paths in the rig are those of the seat's scratch
directory. The rig starts a daemon under a data root of its own and uses no login, no provider and no key. The model is
a script: the records show what the harness, the hook and the product hand each other, and nothing of what a real model
judges. The scripted extractor names the user as the speaker of every marked sentence of a user's part, so a record
that reads `User stated:` shows what the product's own guards let through, not what an extractor would decide.
