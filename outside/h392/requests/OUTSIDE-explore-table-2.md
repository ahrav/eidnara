OUTSIDE explore: table 2, planted defects under the files as written and under their variants, four case files, and what a lane costs

## What I need

Nothing. This is an outside seat's result table for the lead, part 2 of 2.

## What I have

Seat h392 (explore, fields; O4.4). The same run of record as table 1 (`outside/h392/run-all.sh rec1`, 03:04 to 03:24 UTC on 31 December, host x86_64, branch at `519870e078`), its parts 2 and 6, and four runs behind it at `e7f4618135`. All providers of parts A and B are in memory.

**A. Ten defects of my own, planted over the scripted provider** (`crates/portable-conformance/tests/outside_h392_faults/fault.rs`; a wrapper that changes one request or one answer, as the tree's `planted.rs` does). I wrote each for a class that one of my changes aims at, before any run said which of them the files show as written; so the last column is no measure of what variants find in general, and the column of the files as written is the measurement. "Files" counts the case files that pass with no defect and fail with it; "places" counts variants that turn from a pass where their original still passes (no place turns with no defect on the release's directory; one on version 2's, the suite's own, which is left out). The release's directory has 51 files (6 shared-case files), version 2's 72 (5).

| defect | what it does | files failing as written, release / version 2 | of them shared-case files | places turned by variants, release / version 2 | by which change | of them variants of shared-case files |
|---|---|---|---|---|---|---|
| UnstableOrder | each second Find of a binding answers its results in the opposite order | 8 / 3 | 0 / 0 | 13 / 8 | stutter | 0 / 2 |
| SessionReuse | a Bind of a session that was bound before answers a Read as that pair was first read | 4 / 10 | 0 / 1 | 19 / 0 | rebind | 7 / 0 |
| NeighbourTakesAPlace | the limit is cut ahead of the workspace: a matching record of another workspace costs a Find at its limit its last result | 4 / 2 | 0 / 0 | 15 / 3 | twin | 3 / 3 |
| PrefixScope | a Bind is served by the first workspace stated whose id opens its own | 1 / 0 | 0 / 0 | 6 / 10 | rename workspace (nested names) | 1 / 0 |
| QueryCache | a Find is answered what the Find just ahead was, where query, limit and sources are equal: a cache key without the binding | 3 / 3 | 0 / 1 | 8 / 8 | swap | 1 / 0 |
| SourcesOrder | a Find's reports stand in the order of the sources' names | 3 / 6 | 0 / 1 | 2 / 15 | order of a Find's sources; rename alias | 0 / 0 |
| PositionalOperations | `find` is allowed only as the first word of Bind's `operations`, `read` only as the second | **0** / 1 | 0 / 0 | 35 / 68 | order of a Bind's lists | 6 / 5 |
| SpaceTerm | a query with a space at an end, or two in a row, is read as holding no term | **0 / 0** | 0 / 0 | 45 / 67 | query with more spaces | 5 / 4 |
| RepeatedTerm | a query that holds a word twice ranks its first two results in the opposite order | **0 / 0** | 0 / 0 | 7 / 1 | query with a word twice | 0 / 0 |
| TwinDedup | a record whose category and texts an earlier record of another workspace holds is in no Find | **0** / 2 | 0 / 0 | 34 / 49 | twin (the neighbour writes first) | 5 / 4 |

Read by rows: the 51 files of the release's directory as written pass four of the ten (PositionalOperations, SpaceTerm, RepeatedTerm, TwinDedup), the 72 of version 2's three (PrefixScope, SpaceTerm, RepeatedTerm), and the 123 of both two (SpaceTerm and RepeatedTerm); the files with their variants show every one of the ten in each directory. Read for the statement, by the shared-case files alone: the six of the release's directory as written show none of the ten, and with their variants seven (all but UnstableOrder, SourcesOrder and RepeatedTerm); the five of version 2's show three as written and eight with their variants; the eleven together three as written and nine with their variants. Nine of the ten break a sentence of the contract. RepeatedTerm breaks none ("Scoring is the provider's"); it breaks the order that the suite's own files hold a provider to (the count of distinct terms, then the latest write), which the page of the conformance crate names as more than the contract asks.

**B. The tree's own twelve planted defects** (`crates/daemon/tests/portable_gateway/planted.rs`, over `ScriptedProvider::memory_only().with_version_2()`; its wrapper carries no `reach`, `end`, `write` or `capture` and refuses a second call on a gateway that lost the store, so with no defect it passes 38 of the release's 51 files, is not served 12 and fails 1, and of version 2's 72 it passes 5; six places of the two stutter changes turn with no defect for that refusal and are left out).

