# Outside seat h705 (attack, faults): the disk that lies once

Not for a ticket's tree: this directory stands on the seat's own branch `eid-outside/eid-1/outside-h705-faults` alone.
These are the programs and the rows of one outside seat's bet of 2 January 2027 on the default branch at
`82266fc3867a48761d4e347161375b82691a5d8a`, on an x86_64 Linux worker. No model is asked: on the capture road a
scripted function stands in the host's place.

The walks drive a real `eidnara-host` daemon of this checkout's debug build (a development payload, as
`crates/daemon/tests/support/held_calls.rs` makes one) under a data root of their own, through `eidnara-host gateway`
under version 2 of the portable contract and through the operator's `workspace erase-record`. The scene and the
gateway follow the driver of the outside seat h676 (`outside/h676-faults/lib.ts` on its branch).

## The library

`syncshim.c` stands between the daemon and its C library. The daemon's launcher hands its child `HOME` and the XDG
variables alone, so the library is linked into the program ahead of libc, as the outside seat h696 linked its clock
library, and reads its orders from `$HOME/h705`:

```bash
cc -O2 -fPIC -shared -o "$ROOM/syncshim.so" outside/h705-faults/syncshim.c -ldl -lpthread
H705_SHIM="$ROOM/syncshim.so" cargo rustc --locked -p daemon --bin eidnara-host -- -C linker="$PWD/outside/h705-faults/cc-shim"
cp target/debug/eidnara-host "$ROOM/eidnara-host-shim"     # the same objects, one more library
cargo build --locked -p daemon --bin eidnara-host           # the plain program is back
export H705_BIN="$ROOM/eidnara-host-shim" H705_SCRATCH="$ROOM"   # a short path: a data root is at most 84 bytes
```

