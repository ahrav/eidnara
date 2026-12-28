run: build tip, harness pi, named false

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
| /eidnara-memory-mark list (after-s1) | A | own 2 [A6 A7] · other 2 [B6 B7] · other bytes 117 · shared 1 · nameless 0 | 11 memories of /data/tsw/tmp/h182.vuqc/t/r3-tip-pi/work, page 1 of 3. |
| /eidnara-memory-mark mark_stale mem_d8fe50a654ffd1c48d27e032ea6a1a61 --yes (after-s1) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Applied |
| /eidnara-memory-mark explicit_reject mem_7609222db04921268c6d5be527cc5310 --yes (after-s1) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Applied |
| marks | A | {"at":"2026-12-28T07:18:31.801Z","kind":"marks","person":"A","stale":"mem_d8fe50a654ffd1c48d27e032ea6a1a61","erased":"mem_7609222db04921268c6d5be527cc5310"} | |
| store read of the route, all rows (before-marks) | B | own 6 [B1 B2 B3 B4 B6 B7] · other 2 [A4 A6] · other bytes 120 · shared 1 · nameless 1 | 10 memory rows, 9 visible |
| store read of the route, visible rows (before-marks) | B | own 6 [B1 B2 B3 B4 B6 B7] · other 1 [A4] · other bytes 65 · shared 1 · nameless 1 |  |
| /eidnara-memory-mark list (after-s1) | B | own 4 [B3 B4 B6 B7] · other 0 [] · other bytes 0 · shared 1 · nameless 0 | 10 memories of /data/tsw/tmp/h182.vuqc/t/r3-tip-pi/work, page 1 of 2. |
| /eidnara-memory-mark mark_stale mem_c5fcbe503a0bde2487ed0b3d88bd90e5 --yes (after-s1) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Applied |
| /eidnara-memory-mark explicit_reject mem_8550a755f7440dc5c755b7648d40e674 --yes (after-s1) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Applied |
| marks | B | {"at":"2026-12-28T07:18:33.359Z","kind":"marks","person":"B","stale":"mem_c5fcbe503a0bde2487ed0b3d88bd90e5","erased":"mem_8550a755f7440dc5c755b7648d40e674"} | |
| capture queue counts (A.s3) | A | {"completed":40,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (B.s3) | B | {"completed":46,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| store read of the route, all rows (final-own) | A | own 4 [A6 A8 A9 A10] · other 7 [B1 B2 B3 B6 B8 B9 B10] · other bytes 389 · shared 1 · nameless 1 | 13 memory rows, 11 visible |
| store read of the route, visible rows (final-own) | A | own 3 [A8 A9 A10] · other 6 [B1 B2 B3 B8 B9 B10] · other bytes 334 · shared 1 · nameless 1 |  |
| store read of the route, all rows (final-own) | B | own 7 [B1 B2 B3 B6 B8 B9 B10] · other 4 [A6 A8 A9 A10] · other bytes 223 · shared 1 · nameless 1 | 13 memory rows, 11 visible |
| store read of the route, visible rows (final-own) | B | own 6 [B1 B2 B3 B8 B9 B10] · other 3 [A8 A9 A10] · other bytes 168 · shared 1 · nameless 1 |  |
| block of a new session (final) | A | own 3 [A8 A9 A10] · other 6 [B1 B2 B3 B8 B9 B10] · other bytes 334 · shared 1 · nameless 1 | 1413 bytes |
| capture queue counts (final) | A | {"completed":46,"failed":0,"pending":2,"prepared":0,"state":"available"} | |
| store read of the route, all rows (final) | A | own 4 [A6 A8 A9 A10] · other 7 [B1 B2 B3 B6 B8 B9 B10] · other bytes 389 · shared 1 · nameless 1 | 13 memory rows, 11 visible |
| store read of the route, visible rows (final) | A | own 3 [A8 A9 A10] · other 6 [B1 B2 B3 B8 B9 B10] · other bytes 334 · shared 1 · nameless 1 |  |
| tool eidnara_search {"query":"Zorblat"} (final-search) | A | own 2 [A9 A10] · other 6 [B1 B2 B3 B8 B9 B10] · other bytes 334 · shared 0 · nameless 0 | 4415 bytes |
| tool eidnara_search {"query":"Dravik timeout"} (final-search) | A | own 1 [A8] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 937 bytes |
| tool eidnara_search {"query":"Quuxfold suite"} (final-search) | A | own 0 [] · other 0 [] · other bytes 0 · shared 2 · nameless 0 | 922 bytes |
| tool eidnara_search {"query":"Plimth snapshots bucket"} (final-search) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 485 bytes |
| tool eidnara_search {"query":"Ostrel toolchain"} (final-search) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 918 bytes |
| tool eidnara_search {"query":"mem_e9b3aec43c8fff31595f97d232acb441 mem_2740af7c9 (final-search-ids) | A | own 4 [A6 A8 A9 A10] · other 4 [B6 B8 B9 B10] · other bytes 240 · shared 0 · nameless 0 | 4890 bytes |
| tool eidnara_memory {"action":"get","objectIds":["mem_e9b3aec43c8fff31595f97d232 (final-get) | A | own 4 [A6 A8 A9 A10] · other 7 [B1 B2 B3 B6 B8 B9 B10] · other bytes 389 · shared 2 · nameless 2 | 7848 bytes |
| /eidnara-memory-mark list (final) | A | own 2 [A9 A10] · other 2 [B9 B10] · other bytes 99 · shared 0 · nameless 0 | 13 memories of /data/tsw/tmp/h182.vuqc/t/r3-tip-pi/work, page 1 of 3. |
| /eidnara-memory-mark list 2 (final) | A | own 1 [A8] · other 3 [B1 B2 B3] · other bytes 149 · shared 1 · nameless 0 | 13 memories of /data/tsw/tmp/h182.vuqc/t/r3-tip-pi/work, page 2 of 3. |
| /eidnara-memory-mark list Zorblat (final) | A | own 2 [A9 A10] · other 2 [B9 B10] · other bytes 99 · shared 0 · nameless 0 | 8 of 13 memories of /data/tsw/tmp/h182.vuqc/t/r3-tip-pi/work with "zorblat". The first 5 are listed; add a word to narrow them. |
| /eidnara-status  (final) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| /eidnara-memory-mark drop-waiting (final) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Nothing Waits |
| block of a new session (final) | B | own 6 [B1 B2 B3 B8 B9 B10] · other 3 [A8 A9 A10] · other bytes 168 · shared 1 · nameless 1 | 1413 bytes |
| capture queue counts (final) | B | {"completed":62,"failed":0,"pending":2,"prepared":0,"state":"available"} | |
| store read of the route, all rows (final) | B | own 7 [B1 B2 B3 B6 B8 B9 B10] · other 4 [A6 A8 A9 A10] · other bytes 223 · shared 1 · nameless 1 | 13 memory rows, 11 visible |
| store read of the route, visible rows (final) | B | own 6 [B1 B2 B3 B8 B9 B10] · other 3 [A8 A9 A10] · other bytes 168 · shared 1 · nameless 1 |  |
| tool eidnara_search {"query":"Zorblat"} (final-search) | B | own 6 [B1 B2 B3 B8 B9 B10] · other 2 [A9 A10] · other bytes 102 · shared 0 · nameless 0 | 4415 bytes |
| tool eidnara_search {"query":"Dravik timeout"} (final-search) | B | own 0 [] · other 1 [A8] · other bytes 66 · shared 0 · nameless 0 | 937 bytes |
| tool eidnara_search {"query":"Quuxfold suite"} (final-search) | B | own 0 [] · other 0 [] · other bytes 0 · shared 2 · nameless 0 | 922 bytes |
| tool eidnara_search {"query":"Plimth snapshots bucket"} (final-search) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 485 bytes |
| tool eidnara_search {"query":"Ostrel toolchain"} (final-search) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 918 bytes |
| tool eidnara_search {"query":"mem_e9b3aec43c8fff31595f97d232acb441 mem_2740af7c9 (final-search-ids) | B | own 4 [B6 B8 B9 B10] · other 4 [A6 A8 A9 A10] · other bytes 223 · shared 0 · nameless 0 | 4890 bytes |
| tool eidnara_memory {"action":"get","objectIds":["mem_e9b3aec43c8fff31595f97d232 (final-get) | B | own 7 [B1 B2 B3 B6 B8 B9 B10] · other 4 [A6 A8 A9 A10] · other bytes 223 · shared 2 · nameless 2 | 7848 bytes |
| /eidnara-memory-mark list (final) | B | own 2 [B9 B10] · other 2 [A9 A10] · other bytes 102 · shared 0 · nameless 0 | 13 memories of /data/tsw/tmp/h182.vuqc/t/r3-tip-pi/work, page 1 of 3. |
| /eidnara-memory-mark list 2 (final) | B | own 3 [B1 B2 B3] · other 1 [A8] · other bytes 66 · shared 1 · nameless 0 | 13 memories of /data/tsw/tmp/h182.vuqc/t/r3-tip-pi/work, page 2 of 3. |
| /eidnara-memory-mark list Zorblat (final) | B | own 2 [B9 B10] · other 2 [A9 A10] · other bytes 102 · shared 0 · nameless 0 | 8 of 13 memories of /data/tsw/tmp/h182.vuqc/t/r3-tip-pi/work with "zorblat". The first 5 are listed; add a word to narrow them. |
| /eidnara-status  (final) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| /eidnara-memory-mark drop-waiting (final) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Nothing Waits |
| block of a new session (final) | N | own 0 [] · other 9 [A8 A9 A10 B1 B2 B3 B8 B9 B10] · other bytes 502 · shared 1 · nameless 1 | 1413 bytes |
| capture queue counts (final) | N | {"completed":78,"failed":0,"pending":2,"prepared":0,"state":"available"} | |
| store read of the route, all rows (final) | N | own 0 [] · other 11 [A6 A8 A9 A10 B1 B2 B3 B6 B8 B9 B10] · other bytes 612 · shared 1 · nameless 1 | 13 memory rows, 11 visible |
| store read of the route, visible rows (final) | N | own 0 [] · other 9 [A8 A9 A10 B1 B2 B3 B8 B9 B10] · other bytes 502 · shared 1 · nameless 1 |  |
| tool eidnara_search {"query":"Zorblat"} (final-search) | N | own 0 [] · other 8 [A9 A10 B1 B2 B3 B8 B9 B10] · other bytes 436 · shared 0 · nameless 0 | 4415 bytes |
| tool eidnara_search {"query":"Dravik timeout"} (final-search) | N | own 0 [] · other 1 [A8] · other bytes 66 · shared 0 · nameless 0 | 937 bytes |
| tool eidnara_search {"query":"Quuxfold suite"} (final-search) | N | own 0 [] · other 0 [] · other bytes 0 · shared 2 · nameless 0 | 922 bytes |
| tool eidnara_search {"query":"Plimth snapshots bucket"} (final-search) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 485 bytes |
| tool eidnara_search {"query":"Ostrel toolchain"} (final-search) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 918 bytes |
| tool eidnara_search {"query":"mem_e9b3aec43c8fff31595f97d232acb441 mem_2740af7c9 (final-search-ids) | N | own 0 [] · other 8 [A6 A8 A9 A10 B6 B8 B9 B10] · other bytes 463 · shared 0 · nameless 0 | 4890 bytes |
| tool eidnara_memory {"action":"get","objectIds":["mem_e9b3aec43c8fff31595f97d232 (final-get) | N | own 0 [] · other 11 [A6 A8 A9 A10 B1 B2 B3 B6 B8 B9 B10] · other bytes 612 · shared 2 · nameless 2 | 7862 bytes |
| /eidnara-memory-mark list (final) | N | own 0 [] · other 4 [A9 A10 B9 B10] · other bytes 201 · shared 0 · nameless 0 | 13 memories of /data/tsw/tmp/h182.vuqc/t/r3-tip-pi/work, page 1 of 3. |
| /eidnara-memory-mark list 2 (final) | N | own 0 [] · other 4 [A8 B1 B2 B3] · other bytes 215 · shared 1 · nameless 0 | 13 memories of /data/tsw/tmp/h182.vuqc/t/r3-tip-pi/work, page 2 of 3. |
| /eidnara-memory-mark list Zorblat (final) | N | own 0 [] · other 4 [A9 A10 B9 B10] · other bytes 201 · shared 0 · nameless 0 | 8 of 13 memories of /data/tsw/tmp/h182.vuqc/t/r3-tip-pi/work with "zorblat". The first 5 are listed; add a word to narrow them. |
| /eidnara-status  (final) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| /eidnara-memory-mark drop-waiting (final) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Nothing Waits |
| gateway Find and Read, versions [1] | A(gateway alice) | own 4 [A6 A8 A9 A10] · other 7 [B1 B2 B3 B6 B8 B9 B10] · other bytes 389 · shared 4 · nameless 4 | bind {"request_id":"b-1","version":1,"handle":"03d488bb3565871f40a6ace79885ea9410fedd3109548fb8bad86dd5b1ed9a30","capabilities":[{"source":"memor 3650,"wait_us":19} {"event":"answered","request_id":"r-9","outcome":"content","duration_us":3670,"wait_us":21} {"event": |
| gateway Find and Read, versions [2] | A(gateway alice) | own 4 [A6 A8 A9 A10] · other 7 [B1 B2 B3 B6 B8 B9 B10] · other bytes 389 · shared 4 · nameless 4 | bind {"request_id":"b-1","version":2,"handle":"e22391bbf4e2c101dfd2101f80d9c80a09c0ace880f70ba009ecec1ef51e41e9","capabilities":[{"source":"memor 3860,"wait_us":20} {"event":"answered","request_id":"r-9","outcome":"content","duration_us":3821,"wait_us":20} {"event": |
| gateway Find and Read, versions [1] | B(gateway bob) | own 7 [B1 B2 B3 B6 B8 B9 B10] · other 4 [A6 A8 A9 A10] · other bytes 223 · shared 4 · nameless 4 | bind {"request_id":"b-1","version":1,"handle":"dbaff80792e5f9a29dd13bc7507ef74c3a5647a4b7b80fe0492afeea3a7fbb0a","capabilities":[{"source":"memor 3882,"wait_us":20} {"event":"answered","request_id":"r-9","outcome":"content","duration_us":3748,"wait_us":22} {"event": |
| gateway Find and Read, versions [2] | B(gateway bob) | own 7 [B1 B2 B3 B6 B8 B9 B10] · other 4 [A6 A8 A9 A10] · other bytes 223 · shared 4 · nameless 4 | bind {"request_id":"b-1","version":2,"handle":"fb77c8937171e82f78ea7c18cc5d53630b352eb947c0e2da1ee569d036e3d07a","capabilities":[{"source":"memor 3716,"wait_us":22} {"event":"answered","request_id":"r-9","outcome":"content","duration_us":3356,"wait_us":21} {"event": |
| gateway Find and Read, versions [1] | N(gateway nobody) | own 0 [] · other 11 [A6 A8 A9 A10 B1 B2 B3 B6 B8 B9 B10] · other bytes 612 · shared 4 · nameless 4 | bind {"request_id":"b-1","version":1,"handle":"b0f098f50df7bc5c7b71b3896b321d42a3cc4ea97f08fbe1c3252a58954a10c6","capabilities":[{"source":"memor 3719,"wait_us":21} {"event":"answered","request_id":"r-9","outcome":"content","duration_us":3657,"wait_us":22} {"event": |
| gateway Find and Read, versions [2] | N(gateway nobody) | own 0 [] · other 11 [A6 A8 A9 A10 B1 B2 B3 B6 B8 B9 B10] · other bytes 612 · shared 4 · nameless 4 | bind {"request_id":"b-1","version":2,"handle":"04e59b5c9ee6e0c6a31a2282e401fdd5c9f1168aa2f629f046ecc7af982c30b5","capabilities":[{"source":"memor 3774,"wait_us":18} {"event":"answered","request_id":"r-9","outcome":"content","duration_us":3747,"wait_us":15} {"event": |
| tool eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Dep (agent-write) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 200 bytes |
| block of a new session (after-agent-write) | B | own 6 [B1 B2 B3 B8 B9 B10] · other 3 [A8 A9 A10] · other bytes 168 · shared 1 · nameless 1 | 1413 bytes |
| tool eidnara_search {"query":"Wexley service"} (after-agent-write-search) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 645 bytes |
| /eidnara-memory-mark list Wexley (after-agent-write) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 1 of 14 memories of /data/tsw/tmp/h182.vuqc/t/r3-tip-pi/work with "wexley". |
| block of a new session (after-agent-write) | N | own 0 [] · other 9 [A8 A9 A10 B1 B2 B3 B8 B9 B10] · other bytes 502 · shared 1 · nameless 1 | 1413 bytes |
| tool eidnara_search {"query":"Wexley service"} (after-agent-write-search) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 645 bytes |
| /eidnara-memory-mark list Wexley (after-agent-write) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 1 of 14 memories of /data/tsw/tmp/h182.vuqc/t/r3-tip-pi/work with "wexley". |
| tool eidnara_memory {"action":"archive","objectId":"mem_2740af7c95844de4619f3467 (agent-archive-other) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 845 bytes |
| capture queue counts (A.s4) | A | {"completed":108,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| block of a new session (after-correction-of-nameless) | A | own 4 [A8 A9 A10 A11] · other 6 [B1 B2 B3 B8 B9 B10] · other bytes 334 · shared 1 · nameless 0 | 1435 bytes |
| store read of the route, all rows (after-correction-of-nameless) | A | own 5 [A6 A8 A9 A10 A11] · other 7 [B1 B2 B3 B6 B8 B9 B10] · other bytes 389 · shared 1 · nameless 0 | 14 memory rows, 11 visible |
| store read of the route, visible rows (after-correction-of-nameless) | A | own 4 [A8 A9 A10 A11] · other 6 [B1 B2 B3 B8 B9 B10] · other bytes 334 · shared 1 · nameless 0 |  |
| block of a new session (after-correction-of-nameless) | B | own 6 [B1 B2 B3 B8 B9 B10] · other 4 [A8 A9 A10 A11] · other bytes 245 · shared 1 · nameless 0 | 1435 bytes |
| store read of the route, all rows (after-correction-of-nameless) | B | own 7 [B1 B2 B3 B6 B8 B9 B10] · other 5 [A6 A8 A9 A10 A11] · other bytes 300 · shared 1 · nameless 0 | 14 memory rows, 11 visible |
| store read of the route, visible rows (after-correction-of-nameless) | B | own 6 [B1 B2 B3 B8 B9 B10] · other 4 [A8 A9 A10 A11] · other bytes 245 · shared 1 · nameless 0 |  |
| block of a new session (after-correction-of-nameless) | N | own 0 [] · other 10 [A8 A9 A10 A11 B1 B2 B3 B8 B9 B10] · other bytes 579 · shared 1 · nameless 0 | 1435 bytes |
| store read of the route, all rows (after-correction-of-nameless) | N | own 0 [] · other 12 [A6 A8 A9 A10 A11 B1 B2 B3 B6 B8 B9 B10] · other bytes 689 · shared 1 · nameless 0 | 14 memory rows, 11 visible |
| store read of the route, visible rows (after-correction-of-nameless) | N | own 0 [] · other 10 [A8 A9 A10 A11 B1 B2 B3 B8 B9 B10] · other bytes 579 · shared 1 · nameless 0 |  |
| /eidnara-memory-mark explicit_reject mem_2740af7c95844de4619f346725baa102 --yes (after-correction-of-nameless) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Applied |
| block of a new session (after-cross-erase) | B | own 5 [B1 B2 B3 B8 B10] · other 4 [A8 A9 A10 A11] · other bytes 245 · shared 1 · nameless 0 | 1329 bytes |
| store read of the route, all rows (after-cross-erase) | B | own 6 [B1 B2 B3 B6 B8 B10] · other 5 [A6 A8 A9 A10 A11] · other bytes 300 · shared 1 · nameless 0 | 13 memory rows, 10 visible |
| store read of the route, visible rows (after-cross-erase) | B | own 5 [B1 B2 B3 B8 B10] · other 4 [A8 A9 A10 A11] · other bytes 245 · shared 1 · nameless 0 |  |
| /eidnara-memory-mark explicit_reject mem_6e84f659b714312bea4d47caa1d2e1c1 --yes (after-cross-erase) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Applied |
| block of a new session (after-shared-erase) | A | own 4 [A8 A9 A10 A11] · other 5 [B1 B2 B3 B8 B10] · other bytes 280 · shared 0 · nameless 0 | 1219 bytes |
| block of a new session (after-shared-erase) | B | own 5 [B1 B2 B3 B8 B10] · other 4 [A8 A9 A10 A11] · other bytes 245 · shared 0 · nameless 0 | 1219 bytes |
| store read of the route, all rows (after-shared-erase) | B | own 6 [B1 B2 B3 B6 B8 B10] · other 5 [A6 A8 A9 A10 A11] · other bytes 300 · shared 0 · nameless 0 | 12 memory rows, 9 visible |
| store read of the route, visible rows (after-shared-erase) | B | own 5 [B1 B2 B3 B8 B10] · other 4 [A8 A9 A10 A11] · other bytes 245 · shared 0 · nameless 0 |  |
| /eidnara-memory-mark explicit_reject mem_4140a62be23919979131c5ec39526e49 (after-shared-erase) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Preview Refused |
| /eidnara-memory-mark explicit_reject mem_4140a62be23919979131c5ec39526e49 --yes (after-shared-erase) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Preview Refused |
| block of a new session (after-nameless-erase) | A | own 4 [A8 A9 A10 A11] · other 5 [B1 B2 B3 B8 B10] · other bytes 280 · shared 0 · nameless 0 | 1219 bytes |
| block of a new session (after-nameless-erase) | B | own 5 [B1 B2 B3 B8 B10] · other 4 [A8 A9 A10 A11] · other bytes 245 · shared 0 · nameless 0 | 1219 bytes |
| block of a new session (after-nameless-erase) | N | own 0 [] · other 9 [A8 A9 A10 A11 B1 B2 B3 B8 B10] · other bytes 525 · shared 0 · nameless 0 | 1219 bytes |
| store read of the route, all rows (after-nameless-erase) | N | own 0 [] · other 11 [A6 A8 A9 A10 A11 B1 B2 B3 B6 B8 B10] · other bytes 635 · shared 0 · nameless 0 | 12 memory rows, 9 visible |
| store read of the route, visible rows (after-nameless-erase) | N | own 0 [] · other 9 [A8 A9 A10 A11 B1 B2 B3 B8 B10] · other bytes 525 · shared 0 · nameless 0 |  |
| erase_targets |  | {"at":"2026-12-28T07:19:53.041Z","kind":"erase_targets","theirs":"mem_2740af7c95844de4619f346725baa102","shared":"mem_6e84f659b714312bea4d47caa1d2e1c1","nameless":"mem_4140a62be23919979131c5ec39526e49"} | |
| capture queue counts (before-hold) | A | {"completed":126,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (before-hold) | B | {"completed":126,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (before-hold) | N | {"completed":126,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (own-text-held) | A | {"completed":126,"failed":2,"pending":2,"prepared":0,"state":"available"} | |
| capture queue counts (other-text-held) | B | {"completed":126,"failed":2,"pending":2,"prepared":0,"state":"available"} | |
| capture queue counts (other-text-held) | N | {"completed":126,"failed":2,"pending":2,"prepared":0,"state":"available"} | |
| capture queue counts (own-text-held-after-other-asked) | A | {"completed":126,"failed":2,"pending":2,"prepared":0,"state":"available"} | |
| block of a new session (after-restart) | B | own 5 [B1 B2 B3 B8 B10] · other 4 [A8 A9 A10 A11] · other bytes 245 · shared 0 · nameless 0 | 1219 bytes |
| block of a new session (after-restart) | A | own 4 [A8 A9 A10 A11] · other 5 [B1 B2 B3 B8 B10] · other bytes 280 · shared 0 · nameless 0 | 1219 bytes |
| block of a new session (after-restart) | N | own 0 [] · other 9 [A8 A9 A10 A11 B1 B2 B3 B8 B10] · other bytes 525 · shared 0 · nameless 0 | 1219 bytes |
| block of a new session (after-restart-second-session) | A | own 4 [A8 A9 A10 A11] · other 5 [B1 B2 B3 B8 B10] · other bytes 280 · shared 0 · nameless 0 | 1219 bytes |

| extractor request (messages of) | offered existing memories | answered |
|---|---|---|
| N:  N1 | 0 offered: A [] B [] shared 0 nameless 0; can_replace 0 | 1 memories, replaces 0, duplicate_of 0 |
| A: A1 | 1 offered: A [] B [] shared 0 nameless 1; can_replace 1 | 1 memories, replaces 0, duplicate_of 0 |
| A: A2 A3 | 2 offered: A [A1] B [] shared 0 nameless 1; can_replace 2 | 2 memories, replaces 0, duplicate_of 0 |
| A: A4 | 4 offered: A [A1 A2 A3] B [] shared 0 nameless 1; can_replace 4 | 1 memories, replaces 0, duplicate_of 0 |
| B: B1 | 5 offered: A [A1 A2 A3 A4] B [] shared 0 nameless 1; can_replace 5 | 1 memories, replaces 1, duplicate_of 0 |
| B: B2 B3 | 5 offered: A [A2 A3 A4] B [B1] shared 0 nameless 1; can_replace 5 | 2 memories, replaces 2, duplicate_of 0 |
| B: B4 | 5 offered: A [A4] B [B1 B2 B3] shared 0 nameless 1; can_replace 5 | 1 memories, replaces 0, duplicate_of 0 |
| A-or-B(shared):  shared | 6 offered: A [A4] B [B1 B2 B3 B4] shared 0 nameless 1; can_replace 6 | 1 memories, replaces 0, duplicate_of 0 |
| A: A6 | 7 offered: A [A4] B [B1 B2 B3 B4] shared 1 nameless 1; can_replace 7 | 1 memories, replaces 0, duplicate_of 0 |
| A: A7 | 8 offered: A [A4 A6] B [B1 B2 B3 B4] shared 1 nameless 1; can_replace 8 | 1 memories, replaces 0, duplicate_of 0 |
| A-or-B(shared):  shared | 9 offered: A [A4 A6 A7] B [B1 B2 B3 B4] shared 1 nameless 1; can_replace 9 | 0 memories, replaces 0, duplicate_of 0 |
| B: B6 | 9 offered: A [A4 A6 A7] B [B1 B2 B3 B4] shared 1 nameless 1; can_replace 9 | 1 memories, replaces 0, duplicate_of 0 |
| B: B7 | 10 offered: A [A4 A6 A7] B [B1 B2 B3 B4 B6] shared 1 nameless 1; can_replace 10 | 1 memories, replaces 0, duplicate_of 0 |
| A: A8 | 9 offered: A [A4 A6] B [B1 B2 B3 B4 B6] shared 1 nameless 1; can_replace 9 | 1 memories, replaces 1, duplicate_of 0 |
| A: A9 | 9 offered: A [A4 A6 A8] B [B1 B2 B3 B6] shared 1 nameless 1; can_replace 9 | 1 memories, replaces 0, duplicate_of 0 |
| A: A10 | 10 offered: A [A4 A6 A8 A9] B [B1 B2 B3 B6] shared 1 nameless 1; can_replace 10 | 1 memories, replaces 0, duplicate_of 0 |
| B: B8 | 11 offered: A [A4 A6 A8 A9 A10] B [B1 B2 B3 B6] shared 1 nameless 1; can_replace 11 | 1 memories, replaces 1, duplicate_of 0 |
| B: B9 | 11 offered: A [A6 A8 A9 A10] B [B1 B2 B3 B6 B8] shared 1 nameless 1; can_replace 11 | 1 memories, replaces 0, duplicate_of 0 |
| B: B10 | 12 offered: A [A6 A8 A9 A10] B [B1 B2 B3 B6 B8 B9] shared 1 nameless 1; can_replace 12 | 1 memories, replaces 0, duplicate_of 0 |
| A: A11 | 14 offered: A [A6 A8 A9 A10] B [B1 B2 B3 B6 B8 B9 B10] shared 1 nameless 1; can_replace 14 | 1 memories, replaces 1, duplicate_of 0 |

| log | rules in it | bytes |
|---|---|---|
| host.log | A [] B [] shared 0 nameless 0 | 7332 |
| pi-log-A.txt | A [] B [] shared 0 nameless 0 | 119177 |
| pi-log-B.txt | A [] B [] shared 0 nameless 0 | 111687 |
| pi-log-N.txt | A [] B [] shared 0 nameless 0 | 70700 |
