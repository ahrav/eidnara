OUTSIDE use: result table, part 1 of 2: the walk of a new client's author, step by step

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h569 (use, usability; for the source's statement O1.6), host x86_64 (`uname -m`), 96 cores, default branch at `6925c2742b7881f851db3ac8619f60f878279849`, from 15:51 UTC on 1 January 2027. I sat as an independent developer: a fresh clone of the tip in a scratch directory, a second repository beside it, a client of my own in TypeScript on Bun (1.3.14; Node of line 24 first on the PATH), and the README's section "The contract release's pinned build" with `docs/portable-contract.md` as the road. The client binds under names of my own and names no harness. No tracked file of the product's tree changed (`git status --short` in the clone: `?? dist-tarballs/`, the Install block's own directory, and nothing else).

**The walk.** Times are UTC; "s" is wall time of the command on this host, run once.

| # | what I did | what I saw | time |
| --- | --- | --- | --- |
| 1 | Read the README's section (lines 1092 to 1553) and the contract (2,486 lines) for Bind, Find, Read, `reach`, `end`, `write`, `capture`, the client rules and Evolution | the program's duties stand in one paragraph of the README (7 sentences) and on the rustdoc page of `ThroughProgram` | 15:51 to 15:56 |
| 2 | The README's Install block in the clone, for a build of the tip's commit: `bun install --frozen-lockfile`; `cargo build --release -p daemon --bin eidnara-host --locked`; `bun run --cwd packages/shm-native build:native`; `bun run build` | 1 s; 1 min 52 s; 9 s; 6 s; no error | 15:56:38 to 15:58:46 |
| 3 | The eight locked inputs, **not** by `bun run inputs:fetch` but by the lead's road: `gh release download eidnara-2026.12.29 --repo ahrav/eidnara -p eidnara-host-linux-x64-gnu-0.1.0.tgz -p SHA256SUMS` (377,311,794 bytes), `sha256sum -c --ignore-missing SHA256SUMS`, unpack, copy each input to `target/host-inputs/<sha256>`, `sha256sum -c` | `eidnara-host-linux-x64-gnu-0.1.0.tgz: OK`; 8 of 8 `OK` against `release/production-inputs.lock.json` | 15:56 to 15:58 |
| 4 | `bun run payload:release`; `npm pack` of `packages/host-linux-x64-gnu`; unpack it as `package` | 3 s; 24 s; `eidnara-host --version`: `sha256: 6c04f1640831f08396512083340016753a2f6ca8e839ce4e24d6aa8f4a5c5fb9` | 15:59:37 to 16:00:04 |
| 5 | Wrote the client: `filter.ts`, 290 lines at its first run (384 with the plants, 424 with the two corrections of 17:00 UTC), from the contract's tables of answers, the client rules and Evolution | the contract gave every member and bound that I needed; two things it does not give are in the list below | 15:58 to 16:03 |
| 6 | A second repository: `Cargo.toml` with both crates as git dependencies at `rev = "6925c274…"`, and `src/main.rs`, the README's two Rust blocks with the build and the case directory chosen by arguments (76 lines then, 100 at the end); `cargo build --release` | 1 min 6 s for the first build; one compile error of my own | 16:02 to 16:04 |
| 7 | Version 1's files on the pinned build, at the interface (`BuildProvider::from_release`) | `passed: true`, 39 passed, 0 failed, 12 not served; 11.6 s | 16:04 |
| 8 | The same through my program (`ThroughProgram::new(provider, program, Vec::new(), data.clone())`) | `passed: true`, 39 / 0 / 12, at the first run; 16.6 s | 16:05 |
| 9 | Version 2's files (`fixtures_version_2_dir()`, 95 files) on the build of the tip (`BuildProvider::new` with a `Launch`), at the interface and through my program | 90 / 0 / 5 and 90 / 0 / 5, `bound_versions` `[1, 2]`, at the first run; 56 s and 67 s | 16:06 to 16:08 |
| 10 | The README's two Rust blocks joined as its sentence says, word for word but for the program's path, as a test of the second repository (`tests/readme.rs`) | compiles against the tip's crates; fails at its last line, `left: 12 right: 6`, as the README says it does there ("so the block fails there at its last line"); 17 s | 16:19 |
| 11 | The same runs with `.varied(Variation::ALL)`, which I found on the rustdoc page, not in the README | my client: 0 of 51 and 0 of 95, each `the program failed: the client's program delivered an answer that the contract has it discard, for its handle, held twice`; cause: I read lines with `JSON.parse` | 16:10 |
| 12 | Wrote `strict.ts` (147 lines): a reader that keeps the contract's rules on a member held twice, a lone surrogate's escape and an integer's form; the fallback of an unknown `freshness`; the name form of a capability's `source` | varied: 39 / 0 / 12, 42 / 0 / 9 (tip, version 1's files) and 90 / 0 / 5: green at the second round | 16:12 to 16:16 |
| 13 | A launcher of my own (`launcher.sh`, 8 lines) with the program in a gateway's place, `BuildProvider::name_program` | pinned, version 1: 39 / 0 / 12, `answered_in_place` 0; tip, version 2: 86 / 4 / 5 (the four files of the page's fourth limit) | 16:24 to 16:27 |
| 14 | `cargo doc --locked -p portable-conformance --no-deps` in the clone of the tip | 5 s; the pages of `ThroughProgram`, `Variation`, `Launch` are there | 16:28 |
| 15 | A session of my own through the client on the build of the tip: a Bind that names `"harness":"pi"`; then Bind (`principal` `dev`, `host_session` `acme-agent-1`), a `write` (`put`), a Find, two Reads | the first: `{"request_id":"b-0","refusal":"malformed_request"}`, and the gateway's log `"fault":{"what":"unknown_member"}`; then `bound` at version 2, `written`, 2 results, `content` twice; my record reads `"source_kind":"assistant","lineage":"eidnara_memory","label":"inferred","scope":"workspace","author":"dev"` | 16:31 to 16:33 |

