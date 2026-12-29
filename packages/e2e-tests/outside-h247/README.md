# outside-h247: specimens of the ways to say a rule

A measurement of the outside seat h247 (explore, fields) of the campaign eid-1. It is no test of the suite and lands
with no ticket. Every message in it is made up, and the model is scripted: no count here is a count over real messages.

## What it does

`lib.ts` holds 19 classes of message with 44 made-up rules, each rule with a token of its own (`kq01` to `kq58`), and the
scripted model: it proposes every rule that a user's message shows it, as the user's own lasting statement, and names
`replaces` for a correction. `pi.ts` and `oc.ts` type one class into a Pi session (RPC mode) or an OpenCode session
(`opencode serve`) over a release build of the daemon's fixture, with one daemon and one data root a run, then open the
project's next session and read the `<project-memory>` block of its first request. Each run writes one record:
what the model was shown, its answers, the stored rows, the block, `eidnara_search`'s answer for each token and what the
person was told.

## How to run it

In a checkout whose fixture and plugins are built (`cargo build --release -p daemon --example direct_host_fixture
--features direct-host-fixture --locked`, `cargo build --release -p shm-native --locked`, the library copied to
`packages/shm-native/shm_native.node`, `bun install --frozen-lockfile`, `bun run build`), with this directory copied
into its `packages/e2e-tests`:

```
outside-h247/one.sh <scratch> <tree> <pi|oc> <class> <out>      # one class, one harness
outside-h247/all.sh <scratch> <tree> <out>                       # every class, six runs at a time
bun outside-h247/table.ts <runs> <build> [<build> ...]           # the table of <runs>/<build>/*.json
outside-h247/bisect.sh <scratch> <clone> <good> <bad> <pi|oc> <class> <token>
```

`<scratch>` is a directory of the seat's own that holds the trees; a run's daemon and harness live under `<scratch>/t`.
The bisect walks the first-parent line, builds each commit, and answers by whether the token stands in the block.

## What stands in `results`

- `table.md`: the table of class by build and harness for the default branch of 19 December (`61dd39f4e`, d19), the
  release `eidnara-2026.12.27` (`9bf1e8da9`, r27), the release `eidnara-2026.12.28.4` (`a932e6fb7`, tag) and the tip
  (`012d425fa`), run on 29 December 2026 on an x86_64 host with Pi 1.10.0 and OpenCode 1.19.6.
- `records.tar.xz`: every run's record. `run1` and `run2` are two runs of the tag and the tip; `run2` also holds d19,
  r27 and the prototype's probes; `run3/proto` is the whole suite on the prototype as committed in `b7c71dfdd`, and
  `run4` a second run of d19 and r27.
- `bisect/`: the steps and decisions of four bisects (bis1: kq14 in OpenCode; bis2: kq26 in Pi; bis3: kq11 in Pi; bis4:
  kq07 in Pi).
- `opencode-plugin-logs-tip.tar.xz`: the OpenCode plugin's log of a third run of every class at the tip.
- `unit-test-logs.tar.xz`: the daemon's tests with and without the prototype: the two new tests on the tip's code
  (both fail) and with the prototype (both pass), `cargo test -p daemon --lib memory_capture` (337 passed), and
  `cargo nextest run --profile ci -p daemon --lib` on each tree by itself (4,395 passed at the tip, 4,397 with the
  prototype) and side by side (one test of the tip fails on both trees under that load, and passes alone).

## The prototype beside it

The commits `b7c71dfdd` and `19b7b595e` of the branch change `crates/daemon/src/memory_capture.rs`: a statement's record is
keyed by its composed form (Unicode NFC), so a rule typed again in another form of the same letters is the stored rule.
The classes `unicode-repeat` and `unicode-rejected` measure it.
