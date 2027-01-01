# A host whose meter allows a room of bytes for one call, against capture's leased model work

Outside seat h545 (explore, fields), 1 January 2027, for the source's statement O5.4. This directory is a host of the
portable contract's form `capture`, the records of its runs, and a prototype's measurement. Nothing here is built or
run by the repository's checks. The prototype stands in two commits of this branch (`65fbf58a3a`, `452d56f381`) and is
not for landing as it stands.

## The question

The contract says of leased model work: "The host runs it on a model of its own, under its own accounting, deadline
and cancellation, and the provider learns of each only by the `result` the host hands back" (`docs/portable-contract.md`,
Capture). A `work` holds no member, so a host learns the size of a piece (the bytes of `system` and `prompt`) only with
the lease in hand. A host whose meter, or whose model's window, holds `room` bytes in one call can then say no by one
of three words: `refused`, `cancelled` or `failed`. These runs count what each word costs, and what it costs where the
host can state its room with the `work` and the build cuts the piece to it.

The idea is a network's: a hop that gets a packet larger than it can pass either drops it and leaves the sender to
guess a smaller size, or says how much it can take (TCP's receive window, ICMP's "packet too big"). The build today
answers a drop with the smallest size there is, one part a piece.

## What ran

- `tip`: the default branch at `031e7aab645621c103e9c8f2a7b5c18b188ba76a`, `cargo build --release --locked -p daemon
  --bin eidnara-host`; the program's sha256 is `b169861268622c03625f81ee70d8d492a70612c5eb43c0be8695ecd546ec836a`.
- `c`: the prototype as it stands, commit `452d56f381`: under a stated room the sources of a piece take at most half
  of what the room leaves beside `system`, and the stored rows the rest; sha256
  `e4ca39e2583bb40eef0a7f8489355ef0c0f53cbe621758a88693a5f6bf81a985`.
- `b`: the prototype's first commit, `65fbf58a3a`: the build's own order for its own bound, the stored rows give way
  first and then the last source; sha256 `1674c0e3c48b119b6858ec7679b8776971c4671da0c376f3dffbe2d4081376d6`.
- `a`: the tip with `prototype-a-rows-kept.patch`: the last source gives way before a stored row does; sha256
  `06ec48500d2b080764fd645c7f7761ad4cdfa354f36d73f19484ecbcab2a9486`.
- Each build was staged with `scripts/build-host-payload.ts --release`. Its eight locked inputs were taken out of the
  release `eidnara-2026.12.29`'s package `eidnara-host-linux-x64-gnu-0.1.0.tgz` (checked against the release's
  `SHA256SUMS`, then each of the eight against `release/production-inputs.lock.json`, 8 of 8), and not by
  `bun run inputs:fetch`, which the README's Install block uses.
- Each run had a fresh data root and a daemon of its own, started by `eidnara-host start` with an environment of
  `PATH`, `HOME`, `XDG_DATA_HOME` and `XDG_CONFIG_HOME` alone. The data root was deleted at the run's end.
- x86_64 Linux 6.12 (Amazon Linux 2023), 96 cores, Rust 1.98.1, Bun 1.3.14, up to twelve runs side by side.
- No model was called. The host's model is the function `model` in `host/drive.ts`: for each message of `user` one
  memory whose quote is the message's first sentence, in the form that the piece's `system` asks for. In the runs
  with corrections it names the stored rule that a message replaces where the piece holds that rule's row.

## The files

- `host/host.ts`: one gateway command and the contract's lines, changed from `outside/host-model-work/host/host.ts` at
  commit `de09dbe793` of `eid/eid-1/help/1324-host-model-work`.
- `host/texts.ts`: the made-up parts. Each holds one rule sentence with a mark of its own (`zq…x`) and then talk about
  the work at hand, up to the part's size. Every part is of `user`.
- `host/drive.ts`: one run. It hands in `n` parts, asks for work until `idle`, and for a piece over its room hands back
  the arm's word (`refused`, `cancelled`, `failed`) or, in the arm `room`, states its room with each `work`
  (`"work":{"room_bytes":N}`). It writes the meter (`<label>.leases.jsonl`, one line a lease) and a summary with the
  store's own rows (`memory_capture_jobs`, read with `sqlite3 -readonly`), `workspace show` and a reader's Find for each
  part's mark. `SEED_PARTS=64` first stores 64 memories through a host with no bound; `REPEATS=16` lets the first 16
  parts each state a stored rule again, word for word; `CORRECTS=16` lets them each change a stored rule.
