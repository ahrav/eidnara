OUTSIDE explore: the result table, part 2 of 2: the Find road under the prototype, the ranked route behind a retirement, the standard installation's search under stale marks, and the roads read and not run

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h469 (explore, fields), host x86_64, default branch at 77cc66a2066f25e6b247a503f3099ffd30109e1d. Part 1 (`OUTSIDE-explore-table-1`) holds the road of the gateway's Find at the tip and how its cells were run.

**1. The gateway's Find under the prototype of two partial indexes** (the commit "Prototype (outside seat h469): the matching walk reads a scope's live rows through an index of them"; finding `OUTSIDE-explore-dead-rows-in-every-find`). The same command, kinds, stages and columns as part 1; every cell is full here too, and the times no longer grow with the dead rows (`filler`, the control of live rows, grows as at the tip; the page's statement is not changed):

| run | rows made | term-8 results | term-16 results | absent-8 results | term-8 first ms | term-8 median ms | term-16 median ms | absent-8 median ms | page median ms |
|---|---|---|---|---|---|---|---|---|---|
| proto-retired-a | 0 | 8 of 8, complete | 8 of 8, complete | 0, complete | 3.387 | 0.860 | 0.844 | 0.148 | 0.235 |
| proto-retired-a | 8 | 8 of 8, complete | 8 of 8, complete | 0, complete | 2.399 | 0.872 | 0.851 | 0.148 | 0.242 |
| proto-retired-a | 80 | 8 of 8, complete | 8 of 8, complete | 0, complete | 1.569 | 0.898 | 0.878 | 0.155 | 0.281 |
| proto-retired-a | 800 | 8 of 8, complete | 8 of 8, complete | 0, complete | 2.263 | 0.905 | 0.888 | 0.160 | 0.306 |
| proto-retired-a | 8000 | 8 of 8, complete | 8 of 8, complete | 0, complete | 1.987 | 0.891 | 0.860 | 0.155 | 0.938 |
| proto-retired-a | 80000 | 8 of 8, complete | 8 of 8, complete | 0, complete | 3.094 | 0.863 | 0.796 | 0.144 | 4.116 |
| proto-retired-a | 800000 | 8 of 8, complete | 8 of 8, complete | 0, complete | 2.570 | 0.929 | 0.910 | 0.158 | 40.220 |
| proto-foreign-a | 0 | 8 of 8, complete | 8 of 8, complete | 0, complete | 3.251 | 0.840 | 0.832 | 0.148 | 0.248 |
| proto-foreign-a | 8 | 8 of 8, complete | 8 of 8, complete | 0, complete | 2.475 | 0.870 | 0.833 | 0.148 | 0.253 |
| proto-foreign-a | 80 | 8 of 8, complete | 8 of 8, complete | 0, complete | 1.551 | 0.869 | 0.852 | 0.150 | 0.269 |
| proto-foreign-a | 800 | 8 of 8, complete | 8 of 8, complete | 0, complete | 2.016 | 0.893 | 0.883 | 0.155 | 0.334 |
| proto-foreign-a | 8000 | 8 of 8, complete | 8 of 8, complete | 0, complete | 2.221 | 0.925 | 0.913 | 0.158 | 0.991 |
| proto-foreign-a | 80000 | 8 of 8, complete | 8 of 8, complete | 0, complete | 3.200 | 0.944 | 0.902 | 0.163 | 4.367 |
| proto-corr-a | 0 | 8 of 8, complete | 8 of 8, complete | 0, complete | 3.304 | 0.863 | 0.822 | 0.147 | 0.237 |
| proto-corr-a | 8 | 8 of 8, complete | 8 of 8, complete | 0, complete | 2.628 | 0.847 | 0.844 | 0.145 | 0.250 |
| proto-corr-a | 80 | 8 of 8, complete | 8 of 8, complete | 0, complete | 1.870 | 0.893 | 0.870 | 0.146 | 0.263 |
| proto-corr-a | 800 | 8 of 8, complete | 8 of 8, complete | 0, complete | 4.119 | 0.905 | 0.896 | 0.148 | 0.352 |
| proto-corr-a | 8000 | 8 of 8, complete | 8 of 8, complete | 0, complete | 22.269 | 0.968 | 0.902 | 0.149 | 0.973 |
| proto-corr-a | 80000 | 8 of 8, complete | 8 of 8, complete | 0, complete | 218.724 | 1.025 | 0.989 | 0.154 | 4.365 |
| proto-filler-a | 0 | 8 of 8, complete | 8 of 8, complete | 0, complete | 3.116 | 0.837 | 0.800 | 0.142 | 0.238 |
| proto-filler-a | 8 | 8 of 8, complete | 8 of 8, complete | 0, complete | 2.472 | 0.840 | 0.809 | 0.144 | 0.297 |
| proto-filler-a | 80 | 8 of 8, complete | 8 of 8, complete | 0, complete | 1.565 | 0.905 | 0.885 | 0.205 | 0.821 |
| proto-filler-a | 800 | 8 of 8, complete | 8 of 8, complete | 0, complete | 3.110 | 1.338 | 1.330 | 0.630 | 5.928 |
| proto-filler-a | 8000 | 8 of 8, complete | 8 of 8, complete | 0, complete | 14.447 | 6.221 | 6.152 | 5.252 | 51.749 |
| proto-filler-a | 80000 | 8 of 8, complete | 8 of 8, complete | 0, complete | 130.991 | 66.796 | 66.749 | 63.104 | 56.316 |
| proto-retired-v2 | 0 | 8 of 8, complete | 8 of 8, complete | 0, complete | 3.221 | 0.866 | 0.848 | 0.142 | 0.240 |
| proto-retired-v2 | 8 | 8 of 8, complete | 8 of 8, complete | 0, complete | 2.438 | 0.862 | 0.847 | 0.147 | 0.235 |
| proto-retired-v2 | 80 | 8 of 8, complete | 8 of 8, complete | 0, complete | 1.577 | 0.898 | 0.859 | 0.151 | 0.252 |
| proto-retired-v2 | 800 | 8 of 8, complete | 8 of 8, complete | 0, complete | 1.954 | 0.917 | 0.893 | 0.157 | 0.341 |
| proto-retired-v2 | 8000 | 8 of 8, complete | 8 of 8, complete | 0, complete | 2.163 | 0.959 | 0.890 | 0.158 | 1.007 |
| proto-retired-v2 | 80000 | 8 of 8, complete | 8 of 8, complete | 0, complete | 3.246 | 0.959 | 0.921 | 0.160 | 4.681 |

