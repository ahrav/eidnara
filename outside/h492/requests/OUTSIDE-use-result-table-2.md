OUTSIDE use: result table of the seat h492 (use, ergonomics; O2.4), part 2 of 2

## What I need

Nothing. This is the second part of an outside seat's result table for the lead; part 1 is `OUTSIDE-use-result-table`.

## What I have

What came behind part 1 and its Table 6. The run count at the seat's end is 150, each a line of `outside/h492/tables/runs.tsv` on the branch `eid-outside/eid-1/outside-h492-ergonomics`.

**Table 7, the README's own block for a client that is a program**, as it is written but for the program's path: `BuildProvider::from_release` over the checkout, which takes the pinned build of release 1 out of `release/`, the data root as the directory of the named pipes, `run_dir` over `fixtures_dir()`, and `["/usr/bin/bun", "run", ".../h492-filter.ts"]` as the program (the rig's provider `release`; Node's line 24 first on the PATH).

| what stands between | files | passed/failed/not served | `report.passed` | `bound_versions` | `program` |
| --- | --- | --- | --- | --- | --- |
| nothing | the tip's 51 of version 1 | 39/0/12 | true | [1] | `18d4e5c6d6b0…` |
| the filter, nothing planted | the same | 39/0/12 | true | [1] | `18d4e5c6d6b0…` |

So the block holds for a program in TypeScript. It carries no `reach` and no `end`: the pinned build binds version 1 alone, which is why the seat's other runs stand on a build of the tip.

**The branch at the seat's end**, over 80417dae2d, no pull request: the eight commits of this table and, behind them, commits of records alone, the last of which holds the result note.

| commit | what it is | the request that holds it |
| --- | --- | --- |
| `7eac4addcb` | failing test: a provider that answers a Read from what it read ahead of its binding's `end` passes `end-of-a-binding.json` | `OUTSIDE-use-read-held-behind-a-binding-end` |
| `fc2e5cde65` | prototype: two Reads ahead of the `end` in that file | the same |
| `bf90e08088` | records | |
| `b04f80371e` | failing test: a program that ends behind an `end` that ended nothing fails three files | `OUTSIDE-use-the-host-that-keeps-the-denied-row-fails` |
| `4ec7775bb5` | prototype: `ThroughProgram` starts such a program anew; its page and one sentence of the README | the same |
| `c36b002865` | records | |
| `932ef2f0c5` | failing test: the two failures of an answer behind an `end` do not say what was answered | `OUTSIDE-use-a-failure-behind-an-end-does-not-say-what-was-answered` |
| `d32d2f0245` | prototype: they name the source, or the Read's word | the same |


**Checks, each with exit 0, on the three prototypes' heads** (`fc2e5cde65`, `4ec7775bb5`, `d32d2f0245`): `cargo +1.98 fmt --all --check`; `scripts/forbid-comment-markers.sh`; `scripts/forbid-tool-literals.sh`; `cargo +1.98 clippy --workspace --all-targets --all-features --locked -- -D warnings`; `cargo +1.98 nextest run --profile ci -p portable-conformance --all-features --locked` (356, 358 and 359 tests, all passed); `cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_build --test portable_gateway` (489 tests, all passed, each time). On the second and third also `bun scripts/check-doc-anchors.ts HEAD^1` and `RUSTDOCFLAGS="-D warnings" cargo +1.98 doc -p portable-conformance --no-deps --all-features --locked`. The two tests of the second prototype ran 300 times more, twelve at once, with 0 failures. Not run on any of them: the other test binaries of the workspace, the workspace's documentation build, the TypeScript checks, and any check of GitHub's (the workflow starts for the default branch and for pull requests alone).

**The words of Table 2 with the third prototype**, by the test of that commit: `a source is reported denied exactly where the binding does not allow Find on it: "memory" is not reported denied` and `a Read answers denied exactly where its binding does not allow it: this Read answers content`.

**The disk.** At 01:45 UTC a check of mine, `cargo nextest run --workspace` with a filter, built every test binary of the workspace: 358 executables, 144 GiB. Free space on the seat's volume fell from about 250 GiB to 57 GiB, below the bound of 60. I stopped the build, deleted those binaries and the incremental directory, and had 258 GiB free within three minutes; the build tree, the rig and every record were kept, and the checks ran again by the two test binaries of the daemon crate alone. Readings of `df -h /data/tsw`: 01:43, 79 GiB free; 01:47, 57; 01:48, 258; 02:23, 240; 02:33, 235. The reading at the seat's start (00:52) was of the wrong mount and says nothing.

**Table 8, a second program, in shell** (`outside/h492/scripts/ends-behind-a-denied-end.sh`, the 13 lines of the second prototype's test as a file: it relays each line and ends behind an `end` that was not answered `ended`), one run each.

| the form | provider | files | passed/failed/not served | the failed files |
| --- | --- | --- | --- | --- |
| as at 80417dae2d | scripted | the tip's 84 | 81/3/0 | `end-denied` 5, `end-of-a-binding` 16, `end-of-an-alias` 15, each "the program failed: the client's program wrote no answer line" |
| as the second prototype changes it | scripted | the branch's 84 | 84/0/0, passed | none |
| the same | real build | the branch's 84 | 59/0/25, passed | none |

So the second prototype holds for a program of another language than the seat's filter, on both providers.
