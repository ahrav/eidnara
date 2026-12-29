OUTSIDE explore: an offline checker for the whole data root (57 rules, each shown to fail by a planted break), and the ten rules of it that would earn a place in `eidnara doctor`

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h260 (explore, fields), build of the default branch at `6b2eedd55`, host x86_64. Branch `eid-outside/eid-1/outside-h260-fields`, directory `outside-h260/`: the list `RULES.md`, the checker `rootcheck/rootcheck.ts` (Bun 1.3.14, `bun:sqlite`, about 1,200 lines), the planter `rootcheck/plant.ts`.

**The idea, from file systems and databases.** fsck, `DBCC CHECKDB` and PostgreSQL's `amcheck` read everything, change nothing, and name each place where two structures disagree. A data root of this product holds seven structures written by seven roads (kernel store, Memory Store, search projection, evidence objects, capture queue, session records, lease and run files). The product checks many joins where a request meets a row and few as a whole: of the 57 rules below, two lookups of the source and the seat's own reading found 10 checked at the daemon's start, 27 at a use, and 20 nowhere (`RULES.md`, with the line for each). The check ids that I found in the launcher, the host runtime and the CLI's doctor are seven, all of the launch and the transport (`artifact.current_generation`, `artifact.harness_copy`, `lifecycle.fences`, `lifecycle.publication`, `readiness.storage`, `readiness.kernel`, `readiness.transport`; a grep, not a reading of every doctor path, and the CLI adds its checks of a harness's install and configuration); none of them reads one store against another.

**What the prototype is.** `bun rootcheck.ts ROOT [--json] [--no-hash]` on a stopped root or a copy. It copies each SQLite file with its log into a scratch directory and opens the copy, so a log left by a kill is read as the next start would read it and the root keeps its bytes. It reports by rule: how many things it checked, how many break the rule, up to three examples. An example is an id, a digest or a commit number; it prints no text of a stored statement. Rules are of three kinds: a break (two structures disagree), residue (something is left; the rule says who takes it, if anyone), a note (a state the product allows, counted).

**That it can fail.** `plant.ts` plants one break for each rule in a copy of a root (a row edited with the copy's triggers dropped, a file written, changed or removed) and runs the checker: 57 of 57 plants were named by their rule (`evidence/plants.log`: "56 plants named, 0 missed, of 56" in one run, and the plant of S14, the last rule, in a run of its own). The first run named 48 of 53; the five misses were faults of the plants or of rules that did not apply to a cleanly stopped root, and are fixed.

**What it found on roots the product made** (the table: request `OUTSIDE-explore-table-1`):
- breaks that a start does not repair: U01, Q03 and Q05 (findings `half-delete-comes-back` and `half-delete-opencode-road`), S01 (finding `restore-leaves-search-dead`), S04 to S07 (finding `restore-context-variant`);
- residue that a start cleans: K12 (staging files, 69 of 445 killed roots), K22 (open reservations, 32 of 445);
- residue that nothing takes: K13, S08, S11 (finding `residue-no-pass-takes`);
- every other break rule read 0 on every root of every road.

**What it costs** (this host, warm page cache, the same build three times each):

| Root | Kernel objects | Object files | Wall | Peak memory |
| --- | --- | --- | --- | --- |
| 1,000 memories (`m1000`: 1,100 revisions) | 5,504 | 1,100 | 0.22, 0.22, 0.22 s | 60 MB |
| 50,000 memories (`m50000`: 55,000 revisions, kernel file 1.49 GB) | 275,004 | 55,000 | 14.06, 14.16, 14.02 s | 119 to 126 MB |
| the 445 killed roots behind their start (46 to 1,785 memories) | | | median 0.13 s, largest 0.61 s | 72 MB at the largest |

At 50,000 the time is: copy 0.13 s, derived tables 2.5 s, reading and hashing the object files 0.85 s, rules 10.6 s, of which SQLite's own page and foreign-key check of the kernel file is 3.0 s (K03). Cold, with every file of the root advised out of the page cache, it took 50.5 s three times (the 55,000 object files 32.5 s of it), and 0.96 s at 1,000. One thing the timing showed: a copy of a store by reference (a reflink, which `cp` and `copyFileSync` take on this XFS volume) leaves the copy's pages out of the page cache, and SQLite's check then read 37 MB one page a read from the volume in 9 s against 0.04 s from the cache; the checker copies by bytes for that reason.

**Ten rules for `eidnara doctor`.** Chosen by three tests: a road of the product broke it (or a documented road does), the daemon checks it nowhere or only where a request happens to meet the row, and it costs milliseconds. Cost is the rule's own time at 50,000 memories and, for the queue and search rules, on the largest killed root (1,785 memories, 943 queue rows, 493 search rows).

| Rule | Sentence | Broken by | Cost |
| --- | --- | --- | --- |
| U01 | a session whose use records all read deleted has no session record from before the delete | a kill inside `session.delete`: 38 of 445 roots, stays | under 1 ms |
| Q03 | no waiting capture job belongs to a deleted session | the same: 131 jobs, stays | 1 ms |
| Q05 | no live memory was stored from a session behind that session's delete | the same, once a model answers: 30 memories | 9 ms |
| D01 | no noted deletion waits under `context/deletions` | a daemon that was off when OpenCode deleted a session (by design; a count tells the person that a delete is still owed) | under 1 ms |
| S01 | the selected search family stands and holds its file | the README's copy of `eidnara` put back: stays | under 1 ms |
| S03 | the projection was built from this kernel store | one store put back alone | under 1 ms |
| S04 | the projection's checkpoint is not beyond the kernel's tip | the README's copy of `eidnara/context` put back: stays (the daemon notices, as `Corruption`, and cannot rebuild) | under 1 ms |
| Q01 | each stored capture job has the kernel's receipt, and names no commit beyond the tip | one store put back alone; no check found | 1 to 4 ms |
| Q02 | each job the kernel holds a receipt for is marked stored | a kill between the kernel commit and the mark: 2 of 24 kills under a model; a start leaves it, the next capture pass ends it by the receipt | under 1 ms |
| K07 | each live evidence row has its object file of the recorded length (no hashing) | a store put back without its objects; checked only when a read meets the row | 0.6 s at 110,000 rows |

The ten as one command of the prototype: `bun rootcheck.ts ROOT --no-hash --only=U01,Q03,Q05,D01,S01,S03,S04,Q01,Q02,K07`. Two runs each: 0.07 s at 1,000 memories; 3.67 s and 3.65 s at 50,000 (8.42 s cold), of which 2.46 s is the derived tables that the prototype builds for every rule and 0.59 s the ten rules; 0.20 s on the largest killed root. It names Q05 and U01 on the root of the half-delete run and S04 on the root of the `context` restore.

An eleventh came with the last run: E01, "of a memory whose text was erased, no object file of its descriptors' evidence stands, and no payload of its search rows", broken by an erase that its caller did not carry to `done` (12 of 16 erases cut by a kill; finding `erase-owed-nowhere`), 3 to 12 ms. A twelfth came with the restore's control and is the best single rule for that road: S13, "the lifecycle's intent record names this kernel store, an attempt whose receipt the kernel holds, and a consumer that the kernel knows" (one small file and two lookups, under 1 ms); it is the only rule that speaks where `eidnara` and `search-families` came back without `search-lifecycle` (finding `restore-control`), and it would take S03's place among the ten, since no run broke S03. A thirteenth, from the seat's last hour: S14, "a rebuild that the lifecycle's record holds in work has an episode of its allowance left" (the same small file); it names the search that two daemon lives cut inside the restart's rebuild leave blocked while `eidnara-host status` reads healthy (finding `search-frozen-behind-short-lives`).

Beside them, as counts of what is kept: K13, S08, S11 and K10's note (bytes of ended things still on disk). The Memory Store has no whole-file check anywhere (M01: 2 to 42 ms here); the kernel's open already runs `quick_check(1)`.

**The smallest change that would carry them.** The ten are SQL over tables the daemon already holds open, plus two directory reads. The daemon could answer them behind one wire request that `doctor` asks (the stores are open and consistent there, so no copy is needed), each as a check with a count and a remediation: for U01 and Q03 "send the delete again", for S01 "remove `search-families` and rebuild". I did not build that; the prototype is the offline program.

**Limits.** The rules were written from the schema and two lookups of the source in one afternoon; the lookups found twelve premises of the first list wrong or too wide, ten rules were changed and two carry a note (`RULES.md`, "Seat's note"). A rule that reads 0 on every root shows that these roads did not break it, not that it cannot break. The 445 kill roots have no model, so capture stored nothing in them; the scripted week, 25 kills of it and seat h227's 22 roots cover capture. No run cut power or moved a clock, and the restores (one run for each of four units of a copy) are where S03, Q01 and K07 would speak. The 50,000-memory root holds no sessions and no search.
