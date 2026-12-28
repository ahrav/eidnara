# Seat h185's rig: a day in an open session, as the person at the terminal sees it

Outside seat `outside-use-ergonomics` h185 of campaign eid-1, 28 December 2026. These files drove the runs behind the
requests `OUTSIDE-use-*` of that seat. They are a measurement's tools: no ticket lands them, and they change no code
of the product. They were run against installs of the default branch at `b875ff971` and `ebbc83dc4`, built and packed
by the README's Install steps, with Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0 and Bun 1.3.14 on x86_64 Linux.

## What stands where

- `proxy.ts` (Bun): the seat's own proxy and scripted model. A CONNECT proxy on `127.0.0.1:18185`; Bedrock's public
  host is answered locally over TLS with a certificate made by `openssl` at the first start, by the repository's
  `BedrockPeer` (`packages/e2e-tests/src/bedrock-peer/server.ts`) with a script of the seat's (`script.json`: the
  sentences the extractor quotes, with the rule each correction replaces, and the input tokens the model reports for
  a session). Every other host gets 403. Logs: `connects.jsonl`, `model-requests.jsonl` (each request whole),
  `tool-results.jsonl`.
- `env.sh`, `env2.sh`: one user each ("desk"): `env -i` with a `HOME`, `XDG_DATA_HOME`, `XDG_CONFIG_HOME`,
  `PI_CODING_AGENT_DIR` and `TMPDIR` of its own, the repository's fixture key for Bedrock, the proxy variables, and a
  tmux server on its own socket. `u <command>` runs a command as that user, `tm` is its tmux, `shot <pane>` prints
  what a pane shows.
- `drv.sh`, `drv2.sh`: the driver. `say <pane> <label> <text>` types a line into a harness's terminal, waits for the
  request that carries it in the proxy's log, and saves the screen 1.5 s and 5 s behind the answer. `sayb` adds a
  pasted log of 8.7 KB. `turn N` and `turnb N` take the next typed turn in both open sessions and print what each
  request held of project memory. `bopen pi|oc` and `bclose pi|oc` are the second terminal that comes and goes.
  `before <label>` saves both open panes ahead of the next turn. `usage N` sets what the model reports.
- `digest.ts` (Bun): for a request's `seq`, the rules in its last `<project-memory>` block, any rule text outside
  that block, and the tags in its messages.
- `ttl-probe.sh`: a new rule elsewhere, four typed turns within four minutes, a pause of 330 seconds, two more.
- `build-rest.sh`: the README's Install steps behind the cargo build.
- `turns-desk1.log`, `turns-desk2.log`, `typed-desk1.log`, `typed-desk2.log`: what was done when, and the `seq` of
  each typed turn's request.

## The two desks

Desk 1: `eidnara setup` for Pi and OpenCode with a summarizer model, nothing else changed: Eidnara folds. Desk 2: the
same with `"compaction": { "enabled": false }` in the user's `eidnara.jsonc`: Pi and OpenCode keep their own context.

## Limits

One run of each desk on one host. The model is a script: its extraction answers follow the extractor's prompt by rule,
and it reports the input tokens it is told to. A machine's sleep was stood in for by SIGSTOP to the harness terminals
and the daemon; the shells' job control then took the terminals, and `fg`, `stty raw -echo` and a resize of the tmux
window brought them back. The paths in these files are the seat's scratch paths and have to be changed to run them.
