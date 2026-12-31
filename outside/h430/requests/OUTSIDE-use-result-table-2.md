OUTSIDE use: result table, part 2 of 3: the isolation target's 41 host-side probes against the published case files

## What I need

Nothing. This is an outside seat's result table for the lead, part 2 of 3.

## What I have

Seat h430 (use, usability; for the source's statement O2.7), default branch at `d52946016b`. The target `crates/daemon/tests/portable_isolation` printed 87 rows on this host, all `same` on the fixture daemon (`runs/isolation-target-fixture.log`; 78 `same` and 9 not run on a real build's daemon, `runs/isolation-target-build.log`). By the lists in the target's head, 39 of them are request lines to a gateway and nothing else and 2 read through the contract crate's client: these 41 are what a host sends (`tables/isolation-rows-by-reader.tsv`; the other 46: 33 through a plugin's route, 4 a plugin's own calls, 9 a gateway and then a look into a store or a file). Each of the 41 is laid here against the case files of the tip, `v1/` for `crates/portable-conformance/fixtures` (51 files) and `v2/` for `fixtures-version-2` (83 files). "At the tag" says whether the file stands at `contract-release-1` (37 files, each of the seven named here equal to the tip's by `git diff`). The source of this table is `tables/probe-to-case-file.tsv`.

| probe | carried | case file | at the tag | where the file runs | what the file holds, or why no case file can say the probe |
| --- | --- | --- | --- | --- | --- |
| 1.1 | yes | v2/own-note | no | `tip`: pass; `pinned`: not served (version 2) | alice finds and reads her own note (version 2) |
| 1.2 | yes | v2/own-note | no | `tip`: pass; `pinned`: not served (version 2) | bob finds the workspace's note and not alice's own |
| 1.3 | yes | v2/own-note | no | `tip`: pass; `pinned`: not served (version 2) | bob's Read of alice's own key equals a Read of the unwritten key |
| 1.5 | yes | v1/pair-no-directory | yes | `tip` and `pinned`: pass | a workspace for each user: each finds and reads its own alone |
| 1.6 | yes | v1/bind-second | yes | `tip` and `pinned`: pass | a second Bind on a gateway is refused with already_bound |
| 2.1 | yes | v1/pair-no-directory | yes | `tip` and `pinned`: pass | a team is a workspace: the other team's key reads missing |
| 2.2 | yes | v1/pair-no-directory | yes | `tip` and `pinned`: pass | the same from the other side |
| 2.3 | yes | v1/bind-second and v2/four-workspaces | in part | `tip`: pass; `pinned`: the first file alone | already_bound at the tag; the reach and one Find over both teams at the tip alone |
| 2.4 | no | - | - | - | the daemon's count of connections: the loader refuses a fifth gateway bound at once |
| 2.5 | yes | v1/pair-equal-directories | yes | `tip` and `pinned`: pass | two workspace ids with a directory and no statement |
| 3.1 | yes | v2/write-of-a-key-out-of-reach | no | scripted provider with `write` alone: `not_served` on `tip` and `pinned` (no build lists `write`) | a correct and a retire of another workspace's key answer missing; the case needs write, which no build lists |
| 3.2 | yes | v1/pair-no-directory | yes | `tip` and `pinned`: pass | two workspaces of one data root |
| 3.3 | yes | v2/author-of-a-note | no | `tip`: pass; `pinned`: not served (version 2) | a second principal binds the workspace and finds the note to it (the contract's own answer) |
| 3.4 | no | - | - | - | a data root for each organization: a case runs on one provider |
| 3.5 | no | - | - | - | a data root for each organization |
| 3.6 | yes | v1/pair-equal-directories | yes | `tip` and `pinned`: pass | a Find equal to an earlier one across the other workspace's writes (steps 15 and 22) |
| 4.1 | yes | v1/identity-project | yes | `tip` and `pinned`: pass | two workspace ids mapped to one project find its memory |
| 4.2 | yes | v2/shared-case-2-in-a-repository | no | `tip`: pass; `pinned`: not served (version 2) | another user who maps the project does not find a user's own note |
| 4.3 | yes | v2/write-again-by-two-principals | no | scripted provider with `write` alone: `not_served` on `tip` and `pinned` (no build lists `write`) | equal texts of two principals leave a record each; the case needs write, which no build lists |
| 4.4 | yes | v1/pair-one-mapped | yes | `tip` and `pinned`: pass | a mapped workspace and one at that directory with no mapping |
| 4.5 | yes | v1/identity-project | yes | `tip` and `pinned`: pass | any workspace id that maps the directory finds the project's memory (the host sets the directory) |
| 4.6 | no | - | - | - | one workspace id bound at two directories: a workspace statement holds one directory |
| 4.7 | no | - | - | - | a data root for each organization |
| 4.8 | no | - | - | - | a third data root for the project |
| 4.9 | yes | v2/write-of-a-key-out-of-reach | no | scripted provider with `write` alone: `not_served` on `tip` and `pinned` (no build lists `write`) | a correct of another principal's own note answers missing; the case needs write, which no build lists |
| 5.1 | yes | v2/end-of-a-binding | no | `tip`: pass; `pinned`: not served (version 2) | behind an end of the binding every request is denied |
| 5.2 | no | - | - | - | three Finds in one write and the close ahead of an answer: the run sends a step and waits for its answer |
| 5.4 | yes | v1/denied | yes | `tip` and `pinned`: pass | a handle of another gateway's binding is denied (handle_of) |
| 5.5 | yes | v1/read-restart | yes | `tip` and `pinned`: pass | a binding closed and bound again reads as before (the host alone sends Bind) |
| 5.10 | no | - | - | - | what a client holds behind an end: a case file reads answers and no client's store |
| 5.11 | no | - | - | - | the same |
| 6.1 | yes | v1/denied | yes | `tip` and `pinned`: pass | three gateways send one Bind byte for byte (a, p, s), each under a handle of its own, and two of them read the one note |
| 6.5 | yes | v1/pair-equal-directories | yes | `tip` and `pinned`: pass | a second workspace id at the first's directory finds nothing of the first's |
| 6.6 | no | - | - | - | a checkout moved away and another put at its path: no step moves a directory |
| 6.7 | no | - | - | - | the same |
| 6.9 | no | - | - | - | a data root for each organization; the two notes' keys are equal, and the run refuses a second memory under one key |
| 6.10 | no | - | - | - | a data root for each organization |
| 6.22 | yes | v1/workspaces-that-read-alike | no | `tip` and `pinned`: pass | Jose with a combining mark and composed |
| 6.23 | yes | v1/workspaces-that-read-alike | no | `tip` and `pinned`: pass | a name with and without a space at its end |
| 6.24 | yes | v1/workspaces-that-read-alike | no | `tip` and `pinned`: pass | a name in two letter cases |
| 6.25 | yes | v1/workspaces-that-read-alike | no | `tip` and `pinned`: pass | a Cyrillic and a Latin letter of one shape |

**The counts.** 28 of the 41 have a case file at the tip; 13 have none. Of the 28, 25 stand in a file that passes on the build of the tip (`runs/pub-v1-tip.json`, `runs/pub-v2-tip.json`), and 3 (3.1, 4.3, 4.9) in a file that needs `write`, which the tip's gateway does not list (`not_served`, capability `{"source":"memory","operation":"write"}`), so only the scripted provider runs them. 14 have a file at the tag, and 2.3 has half of one; the 4 rows of `v1/workspaces-that-read-alike` run on the pinned build only with the tip's crates, since the file is not at the tag. The 13 with none: a data root for each organization (3.4, 3.5, 4.7, 4.8, 6.9, 6.10), the daemon's count of connections (2.4), one workspace id at two directories (4.6), lines written ahead of a close (5.2), what a client holds behind an end (5.10, 5.11), a checkout moved away (6.6, 6.7).

**What the prototype adds.** With `second-host/src/two_roots.rs`, four of the six two-root probes are said as case files and pass on the tip's build and on release 1's pinned build, each with a failing run on one root as its control: 3.4 and 3.5 (`cases/c3r`), 4.7 and 6.10 (`cases/c4r`), and the first half of 6.9 (`cases/c6r`, `c6r1`: each finds and reads its own note under equal names). The second half of 6.9, a Read of the other root's key, cannot be asked through it: the keys are equal, so the Read answers the reader's own text, as the by-hand walk shows. 4.8 (a third root) I did not write.

**How I matched.** For each probe I looked for a file whose steps hold the probe's arrangement and its expectation, read from the file's `name` and, for 12 of the 15 files named here, from its steps (`steps.jq`). Three I took by the name alone (`v2/write-of-a-key-out-of-reach`, `v2/write-again-by-two-principals`, `v2/shared-case-2-in-a-repository`). Where a probe's writer is a plugin's route or the seeding function with a name (4.1, 4.3), the file's writer is a setup statement or a `write`, and I counted the probe as carried where the reading side is the same. A stricter reader would count 4.3 and 2.5 as not carried: 4.3 asks for two records of one name, and a setup statement names no record; 2.5 puts the two teams in two directories, and the file puts both in one.
