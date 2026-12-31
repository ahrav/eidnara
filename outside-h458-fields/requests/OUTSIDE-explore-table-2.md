OUTSIDE explore: the result table, part 2: the prototype's rows, the workspace's own position, and every measured figure in one place (seat h458, O2.1)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h458 (explore, fields; statement O2.1). Part 1 (`OUTSIDE-explore-table-1`) holds the rows on the tip's build. This part holds the rows on the branch's prototype and the figures. Every line sent and answered stands in `outside-h458-fields/runs.log` of the branch `eid-outside/eid-1/outside-h458-fields` (about 1,200 lines), under the heading that the row names; the prototype's last commit on the branch is `cc465f1033`.

**Rows on the prototype (debug builds of the branch, data root `$S/k`).**

| Row | What was done | What was seen |
| --- | --- | --- |
| P2 | one Bind on the prototype's gateway | the bound line holds `"store":"fdaac6ec…","position":27,"chain":"33c8c406…"` beside `data_root`; `workspace show` and the standalone reader name the same three |
| P1 | `workspace show --kept` with four kept positions on one store | `continues` (kept at state B), `diverged` (kept in M before its copy went back), `other_store` (R1's store), `behind` (past the tip); `--kept nonsense` refused with a usage line |
| PH | the host's flow: keep `fdaac6ec…:16:443dfd2f…` at state B; copy A put back, written as in R3, two more memories | bound line: store and position 16 as kept, chain `2354ed03…`; 3 of 7 kept pairs `content` with another text; `"kept":"diverged"`; right behind the three writes (positions 13, 14): `behind` |
| PH, control | copy B put back (the same history, restarted) | position 16, chain `443dfd2f…` again; 7 of 7 pairs as kept; `continues` |
| PD | `workspace show` of `ws-h` before and behind one memory written into `alpha` | `"position":16` then `"position":17` with another chain: the store's position counts the other workspace's commit |
| SC1 | standalone reader, one workspace's chain: a restart and a memory into `alpha` | `ws-h`: count 9 and chain `00808937…` equal to the kept ones; the store's position went from 22 to 26 |
| SC2 | copy MA put back, `alpha`'s lamp corrected another way, one more memory in `alpha` | `alpha`: `diverged` (1 of 2 kept pairs `content` with another text); `ws-h`: equal and `continues` (7 of 7 as kept); the store's chain: `diverged` for both; id and position: `continues` for both |
| SC3 | six acts on `alpha`: a retirement, an erase, an archive, its end, a delete | `alpha`'s count 4, 5, 6, 6, 6, 7 (the archive and its end do not move it); `ws-h`'s stays 9 with one chain; the store's sequence 24 to 38 |
| Q1 | the product's own position on the bound line (`own_count`, `own_chain`): a restart and a memory into `alpha` | `ws-h`: `position` 25 to 28, `own_count` 9 and `own_chain` `42a176c0…` unchanged, `"kept_own":"continues"`; `alpha` kept at 3: now 4, `continues`; the reader's `project` agrees |
| Q2 | copy MA put back, `alpha`'s lamp corrected another way, the gull again | `alpha`: `"kept_own":"diverged"`, 1 of 2 pairs `content` with another text; `ws-h`: `own_count` 9, `own_chain` equal, `"kept_own":"continues"`, 7 of 7 as kept |
| Q3 | a Bind of version 1 alone, a mapped Bind, a refused Bind | the first two lines hold the five members; the refused one (`unsupported_version`) holds none |
| Q4 | commit `83087123e5`, the position of the whole project: a memory kept for `bob` alone written into `ws-h` | `alice`'s bound line went from `own_count` 9 to 10 with another chain, while her Find of the memory's word answered `complete` with no result |
| Q5 | commit `5e3df39033`, the position of what a reader is served: the same store | `alice`'s bound line: `own_count` 9 and the chain from before Q4; `bob`'s: 10; `workspace show` without `--principal`: 9, with `--principal bob`: 10, with `--principal alice --kept-own …:9:42a176c0…`: `continues`; the reader's `project` with and without `bob`'s entity term agrees; the term in the store equals the SHA-256 worked by `sha256sum` |
| Q6 | the same build, a Bind made while the user's file turns memory off | Find `complete` with no result, Read `missing`, and the bound line still names `"own_count":9` with its chain: the prototype asks for the position also where memory is off |
| R4, M-R3 again | second runs of the two rows of part 1 | the same store id, positions, transaction ids, chains and verdicts as the first runs, to the character |

**The figures.** x86_64, 96 processors, `/dev/nvme0n1p1`; release builds unless a row says otherwise; each bracket or list is what the named file of `outside-h458-fields/` holds.

| What | Figure | Spread of the same build against itself | File |
| --- | --- | --- | --- |
| The store's chain made whole, new connection | 1.2 to 1.9 ms at 1,000 commits; 5.2 to 6.3 ms at 10,000; 39.4 to 40.1 ms at 100,000; 375.7 to 377.7 ms at 1,000,000 (medians of 7, three runs) | 62%, 21%, 1.8%, 0.5% between the three medians | `cost.out` |
| The chain over a tail of 1,000 commits | 0.23 to 0.24 ms | under 4% | `cost.out` |
| The transaction id at one position | 5 µs | none seen | `cost.out` |
| A bound Bind, tip's build | 2.46 to 2.61 ms (medians of 30, 36 sets on four roots of 5 to 100,000 commits) | set medians within 5% on one root | `measure-*.out` |
| A bound Bind, prototype with the store's position | 2.61 to 2.81 ms (21 sets): 0.1 to 0.3 ms more, 5% to 11% | within 6.1% | `measure-kr*.out`, `measure-final.out` |
| A bound Bind, prototype with both positions | 2.71 to 2.85 ms (12 sets): 0.20 to 0.25 ms more, 8% to 10% | within 4.1% | `measure-own.out` |
| A bound Bind, prototype with the reader's own set (the branch's final source, sha256 `6b6a0c52…cbd23c`) | 2.77 to 2.83 ms against the tip's 2.48 to 2.60 ms in the same rounds (9 sets each): 0.20 to 0.33 ms more, 8% to 13%; first Bind behind a start 6.7, 18.3 and 35.1 ms | within 2.3% | `measure-reader.out` |
| The first Bind behind a daemon's start, prototype | 3.3 to 3.6 ms on a store of up to 1,000 commits; 34.5 to 36.7 ms at 100,000 commits; 6.7 ms for a workspace of 10 records in a store of 10,180 commits; 18.2 ms for one of 10,000 records | one to four runs each | `measure-*.out` |
| One workspace's chain made whole by the reader, less the empty process | 1.4 ms for 10 commits of its own in a store of 10,174; 17.2 ms for 10,000 | medians within 4.3% | `scoped-cost.out` |
| A bound Bind on the debug build of the scenario rows | 7.6 to 9.4 ms, median 8.3 ms (16 Binds) | | `runs.log` |

