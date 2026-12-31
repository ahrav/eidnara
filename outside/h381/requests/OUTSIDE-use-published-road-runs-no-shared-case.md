OUTSIDE use: the road that the README gives a second repository runs none of the shared acceptance cases, and with the crates that hold them its block fails at its last line

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h381 (use, ergonomics; O4.4). Host x86_64, rustc 1.98.1. README and crates of the default branch at `33bded449b`; the tag `contract-release-1` at `9e3cff10a6`; the pinned build `560a3d1a…5b13`. Records: `~/research/outside/h381/other/` and `green/` on the seat's host and, once pushed, `outside/h381/records/` on `eid-outside/eid-1/outside-h381-ergonomics`.

**What I did, as a host's engineer with the README alone.** I wanted the joint result that O4.4 speaks of: the shared acceptance cases, run against a real build, with the three names. The README's section "The contract release's pinned build" gives one road to a second repository: both crates at the tag `contract-release-1` and a block of Rust.

1. The words. `grep -c -i 'shared.case\|acceptance' README.md docs/portable-contract.md` is 0 and 0. The two documents that a host's engineer reads never say that some case files are the shared acceptance cases, which they are, or where they stand. The words stand in the file names `shared-case-2-*.json` and `shared-case-3-*.json`, in each such file's `name`, in two entries of `release/contract-release.json` (`not_served`), and in the tests' comments.

2. The tag. `git ls-tree --name-only contract-release-1 crates/portable-conformance/fixtures/` lists 37 files, and `grep -c shared-case` over them is 0. The block as written passes (`test the_readme_block_as_written ... ok`, 31 cases pass and 6 are not served), and the result it could keep holds no shared acceptance case. The road that the documents give a second repository ends there.

3. The default branch. The six shared-case files of version 1 stand in `crates/portable-conformance/fixtures/` of the default branch (51 files), and five more in `fixtures-version-2/`. The README says of version 2's directory that it stands "of a checkout of the default branch" and that "No release names these cases yet"; of the six shared-case files of version 1 it says nothing. I took both crates at `rev = "33bded449b…"` in the place of the tag and ran the block as written:

```
thread 'the_readme_block_as_written' panicked at tests/d2.rs:20:5:
assertion `left == right` failed: [
    NotServed {
        case: "a source served from derived state answers stale once one of the binding's own records it copied is corrected",
…
]
  left: 12
 right: 6
```

122 lines, 4,985 bytes, 12 `NotServed` entries, none of the three names. The block's last line holds the count of the tag (6); the pinned build under the default branch's 51 files leaves 12 not served, which `release/contract-release.json` of the default branch lists and the README's block and its sentence "The run passes 31 cases, and `report.not_served` holds the 6" do not. A person cannot tell from the output whether the build failed or the block is of another release: `report.passed` was true, and the assertion that fired is the one about the count.

4. With `12` in the place of `6`, and the report written as JSON (one added line and `serde_json`, see `OUTSIDE-use-readme-block-names-nothing`), the run passes and its result reads `"contract_version": 1, "bound_versions": [1], "build": "560a3d1a…5b13", "host_revision": "the revision of your host"`, 51 cases, 39 pass, 12 not served. Of the six shared-case files the pinned build passes four (`…in-a-repository-shared-record`, `…outside-a-repository`, `…fresh-run-behind-a-retirement`, `…replay-and-fresh-work`) and is not served two (`…delayed-search`, which needs `derived`, and `…fresh-run-behind-a-hide`, which needs `cautioned`). This is the one joint result of shared cases on the release's build that a second repository can make today, and it took three things that no document says: take the crates off the tag, change the count, add the keeping.

5. Beside it, once: the same run made while this host built something else (load average 223 on 96 CPUs) read `"passed": false` with two cases failed at step 1 by `the provider failed: the seeding mode failed: eidnara-host gateway: seeding outcome unknown (unavailable: store_busy); sending the statement again replays it`, under the same three names; run again on the idle host it passed. That is the seat h368's finding of a run that could not be made, met here by chance; I add only what stood behind it: the provider sends such a statement again and gives up when two sends in a row print the same word (`seeded` in `crates/portable-conformance/src/build_provider.rs`), which under that load they did.

**For O4.4.** "The shared acceptance cases stand as fixtures that a scripted provider and the real build both run": true in the tree's own lanes at the default branch. For a host's team, by the published documents, 0 of the 11 shared-case files are in what the documented road runs, and the documents do not name them.

**Where it stands.** `README.md`, section "The contract release's pinned build": the dependency lines with `tag = "contract-release-1"`, the block's line `assert_eq!(report.not_served.len(), 6, …)`, the paragraph "The run passes 31 cases, and `report.not_served` holds the 6 that the manifest's `not_served` lists", and the paragraph on version 2's directory. `release/contract-release.json` of the default branch: `not_served` has 12 entries, while the tag's has 6.

**What I would change.** One paragraph in that section, beside the one on version 2's directory: that the files `shared-case-*.json` are the provider's half of the shared acceptance cases 2 and 3; that the tag holds none; that the default branch's `fixtures/` holds six which the pinned build runs (four pass, two are not served) and `fixtures-version-2/` five; and that a run on the default branch's crates compares `report.not_served` with the manifest's `not_served` of the same checkout in the place of a count: `assert_eq!(serde_json::json!(report.not_served), manifest["not_served"])`, which is what `tests/release.rs:374` does and which holds at the tag and at the default branch alike. Whether a release 2 of the contract is to carry the shared cases to a tag is the lead's and the owner's to say.

**Limits.** One run of each on this host. I ran the pinned build alone at this door; a build of the default branch behind a second repository needs a launcher and a payload that the README does not give, and I did not make one.
