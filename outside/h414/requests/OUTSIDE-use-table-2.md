OUTSIDE use: table, second part: the same walk at the release's tag

## What I need

Nothing. This is the second part of an outside seat's result table for the lead. The first part is `OUTSIDE-use-table`.

## What I have

Seat h414 (use, usability; O4.4), host x86_64, branch `eid-outside/eid-1/outside-h414-usability`.

**What I did.** The README's road for a second repository as it is written, with nothing of the default branch in it: a crate that takes `portable-contract` and `portable-conformance` as git dependencies at `tag = "contract-release-1"` (`outside/h414/records/tag-run-1/second-tag/`, built by cargo in 3.7 s once the tag was fetched), the tag's own 37 case files, the scripted provider and the pinned build by `BuildProvider::from_release(fixtures.ancestors().nth(3), …)`, at the interface and through a program as the README's block has it. The program is the client that I wrote from the default branch's documents, a client of versions 1 and 2 (`outside/h414/second/filter.ts`), and beside it no client (`sh -c 'exec "$@"' sh`). "Varied" is `.varied(&Variation::ALL)` with the tag's seven variations.

**What I saw** (passed, failed, not served; one run of each cell, 08:02 UTC):

| provider | interface | client | client, varied | no client | no client, varied |
| --- | --- | --- | --- | --- | --- |
| scripted | 37, 0, 0 | 37, 0, 0 | 37, 0, 0 | 37, 0, 0 | 0, 37, 0 |
| pinned build of release 1 | 31, 0, 6 | 31, 0, 6 | 31, 0, 6 | 31, 0, 6 | |

```
tag.pinned.client   passed=true cases=37 pass=31 fail=0 not_served=6 contract_version=1 build=560a3d1ae62ec984050837f0bcc4422e988bb2a185566ef3dd3b7c5b40e15b13 host_revision=h414-filter
```

- The README's figures for the tag hold: "The run passes 31 cases, and `report.not_served` holds the 6".
- A client written from today's contract document passes release 1's files on release 1's build, also with the variations of the tag. That is the joint result of release 1 from a second repository with a client that is not the repository's: the pinned build's sum, contract version 1, and the caller's string.
- The four reports of the pinned build are one file but for `host_revision` (`9da5aff1d5d2`), and so are four of the scripted provider's (`0db71c19ad64`): what `OUTSIDE-use-program-road-holds-no-client` says of the default branch holds at the tag as it was released.
- The varied line of the README's block needs a reference at the tag: `.varied(portable_conformance::Variation::ALL)` fails there with `error[E0308]: mismatched types … expected `&[Variation]`, found `[Variation; 7]``, and `.varied(&portable_conformance::Variation::ALL)` compiles against the tag and against `48b3349841` (`records/varied-check`; the lead's reading of 07:55 UTC, compiled). The prototype's line is corrected in `1a781317d5`.

**The planted faults, a second time.** `records/faults-run-2` is the 33 faults of `OUTSIDE-use-client-faults` run once more; its `faults.tsv` is held against the first run's in the result note.

**Limits.** One run of each cell at the tag. I set `CARGO_NET_GIT_FETCH_WITH_CLI=true`, so cargo fetched the tag with git's own program; I did not try it without. The client is the one of the default branch's walk, unchanged, so this says nothing of a client written from the tag's document.
