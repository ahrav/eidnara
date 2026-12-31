OUTSIDE explore: result table

## What I need

Nothing. This is the result table of an outside seat's bet, for the lead. Part 2 is `OUTSIDE-explore-result-table-2`.

## What I have

Seat h466 (explore, fields), O2.6, the word "transferred": the receiving side of a hand-over between two data roots, read as a database reads a restore. Host x86_64, 96 cores, xfs on one NVMe device. The tip is `77cc66a206` (`eidnara-host` sha256 `30193aca…`), the prototype commit `046260bd91` on `eid-outside/eid-1/outside-h466-fields` (sha256 `822f9c03…`; its first build, of the same source before `cargo fmt` and one boxed variant, `5e47e08b…`). Every file named here stands under `outside/h466/` on the branch and under `~/research/outside/h466/`. The finding is `OUTSIDE-explore-transfer-target-served-while-written`.

**The commands.** A daemon a data root, each root with a home, a configuration directory and a temporary directory of the seat's own (`rig/host.sh <root> …` is `eidnara-host …` under that root; roots `a`, `b`, `e`: the tip's build; `c`, `d`, `f`: the prototype's).

```
bun gen.ts 40 466 run1/events.jsonl            # {"records":40,"events":63,"corrections":16,"retired":7}
bun source.ts a w-src-1 run1/events.jsonl run1 # 63 seeding statements, then `workspace archive` and `workspace export`:
                                               # {"records":40,"revisions":56,"retired":7,…,"state":"written"}; 33 records served before the archive
bun nb.ts b w-nb-1 50                          # the neighbour of the target's data root: 50 records
bun replay.ts --root b --workspace w-dst-1 --file run1/source.mem --source-served run1/source-served.json \
    --out run1/tip --neighbor w-nb-1 --neighbor-records 50               # the file's order, the tip (also run1/tip-b, run1/tip-c)
bun replay.ts … --workspace w-dst-1r --out run1/tip-record --order record   # each record's lines together, the tip
EH=<the prototype's eidnara-host> bun replay.ts --root c --workspace w-dst-1s … --out run1/staged-at-046260bd91 --staged op-h466
bun gen.ts 5300 4662 run2/events.jsonl         # {"records":5300,"events":8722,"corrections":2614,"retired":808}
bun source.ts a w-src-2 run2/events.jsonl run2 # {"records":5300,"revisions":7914,"retired":808,…}; 4,492 served; the bound is 8,192 revisions
bun replay.ts --root b --workspace w-dst-2 --file run2/source.mem … --out run2/tip --cuts 24 --sample 400   # and --order record, and --staged on root c
```