**Checks on the branch's last commit of the prototype (`cc465f1033`).** `cargo test --locked -p kernel`, every target of the crate: 1,531 passed, 0 failed, 9 ignored, the seven of `kernel_store_position` among them. `cargo test --locked -p portable-gateway --lib`: 42 passed. `cargo test --locked -p daemon --test portable_isolation`: 34 passed. `cargo test --locked -p daemon --test workspace_lifecycle`: 186 passed, 14 failed, by the members that the prototype adds to `kernel.project.show` and `workspace show`. `cargo test --locked -p daemon --test portable_gateway`: 381 passed, 2 failed, by the one request that the gateway sends behind the route's open (`read::a_read_sends_one_lookup_and_one_read_of_the_head_and_no_other_request`, `a_route_carries_the_cli_harness_and_the_requests_identity`). `cargo clippy --locked -p kernel -p portable-gateway -p daemon --all-targets -- -D warnings`: clean. `cargo fmt --all -- --check`: clean. `scripts/forbid-comment-markers.sh`, `scripts/forbid-python-files.sh`: exit 0. The 16 failing tests are named in `OUTSIDE-explore-position-prototype`. GitHub ran no check on the branch (`gh api …/commits/61f98822e9/check-runs`: `"total":0`, read once), and the branch has no pull request.

**What a pass leaves unestablished.** One host; one run a row but R3, R4 and M-R3; records written by the seeding statement, which commits as the memory tool does (`kernel.commit`, producer `plugin`); no Pi or OpenCode session (by seat h454's record of the same day the integrations' inputs cannot be fetched on these hosts; I did not try); the open branch's `write` not run. The 100,000-commit stores are synthetic rows in `commit_log` of a real store; the 10,000-record workspace is real seeding. The property records' line citations into the files that the prototype changes are not followed.
