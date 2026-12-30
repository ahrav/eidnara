# Outside seat h374 (explore, system), campaign eid-1: the hook program, the rig and the records

This directory stands on the seat's own branch, `eid-outside/eid-1/outside-h374-system`, and is no part of any tree that
lands. It holds what the seat's requests (`OUTSIDE-explore-*.md`, copied under `requests/`) cite. It opens no pull
request, is no test of the repository and changes no file of the product.

The bet (taken 21:43 UTC on 30 December 2026, for the source's statement O5.2): the hooks of the README's third harness,
Claude Code 2.1.358, as the host's own line for automatic capture and for context selection, with no plugin, no capture
tool and no change of the product. Host x86_64, default branch read at `225fe36e0c`. Two builds ran, each built and
installed by the README's Install block: the head of the open branch `eid/eid-1/2167-gateway-serves-capture`
(`cd8a1ac191`), which serves the contract's `capture`, and the default branch's tip. Node.js 24.24.0, Bun 1.3.14,
Claude Code 2.1.358 and Pi 1.12.0 from npm.

## What is here

- `rig/hook.ts`: the hook program. Claude Code starts it for each hook event that the user's settings name and writes
  the event on its standard input. Its head names every switch, the events it acts on and its own must-nots. In its
  first form it hands a typed text in at `UserPromptSubmit` through the contract's `capture` and runs the leased work
  at `Stop` on the harness's own model; in its last form a submit is only noted, and a process of the hook's own
  settles it at the turn's end by the harness's session file. `H374_SELECT=1` prints the records that a Find for the
  typed text returns, and gives them again behind a fold of the harness's own.
- `rig/gw.ts`: the line client that the hook and the probes share: it starts `eidnara-host gateway`, binds and sends
  one request a line. `rig/settings-hooks.json`: the registration, `~/.claude/settings.json` in the rig's HOME;
  `rig/settings-hooks-config.json` and `rig/h374-hook.json`: the registration that names a file of the user's own,
  and that file.
- `rig/peer.ts`: the scripted model behind Anthropic's Messages API in plain HTTP on this host alone, after seat h352's.
  No provider, keys of no account. Leased work of a capture is answered by one fixed rule: each sentence of a source
  message that holds a word `h374…` is one memory, quoted whole, with `speaker: user` for a source of role `user`.
- `rig/plain.ts`, `rig/hold.ts`, `rig/paraphrase.ts`, `rig/shared-terms.ts`: probes over the contract's lines with no
  harness: one request and its answer; sixteen bindings held; the repository's paraphrase set handed in and asked;
  the check of shared terms for the questions that no Find answers.
- `rig/cc-run.sh`, `rig/cc-run-tip.sh`, `rig/cc-run-old.sh`, `rig/cc-register.sh`, `rig/show.sh`: one headless run of
  Claude Code on either
  build or with the older release 2.1.200, the README's registration of the tool mode, and what one cell left.
- `rig/tty.ts` with `rig/steps-tty-*.json`: a terminal session of Claude Code at a pseudo terminal, typed by a script
  (after seat h352's `tty.ts`).
- `rig/time-series.sh`, `rig/time-series-2.sh`, `rig/stats.sh`, `rig/fill.sh`: the wall time of one headless run under
  seven arms, and under the hook's first and last form, and its
  medians; rules typed one a run with the capture hook on.
- `rig/build-rest.sh`, `rig/install.sh`, `rig/install-tip.sh`, `rig/env.sh`, `rig/env-tip.sh`, `rig/claude-env.sh`,
  `rig/pi-env.sh`, `rig/sync.sh`: the README's Install block for the two builds, the shells of the three houses, and
  the copy of the scratch into this directory.
- `records/hooklog/<cell>.jsonl`: one line for each hook event of a cell: the event whole as the hook was handed it,
  its byte count and SHA-256, what the hook bound, offered, selected and settled, each piece of leased work with its
  prompt, the output and the harness's accounting of the run. `fill-300.jsonl.gz` is the same for the 300 runs of the
  cost curve.
- `records/cc/`: what each run printed. `records/tty-*.screen.txt`: what stood on the terminal behind each step.
  `records/time-1.tsv`, `records/time-2.tsv`: the timing tables. `records/table-reads.txt`, `records/tty-2-reads.txt`:
  what a Read answers
  for each cell's marked word. `records/leased-system.txt`: the system prompt of a leased piece (11,043 bytes).
  `records/paraphrase-3.txt`, `-8.txt`, `-32.txt`: the paraphrase set at three limits. `records/pi-named-block.txt`:
  the first message of the Pi session that names the hook's principal.
- `records/peer-logs-cited.tar.gz`: every request the scripted model was sent in the cells that the requests cite,
  whole. `records/peer-bulk-nobody.jsonl.gz`: the calls of the fill and timing cells without their bodies.
- `records/broken/`: a run under a hook program that did not parse, a run while the scripted model was down, and under
  `driver/` five runs of the key driver that settle nothing, with a note (a sixth, `tty-1`, stands with the other
  screens). `records/runaway/`: the first subagent cell,
  in which the seat's own script answered each task notification with the same call (371 submits in one session, 370
  of them written by the harness); it is cited for what the hook is handed.
- `requests/`: the seat's requests to the lead as filed, and the lead's answers as they arrived. `rig/sync.sh` names the
  scratch directory that the rig ran in; that directory was removed at the seat's end.

## What it is not

No benchmark of the repository and no change for a pull request. The paths in the rig are those of the seat's scratch
directory. The rig starts daemons under data roots of its own and uses no login, no provider and no key. The model is
a script: the records show what the harness, the hook and the product hand each other, and nothing of what a real model
judges. The scripted extractor names the user as the speaker of every marked sentence of a user's part, so a record
that reads `User stated:` shows what the product's own guards let through, not what an extractor would decide. The
hook's noted prompts and its spool are plain files without a lock.
