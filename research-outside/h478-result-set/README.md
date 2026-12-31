# Outside seat h478 (explore, fields): the result of a Find as something to expect

Research of an outside seat of campaign eid-1, for the source's statement O4.3. It stands on the seat's own branch
`eid-outside/eid-1/outside-h478-fields` and lands in no ticket's tree.

**The question.** The contract gives one record an expected revision: a Read of a saved pair answers `content`,
`changed` or `missing`. A Find's result as a whole has nothing to expect. A database calls what follows a phantom, and
HTTP (an ETag on a collection, `If-None-Match`, 304), NFS (a directory's change attribute), DNS (a zone's serial) and
etcd (the store's revision on every answer) each give the whole set one state to compare. The kernel store of this
product has that rule inside already (`KernelStore::changed_since`, which the daemon's kept lists read). The seat
measures the gap on the default branch's tip and prototypes the rule handed through the contract to the host.

**The builds.** x86_64 Linux, 96 cores. `CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo build --release -p daemon
--bin eidnara-host --locked`: the release profile with debug assertions on, since only such a build takes a development
payload (the one `crates/daemon/tests/portable_build.rs` starts), and the production payload was not built on this
host. The tip is `ea0815e01d`; the prototype's first form is commit `26772454ce` and its second form the branch's head.
One daemon a data root by `eidnara-host start --payload-dir <development payload>`; every gateway is the process
`eidnara-host gateway` bound at version 2. No model and no harness take part.

**The prototype** (`crates/`, 330 lines added and 17 removed in 8 source files, comments among them, and 7 lines in 5
test files).

- A Find may carry `expected_state`, a string of at most 128 bytes; the empty string asks for the word alone. Its
  found answer then carries `state`, the word of the state it searched.
- A Find whose `expected_state` is a word of its binding, behind which nothing that the binding may be served has
  changed, is answered with no results, the outcome `unchanged` for each source, and the `state` to expect from then
  on. No record is read. Every other Find is answered whole, as before, with its new `state`.
- The word holds the store's commit sequence at the scan under a mask, a digest of it with the workspace's root and
  the principal, and, where a result is a rejected approach with an `Expires at`, the earliest such instant behind a
  full stop; a word whose instant has come is answered whole.
- The gateway asks the daemon by `kernel.read` with an empty `object_ids` and `since`; the daemon answers from
  `KernelStore::changed_since_under`, which reads the change events behind the state and counts a commit where one of
  its events names a decision or an observation under the route's two scopes, or names no scoped row at all.
- Served on a version 2 binding whose every requested source is a source of memory. The first form (`26772454ce`)
  compared the store's one commit sequence and was dropped for what `neighbor.ts` shows.

**Files.**

- `rig.ts`: a daemon on a data root of its own, gateways as child processes, the bytes and the time of each line.
- `held.ts`: the refresh of a held result by the client rules (a Read of each pair, follows, a new Find behind
  `missing` or `outdated`).
- `phantom.ts`: eleven kinds of change between a Find and the use of its result, one workspace each. `H478_EXPECTS=1`
  adds the prototype's column.
- `task.ts`: the conformance crate's example `resumed_task`, unchanged, with one `put` between its halves.
- `histories.ts`: 300 generated histories of one to three changes (seed 478), the client rules' refresh, a new Find
  and the prototype side by side.
- `neighbor.ts`: what the word must not do: puts of another workspace, puts of the same one, and waits.
- `seed.ts`, `cost.ts`: stores of 10^3, 10^4 and 10^5 records and, on each, a new Find, the Reads of the held pairs,
  the Find with its expected state and a Find with no term, 30 rounds, run twice.
- `behind.ts`: the Find with its expected state while 0 to 5,000 puts of a neighbour stand behind the state.
- `smoke.ts`: the first run of the rig.
- `evidence/`: `*-tip*` from the tip, `*-t1*` from the first form, `*-t2*` from the head.

**To run it again.**

```
S=$(mktemp -d "$TMPDIR/h478.XXXXXX")
CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo build --release -p daemon --bin eidnara-host --locked
cd research-outside/h478-result-set
export PATH=/opt/node/line-24/bin:$PATH H478_SCRATCH=$S H478_HOST=$PWD/../../target/release/eidnara-host
H478_EXPECTS=1 bun phantom.ts evidence/phantom-t2.json
bun histories.ts evidence/histories-t2.json 300 478
bun neighbor.ts evidence/neighbor-t2.json 20
bun seed.ts c-n10000 10000 4 && H478_EXPECTS=1 bun cost.ts c-n10000 evidence/cost-t2-n10000-run1.json 30
bun behind.ts c-n10000 evidence/behind-t2-n10000.json 30
```

On the tip, leave `H478_EXPECTS` out; `histories.ts`, `neighbor.ts` and `behind.ts` need the prototype. A seeded root
keeps its daemon up; stop it with the build's own `eidnara-host stop` under the rig's environment (`envOf` in `rig.ts`).

**Limits.** See the seat's requests `OUTSIDE-explore-added-record-not-reported.md`, `OUTSIDE-explore-expected-state.md`
and `OUTSIDE-explore-result-table.md`: the build, the sizes, what the prototype leaves open (the word names no store and
is masked, not encrypted; a cap of 4,096 commits; a changed label, a merge, a fold and an erase were not run).