- `host/run.sh`: a fresh data root, `start`, the run, `stop`, the root deleted.
- `host/matrix.sh` to `matrix6.sh`: the cells as they were run. In the first two, the cells named `b` ran on a build of
  the first commit's source before `cargo fmt` moved three of its lines; `matrix3.sh` ran them again on the commit's
  build, named `proto` there and `b` in the records, with the same counts in every cell.
- `host/loss.ts`, `loss.sh`, `find.ts`: eight parts of which one (7,978 bytes) is larger than a room of 16,384 bytes
  alone, followed to its end; and the same eight under a room of 8,192. Behind a round that ends with every waiting
  part paused, the daemon is stopped and started again, since the contract says that a start of the daemon ends such
  a rest.
- `host/table.sh`: the table from the summaries.
- `host/probe-room.ts`: what a build answers to a `work` that holds the prototype's member; `records/probe-room-tip.txt`
  is the tip's answer, `{"request_id":"probe-3","refusal":"malformed_request"}`.
- `host/planted-defects.sh`: defects planted in the prototype one at a time, each run against the prototype's daemon
  tests; `records/planted-defects.log` is what the tests said.
- `records/table.md`: every cell, one line a run (100 runs). `records/matrix/`: each run's summary, meter and log, and
  for four runs the lines sent and read. `records/loss/`: the runs of the large part and of the room below `system`.
  `records/void/`: three first runs whose offers a daemon that still opened its store answered `unavailable`; the
  driver now sends such an offer again.

To run one cell with a staged payload and its manifest digest:

```bash
outside/h545-fields/host/run.sh <label> refused 32 1000 32768 240 <payload dir> <manifest digest> <roots dir> <records dir>
```

## What the runs showed

Thirty-two parts of `user` of about 970 bytes each, handed in by one `offer`; a fresh store. Both runs of a cell that
ran twice gave the same counts (23 pairs); the seconds of a pair differed by at most 5.5 percent.

| Room (bytes) | The host's word | Build | Leases | Calls | Bytes in on the meter | Counted failures | Stored | Seconds to `idle` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| none | | tip | 1 | 1 | 42,128 | 0 | 32 | 0.32 |
| 32,768 | `refused` | tip | 33 | 32 | 483,688 | 32, one on each part | 32 | 1.6 |
| 32,768 | `failed` | tip | 33 | 32 | 483,688 | 0 | 32 | 1.6 |
| 32,768 | `cancelled` | tip | 7 in 120 s | 0 | 0 (294,896 handed out) | 0 | 0, not done | |
| 32,768 | room stated | c | 3 | 3 | 70,786 | 0 | 32 | 0.33 |
| 32,768 | room stated | b | 2 | 2 | 57,558 | 0 | 32 | 0.34 |
| 32,768 | room stated | a | 2 | 2 | 57,558 | 0 | 32 | 0.35 |
| 16,384 | `refused` | tip | 43 | 32 | 446,988 | 42, two on ten parts | 32 | 3.7 |
| 16,384 | `failed` | tip | 43 | 32 | 446,988 | 0 | 32 | 3.7 |
| 16,384 | `cancelled` | tip | 7 in 120 s | 0 | 0 (294,896 handed out) | 0 | 0, not done | |
| 16,384 | room stated | c | 16 | 16 | 237,955 | 0 | 32 | 0.43 |
| 16,384 | room stated | b | 7 | 7 | 111,909 | 0 | 32 | 0.37 |
| 16,384 | room stated | a | 23 | 23 | 346,787 | 0 | 32 | 0.63 |

Other backlogs: `refused` on the tip beside a stated room on each form (bytes in on the meter, calls):

| Backlog | Room | tip, `refused` | c | b | a | tip over c |
| --- | --- | --- | --- | --- | --- | --- |
| 64 parts of 970 bytes | 32,768 | 1,170,638 in 64 | 158,712 in 6 | 97,142 in 3 | 173,209 in 6 | 7.4 |
| 128 parts of 970 bytes | 32,768 | 2,762,266 in 128 | 335,591 in 12 | 194,461 in 6 | 641,411 in 23 | 8.2 |
| 32 parts, 64 memories stored before | 32,768 | 793,862 in 32 | 88,430 in 3 | 61,828 in 2 | 221,649 in 8 | 9.0 |
| 32 parts, 64 memories stored before | 16,384 | 436,017 in 32, 64 counted failures, 1,282,599 handed out | 245,998 in 16 | 112,012 in 7 | 480,690 in 32 | 1.8 |
| 32 parts of 200 bytes | 16,384 | 435,458 in 32 | 44,501 in 3 | 31,463 in 2 | 150,299 in 10 | 9.8 |
| 8 parts of 4,000 bytes | 16,384 | 7 stored; the eighth, 16,481 bytes with its 1,388 bytes of stored rows, paused behind 3 counted failures | 125,040 in 8, 8 stored | the same | the same | |

