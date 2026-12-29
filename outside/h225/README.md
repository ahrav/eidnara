# Outside seat h225 (use, ergonomics), campaign eid-1: the walk's rig and records

This directory stands on the seat's own branch and is no part of any tree that lands. It holds what the seat's
requests (`~/requests/OUTSIDE-use-*.md` on the seat's host) cite, so that a reader can check a cell or run the walk again.

The bet (the lead's, of 01:34 UTC on 29 December 2026): a decision recorded in one harness is retrieved in a second
harness after a restart and corrected there; the run repeats with the harnesses reversed and in a workspace with no
repository. Walked on a build of `origin/main` at `827c7d050`, installed by the README's Install block alone, with
Pi 1.12.0 and OpenCode 1.19.6, on an x86_64 host.

## What is here

- `rig/peer.ts`: the scripted model. It answers Amazon Bedrock's `converse-stream` under Bedrock's host name behind a
  CONNECT proxy, with no provider and made-up keys, and writes every request body to a file. A statement gets `Noted.`;
  a question gets one `eidnara_search` call with the question's own words; an extraction request gets each whole
  sentence that says where "we deploy from", with a stored rule of another value named under `replaces`.
- `rig/lib.ts`: one person's environment, a Pi session over `pi --mode rpc`, an OpenCode session over `opencode serve`,
  the product's commands, and a client of the gateway's tool mode.
- `rig/cell.ts`, `rig/lane.sh`: one cell of the table (place, order, style) from a fresh data root.
- `rig/deep.ts`, `rig/lane2.sh`: the probes beside the table (`kill`, `kill2`, `killmid`, `start`, `restart`, `barestart`,
  `nocolon`, `quick`, `quick2`, `quick3`, `quick5`, `samequick`, `corrquick`, `stale`, `p2deep`, `p2cure`, `named`,
  `v2tools`, `wsonly`).
- `rig/table.ts`, `rig/mdtable.ts`: the reading of the records into rows.
- `rig/patch*.ts`: each change the seat made to its own rig during the walk, in order, with its reason in its head.
- `rig/tty.ts`: the pseudo terminal at which `eidnara setup` was answered.
- `out/p<place><order><style>[r2].json`: the table's cells. Places: 1 a checkout's root, 2 a folder two levels below it,
  3 a directory with no repository, 4 that directory through a link, 6 the real path first and the link second,
  5 a second checkout, 7 the whole walk inside the second checkout. Orders: `PO` Pi then OpenCode, `OP` the reverse.
  Styles: `A` the decision as a message of its own, `B` in passing.
- `out/x<probe><order>.json`: the probes.

## What it is not

No test of the repository, no benchmark and no change to the product. The paths in the rig are those of the seat's
scratch directory and have to be changed to run it elsewhere. The rig starts daemons under data roots of its own and
uses no login, no provider and no key.
