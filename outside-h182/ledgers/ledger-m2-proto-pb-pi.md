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
| /eidnara-memory-mark mark_stale mem_9acd4fe485dc88f604931ea71f88f73c --yes (marks-before) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Applied |
| /eidnara-memory-mark quarantine mem_1ff304be2c187d76af8b691a41d5bdbf --yes (marks-before) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Applied |
| dialog of Pi (marks-before) | A | Apply explicit_reject to mem_c1333215c8e09ddab27c42b2183c2b67 :: explicit_reject on mem_c1333215c8e09ddab27c42b2183c2b67 changes what is served (active -> rejected): - auto_inject: visible -> hidden - auto_search: visible -> hidden - explicit_search: visible -> hidden This memory is kept for the project and not under the name "alice": a mark on it holds for every | declined |
| /eidnara-memory-mark explicit_reject mem_c1333215c8e09ddab27c42b2183c2b67 (marks-before) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Not Applied |
| tool eidnara_memory {"action":"archive","objectId":"mem_7d7f6c317c7357a092e50284 (agent-archive-project) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 327 bytes |
| tool eidnara_memory {"action":"revise","objectId":"mem_f9f0290e13a2433d5b05cc20c (agent-revise-project) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 327 bytes |
| block of a new session (marks-after) | A | own 1 [A1] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 651 bytes |
| store read of the route, all rows (marks-after) | A | own 1 [A1] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 5 memory rows, 4 visible |
| store read of the route, visible rows (marks-after) | A | own 1 [A1] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| /eidnara-memory-mark list Ostrel (marks-after) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 4 of 5 memories of /data/tsw/tmp/h182.vuqc/t/m2-proto-pb-pi/work with "ostrel". |
| block of a new session (marks-after) | B | own 1 [B1] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 653 bytes |
| store read of the route, all rows (marks-after) | B | own 1 [B1] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 5 memory rows, 4 visible |
| store read of the route, visible rows (marks-after) | B | own 1 [B1] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| /eidnara-memory-mark list Ostrel (marks-after) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 4 of 5 memories of /data/tsw/tmp/h182.vuqc/t/m2-proto-pb-pi/work with "ostrel". |
| block of a new session (marks-after) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 553 bytes |
| store read of the route, all rows (marks-after) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 4 memory rows, 3 visible |
| store read of the route, visible rows (marks-after) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| /eidnara-memory-mark list Ostrel (marks-after) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 4 of 4 memories of /data/tsw/tmp/h182.vuqc/t/m2-proto-pb-pi/work with "ostrel". |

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
| pi-log-A.txt | A [] B [] shared 0 nameless 0 | 25678 |
| pi-log-B.txt | A [] B [] shared 0 nameless 0 | 13000 |
| pi-log-N.txt | A [] B [] shared 0 nameless 0 | 23676 |
