run: build pb, harness opencode, named true

| surface | person | rules on it | more |
|---|---|---|---|
| capture queue counts (N.s0) | N | {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| store read of the route, all rows (count) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 1 memory rows, 1 visible |
| store read of the route, visible rows (count) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 |  |
| tool eidnara_memory {"action":"get","objectIds":["mem_3b17eacf03e7c22659c63fd2ae (count-1) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 703 bytes |
| tool eidnara_memory {"action":"get","objectIds":["mem_3b17eacf03e7c22659c63fd2ae (count-2-nothing-between) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 703 bytes |
| tool eidnara_memory {"action":"get","objectIds":["mem_3b17eacf03e7c22659c63fd2ae (count-3-nothing-between) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 703 bytes |
| capture queue counts (A.three-rules) | A | {"completed":6,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| tool eidnara_memory {"action":"get","objectIds":["mem_3b17eacf03e7c22659c63fd2ae (count-4-behind-three-rules-of-A) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 706 bytes |
| capture queue counts (A.one-rule) | A | {"completed":8,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| tool eidnara_memory {"action":"get","objectIds":["mem_3b17eacf03e7c22659c63fd2ae (count-5-behind-one-rule-of-A) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 706 bytes |
| store read of the route, all rows (count-own) | A | own 4 [A1 A2 A3 A4] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 5 memory rows, 5 visible |
| store read of the route, visible rows (count-own) | A | own 4 [A1 A2 A3 A4] · other 0 [] · other bytes 0 · shared 0 · nameless 1 |  |
| /eidnara-memory-mark mark_stale mem_5960564c423c0e90c9b5187c25a69b68 --yes () | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Eidnara Memory: Applied |
| tool eidnara_memory {"action":"get","objectIds":["mem_3b17eacf03e7c22659c63fd2ae (count-6-behind-one-mark-of-A) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 706 bytes |

| extractor request (messages of) | offered existing memories | answered |
|---|---|---|
| N:  N1 | 0 offered: A [] B [] shared 0 nameless 0; can_replace 0 | 1 memories, replaces 0, duplicate_of 0 |
| A: A1 A2 | 1 offered: A [] B [] shared 0 nameless 1; can_replace 0 | 2 memories, replaces 0, duplicate_of 0 |
| A: A3 | 3 offered: A [A1 A2] B [] shared 0 nameless 1; can_replace 2 | 1 memories, replaces 0, duplicate_of 0 |
| A: A4 | 4 offered: A [A1 A2 A3] B [] shared 0 nameless 1; can_replace 3 | 1 memories, replaces 0, duplicate_of 0 |

| log | rules in it | bytes |
|---|---|---|
| host.log | A [] B [] shared 0 nameless 0 | 30498 |
| pi-log-A.txt | A [] B [] shared 0 nameless 0 | 0 |
| pi-log-B.txt | A [] B [] shared 0 nameless 0 | 0 |
| pi-log-N.txt | A [] B [] shared 0 nameless 0 | 0 |
| opencode-stderr-A.txt | A [] B [] shared 0 nameless 0 | 120 |
| opencode-stderr-B.txt | A [] B [] shared 0 nameless 0 | 120 |
| opencode-stderr-N.txt | A [] B [] shared 0 nameless 0 | 120 |