**2. The ranked route (`retrieval.query`) behind a retirement that the projection has not caught up with** (finding `OUTSIDE-explore-retired-rows-fill-the-lexical-lane`; `cargo test --release --locked -p daemon --test h469_route_lag -- --ignored --nocapture` at the tip). Two live records (four rows), retired records of two rows each that rank ahead, no dense lane:

| scan bound | retired records | live entries | degraded | lexical lane | ms |
|---|---|---|---|---|---|
| 8 | 0 | 4 of 4 | false | complete | 8.625 |
| 8 | 2 | 4 of 4 | false | complete | 6.526 |
| 8 | 4 | 0 of 4 | true | incomplete, scan_bound | 0.798 |
| 8 | 6 | 0 of 4 | true | incomplete, scan_bound | 0.809 |
| 8 | 8 | 0 of 4 | true | incomplete, scan_bound | 0.884 |
| 8 | 12 | 0 of 4 | true | incomplete, scan_bound | 0.927 |
| 8 | 16 | 0 of 4 | true | incomplete, scan_bound | 1.013 |
| 16 | 0 | 4 of 4 | false | complete | 6.294 |
| 16 | 2 | 4 of 4 | false | complete | 6.411 |
| 16 | 4 | 4 of 4 | false | complete | 6.527 |
| 16 | 6 | 4 of 4 | false | complete | 6.607 |
| 16 | 8 | 0 of 4 | true | incomplete, scan_bound | 0.941 |
| 16 | 12 | 0 of 4 | true | incomplete, scan_bound | 1.010 |
| 16 | 16 | 0 of 4 | true | incomplete, scan_bound | 1.044 |
| 256 | 0 to 16 (seven cells) | 4 of 4 | false | complete | 6.256 to 7.197 |

No cell's answer held a retired row. The cells below the full count are the ones against the statement: a retirement that has not reached the index costs the answer its live rows, and the answer says `degraded`. With a one-line trial of the lane that is on no commit (the lane keeps every ranked match up to its rank budget) every cell reads 4 of 4 and `complete`, and 18 tests of the retrieval crate and 1 of the daemon's route tests fail, each a case that pins the bound. With the tool's prototype (an empty ranking at `scan_bound` goes to the stored rows) the search tool answers 2 of 2 memories where the default branch's answers 0 of 2.