**For the statement O1.6.** Met in this walk: a client that is neither Pi nor OpenCode, written from the published contract, reached a whole pass of version 1's files on the pinned build of release 1 (39 of 39 served) 14 minutes into the seat and of version 2's files on a build of the tip (90 of 90 served) 16 minutes in, with no change to any crate and no harness's name: the contract gives a client no member to name one, and a Bind that tries is refused (row 15). The gateway binds every client's route under the one harness name `cli` (`crates/portable-gateway/src/route.rs:33`, which I read to learn it; no document says it and no answer shows it).

Not met, or met only with more than the published documents:

1. **The whole pass does not say that the client is right.** The README's block passes a program that hands every line on (`env`), and 9 of 18 planted mistakes; see the request `OUTSIDE-use-readme-block-passes-half`.
2. **Version 2 has no road from a release.** With the crates and the package of the newest release, `eidnara-2026.12.29`, version 2's 49 files through a program give 0 passed, 48 failed (`the provider failed: the provider bound version 2, and the far end of a client speaks version 1 alone`), 1 not served. The README says so ("at the tag of each release up to `eidnara-2026.12.29`, it carries version 1 alone"). The road is rows 2 to 4: a build of `main` by the Install block, with its 600 MB of inputs.
3. **The suite is a library.** To hold a TypeScript program to it I wrote 76 lines of Rust and built them (1 min 6 s here, on 96 cores) under Rust 1.98. The tree holds no program that runs a directory of case files against a build (`crates/portable-conformance/examples`: `client_filter`, `live_question`, `reference_client`, `reference_writer`, `resumed_task`). A prototype of such a program stands on my branch; see the request `OUTSIDE-use-a-runner-for-the-suite`.
4. **A report names a case by its sentence**; see `OUTSIDE-use-report-names-no-file`.

