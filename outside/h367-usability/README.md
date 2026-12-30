# Seat h367 (use, usability; statement O5.4): the contract's road for model work that the host runs

This directory is an outside seat's prototype and its records. It stands on a branch of the seat's own and belongs to
no ticket. Nothing here is built or run by the repository's checks. The one file of this branch outside this directory
is `crates/portable-conformance/examples/scripted_gateway.rs`, the prototype that the seat's first finding names.

The seat walked the road of a host's developer who wants the product's optional model work under the host's own
accounting, deadline and cancellation, from the published documents alone: the Capture section, the client rules and
the caller's actions of `docs/portable-contract.md`, the README's sections on the contract, the conformance crate's
page and the capture case files of `crates/portable-conformance/fixtures-version-2`. The default branch was read at
`e39478d2b`, on x86_64 Linux, on 30 December 2026.

- `host/host.ts`, `host/lease.ts` are the small host, written from the contract's document alone, in TypeScript for
  Bun 1.3.14: one gateway command, Bind, the client rule on when a `capture` may be sent, an `offer`, `work` until
  `idle`, each piece run under the host's own meter, deadline and stop, the `result`, a Find. Every line sent and read
  is printed.
- `host/probe.ts <workspace> <gateway command>` binds with `capture`, `summarize` and `infer` and sends the four
  forms of a `capture` whatever the client rule says, to read what a provider answers.
- `host/walk.ts <case> <gateway command>` runs one case: `happy`, `prose`, `stop-silent`, `stop-empty_output`,
  `stop-outcome`, `bill`, `late`, `noinfer`, `toolpart`, `sentences`. The head of each branch in the file says what the case does.
  The model is a stand-in written by hand from the `system` that the scripted provider's first piece held.
- `implementers/` holds the task of two implementers, who had the two documents and the built prototype alone, and
  under `one/` (Perl) and `two/` (TypeScript) each one's host, diary, run logs and report.
- `readers/` holds the brief of four fresh readers, who had the contract's document and the README alone, the whole
  answer of each, and the lines that they wrote as files for `host/replay.ts <lines file> <gateway command>`, which
  sends a reader's Bind, offer and work and then each tested line on a gateway of its own.
- `v2_through_program.rs` ran version 2's 72 case files on the scripted provider at the interface and behind
  `ThroughProgram`, and `v2_on_build.rs` ran them against the tip's real build behind a launcher of the seat's own
  (`BuildProvider::new`). Each was built as an example of the conformance crate (copied into
  `crates/portable-conformance/examples/` for the build, then taken out again).
- `runs/` holds what each run wrote. `real-*` ran against `eidnara-host gateway` of a release build of `e39478d2b`
  beside a daemon of the same build that was started by hand under a data root of the seat's own; `pinned-probe.out`
  against the pinned build of release 1; `scripted-*` against the prototype `scripted_gateway`; `v2-through-*` are the
  two runs of `v2_through_program.rs`, with the crate's example `client_filter` and with `/usr/bin/env` as the program;
  `replay-*` are the readers' lines on the prototype and on the real gateway; `v2-on-build.json` is the report of
  `v2_on_build.rs`.
  Lines of `scripted-bill.out`, `scripted-overbound.out`, `scripted-sentences.out`, `scripted-toolpart.out` and the
  `replay-*` files are cut at
  700 characters, since a piece's prompt held up to 252,912 bytes. The files name the seat's scratch paths.

To run a case against the prototype:

```bash
cargo build --release --locked -p portable-conformance --example scripted_gateway
PATH=/opt/node/line-24/bin:$PATH bun outside/h367-usability/host/walk.ts happy target/release/examples/scripted_gateway
```

The findings and the result table stand in the seat's requests to the campaign's lead.