**3. The search tool on a standard installation, where it reads the stored rows, under stale marks** (findings `OUTSIDE-explore-stale-marks-take-every-place` and `OUTSIDE-explore-stale-marks-prototype`; `bun test src/tools/eidnara-search/h469-stale-places.test.ts` from `packages/opencode-plugin`, the tree's fake kernel). Ten live labeled memories that hold the word, newer labeled ones marked stale, pages of 64 rows; live memories in the answer at the tip and under the prototype, with the questions for marks in brackets:

| stale-marked | tip, limit 3 | tip, limit 10 | tip, limit 32 | prototype, limit 3 | prototype, limit 10 | prototype, limit 32 |
|---|---|---|---|---|---|---|
| 0 | 3 of 3 (1) | 10 of 10 (1) | 10 of 10 (1) | 3 of 3 (1) | 10 of 10 (1) | 10 of 10 (1) |
| 10 | 3 of 3 (1) | 10 of 10 (1) | 10 of 10 (1) | 3 of 3 (1) | 10 of 10 (1) | 10 of 10 (1) |
| 54 | 3 of 3 (1) | 10 of 10 (1) | 10 of 10 (1) | 3 of 3 (1) | 10 of 10 (1) | 10 of 10 (1) |
| 55 | 3 of 3 (1) | 9 of 10 (1) | 9 of 10 (1) | 3 of 3 (2) | 10 of 10 (2) | 10 of 10 (2) |
| 60 | 3 of 3 (1) | 4 of 10 (1) | 4 of 10 (1) | 3 of 3 (2) | 10 of 10 (2) | 10 of 10 (2) |
| 63 | 1 of 3 (1) | 1 of 10 (1) | 1 of 10 (1) | 3 of 3 (2) | 10 of 10 (2) | 10 of 10 (2) |
| 64 | 0 of 3 (1) | 0 of 10 (1) | 0 of 10 (1) | 3 of 3 (2) | 10 of 10 (2) | 10 of 10 (2) |
| 100 | 0 of 3 (1) | 0 of 10 (1) | 0 of 10 (1) | 3 of 3 (2) | 10 of 10 (2) | 10 of 10 (3) |
| 640 | 0 of 3 (1) | 0 of 10 (1) | 0 of 10 (1) | 3 of 3 (11) | 10 of 10 (11) | 10 of 10 (11) |
| 2,000 in one page | not run | 0 of 10 (1) | not run | not run | 0 of 10 (18), and says so | not run |

**4. The gateway's Find under stale marks** (finding `OUTSIDE-explore-stale-memories-take-a-finds-places`; the command of part 1 with `H469_KIND=stale H469_STAGES=0,4,8,16,24,32,80,800`, at the measurement commit's kernel, which is the default branch's). Eight live memories, newer memories that hold the word and are marked stale; live memories and memories labeled `outdated` among the results, every report `complete`:

| marked stale | limit 8 | limit 16 | limit 32 |
|---|---|---|---|
| 0 | 8 live | 8 live | 8 live |
| 4 | 4 live, 4 outdated | 8 live, 4 outdated | 8 live, 4 outdated |
| 8 | 0 live, 8 outdated | 8 live, 8 outdated | 8 live, 8 outdated |
| 16 | 0 live, 8 outdated | 0 live, 16 outdated | 8 live, 16 outdated |
| 24 | 0 live, 8 outdated | 0 live, 16 outdated | 8 live, 24 outdated |
| 32 | 0 live, 8 outdated | 0 live, 16 outdated | 0 live, 32 outdated |
| 80 | 0 live, 8 outdated | 0 live, 16 outdated | 0 live, 32 outdated |
| 800 | 0 live, 8 outdated | 0 live, 16 outdated | 0 live, 32 outdated |

Version 2 at 0, 8, 32 and 80: the same cells. Median times of the Find with limit 32: 1.87 ms at 32, 3.51 ms at 800. The ranking has no prototype; the tool mode's words for such an answer have one (a tool server over one live and three newer stale records, `memory_find` with the limit 3: three `outdated` results in both, and with the prototype the second block says that a record that still holds may stand behind them, where the default branch's says only what fewer results than the limit would mean).

**5. Roads read and not run.**

- The ranked search of the plugins (`searchThroughRoute`, `route-search.ts`): an expired rejected approach takes a place ahead of the cut; that is ticket #2623 in work (by its branch's name the case that seat h356 showed), and I ran nothing of it. A row that changed between the route's ranking and the plugin's read (`stale`) and an id that the read did not resolve take a place as well (lines 174 to 187); both need a commit inside one search, and the answer names them in a line.
- The gateway's Find over an expired rejected approach, a hidden record and a cautioned one's label: the contract's own text and the conformance cases hold them ("an expired memory never takes a place a live one would hold"; a hidden record "takes no place"), and I did not repeat them.
- The bound on corrections (65,000 for one record) and the chain lookups: the contract states them; the kind `corr` of part 1 shows their time (252.8 ms for the first Find behind 10,000 corrections of each of eight records, 20.5 ms for the next).

**What the table says of the bet.** The bet expected a road on which a search returns fewer live records than its limit once enough dead rows match the same words. By kind of row:

- Retired and superseded rows (the kernel knows them as ended): no road returned one, and the gateway's Find lost no live record at 100,000 of them to a live one; they cost it 0.25 microseconds each (finding `OUTSIDE-explore-dead-rows-in-every-find`, with a prototype). On the ranked route they cost the lexical lane its live rows in the window before the projection has caught up, once they number the scan bound (0 of 4; finding `OUTSIDE-explore-retired-rows-fill-the-lexical-lane`).
- Memories marked stale (live rows with a mark that is read behind the cut): on the standard installation's search they take every place from 64 on (0 of 10; findings `OUTSIDE-explore-stale-marks-take-every-place` and `-prototype`); on the gateway's Find they take the places their rank earns, all of them from as many as the limit on (0 of 8 live at limit 32 from 32 on; finding `OUTSIDE-explore-stale-memories-take-a-finds-places`).
- Expired rejected approaches on the ranked search of the plugins: ticket #2623, not run.
