OUTSIDE use: result table, part 2 of 2: cases passed, failed and not served by build, crates, case set and form

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h569 (use, usability; O1.6), host x86_64, 1 January 2027, 16:04 to 16:40 UTC. Each row is one run of `run_dir` from a second repository; the cells are cases passed / failed / not served. "interface" is the run with no program between; "program" is my client (`filter.ts` with `strict.ts`, TypeScript on Bun) through `ThroughProgram`; "varied" adds `.varied(Variation::ALL)`; "place" is the program in a gateway's place behind a launcher of my own. `env` is the program that hands every line on.

Builds: **pinned**, the build of release 1 (`release/contract-build-linux-x64-gnu.tar.xz.b32`, `build.sha256` `560a3d1a…`, program `18d4e5c6…`); **release**, the package `eidnara-host-linux-x64-gnu-0.1.0.tgz` of `eidnara-2026.12.29` (tag at `64398ec5ba`, program `4e85fc7e…`); **tip**, the package that the Install block built at `6925c2742b` (program `6c04f164…`).

| crates at | build | case files | interface | program | varied | place | `env` | `env` varied |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| tip | pinned | version 1's (51; set `22d2ce6d…`) | 39 / 0 / 12 | 39 / 0 / 12 | 39 / 0 / 12 | 39 / 0 / 12 | 39 / 0 / 12 | 0 / 51 / 0 |
| tip | release | version 1's (51) | 42 / 0 / 9 | 42 / 0 / 9 | | | | |
| tip | tip | version 1's (51) | 42 / 0 / 9 | 42 / 0 / 9 | 42 / 0 / 9 | | | |
| tip | tip | version 2's (95; set `7442b183…`) | 90 / 0 / 5 | 90 / 0 / 5 | 90 / 0 / 5 | 86 / 4 / 5 | 90 / 0 / 5 | 0 / 95 / 0 |
| tip | release | version 2's (95) | 39 / 2 / 54 | 39 / 2 / 54 | | | | |
| tip | pinned | version 2's (95) | 0 / 2 / 93 | 0 / 2 / 93 | | | | |
| `eidnara-2026.12.29` | release | version 1's (42) | 35 / 0 / 7 | 35 / 0 / 7 | | | | |
| `eidnara-2026.12.29` | release | version 2's (49) | 33 / 0 / 16 | 0 / 48 / 1 | | | | |

What the rows say:

- **A program changes no count** where the crates carry the version: on every build and case set of the tip's crates, the run through my program has the counts of the run at the interface. `answered_in_place` is 3 (version 1's files) and 7 (version 2's) in both, and 0 in a gateway's place, where my program answered those calls itself.
- **A build of another commit than the crates fails cases with no fault of a client**, as the README says of version 2 ("its cases are run on a build of the same commit"): the release's package under the tip's files fails 2 (`… the reports are [… host_records … Complete …], not [… host_records … Unavailable …]` at step 8; `expected the `reach` to answer Answered { outcome: Denied }, it answers Answered { outcome: Reached }` at step 8) and leaves 54 not served, 12 of them for `write` of `host_references`, 19 for `capture`, 18 for `write` of `memory`. The pinned build under version 2's files fails 2, each `the provider failed: `workspace delete-memory` ended with exit status: 2, : eidnara-host: unknown command` (or `workspace erase-record`) with the build's whole usage text behind it, and leaves 93 not served. Both reports read `passed: false`.
- **With the newest release alone, a client of version 2 cannot be held to the suite**: the crates of `eidnara-2026.12.29` fail 48 of its 49 files of version 2 through a program with `the provider failed: the provider bound version 2, and the far end of a client speaks version 1 alone`. The party in that text is the provider; the limit is the suite's own far end at that tag. The run at the interface passes 33 there.
- **In a gateway's place** four of version 2's files fail with my client: `coverage-of-each-source` (step 13) and `reach-refused-sets-nothing` (step 23) with `the provider failed: the gateway's output ended before it answered`, and `end-of-a-binding` (step 26) and `end-of-an-alias` (step 37) with `a source is reported denied exactly where the binding does not allow Find on it`. In each the store is taken away ahead of the step; my client then answers a Find `unavailable` itself once its gateway's output has ended, and writes no line for a `reach` there, as the client rules have it. The page of `ThroughProgram` names these four files in its fourth limit, under the run through the relay, where all four passed here.
- **`env` passes everything that is not varied.**

The planted mistakes by form stand in the request `OUTSIDE-use-readme-block-passes-half`.

**Limits.** Each cell is one run; a cell that is empty was not run. The runs were made 1 to 9 at a time on 96 cores, each with a daemon and a data root of its own, which I removed behind each run; no daemon of mine was left (`ps`: 0 `eidnara-host serve`). A cell was run more than once only for the faultless client through the program: twice on the pinned build and three times on the tip with version 2's files, with the same counts each time. The reports (JSON) stand under `~/research/outside/h569/out/`.

**Added 17:14 UTC: the tag's own row.** With the crates of the tag `contract-release-1` and the block of that tag's README (`BuildProvider::from_release`, the tag's 37 case files), through my program: 31 / 0 / 6 plain and 31 / 0 / 6 with `.varied(&Variation::ALL)`, the tag's seven variations (`cargo test --release --test tag`: `2 passed`, 19.8 s). At the tag `Variation::ALL` is an array, so the call takes a borrow there; `.varied(Variation::ALL)` without one fails to compile (`expected `&[Variation]`, found `[Variation; 7]``), and with one it compiles at the tip too.

**Added 17:57 UTC: second runs.** The cells that carry the finding on the varied run ran a second time, with the same counts each: the faultless client varied (39 / 0 and 90 / 0), plants 2, 3, 4 and 18 varied (1 / 50 and 0 / 95; 0 / 39 and 2 / 88; 0 / 51 and 0 / 95; 0 / 51 and 1 / 89), plant 10 in a gateway's place on the pinned build (38 / 1) and the faultless client there (39 / 0). The block's cells for plants 1, 5, 6, 7, 8 and 10 ran three times each; only plant 8 moved (87 / 3, then 90 / 0 twice on version 2's files).
