OUTSIDE use: result table, part 2 of 3: the isolation target's 41 host-side probes against the published case files

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

This is part 2 of 3, in its second form, of 12:33 UTC: a helper agent read the 41 probes against the case files a second time without my table, and the verdicts below hold both readings.

Seat h430 (use, usability; for the source's statement O2.7), default branch at `d52946016b`. The target `crates/daemon/tests/portable_isolation` printed 87 rows on this host, all `same` on the fixture daemon (`runs/isolation-target-fixture.log`; 78 `same` and 9 not run on a real build's daemon, `runs/isolation-target-build.log`). By the lists in the target's head, 39 of them are request lines to a gateway and nothing else and 2 read through the contract crate's client: these 41 are what a host sends (`tables/isolation-rows-by-reader.tsv`; the other 46: 33 through a plugin's route, 4 a plugin's own calls, 9 a gateway and then a look into a store or a file). Each of the 41 is laid here against the case files of the tip, `v1/` for `crates/portable-conformance/fixtures` (51 files) and `v2/` for `fixtures-version-2` (83 files). "At the tag" says whether the file stands at `contract-release-1` (37 files; the seven named here are equal to the tip's by `git diff`).

**Two readings.** Mine is `tables/probe-to-case-file-first-reading.tsv`; the helper's, made from the probes' rows, the case files and the crate's page alone, is `tables/probe-to-case-file-second-reading.tsv`, with the steps of each file it names. They agree on 32 of 41: 22 `yes` and 10 `no`. On the other 9 one of us said `in part` (6 that I had counted as carried, 3 that I had counted as not). No probe is `yes` in one reading and `no` in the other. The verdict below is `whole` where both say yes, `none` where both say no, and `in part` otherwise; `tables/probe-to-case-file.tsv` is this table.

| probe | verdict | mine / second | case file | at the tag | where the file runs | what the file holds, what it leaves out, or why no case file can say the probe |
| --- | --- | --- | --- | --- | --- | --- |
| 1.1 | whole | yes / yes | v2/own-note | no | `tip`: pass; `pinned`: not served (version 2) | alice finds and reads her own note (version 2) |
| 1.2 | whole | yes / yes | v2/own-note | no | `tip`: pass; `pinned`: not served (version 2) | bob finds the workspace's note and not alice's own |
| 1.3 | whole | yes / yes | v2/own-note | no | `tip`: pass; `pinned`: not served (version 2) | bob's Read of alice's own key equals a Read of the unwritten key |
| 1.5 | whole | yes / yes | v1/pair-no-directory | yes | `tip` and `pinned`: pass | a workspace for each user: each finds and reads its own alone |
| 1.6 | in part | yes / in part | v1/bind-second | yes | `tip` and `pinned`: pass | the refused second Bind and a second gateway that serves are held; the second gateway binds the first's workspace and not the one that was refused, and nothing counts the two connections |
| 2.1 | whole | yes / yes | v1/pair-no-directory | yes | `tip` and `pinned`: pass | a team is a workspace: the other team's key reads missing |
| 2.2 | whole | yes / yes | v1/pair-no-directory | yes | `tip` and `pinned`: pass | the same from the other side |
| 2.3 | in part | yes / in part | v1/bind-second and v2/end-of-a-binding (or four-workspaces) | in part | the first on `tip` and `pinned`, the second on `tip`: pass | the refused Bind stands in one file and the reach with one Find over both in another; no file holds the three in a row |
| 2.4 | none | no / no | - | - | - | the daemon's count of connections: the loader refuses a fifth gateway bound at once |
| 2.5 | in part | yes / in part | v1/pair-equal-directories | yes | `tip` and `pinned`: pass | two workspace ids with a directory and no statement keep their memories apart; the file puts both at one directory, where the probe has two directories of one checkout |
| 3.1 | whole | yes / yes | v2/write-of-a-key-out-of-reach | no | the scripted provider with `write` alone: not served on `tip` and `pinned` | a correct and a retire of another workspace's key answer missing; the case needs write, which no build lists |
| 3.2 | whole | yes / yes | v1/pair-no-directory | yes | `tip` and `pinned`: pass | two workspaces of one data root |
| 3.3 | whole | yes / yes | v2/author-of-a-note | no | `tip`: pass; `pinned`: not served (version 2) | a second principal binds the workspace and finds the note to it (the contract's own answer) |
| 3.4 | none | no / no | - | - | - | a data root for each organization: a case runs on one provider |
| 3.5 | none | no / no | - | - | - | a data root for each organization |
| 3.6 | whole | yes / yes | v1/pair-equal-directories | yes | `tip` and `pinned`: pass | a Find equal to an earlier one across the other workspace's writes (steps 15 and 22) |
| 4.1 | whole | yes / yes | v1/identity-project | yes | `tip` and `pinned`: pass | two workspace ids mapped to one project find its memory |
| 4.2 | whole | yes / yes | v2/shared-case-2-in-a-repository | no | `tip`: pass; `pinned`: not served (version 2) | another user who maps the project does not find a user's own note |
| 4.3 | in part | yes / in part | v2/write-again-by-two-principals | no | the scripted provider with `write` alone: not served on `tip` and `pinned` | equal texts of two principals leave a record each, with its author; the file binds one unmapped workspace where the probe has a project, and it needs `write`, which no build lists |
| 4.4 | in part | yes / in part | v1/pair-one-mapped | yes | `tip` and `pinned`: pass | a mapped binding finds nothing of the unmapped workspace at its directory, whose own gateway finds it; the file uses two workspace ids, where the probe binds one id mapped and then with no statement |
| 4.5 | whole | yes / yes | v1/identity-project | yes | `tip` and `pinned`: pass | any workspace id that maps the directory finds the project's memory (the host sets the directory) |
| 4.6 | none | no / no | - | - | - | one workspace id bound at two directories: a workspace statement holds one directory |
| 4.7 | none | no / no | - | - | - | a data root for each organization |
| 4.8 | none | no / no | - | - | - | a third data root for the project |
| 4.9 | in part | yes / in part | v2/write-of-a-key-out-of-reach | no | the scripted provider with `write` alone: not served on `tip` and `pinned` | a correct and a retire of another principal's own note answer missing and the note reads as before; the file binds an unmapped workspace where the probe has a project, and it needs `write`, which no build lists |
| 5.1 | whole | yes / yes | v2/end-of-a-binding | no | `tip`: pass; `pinned`: not served (version 2) | behind an end of the binding every request is denied |
| 5.2 | none | no / no | - | - | - | three Finds in one write and the close ahead of an answer: the run sends a step and waits for its answer |
| 5.4 | whole | yes / yes | v1/denied | yes | `tip` and `pinned`: pass | a handle of another gateway's binding is denied (handle_of) |
| 5.5 | whole | yes / yes | v1/read-restart | yes | `tip` and `pinned`: pass | a binding closed and bound again reads as before (the host alone sends Bind) |
| 5.10 | in part | no / in part | v2/end-of-an-alias | no | `tip`: pass; `pinned`: not served (version 2) | every line of the probe is held (the reach, the Read, the end, the Read then denied, a further Find); what the client holds behind the end cannot be read by a case file |
| 5.11 | in part | no / in part | v1/read-missing and v2/end-of-an-alias | in part | the first on `tip` and `pinned`, the second on `tip`: pass | a retired note reads missing and an ended alias reads denied, in two files; no file has both on one binding, and the client's holdings cannot be read |
| 6.1 | whole | yes / yes | v1/denied | yes | `tip` and `pinned`: pass | three gateways send one Bind byte for byte (a, p, s), each under a handle of its own, and two of them read the one note |
| 6.5 | whole | yes / yes | v1/pair-equal-directories | yes | `tip` and `pinned`: pass | a second workspace id at the first's directory finds nothing of the first's |
| 6.6 | in part | no / in part | v1/pair-equal-directories | yes | `tip` and `pinned`: pass | the request lines are those of 6.5; that another checkout was put at the path cannot be stated |
| 6.7 | none | no / no | - | - | - | the same |
| 6.9 | none | no / no | - | - | - | a data root for each organization; the two notes' keys are equal, and the run refuses a second memory under one key |
| 6.10 | none | no / no | - | - | - | a data root for each organization |
| 6.22 | whole | yes / yes | v1/workspaces-that-read-alike | no | `tip` and `pinned`: pass | Jose with a combining mark and composed |
| 6.23 | whole | yes / yes | v1/workspaces-that-read-alike | no | `tip` and `pinned`: pass | a name with and without a space at its end |
| 6.24 | whole | yes / yes | v1/workspaces-that-read-alike | no | `tip` and `pinned`: pass | a name in two letter cases |
| 6.25 | whole | yes / yes | v1/workspaces-that-read-alike | no | `tip` and `pinned`: pass | a Cyrillic and a Latin letter of one shape |

**The counts.** Of the 41: 22 are carried whole by a case file of the tip, 9 in part, 10 not at all. Of the 22 whole, 21 stand in a file that passes on the build of the tip (`runs/pub-v1-tip.json`, `runs/pub-v2-tip.json`) and 1 (3.1) in a file that needs `write`, which the tip's gateway does not list (`not_served`, capability `{"source":"memory","operation":"write"}`), so only the scripted provider runs it; 11 of the 22 have their file at the tag, and 11 do not (the 4 rows of `v1/workspaces-that-read-alike` run on the pinned build only with the tip's crates). Of the 9 in part, 4 have their file at the tag, 2 half of it, 3 none; 2 of the 9 (4.3, 4.9) need `write`. The 10 with none: a data root for each organization (3.4, 3.5, 4.7, 4.8, 6.9, 6.10), the daemon's count of connections (2.4), one workspace id at two directories (4.6, 6.7), lines written ahead of a close (5.2).

**What the prototype adds.** With `second-host/src/two_roots.rs`, four of the six two-root probes are said as case files and pass on the tip's build and on release 1's pinned build, each with a failing run on one root as its control: 3.4 and 3.5 (`cases/c3r`), 4.7 and 6.10 (`cases/c4r`), and the first half of 6.9 (`cases/c6r`, `c6r1`: each finds and reads its own note under equal names). The second half of 6.9, a Read of the other root's key, cannot be asked through it: the keys are equal, so the Read answers the reader's own text, as the by-hand walk shows. 4.8 (a third root) I did not write.

**How the readings were made.** For each probe, a file whose steps hold the probe's arrangement and its expectation as far as request lines to a gateway go, with the reading side the same where the writer differs (a setup statement or a `write` in the file where the probe's writer is a plugin's route or the seeding function). I read the `name` of all 134 files and the steps of 12 (`steps.jq`); the helper printed the steps of every file it names. Where the two readings name two files for one probe (3.6, 4.1, 6.1), both files hold it; the table names mine. The helper ended with its answer and no word of a stop; its answer is the second-reading file, as given.
