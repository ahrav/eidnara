OUTSIDE explore: result table, part 2 of 2 (real builds under the suites, a host between, repeats, limits)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h523 (explore, fields), host x86_64, for the source's statement O4.4; part 1 is `OUTSIDE-explore-result-table.md`. In each run below one build stood still and the suite changed: the crates of a commit by `git archive`, a runner of 33 to 45 lines built against them, a guard that the binary is that commit's, `run_dir` with the host revision `h523-host`, each daemon under a data root and a configuration directory of its own in the scratch directory. "Suites" counts states of the verdict-making sources; the four earliest of the 70 states have no build provider yet and are left out.

### 7. Three real builds under the suites

| Build | Directory | Suites with a verdict | Verdicts | Records |
| --- | --- | --- | --- | --- |
| the pinned build of release 1 (in the repository; `eidnara-host` `18d4e5c6...`, unpacked as the README's block unpacks it) | release 1's 37 files | 52 (with the tag's and the tip's) | one: 31 pass, 6 not served (`7a0de214695e`) | `probe-pinned/`, `tables/pinned.tsv`; 150 runs, 150 exit 0, 150 daemons `stopped` behind |
| | the tip's `fixtures` (51) | 13 | one: 39 pass, 12 not served | |
| the host package of `eidnara-2026.12.29` (`gh release download`, `eidnara-host-linux-x64-gnu-0.1.0.tgz: OK`; `eidnara-host` `4e85fc7e...`) | release 1's 37 files | 52 | one: 31 pass, 6 not served (`7a0de214695e`) | `probe-build/`, `tables/build.tsv`; 225 runs, 225 exit 0, 225 `stopped` |
| | its tag's `fixtures` (42, `3a56584f...`) | 38 | one: 35 pass, 7 not served | |
| | its tag's `fixtures-version-2` (49, `99d1fad0...`) | 25 | one: 33 pass, 16 not served | |
| the tip's own build (`target/debug/eidnara-host` `e370dfeb...`, behind the launcher and development payload of the daemon crate's lane) | release 1's 37 files | 18 of 18 run | TWO: 31 pass, 6 not served under 17 suites (`7a0de214695e`); 1 pass, 36 fail under the suite of the tag `contract-release-1` (`944321519dd1`) | `probe-dev/`, `tables/dev.tsv`; 54 runs, 54 exit 0, 54 `stopped` |
| | the tip's `fixtures` (51) | 13 | one: 42 pass, 9 not served | |
| | the tip's `fixtures-version-2` (87) | 8 | TWO: 82 pass, 5 not served under 5 suites (`c99a821879b6`); 74 pass, 8 fail, 5 not served under 3 (`5a0b8a6fe6c0`) | |

Where a suite did not load a directory it refused the whole directory before any call (a loud end, no verdict). Release 1's 37 files have one and the same digest of verdicts on all three builds, of 25 December, 29 December and 1 January, under every suite from `eidnara-2026.12.29` on.

The two pairs that part, word for word, are in `OUTSIDE-explore-judge-has-no-name.md`. Their reasons: `the provider failed: the gateway's answer holds what its decoding does not keep` (36 times, the tag's suite on the tip's build) and `the provider failed: portable_conformance::build_provider::BuildProvider stands in for no model` (8 times, the suites of 31 December 18:22 UTC to 1 January 01:32 UTC on the tip's build).

### 8. A host between: one fixed client program in front of the scripted provider of each state (`probe-through/`, `tables/through.tsv`)

`ThroughProgram::new(ScriptedProvider::new(), [program], ...)` under the suite of each of 55 commits from the tag `contract-release-1` to the tip (46 states, 8 tags, the tip), with three programs in the client's place: the example `client_filter` as the tag `contract-release-1` builds it (a host that stood still since the release), the one of the tip, and `env`, which hands every line on.

| Directory | Runs | Verdicts |
| --- | --- | --- |
| release 1's 37 files | 165 | 165 passed, 37 pass each |
| each commit's own `fixtures` (37 to 51 files) | 165 | 165 passed, every case pass |

330 runs, 330 exit 0, no case failed. A host that kept release 1's client passes version 1's cases on every later scripted provider.

### 9. Repeats on this host

| What was run again | Result |
| --- | --- |
| the tip's build under the suites of `f62d7a779f`, `dce77f7b4d`, `fc15120e6d` and of the tag `contract-release-1`, two directories each | 8 of 8 digests of verdicts equal to the first run's |
| the scripted providers of `293cd85071` and `1483604872` on the tip's version 2 directory | 2 of 2 equal (`5728e166199b`, `ba6df2102539`) |
| inside the first runs | the three failing suites on the tip's build share one digest and the five passing ones another; the six failing scripted states share one and so on, as the tables say |

The differences are sets of verdicts and no timings, so the control is a second run of the same suite, and it gave the same set each time.

### 10. The cells together

| | a frozen case set | the draft's directory of the tip |
| --- | --- | --- |
| scripted provider | one verdict on all 52 states that load release 1's files | two verdicts among 7 states; 5 of the 6 failing states write all six names equal to the passing one's |
| scripted provider behind a fixed host program | one verdict, 330 runs | not run (the example client serves version 1 alone) |
| real build no newer than the suite | one verdict a directory (the pinned build, the release's package, the tip's `fixtures`) | one verdict under the 5 suites from #2466 on |
| real build newer than the suite | two verdicts (the tag's suite on the tip's build: 1 pass, 36 fail) | two verdicts among 8 suites, six names equal |

### 11. The names that the builds' own pages give (a side count)

A report names a build by the SHA-256 of its `eidnara-host` (`program`). For the pinned build that digest stands in `release/contract-release.json` of the default branch (`build.program_sha256`; the manifest at the tag `contract-release-1` does not hold it). For the one published host package, of `eidnara-2026.12.29`, it stands in 0 of the page's three texts (the body of 15,120 bytes, `SHA256SUMS` of 466, `the-checks-of-this-release.md` of 8,067) and in no tracked file; it stands once in the package's own `payload-manifest.json`. Of the seven product releases' pages, one holds a host package; five hold no file, and `eidnara-2026.12.28.4` holds the checks alone. Both builds answer `--version` with `eidnara-host 0.1.0 (eidnara-host/0.1.0)`; the package adds its `sha256:` line, the pinned build none.

### 12. What I tried that failed

My first loop over the 70 states reused one binary for many commits: cargo keys a path package by its path under the workspace and takes a source for fresh by its time, and the files that `git archive` wrote carried their commits' times, older than the last build. I saw it because a commit's own directory was refused by "its own" loader. I deleted every record, made each build behind a `touch` of the two crates and a `cargo clean -p` of them, and added a guard: each runner prints the label it was built for, and a binary that prints another marks its state stale. 0 of 79 builds were stale in the run of record. A seat that builds many commits into one target directory needs the same guard.

### 13. What these runs leave unestablished

- Differences finer than verdicts: an answer that no expectation pins can differ between two scripted providers and show in no row here. I recorded no answers across the 70 states.
- Commits off the first-parent line, other hosts, other platforms (x86-64 Linux with glibc alone), and more than one host revision string.
- A client's program or the contract crate's client between the suite and a real build under several suites, and a host program on version 2's directory.
- An older real build under newer suites beyond the pinned build and the one package; builds between 29 December and the tip, so I do not know at which commit the tag's suite began to fail the build.
- The digest of the prototype names source text: it does not name the compiler, the dependencies of `Cargo.lock`, or a case's company in its directory, and a formatting change is a new name.
- Whether the answer-comparing runner can be made to carry the 85 files it does not carry today.
