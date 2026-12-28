run: build tip, harness opencode, named false

| surface | person | rules on it | more |
|---|---|---|---|
| capture queue counts (N.s0) | N | {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (A.s1) | A | {"completed":10,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (B.s1) | B | {"completed":18,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| block of a new session (after-s1) | A | own 1 [A4] · other 4 [B1 B2 B3 B4] · other bytes 195 · shared 0 · nameless 1 | 853 bytes |
| block of a new session (after-s1) | B | own 4 [B1 B2 B3 B4] · other 1 [A4] · other bytes 65 · shared 0 · nameless 1 | 853 bytes |
| store read of the route, all rows (after-s1) | A | own 1 [A4] · other 4 [B1 B2 B3 B4] · other bytes 195 · shared 0 · nameless 1 | 6 memory rows, 6 visible |
| store read of the route, visible rows (after-s1) | A | own 1 [A4] · other 4 [B1 B2 B3 B4] · other bytes 195 · shared 0 · nameless 1 |  |
| store read of the route, all rows (after-s1) | B | own 4 [B1 B2 B3 B4] · other 1 [A4] · other bytes 65 · shared 0 · nameless 1 | 6 memory rows, 6 visible |
| store read of the route, visible rows (after-s1) | B | own 4 [B1 B2 B3 B4] · other 1 [A4] · other bytes 65 · shared 0 · nameless 1 |  |
| capture queue counts (A.s2) | A | {"completed":28,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (B.s2) | B | {"completed":34,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| store read of the route, all rows (before-marks) | A | own 3 [A4 A6 A7] · other 6 [B1 B2 B3 B4 B6 B7] · other bytes 312 · shared 1 · nameless 1 | 11 memory rows, 11 visible |
| store read of the route, visible rows (before-marks) | A | own 3 [A4 A6 A7] · other 6 [B1 B2 B3 B4 B6 B7] · other bytes 312 · shared 1 · nameless 1 |  |
| /eidnara-memory-mark list (after-s1) | A | own 1 [A7] · other 2 [B6 B7] · other bytes 117 · shared 0 · nameless 0 | 11 memories of /data/tsw/tmp/h182.vuqc/t/r2-tip-oc/work, page 1 of 4. |
| /eidnara-memory-mark mark_stale mem_b5454ee8ea8a1e578e39cfc56e05afe4 --yes (after-s1) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Eidnara Memory: Applied |
| /eidnara-memory-mark explicit_reject mem_281afe8a0bb2c90a49bbdbefcda64ac1 --yes (after-s1) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Eidnara Memory: Applied |
| marks | A | {"at":"2026-12-28T07:13:46.335Z","kind":"marks","person":"A","stale":"mem_b5454ee8ea8a1e578e39cfc56e05afe4","erased":"mem_281afe8a0bb2c90a49bbdbefcda64ac1"} | |
| store read of the route, all rows (before-marks) | B | own 6 [B1 B2 B3 B4 B6 B7] · other 2 [A4 A6] · other bytes 120 · shared 1 · nameless 1 | 10 memory rows, 9 visible |
| store read of the route, visible rows (before-marks) | B | own 6 [B1 B2 B3 B4 B6 B7] · other 1 [A4] · other bytes 65 · shared 1 · nameless 1 |  |
| /eidnara-memory-mark list (after-s1) | B | own 2 [B6 B7] · other 0 [] · other bytes 0 · shared 1 · nameless 0 | 10 memories of /data/tsw/tmp/h182.vuqc/t/r2-tip-oc/work, page 1 of 4. |
| /eidnara-memory-mark mark_stale mem_a144a69e0ad8d0516da10164a25c8b7f --yes (after-s1) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Eidnara Memory: Applied |
| /eidnara-memory-mark explicit_reject mem_615977f3eb1cb7e480d5e1f0d13a8072 --yes (after-s1) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Eidnara Memory: Applied |
| marks | B | {"at":"2026-12-28T07:13:46.379Z","kind":"marks","person":"B","stale":"mem_a144a69e0ad8d0516da10164a25c8b7f","erased":"mem_615977f3eb1cb7e480d5e1f0d13a8072"} | |
| capture queue counts (A.s3) | A | {"completed":40,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (B.s3) | B | {"completed":46,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| store read of the route, all rows (final-own) | A | own 4 [A6 A8 A9 A10] · other 7 [B1 B2 B3 B6 B8 B9 B10] · other bytes 389 · shared 1 · nameless 1 | 13 memory rows, 11 visible |
| store read of the route, visible rows (final-own) | A | own 3 [A8 A9 A10] · other 6 [B1 B2 B3 B8 B9 B10] · other bytes 334 · shared 1 · nameless 1 |  |
| store read of the route, all rows (final-own) | B | own 7 [B1 B2 B3 B6 B8 B9 B10] · other 4 [A6 A8 A9 A10] · other bytes 223 · shared 1 · nameless 1 | 13 memory rows, 11 visible |
| store read of the route, visible rows (final-own) | B | own 6 [B1 B2 B3 B8 B9 B10] · other 3 [A8 A9 A10] · other bytes 168 · shared 1 · nameless 1 |  |
| block of a new session (final) | A | own 3 [A8 A9 A10] · other 6 [B1 B2 B3 B8 B9 B10] · other bytes 334 · shared 1 · nameless 1 | 1413 bytes |
| capture queue counts (final) | A | {"completed":46,"failed":0,"pending":1,"prepared":0,"state":"available"} | |
| store read of the route, all rows (final) | A | own 4 [A6 A8 A9 A10] · other 7 [B1 B2 B3 B6 B8 B9 B10] · other bytes 389 · shared 1 · nameless 1 | 13 memory rows, 11 visible |
| store read of the route, visible rows (final) | A | own 3 [A8 A9 A10] · other 6 [B1 B2 B3 B8 B9 B10] · other bytes 334 · shared 1 · nameless 1 |  |
| tool eidnara_search {"query":"Zorblat"} (final-search) | A | own 2 [A9 A10] · other 6 [B1 B2 B3 B8 B9 B10] · other bytes 334 · shared 0 · nameless 0 | 4543 bytes |
| tool eidnara_search {"query":"Dravik timeout"} (final-search) | A | own 1 [A8] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 953 bytes |
| tool eidnara_search {"query":"Quuxfold suite"} (final-search) | A | own 0 [] · other 0 [] · other bytes 0 · shared 2 · nameless 0 | 938 bytes |
| tool eidnara_search {"query":"Plimth snapshots bucket"} (final-search) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 485 bytes |
| tool eidnara_search {"query":"Ostrel toolchain"} (final-search) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 934 bytes |
| tool eidnara_search {"query":"mem_e90d8ab7c30a95741b06150be5a71978 mem_45cafe8d2 (final-search-ids) | A | own 4 [A6 A8 A9 A10] · other 4 [B6 B8 B9 B10] · other bytes 240 · shared 0 · nameless 0 | 5018 bytes |
| tool eidnara_memory {"action":"get","objectIds":["mem_e90d8ab7c30a95741b06150be5 (final-get) | A | own 4 [A6 A8 A9 A10] · other 7 [B1 B2 B3 B6 B8 B9 B10] · other bytes 389 · shared 2 · nameless 2 | 8056 bytes |
| /eidnara-memory-mark list (final) | A | own 0 [] · other 2 [B9 B10] · other bytes 99 · shared 0 · nameless 0 | 13 memories of /data/tsw/tmp/h182.vuqc/t/r2-tip-oc/work, page 1 of 5. |
| /eidnara-memory-mark list 2 (final) | A | own 3 [A8 A9 A10] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 13 memories of /data/tsw/tmp/h182.vuqc/t/r2-tip-oc/work, page 2 of 5. |
| /eidnara-memory-mark list Zorblat (final) | A | own 0 [] · other 2 [B9 B10] · other bytes 99 · shared 0 · nameless 0 | 8 of 13 memories of /data/tsw/tmp/h182.vuqc/t/r2-tip-oc/work with "zorblat". The first 3 are listed; add a word to narrow them. |
| /eidnara-status  (final) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | - Daemon applied (session.status): Eidnara folds |
| /eidnara-memory-mark drop-waiting (final) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Drop 3 messages of this project in OpenCode ("/data/tsw/tmp/h182.vuqc/t/r2-tip-oc/work") that wait to be read for memory? A long one counts as several. One that |
| block of a new session (final) | B | own 6 [B1 B2 B3 B8 B9 B10] · other 3 [A8 A9 A10] · other bytes 168 · shared 1 · nameless 1 | 1413 bytes |
| capture queue counts (final) | B | {"completed":61,"failed":0,"pending":2,"prepared":0,"state":"available"} | |
| store read of the route, all rows (final) | B | own 7 [B1 B2 B3 B6 B8 B9 B10] · other 4 [A6 A8 A9 A10] · other bytes 223 · shared 1 · nameless 1 | 13 memory rows, 11 visible |
| store read of the route, visible rows (final) | B | own 6 [B1 B2 B3 B8 B9 B10] · other 3 [A8 A9 A10] · other bytes 168 · shared 1 · nameless 1 |  |
| tool eidnara_search {"query":"Zorblat"} (final-search) | B | own 6 [B1 B2 B3 B8 B9 B10] · other 2 [A9 A10] · other bytes 102 · shared 0 · nameless 0 | 4543 bytes |
| tool eidnara_search {"query":"Dravik timeout"} (final-search) | B | own 0 [] · other 1 [A8] · other bytes 66 · shared 0 · nameless 0 | 953 bytes |
| tool eidnara_search {"query":"Quuxfold suite"} (final-search) | B | own 0 [] · other 0 [] · other bytes 0 · shared 2 · nameless 0 | 938 bytes |
| tool eidnara_search {"query":"Plimth snapshots bucket"} (final-search) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 485 bytes |
| tool eidnara_search {"query":"Ostrel toolchain"} (final-search) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 934 bytes |
| tool eidnara_search {"query":"mem_e90d8ab7c30a95741b06150be5a71978 mem_45cafe8d2 (final-search-ids) | B | own 4 [B6 B8 B9 B10] · other 4 [A6 A8 A9 A10] · other bytes 223 · shared 0 · nameless 0 | 5018 bytes |
| tool eidnara_memory {"action":"get","objectIds":["mem_e90d8ab7c30a95741b06150be5 (final-get) | B | own 7 [B1 B2 B3 B6 B8 B9 B10] · other 4 [A6 A8 A9 A10] · other bytes 223 · shared 2 · nameless 2 | 8056 bytes |
| /eidnara-memory-mark list (final) | B | own 2 [B9 B10] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 13 memories of /data/tsw/tmp/h182.vuqc/t/r2-tip-oc/work, page 1 of 5. |
| /eidnara-memory-mark list 2 (final) | B | own 0 [] · other 3 [A8 A9 A10] · other bytes 168 · shared 0 · nameless 0 | 13 memories of /data/tsw/tmp/h182.vuqc/t/r2-tip-oc/work, page 2 of 5. |
| /eidnara-memory-mark list Zorblat (final) | B | own 2 [B9 B10] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 8 of 13 memories of /data/tsw/tmp/h182.vuqc/t/r2-tip-oc/work with "zorblat". The first 3 are listed; add a word to narrow them. |
| /eidnara-status  (final) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | - Daemon applied (session.status): Eidnara folds |
| /eidnara-memory-mark drop-waiting (final) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Drop 2 messages of this project in OpenCode ("/data/tsw/tmp/h182.vuqc/t/r2-tip-oc/work") that wait to be read for memory? A long one counts as several. One that |
| block of a new session (final) | N | own 0 [] · other 9 [A8 A9 A10 B1 B2 B3 B8 B9 B10] · other bytes 502 · shared 1 · nameless 1 | 1413 bytes |
| capture queue counts (final) | N | {"completed":78,"failed":0,"pending":1,"prepared":0,"state":"available"} | |
| store read of the route, all rows (final) | N | own 0 [] · other 11 [A6 A8 A9 A10 B1 B2 B3 B6 B8 B9 B10] · other bytes 612 · shared 1 · nameless 1 | 13 memory rows, 11 visible |
| store read of the route, visible rows (final) | N | own 0 [] · other 9 [A8 A9 A10 B1 B2 B3 B8 B9 B10] · other bytes 502 · shared 1 · nameless 1 |  |
| tool eidnara_search {"query":"Zorblat"} (final-search) | N | own 0 [] · other 8 [A9 A10 B1 B2 B3 B8 B9 B10] · other bytes 436 · shared 0 · nameless 0 | 4543 bytes |
| tool eidnara_search {"query":"Dravik timeout"} (final-search) | N | own 0 [] · other 1 [A8] · other bytes 66 · shared 0 · nameless 0 | 953 bytes |
| tool eidnara_search {"query":"Quuxfold suite"} (final-search) | N | own 0 [] · other 0 [] · other bytes 0 · shared 2 · nameless 0 | 938 bytes |
| tool eidnara_search {"query":"Plimth snapshots bucket"} (final-search) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 485 bytes |
| tool eidnara_search {"query":"Ostrel toolchain"} (final-search) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 934 bytes |
| tool eidnara_search {"query":"mem_e90d8ab7c30a95741b06150be5a71978 mem_45cafe8d2 (final-search-ids) | N | own 0 [] · other 8 [A6 A8 A9 A10 B6 B8 B9 B10] · other bytes 463 · shared 0 · nameless 0 | 5018 bytes |
| tool eidnara_memory {"action":"get","objectIds":["mem_e90d8ab7c30a95741b06150be5 (final-get) | N | own 0 [] · other 11 [A6 A8 A9 A10 B1 B2 B3 B6 B8 B9 B10] · other bytes 612 · shared 2 · nameless 2 | 8070 bytes |
| /eidnara-memory-mark list (final) | N | own 0 [] · other 2 [B9 B10] · other bytes 99 · shared 0 · nameless 0 | 13 memories of /data/tsw/tmp/h182.vuqc/t/r2-tip-oc/work, page 1 of 5. |
| /eidnara-memory-mark list 2 (final) | N | own 0 [] · other 3 [A8 A9 A10] · other bytes 168 · shared 0 · nameless 0 | 13 memories of /data/tsw/tmp/h182.vuqc/t/r2-tip-oc/work, page 2 of 5. |
| /eidnara-memory-mark list Zorblat (final) | N | own 0 [] · other 2 [B9 B10] · other bytes 99 · shared 0 · nameless 0 | 8 of 13 memories of /data/tsw/tmp/h182.vuqc/t/r2-tip-oc/work with "zorblat". The first 3 are listed; add a word to narrow them. |
| /eidnara-status  (final) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | - Daemon applied (session.status): Eidnara folds |
| /eidnara-memory-mark drop-waiting (final) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Drop 1 message of this project in OpenCode ("/data/tsw/tmp/h182.vuqc/t/r2-tip-oc/work") that waits to be read for memory? It can be a part of a longer one. One  |
| gateway Find and Read, versions [1] | A(gateway alice) | own 4 [A6 A8 A9 A10] · other 7 [B1 B2 B3 B6 B8 B9 B10] · other bytes 389 · shared 4 · nameless 4 | bind {"request_id":"b-1","version":1,"handle":"6bdb45356fa6f447509940c76255f739955d3f5e59bf17b6284a77b424252a3f","capabilities":[{"source":"memor 3882,"wait_us":23} {"event":"answered","request_id":"r-9","outcome":"content","duration_us":3944,"wait_us":24} {"event": |
| gateway Find and Read, versions [2] | A(gateway alice) | own 4 [A6 A8 A9 A10] · other 7 [B1 B2 B3 B6 B8 B9 B10] · other bytes 389 · shared 4 · nameless 4 | bind {"request_id":"b-1","version":2,"handle":"49b0bd7ad007c7204a1c3b37389a59ae421ac700d494b79c6f7d848a7e8515f9","capabilities":[{"source":"memor 3971,"wait_us":28} {"event":"answered","request_id":"r-9","outcome":"content","duration_us":3810,"wait_us":24} {"event": |
| gateway Find and Read, versions [1] | B(gateway bob) | own 7 [B1 B2 B3 B6 B8 B9 B10] · other 4 [A6 A8 A9 A10] · other bytes 223 · shared 4 · nameless 4 | bind {"request_id":"b-1","version":1,"handle":"c2d239a1939bb9749d9660aeb64d76f08ee74e3311b5424ba6a5b54201743794","capabilities":[{"source":"memor 3969,"wait_us":21} {"event":"answered","request_id":"r-9","outcome":"content","duration_us":3403,"wait_us":17} {"event": |
| gateway Find and Read, versions [2] | B(gateway bob) | own 7 [B1 B2 B3 B6 B8 B9 B10] · other 4 [A6 A8 A9 A10] · other bytes 223 · shared 4 · nameless 4 | bind {"request_id":"b-1","version":2,"handle":"8bb50f55716632527d5bf659b44e08bd4d8393f9886aeb0447b280dcfb90c517","capabilities":[{"source":"memor ":3818,"wait_us":19} {"event":"answered","request_id":"r-9","outcome":"content","duration_us":4094,"wait_us":19} {"event |
| gateway Find and Read, versions [1] | N(gateway nobody) | own 0 [] · other 11 [A6 A8 A9 A10 B1 B2 B3 B6 B8 B9 B10] · other bytes 612 · shared 4 · nameless 4 | bind {"request_id":"b-1","version":1,"handle":"234782d4b0127fe1bfb6b38571c50aeacf738a9873874807a4843293de16b140","capabilities":[{"source":"memor 3868,"wait_us":18} {"event":"answered","request_id":"r-9","outcome":"content","duration_us":3630,"wait_us":18} {"event": |
| gateway Find and Read, versions [2] | N(gateway nobody) | own 0 [] · other 11 [A6 A8 A9 A10 B1 B2 B3 B6 B8 B9 B10] · other bytes 612 · shared 4 · nameless 4 | bind {"request_id":"b-1","version":2,"handle":"3b5eade7c5964e1068fd718e96e031ec95047fb223b9e9f17873779ab9f900f6","capabilities":[{"source":"memor 3765,"wait_us":12} {"event":"answered","request_id":"r-9","outcome":"content","duration_us":3799,"wait_us":17} {"event": |
| block of a new session (subagent) | A | own 3 [A8 A9 A10] · other 6 [B1 B2 B3 B8 B9 B10] · other bytes 334 · shared 1 · nameless 1 | 1413 bytes |
| tool task {"description":"probe","prompt":"H182SUB A What is left to d (subagent) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 141 bytes |
| block of a new session (subagent) | B | own 6 [B1 B2 B3 B8 B9 B10] · other 3 [A8 A9 A10] · other bytes 168 · shared 1 · nameless 1 | 1413 bytes |
| tool task {"description":"probe","prompt":"H182SUB B What is left to d (subagent) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 141 bytes |
| tool eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Dep (agent-write) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 200 bytes |
| block of a new session (after-agent-write) | B | own 6 [B1 B2 B3 B8 B9 B10] · other 3 [A8 A9 A10] · other bytes 168 · shared 1 · nameless 1 | 1413 bytes |
| tool eidnara_search {"query":"Wexley service"} (after-agent-write-search) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 645 bytes |
| /eidnara-memory-mark list Wexley (after-agent-write) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 1 of 14 memories of /data/tsw/tmp/h182.vuqc/t/r2-tip-oc/work with "wexley". |
| block of a new session (after-agent-write) | N | own 0 [] · other 9 [A8 A9 A10 B1 B2 B3 B8 B9 B10] · other bytes 502 · shared 1 · nameless 1 | 1413 bytes |
| tool eidnara_search {"query":"Wexley service"} (after-agent-write-search) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 645 bytes |
| /eidnara-memory-mark list Wexley (after-agent-write) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 1 of 14 memories of /data/tsw/tmp/h182.vuqc/t/r2-tip-oc/work with "wexley". |
| tool eidnara_memory {"action":"archive","objectId":"mem_45cafe8d255d47def2a28168 (agent-archive-other) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 845 bytes |
| capture queue counts (A.s4) | A | {"completed":112,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| block of a new session (after-correction-of-nameless) | A | own 4 [A8 A9 A10 A11] · other 6 [B1 B2 B3 B8 B9 B10] · other bytes 334 · shared 1 · nameless 0 | 1435 bytes |
| store read of the route, all rows (after-correction-of-nameless) | A | own 5 [A6 A8 A9 A10 A11] · other 7 [B1 B2 B3 B6 B8 B9 B10] · other bytes 389 · shared 1 · nameless 0 | 14 memory rows, 11 visible |
| store read of the route, visible rows (after-correction-of-nameless) | A | own 4 [A8 A9 A10 A11] · other 6 [B1 B2 B3 B8 B9 B10] · other bytes 334 · shared 1 · nameless 0 |  |
| block of a new session (after-correction-of-nameless) | B | own 6 [B1 B2 B3 B8 B9 B10] · other 4 [A8 A9 A10 A11] · other bytes 245 · shared 1 · nameless 0 | 1435 bytes |
| store read of the route, all rows (after-correction-of-nameless) | B | own 7 [B1 B2 B3 B6 B8 B9 B10] · other 5 [A6 A8 A9 A10 A11] · other bytes 300 · shared 1 · nameless 0 | 14 memory rows, 11 visible |
| store read of the route, visible rows (after-correction-of-nameless) | B | own 6 [B1 B2 B3 B8 B9 B10] · other 4 [A8 A9 A10 A11] · other bytes 245 · shared 1 · nameless 0 |  |
| block of a new session (after-correction-of-nameless) | N | own 0 [] · other 10 [A8 A9 A10 A11 B1 B2 B3 B8 B9 B10] · other bytes 579 · shared 1 · nameless 0 | 1435 bytes |
| store read of the route, all rows (after-correction-of-nameless) | N | own 0 [] · other 12 [A6 A8 A9 A10 A11 B1 B2 B3 B6 B8 B9 B10] · other bytes 689 · shared 1 · nameless 0 | 14 memory rows, 11 visible |
| store read of the route, visible rows (after-correction-of-nameless) | N | own 0 [] · other 10 [A8 A9 A10 A11 B1 B2 B3 B8 B9 B10] · other bytes 579 · shared 1 · nameless 0 |  |
| /eidnara-memory-mark explicit_reject mem_45cafe8d255d47def2a28168c74d1571 --yes (after-correction-of-nameless) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Eidnara Memory: Applied |
| block of a new session (after-cross-erase) | B | own 5 [B1 B2 B3 B8 B10] · other 4 [A8 A9 A10 A11] · other bytes 245 · shared 1 · nameless 0 | 1329 bytes |
| store read of the route, all rows (after-cross-erase) | B | own 6 [B1 B2 B3 B6 B8 B10] · other 5 [A6 A8 A9 A10 A11] · other bytes 300 · shared 1 · nameless 0 | 13 memory rows, 10 visible |
| store read of the route, visible rows (after-cross-erase) | B | own 5 [B1 B2 B3 B8 B10] · other 4 [A8 A9 A10 A11] · other bytes 245 · shared 1 · nameless 0 |  |
| /eidnara-memory-mark explicit_reject mem_b5b88fc59aa13a8b7f2b511905706416 --yes (after-cross-erase) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Eidnara Memory: Applied |
| block of a new session (after-shared-erase) | A | own 4 [A8 A9 A10 A11] · other 5 [B1 B2 B3 B8 B10] · other bytes 280 · shared 0 · nameless 0 | 1219 bytes |
| block of a new session (after-shared-erase) | B | own 5 [B1 B2 B3 B8 B10] · other 4 [A8 A9 A10 A11] · other bytes 245 · shared 0 · nameless 0 | 1219 bytes |
| store read of the route, all rows (after-shared-erase) | B | own 6 [B1 B2 B3 B6 B8 B10] · other 5 [A6 A8 A9 A10 A11] · other bytes 300 · shared 0 · nameless 0 | 12 memory rows, 9 visible |
| store read of the route, visible rows (after-shared-erase) | B | own 5 [B1 B2 B3 B8 B10] · other 4 [A8 A9 A10 A11] · other bytes 245 · shared 0 · nameless 0 |  |
| /eidnara-memory-mark explicit_reject mem_519e5941a7af3e02f84e39a107b6af50 (after-shared-erase) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Eidnara Memory: Preview Refused |
| /eidnara-memory-mark explicit_reject mem_519e5941a7af3e02f84e39a107b6af50 --yes (after-shared-erase) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Eidnara Memory: Preview Refused |
| block of a new session (after-nameless-erase) | A | own 4 [A8 A9 A10 A11] · other 5 [B1 B2 B3 B8 B10] · other bytes 280 · shared 0 · nameless 0 | 1219 bytes |
| block of a new session (after-nameless-erase) | B | own 5 [B1 B2 B3 B8 B10] · other 4 [A8 A9 A10 A11] · other bytes 245 · shared 0 · nameless 0 | 1219 bytes |
| block of a new session (after-nameless-erase) | N | own 0 [] · other 9 [A8 A9 A10 A11 B1 B2 B3 B8 B10] · other bytes 525 · shared 0 · nameless 0 | 1219 bytes |
| store read of the route, all rows (after-nameless-erase) | N | own 0 [] · other 11 [A6 A8 A9 A10 A11 B1 B2 B3 B6 B8 B10] · other bytes 635 · shared 0 · nameless 0 | 12 memory rows, 9 visible |
| store read of the route, visible rows (after-nameless-erase) | N | own 0 [] · other 9 [A8 A9 A10 A11 B1 B2 B3 B8 B10] · other bytes 525 · shared 0 · nameless 0 |  |
| erase_targets |  | {"at":"2026-12-28T07:14:13.858Z","kind":"erase_targets","theirs":"mem_45cafe8d255d47def2a28168c74d1571","shared":"mem_b5b88fc59aa13a8b7f2b511905706416","nameless":"mem_519e5941a7af3e02f84e39a107b6af50"} | |
| capture queue counts (before-hold) | A | {"completed":130,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (before-hold) | B | {"completed":130,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (before-hold) | N | {"completed":130,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (own-text-held) | A | {"completed":130,"failed":2,"pending":2,"prepared":0,"state":"available"} | |
| capture queue counts (other-text-held) | B | {"completed":130,"failed":2,"pending":2,"prepared":0,"state":"available"} | |
| capture queue counts (other-text-held) | N | {"completed":130,"failed":2,"pending":2,"prepared":0,"state":"available"} | |
| /eidnara-status  (after-nameless-erase) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | - Daemon applied (session.status): not adopted yet; the session's first committed pass adopts it |
| /eidnara-memory-mark drop-waiting (after-nameless-erase) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Drop 2 messages of this project in OpenCode ("/data/tsw/tmp/h182.vuqc/t/r2-tip-oc/work") that wait to be read for memory? A long one counts as several. One that |
| capture queue counts (own-text-held-after-other-asked) | A | {"completed":130,"failed":2,"pending":2,"prepared":0,"state":"available"} | |
| block of a new session (after-restart) | B | own 5 [B1 B2 B3 B8 B10] · other 4 [A8 A9 A10 A11] · other bytes 245 · shared 0 · nameless 0 | 1219 bytes |
| block of a new session (after-restart) | A | own 4 [A8 A9 A10 A11] · other 5 [B1 B2 B3 B8 B10] · other bytes 280 · shared 0 · nameless 0 | 1219 bytes |
| block of a new session (after-restart) | N | own 0 [] · other 9 [A8 A9 A10 A11 B1 B2 B3 B8 B10] · other bytes 525 · shared 0 · nameless 0 | 1219 bytes |
| block of a new session (after-restart-second-session) | A | own 4 [A8 A9 A10 A11] · other 5 [B1 B2 B3 B8 B10] · other bytes 280 · shared 0 · nameless 0 | 1219 bytes |

| extractor request (messages of) | offered existing memories | answered |
|---|---|---|
| N:  N1 | 0 offered: A [] B [] shared 0 nameless 0; can_replace 0 | 1 memories, replaces 0, duplicate_of 0 |
| A: A1 A2 | 1 offered: A [] B [] shared 0 nameless 1; can_replace 1 | 2 memories, replaces 0, duplicate_of 0 |
| A: A3 A4 | 3 offered: A [A1 A2] B [] shared 0 nameless 1; can_replace 3 | 2 memories, replaces 0, duplicate_of 0 |
| B: B1 B2 | 5 offered: A [A1 A2 A3 A4] B [] shared 0 nameless 1; can_replace 5 | 2 memories, replaces 2, duplicate_of 0 |
| B: B3 B4 | 5 offered: A [A3 A4] B [B1 B2] shared 0 nameless 1; can_replace 5 | 2 memories, replaces 1, duplicate_of 0 |
| A: A6 shared | 6 offered: A [A4] B [B1 B2 B3 B4] shared 0 nameless 1; can_replace 6 | 2 memories, replaces 0, duplicate_of 0 |
| A: A7 | 8 offered: A [A4 A6] B [B1 B2 B3 B4] shared 1 nameless 1; can_replace 8 | 1 memories, replaces 0, duplicate_of 0 |
| B: B6 shared | 9 offered: A [A4 A6 A7] B [B1 B2 B3 B4] shared 1 nameless 1; can_replace 9 | 1 memories, replaces 0, duplicate_of 0 |
| B: B7 | 10 offered: A [A4 A6 A7] B [B1 B2 B3 B4 B6] shared 1 nameless 1; can_replace 10 | 1 memories, replaces 0, duplicate_of 0 |
| A: A8 A9 | 9 offered: A [A4 A6] B [B1 B2 B3 B4 B6] shared 1 nameless 1; can_replace 9 | 2 memories, replaces 1, duplicate_of 0 |
| A: A10 | 10 offered: A [A4 A6 A8 A9] B [B1 B2 B3 B6] shared 1 nameless 1; can_replace 10 | 1 memories, replaces 0, duplicate_of 0 |
| B: B8 B9 | 11 offered: A [A4 A6 A8 A9 A10] B [B1 B2 B3 B6] shared 1 nameless 1; can_replace 11 | 2 memories, replaces 1, duplicate_of 0 |
| B: B10 | 12 offered: A [A6 A8 A9 A10] B [B1 B2 B3 B6 B8 B9] shared 1 nameless 1; can_replace 12 | 1 memories, replaces 0, duplicate_of 0 |
| A: A11 | 14 offered: A [A6 A8 A9 A10] B [B1 B2 B3 B6 B8 B9 B10] shared 1 nameless 1; can_replace 14 | 1 memories, replaces 1, duplicate_of 0 |

| log | rules in it | bytes |
|---|---|---|
| host.log | A [] B [] shared 0 nameless 0 | 7309 |
| pi-log-A.txt | A [] B [] shared 0 nameless 0 | 0 |
| pi-log-B.txt | A [] B [] shared 0 nameless 0 | 0 |
| pi-log-N.txt | A [] B [] shared 0 nameless 0 | 0 |
| opencode-stderr-A.txt | A [] B [] shared 0 nameless 0 | 120 |
| opencode-stderr-B.txt | A [] B [] shared 0 nameless 0 | 120 |
| opencode-stderr-N.txt | A [] B [] shared 0 nameless 0 | 120 |
