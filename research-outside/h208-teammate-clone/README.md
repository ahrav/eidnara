# Seat h208's rig and evidence: "My teammate cloned the repository. How do they get what my agent learned?"

Outside seat `outside-use-ergonomics` h208 of campaign eid-1, 28 December 2026, 18:02 to about 19:10 UTC. These files
drove and recorded the runs behind the seat's requests `OUTSIDE-use-*`. They are a measurement's tools and its
evidence: no ticket lands them, and they change no code of the product. The product was a build of the default branch
at `61d414d03`, made and packed by the README's Install steps, with Pi 1.10.0, Node.js 24.24.0 and Bun 1.3.14 on
x86_64 Linux. This branch is cut from the seat's checkout (`ec3143933`) for the seat's files alone.

## What stands where

- `rig/proxy.ts` (Bun): the seat's own proxy and scripted model, one process a person, after seat h206's (which
  follows h198's and h185's). A CONNECT proxy on `127.0.0.1:18281` (Ada), `18282` (Ben), `18283` (Cyd); Bedrock's
  public host is answered locally over TLS with a certificate made by `openssl` at the first start, by the
  repository's `BedrockPeer` with the seat's script; every other host gets 403. The script answers a turn with
  "Understood.", answers capture by quoting the sentences of `rig/script.json` that a user message holds (with the
  rule each correction replaces), calls `eidnara_search` for a typed `Search your memory for: ...`, and calls the tool
  of a `tools` row where a typed line holds the row's words (the three rejected approaches, one `get`).
- `rig/env.sh`: three people (`as ada <command>`): `env -i` with a `HOME`, data home, configuration home, Pi
  directory and temp dir of their own, the repository's fixture key for Bedrock, the proxy variables, a tmux server on
  a socket of their own, a git configuration of their own.
- `rig/drv.sh`: the driver that types (`say`) or pastes (`sayp`) into a harness's terminal, waits for the request in
  that person's proxy log, and prints the `<project-memory>` block of a request (`block <who> N`).
- `runs/`: what each surface said, by number: `01` Ada's block behind her 40 turns; `02`, `03` Ben's first session;
  `04` Ada's list, seven pages; `05` Ben behind the whole copy, in his clone; `06` the same at Ada's path; `07`, `08`,
  `09` Ben's pastes and his block behind them; `10` Cyd's first request with the rule file; `11` two seeded rules;
  `12` Cyd's paste that replaced his own rule; `13` the agent's search for "every"; `14` Ben's request with the file
  and his memory; `15` Ben's home on Ada's data root; `16` the store opened by hand for a rule's time; `17`, `18` Cyd's paste in a code fence and the search behind it; `19`, `20` OpenCode's list at the same directory and in an empty project; `21` Ben's list after the copy was unpacked over his own store.
- `shots/`: what each terminal showed (tmux captures), and `typed.log`, every typed or pasted line with its time.
- `proxy-ada/`, `proxy-ben/`, `proxy-cyd/`: `connects.jsonl` (every CONNECT with its verdict),
  `model-requests.digest.jsonl` (every request, cut), `tool-results.jsonl` (each tool result a harness sent back).
- `requests/`: the seat's requests to the lead as filed: the bet, eight findings, the table in two parts, the result.

## The made-up repository and the three people

`harborlight`, a bare repository on the same disk, cloned by each person to `~/work/harborlight`. Ada: 40 typed turns
(30 rules, five corrections, three rejected approaches, two questions), a second directory of her own (`ledgerbook`),
later a rule marked stale and a rule file `AGENTS.md` pushed. Ben: two rules of his own, then Ada's rules by a whole
copy of her store, by pastes, and by the file. Cyd: a fresh install, the file, two seeded rules, a paste.

## Limits

One run on one host, each cell once; Pi for every cell, OpenCode 1.19.6 for three checks (`runs/19`, `runs/20`). The model is a script: the files show what reached a request, what was
stored and what each surface said, not what an agent did with it. All three people are one operating-system user.
The paths in these files are the seat's scratch paths.

