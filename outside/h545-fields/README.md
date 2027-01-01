# A host whose meter allows a room of bytes for one call, against capture's leased model work

Outside seat h545 (explore, fields), 1 January 2027, for the source's statement O5.4. This directory is a host of the
portable contract's form `capture`, the records of its runs, and a prototype's measurement. Nothing here is built or
run by the repository's checks. The prototype stands in the commit before this one (`65fbf58a3a`) and is not for
landing as it stands.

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
- `proto`: the prototype's commit `65fbf58a3aa220cf51ba791045eba492be66d493`, built the same way; sha256
  `1674c0e3c48b119b6858ec7679b8776971c4671da0c376f3dffbe2d4081376d6`.
- `a`: the prototype's first form, the tip with `prototype-a-rows-kept.patch`: under a room the last source gives way
  before a stored row does; sha256 `06ec48500d2b080764fd645c7f7761ad4cdfa354f36d73f19484ecbcab2a9486`.
- Each build was staged with `scripts/build-host-payload.ts --release`. Its eight locked inputs were taken out of the
  release `eidnara-2026.12.29`'s package `eidnara-host-linux-x64-gnu-0.1.0.tgz` (checked against the release's
  `SHA256SUMS`, then each of the eight against `release/production-inputs.lock.json`, 8 of 8), and not by
  `bun run inputs:fetch`, which the README's Install block uses.
- Each run had a fresh data root and a daemon of its own, started by `eidnara-host start` with an environment of
  `PATH`, `HOME`, `XDG_DATA_HOME` and `XDG_CONFIG_HOME` alone. The data root was deleted at the run's end.
- x86_64 Linux 6.12 (Amazon Linux 2023), 96 cores, Rust 1.98.1, Bun 1.3.14, up to twelve runs side by side.
- No model was called. The host's model is the function `model` in `host/drive.ts`: for each message of `user` one
  memory whose quote is the message's first sentence, in the form that the piece's `system` asks for.

## The files

- `host/host.ts`: one gateway command and the contract's lines, changed from `outside/host-model-work/host/host.ts` at
  commit `de09dbe793` of `eid/eid-1/help/1324-host-model-work`.
- `host/texts.ts`: the made-up parts. Each holds one rule sentence with a mark of its own (`zq…x`) and then talk about
  the work at hand, up to the part's size. Every part is of `user`.
- `host/drive.ts`: one run. It hands in `n` parts, asks for work until `idle`, and for a piece over its room hands back
  the arm's word (`refused`, `cancelled`, `failed`) or, in the arm `room`, states its room with each `work`
  (`"work":{"room_bytes":N}`). It writes the meter (`<label>.leases.jsonl`, one line a lease) and a summary with the
  store's own rows (`memory_capture_jobs`, read with `sqlite3 -readonly`), `workspace show` and a reader's Find for each
  part's mark. `SEED_PARTS=64` first stores 64 memories through a host with no bound.
- `host/run.sh`: a fresh data root, `start`, the run, `stop`, the root deleted.
- `host/matrix.sh`, `matrix2.sh`, `matrix3.sh`: the cells as they were run. The cells named `b` ran on a build of the
  prototype's source before `cargo fmt` moved three of its lines; `matrix3.sh` ran them again on the commit's build
  (`proto`) with the same counts in every cell, and only those records are kept.
- `host/loss.ts`, `loss.sh`, `find.ts`: eight parts of which one (7,978 bytes) is larger than a room of 16,384 bytes
  alone, followed to its end. Behind a round that ends with every waiting part paused, the daemon is stopped and
  started again, since the contract says that a start of the daemon ends such a rest.
- `host/table.sh`: the table from the summaries.
- `host/probe-room.ts`: what a build answers to a `work` that holds the prototype's member; `records/probe-room-tip.txt`
  is the tip's answer, `{"request_id":"probe-3","refusal":"malformed_request"}`.
- `host/planted-defects.sh`: three defects planted in the prototype one at a time, each run against the prototype's
  daemon tests; `records/planted-defects.log` is what the tests said.
- `records/table.md`: every cell, one line a run. `records/matrix/`: each run's summary, meter and log, and for four
  runs the lines sent and read. `records/loss/`: the four runs of the large part. `records/void/`: three first runs whose
  offers a daemon that still opened its store answered `unavailable`; the driver now sends such an offer again.

To run one cell with a staged payload and its manifest digest:

```bash
outside/h545-fields/host/run.sh <label> refused 32 1000 32768 240 <payload dir> <manifest digest> <roots dir> <records dir>
```

## What the runs showed

Thirty-two parts of `user` of about 970 bytes each, handed in by one `offer`; a fresh store. Both runs of a cell gave
the same counts; seconds differed by at most 5 percent (0.319 and 0.334 s; 3.698 and 3.730 s).

