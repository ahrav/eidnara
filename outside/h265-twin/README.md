# The twin test (outside seat h265, campaign eid-1)

A workspace is taken through its life beside a twin that is never operated on, and after each act the twin is compared
whole with what it was: every row of both stores, every file, and a fixed set of answers. The method is the one by which
a move of one tenant in a shared database is tested: a control that no statement names.

Nothing here is part of the product and no gate runs it. It stands on this branch as the evidence of the seat's bet and
as a first form of two things the tip lacks: a way to see what one workspace holds, and a check that an act on one
workspace touched no other.

## What is here

| File | What it does |
| --- | --- |
| `env.sh` | sourced by every script; `H265_SCR` names a scratch directory, `H265_REPO` the checkout under test |
| `stage-payload.ts` | a payload directory with the launcher and its manifest alone, as the contract release's build has |
| `mkws.sh` | a project directory with one fixed commit and the evidence file, equal in every workspace |
| `seed.sh` | the gateway's seeding road: 7 puts, a correction and a retirement, mapped and unmapped |
| `piday.ts`, `ocday.ts`, `day.sh` | one scripted session of the product's Pi extension in process, or of the installed OpenCode with the built plugin and a mock provider |
| `piday-extract.ts` | the same Pi session with a scripted extractor: a request that carries capture's system prompt is answered in capture's own form, so that typed rules become memories (needs `history_summarizer.model` set to `faux/faux-model` in the daemon's file; `H265_HOME`, `H265_PIDAY`) |
| `wire.ts` | one request of a plugin's kind on a context route (`session.delete`, `session.status`, `eidnara_note`, `kernel.read`) |
| `ask.ts` | fifteen Finds with a Read of every result through `eidnara-host gateway` |
| `snap.sh`, `census.sh` | with the daemon stopped: a copy of the data root and its census (`files.tsv`, `rows/<store>/<table>.rows`, `counts.tsv`) |
| `asksnap.sh`, `anscmp.sh` | the answers, asked of a copy of a snapshot under a daemon of its own, and their comparison file by file |
| `tokens.ts` | the names by which rows name each of two workspaces, followed from the directory and the unmapped id |
| `compare.ts` | two censuses compared; whose rows changed; exit status 1 where a row of the control changed |
| `owners.ts`, `words.ts`, `showrows.ts` | how the rows of a snapshot name their workspace, table by table; where a workspace's text still stands |
| `table.sh` | one line a step from a list of snapshots |
| `objects.sh` | the evidence objects of a stopped root against the evidence rows that name them: orphans and dangling |
| `fixture/` | the evidence file, the steps of the scripted sessions, the fifteen queries, the words looked for |
| `run.md` | the commands of the run, in order |

## What a pass leaves unestablished

A row is attributed by the names it holds. Rows that hold none are counted apart and are not proved to belong to
nobody. The answers are compared as bytes, so a root whose search answers vary from one asking to the next (a dense lane
that is not whole) cannot be judged by them. One run on one host says nothing of a second.