On the builds of `b` and `c` a host that states no room got what the tip gives, to the byte: `none` 42,128 in one call,
`refused` 446,988 and 483,688, and 793,862 on the store of 64.

**Where the cut is made decides what a correction costs.** A store of 64 memories, then 32 parts of which the first 16
each change a stored rule; the host's model names the stored rule as the one that the message replaces where the piece
holds that rule's row. 80 memories at the end say that every change replaced its rule, 96 that none did.

| Build, the host's word | Room | Calls | Bytes in on the meter | Rules the model could name, of 16 | Memories at the end |
| --- | --- | --- | --- | --- | --- |
| tip, no bound | none | 1 | 55,007 | 16 | 80 |
| tip, `refused` | 32,768 | 32 | 797,869 | 16 | 80 |
| tip, `refused` | 16,384 | 32 | 437,218 | 16 | 80 |
| c, room stated | 65,536 | 2 | 79,038 | 16 | 80 |
| c, room stated | 32,768 | 3 | 88,522 | 14 | 82 |
| c, room stated | 16,384 | 16 | 245,350 | 16 | 80 |
| b, room stated | 32,768 | 2 | 62,006 | 0 | 96 |
| b, room stated | 16,384 | 7 | 112,313 | 0 | 96 |
| a, room stated | 32,768 | 10 | 270,815 | 16 | 80 |
| a, room stated | 16,384 | 32 | 482,116 | 16 | 80 |

So the cheapest cut, the build's own order (`b`), leaves a piece no stored row and loses every correction; keeping
every row (`a`) loses none and costs 3.1 times the bytes of `c` at 32,768 and 2.0 times at 16,384; the half (`c`) lost 2 of 16 at 32,768 and
none at 16,384. The made-up rules share whole phrases, which ranks other rows ahead of a correction's own; a real
store may rank them better or worse. Where the first 16 parts each state a stored rule again, word for word, the store
held 80 memories at the end on every build, form and room: the build itself keeps such a repeat from becoming a second
memory, whatever rows the piece held.

The large part (`records/loss/`, each twice with the same counts): on the tip, under `refused`, it was handed out nine
times in pieces of 19,692 to 21,366 bytes, each answered `taken`; behind the third and the sixth the store's row held a
pause of 21,599,997 ms; at the ninth the row was given up (`model_failed`), the daemon's log said "memory capture
source abandoned: model_failed", `workspace show` held 7 memories and the Find by the part's mark gave 0 results. The
host's next `work` answered `idle`. With two starts of the daemon in the place of the two pauses this took 4 min 17 s.
On `b` and on `c`, the seven small parts came as one piece of 13,346 bytes, the large part was handed out in no piece
under a room of 16,384 (0 hand-outs, 0 counted failures), and it came as one piece of 20,495 bytes once the host stated
a room of 32,768: 8 memories, 2 calls, 33,841 bytes.

A room smaller than `system` (the same eight parts, a room of 8,192 bytes, where `system` alone holds 11,043; one run
of each build): on the tip every piece was over the room, 51 `refused` were each answered `taken` (657,654 bytes handed
out), and at its ninth each of the eight parts was given up: `workspace show` held 0 memories, the Find gave 0 results
for every mark, and the daemon's log held eight lines "memory capture source abandoned: model_failed", 4 min 17 s
behind the `offer` with two starts of the daemon. On `b` and on `c` no part was handed out under that room (eight rows
with 0 hand-outs and 0 counted failures, `idle` to the host), and all eight came as one piece of 21,366 bytes once the
host stated 32,768: 8 memories.

The planted defects (`records/planted-defects.log`): a source that does not fit alone kept in the piece's window, the
room not read into the bound, a room of 0 taken, and the sources of a piece filling the room. Each failed at least one
of the four tests of `crates/daemon/src/outside_h545_room_tests.rs`, and the tree was as committed behind them.

## Limits

One machine and a scripted model: nothing here says how a real model's answers are read, and the bytes of stored
rows in a piece follow from what the script stored. The host counts bytes; a token count differs by model. The
prototype bounds `system` and `prompt` and not `max_output_tokens`. The half is one choice among many and was weighed
on one made-up store; which rows a piece under a room must hold is a question for a run with a real model. The
prototype looks at the first 32 sources that wait, so a queue whose first 32 sources each exceed the room hides the
ones behind them. It names no way for a host to learn that a build takes the member, and the tip refuses a `work`
that holds it. The optional statement readings were off, as by default. The product's own integrations were not wired
to state a room.
