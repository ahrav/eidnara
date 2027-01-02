# Seat h714: one fault a member, and what the gateway's log names of each

Outside seat h714 (explore, fields) of the campaign eid-1, 2 January 2027, for the source's statement O1.6: "a client
of the portable contract that was filed with release 1 works against this build's own gateway, and where a member is
at fault the log names it". Nothing here is part of the product; no ticket lands this directory.

## The idea, and where it comes from

Chip test scores a tester by the single-fault model: one stuck-at fault a wire, the share of faults detected, and the
count of suspects that the tester's output leaves (its diagnostic resolution). Here the wires are the members of a
request line of version 1, at every depth, and the tester is the gateway with its log. The prototype's answer comes
from Linux's netlink, whose extended acknowledgement names the attribute at fault by its offset in the sender's own
message and copies none of it, and from a compiler's span: the fault says where in the line it stands, by the place of
the list's entry and by a count of bytes, and holds no byte of the line.

## The files

- `faults.ts`: `gen` makes the faulty lines from `bases.jsonl`, `run` sends each to a gateway and keeps the answer
  and the log's line, `score` counts what the log names. Bun 1.3.14; no package beside it.
- `bases.jsonl`: nine request lines of version 1: the reference client's Bind, Find and Read, the three shapes that
  the tag's suite sends in its own member order, a mapped Bind in the table's order, a Find with two candidates, and a
  Find with forty candidates of 83,027 bytes. `mutants.jsonl.sha256` is the sum of the 932 lines that `gen` makes of
  them (923 faults and 9 controls); the file itself holds 17 MB and stands under `~/research/outside/h714/`.
- `runs/tip-19c5d9cf37/`: the gateway of the default branch's tip of 13:21 UTC, built by the README's Install block
  (`eidnara-host` sha256 `7713c10d...2c0e`).
- `runs/pinned-release-1/`: the pinned build of release 1.
- `runs/prototype/`: the gateway of this branch's prototype, at its third commit (`eidnara-host` sha256 `82acc2dc...61de`); the builds of
  its first two commits answer and log each line the same.
- `cost/`: what a refused line costs each gateway, read off its own log (`cost.sh`): `cost.tsv` and `cost-big.tsv` for the
  prototype's first commit, which went over a Find's candidates a second time for the entry's place, and
  `cost-one-pass.tsv` for its third, which takes the place out of the one pass.
- `compare-tip-prototype.tsv`, made by `compare.awk` from two score tables.
- `release-1-on-tip/`: the base of the run: release 1's reference client on the tip's gateway and on the pinned one,
  the tag's 37 case files on the tip's gateway as the tag's crate stands and with a client's reading, the runner and
  the launcher that recorded the suite's request lines, and a `write` under a binding of version 1.

## To run it again

```bash
export PATH=/opt/node/line-24/bin:$PATH
bun faults.ts gen bases.jsonl > mutants.jsonl        # the directory of the mapped Binds must exist
XDG_DATA_HOME=<a data root with a running daemon of the build> \
  bun faults.ts run mutants.jsonl results.jsonl <that build's eidnara-host> gateway
bun faults.ts score results.jsonl > score.tsv
awk -f compare.awk <one score.tsv> <another score.tsv> > compare.tsv
```

`bases.jsonl` names the directory `/data/tsw/tmp/h714.j24V1d/proj` in its two mapped Binds: put a directory of your
own there, since a control that is not bound stops no run and is printed as refused.

## What the score counts

A place is a member or an entry of the faulty line's request. "One place left" says that the log's line names the
place of the fault and no other: the member itself for a fault in a member of the request, the entry for a fault that
is an entry, or a count of bytes that ends in the fault's own text or at a byte beside it. Where the log names the
list alone, every place under that list is left; where it names no member, every place of the request.

## The limits

Nine base lines and one fault a line. Two faults at once, a line that is no JSON and the forms of version 2 were not
run. One run a build: the decode is deterministic, and no time enters the score.

## The bound of 64 KiB on the second read

`lift-the-reread-bound.patch` is one line over the prototype commit: the second read of a refused line, which finds
the member and the entry, goes over a line of any length. It is a patch and no commit, since four tests of the two
crates hold the bound. `runs/prototype-bound-lifted/` is the 932 lines on that build (`eidnara-host` sha256
`022cb7ec...1531`), `compare-prototype-bound-lifted.tsv` its table beside the prototype's, and `cost/cost-big.tsv`
what a refused Find of 4,162,6xx bytes costs the three builds. `cost/make-lines.sh` makes the lines of both cost runs.

## The suite's own lines, and the tool mode

`bases-suite.jsonl` holds the 112 distinct request lines that the tag's suite sent and the pinned build answered
with no `malformed_request` (17 Binds, 53 Finds, 42 Reads; ids, handles, workspaces and directories made equal), and
`runs/suite-lines/` the score of their 7,759 single faults on the three builds.

`release-1-on-tip/tools.in` is three refused calls of the gateway's tool mode, and the three `tools-*.err` files are
the log of the tip, of the prototype's first commit, which gave a count of bytes of a line that the server had made
itself, and of its second commit, which gives none. The 932 and the 7,871 lines answer and log the same on the
builds of both prototype commits (`eidnara-host` sha256 `4d65d175...a074` and `1edf975e...01f0`).

## Text of several bytes a character, and white space

`bases-bytes.jsonl` holds three more lines: a Find of two candidates whose query, key and fields hold text of
several bytes a character, and a Find and a Bind written with a space around each colon and behind each comma (the
member `spaced` of a base line). `runs/bytes-and-white-space/` is their 416 single faults on the tip and on the
prototype's second commit: the prototype names no other member and no other entry than the one at fault, and its
count of bytes stands in the fault's own text in 332 of the 336 lines that have one; the other four are a second
member behind the operation, where the count stands at the comma ahead of it.

## Two faults in one line

`pairs/pairs.ts` writes 80 Finds with two faults each, in two of five members, as a value of another type or a value
past its bound, in two orders of the members; `pairs/faults-tip.jsonl` and `pairs/faults-proto2.jsonl` are what the
log of the tip and of the prototype's second commit names for each. Each line names one member, which is at fault:
the value of another type ahead of the value past its bound, and of two values past their bounds the first by the
contract's table, whatever the line's own order.

## The fourth commit: a line of any length is read for its member

The prototype's fourth commit takes the bound of 64 KiB off the second read, with the tests that held it: a refused
line names its member and its entry whatever its length, and the special words of a long line go (`wrong_type` where a
shorter line reads `out_of_range` or `no_operation`). `runs/prototype-fourth-commit/` is the 932 lines on its build
(`eidnara-host` sha256 `4ae99d35...3b1a`): it logs each as the first commit with the one-line patch did, and answers
each as the tip. `cost/cost-any-length.tsv` is what the refusal of a line of 64,557 bytes and of 4,162,6xx bytes costs
it against the tip. The first three commits stand without the fourth.
`release-1-on-tip/tools-long.in` is two refused calls of the tool mode whose query holds 70,000 bytes, with the log
and the sentences of the tip and of the fourth commit beside it: the fourth commit tells such a call its argument.