`replay.ts` sends one seeding statement for each line of the file (a `put` for a record's first line, a `correct` for a line that replaces another, a `retire` behind the line of a retired head), and behind a statement asks a version 1 binding of the target a Find for each asked record's marker and a Read of each result. With `--staged` it runs `workspace archive` on the target first, adds `"under_archive":"op-h466"` to each statement, exports the still archived target, and runs `workspace restore` last.

**Table A: 40 records, 63 statements, every cut.** In each group of four numbers: records served with the text that the source served before its archive; served with a text that the source had corrected since; served though the source had retired the record; not yet served (of the 33 that the source served). The last two columns are the neighbour's Find with its Read in ms and, where its 50 answers were all read again, whether they equalled the look before (`true`), for the tip's run in the file's order and for the staged run.

```
cut, statement, the file's order (tip) | each record's lines together (tip) | staged    | neighbour, tip | neighbour, staged
0 none 0 0 0 33      | none 0 0 0 33      | 0 0 0 33  | 2.82 true  | 3.19 true
1 put 1 0 0 32       | put 1 0 0 32       | 0 0 0 33  | 1.62 -     | 3.04 -
2 put 2 0 0 31       | put 2 0 0 31       | 0 0 0 33  | 1.37 -     | 2.09 -
3 put 2 0 1 31       | put 2 0 1 31       | 0 0 0 33  | 1.59 -     | 2.16 -
4 retire 2 0 0 31    | retire 2 0 0 31    | 0 0 0 33  | 1.65 -     | 2.07 -
5 put 3 0 0 30       | put 3 0 0 30       | 0 0 0 33  | 1.45 -     | 2.12 -
6 put 3 1 0 29       | put 3 1 0 29       | 0 0 0 33  | 1.55 -     | 1.93 -
7 put 3 2 0 28       | correct 4 0 0 29   | 0 0 0 33  | 1.62 -     | 2.03 -
8 put 4 2 0 27       | put 4 1 0 28       | 0 0 0 33  | 1.82 true  | 1.93 true
9 put 4 2 1 27       | correct 5 0 0 28   | 0 0 0 33  | 1.76 -     | 2.41 -
10 retire 4 2 0 27   | put 6 0 0 27       | 0 0 0 33  | 1.61 -     | 2.01 -
11 put 4 3 0 26      | put 6 0 1 27       | 0 0 0 33  | 1.95 -     | 1.95 -
12 put 5 3 0 25      | retire 6 0 0 27    | 0 0 0 33  | 1.55 -     | 2.05 -
13 put 6 3 0 24      | put 6 1 0 26       | 0 0 0 33  | 1.51 -     | 1.97 -
14 put 6 4 0 23      | correct 7 0 0 26   | 0 0 0 33  | 1.57 -     | 1.93 -
15 put 6 4 1 23      | put 8 0 0 25       | 0 0 0 33  | 1.44 -     | 1.95 -
16 retire 6 4 0 23   | put 9 0 0 24       | 0 0 0 33  | 1.58 true  | 1.99 true
17 put 7 4 0 22      | put 9 1 0 23       | 0 0 0 33  | 1.56 -     | 2.5 -
18 put 7 5 0 21      | correct 10 0 0 23  | 0 0 0 33  | 1.49 -     | 1.93 -
19 put 8 5 0 20      | put 10 0 1 23      | 0 0 0 33  | 1.61 -     | 2.02 -
20 put 9 5 0 19      | retire 10 0 0 23   | 0 0 0 33  | 1.58 -     | 2.06 -
21 correct 10 4 0 19 | put 11 0 0 22      | 0 0 0 33  | 1.59 -     | 1.93 -
22 correct 11 3 0 19 | put 11 1 0 21      | 0 0 0 33  | 1.72 -     | 1.84 -
23 put 12 3 0 18     | correct 12 0 0 21  | 0 0 0 33  | 1.55 -     | 2.07 -
24 correct 13 2 0 18 | put 13 0 0 20      | 0 0 0 33  | 1.6 true   | 2.06 true
25 put 14 2 0 17     | put 14 0 0 19      | 0 0 0 33  | 1.62 -     | 2.61 -
26 put 15 2 0 16     | put 15 0 0 18      | 0 0 0 33  | 1.61 -     | 1.9 -
27 correct 16 1 0 16 | put 16 0 0 17      | 0 0 0 33  | 1.65 -     | 2.09 -
28 put 17 1 0 15     | put 17 0 0 16      | 0 0 0 33  | 1.73 -     | 1.89 -
29 put 18 1 0 14     | put 18 0 0 15      | 0 0 0 33  | 1.57 -     | 1.93 -
30 correct 19 0 0 14 | put 19 0 0 14      | 0 0 0 33  | 1.5 -      | 1.94 -
31 put 19 0 1 14     | put 19 0 1 14      | 0 0 0 33  | 1.6 -      | 2 -
32 retire 19 0 0 14  | retire 19 0 0 14   | 0 0 0 33  | 1.59 true  | 2.11 true
33 put 19 0 1 14     | put 19 0 1 14      | 0 0 0 33  | 1.58 -     | 2.43 -
34 retire 19 0 0 14  | retire 19 0 0 14   | 0 0 0 33  | 1.67 -     | 2.24 -
35 put 19 1 0 13     | put 19 1 0 13      | 0 0 0 33  | 1.59 -     | 2 -
36 put 19 2 0 12     | correct 19 1 0 13  | 0 0 0 33  | 1.67 -     | 1.9 -
37 put 19 3 0 11     | correct 20 0 0 13  | 0 0 0 33  | 1.72 -     | 1.85 -
38 put 20 3 0 10     | put 20 1 0 12      | 0 0 0 33  | 1.55 -     | 2.18 -
39 put 20 4 0 9      | correct 20 1 0 12  | 0 0 0 33  | 1.5 -      | 2.14 -
40 put 21 4 0 8      | correct 21 0 0 12  | 0 0 0 33  | 1.48 true  | 1.81 true
41 put 21 5 0 7      | put 21 1 0 11      | 0 0 0 33  | 1.92 -     | 2.58 -
42 put 21 5 1 7      | correct 22 0 0 11  | 0 0 0 33  | 1.59 -     | 2.03 -
43 retire 21 5 0 7   | put 23 0 0 10      | 0 0 0 33  | 1.49 -     | 2.03 -
44 put 21 5 1 7      | put 23 1 0 9       | 0 0 0 33  | 2.8 -      | 2.05 -
45 retire 21 5 0 7   | correct 24 0 0 9   | 0 0 0 33  | 1.42 -     | 1.96 -
46 correct 21 5 0 7  | put 25 0 0 8       | 0 0 0 33  | 1.47 -     | 2.05 -
47 correct 22 4 0 7  | put 25 1 0 7       | 0 0 0 33  | 1.63 -     | 2.04 -
48 put 23 4 0 6      | correct 26 0 0 7   | 0 0 0 33  | 1.69 true  | 1.96 true
49 put 23 5 0 5      | put 26 0 1 7       | 0 0 0 33  | 1.42 -     | 2.47 -
50 correct 24 4 0 5  | retire 26 0 0 7    | 0 0 0 33  | 1.71 -     | 1.99 -
51 put 25 4 0 4      | put 26 0 1 7       | 0 0 0 33  | 1.45 -     | 2.04 -
52 put 25 5 0 3      | retire 26 0 0 7    | 0 0 0 33  | 1.71 -     | 2.01 -
53 correct 26 4 0 3  | put 27 0 0 6       | 0 0 0 33  | 1.43 -     | 2.01 -
54 put 27 4 0 2      | put 27 1 0 5       | 0 0 0 33  | 1.78 -     | 2.12 -
55 put 28 4 0 1      | correct 28 0 0 5   | 0 0 0 33  | 1.47 -     | 1.96 -
56 put 28 5 0 0      | put 29 0 0 4       | 0 0 0 33  | 1.69 true  | 2.02 true
57 correct 28 5 0 0  | put 29 1 0 3       | 0 0 0 33  | 1.66 -     | 2.52 -
58 correct 28 5 0 0  | correct 30 0 0 3   | 0 0 0 33  | 1.66 -     | 2.22 -
59 correct 29 4 0 0  | put 31 0 0 2       | 0 0 0 33  | 1.52 -     | 2 -
60 correct 30 3 0 0  | put 32 0 0 1       | 0 0 0 33  | 1.53 -     | 1.99 -
61 correct 31 2 0 0  | put 32 1 0 0       | 0 0 0 33  | 1.59 -     | 1.8 -
62 correct 32 1 0 0  | correct 32 1 0 0   | 0 0 0 33  | 1.5 -      | 2.23 -
63 correct 33 0 0 0  | correct 33 0 0 0   | 0 0 0 33  | 1.54 true  | 1.99 true
63 restore (staged alone)               |                    | 33 0 0 0  |            | 1.67 true
```

The three runs in the file's order (`run1/tip`, `tip-b`, `tip-c`) agree in every cell of their four numbers at every cut. Counted over the 63 cuts: the file's order served a text that the source no longer served at 55 cuts, at most 6 records at once; each record's lines together at 23 cuts, one record each; staged at none, and behind `workspace restore` (one command, 15.5 ms here) the source's 33.

**Table B: the export's bound, 5,300 records, 7,914 revisions, 8,722 statements; 24 cuts, 400 records asked at each (340 of them served by the source).** The second column is the seconds of statements sent so far in the tip's run in the file's order. The staged column is of the prototype's first build.

```
cut, statement, seconds, the file's order (tip) | each record's lines together (tip) | staged | neighbour, tip
0 none 0 0 0 0 340                 | none 0 0 0 340         | 0 0 0 340  | 2.11 true
363 put 4.926 9 11 0 320           | correct 11 0 0 329     | 0 0 0 340  | 2.01 -
727 retire 10.272 14 21 1 305      | put 27 0 0 313         | 0 0 0 340  | 1.95 -
1090 put 15.689 24 22 1 294        | correct 35 0 0 305     | 0 0 0 340  | 1.86 -
1454 put 21.111 33 30 1 277        | put 45 0 0 295         | 0 0 0 340  | 1.68 -
1817 put 26.587 47 33 3 260        | put 54 0 0 286         | 0 0 0 340  | 2.09 -
2181 put 32.116 52 43 3 245        | correct 72 0 0 268     | 0 0 0 340  | 1.77 -
2544 correct 37.61 59 53 5 228     | correct 80 0 0 260     | 0 0 0 340  | 2.13 true
2907 put 43.115 80 58 5 202        | correct 89 0 0 251     | 0 0 0 340  | 1.65 -
3271 put 48.703 91 57 6 192        | retire 106 0 0 234     | 0 0 0 340  | 1.77 -
3634 put 54.296 109 54 7 177       | correct 119 0 0 221    | 0 0 0 340  | 1.72 -
3998 put 60.437 121 57 9 162       | put 138 0 0 202        | 0 0 0 340  | 1.96 -
4361 put 65.997 133 63 9 144       | correct 151 0 0 189    | 0 0 0 340  | 3.51 -
4724 correct 71.387 146 63 8 131   | put 163 0 0 177        | 0 0 0 340  | 1.77 -
5088 correct 76.546 161 64 7 115   | put 177 0 0 163        | 0 0 0 340  | 1.99 true
5451 put 82.711 173 69 6 98        | put 195 0 0 145        | 0 0 0 340  | 2.1 -
5815 put 88.346 193 66 4 81        | put 208 0 0 132        | 0 0 0 340  | 1.74 -
6178 retire 93.978 202 66 4 72     | put 225 0 0 115        | 0 0 0 340  | 2.01 -
6542 put 100.549 224 63 4 53       | correct 242 0 0 98     | 0 0 0 340  | 1.8 -
6905 correct 106.878 245 57 4 38   | retire 260 0 0 80      | 0 0 0 340  | 1.84 -
7268 retire 112.555 265 51 3 24    | put 275 1 0 64         | 0 0 0 340  | 1.84 -
7632 put 118.246 282 48 2 10       | correct 292 0 0 48     | 0 0 0 340  | 1.81 true
7995 correct 123.662 298 42 1 0    | correct 308 0 0 32     | 0 0 0 340  | 1.83 -
8359 correct 130.262 323 17 1 0    | put 325 0 0 15         | 0 0 0 340  | 1.84 -
8722 correct 136.302 340 0 0 0     | put 340 0 0 0          | 0 0 0 340  | 1.89 true
8722 restore (staged alone)        |                        | 340 0 0 0  | 1.74 true
```

Counted over the 24 cuts: the file's order served a text that the source no longer served at 23 cuts, 58 to 75 of the 400 asked records from 37.6 s to 106.9 s; each record's lines together at 1 cut, one record (the sample is 400 of 5,300; by the file's counts 3,422 of the 8,722 statements stand inside a record's lines, as 23 of 63 do in table A, where every record was asked); staged at none, and behind the restore (21.6 ms) 340 of 340.

**The neighbour** (`w-nb-1`, 50 records in the target's data root, a gateway of its own bound for the whole replay): its 50 answers equal at each of the 9 and 5 looks of the two tables' tip runs and of the staged runs; `workspace show --workspace w-nb-1` printed `{"memories":50,"kept_for_one_person":0,"state":"open"}` before and behind each replay (`acts.json` of each run).
