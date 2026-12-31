# Outside seat h454: the walk's records

This directory is the evidence of one outside seat of the campaign eid-1 (lens use, word usability, the source's
statement O2.1), taken on 31 December 2026 on an x86_64 Linux host at the default branch's
`0c8b9e4804b92669dc511758c4ad47831fb3e77d`. It is no part of the product and lands nowhere: the branch that holds it
is the seat's own, `eid-outside/eid-1/outside-h454-usability`, and opens no pull request.

What the seat did: it walked the documented path of a host's developer (the README's sections on the contract
release's pinned build and on the gateway's tool mode, and `docs/portable-contract.md`, "Bind") and sent a second
Bind behind each event of a host's ordinary life, to see whether the same workspace, principal and session give the
same memory and whether a project that exists keeps its identity and its memories.

| File | Holds |
| --- | --- |
| `requests/` | the seat's requests to the lead as they stood at its end: the bet, five findings, the result table in three parts, the result |
| `walk.log` | every case of the walk: the line sent, the answer whole, the operator's commands and their output; `$S` stands for the seat's first scratch directory and `$S2` and `$S3` for its second and third, which held the cases PI1 to PI14 and SS1 to SS6 |
| `gw.sh` | one gateway, one Bind, then Finds and Reads under its handle |
| `c.sh` | the case wrapper that writes `walk.log`, and the two Bind builders |
| `env.sh`, `env1.sh`, `env2.sh`, `envk.sh` | the environment of each of the four data roots (the tip's; release 1's pinned build's; the newest release tag's; the one that was replaced and put back) |
| `roots.ts`, `roots.ts.out` | the integrations' own resolver of a project root, run by bun over 28 directory shapes, beside the gateway's answers in `walk.log` (case D) |
| `cli.ts` | the product's command line run from the checkout's source by bun, for `eidnara projects` (cases E1, PI9, PI11, PI12) |
| `pi-walk.ts`, `pi.sh` | one real Pi process with the built extension, joined to a running daemon by its connection file, with the scripted model of `packages/e2e-tests` calling the tools given, or typing a command of the extension, with a session id of the caller's choice where one is given (cases PI1 to PI14, SS1 to SS6) |
| `alpha.export`, `beta.export`, `ws1.export` | the files that `eidnara-host workspace export` wrote in the cases X1, W2 and PN |
| `t1.state`, `tk.state`, `tk2.state`, `tg.state`, `tp.state` | the state files of the example `resumed_task` in the cases of its name, B3, B4, M6 and PI10 |
| `tip-payload-manifest.json`, `release-tag-payload-manifest.json` | the payload manifests written by hand in the shape of the pinned build's, with which the source builds' daemons were started |
| `reader-a.brief.txt`, `reader-a.answer.txt`, `reader-b.brief.txt`, `reader-b.answer.txt` | the cold read: the brief of each of two fresh readers of the documents and what each answered |

Limits: one run a case; the records were written with the README's seeding statement, and in the cases PI by a real Pi
process under a scripted model; OpenCode was not run; the builds are release builds of the source made on the host, except where
a case names the pinned build of release 1.