**Facts that I took from the rustdoc or the source, and not from the README or the contract:**

| fact | where I found it |
| --- | --- |
| the members of `Launch` (`launcher`, `start_args`, `env`) and that the third argument of `ThroughProgram::new` is the program's environment | rustdoc (`Launch`, `ThroughProgram::new`); the README's block comments its last argument alone |
| `.varied(Variation::ALL)` | rustdoc (`ThroughProgram::varied`, and one sentence of the crate's page) |
| what a program writes for a word it does not know (its fallback) | the module text of `examples/client_filter.rs`, which `cargo doc` does not render; the page of `varied` implies it |
| the shape of the client's own `unavailable` to a Find (every requested source `unavailable`, no result) | not stated; I chose it from the table of Find's answer, and `client_filter.rs` (lines 106 to 116) writes the same |
| what a program writes where its client's rule forbids it to send a `write`, a `capture`, a `reach` or an `end` | not stated anywhere; forwarding passes, `denied` written by the program passes 88 of 90, no line fails 19 |
| that the launcher's children get no `PATH` unless `env` names one (my launcher starts `bun`) | the README says it ("the launcher runs with the `env` of its `Launch` and the data root as its whole environment"); I met it only on reading the rustdoc of `Launch` |

**Limits.** One seat, one host, each command once. I read with an agent's speed, so the minutes are no person's. The client forwards a request that decodes whatever its ranges (the page says that this passes). The inputs of the payload came from the release `eidnara-2026.12.29` and not by `bun run inputs:fetch`, as the lead ruled; a person who follows the README takes them by `inputs:fetch`, which this walk did not run.

**Added 17:08 UTC: two rows behind the walk, and a fifth point for the statement.**

| # | what I did | what I saw | time |
| --- | --- | --- | --- |
| 16 | Read the branches of seats h461 and h527, which `earlier-bets.md` names, and built h461's timed tester from its branch (its `src/main.rs` unchanged, a manifest of my own; 2.8 s); `timed-tester run out h569-five --five -- bun run filter-2.ts` | `5 schedules, 3 passed, 2 failed … 36.0 s`: a last line with no line feed dropped, and a Bind bound at a version that was not offered kept pending; the whole set `1486 schedules, 1471 passed, 15 failed … 101.9 s` | 16:56 to 17:00 |
| 17 | Corrected both in the client (14 lines added, one taken out: `filter-4.ts`) and ran the tester and the suite's six runs again | `5 schedules, 5 passed … 1.4 s`; `1486 schedules, 1486 passed … 67.5 s`; `--version-2 --only write:` `739 schedules, 739 passed … 34.0 s`; the suite as before: 39/0 and 90/0 by the block and varied, 39/0 and 86/4 in a gateway's place | 17:00 to 17:06 |

5. **A whole pass of every run of the suite left two faults in my client** against sentences of the client rules (the last line with no line feed; the version that was not offered). No published material showed them; a prototype of seat h461's did, in 36 s. See the request `OUTSIDE-use-green-client-two-faults`. Points 1 and 5 are one matter from two sides, and seats h461 (31 December) and h527 (this morning) saw point 1 before me for a program that is no client; my request on it says what of it is theirs.

**Added 17:33 UTC: one more row, on the first mistake ahead of the client.**

| # | what I did | what I saw | time |
| --- | --- | --- | --- |
| 18 | The README's block with a program that is not there, and with three that end at once (`bun run /nonexistent/filter.ts`, `cat`, `sleep 3600`) | not there: 4 s, `the program failed: the client's program: No such file or directory (os error 2)`; ends at once: 514 s each for 51 files, `the program failed: the client's program did not start its gateway command within 10s` in every case | 17:14 to 17:25 |

6. **A wrong path in the program's line costs 10 seconds a case.** See the request `OUTSIDE-use-a-program-that-ends-at-once`.
