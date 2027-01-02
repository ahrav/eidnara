# arena-payload-copies-keep-the-address-derived-atomic-shape

Baseline: `913234433ae36a80a6e22c6aac14c7f9aab74386`, 2026-09-10. The
evidence trail links below point at that commit; the investigation log links
point at HEAD.
The [scope and provenance](../catalog.md#scope-and-provenance) apply here.

## Discovery trigger

The audit counts one zero-fill plus one copy per inbound frame in `to_vec` and
one atomic-wise copy per outbound frame in `copy_in`, and proposes a
`memcpy` or an uninitialized destination. Both proposals touch the crate's
verification boundary: the byte-width discipline that turns a concurrent peer
store into stale data instead of a data race, and the initialization proof
that keeps uninitialized process memory out of a payload.

## Evidence trail at the baseline

- [`LeaseSpan`][span-doc] has no `&[u8]` accessor; its `new` contract at
  [`:25-33`][span-safety] requires that no `&[u8]` or `&mut [u8]` is formed
  over the bytes and that a concurrent writer use the span's exact base and
  length, because a shifted range assigns another width to shared bytes.
  [`as_mut_ptr`][span-ptr] is documented for exclusive pre-commit writes only.
- [`AccessShape::of(address, len)`][shape] derives `head`, `words`, and
  `tail` from the absolute address and length alone, so two parties on the
  same range agree on every byte's width.
- [`copy_out`][copy-out] and [`copy_in`][copy-in] partition the range by the
  shape and use `AtomicU8`/`AtomicU64` relaxed loads and stores; each carries
  a `SAFETY` comment that the shape partitions exactly the range, every word
  start is 8-aligned and in bounds, and the caller keeps the range valid with
  no Rust reference over it. [`read_byte`][read-byte] and [`checksum`][checksum]
  use the same shape; [`copy_to`][copy-to] refuses a destination whose length
  differs from the span's.
- [`to_vec`][to-vec] allocates `vec![0u8; self.body_len]` at
  [`:331`][to-vec-fill], then for each span takes `bytes.get_mut(cursor..end)`
  and calls `copy_to`; a span that overruns returns `LengthMismatch`, and a sum
  short of `body_len` returns `LengthMismatch` at [`:328-348`][to-vec]. Every
  early `Err` leaves the `Vec` unobservable; the zero-fill makes every byte
  initialized before the first copy.
- The ring forms spans through [`LeaseSpan::new`][ring-span] with a `SAFETY`
  comment that no `&[u8]` over the arena is ever formed in the crate, and
  writes reservations through [`write_reservation`][write-res], whose
  `SAFETY` comment names `copy_in` and exclusive ownership until commit.
- On the host, [`receive_one`][receive-to-vec] calls `to_vec` on every inbound
  frame; `publish_owned` and `ReservationWriter` write through
  [`ProducerReservation::write`][res-write] to `write_reservation` on every
  outbound frame.
- [`AGENTS.md`][agents] names unsafe code in the crate a verification
  boundary and requires the Miri and Valgrind commands from `ci.yml`. The
  [Miri job][ci-miri] runs `lease::` and `backend::ring::miri` tests; the
  [Valgrind job][ci-valgrind] runs `shm-transport --test ring` under memcheck.
- Tests:
  [`copy_in_then_copy_out_round_trips_at_every_alignment_and_length`][t-roundtrip]
  (16 offsets x 16 shifts x 40 lengths),
  [`read_byte_agrees_with_copy_to_at_every_alignment`][t-readbyte], and
  [`span_reads_tolerate_a_concurrent_writer`][t-concurrent], which spawns a
  same-shape `copy_in` writer against `read_byte`, `copy_to`, and `checksum`,
  with 4 rounds under Miri and 64 natively.
- The shm-transport catalog's [no-reference record][shm-noref] owns the
  general prohibition; this record adds the copy shape and the `to_vec`
  initialization clause.

## Failure scenario

A `memcpy` replacement forms a `&[u8]` or `&mut [u8]` over peer-writable
memory, a data race the peer can trigger at will. A copy that uses another
partition than `AccessShape::of` makes the host and peer disagree on a byte's
width, a mixed-size data race that Miri flags and the hardware may tear. A
`to_vec` that allocates with capacity and `set_len` or `MaybeUninit`, then
returns `Err` after a partial copy or after a span-length mismatch, either
leaks the partially written buffer into the handler or must prove per span
that every byte below `cursor` was written before the `Vec` is observable.

## Timing windows and dependencies

The peer may store into a leased span at any time; the property is about the
shape of concurrent accesses, not their order. The `to_vec` clause is
sequential: every span-length check runs per span, so an initialization proof
without the zero-fill depends on those checks, and on `copy_to`'s exact-length
refusal, running before any byte is exposed.

## What a test must construct

Under Miri: a `to_vec` over a lease whose span lengths do not sum to
`body_len`, both short and long, asserting `Err(LengthMismatch)` and no
uninitialized read; a span starting at each of the eight word offsets; the
existing concurrent-writer thread test. Natively and under Valgrind: the ring
integration tests. Any replacement copy must be added to the sets the
[Miri job][ci-miri] filters on. The
[ring checks](../existing-checks.md#ring-arena-and-direct-frame) hold the
three lease tests and both CI jobs; none covers mismatched span lengths.

## Investigation log

The catalog record lists no open questions. One question was checked while
tracing the initialization clause.

### Q: Does any `to_vec` error path expose a partially written buffer?

- Sources examined: [`to_vec`][to-vec], [`copy_to`][copy-to],
  [`copy_out`][copy-out].
- Findings: `to_vec` owns `bytes` locally and returns it only on `Ok`. The
  zero-fill at [`:331`][to-vec-fill] initializes every byte before any copy;
  `get_mut` bounds each span and `copy_to` refuses a length mismatch, so no
  path returns `Ok` with a byte `copy_out` did not write.
- Missing evidence: None at HEAD; the clause is about the replacement.
- Conclusion: resolved with answer - no path at HEAD exposes uninitialized or
  partial bytes; a zero-fill-free replacement must re-establish that per span.

### Q: What does the zero-fill-free `to_vec` rest on?

- Sources examined: [`to_vec`][head-to-vec],
  [`copy_to_uninit`][head-copy-to-uninit], [`copy_out`][head-copy-out], and
  [`copy_out_uninit`][head-copy-out-uninit] in
  `crates/shm-transport/src/lease.rs` at HEAD.
- Findings: `to_vec` reserves `body_len` bytes of capacity, copies into that
  spare capacity through `copy_to_uninit`, and calls `set_len` only after it
  returns `Ok`. `copy_to_uninit` refuses a destination of another length
  before writing. `copy_out_uninit` writes every byte of the range
  `AccessShape::of` partitions and stores only initialized values, so
  `copy_out` passes an initialized slice through it. `to_vec` forms one span
  of exactly `body_len`, so the multi-span mismatch this record anticipated
  cannot occur through it; the mismatch is witnessed at `copy_to_uninit`.
  Under Miri, skipping one head byte, one word, or one tail byte in
  `copy_out_uninit` fails
  `copy_out_uninit_initializes_every_byte_at_every_alignment_and_length` as an
  uninitialized read.
- Missing evidence: None for the initialization clause. No retained
  before-and-after measurement exists; the catalog owns none, so no payoff
  figure is claimed here.
- Conclusion: resolved with answer - the change stays; every exposed byte is
  written by `copy_out_uninit` before `set_len`.

### Q: Do the aarch64 SIMD step kernels keep the address-derived shape?

- Sources examined: [`copy_out_uninit`][head-copy-out-uninit],
  [`copy_step_out`][head-copy-step-out], [`copy_in`][head-copy-in], and
  [`copy_step_in`][head-copy-step-in] in `crates/shm-transport/src/lease.rs` at
  HEAD; Arm ARM DDI 0487 B2.2.1, "Requirements for single-copy atomicity".
- Findings: both copies move the shape's word region in 32-byte steps of four
  aligned words. On aarch64 outside Miri, a step is one `ldp q` and one
  `stp q`. B2.2.1 treats a 128-bit SIMD&FP read or write at a 64-bit-aligned
  address as a pair of single-copy-atomic 64-bit accesses and treats each
  register of a load or store pair separately; that is the access a relaxed
  `AtomicU64` load or store compiles to, so every arena word keeps the address
  and width `AccessShape::of` assigns. With FEAT_LS64WB, B2.2.1 treats a
  32-byte-aligned SIMD&FP pair to Normal Write-Back Shareable memory as one
  256-bit single-copy-atomic access. Single-copy atomicity is defined over
  overlapping accesses of any size: a load that returns any byte of an
  overlapping store returns every overlapped byte from that store or later,
  so the wider access still reads or writes each overlapped 64-bit word
  whole, and a same-shape `AtomicU64` access on the other side still observes
  stale or current words, never torn ones. `copy_out_uninit` copies up to
  three leading single words so each step load starts on a 32-byte boundary.
  Miri and every other target, x86-64 included, run the portable `AtomicU64`
  step definitions. The uninitialized-copy test runs 32
  shifts, which reach every head length and every leading-word count, at every
  length through two full steps and three single words; outside Miri it also
  copies into a sentinel-filled buffer. Storing only the low register of
  either aarch64 step fails four or five lease tests natively; the
  concurrent-writer test stops its writer through a drop guard, so that failure
  ends the test instead of leaving the scope waiting, and it checks that every
  word it copies holds eight equal bytes. A lead of any length up to the word
  count is correct, since it changes only how words group into steps.
- Missing evidence: x86-64 runs scalar `AtomicU64` steps with the same lead
  split. The CI job `arm64-tests` runs the lease tests on aarch64. No retained
  before-and-after measurement exists; the catalog owns none, so no payoff
  figure is claimed here. A faster cross-core reader can raise the cost of
  the producer's next write, and a Node peer writes inbound frames in
  production.
- Conclusion: resolved with answer - the step kernels keep the shape at the
  hardware level, the portable steps remain the Miri-checked definition, and
  the CI job `arm64-tests` runs the aarch64 kernels natively.

[agents]: ../../../../../crates/shm-transport/AGENTS.md
[span-doc]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/crates/shm-transport/src/lease.rs#L10-L13
[span-safety]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/crates/shm-transport/src/lease.rs#L25-L33
[span-ptr]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/crates/shm-transport/src/lease.rs#L49-L52
[read-byte]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/crates/shm-transport/src/lease.rs#L62-L82
[copy-to]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/crates/shm-transport/src/lease.rs#L84-L93
[checksum]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/crates/shm-transport/src/lease.rs#L95-L123
[shape]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/crates/shm-transport/src/lease.rs#L134-L156
[copy-out]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/crates/shm-transport/src/lease.rs#L176-L206
[copy-in]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/crates/shm-transport/src/lease.rs#L208-L235
[to-vec]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/crates/shm-transport/src/lease.rs#L328-L348
[to-vec-fill]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/crates/shm-transport/src/lease.rs#L331
[t-roundtrip]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/crates/shm-transport/src/lease.rs#L475-L506
[t-readbyte]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/crates/shm-transport/src/lease.rs#L543
[t-concurrent]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/crates/shm-transport/src/lease.rs#L581-L619
[ring-span]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/crates/shm-transport/src/backend/ring.rs#L2060-L2068
[write-res]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/crates/shm-transport/src/backend/ring.rs#L2388-L2419
[res-write]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/crates/shm-transport/src/backend/ring.rs#L2519-L2531
[receive-to-vec]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/crates/host-runtime/src/ring_transport.rs#L731-L736
[ci-miri]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/.github/workflows/ci.yml#L597-L635
[ci-valgrind]: https://github.com/ahrav/eidnara/blob/913234433ae36a80a6e22c6aac14c7f9aab74386/.github/workflows/ci.yml#L637-L669
[shm-noref]: ../../../shm-transport/catalog.md#no-rust-reference-over-peer-writable-payload
[head-to-vec]: ../../../../../crates/shm-transport/src/lease.rs#L481
[head-copy-to-uninit]: ../../../../../crates/shm-transport/src/lease.rs#L99
[head-copy-out]: ../../../../../crates/shm-transport/src/lease.rs#L211
[head-copy-out-uninit]: ../../../../../crates/shm-transport/src/lease.rs#L229
[head-copy-step-out]: ../../../../../crates/shm-transport/src/lease.rs#L280
[head-copy-in]: ../../../../../crates/shm-transport/src/lease.rs#L318
[head-copy-step-in]: ../../../../../crates/shm-transport/src/lease.rs#L359
