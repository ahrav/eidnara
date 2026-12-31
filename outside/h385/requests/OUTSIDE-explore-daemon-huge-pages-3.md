OUTSIDE explore: the daemon's huge pages, third part, as corrected at 01:47 UTC: eight callers at once, nine runs a build; the 10 % that this part first named does not stand

## What I need

Nothing. This is an outside seat's finding for the lead, the third part of `OUTSIDE-explore-daemon-huge-pages`. Its first form, filed at about 01:40 UTC from four runs a build, said that the flag costs about 10 % of throughput under eight callers. Five more runs a build took that back: the spread of one build against itself is 37 % in this run, and the two builds' means differ by 1.5 %. Read this form alone.

## What I have

**The run.** `outside/h385/perf-par.sh <build> 2000 8 100 <dir>` on `eid-outside/eid-1/outside-h385-system`: one daemon of a release build (tip f33db02f65, or the same with the prototype 1ea70cda2d), 2,000 records written through the seeding mode eight statements at a time, then eight gateways bound and each sent 100 Finds of a term that every record holds (limit 32) in one piece, so that the daemon serves eight callers at once; the time from the send to the last of the 800 answers, the gateways' own `duration_us`, and the daemon's `/proc/<pid>/stat`. Host x86_64, 96 cores, huge pages at `madvise`. Order of the eighteen runs: tip, prototype, prototype, tip; prototype, tip, tip, prototype; tip, prototype; tip, prototype, prototype, tip, tip, prototype, prototype, tip. Every one of the 14,400 Finds answered `complete`.

| measure | tip, nine runs | prototype, nine runs | spread inside the tip (least to most) | difference of the means |
| --- | --- | --- | --- | --- |
| 800 Finds from eight gateways, ms | 3,196, 3,268, 3,475, 3,261, 2,730, 3,513, 3,751, 3,620, 3,040; mean 3,317 | 3,622, 3,622, 3,602, 3,692, 3,185, 2,716, 3,362, 3,715, 2,796; mean 3,368 | 37 % | +1.5 % |
| a Find's median, µs (mean of the nine) | 27,701 | 27,902 | 27 % | +0.7 % |
| the daemon's processor ticks, seeding and Finds (mean) | 1,813 | 1,833 | 18 % | +1.1 % |
| of them in the system (mean of the last seven runs) | 483 | 497 | 35 % | +2.9 % |
| the daemon's minor page faults (mean of the last seven runs) | 41,221 | 63,764 | 15 % | +54.7 % |
| the daemon's PSS behind the run, MB (mean) | 237.1 | 140.7 | | -96 MB (-41 %) |

So under eight callers at once, too, the flag costs no time that these runs can show: the prototype was the faster build in three of the nine pairs in the order run. What is steady is the count of page faults, 55 % more on small pages, and the memory, 96 MB less.

How the first form went wrong, since the rule on spread is the owner's: the first four runs of each build gave 3,196 to 3,475 ms against 3,602 to 3,692 ms, two ranges that did not meet, and I read the 8.7 % inside the tip's four as the spread. The run has two speeds, about 2.7 to 3.0 s and about 3.2 to 3.75 s, in either build, and the first eight runs held one of them alone.

**A larger store, one caller at a time** (`perf.sh <build> 6000 <dir>`, 213 MB under `context`, order tip, prototype, prototype, tip): 6,000 records written in 89,771 and 94,825 ms (tip) against 94,876 and 84,004 ms (prototype); Find of a common term, median 20,218 and 20,279 µs against 19,709 and 20,179; Find of one record's term 6,575 and 6,634 against 6,685 and 6,632; Read 745 and 725 against 743 and 800; the daemon's PSS behind the load 256.3 and 247.1 MB against 185.3 and 161.9 MB. No difference outside the spread of a build against itself, as at 2,000 records.

**One thing tried and not kept.** With the flag set, a longer wait before the allocator gives freed pages back (mimalloc's purge delay at 1,000 ms in place of 10, in a build of its own, never committed): two runs of the same eight callers, 3,474 and 3,589 ms, 64,815 and 68,615 minor faults. The faults are first touches, not pages given back and taken again; the option changes nothing here.

**The finding as it stands.** The allocator's huge pages cost an organization's daemon 58 MB behind a little work (132.0 MB against 74.2 MB, mean of 32 daemons) and 78 to 96 MB behind a load, and in none of my runs did they buy time outside the spread of a build against itself: 1 to 2 % in the means with one caller at a time at 2,000 records (six runs a build, spread 4 to 11 %; the first part's table), nothing at 6,000 records (two runs a build), and 1.5 % with eight callers at once (nine runs a build, spread 37 %).

**Limits.** One host, one kernel; Finds, Reads and the seeding mode's writes; stores of 2,000 and 6,000 records; at most eight callers; no model, no capture, no search projection, no embedding model in memory. The ticks and faults count the seeding too. A workload that these runs do not hold (a heap of gigabytes, dense retrieval) could still gain from huge pages, which is why a ticket that takes the flag would give the user's file a setting that keeps the advice.
