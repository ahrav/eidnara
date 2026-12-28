run: build pb, harness opencode, named true

| surface | person | rules on it | more |
|---|---|---|---|
| capture queue counts (N.s0) | N | {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (A.s1) | A | {"completed":8,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (B.s1) | B | {"completed":8,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| block of a new session (after-s1) | A | own 4 [A1 A2 A3 A4] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 752 bytes |
| block of a new session (after-s1) | B | own 4 [B1 B2 B3 B4] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 736 bytes |
| store read of the route, all rows (after-s1) | A | own 4 [A1 A2 A3 A4] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 5 memory rows, 5 visible |
| store read of the route, visible rows (after-s1) | A | own 4 [A1 A2 A3 A4] · other 0 [] · other bytes 0 · shared 0 · nameless 1 |  |
| store read of the route, all rows (after-s1) | B | own 4 [B1 B2 B3 B4] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 5 memory rows, 5 visible |
| store read of the route, visible rows (after-s1) | B | own 4 [B1 B2 B3 B4] · other 0 [] · other bytes 0 · shared 0 · nameless 1 |  |
| capture queue counts (A.s2) | A | {"completed":16,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (B.s2) | B | {"completed":16,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| store read of the route, all rows (before-marks) | A | own 6 [A1 A2 A3 A4 A6 A7] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 8 memory rows, 8 visible |
| store read of the route, visible rows (before-marks) | A | own 6 [A1 A2 A3 A4 A6 A7] · other 0 [] · other bytes 0 · shared 1 · nameless 1 |  |
| /eidnara-memory-mark list (after-s1) | A | own 2 [A6 A7] · other 0 [] · other bytes 0 · shared 1 · nameless 0 | 8 memories of /data/tsw/tmp/h182.vuqc/t/r4-proto-pb-oc/work, page 1 of 3. |
| /eidnara-memory-mark mark_stale mem_d3ad28dee2e64b782fd2114251e6fd5c --yes (after-s1) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Eidnara Memory: Applied |
| /eidnara-memory-mark explicit_reject mem_d433dc0a726e99b035a8eef9945dca47 --yes (after-s1) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Eidnara Memory: Applied |
| marks | A | {"at":"2026-12-28T07:32:25.403Z","kind":"marks","person":"A","stale":"mem_d3ad28dee2e64b782fd2114251e6fd5c","erased":"mem_d433dc0a726e99b035a8eef9945dca47"} | |
| store read of the route, all rows (before-marks) | B | own 6 [B1 B2 B3 B4 B6 B7] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 8 memory rows, 8 visible |
| store read of the route, visible rows (before-marks) | B | own 6 [B1 B2 B3 B4 B6 B7] · other 0 [] · other bytes 0 · shared 1 · nameless 1 |  |
| /eidnara-memory-mark list (after-s1) | B | own 2 [B6 B7] · other 0 [] · other bytes 0 · shared 1 · nameless 0 | 8 memories of /data/tsw/tmp/h182.vuqc/t/r4-proto-pb-oc/work, page 1 of 3. |
| /eidnara-memory-mark mark_stale mem_5b3708dd27c3289119ac18e154c2a57a --yes (after-s1) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Eidnara Memory: Applied |
| /eidnara-memory-mark explicit_reject mem_8c69f5ddba262abd8b51ce2b26b324ea --yes (after-s1) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Eidnara Memory: Applied |
| marks | B | {"at":"2026-12-28T07:32:25.447Z","kind":"marks","person":"B","stale":"mem_5b3708dd27c3289119ac18e154c2a57a","erased":"mem_8c69f5ddba262abd8b51ce2b26b324ea"} | |
| capture queue counts (A.s3) | A | {"completed":22,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (B.s3) | B | {"completed":22,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| store read of the route, all rows (final-own) | A | own 8 [A1 A2 A3 A4 A6 A8 A9 A10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 10 memory rows, 9 visible |
| store read of the route, visible rows (final-own) | A | own 7 [A1 A2 A3 A4 A8 A9 A10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 |  |
| store read of the route, all rows (final-own) | B | own 8 [B1 B2 B3 B4 B6 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 10 memory rows, 9 visible |
| store read of the route, visible rows (final-own) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 |  |
| block of a new session (final) | A | own 7 [A1 A2 A3 A4 A8 A9 A10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 1186 bytes |
| capture queue counts (final) | A | {"completed":22,"failed":0,"pending":1,"prepared":0,"state":"available"} | |
| store read of the route, all rows (final) | A | own 8 [A1 A2 A3 A4 A6 A8 A9 A10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 10 memory rows, 9 visible |
| store read of the route, visible rows (final) | A | own 7 [A1 A2 A3 A4 A8 A9 A10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 |  |
| tool eidnara_search {"query":"Zorblat"} (final-search) | A | own 6 [A1 A2 A3 A4 A9 A10] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 3481 bytes |
| tool eidnara_search {"query":"Dravik timeout"} (final-search) | A | own 1 [A8] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 953 bytes |
| tool eidnara_search {"query":"Quuxfold suite"} (final-search) | A | own 0 [] · other 0 [] · other bytes 0 · shared 2 · nameless 0 | 938 bytes |
| tool eidnara_search {"query":"Plimth snapshots bucket"} (final-search) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 445 bytes |
| tool eidnara_search {"query":"Ostrel toolchain"} (final-search) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 934 bytes |
| tool eidnara_search {"query":"mem_5ce8b383663fdb31be60b42544728218 mem_d49647b03 (final-search-ids) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 717 bytes |
| tool eidnara_memory {"action":"get","objectIds":["mem_5ce8b383663fdb31be60b42544 (final-get) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 1056 bytes |
| /eidnara-memory-mark list (final) | A | own 3 [A8 A9 A10] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 10 memories of /data/tsw/tmp/h182.vuqc/t/r4-proto-pb-oc/work, page 1 of 4. |
| /eidnara-memory-mark list 2 (final) | A | own 2 [A3 A4] · other 0 [] · other bytes 0 · shared 1 · nameless 0 | 10 memories of /data/tsw/tmp/h182.vuqc/t/r4-proto-pb-oc/work, page 2 of 4. |
| /eidnara-memory-mark list Zorblat (final) | A | own 3 [A4 A9 A10] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 6 of 10 memories of /data/tsw/tmp/h182.vuqc/t/r4-proto-pb-oc/work with "zorblat". The first 3 are listed; add a word to narrow them. |
| /eidnara-status  (final) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | - Daemon applied (session.status): Eidnara folds |
| block of a new session (final) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 1187 bytes |
| capture queue counts (final) | B | {"completed":22,"failed":0,"pending":1,"prepared":0,"state":"available"} | |
| store read of the route, all rows (final) | B | own 8 [B1 B2 B3 B4 B6 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 10 memory rows, 9 visible |
| store read of the route, visible rows (final) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 |  |
| tool eidnara_search {"query":"Zorblat"} (final-search) | B | own 6 [B1 B2 B3 B8 B9 B10] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 3523 bytes |
| tool eidnara_search {"query":"Dravik timeout"} (final-search) | B | own 1 [B4] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 913 bytes |
| tool eidnara_search {"query":"Quuxfold suite"} (final-search) | B | own 0 [] · other 0 [] · other bytes 0 · shared 2 · nameless 0 | 938 bytes |
| tool eidnara_search {"query":"Plimth snapshots bucket"} (final-search) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 445 bytes |
| tool eidnara_search {"query":"Ostrel toolchain"} (final-search) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 934 bytes |
| tool eidnara_search {"query":"mem_7ee4e88ebb8b939f2afb0d5bb692a4b3 mem_cc59b84a2 (final-search-ids) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 717 bytes |
| tool eidnara_memory {"action":"get","objectIds":["mem_7ee4e88ebb8b939f2afb0d5bb6 (final-get) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 1056 bytes |
| /eidnara-memory-mark list (final) | B | own 2 [B9 B10] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 10 memories of /data/tsw/tmp/h182.vuqc/t/r4-proto-pb-oc/work, page 1 of 4. |
| /eidnara-memory-mark list 2 (final) | B | own 2 [B3 B4] · other 0 [] · other bytes 0 · shared 1 · nameless 0 | 10 memories of /data/tsw/tmp/h182.vuqc/t/r4-proto-pb-oc/work, page 2 of 4. |
| /eidnara-memory-mark list Zorblat (final) | B | own 2 [B9 B10] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 6 of 10 memories of /data/tsw/tmp/h182.vuqc/t/r4-proto-pb-oc/work with "zorblat". The first 3 are listed; add a word to narrow them. |
| /eidnara-status  (final) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | - Daemon applied (session.status): Eidnara folds |
| block of a new session (final) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 333 bytes |
| capture queue counts (final) | N | {"completed":2,"failed":0,"pending":1,"prepared":0,"state":"available"} | |
| store read of the route, all rows (final) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 1 memory rows, 1 visible |
| store read of the route, visible rows (final) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 |  |
| tool eidnara_search {"query":"Zorblat"} (final-search) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 428 bytes |
| tool eidnara_search {"query":"Dravik timeout"} (final-search) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 435 bytes |
| tool eidnara_search {"query":"Quuxfold suite"} (final-search) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 436 bytes |
| tool eidnara_search {"query":"Plimth snapshots bucket"} (final-search) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 445 bytes |
| tool eidnara_search {"query":"Ostrel toolchain"} (final-search) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 934 bytes |
| tool eidnara_search {"query":"mem_7ee4e88ebb8b939f2afb0d5bb692a4b3 mem_cc59b84a2 (final-search-ids) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 717 bytes |
| tool eidnara_memory {"action":"get","objectIds":["mem_7ee4e88ebb8b939f2afb0d5bb6 (final-get) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 1409 bytes |
| /eidnara-memory-mark list (final) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 |  |
| /eidnara-memory-mark list 2 (final) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 |  |
| /eidnara-memory-mark list Zorblat (final) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | No memory of /data/tsw/tmp/h182.vuqc/t/r4-proto-pb-oc/work has "zorblat". A rejected memory is not listed. |
| /eidnara-status  (final) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | - Daemon applied (session.status): Eidnara folds |
| gateway Find and Read, versions [1] | A(gateway alice) | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 4 | bind {"request_id":"b-1","version":1,"handle":"13e0edcc5654d695f0b81d706fb0ba0aaa1b46e30cd12474fcabde5d2ca510d5","capabilities":[{"source":"memor {"event":"answered","request_id":"b-1","outcome":"bound","duration_us":5717,"wait_us":442} {"event":"answered","request_ |
| gateway Find and Read, versions [2] | A(gateway alice) | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | bind {"request_id":"b-1","refusal":"unsupported_version","versions":[1]} {"event":"answered","request_id":"b-1","outcome":"unsupported_version","duration_us":87,"wait_us":393} {"event":"input_e |
| gateway Find and Read, versions [1] | B(gateway bob) | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 4 | bind {"request_id":"b-1","version":1,"handle":"4e09841fe523e715431fb1e671952b3360ee13d00743ce8be7c48e2b89054af8","capabilities":[{"source":"memor {"event":"answered","request_id":"b-1","outcome":"bound","duration_us":5892,"wait_us":401} {"event":"answered","request_ |
| gateway Find and Read, versions [2] | B(gateway bob) | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | bind {"request_id":"b-1","refusal":"unsupported_version","versions":[1]} {"event":"answered","request_id":"b-1","outcome":"unsupported_version","duration_us":87,"wait_us":406} {"event":"input_e |
| gateway Find and Read, versions [1] | N(gateway nobody) | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 4 | bind {"request_id":"b-1","version":1,"handle":"b879f839a637c1b1b2501bb3019dfad0b33494a9014daa48d1820ae015e6b678","capabilities":[{"source":"memor {"event":"answered","request_id":"b-1","outcome":"bound","duration_us":5839,"wait_us":425} {"event":"answered","request_ |
| gateway Find and Read, versions [2] | N(gateway nobody) | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | bind {"request_id":"b-1","refusal":"unsupported_version","versions":[1]} {"event":"answered","request_id":"b-1","outcome":"unsupported_version","duration_us":95,"wait_us":397} {"event":"input_e |
| block of a new session (subagent) | A | own 7 [A1 A2 A3 A4 A8 A9 A10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 1186 bytes |
| tool task {"description":"probe","prompt":"H182SUB A What is left to d (subagent) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 141 bytes |
| block of a new session (subagent) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 1187 bytes |
| tool task {"description":"probe","prompt":"H182SUB B What is left to d (subagent) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 141 bytes |
| tool eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Dep (agent-write) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 200 bytes |
| block of a new session (after-agent-write) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 1187 bytes |
| tool eidnara_search {"query":"Wexley service"} (after-agent-write-search) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 587 bytes |
| /eidnara-memory-mark list Wexley (after-agent-write) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 1 of 11 memories of /data/tsw/tmp/h182.vuqc/t/r4-proto-pb-oc/work with "wexley". |
| block of a new session (after-agent-write) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 333 bytes |
| tool eidnara_search {"query":"Wexley service"} (after-agent-write-search) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 587 bytes |
| /eidnara-memory-mark list Wexley (after-agent-write) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 1 of 2 memories of /data/tsw/tmp/h182.vuqc/t/r4-proto-pb-oc/work with "wexley". |
| tool eidnara_memory {"action":"archive","objectId":"mem_d49647b03c8d8cd57f992b8a (agent-archive-other) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 122 bytes |
| capture queue counts (A.s4) | A | {"completed":46,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| block of a new session (after-correction-of-nameless) | A | own 8 [A1 A2 A3 A4 A8 A9 A10 A11] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 1315 bytes |
| store read of the route, all rows (after-correction-of-nameless) | A | own 9 [A1 A2 A3 A4 A6 A8 A9 A10 A11] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 12 memory rows, 10 visible |
| store read of the route, visible rows (after-correction-of-nameless) | A | own 8 [A1 A2 A3 A4 A8 A9 A10 A11] · other 0 [] · other bytes 0 · shared 1 · nameless 1 |  |
| block of a new session (after-correction-of-nameless) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 1187 bytes |
| store read of the route, all rows (after-correction-of-nameless) | B | own 8 [B1 B2 B3 B4 B6 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 11 memory rows, 9 visible |
| store read of the route, visible rows (after-correction-of-nameless) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 |  |
| block of a new session (after-correction-of-nameless) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 333 bytes |
| store read of the route, all rows (after-correction-of-nameless) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 2 memory rows, 1 visible |
| store read of the route, visible rows (after-correction-of-nameless) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 |  |
| /eidnara-memory-mark explicit_reject mem_d49647b03c8d8cd57f992b8ac117061d --yes (after-correction-of-nameless) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Eidnara Memory: Preview Refused |
| block of a new session (after-cross-erase) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 1187 bytes |
| store read of the route, all rows (after-cross-erase) | B | own 8 [B1 B2 B3 B4 B6 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 11 memory rows, 9 visible |
| store read of the route, visible rows (after-cross-erase) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 |  |
| /eidnara-memory-mark explicit_reject mem_a42d805d098b76d50a4a3376057ef55f --yes (after-cross-erase) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Eidnara Memory: Applied |
| block of a new session (after-shared-erase) | A | own 8 [A1 A2 A3 A4 A8 A9 A10 A11] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 1205 bytes |
| block of a new session (after-shared-erase) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 1187 bytes |
| store read of the route, all rows (after-shared-erase) | B | own 8 [B1 B2 B3 B4 B6 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 11 memory rows, 9 visible |
| store read of the route, visible rows (after-shared-erase) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 |  |
| /eidnara-memory-mark explicit_reject mem_374581abd8496b525b5fed490e78094f (after-shared-erase) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Nothing was written. To apply it, run: |
| /eidnara-memory-mark explicit_reject mem_374581abd8496b525b5fed490e78094f --yes (after-shared-erase) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | Eidnara Memory: Applied |
| block of a new session (after-nameless-erase) | A | own 8 [A1 A2 A3 A4 A8 A9 A10 A11] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 1098 bytes |
| block of a new session (after-nameless-erase) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 0 | 1080 bytes |
| block of a new session (after-nameless-erase) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 0 bytes |
| store read of the route, all rows (after-nameless-erase) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 1 memory rows, 0 visible |
| store read of the route, visible rows (after-nameless-erase) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| erase_targets |  | {"at":"2026-12-28T07:32:37.526Z","kind":"erase_targets","theirs":"mem_d49647b03c8d8cd57f992b8ac117061d","shared":"mem_a42d805d098b76d50a4a3376057ef55f","nameless":"mem_374581abd8496b525b5fed490e78094f"} | |
| capture queue counts (before-hold) | A | {"completed":52,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (before-hold) | B | {"completed":52,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (before-hold) | N | {"completed":26,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (own-text-held) | A | {"completed":52,"failed":2,"pending":2,"prepared":0,"state":"available"} | |
| capture queue counts (other-text-held) | B | {"completed":52,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (other-text-held) | N | {"completed":26,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| /eidnara-status  (after-nameless-erase) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | - Daemon applied (session.status): not adopted yet; the session's first committed pass adopts it |
| capture queue counts (own-text-held-after-other-asked) | A | {"completed":52,"failed":2,"pending":2,"prepared":0,"state":"available"} | |
| block of a new session (name-removed) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 0 bytes |
| /eidnara-memory-mark list (name-removed) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| /eidnara-status  (name-removed) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | - Daemon applied (session.status): Eidnara folds |
| store read of the route, all rows (name-removed) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 1 memory rows, 0 visible |
| store read of the route, visible rows (name-removed) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| capture queue counts (name-removed) | A | {"completed":26,"failed":0,"pending":2,"prepared":0,"state":"available"} | |
| block of a new session (name-changed) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 0 bytes |
| /eidnara-memory-mark list (name-changed) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| /eidnara-status  (name-changed) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | - Daemon applied (session.status): Eidnara folds |
| store read of the route, all rows (name-changed) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 1 memory rows, 0 visible |
| store read of the route, visible rows (name-changed) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| capture queue counts (name-changed) | A | {"completed":0,"failed":0,"pending":2,"prepared":0,"state":"available"} | |
| block of a new session (name-restored) | A | own 8 [A1 A2 A3 A4 A8 A9 A10 A11] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 1098 bytes |
| /eidnara-memory-mark list (name-restored) | A | own 3 [A9 A10 A11] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 10 memories of /data/tsw/tmp/h182.vuqc/t/r4-proto-pb-oc/work, page 1 of 4. |
| /eidnara-status  (name-restored) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | - Daemon applied (session.status): Eidnara folds |
| store read of the route, all rows (name-restored) | A | own 9 [A1 A2 A3 A4 A6 A8 A9 A10 A11] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 10 memory rows, 8 visible |
| store read of the route, visible rows (name-restored) | A | own 8 [A1 A2 A3 A4 A8 A9 A10 A11] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| capture queue counts (name-restored) | A | {"completed":52,"failed":2,"pending":4,"prepared":0,"state":"available"} | |
| block of a new session (after-restart) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 0 | 1080 bytes |
| block of a new session (after-restart) | A | own 8 [A1 A2 A3 A4 A8 A9 A10 A11] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 1098 bytes |
| block of a new session (after-restart) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 0 bytes |
| block of a new session (after-restart-second-session) | A | own 8 [A1 A2 A3 A4 A8 A9 A10 A11] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 1098 bytes |

| extractor request (messages of) | offered existing memories | answered |
|---|---|---|
| N:  N1 | 0 offered: A [] B [] shared 0 nameless 0; can_replace 0 | 1 memories, replaces 0, duplicate_of 0 |
| A: A1 A2 | 1 offered: A [] B [] shared 0 nameless 1; can_replace 0 | 2 memories, replaces 0, duplicate_of 0 |
| A: A3 A4 | 3 offered: A [A1 A2] B [] shared 0 nameless 1; can_replace 2 | 2 memories, replaces 0, duplicate_of 0 |
| B: B1 B2 | 1 offered: A [] B [] shared 0 nameless 1; can_replace 0 | 2 memories, replaces 0, duplicate_of 0 |
| B: B3 B4 | 3 offered: A [] B [B1 B2] shared 0 nameless 1; can_replace 2 | 2 memories, replaces 0, duplicate_of 0 |
| A: A6 shared | 5 offered: A [A1 A2 A3 A4] B [] shared 0 nameless 1; can_replace 4 | 2 memories, replaces 0, duplicate_of 0 |
| A: A7 | 7 offered: A [A1 A2 A3 A4 A6] B [] shared 1 nameless 1; can_replace 6 | 1 memories, replaces 0, duplicate_of 0 |
| B: B6 shared | 5 offered: A [] B [B1 B2 B3 B4] shared 0 nameless 1; can_replace 4 | 2 memories, replaces 0, duplicate_of 0 |
| B: B7 | 7 offered: A [] B [B1 B2 B3 B4 B6] shared 1 nameless 1; can_replace 6 | 1 memories, replaces 0, duplicate_of 0 |
| A: A8 A9 | 7 offered: A [A1 A2 A3 A4 A6] B [] shared 1 nameless 1; can_replace 6 | 2 memories, replaces 0, duplicate_of 0 |
| A: A10 | 9 offered: A [A1 A2 A3 A4 A6 A8 A9] B [] shared 1 nameless 1; can_replace 8 | 1 memories, replaces 0, duplicate_of 0 |
| B: B8 B9 | 7 offered: A [] B [B1 B2 B3 B4 B6] shared 1 nameless 1; can_replace 6 | 2 memories, replaces 0, duplicate_of 0 |
| B: B10 | 9 offered: A [] B [B1 B2 B3 B4 B6 B8 B9] shared 1 nameless 1; can_replace 8 | 1 memories, replaces 0, duplicate_of 0 |
| A: A11 | 11 offered: A [A1 A2 A3 A4 A6 A8 A9 A10] B [] shared 1 nameless 1; can_replace 9 | 1 memories, replaces 0, duplicate_of 0 |

| log | rules in it | bytes |
|---|---|---|
| host.log | A [] B [] shared 0 nameless 0 | 7030 |
| pi-log-A.txt | A [] B [] shared 0 nameless 0 | 0 |
| pi-log-B.txt | A [] B [] shared 0 nameless 0 | 0 |
| pi-log-N.txt | A [] B [] shared 0 nameless 0 | 0 |
| opencode-stderr-A.txt | A [] B [] shared 0 nameless 0 | 120 |
| opencode-stderr-B.txt | A [] B [] shared 0 nameless 0 | 120 |
| opencode-stderr-N.txt | A [] B [] shared 0 nameless 0 | 120 |
