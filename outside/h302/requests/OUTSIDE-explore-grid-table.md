OUTSIDE explore: the grid, pair by outcome (part 1 of 2: what ran, the counts, the three matrices)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

The result table of the bet "every pair of releases", part 1 of 2; part 2 is `OUTSIDE-explore-grid-table-2.md`. Seat h302 (explore, system), host x86_64 (`uname -m`), 96 cores, 30 December 2026, 00:18 to about 02:25 UTC for the runs. Branch `eid-outside/eid-1/outside-h302-system`, files under `outside/h302/`; the same records under `~/research/outside/h302/`.

**The nine builds.** `r1` `contract-release-1` (`9e3cff10a6cf`), `r2` `eidnara-2026.12.27` (`9bf1e8da97ec`), `r3` `.27.2` (`56769b1cbe57`), `r4` `.28` (`6b9105fe6bc8`), `r5` `.28.2` (`873e59cb362d`), `r6` `.28.3` (`0e915779a4fc`), `r7` `.28.4` (`a932e6fb7f44`), `r8` `.29` (`64398ec5bae7`), `tip` the default branch at `a611e993f0d3`. Of each: a debug `eidnara-host` (`cargo build --locked -p daemon --bin eidnara-host`, 45 to 183 s a build on this host), a release `shm_native.node`, the built plugin bundles (`bun install --frozen-lockfile --ignore-scripts`, `bun run build`, Bun 1.3.14, Node 24.24.0 first on `PATH`), and its `portable-conformance` crate with one example of 40 lines. Every daemon ran on a data root of its own under my scratch directory with a development payload (`--payload-dir`, as `crates/daemon/tests/support/two_builds.rs` starts another build) and an environment that holds nothing but the data root and the two test variables of that file.

**The joints and the runs.** A is the client side, B the daemon and gateway. 81 ordered pairs a joint, the 9 equal pairs as the control; every joint ran twice and agrees in every cell by its one-line summaries, but the two probes in OpenCode (C and F there), which ran once, and twice for the pairs that differ.

| joint | what A is and does | runs |
| --- | --- | --- |
| G | A's case files through A's own `BuildProvider` against B's launcher: the version 1 set of every A, the version 2 set of the seven that hold one | 81 and 63 |
| R | A's published reference client (`reference_client`, which offers version 1) with one Bind, Find and Read at B's gateway over one seeded memory | 81 |
| P | A's Pi and OpenCode plugin in a scripted session over the mock provider against a running daemon of B (`host.connection_file`): a turn, a create, a search, a seeded statement, a second process with a search | 81 pairs, 162 sessions |
| P2 | Pi, the unrefused pairs: create, get, revise, search, archive, search, note write, note read | 27 |
| C | A's Pi plugin at the direct-host fixture of B (the daemon's test fixture with its deterministic model, started by A's own `HermeticHostStack` as `typed-capture-pi.test.ts` starts it): a typed sentence and a second turn, then the rows of `memory_capture_jobs` in B's store | 81 |
| F | the unrefused pairs, and the plugins of `r3` and of the tip with the check of the word switched off against all nine: a Pi session of 16 turns at a window of 20,000 tokens, folded by B's fixture with its deterministic summarizer; behind each turn the count of messages, the first message's size and which turns' marks the request still holds | 45 |
| C and F in OpenCode, and C in Pi with the check off | the same two probes through the OpenCode plugin for the 27 unrefused pairs, and in both harnesses for the plugins of `r3` and of the tip with the check of the word off against all nine fixtures | 45 and 18 |
| L | A's `status`, `start`, `restart`, `stop` at a data root where B's daemon runs | 81 |
| S | A writes a root by its seeding mode (a memory, a correction, a retirement, and where A takes them a memory with an author and one kept for one principal); B starts on it, reads, writes a memory, a correction and an own memory; A starts again and reads; each read as `p-1` and `p-2`, under `[1]` and `[1,2]` | 81 walks, 1,296 bound gateways |
| S2 | A writes three memories in two workspaces; B erases one record and deletes one workspace's memory with its own commands; A starts again, reads, sends its first statement again; the data root's files are searched for the erased words | 81 |
| D | one seeding `put` under one `name`, sent by A, sent again byte for byte by B on the same root, and once more by A; the printed receipts and the count of a Find's results | 81 |
| U | the update and the way back with both parts of one age at each step: plugin and daemon of A write a rule through Pi, those of B over the same root and project find it and write one, those of A again find both | 81 walks, 243 sessions |

