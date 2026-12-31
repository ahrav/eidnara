OUTSIDE use: result table, part 1: the operator's counting lines behind each event, on an installed build with no harness

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h439 (use, ergonomics), host x86_64 by `uname -m`, for the source's statement O3.1. Release build of the default branch at 92e7843059a468ee462ce5c7177fbfa0b19b807f, built and installed by the README's Install block into a directory of the seat's own (`eidnara-host --version`: `sha256: 8e3b9013a4280825619f03c939216f13fd5b4e3d93eb837c9c8fe23c7a9b9811`; cargo's release step 112 s, the other steps 21 s together). One daemon started with `eidnara daemon start` under a data root of the seat's own; no harness, no model, no clock touched. Memories by the README's seeding statement, each with the word `harbor` and a made-up word of its place. Each look reads `eidnara projects --json`, `eidnara-host workspace show` and one Find for `harbor` through a gateway of the same build (version 1, `limit` 32); the export's line is read where the place was archived for it.

Every cell was read twice: the walk of 13:16 to 13:25 UTC on data root a, and `rig/walk.sh` whole on a fresh data root c at 13:34. The 19 lines of `show` and Find of the two passes are equal byte for byte, and the 12 lists are equal once the two projects' digests, which follow their paths, are named. Behind the table: `outside/h439/out/looks.log`, `acts.log`, `seed.log`, `map.log` and `out2/` on the seat's branch.

`list` is the count on the place's line of `eidnara projects` (`memories stored: N`); `show` is `"memories"` of `workspace show`; `export` is the line of `workspace export`, cut to the members that are not 0; `Find` is the number of results, each with `"outcome":"complete"`.

