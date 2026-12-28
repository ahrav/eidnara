run: build pb, harness opencode, named true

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
| /eidnara-memory-mark mark_stale mem_3fdc48911482acbeaaafe1c6d06febf7 --yes (marks-before) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Eidnara Memory: Applied |
| /eidnara-memory-mark quarantine mem_c605ad6bd1ac9d7b6c1c72e7f1c73fb9 --yes (marks-before) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Eidnara Memory: Applied |
| /eidnara-memory-mark explicit_reject mem_602c5f579c57c438c63c5034a1e24414 (marks-before) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Nothing was written. To apply it, run: |
| tool eidnara_memory {"action":"archive","objectId":"mem_bf47b1449f907fd6d80c28f4 (agent-archive-project) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 327 bytes |
| tool eidnara_memory {"action":"revise","objectId":"mem_1303b31badbb7b81fad860b6f (agent-revise-project) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 327 bytes |
| block of a new session (marks-after) | A | own 1 [A1] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 651 bytes |
| store read of the route, all rows (marks-after) | A | own 1 [A1] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 5 memory rows, 4 visible |
| store read of the route, visible rows (marks-after) | A | own 1 [A1] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| /eidnara-memory-mark list Ostrel (marks-after) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 4 of 5 memories of /data/tsw/tmp/h182.vuqc/t/m2-proto-pb-oc/work with "ostrel". The first 3 are listed; add a word to narrow them. |
| block of a new session (marks-after) | B | own 1 [B1] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 653 bytes |
| store read of the route, all rows (marks-after) | B | own 1 [B1] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 5 memory rows, 4 visible |
| store read of the route, visible rows (marks-after) | B | own 1 [B1] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| /eidnara-memory-mark list Ostrel (marks-after) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 4 of 5 memories of /data/tsw/tmp/h182.vuqc/t/m2-proto-pb-oc/work with "ostrel". The first 3 are listed; add a word to narrow them. |
| block of a new session (marks-after) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 553 bytes |
| store read of the route, all rows (marks-after) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 4 memory rows, 3 visible |
| store read of the route, visible rows (marks-after) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| /eidnara-memory-mark list Ostrel (marks-after) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 4 of 4 memories of /data/tsw/tmp/h182.vuqc/t/m2-proto-pb-oc/work with "ostrel". The first 3 are listed; add a word to narrow them. |
| block of a new session (name-out-server-running) | A | own 1 [A1] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 651 bytes |
| /eidnara-memory-mark list (name-out-server-running) | A | own 1 [A1] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 5 memories of /data/tsw/tmp/h182.vuqc/t/m2-proto-pb-oc/work, page 1 of 2. |
| /eidnara-status  (name-out-server-running) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | - Daemon applied (session.status): Eidnara folds |
| capture queue counts (A.name-out-server-running) | A | {"completed":14,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| store read of the route, all rows (name-out-server-running) | A | own 2 [A1 A2] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 6 memory rows, 5 visible |
| store read of the route, visible rows (name-out-server-running) | A | own 2 [A1 A2] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| block of a new session (name-out-server-running) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 553 bytes |

| extractor request (messages of) | offered existing memories | answered |
|---|---|---|
| N:  N1 | 0 offered: A [] B [] shared 0 nameless 0; can_replace 0 | 2 memories, replaces 0, duplicate_of 0 |
| -:  | 2 offered: A [] B [] shared 0 nameless 1; can_replace 2 | 3 memories, replaces 0, duplicate_of 0 |
| A: A1 | 5 offered: A [] B [] shared 0 nameless 1; can_replace 0 | 1 memories, replaces 0, duplicate_of 0 |
| B: B1 | 5 offered: A [] B [] shared 0 nameless 1; can_replace 0 | 1 memories, replaces 0, duplicate_of 0 |
| A: A2 | 5 offered: A [A1] B [] shared 0 nameless 1; can_replace 1 | 1 memories, replaces 0, duplicate_of 0 |

| log | rules in it | bytes |
|---|---|---|
| host.log | A [] B [] shared 0 nameless 0 | 36204 |
| pi-log-A.txt | A [] B [] shared 0 nameless 0 | 0 |
| pi-log-B.txt | A [] B [] shared 0 nameless 0 | 0 |
| pi-log-N.txt | A [] B [] shared 0 nameless 0 | 0 |
| opencode-stderr-A.txt | A [] B [] shared 0 nameless 0 | 120 |
| opencode-stderr-B.txt | A [] B [] shared 0 nameless 0 | 120 |
| opencode-stderr-N.txt | A [] B [] shared 0 nameless 0 | 120 |
