OUTSIDE explore: result table, part 3 of 3: the repository's own isolation target at the tip, ten times on each daemon and under load; 128 and 256 organizations; first starts at once; the modes under a root

## What I need

Nothing. This is the third part of the result table of an outside seat's bet, filed ahead of its result note.

## What I have

Seat outside-h385-system (explore, system; O2.7); host, builds and scripts as part 1 (`OUTSIDE-explore-result-table`) gives them.

### Table 6. "The isolation test set passes": the repository's target at the tip's own sources, on this host

The four files that my two prototype commits touch were put back to f33db02f65648f12846cb86cc0eedf018649dc23 for these runs (`git diff --cached --stat f33db02f65 -- crates` printed nothing), and restored behind them. Command, as the target's head and the README give it: `cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_isolation --success-output final`, and the same with `PORTABLE_ISOLATION_DAEMON=build` in the environment.

| daemon | runs | runs that passed | tests of a run | the six case tests | the run's own time (`Summary`) | the counts line of every run |
| --- | --- | --- | --- | --- | --- | --- |
| the fixture daemon, host idle | 10 | 10 | 34 run, 34 passed, 0 skipped | 6 of 6 in every run | 4.41 to 7.09 s; 19.39 s in the first, which built the fixture inside the run | `isolation-counts unauthorized_disclosure=0 prohibited_retention=0 duplicate_effect=0 none=0` |
| a real build's daemon (debug profile, development payload), host idle | 10 | 10 | 34 run, 34 passed, 0 skipped | 6 of 6 in every run | 25.75 to 25.77 s, of which `case5_a_revoked_membership` 25.76 s | the same line |
| the fixture daemon, 96 busy loops on the 96 cores | 1 | 1 | 34 run, 34 passed | 6 of 6 | 34.06 s (with the fixture's build inside) | the same line |
| a real build's daemon, 96 busy loops | 1 | 1 | 34 run, 34 passed | 6 of 6 | 26.48 s | the same line |

The tables of a run hold 86 probes (23, 5, 8, 9, 12 and 29 in cases 1 to 6), each reported `same` on the fixture daemon; on a real build's daemon 77 are `same` and the nine of case 1 that the target's head names did not run there. The registry `crates/daemon/tests/portable_isolation/findings.tsv` holds no row. So on this host, at the tip, the set passed 22 of 22 times, also with every core busy. What that does not show is said by the target itself: the cases are built "as far as a host can express" them, both sides of a two-root probe run as one user, and nine probes need a user configuration that a real build's daemon does not get there.

With my two prototype commits in the tree the same two commands passed as well (34 of 34 each, 4.70 s and 25.78 s, the same counts line; `outside/h385/checks/`).

### Table 7. Looking for a bound on N (`outside/h385/many.sh tip <N> <seq|par> <dir>`: a root and a daemon each, one note under equal names, each organization asks for its own mark and its two neighbours' and reads the shared key)

| N | starts | all started | every daemon `running` | a start, ms: least / median / most | Finds, not as required | Reads, of another organization's text | the daemons' PSS, sum and mean | threads of the N daemons |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 128 | one after the other | 56.7 s | 128 of 128 | 430 / 433 / 469 | 384, 0 | 128, 0 | 16,846 MB, 131.6 MB | 1,109 |
| 64 | all at once | 6.9 s | 64 of 64 | 2,387 / 6,604 / 6,796 | 192, 0 | 64, 0 | 8,580 MB, 134.1 MB | 647 |
| 256 | all at once | 29.3 s | 256 of 256 | 7,181 / 28,401 / 28,708 | 768, 0 | 256, 0 | 33,663 MB, 131.5 MB | 2,308 |

No bound on N was met up to 256 daemons of one user on this host (369 GB of memory, `ulimit -u` unlimited, 65,535 descriptors a process). First starts at once are held by the copy of the build under each root: 256 starts wrote 15.3 GB in 29.3 s, about 520 MB/s, and each waited for it (28.4 s median against 0.43 s alone); every one still answered `running`. Each stop answered `stopped`.

### The modes under a root

A root made with mode 755 was accepted (`start` answered `running` in 437 ms), as the contract's rule gives it ("not writable by group or other"). Under it the product's own two directories, `eidnara` and `.eidnara-coordination`, and every directory below them had mode 700, and every file of the product mode 600: the stores (`kernel.sqlite`, `store.db` and their logs), `connection.json`, `host-lifecycle.json`, the log, the locks; the socket `setup.sock` 600. So a user of another organization on the same machine opens none of them, also where the host did not make the root with 700 itself. (`find . -maxdepth 4 -printf '%m %y %p\n'` under a live root; the one file of mode 644 was the seeding marker that I made with `touch`.)

### The environment the binary reads, by its source

Beside the census of part 2: the source of six crates that a daemon and a gateway are built from (`host-runtime`, `daemon`, `portable-gateway`, `kernel`, `memory-store`, `storage`; directories named `tests` left out) names `XDG_RUNTIME_DIR`, `XDG_CACHE_HOME` and `XDG_STATE_HOME` nowhere and `TMPDIR` in two lines (`rg`): a test's message, and a comment in `crates/daemon/src/lib.rs` that says why SQLite's temporary directory is pinned ("so pages of a store would leave the data root" otherwise); it calls the standard library's temporary directory in test modules alone. SQLite's temporary files stand under the root (`<root>/eidnara/sqlite-tmp`). The variables of the environment that this source does name beside `XDG_DATA_HOME`, `XDG_CONFIG_HOME` and `HOME` are `TZ`, `PATH`, the proxy's (`HTTPS_PROXY`, `HTTP_PROXY`, `NO_PROXY`), the model providers' keys and regions (`ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `AWS_…`) and names of the product's own that begin with `EIDNARA_`; my runs set none of them, so what a daemon does with a provider's key of one organization is in no figure here. A host that gives two organizations a data root each and leaves `XDG_CONFIG_HOME` and `HOME` equal shares the user's configuration file between them (table 4); a user of its own for each, as the rule has it, parts that too.

### One more limit, on the comparison of the two builds

The run of eight callers at once has two speeds in either build (about 2.7 to 3.0 s and about 3.2 to 3.75 s for the 800 Finds); I did not find what decides between them. The daemon's file-backed memory does not tell them apart (44.5 to 44.8 MB in fifteen of the eighteen runs, fast and slow).