**Pairs in each class, by joint.** The five classes are the lead's. "Refused with a sentence" counts a refusal whose words name the side to change.

| joint | works | refused, the sentence names a side | refused or failed, no such sentence | works and silently does less | a store that no longer opens or is damaged |
| --- | --- | --- | --- | --- | --- |
| G, version 1 sets (81) | 81 | 0 | 0 | 0 | 0 |
| R, the reference client (81) | 81 | 0 | 0 | 0 | 0 |
| G, version 2 sets of `r4` to `tip` (54) | 12 | 20 | 11 | 11 | 0 |
| P, both harnesses (81) | 27 | 54 | 0 | 0 | 0 |
| P2 (27) | 27 | 0 | 0 | 0 | 0 |
| C, the capture queue (81) | 27 | 54 | 0 | 0 | 0 |
| F, a folded session, Pi (45) | 45 | 0 | 0 | 0 | 0 |
| C and F in OpenCode, shipped plugins (27) | 27 | 0 | 0 | 0 | 0 |
| C with the check off, both harnesses (18 pairs) | 14 | 0 | 0 | 4 (no row of the user) | 0 |
| L, `status` and `start` (81) | 27 | 0 | 54 | 0 | 0 |
| S (81) | 53 | 0 | 0 | 28 | 0 |
| S2 (81) | 81 | 0 | 0 | 0 | 0 |
| D, a statement sent again (81) | 53 | 0 | 0 | 28 (stored twice) | 0 |
| U (81) | 81 | 0 | 0 | 0 | 0 |

No pair of the nine builds leaves a store that the other does not open, in either order: 243 starts of joint S, 243 of S2 and 243 of U read `"ok":true,"state":"running"`, and no erased or deleted text came back.

