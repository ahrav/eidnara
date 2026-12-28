# Seat h198's rig and evidence: "Something reviews my memories. What did it change, and can I say no?"

Outside seat `outside-use-usability` h198 of campaign eid-1, 28 December 2026. These files drove and recorded the
runs behind the seat's requests `OUTSIDE-use-*`. They are a measurement's tools and its evidence: no ticket lands
them, and they change no code of the product. The product was a build of the default branch at `3bf3cb084d`, made
and packed by the README's Install steps, with Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0 and Bun 1.3.14 on
x86_64 Linux. This branch is cut from an older commit of `main` for the seat's files alone.

## What stands where

- `rig/proxy.ts` (Bun): the seat's own proxy and scripted model, after seat h185's. A CONNECT proxy on
  `127.0.0.1:18198`; Bedrock's public host is answered locally over TLS with a certificate made by `openssl` at the
  first start, by the repository's `BedrockPeer` with the seat's script; every other host gets 403. The script
  answers capture (it quotes the sentences of `script.json`'s `rules`), the session review, and stages 1 and 2 of the
  per-memory review (it names a change where a statement and a later sentence of `script.json`'s `reviews` stand in
  one request).
- `rig/env.sh`: one user (`env -i` with a `HOME`, data home, configuration home and temp dir of its own, the
  repository's fixture key for Bedrock, the proxy variables, a tmux server on its own socket).
- `rig/drv.sh`, `rig/history.sh`: the driver that types into a harness's terminal and waits for the request in the
  proxy's log; the forty statements and the later sentences.
- `runs/01` to `26`: the typed commands and what each surface said, in the order of the run; and the daemon log's
  `memory_reviewer` lines.
- `shots/`: what each terminal showed (tmux captures), and `typed.log`, every typed line with its time.
- `proxy/connects.jsonl`: every CONNECT with its verdict. `proxy/review-requests.whole.jsonl`: each request of the
  review whole, with the script's answer. `proxy/model-requests.digest.jsonl`: every request, cut.

## Limits

One run on one host, each cell once. The model is a script. The paths in these files are the seat's scratch paths.
