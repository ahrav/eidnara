# Outside seat h499 (explore, fields): the basis of a write

Research of an outside seat of campaign eid-1, for the source's statement O4.3 ("a read whose expected revision is no
longer current reports the change, so a delayed search result is refreshed and never used as current"). It stands on the
seat's own branch `eid-outside/eid-1/outside-h499-fields` and lands in no ticket's tree.

**The question.** The contract reports a change at a Read: a Read of a pair that is no longer current answers `changed`.
What the host does with the text behind a `content` answer is the host's alone (rows 2.6b and 3.2b of
`docs/shared-acceptance-cases.md`), and a `put` "names no pair", so a record that a host writes from pairs it read is
stored whatever became of those pairs between its last Read and the write. A database calls the cure the validation of a
transaction's read set inside its commit (optimistic concurrency control: Kung and Robinson, "On Optimistic Methods for
Concurrency Control", 1981; the read conflict ranges of a FoundationDB transaction; the compares of an etcd transaction).
The Kernel store has that rule already: `kernel.commit` takes mutation tokens, each an object and the snapshot it was
read at, and checks them in the transaction that applies the operations (`check_token` in
`crates/kernel/src/envelope.rs`, `run` in `crates/daemon/src/kernel_routes/commit.rs`). The gateway's `write` sends none
but the one of its receipt look-up. The seat measures the gap on the default branch's tip and prototypes the tokens
handed through the contract.

**The builds.** x86_64 Linux (`uname -m`), 96 cores. Two kinds, each of the tip `afc17cd30a` and of this branch's code
(`f2af1207d3`, which the later commits leave as it is but for tests). (1) `CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true
cargo build --release -p daemon --bin eidnara-host --locked`: the release profile with debug assertions on, which takes
a development payload (the one `crates/daemon/tests/portable_build.rs` starts); evidence `*-tip*` and `*-proto*`. (2)
The plain release build on a production payload (`bun scripts/build-host-payload.ts --release --out <dir> --launcher
<binary> --addon <addon> --inputs-dir target/host-inputs`), started with `--payload-dir` and the manifest's digest;
evidence `*-prod-tip*` and `*-prod-proto*`. The eight locked inputs of (2) came from the repository's release
`eidnara-2026.12.29` (`gh release download`, the file `eidnara-host-linux-x64-gnu-0.1.0.tgz`, checked against its
`SHA256SUMS`; its `payload/` files copied to `target/host-inputs/<sha256>` and checked against the lock, 8 of 8), and
not by `inputs:fetch`; the addon is that release's. One daemon a data root; every gateway is the process
`eidnara-host gateway`, bound at version 2. No model call and no harness take part.

**The prototype** (`crates/portable-contract`, `crates/portable-gateway`).

- A `write` of `memory` may carry `basis`: 1 to 16 pairs of key and revision, no pair twice, beside a `put`, a
  `correct` or a `retire`. An empty list, a seventeenth pair and a basis beside a `refer` are refused as any line out of
  its bounds is.
- The gateway asks for the write's receipt first, so a write sent again answers as its first send did whatever became of
  its basis. Then it reads the head of each pair as a Read does (one lookup of all keys and one read of all heads where
  every pair is current, else each pair as a Read of it). A pair that a Read would not answer with `content` ends the
  write: `changed` with the pair that stands for the first such pair, or `missing`.
- The heads go as the mutation tokens of the write's one `kernel.commit`. The daemon refuses the commit with a conflict
  where a head was replaced or retired behind the snapshot it was read at; the gateway then reads the basis once more and
  answers `changed` or `missing`. Where every pair still reads as current behind a conflict, the refusal names no pair
  and the write answers `unavailable`; no run reached that. A person's mark on a record of the basis moves no token:
  the daemon takes the commit, and the record is written with the mark beside it, as the contract keeps the label
  outside the pair.
- The request digest of a write with a basis covers its pairs: the same `write_id` over another basis is another write.
  A write with no basis keeps its digest, and its line and its answers are as on the tip.

**Files.**

- `rig.ts`: a daemon on a data root of its own, gateways as child processes, the instants of each line. Adapted from the
  rig of the outside seat h478 (`research-outside/h478-result-set/rig.ts` on `eid-outside/eid-1/outside-h478-fields`).
- `stale-read.ts`: for the statement. A correction on one gateway, a Read of the old pair on a second while it is under
  way, and a Read on a third the moment the `written` answer is read.
- `use-race.ts`: against the statement. A host that holds n pairs, reads each and puts a record made from them, beside a
  corrector whose correction of one of the n records is sent at an instant drawn evenly over the host's sequence; the
  modes `rules` (the client rules as they stand), `rules+basis` and `basis`.
- `cost.ts`: the milliseconds and lines of a write over n pairs by the client rules and by the prototype, and of a plain
  `put`, the three in one round in a drawn order.
- `skew.ts`: the write skew of a database, through the contract. Two hosts hold the same two pairs; one corrects the
  first from what the second says, the other the second from what the first says, at nearly one instant.
- `contend.ts`: what the check costs where writers contend. Two to four hosts, each correcting its own record again and
  again from what the others' records say; the sends for one written correction and the longest run of refused sends.
- `edges.ts`: the edges of the member as answer lines.
- `contract-words.md`: the words the contract would take for the member, with the seat's own choices marked as rulings.
- `smoke.ts`: the first run of the rig.
- `evidence/`: `*-tip*` from the tip's build and `*-proto*` from the prototype's, `*-prod-*` from the plain release
  builds on production payloads, `*-seed1*` and `*-seed2*` from two more draws of the instants.

**To run it again.**

```
S=$(mktemp -d "$TMPDIR/h499.XXXXXX")
CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo build --release -p daemon --bin eidnara-host --locked
cd research-outside/h499-basis-at-write
export PATH=/opt/node/line-24/bin:$PATH H499_SCRATCH=$S H499_HOST=$PWD/../../target/release/eidnara-host
bun stale-read.ts evidence/stale-read-proto.json 3000 499
bun use-race.ts evidence/use-race-proto-rules.json rules 400 499
bun use-race.ts evidence/use-race-proto-rules-basis.json rules+basis 400 499
bun use-race.ts evidence/use-race-proto-basis.json basis 400 499
bun cost.ts evidence/cost-proto-run1.json 300 499
bun skew.ts evidence/skew-proto-basis.json basis 400 499
bun edges.ts evidence/edges-proto.json
```

On the tip, `use-race.ts` and `skew.ts` run in the mode `rules` alone and `cost.ts` leaves the prototype's column out.
With `H499_PAYLOAD_DIR` and `H499_PAYLOAD_DIGEST` the rig starts a production payload.

**Limits.** See the seat's requests `OUTSIDE-explore-stale-use-unreported.md`, `OUTSIDE-explore-basis-at-write.md`,
`OUTSIDE-explore-basis-under-contention.md`, `OUTSIDE-explore-result-table.md` and `OUTSIDE-explore-result-table-2.md`:
one host, one daemon, stores of a few thousand records; the
share of races lost follows the seat's own draw of instants and says nothing of a real host's rate; a `changed` answer
does not say which pair of the basis it is for; a correction and a mark that land exactly between the reading of the
basis and the commit are run in the gateway's test over the fixture daemon
(`crates/daemon/tests/portable_gateway/write_effects.rs`), since the rig's races do not tell that moment from the one
ahead of the reading; a merge of two records into a third was not run; the contract document and the conformance suite
are unchanged.
