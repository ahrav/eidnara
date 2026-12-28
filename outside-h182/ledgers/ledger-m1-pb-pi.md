run: build pb, harness pi, named true

| surface | person | rules on it | more |
|---|---|---|---|
| capture queue counts (N.s0) | N | {"completed":10,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (A.s1) | A | {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (B.s1) | B | {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| store read of the route, all rows (marks-before) | A | own 1 [A1] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 6 memory rows, 6 visible |
| store read of the route, visible rows (marks-before) | A | own 1 [A1] · other 0 [] · other bytes 0 · shared 0 · nameless 1 |  |
| block of a new session (marks-before) | A | own 1 [A1] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 869 bytes |
| block of a new session (marks-before) | B | own 1 [B1] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 871 bytes |
| block of a new session (marks-before) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 771 bytes |
| /eidnara-memory-mark mark_stale mem_aaaffc44110f6aa3c1fcc888f94f18d2 --yes (marks-before) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Applied |
| /eidnara-memory-mark quarantine mem_7fdb7c07c46fa4c62cead502ffe53834 --yes (marks-before) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Applied |
| tool eidnara_memory {"action":"archive","objectId":"mem_dd0d90119280dd856ee5a14d (agent-archive-project) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 327 bytes |
| tool eidnara_memory {"action":"revise","objectId":"mem_2459e2f87c2b70741c284694e (agent-revise-project) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 327 bytes |
| block of a new session (marks-after) | A | own 1 [A1] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 651 bytes |
| store read of the route, all rows (marks-after) | A | own 1 [A1] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 5 memory rows, 4 visible |
| store read of the route, visible rows (marks-after) | A | own 1 [A1] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| /eidnara-memory-mark list Ostrel (marks-after) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 4 of 5 memories of /data/tsw/tmp/h182.vuqc/t/m1-pb-pi/work with "ostrel". |
| block of a new session (marks-after) | B | own 1 [B1] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 653 bytes |
| store read of the route, all rows (marks-after) | B | own 1 [B1] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 5 memory rows, 4 visible |
| store read of the route, visible rows (marks-after) | B | own 1 [B1] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| /eidnara-memory-mark list Ostrel (marks-after) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 4 of 5 memories of /data/tsw/tmp/h182.vuqc/t/m1-pb-pi/work with "ostrel". |
| block of a new session (marks-after) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 553 bytes |
| store read of the route, all rows (marks-after) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 4 memory rows, 3 visible |
| store read of the route, visible rows (marks-after) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| /eidnara-memory-mark list Ostrel (marks-after) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 4 of 4 memories of /data/tsw/tmp/h182.vuqc/t/m1-pb-pi/work with "ostrel". |

| extractor request (messages of) | offered existing memories | answered |
|---|---|---|
| N:  N1 | 0 offered: A [] B [] shared 0 nameless 0; can_replace 0 | 1 memories, replaces 0, duplicate_of 0 |
| -:  | 1 offered: A [] B [] shared 0 nameless 1; can_replace 1 | 1 memories, replaces 0, duplicate_of 0 |
| -:  | 2 offered: A [] B [] shared 0 nameless 1; can_replace 2 | 2 memories, replaces 0, duplicate_of 0 |
| -:  | 4 offered: A [] B [] shared 0 nameless 1; can_replace 4 | 1 memories, replaces 0, duplicate_of 0 |
| A: A1 | 5 offered: A [] B [] shared 0 nameless 1; can_replace 0 | 1 memories, replaces 0, duplicate_of 0 |
| B: B1 | 5 offered: A [] B [] shared 0 nameless 1; can_replace 0 | 1 memories, replaces 0, duplicate_of 0 |

| log | rules in it | bytes |
|---|---|---|
| host.log | A [] B [] shared 0 nameless 0 | 30941 |
| pi-log-A.txt | A [] B [] shared 0 nameless 0 | 25556 |
| pi-log-B.txt | A [] B [] shared 0 nameless 0 | 12984 |
| pi-log-N.txt | A [] B [] shared 0 nameless 0 | 23657 |
