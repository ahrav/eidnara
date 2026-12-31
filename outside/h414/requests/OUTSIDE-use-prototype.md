OUTSIDE use: prototype, a report names what stood between the suite and the build, and the README says when a program in a gateway's place ends

## What I need

Nothing. This is an outside seat's finding for the lead: two prototypes on the seat's branch, for two of its findings.

## What I have

Seat h414 (use, usability; O4.4), host x86_64, branch `eid-outside/eid-1/outside-h414-usability`, cut from the default branch at `48b3349841`. No pull request.

**Prototype 1, `dd71b333a8`, for `OUTSIDE-use-program-road-holds-no-client`** (6 files, +74 −1, all in `crates/portable-conformance`). `Provider::through` names what stood between the suite and the build: nothing at the interface, and one entry for each client or client's program, the one nearest the build first, with the variations under which its far ends wrote the answer lines. `Report::through` carries it, and is left out of the JSON where it is empty.

The table's thirty cells made anew on the prototype (`outside/h414/records/prototype-run-1/table.tsv`, 3 min 40 s): every count is the count of the two runs of record at the tip. The reports of the six runs at the interface keep their bytes (the same six digests: `2fd596f58250`, `b413c8f4e970`, `12402ed839da`, `cd33e92d42d1`, `41f5cd7594f4`, `0592623de647`). The others now say what they are:

```
release.scripted.interface        through: (no member)
release.scripted.client           through: ["program"]
release.scripted.no-client        through: ["program"]
release.scripted.client-varied    through: ["program, varied: Order, Space, Escapes, Members, Words, Entries, Discarded, Unreadable, OutOfBounds, Unfit"]
```

So of the four reports that were one file at the tip, the run at the interface, the plain run through a program and the varied run are three files. The plain run of a client and of no client stay one file, and should: that run holds a program to nothing, and the member says so by naming no variation. A reader of a kept joint result can then ask for the one that names the variations.

Checked on this host: `cargo test --locked -p portable-conformance` (351 tests in 15 programs, exit 0), `cargo clippy --locked -p portable-conformance --all-targets --all-features -- -D warnings` and the same for `-p daemon` (exit 0 each), `cargo fmt --check -p portable-conformance` (no line). The new test, `a_report_names_the_program_it_ran_through_and_the_variations_of_that_run` (0.03 s), rejects a report that names a varied run as a plain one and one that names the outer client alone; I made each as a one-line change and saw the test fail on it (`left: ["program"] right: ["program, varied: Order, Space"]`, `left: ["client"] right: ["program, varied: Order, Space", "client"]`).

What it leaves open: a program in a gateway's place is behind the provider's launcher, where the suite cannot see it, so `through` is empty there (`version-2.tip-place.client-ends`: no member) and the report's `build` is the launcher's digest; the README's sentence "three of its members name what ran" would become four; the README's block would still have to call `.varied(Variation::ALL)` for the member to name anything. The prototype does not touch the README for this.

**Prototype 2, `c74ed9fd69`, for `OUTSIDE-use-gateways-place-two-readings`** (2 files, +12 −3: the README's paragraph on a program in a gateway's place and the last bullet of the page of `ThroughProgram`; no code). The two texts said "ends as a gateway ends, with 0 at the end of its input and 1 behind a lost daemon". They now say that the program ends once its own gateway has ended behind a lost daemon, at that end, writes no answer of its own behind it, and that a program that serves on there, as the example `client_filter` does, has the release's results and fails four of version 2's files, which they name. `bun scripts/check-doc-anchors.ts HEAD^1` reads "no citation fails"; `cargo fmt --check` is silent.

The runs behind it: in the gateway's place on the real build of the tip, version 2's directory with the program that serves on gave 37 passed and 4 failed in 6 whole runs of 6, and with the program that ends with its gateway 41 and 0 in 4 of 4 (`records/walk`, `records/run-1`, `records/run-2`, `records/prototype-run-1`).

What it leaves open: the other way to close the finding, in the files or in the build provider, and a lane that runs version 2's directory with a client in a gateway's place. The tree has no client of version 2 that is a program (the contract crate's client has no `write` and no `capture`), so such a lane needs one first; `outside/h414/second/filter.ts` is one in TypeScript.

**Added at 07:35 UTC: prototype 1 in the README's words, `bae6204875`** (1 file, +11 −2; no code). The README's block for a client's program now calls `.varied(portable_conformance::Variation::ALL)`, which the crates at the tag `contract-release-1` hold too; a paragraph under it says that the plain run passes whatever stands in the program's place and that the varied run is the one that holds a client; and the paragraph on the report names `through`. `bun scripts/check-doc-anchors.ts HEAD^1` reads "no citation fails". No test reads these lines of the README.
