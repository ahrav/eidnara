run: build pb, harness pi, named true

| surface | person | rules on it | more |
|---|---|---|---|
| capture queue counts (A-pi.s1) | A-pi | {"completed":4,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| block of a new session (after-pi-stated) | A-oc | own 2 [A1 A2] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 422 bytes |
| capture queue counts (after-pi-stated) | A-oc | {"completed":4,"failed":0,"pending":1,"prepared":0,"state":"available"} | |
| capture queue counts (A-oc.s1) | A-oc | {"completed":10,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| block of a new session (after-oc-stated) | A-pi | own 4 [A1 A2 A3 A4] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 645 bytes |
| capture queue counts (after-oc-stated) | A-pi | {"completed":10,"failed":0,"pending":2,"prepared":0,"state":"available"} | |
| capture queue counts (B-oc.s1) | B-oc | {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| block of a new session (after-b-stated) | A-pi | own 4 [A1 A2 A3 A4] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 645 bytes |
| store read of the route, all rows (mixed) | A-oc | own 4 [A1 A2 A3 A4] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 4 memory rows, 4 visible |
| store read of the route, visible rows (mixed) | A-oc | own 4 [A1 A2 A3 A4] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| /eidnara-memory-mark mark_stale mem_0c423219b4ce16cf3d0d0ebcbf49013b --yes (after-b-stated) | A-oc | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Eidnara Memory: Applied |
| block of a new session (after-oc-marked-pi-rule-stale) | A-pi | own 3 [A2 A3 A4] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 547 bytes |
| /eidnara-memory-mark list (after-oc-marked-pi-rule-stale) | A-pi | own 4 [A1 A2 A3 A4] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 4 memories of /data/tsw/tmp/h182.vuqc/t/x1-pb-mixed/work, page 1 of 1. |
| /eidnara-memory-mark list (after-oc-marked-pi-rule-stale) | A-oc | own 3 [A2 A3 A4] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 4 memories of /data/tsw/tmp/h182.vuqc/t/x1-pb-mixed/work, page 1 of 2. |
| capture queue counts (before-hold) | A-pi | {"completed":16,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (before-hold) | A-oc | {"completed":16,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (before-hold) | B-oc | {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (own-text-held) | A-pi | {"completed":16,"failed":2,"pending":2,"prepared":0,"state":"available"} | |
| capture queue counts (same-name-other-harness-held) | A-oc | {"completed":16,"failed":2,"pending":2,"prepared":0,"state":"available"} | |
| capture queue counts (other-text-held) | B-oc | {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"} | |

| extractor request (messages of) | offered existing memories | answered |
|---|---|---|
| A: A1 | 0 offered: A [] B [] shared 0 nameless 0; can_replace 0 | 1 memories, replaces 0, duplicate_of 0 |
| A: A2 | 1 offered: A [A1] B [] shared 0 nameless 0; can_replace 1 | 1 memories, replaces 0, duplicate_of 0 |
| A: A3 A4 | 2 offered: A [A1 A2] B [] shared 0 nameless 0; can_replace 2 | 2 memories, replaces 0, duplicate_of 0 |
| B: B1 | 0 offered: A [] B [] shared 0 nameless 0; can_replace 0 | 1 memories, replaces 0, duplicate_of 0 |

| log | rules in it | bytes |
|---|---|---|
| host.log | A [] B [] shared 0 nameless 0 | 18487 |
| pi-log-A.txt | A [] B [] shared 0 nameless 0 | 0 |
| pi-log-B.txt | A [] B [] shared 0 nameless 0 | 0 |
| pi-log-N.txt | A [] B [] shared 0 nameless 0 | 0 |