| defect | files of the release's directory failing as written | places turned by variants | by which change |
|---|---|---|---|
| ChangedOneHop | 1 | 0 | |
| StaleContent | 5 | 0 | |
| DropsLastAtLimit | 5 | 0 | |
| SwapsTopTwo | 5 | 0 | |
| CompleteUnderBound | 1 | 0 | |
| DirectoryMaps | 4 | 0 | |
| ExpiryForAnyCategory | 1 | 0 | |
| ExpiredReadsMissing | 1 | 0 | |
| CaseSensitive | 1 | 61, in 31 files | query in upper case 31, texts in upper case 30 |
| RebindKeepsFirst | 2 | 0 | |
| RefusedBindBinds | 2 | 0 | |
| ForeignHandleServes | 2 | 0 | |

The files as written show all twelve, and the variants add none: the tree's catalog of defects and its files were written against each other, and my variants reach no defect of that catalog that a file misses. Of the six shared-case files four pass on this wrapper; as written they show two of the twelve (StaleContent by three files, DirectoryMaps by one) and with their variants a third (CaseSensitive).

**C. Four case files for the classes that the files as written pass** (`outside/h392/cases/blind/` and `blind-version-2/` on the branch; written by hand, 7 to 12 steps each, no new step kind):

| file | holds | fails under | scripted, client, pinned build, build of the commit, client in front of it |
|---|---|---|---|
| `find-query-with-spaces.json` | a query finds by the runs of its letters, with a space ahead, behind, two at both ends, two between two words | SpaceTerm, at step 5 | pass on all five |
| `bind-lists-in-any-order.json` | a Bind that lists `["read", "find"]` serves both, one that lists `["read"]` serves Read | PositionalOperations, at step 3 | pass on all five |
| `equal-bytes-in-two-workspaces.json` | two workspaces hold a record of the same category and texts; each finds and reads its own, the second writer as the first | TwinDedup, at step 5 | pass on all five |
| `blind-version-2/workspace-ids-that-open-one-another.json` | workspaces `w` and `ww` on bindings of version 2 each find and read their own alone | PrefixScope, at step 5 | pass on the scripted provider of both versions, on the one that serves `write` and on the build of the commit, each bound at version 2 |

Each passes under the nine other defects and under none. The three of version 1 pass on the pinned build of release 1 (`build=560a3d1a…5b13`, 3 cases, `passed=true`), which the release's check would run them on if they stood in `fixtures`. The commands: `H392_OUT=<dir> H392_PROVIDER=<scripted|client|pinned> H392_DIR=<the files' directory> H392_ONLY=none cargo test --locked -p portable-conformance --test outside_h392`, the same with `--test outside_h392_faults` for the ten defects, and `-p daemon --test portable_build` with `outside_h392::h392_rounds_on_a_real_build` for the build of the commit.

**D. What a lane costs** (the prototype `crates/portable-conformance/tests/outside_h392_lane.rs` and its twin on a real build in `crates/daemon/tests/portable_build/outside_h392.rs`; the shared-case files and every variant of each in one run on one provider, each variant held to its original's result):

| lane | release's 6 shared-case files | version 2's 5 | whole test |
|---|---|---|---|
| scripted provider, every place | 294 variants in 0.97 s | 243 variants in 1.04 s | 4.2 s with the making of the variants |
| build of the commit, one place a change | 208 variants in 95.7 s | 183 variants in 76.3 s | 177 s |
| build of the commit, every place | 294 variants in 148.3 s | 243 variants in 127.6 s | 280 s |

The times on a real build are one run each, measured with nothing else of mine running (a first run under a compiler's load gave 95.9 s, 77.8 s, 148.3 s and 128.4 s); the release's time on the scripted provider is of two runs, 0.98 and 0.97 s. No variant turned in any of them. The rounds of table 1 over all files took, in memory, 53 s for the release's directory and 55 s for version 2's on the scripted provider and 67 s through the client (123 and 102 rounds, with the variants written out and read back), and on a real build 14 to 37 s a round of a whole directory: 1,982 s of rounds for the release's directory on the build of the commit, 3,228 s for version 2's and 1,856 s on the pinned build, each spread over 24 shards.

**Limits.** The ten defects are mine and aimed; what is measured is how many the files as written pass. A defect is a wrapper over the scripted provider and no change of a real build: h335 changed the build itself for the shared cases and found what each runner catches; this table adds what generated variants add to the files, on defects of other classes. The four files are prototypes that no loader of a release has taken, and the first three would join a directory that the release's check runs whole on the pinned build.