What it does to one call, once (the head of `syncshim.c` gives the orders' form):

- `eio`: one `fsync` or `fdatasync` answers `EIO` and makes no sync; the file is given the bytes it held behind its
  last sync that was really made, and zeros from there to its end, as a file reads whose unwritten pages Linux dropped
  and marked clean. The next sync answers well. A directory keeps its names.
- `lie`: one sync answers well and does nothing; every later sync call waits and never returns; the driver ends the
  daemon with SIGKILL and puts that one file back to the bytes of its last real sync (none where it had none). Every
  other file keeps all its bytes, which is the best a power cut leaves them.
- `rzero`, `rold`, `reio`: one `read` or `pread` of a file under the data root answers zeros, the bytes of the file's
  copy of "yesterday", or `EIO`.

What it does not reach: a sync made by a raw system call (the lifecycle and run files under `eidnara/lifecycle` and
`eidnara/run`, which `rustix` syncs without libc; `strace-count.ts` counts them beside the library), a read through a
memory mapping (the kernel store's pooled readers), a name that a lost directory sync takes back, a write that lands
in part, and a real device.

## The walks

```bash
PATH=/opt/node/line-24/bin:$PATH bun outside/h705-faults/smoke.ts "$ROOM/c/s0"            # the sync calls of a start and a put
PATH=/opt/node/line-24/bin:$PATH bun outside/h705-faults/walk.ts record put                # the calls of one operation, no fault
PATH=/opt/node/line-24/bin:$PATH bun outside/h705-faults/walk.ts case erase eio 16         # one case: its row goes to $H705_OUT
outside/h705-faults/run-cases.sh cases.txt rows.jsonl 14                                   # a list of "<op> <mode> <n>", 14 at a time
PATH=/opt/node/line-24/bin:$PATH bun outside/h705-faults/analyze.ts rows.jsonl all         # one line a row, and the counts
PATH=/opt/node/line-24/bin:$PATH bun outside/h705-faults/rwalk.ts wal rzero 341            # one wrong read inside a start
outside/h705-faults/run-rcases.sh rcases.txt rows-read.jsonl 28
PATH=/opt/node/line-24/bin:$PATH bun outside/h705-faults/ranalyze.ts rows-read.jsonl all
PATH=/opt/node/line-24/bin:$PATH bun outside/h705-faults/walmap.ts rows-read.jsonl        # the map of the log's reads
PATH=/opt/node/line-24/bin:$PATH bun outside/h705-faults/replay-wrong-read.ts "$ROOM/c/rp1" rzero 5   # one case, every word
PATH=/opt/node/line-24/bin:$PATH bun outside/h705-faults/mwalk.ts msw rzero 100            # one wrong read of the memory store's log
outside/h705-faults/run-mcases.sh mcases.txt rows-ms.jsonl 32
PATH=/opt/node/line-24/bin:$PATH bun outside/h705-faults/manalyze.ts rows-ms.jsonl
PATH=/opt/node/line-24/bin:$PATH bun outside/h705-faults/replay-waiting-rule.ts "$ROOM/c/rw1" rzero 190
PATH=/opt/node/line-24/bin:$PATH bun outside/h705-faults/summary.ts rows/sync-eio.jsonl <(cat rows/sync-lie.jsonl rows/sync-first.jsonl)
```

`walk.ts`: operations `put`, `correct`, `erase`, `offer` and `capture` (a typed rule handed in, and its result),
`start` (a start over a store that holds a rule),
`first` (a first start) and `stop` (a clean stop, with a typed rule waiting); modes `eio` and `lie`; `<n>` is the n-th
sync call of the daemon from the operation's begin, and a fourth word names the end of the path whose n-th sync is
meant (`walk.ts case stop lie 1 context/store.db`).
A row holds what the caller was told, what a fresh binding reads and finds under the same daemon (`live`) and under a
daemon started behind a SIGKILL (`after`), the same request sent again (`again`), and the files that hold each marker
word. `rwalk.ts`: families `wal`, `db`, `dbe` and `ack` (its head says what each store holds); `<n>` is the n-th read
that the starting daemon makes of the family's file. `mwalk.ts`: families `msw`, `msd`, `msi`, `msdb`, `lease`
and `art`, the same for the memory store's files behind a rule that waits on the capture road.

## The rows

`rows/` holds the seat's own runs of 2 January 2027, one JSON line a case: `sync-eio.jsonl` and
`sync-lie.jsonl` (108 each: put, correct, capture, erase, start), `sync-first.jsonl` (84), `sync-stop.jsonl` (44),
`sync-offer.jsonl` (6),
`read-kernel.jsonl` (1,434:
`wal`, `db`, `dbe`, `ack`), `read-kernel-second-start.jsonl` (29), `read-memory-store.jsonl` (874) and `read-memory-store-2.jsonl` (326), with
the runs of no fault in `record.jsonl`. `replay/` holds the transcripts of the two findings in which the build itself
destroys what it had accepted behind one wrong read inside a start:

- `kernel.sqlite-wal`, read wrong once when the writer reads it, behind the comparison with `acknowledged-commits`:
  the log is left with no bytes and the store is refused at every later start (`wrong-read-frame5.txt`, its control,
  the same read failed with `EIO`, the wrong read between a rule and its correction, between a rule and its
  retirement, and the two runs on the prototype's build).
- `store.db-wal`, read wrong once at the start: a rule that was handed in and accepted is in no file, and `status`
  reads `healthy` (`waiting-rule-wrong-read-frame190.txt`, its control and the same read failed with `EIO`).

The branch also holds, for each of the two, a failing test in the tree's own form and a prototype under which it
passes and the same walk through the daemon loses nothing:

- `crates/kernel/tests/kernel_open.rs`,
  `a_log_that_reads_wrong_behind_the_comparison_with_its_record_is_refused_and_left_as_it_is`, and 18 lines in
  `crates/kernel/src/open.rs`: the writer's own newest commit is compared with the record ahead of its first write,
  and a writer that is refused closes with no checkpoint.
- `crates/storage/src/lib.rs`, `a_log_that_reads_wrong_behind_the_inspection_is_not_opened_as_the_shorter_store`, and
  44 lines in the same file: the engine's account of the log at the inspection (24 bytes of the header of the log's
  index) is compared with its account at the open, ahead of every write.

`rows/read-memory-store-prototype.jsonl` and `rows/read-kernel-prototype.jsonl` hold the walks on the prototypes'
build. Neither prototype has had a review, and beside the two crates' own tests no check of the workflow was run on
them. The seat's requests (`OUTSIDE-attack-…`) hold the findings and the table.
