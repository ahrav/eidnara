# The reference that should have gone: a host's walk of `host_references` for O2.4

This directory is the prototype of the outside seat h524 (use, usability) of the campaign eid-1. It stands on the
seat's own branch and is part of no ticket and no pull request.

It is a small host in shell that sits where a host's developer sits with `docs/portable-contract.md` alone: it starts
`eidnara-host gateway` processes, writes the contract's lines to them and reads one answer a line. With it the seat
walked the path from "a reader is granted a record of the host's own" (`refer`) to "the reader whose grant or
membership was taken back gets nothing of that record" (`retire`, `end`), on a build of the default branch at
`c3d6bb2bfdfbc2d1328795c2649c9b54a1b636f6`. No model and no harness take part.

## Running it

It needs bash, coreutils, `jq`, and a payload of the build under test, as the README's Install block makes one
(`bun run payload:release` writes `packages/host-linux-x64-gnu`).

```bash
export H524_SCRATCH=$(mktemp -d)          # at most 60 bytes of path: the data root is "$H524_SCRATCH/c/data"
. outside/h524-usability/env.sh
host start --payload-dir "$pkg" --payload-manifest-digest "$digest" < /dev/null
bash outside/h524-usability/walk/case2.sh  # prints each line sent, each answer, and one ROW line a row
host stop
```

Each case runs in a workspace of its own, named by `RUN` (`RUN=2 bash …/case2.sh` for a second run on the same data
root). A case writes its lines and answers to `$H524_SCRATCH/case<n>/transcript.txt` and its rows to
`$H524_SCRATCH/table.tsv`. Cases 5, 5b, 13 and 18 take a size and a run number (`case5.sh 1000 1`). Case 10 reads the
references that `case5.sh 1000 1` and `case5.sh 1000 2` leave standing. Cases 7, 9, 9b, 11, 15 and 20 archive a workspace, kill the daemon,
write the daemon's user file, or stop and start the daemon: give them a data root that nothing else uses.

## The cases

| Case | What it walks |
| --- | --- |
| 1 | a grant to one principal and its taking back by `retire`; a second principal; a new gateway; a daemon restart |
| 2 | `end` ahead of `retire`, and the way back on a new gateway; a grant behind a `retire`; a `retire` at another revision |
| 4 | a group of readers under one principal, and one member leaving |
| 5, 5b | N references handed in and retired, as one run of lines and one line at a time |
| 6, 6b | fifteen and sixteen bound gateways, and a `retire` for a principal with none |
| 7, 9, 9b | a taking back that arrives under an archive, and with memory off; memory turned off while the reader's binding stands |
| 8 | version 1, a `reach` from another workspace, the tool mode, and the `order` at its bound |
| 10 | the host that lost its own list of keys; the operator's `show` and `delete-memory` |
| 11 | an earlier copy of the store put back behind a taking back |
| 12 | ordinary shapes of a principal, a key and a field; a field taken back by a newer hand-in |
| 13 | one key taken from P principals, a gateway each |
| 14 | answers that read as done: a `retire` and a `refer` that answer `changed` |
| 15 | a host rule for an owed `retire`: end the source, and send the `retire` first on the next binding |
| 16 | 1,000 `retire`s and the `end` written as one run of lines |
| 17 | single sentences of the contract on references, each tried once |
| 18 | one question beside D dead references and 3 open ones |
| 19 | a host that forwards its tool caller's Finds on the binding on which it hands references in |
| 20 | the daemon killed by SIGKILL right behind a `retire` that answered `written`, ten rounds |

## What the seat saw

`records/` holds the rows of the seat's own runs on x86-64 Linux: `table.tsv` and `table-run2.tsv` (two runs of the
cases that give rows, equal word for word), and the timed cases' figures. The count of a row is the number of results
of `host_references` in a Find's answer, before the host's own fetch. The findings went to the campaign's lead as
requests; this directory holds what reruns them.
