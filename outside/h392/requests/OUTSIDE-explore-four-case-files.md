OUTSIDE explore: the case files as written pass four kinds of wrong provider, and four small files fail them

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h392 (explore, fields; for the source's statement O4.4), 03:30 UTC on 31 December; host x86_64 (`uname -m`); default branch at `74b2e19ffc`; branch `eid-outside/eid-1/outside-h392-fields` at `e7f4618135`. The tables are `OUTSIDE-explore-table-1` and `OUTSIDE-explore-table-2`.

**What I saw.** I planted ten defects over the crate's scripted provider, each a wrapper that changes one request or one answer (`crates/portable-conformance/tests/outside_h392_faults/fault.rs`), and ran both case directories as they stand on each. The 51 files of `fixtures`, the directory that the release's check runs whole on the pinned build and that a second repository takes, pass four of the ten, and the 72 of `fixtures-version-2` pass three:

| a provider that | breaks | `fixtures` as written | `fixtures-version-2` as written |
|---|---|---|---|
| reads a query with a space at an end, or with two in a row, as holding no term (SpaceTerm) | "In a query that holds ASCII letters and spaces (U+0020) alone, each term is one whole run of its letters" | 51 of 51 pass | 72 of 72 pass |
| allows `find` only as the first word of Bind's `operations` and `read` only as the second (PositionalOperations) | "`sources` and `operations` list what the host allows this binding" | 51 of 51 pass | 71 of 72 pass (`four-workspaces.json` fails) |
| leaves a record out of every Find where an earlier record of another workspace holds the same category and texts (TwinDedup) | "Two Binds with different ids that no statement maps share nothing [...] whatever else they hold in common", and a `complete` report | 51 of 51 pass | 70 of 72 pass (`deleted-beside-a-workspace.json`, `erased-behind-a-restart.json` fail) |
| serves a Bind by the first workspace stated whose id is the opening of the Bind's own id (PrefixScope) | "`workspace`, `principal` and `host_session` are each compared byte for byte" | 50 of 51 pass (`workspaces-that-read-alike.json` fails) | 72 of 72 pass |

No file of either directory sends a query with a space at an end or with two in a row; every Bind of `fixtures` that lists both operations lists `find` first (83 Binds list `["find", "read"]`, 24 `["find"]`, 2 `["read"]`); no file of `fixtures` puts the same category and texts into two workspaces; and the one file of `fixtures-version-2` in which one workspace name opens another (`write-acceptance-without-a-repository.json`: `shop`, `shop-again`) maps both to one project, so the two are to answer alike. A fifth, a provider that ranks by how often the query holds a word (RepeatedTerm), passes all 123 files too, but breaks no sentence of the contract, where "Scoring is the provider's".

**No build has these faults.** The same four changes as generated variants of every file (a query with more spaces, the order of a Bind's lists, a neighbour's record of the case's bytes written first, names of which each opens the next) turned no result in 7,463 variant runs on real builds: the pinned build of release 1, the build of the commit on both directories, and the build behind the contract crate's client (table 1). So nothing is wrong in a joint result today. The files are what a later build, the scripted provider after a change, and a host of the run tod-1 are held to, and these four they would pass wrong.

**Four files that fail them** (on the branch, `outside/h392/cases/blind/` and `outside/h392/cases/blind-version-2/`; written by hand, 7 to 12 steps, in the loader's grammar as it stands):

- `find-query-with-spaces.json`: two records; `ferry`, ` ferry`, `ferry `, `  ferry  ` each find the one, and `kiln  overnight` the other. Fails under SpaceTerm at step 5: "the answer holds 0 results, not 1".
- `bind-lists-in-any-order.json`: a Bind that lists `["read", "find"]` is served both, and one that lists `["read"]` a Read. Fails under PositionalOperations at step 3: "a source is reported denied exactly where the binding does not allow Find on it".
- `equal-bytes-in-two-workspaces.json`: two workspaces with a record of the same category, summary and rationale; the second writer finds and reads its own and not the other's, and so does the first. Fails under TwinDedup at step 5: "the answer holds 0 results, not 1".
- `blind-version-2/workspace-ids-that-open-one-another.json`: workspaces `w` and `ww`, bound at version 2, each find and read their own alone. Fails under PrefixScope at step 5: "a result is hidden or retired, past a field's bound, or lies in a workspace the binding does not reach by the result's source".

Each passes under the nine other defects and with none. The three of version 1 pass on the scripted provider, through the contract crate's client, on the pinned build of release 1 (`base  pinned.own  cases=3  passed=true  build=560a3d1a…5b13`), on the build of the commit and through the client in front of it (`build=64d79318…09e1`); the fourth passes on the scripted provider of both versions, on the one that serves `write`, and on the build of the commit, bound at version 2 (`bound_versions: [2]`). Commands and outputs are in table 2, part C.

**Where it stands.** `crates/portable-conformance/fixtures` and `fixtures-version-2`. A file added to `fixtures` is run by the release's check on the pinned build (these three pass there) and moves the counts that the tree pins: `assert_eq!(cases.len(), 51)` in `crates/daemon/tests/portable_build.rs` and the worked counts of steps in `crates/portable-conformance/tests/through_client.rs` (496 steps: 109, 236 and 151) among them.

**What I would change.** Add the four files, or, where a file is too much, their one telling step to a file that stands: a Find of ` ferry ` beside the Finds of `find-matched-text.json`, and `["read", "find"]` in one Bind of `round-trip.json`. I would take the files: each names in its first line the sentence it holds, and a failure of one then names the class. The equal bytes belong in `fixtures` although `crates/daemon/tests/portable_gateway/bytes_in_common.rs` holds the gateway library to them, since a second repository runs the case files and not that test.

**Limits.** The defects are mine, each written for a class that one of my changes aims at, before a run said which of them the files pass; of the tree's own twelve planted defects the files as written pass none (table 2, part B). A wrapper over the scripted provider is no real build. I did not run the four files through the tool mode, through a client that is a program, or on a build of the release's tag.
