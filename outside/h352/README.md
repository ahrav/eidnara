# Outside seat h352 (explore, system), campaign eid-1: the prototype, the rig and the records

This directory stands on the seat's own branch, `eid-outside/eid-1/outside-h352-system`, and is no part of any tree that
lands. It holds what the seat's requests (`OUTSIDE-explore-*.md`, copied under `requests/`) cite. It opens no pull
request and is no test of the repository. The prototype is the one commit below this directory's own, in
`crates/portable-gateway/src` (`find.rs`, `lib.rs`, `route.rs`, `tools.rs`).

The bet (taken 17:24 UTC on 30 December 2026, for the source's statement O5.2): the handshake of the gateway's tool mode
as the one place where the built system can offer context selection on its own to a harness with tool access alone.
Host x86_64, default branch at `e5bbd3833`, Node.js 24.24.0, Bun 1.3.14, Claude Code 2.1.358, OpenCode 1.19.6, Pi 1.12.0.

## What is here

- `rig/peer.ts`: the scripted model behind Anthropic's Messages API in plain HTTP on this host alone (Claude Code by
  `ANTHROPIC_BASE_URL`, OpenCode by its provider's `baseURL`). Every request is written whole, one file a cell. No
  provider, keys of no account. A question gets the house's search tool, loaded by `ToolSearch` first where the harness
  defers it; a Find's answer gets a Read of its first result; a line `CALL <tool> <json>` gets that call.
- `rig/stub-mcp.ts`: a server that is no product code. It answers `initialize` with `instructions` of a set length, in
  numbered lines, or with a text given word for word: what a harness hands its model of that member, whatever the
  product does.
- `rig/plain.sh`, `rig/parity.ts`, `rig/held.ts`, `rig/handshake-time.ts`: plain clients of the tool mode. `parity.ts`
  reads every line of the handshake back through `memory_read`; `held.ts` holds one server open across an act;
  `handshake-time.ts` times `initialize`, the arms in turn, the same build twice among them.
- `rig/cc-register.sh`, `rig/cc-run.sh`, `rig/first-request.sh`: Claude Code with the tool mode registered as the
  README's section gives it, one headless run, and what the first model request holds of Eidnara's.
  `rig/oc-register.sh`, `rig/oc-run.sh`, `rig/oc-first-request.sh`: the same for OpenCode with no plugin of Eidnara's.
- `rig/lib.ts`, `rig/pi-run.ts`, `rig/tty.ts`, `rig/steps-setup.json`, `rig/peer-bedrock.ts`, `rig/person-env.sh`:
  seat h245's rig (after h229's and h225's) with this seat's paths: a Pi session over `pi --mode rpc`, the pseudo
  terminal for `eidnara setup`, and the scripted model behind Bedrock's name for Pi and the daemon. The scripted
  extractor also takes each sentence that holds a word `h352…` for a rule of the user's. `rig/pi-run-h2.ts` is the same
  session under a second home that has no plugin. `rig/more-rules.sh` and `rig/rules.txt`: the rules typed.
- `rig/build-rest.sh`, `rig/install.sh`, `rig/env.sh`, `rig/claude-env.sh`: the README's Install block and the shells.
- `out/`: `time-*.jsonl` (the timing tables), `instructions-*.txt` (the handshake's text at two bounds, 43 rules),
  `pi-block-*.txt` (Pi's own block for the same store), `plain-principal-*.txt`, `held-correction.txt`, `cc/` and `oc/`
  (what each run printed), the build, install and test logs.
- `peer-logs.tar.gz`: every request the scripted model was sent by Claude Code and OpenCode, `peer/logs/<cell>.jsonl`.
  `peer-a-logs-cited.tar.gz`: the Pi cells that the requests cite, `peer-a/logs/<cell>.jsonl`.
- `requests/`: the seat's requests to the lead as filed.

## What it is not

No benchmark of the repository and no change for a pull request. The paths in the rig are those of the seat's scratch
directory. The rig starts a daemon under a data root of its own and uses no login, no provider and no key. The model
is a script: the records show what each harness and the product send a model, and nothing of what a real model does.

## The second prototype

The commit behind the first lets the daemon's own block of a new session answer the selection: `kernel.read` takes a
member `block_lines` (in no document: a change of the wire's shape made for a measurement), `canonical_memory::with_room`
stands beside `without_room`, and the gateway asks for the lines where `EIDNARA_TOOLS_OPENING_FROM=block` is set. Its
daemon ran on the same data root, started by hand with its own payload. `rig/plain.sh` and `rig/parity.ts` take
`FROM=block`, `rig/cc-register.sh` and `rig/oc-register.sh` too, and an arm of `rig/handshake-time.ts` takes `,block`
behind its bound. Records: `out/instructions-b-100000.txt`, `out/pi-block-final.txt`, `out/plain-b-*.txt`,
`out/time-1003-b.jsonl`, `out/time-3-b.jsonl`, `out/checks-b.log`.

## The stopped daemon, and the bound

`rig/stalled.ts` stops the seat's own daemon behind a server's launch and times `initialize` (`out/stalled.jsonl`:
5,002 ms under the calls' default deadline). The third prototype commit gives the selection 500 ms of its own
(`out/stalled-bounded.jsonl`: 503 and 501 ms).

## Later records

`out/switches.txt` (the selection against six switches of the user's file), `out/block-must-nots.txt` (the second
prototype's nine must-not runs on the second project), `out/explicit-alone.txt` (a third project of explicit writes
alone), `out/instructions-*-final.txt` with `rig/count-tokens.ts` (the texts by the repository's test counter),
`rig/cc-old-run.sh` (Claude Code 2.1.200), `out/plain-wip-v2.txt` and `out/pi-14-search-wip.txt` (open work through a
version 2 binding and through the plugin's own search).