| Room (bytes) | The host's word | Build | Leases | Calls | Bytes in on the meter | Counted failures | Stored | Seconds to `idle` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| none | | tip | 1 | 1 | 42,128 | 0 | 32 | 0.32 |
| 32,768 | `refused` | tip | 33 | 32 | 483,688 | 32, one on each part | 32 | 1.6 |
| 32,768 | `failed` | tip | 33 | 32 | 483,688 | 0 | 32 | 1.6 |
| 32,768 | `cancelled` | tip | 7 in 120 s | 0 | 0 (294,896 handed out) | 0 | 0, not done | |
| 32,768 | room stated | proto | 2 | 2 | 57,558 | 0 | 32 | 0.34 |
| 32,768 | room stated | a | 2 | 2 | 57,558 | 0 | 32 | 0.35 |
| 16,384 | `refused` | tip | 43 | 32 | 446,988 | 42, two on ten parts | 32 | 3.7 |
| 16,384 | `failed` | tip | 43 | 32 | 446,988 | 0 | 32 | 3.7 |
| 16,384 | `cancelled` | tip | 7 in 120 s | 0 | 0 (294,896 handed out) | 0 | 0, not done | |
| 16,384 | room stated | proto | 7 | 7 | 111,909 | 0 | 32 | 0.37 |
| 16,384 | room stated | a | 23 | 23 | 346,787 | 0 | 32 | 0.63 |

Other backlogs, `refused` on the tip beside a stated room on `proto` (bytes in on the meter, calls):

| Backlog | Room | tip, `refused` | proto, room stated | Ratio of bytes |
| --- | --- | --- | --- | --- |
| 64 parts of 970 bytes | 32,768 | 1,170,638 in 64 calls | 97,142 in 3 calls | 12.1 |
| 128 parts of 970 bytes | 32,768 | 2,762,266 in 128 calls | 194,461 in 6 calls | 14.2 |
| 32 parts of 970 bytes, 64 memories stored before | 32,768 | 793,862 in 32 calls | 61,828 in 2 calls | 12.8 |
| 32 parts of 970 bytes, 64 memories stored before | 16,384 | 436,017 in 32 calls, 64 counted failures | 112,012 in 7 calls | 3.9 |
| 32 parts of 200 bytes | 16,384 | 435,458 in 32 calls | 31,463 in 2 calls | 13.8 |
| 8 parts of 4,000 bytes | 16,384 | 7 stored; the eighth, 16,481 bytes with its 1,388 bytes of stored rows, paused behind 3 counted failures | 125,040 in 8 calls, 8 stored | |

On the prototype's build a host that states no room got what the tip gives, to the byte: `none` 42,128 in one call,
`refused` 446,988 and 483,688, and 793,862 on the store of 64.

The large part (`records/loss/`, each twice with the same counts): on the tip, under `refused`, it was handed out nine
times in pieces of 19,692 to 21,366 bytes, each answered `taken`; behind the third and the sixth the store's row held a
pause of 21,599,997 ms; at the ninth the row was given up (`model_failed`), the daemon's log said "memory capture
source abandoned: model_failed", `workspace show` held 7 memories and the Find by the part's mark gave 0 results. The
host's next `work` answered `idle`. With two starts of the daemon in the place of the two pauses this took 4 min 17 s.
On `proto`, the seven small parts came as one piece of 13,346 bytes, the large part was handed out in no piece under a
room of 16,384 (0 hand-outs, 0 counted failures), and it came as one piece of 20,495 bytes once the host stated a
room of 32,768: 8 memories, 2 calls, 33,841 bytes.

A room smaller than `system` (`records/loss/tip-loss-all-1.loss.log`, `proto-loss-all-1.loss.log`; the same eight
parts, a room of 8,192 bytes, where `system` alone holds 11,043): on the tip every piece was over the room, 51
`refused` were each answered `taken` (657,654 bytes handed out), and at its ninth each of the eight parts was given up:
`workspace show` held 0 memories, the Find gave 0 results for every mark, and the daemon's log held eight lines
"memory capture source abandoned: model_failed", 4 min 17 s behind the `offer` with two starts of the daemon. On
`proto` no part was handed out under that room (eight rows with 0 hand-outs and 0 counted failures, `idle` to the
host), and all eight came as one piece of 21,366 bytes once the host stated 32,768: 8 memories.

The three planted defects (`records/planted-defects.log`): a source that does not fit alone kept in the piece's
window, the room not read into the bound, and a room of 0 taken. Each failed at least one of the three tests of
`crates/daemon/src/outside_h545_room_tests.rs`, and the tree was as committed behind them.

## Limits

One machine and a scripted model: nothing here says how a real model's answers are read, and the bytes of stored
rows in a piece follow from what the script stored. The host counts bytes; a token count differs by model. The
prototype bounds `system` and `prompt` and not `max_output_tokens`. It cuts by the build's own order, so under a small
room a piece carries few stored rows or none, and what that does to duplicates among the stored memories was not
measured (the form `a` keeps the rows and pays for it in calls). It looks at the first 32 sources that wait, so a
queue whose first 32 sources each exceed the room hides the ones behind them. It names no way for a host to learn
that a build takes the member, and the tip refuses a `work` that holds it. The optional statement readings were
off, as by default. The product's own integrations were not wired to state a room.
