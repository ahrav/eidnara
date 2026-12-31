OUTSIDE use: the README's joint run names none of its three, green or red, and prints 37 cases to say that one failed

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h381 (use, ergonomics; O4.4). Host x86_64, rustc 1.98.1. README of the default branch at `33bded449b`, section "The contract release's pinned build"; the crates at the tag `contract-release-1` (`9e3cff10a6`), as that section gives them to a second repository; the pinned build `560a3d1a…5b13`. I sat in the seat of the second repository's engineer with the README alone: a new crate whose `Cargo.toml` holds the README's two dependency lines, and one test whose body is the README's block, typed as written (`tests/d2.rs`). Records: `~/research/outside/h381/` on the seat's host and, once pushed, `outside/h381/records/` on `eid-outside/eid-1/outside-h381-ergonomics`.

**What I saw.**

1. Green, `cargo test --test d2`, the whole of what the door prints behind cargo's build lines:

```
running 1 test
test the_readme_block_as_written ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.77s
```

Of the three names (host revision, Eidnara build, contract version) the engineer holds 0: the block drops the report and removes the data root, and nothing stands on disk. The joint test ran, and its result names nothing.

2. Red. A launcher of my own over the unpacked pinned build changes one text in a gateway's answers (`sed -u 's/echo foxtrot/echo foxtrap/'`), given to `BuildProvider::new` in a `Launch`, as the README names it for a launcher of one's own; the rest of the block is unchanged (`tests/d2red.rs`). `cargo test --test d2red` prints 210 lines, 8,374 bytes. The panic's text is the `{:#?}` of `report.cases`, all 37: 30 `Pass`, 6 `NotServed`, 1 `Fail`. The one failure stands in 9 of those lines:

```
    CaseReport {
        name: "find returns a seeded memory with complete coverage, and read of its pair returns its text and provenance",
        result: Fail {
            step: Some(
                4,
            ),
            reason: "the content is not the memory's text",
        },
    },
```

Counts over the 210 lines: `contract_version` 0, the build's identity 0, `host_revision` or the string given as it 0, the case's file `round-trip.json` 0, the text that came (`foxtrap`) or was expected (`foxtrot`) 0. The person who must say "release 1's pinned build failed this case against host X" has to run again with code of their own.

3. The block for a client that is a program prints `println!("{report:#?}")`. Green, cargo's capture hides it: the same three lines as in 1. With `-- --nocapture` it is 245 lines, and lines 7 to 9 read `contract_version: 1,`, `build: "560a3d1a…5b13",`, `host_revision: "the revision of your host",`. Red (the same changed text, made by the program), 449 lines, 19,764 bytes: the three names at lines 13 to 15, the failing case twice (once in the print, once in the assertion).

4. "A run's report is the result to keep. `serde_json::to_string_pretty(&report)` writes it as JSON": added to the block as one line, in the crate with the README's two dependencies, it does not build:

```
error[E0433]: cannot find module or crate `serde_json` in this scope
  = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
```

With `serde_json = "1"` beside the two crates it prints `"contract_version": 1, "build": "560a3d1a…5b13", "host_revision": "the revision of your host"` and 31 cases of `"result": "pass"`. The tag's report has no `bound_versions`, as the README says.

**For O4.4.** At the README's own door the joint result names the three only where the engineer adds the keeping themselves: 0 of 3 green, 0 of 3 red as written; 3 of 3 behind one added line and one added dependency, or behind `--nocapture` on the program's block. The sentence "three of its members name what ran" is true of the report and is no part of what the block shows.

**Where it stands.** `README.md`, the block under "A second repository, with Rust 1.98 or newer": `assert!(report.passed, "{:#?}", report.cases);` and `assert_eq!(report.not_served.len(), 6, "{:#?}", report.not_served);`; the paragraph "A run's report is the result to keep".

**What I would change, measured.** The block alone, no crate (it has to build against the tag): write the report as JSON ahead of the checks, and open each failure with the three names and the failed cases alone. `tests/d2proto.rs` of my records is that block:

```rust
let report = report.unwrap();
// The result to keep, written ahead of the checks so that a failed run leaves it too.
std::fs::write("portable-report.json", serde_json::to_string_pretty(&report).unwrap()).unwrap();
let ran = format!(
    "contract version {}, build {}, host revision {}",
    report.contract_version, report.build, report.host_revision
);
let failed: Vec<_> = (report.cases.iter())
    .filter(|case| matches!(case.result, CaseResult::Fail { .. }))
    .collect();
assert!(report.passed, "{ran}: {failed:#?}");
assert_eq!(report.not_served.len(), 6, "{ran}: {:#?}", report.not_served);
```

with `serde_json = "1"` as a third line of the dependencies and `CaseResult` in the `use`. Run against the tag's crates on this host, once each: green leaves `portable-report.json` with the three names (3 of 3 where 0 stood); red prints 41 lines, 1,591 bytes where 210 lines, 8,374 bytes stood, and its first line reads `contract version 1, build 1d65ba7d…4409, host revision the revision of your host: [` with the one failed case behind it (3 of 3 where 0 stood). `1d65ba7d…` is my launcher's SHA-256, which is what `build` names behind a launcher (the seat h368's finding, not repeated here).

**Limits.** One run a cell; the pinned build of release 1 and the tag's crates alone. The red fault is one changed text; another fault gives another reason and the same form. I did not change the README on a ticket's branch.