| Look | Event, made by | list | show | export | Find | For O3.1 |
| --- | --- | --- | --- | --- | --- | --- |
| L01 | three puts into `w-plain` | 3 | 3 | | 3 | for |
| L02 | two corrections of one of two memories in `w-corr` (seeding `correct`) | 2 | 2 | `"records":2,"revisions":4` | 2, the corrected key at revision 3 | for: a corrected memory counts once; the file marks the two earlier texts `corrected` |
| L03 | a retirement of one of three in `w-ret` (seeding `retire`) | 2 | 2 | `"records":3,"revisions":3,"retired":1` | 2 | for: the three lines agree once `retired` is taken off; the retired text stays in the file as `retired`, as the README says |
| L04 | `w-exp`: a fact, a rejected approach with `Expires at` in 2023, one 100 s ahead, one without | 4 | 4 | `"records":4,"revisions":4`, each line `"state":"live"` | 3 | against: see L09 |
| L09 | 18 s behind the second expiry | 4 | 4 | (as L04) | 2 | **against**: the expiry reaches the Find and no count; finding `OUTSIDE-use-an-expired-approach-is-counted-exported-and-read.md` |
| L05 | `workspace erase-record` of one of three in `w-erase`: `{"joined":[],"state":"done"}`, exit 0, 213 ms | 2 | 2 | `"records":2,"revisions":2`, `"erased":1` | 2 | for |
| L06 | `workspace delete-memory` of `w-del`: `{"joined":[],"state":"done"}`, exit 0, 3,067 ms | no line | 0 | `"records":0`, `"erased":3` | 0 | for the count; the list keeps no trace that a place was deleted |
| L07 | `workspace archive` of `w-arch`: `{"state":"archived","at":"2026-12-31T13:17:44Z"}` | 3, the line as before | 3, `"state":"archived","operator":"opr-h439"` | `"records":3,"revisions":3` | 0 | the list has no word for the archive; finding `OUTSIDE-use-the-list-reads-an-archived-workspace-as-any-other.md` |
| L08 | `workspace archive` of `w-never`, an id never written | no line | 0, `"state":"archived"` | | 0 | the same finding |
| L10 | `w-own`: one memory of the workspace, two kept for `ann`, one for `bob` (seeding `author`, `own`) | 4 | 4, `"kept_for_one_person":3` | `"records":4`, `"kept_for_one_person":3` | 1 under version 1; under version 2 `ann` 3, `bob` 2, `carl` 1 | for: the wire document says that the count holds each principal's rows; the list has no word for how many are one person's, `show` has |
| L11 | `mv` of a project's folder (2 memories, seeded with `--directory`) | 2, under the old digest, `(no path is kept for it)` | at the new path 0; at the old path `show refused with directory_unresolved`, exit 1 | | 0 at the new path | as the README says of a move; nothing ties the line to the folder, finding `OUTSIDE-use-a-line-of-the-list-joins-no-workspace-line.md` |
| L12 | `erase-record` of the corrected memory by the id of its first correction (three revisions): `done`, exit 0, 2,856 ms | 1 | 1 | `"records":1,"revisions":1`, `"erased":1`; the file holds `zqcorr2` alone | 1 | for: the three texts stand in 0 files under the data root (`grep -r -a`) |
| E11, E12 | a rebuild of the search files: `eidnara-host search rebuild` | | | | | not reached: `search status` reads `"admission":{"reason":"no_manifest","state":"refused"}` and `"blocked":"admission closed: runtime-manifest.json is absent"`; `search rebuild` answers `{"kind":"terminal","terminal":"not_current"}`, exit 1. The README's Install block leaves search without its admission, so this build has no search files to rebuild. Seat h398 took those commands. |
| E17 | `eidnara daemon stop`, then the list | stdout empty, stderr `Projects failed: the daemon connection file is absent; start the daemon first.`, exit 1, also with `--json` | | | | the advice is right. With `--json` a script gets no object: of the command's failures two are objects (`{"kind":"unavailable"}`, `{"kind":"incompatible",…}`) and this one is a sentence on standard error, where `eidnara daemon status --json` prints an object with `"ok":false` (E26) |
| E18 | `eidnara daemon start`, then the list at once and 1 s later | the nine lines as before, twice | | | | for: the counts stand across a restart |
| E21 | one `workspace export` alone | | | written, exit 0 | | the commit log's tip (`search status`, `progress.tip`) stands at 79 before and behind, so "changes nothing in the store" (`--help`) held |
| B01 to B04 | data root b: 260 host workspaces of one memory each | 256 lines and `4 more projects are not shown.`; `--json` `"more":4`, 26,666 bytes | 1 for one of the four | | | the four not shown are those with the greatest digests; one of them deleted: `3 more`, and its digest stands in the list 0 times before and behind. Finding `OUTSIDE-use-a-line-of-the-list-joins-no-workspace-line.md` |

**What the table says.** Of the events that take something away (a correction's earlier text, a retirement, an erase, a delete), each moved the list, `show` and the export's line to the number that a Find reaches: 5 of 5, twice. An expiry moved none of the three (0 of 3). An archive is told by `show` and the export and not by the list. The rebuild was not reachable on an installed build.

**Small things of the command line, with no finding of their own.**

- `eidnara --help` lists eleven commands as a name and a description in two columns, and the twelfth as one sentence in backquotes: `` `eidnara projects [--json]`: show up to 256 projects of this data root, with their stored memory counts and what waits in each, and say how many more were not shown. It reads only and sends nothing to a model. `` Its "Usage:" block names no line of `projects` (record S00).
- `eidnara projects --help` prints `Usage: eidnara projects [--json]` on standard error and exits 2, as `eidnara projects extra` does (E16).
- Under a relative `XDG_DATA_HOME` and under one that names no directory the list answers `Projects failed: the daemon connection file is absent; start the daemon first.` (E27): the same words as for a stopped daemon, which do not say which data root was asked. `eidnara daemon status` prints `Data root:`; the list does not.
- One look takes 160 ms of wall time (S04, L01), 660 ms for four looks at 256 lines (B01).

**Limits.** One host; one build; each cell twice; no harness in this part, so no line with a path or a waiting count (part 2 has those); Find through version 1 but for L10. The store was never read in place; where files were searched, `grep -r -a` ran over the data root without `eidnara/lifecycle`.
