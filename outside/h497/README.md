# Outside seat h497 (explore, fields; for the source's statement O3.2)

None of this lands. The seat's bet, findings, result table and result stand in `requests/`, with the lead's answers as
they stood at the seat's end. The runs' tables stand in `records/`, one file a run, and the scripts that made them in
`scripts/`.

## The code

- `crates/daemon/tests/workspace_lifecycle/outside_h497.rs`: nine ignored measurements on the real handler and the
  real Kernel store, and two tests of the prototype that run with the suite.
- `crates/kernel/src/purge_debt.rs`, with a few lines of `open.rs`, `lib.rs` and of `run` in
  `crates/daemon/src/kernel_routes/commit.rs`: the prototype, a purge that a debt drives. It is off unless
  `KernelStore::defer_purges` is called, and nothing outside the seat's tests calls it.

## One command for every table

```
H497_ARM=<landed|none|debt> H497_N=1000 [H497_PERIOD_MS=20] [H497_READER_WAIT_MS=25] \
  cargo test --release --locked -p daemon --all-features --test workspace_lifecycle <test> \
  -- --ignored --nocapture --test-threads=1
```

`landed` is the rule of the tip: one truncating checkpoint inside each request that overwrote a reference. `none`
refuses that checkpoint by the suite's own hook, so that the commit alone is timed. `debt` is the prototype. Each row
that a run prints begins `h497`.

| test | what it prints |
| --- | --- |
| `h497_the_operations_in_turn` | a first hand-in, a hand-in over an earlier one (twice), a hand-in sent again as it stands and a retirement, `H497_N` keys each |
| `h497_changes_far_apart` | hand-ins over earlier ones that come `H497_GAP_MS` apart |
| `h497_what_an_operation_leaves` | the rows and the bytes that each operation adds to the store's file |
| `h497_a_keys_history` | one key handed in `H497_CHAIN` times |
| `h497_other_writes_ahead_in_the_log` | a hand-in over an earlier one behind other callers' commits |
| `h497_a_second_writer_meanwhile` | another caller's memories beside the host's hand-ins |
| `h497_a_reader_holds_the_log` | a reader on an earlier snapshot, with `H497_WAIT_S`, `H497_HOLD_S` and `H497_MEMORIES` |
| `h497_pages_meanwhile` | matching pages of `kernel.read` over the domain beside the host's hand-ins, with `H497_OVER` and `H497_QUERY` |
| `h497_what_a_retired_key_leaves_to_read` | the receipts, the times and the rows of a key behind its retirement |

## The records, by the build that made them

| files | build |
| --- | --- |
| `p1-*`, `p2-held-landed-run1` | the tip `479679e536` with the seat's test file alone |
| `p1-leaves-run2`, `p3-*` | the prototype's first form (a thread as the only payer, no wait for a reader), never committed |
| `p3b-*` | `e925c36c3f`: a thread as the only payer, 25 ms of wait for a reader |
| `p3c-*` | a request pays at the period beside a thread that pays at the same moment, never committed |
| `p3d-*`, `p3e-*`, `r-*`, `p2-held-landed-memories-run1` | `deb821b1b0`: the thread pays two periods behind the debt |
| `f-*` | `95c4e12492`: a debt that stands alone is paid at once; the figures of record |
| `left-*`, `t-*` | `a3b5d832aa`, whose product code is that of `95c4e12492` |
| `q-*` | `f11e2260e7`, the same product code |
| `under-the-rule-run1.txt` | `a3b5d832aa` with an edit of `crates/daemon/tests/support/kernel_daemon.rs` that is not committed: the rule on for every daemon of the suite |
| `q-pages-*-run3`, `-run4`, `-wait60-*` | the seat's last source, whose test `h497_pages_meanwhile` also prints the payer's counts and how long a text stood unpaid |
| `gates-a3b5d832aa.log`, `gates-f11e2260e7.log`, `gates-last.log` | the repository's gates at those commits and at the seat's last source |

The host is x86_64 with 96 cores; the data roots stood on xfs over an NVMe device, where a 4 KiB write with
`oflag=dsync` takes 1.9 ms and an overwrite in place 0.88 ms.
