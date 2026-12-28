run: build tip, harness pi, named false

| surface | person | rules on it | more |
|---|---|---|---|
| capture queue counts (A-pi.s1) | A-pi | {"completed":4,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| block of a new session (after-pi-stated) | A-oc | own 2 [A1 A2] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 422 bytes |
| capture queue counts (after-pi-stated) | A-oc | {"completed":4,"failed":0,"pending":1,"prepared":0,"state":"available"} | |
| capture queue counts (A-oc.s1) | A-oc | {"completed":10,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| block of a new session (after-oc-stated) | A-pi | own 4 [A1 A2 A3 A4] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 645 bytes |
| capture queue counts (after-oc-stated) | A-pi | {"completed":10,"failed":0,"pending":2,"prepared":0,"state":"available"} | |
| capture queue counts (B-oc.s1) | B-oc | {"completed":14,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| block of a new session (after-b-stated) | A-pi | own 3 [A2 A3 A4] · other 1 [B1] · other bytes 48 · shared 0 · nameless 0 | 647 bytes |
| store read of the route, all rows (mixed) | A-oc | own 3 [A2 A3 A4] · other 1 [B1] · other bytes 48 · shared 0 · nameless 0 | 4 memory rows, 4 visible |
| store read of the route, visible rows (mixed) | A-oc | own 3 [A2 A3 A4] · other 1 [B1] · other bytes 48 · shared 0 · nameless 0 |  |
| /eidnara-memory-mark mark_stale undefined --yes (after-b-stated) | A-oc | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Eidnara Memory: Preview Refused |
| block of a new session (after-oc-marked-pi-rule-stale) | A-pi | own 3 [A2 A3 A4] · other 1 [B1] · other bytes 48 · shared 0 · nameless 0 | 647 bytes |
| /eidnara-memory-mark list (after-oc-marked-pi-rule-stale) | A-pi | own 3 [A2 A3 A4] · other 1 [B1] · other bytes 48 · shared 0 · nameless 0 | 4 memories of /data/tsw/tmp/h182.vuqc/t/x1-tip-mixed/work, page 1 of 1. |
| /eidnara-memory-mark list (after-oc-marked-pi-rule-stale) | A-oc | own 2 [A3 A4] · other 1 [B1] · other bytes 48 · shared 0 · nameless 0 | 4 memories of /data/tsw/tmp/h182.vuqc/t/x1-tip-mixed/work, page 1 of 2. |
| capture queue counts (before-hold) | A-pi | {"completed":18,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (before-hold) | A-oc | {"completed":18,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (before-hold) | B-oc | {"completed":18,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (own-text-held) | A-pi | {"completed":18,"failed":2,"pending":2,"prepared":0,"state":"available"} | |
| capture queue counts (same-name-other-harness-held) | A-oc | {"completed":18,"failed":2,"pending":2,"prepared":0,"state":"available"} | |
| capture queue counts (other-text-held) | B-oc | {"completed":18,"failed":2,"pending":2,"prepared":0,"state":"available"} | |
| /eidnara-memory-mark drop-waiting (after-oc-marked-pi-rule-stale) | A-oc | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Eidnara Memory: Nothing Waits |

| extractor request (messages of) | offered existing memories | answered |
|---|---|---|
| A: A1 | 0 offered: A [] B [] shared 0 nameless 0; can_replace 0 | 1 memories, replaces 0, duplicate_of 0 |
| A: A2 | 1 offered: A [A1] B [] shared 0 nameless 0; can_replace 1 | 1 memories, replaces 0, duplicate_of 0 |
| A: A3 A4 | 2 offered: A [A1 A2] B [] shared 0 nameless 0; can_replace 2 | 2 memories, replaces 0, duplicate_of 0 |
| B: B1 | 4 offered: A [A1 A2 A3 A4] B [] shared 0 nameless 0; can_replace 4 | 1 memories, replaces 1, duplicate_of 0 |

| log | rules in it | bytes |
|---|---|---|
| host.log | A [] B [] shared 0 nameless 0 | 18969 |
| pi-log-A.txt | A [] B [] shared 0 nameless 0 | 0 |
| pi-log-B.txt | A [] B [] shared 0 nameless 0 | 0 |
| pi-log-N.txt | A [] B [] shared 0 nameless 0 | 0 |
