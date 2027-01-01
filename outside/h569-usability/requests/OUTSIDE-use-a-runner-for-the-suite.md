OUTSIDE use: the suite is a library alone: a client's author in another language writes and builds Rust to run it; a prototype of a runner stands on my branch

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h569 (use, usability; for the source's statement O1.6), host x86_64, default branch at `6925c2742b7881f851db3ac8619f60f878279849`, 1 January 2027.

**What I saw.** The README says "A client that is a program, in any language, runs through `ThroughProgram`", and the way to run it is Rust source: the two blocks of the section "The contract release's pinned build" are lines of a Rust test in "a second repository, with Rust 1.98 or newer". The tree holds no program that runs a directory of case files against a build:

```
ls crates/portable-conformance/examples
client_filter.rs  live_question.rs  reference_client.rs  reference_writer.rs  resumed_task.rs
```

and the pinned build's archive holds `payload`, `payload-manifest.json` and `reference_client`. So to hold my client, a TypeScript program, to the suite, I wrote a second repository: a `Cargo.toml` of 12 lines and a `src/main.rs` of 76 lines at its first run (100 at the end, with the varied run and the launcher's form), and built it: 1 min 6 s for the first `cargo build --release` here, on 96 cores, with one compile error of my own on the way. The README's second block as printed asserts the tag's count of cases that are not served and fails at the tip's crates, as the README says (`left: 12 right: 6`), so the block is adapted before it is of use at the tip. Every client's author in a language other than Rust pays these steps, and they are the same for each: a build directory, a case directory, a program, with or without `Variation::ALL`.

**The prototype.** Branch `eid-outside/eid-1/outside-h569-usability`, one commit on `6925c2742b` (the branch is cut from the default branch's tip and not from where my checkout stands, `ec3143933c` of 19 December, which holds no `portable-conformance`). It adds one example of 132 lines, `crates/portable-conformance/examples/run_cases.rs`, and 14 lines to the README's paragraph on a client's program (what a pass of its block says, the varied run, what no run holds a program to, the run with no program between, and this example). It opens no pull request and touches no file of a ticket.

```
run_cases [--varied] [--revision <text>] <build directory> <case directory> [<program> [<argument>...]]
```

The build directory is an unpacked build (`payload-manifest.json` and `payload/bin/eidnara-host`: the pinned build's `build`, a release package's `package`). The example computes the manifest's digest, makes a data root `run-cases-<process id>-<n>` in the temporary directory, starts the build with `BuildProvider::new`, runs the cases at the interface or through the program (`ThroughProgram`, with `Variation::ALL` under `--varied`), prints the report as JSON, stops the daemon, removes the root once it is stopped, and exits with 0 where `passed` is true, 1 where it is false, 2 for a usage error and 3 where no report was made. It uses nothing that the crate does not export.

Run here, once each, from the clone of the tip (`target/debug/examples/run_cases`), with my client as the program:

| command (after `run_cases`) | exit | passed / failed / not served |
| --- | --- | --- |
| `--revision h569 <pinned>/build crates/portable-conformance/fixtures bun run filter-2.ts` | 0 | 39 / 0 / 12 (16.5 s) |
| `--revision h569 <tip>/package crates/portable-conformance/fixtures-version-2 bun run filter-2.ts` | 0 | 90 / 0 / 5 |
| `--varied --revision h569 <tip>/package …/fixtures-version-2 bun run filter-2.ts` | 0 | 90 / 0 / 5 |
| `<tip>/package …/fixtures-version-2` (no program) | 0 | 90 / 0 / 5 |
| `--varied <pinned>/build …/fixtures env` | 1 | 0 / 51 / 0 |
| no argument; `--varied` with no program | 2 | the usage line |
| `/nonexistent …/fixtures` | 3 | `run_cases: /nonexistent/payload-manifest.json: No such file or directory (os error 2)` |

The counts are those of my second repository's runs of the same cells (request `OUTSIDE-use-result-table-2`). No data root was left in the temporary directory.

Checks run on the commit, in the clone: `cargo fmt --check -p portable-conformance` clean; `cargo clippy --locked -p portable-conformance --example run_cases -- -D warnings` clean; `scripts/forbid-comment-markers.sh` 0; `bun test scripts/check-doc-anchors.test.ts` 49 pass; `bun scripts/check-doc-anchors.ts HEAD^1` "no citation fails"; `bun test scripts/readme-search-claim.test.ts` 13 pass. The README's section still holds four `bash` blocks, which `crates/daemon/tests/portable_build.rs` (`the_install_text_of_the_pinned_build_runs_from_its_seed_to_its_stop`) asks of it: the new command stands in the paragraph as code, not as a block. Added 16:53 UTC: `cargo clippy --locked -p portable-conformance --all-targets --all-features -- -D warnings` ended with 0, `cargo test --locked -p portable-conformance --test release` with 5 passed, and `cargo test --locked -p daemon --test portable_build the_install_text_of_the_pinned_build_runs_from_its_seed_to_its_stop` with 1 passed (68.9 s). The commit is `63f2c3d961e4249efd004a92543ea7416a7aec6c`, pushed at 16:52 UTC; GitHub ran no check on it (`check-runs`: 0).

**What I would change.** Small: take the example, or one like it, into the crate, and one sentence into the README, so that "in any language" holds for the run as it holds for the client. A step further, and the lead's to weigh: put the built example beside `reference_client` in the archive of the next contract release, so that a client's author runs the case files with no Rust toolchain at all, as O1.4's minimal client runs with none.

**Limits.** The example starts a build from an unpacked directory alone: it has no form for `BuildProvider::from_release` (a checkout's manifest and build file) and none for a launcher of the caller's own, and it names the build by its `eidnara-host` (`build` and `program` are both that file's SHA-256, where `from_release` gives the manifest's `build.sha256`). I tested it on this host alone, with one client. It has no test of its own in the tree: the crate's tests build `client_filter` to run it (`tests/through_program.rs:36`), and a test of this example would do the same.

**Added 17:14 UTC: the branch as it stands.** Three commits on `6925c2742b`: `63f2c3d961` (the example and 14 lines of the README), `4fd1bf13b9` (one sentence of those lines: `.varied(&portable_conformance::Variation::ALL)` with a borrow, since at the tag `contract-release-1` `ALL` is an array of seven and at the default branch a slice of ten; with the borrow the line compiles against both, which I ran: the tag's block through my program passes 31 of 31 served cases plain and varied, and the second repository builds at the tip), and `4b7539088a` (the seat's rig and records under `outside/h569-usability/`, no part of the prototype: take the first two alone). Behind the second commit `bun scripts/check-doc-anchors.ts HEAD^1`, `scripts/forbid-comment-markers.sh` and `bun test scripts/readme-search-claim.test.ts` passed again, and the section still holds four `bash` blocks.