**What the three prototypes of the branch move in this table**, each measured on this host and each with its test. The 11 cells of joint G with no sentence: read as a client reads, all 140 case results pass (by a switch in the four older tags), and at the tip `BuildProvider::read_as_a_client()` with `ahead()` passes the tip's cases on a planted later build and prints the line that names the suite as the side to update. The 20 `R-` cells of joint P: with the earlier releases' wire words carried in the build, the plugin of `r7` tells the person at `r8` and at the tip to update the install, and keeps the old sentence at the six earlier daemons (8 of 8 refused cells of that plugin, 7 of 7 of the tip's). The 54 refused cells' tool results: with one more state in the memory client, all 42 results of the tip's plugin at the seven daemons of another word name the cause.

**Joint P, the plugin of the row at the daemon of the column.** `=` equal pair, `W` works, `R+` refused and the plugin is the newer part, `R-` refused and the plugin is the older part. Pi and OpenCode agree in every cell.

```
        r1  r2  r3  r4  r5  r6  r7  r8  tip
r1:     =   W   W   W   W   W   W   W   W
r2:     W   =   W   W   W   W   W   W   W
r3:     R+  R+  =   R-  R-  R-  R-  R-  R-
r4:     R+  R+  R+  =   R-  R-  R-  R-  R-
r5:     R+  R+  R+  R+  =   R-  R-  R-  R-
r6:     R+  R+  R+  R+  R+  =   R-  R-  R-
r7:     R+  R+  R+  R+  R+  R+  =   R-  R-
r8:     R+  R+  R+  R+  R+  R+  R+  =   W
tip:    R+  R+  R+  R+  R+  R+  R+  W   =
```

27 `W` with the diagonal, 34 `R+`, 20 `R-`. Joint L has the same 54 cells refused (`incompatible_daemon`, `align_versions`), and `restart` and `stop` take effect in all 81. Joint C has the same matrix: in the 27 `W` cells the typed sentence and the answer stand in the fixture's capture queue behind the first turn (4 rows behind two turns, the same 16 columns), also from the two plugins that predate the wire word at every later fixture; in the 54 refused cells the queue holds no row. Joint F: the trace of the 16 turns is the daemon's alone, one trace at `r1`'s fixture and one at every later fixture, and each of the 45 runs equals the trace of that fixture's own build; no plugin of another age applies a fold differently. In OpenCode the turn at which a fold lands varies between two runs of one pair, and every session at a fixture from `r2` on ends in one state (3 messages, the same history, 5 of the 16 marks); at `r1`'s fixture five of seven OpenCode runs were not folded at all (31 messages, all 16 marks kept), the one run of its own plugin among them, and two ended folded (3 messages, 5 marks). With the check of the word off, the plugins of `r3` and of the tip leave the fixture's own rows at the seven fixtures from `r3` on and no row of the user at the fixtures of `r1` and `r2`, in Pi and in OpenCode, twice each: the one loss that the word keeps out (`OUTSIDE-explore-refusal-knows-no-direction.md`).

**Joint G, version 2 sets: the suite of the row against the build of the column**, as passed / failed / not served. The version 1 sets have no failed case in any of the 81 cells (31 passed and 6 not served for `r1`'s 37 on every build; 33 and 7 for `r2`'s 40, 35 and 7 for the 42 of `r3` to `r8`, 40 and 9 for the tip's 49, on every build from `r2` on; on `r1` two or three of the later cases more read not served, for the source `host_records` that `r1` does not list).

```
        r1       r2       r3       r4        r5        r6        r7        r8        tip
r3:     0/10/0   0/10/0   0/10/0   0/10/0    0/10/0    0/10/0    0/10/0    0/10/0    0/10/0
r4:     0/10/0   0/10/0   0/10/0   10/0/0    10/0/0    10/0/0    0/10/0    0/10/0    0/10/0
r5:     0/14/0   0/14/0   0/14/0   10/4/0    14/0/0    14/0/0    0/14/0    0/14/0    0/14/0
r6:     0/14/0   0/14/0   0/14/0   10/4/0    14/0/0    14/0/0    0/14/0    0/14/0    0/14/0
r7:     0/17/1   0/18/0   0/18/0   13/5/0    17/1/0    17/1/0    18/0/0    5/13/0    5/13/0
r8:     0/47/2   0/48/1   0/48/1   3/32/14   4/31/14   4/31/14   5/30/14   33/0/16   33/0/16
tip:    0/52/2   0/53/1   0/53/1   3/37/14   4/36/14   4/36/14   5/35/14   38/0/16   38/0/16
```

How the 54 cells of `r4` to `tip` fall into the classes: works 12 (the 6 equal pairs; `r4` on `r5` and `r6`, `r5` on `r6`, `r8` on `tip`; `r6` on `r5` and `tip` on `r8`). Refused with a sentence 20: every suite on `r1`, `r2`, `r3` (18 cells), whose gateways bind version 1 alone and answer the Bind `unsupported_version` with the versions they serve; the suite counts each case as failed ("expected Bound ..., it is UnsupportedVersion"), since it knows not served by capability and not by version; and `r5` and `r6` on `r4` (2 cells), where the four failed cases send an `end`, which `r4` does not define and refuses with `malformed_request`, the contract's word for a request a build does not serve. No such sentence 11: the suite is older than the build, and each failure reads "the provider failed: the gateway's answer holds what its decoding does not keep, first at ..." (the finding `OUTSIDE-explore-suite-reads-strictly.md`; all 11 are green once the line is read as a client reads it). Silently less 11: the suite is newer than a build that binds version 2 (`r7` on `r4`, `r5`, `r6`; `r8` and `tip` on `r4` to `r7`), and the build leaves out members that the later release sends; part 2 names them. `r3`'s row is outside the count: its build binds no version 2 and its provider "carries no `reach`", so its set is red on its own build too.

**Joint S, the writer of the row, the second build of the column.** `W` every answer equal both ways, `L` one row differs.

```
        r1  r2  r3  r4  r5  r6  r7  r8  tip
r1:     =   W   W   W   W   W   W   L   L
r2:     W   =   W   W   W   W   W   L   L
r3:     W   W   =   W   W   W   W   L   L
r4:     W   W   W   =   W   W   W   L   L
r5:     W   W   W   W   =   W   W   L   L
r6:     W   W   W   W   W   =   W   L   L
r7:     W   W   W   W   W   W   =   L   L
r8:     L   L   L   L   L   L   L   =   W
tip:    L   L   L   L   L   L   L   W   =
```

Joint D has the same 28 cells as joint S: in each, the statement that A sent first is stored a second time under another `object_id` when B sends it, and both builds then answer the Find with two results of one text; in the other 53 cells B prints A's receipt and the Find has one result.

Part 2 (`OUTSIDE-explore-grid-table-2.md`) names each silent loss with its member or row and its smallest pair, holds the table against the README's list, and states what the runs leave unestablished.
