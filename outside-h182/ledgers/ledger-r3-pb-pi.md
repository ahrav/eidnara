run: build pb, harness pi, named true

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
| /eidnara-memory-mark list (after-s1) | A | own 4 [A3 A4 A6 A7] · other 0 [] · other bytes 0 · shared 1 · nameless 0 | 8 memories of /data/tsw/tmp/h182.vuqc/t/r3-pb-pi/work, page 1 of 2. |
| /eidnara-memory-mark mark_stale mem_00244dddf695e83c27b4995ea7b45f1d --yes (after-s1) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Applied |
| /eidnara-memory-mark explicit_reject mem_486989b040c895378fcd7be246f271ad --yes (after-s1) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Applied |
| marks | A | {"at":"2026-12-28T07:18:31.588Z","kind":"marks","person":"A","stale":"mem_00244dddf695e83c27b4995ea7b45f1d","erased":"mem_486989b040c895378fcd7be246f271ad"} | |
| store read of the route, all rows (before-marks) | B | own 6 [B1 B2 B3 B4 B6 B7] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 8 memory rows, 8 visible |
| store read of the route, visible rows (before-marks) | B | own 6 [B1 B2 B3 B4 B6 B7] · other 0 [] · other bytes 0 · shared 1 · nameless 1 |  |
| /eidnara-memory-mark list (after-s1) | B | own 4 [B3 B4 B6 B7] · other 0 [] · other bytes 0 · shared 1 · nameless 0 | 8 memories of /data/tsw/tmp/h182.vuqc/t/r3-pb-pi/work, page 1 of 2. |
| /eidnara-memory-mark mark_stale mem_b087a4d3926140a05efb1aee2a82cb60 --yes (after-s1) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Applied |
| /eidnara-memory-mark explicit_reject mem_d85603a2efa5a28f707f44c370372095 --yes (after-s1) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Applied |
| marks | B | {"at":"2026-12-28T07:18:33.133Z","kind":"marks","person":"B","stale":"mem_b087a4d3926140a05efb1aee2a82cb60","erased":"mem_d85603a2efa5a28f707f44c370372095"} | |
| capture queue counts (A.s3) | A | {"completed":22,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (B.s3) | B | {"completed":22,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| store read of the route, all rows (final-own) | A | own 8 [A1 A2 A3 A4 A6 A8 A9 A10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 10 memory rows, 9 visible |
| store read of the route, visible rows (final-own) | A | own 7 [A1 A2 A3 A4 A8 A9 A10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 |  |
| store read of the route, all rows (final-own) | B | own 8 [B1 B2 B3 B4 B6 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 10 memory rows, 9 visible |
| store read of the route, visible rows (final-own) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 |  |
| block of a new session (final) | A | own 7 [A1 A2 A3 A4 A8 A9 A10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 1186 bytes |
| capture queue counts (final) | A | {"completed":22,"failed":0,"pending":2,"prepared":0,"state":"available"} | |
| store read of the route, all rows (final) | A | own 8 [A1 A2 A3 A4 A6 A8 A9 A10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 10 memory rows, 9 visible |
| store read of the route, visible rows (final) | A | own 7 [A1 A2 A3 A4 A8 A9 A10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 |  |
| tool eidnara_search {"query":"Zorblat"} (final-search) | A | own 6 [A1 A2 A3 A4 A9 A10] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 3385 bytes |
| tool eidnara_search {"query":"Dravik timeout"} (final-search) | A | own 1 [A8] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 937 bytes |
| tool eidnara_search {"query":"Quuxfold suite"} (final-search) | A | own 0 [] · other 0 [] · other bytes 0 · shared 2 · nameless 0 | 922 bytes |
| tool eidnara_search {"query":"Plimth snapshots bucket"} (final-search) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 445 bytes |
| tool eidnara_search {"query":"Ostrel toolchain"} (final-search) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 918 bytes |
| tool eidnara_search {"query":"mem_d768841908ff1936b1da4890ff2d720d mem_a3747dcda (final-search-ids) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 717 bytes |
| tool eidnara_memory {"action":"get","objectIds":["mem_d768841908ff1936b1da4890ff (final-get) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 1040 bytes |
| /eidnara-memory-mark list (final) | A | own 4 [A4 A8 A9 A10] · other 0 [] · other bytes 0 · shared 1 · nameless 0 | 10 memories of /data/tsw/tmp/h182.vuqc/t/r3-pb-pi/work, page 1 of 2. |
| /eidnara-memory-mark list 2 (final) | A | own 4 [A1 A2 A3 A6] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 10 memories of /data/tsw/tmp/h182.vuqc/t/r3-pb-pi/work, page 2 of 2. |
| /eidnara-memory-mark list Zorblat (final) | A | own 5 [A2 A3 A4 A9 A10] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 6 of 10 memories of /data/tsw/tmp/h182.vuqc/t/r3-pb-pi/work with "zorblat". The first 5 are listed; add a word to narrow them. |
| /eidnara-status  (final) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| block of a new session (final) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 1187 bytes |
| capture queue counts (final) | B | {"completed":22,"failed":0,"pending":2,"prepared":0,"state":"available"} | |
| store read of the route, all rows (final) | B | own 8 [B1 B2 B3 B4 B6 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 10 memory rows, 9 visible |
| store read of the route, visible rows (final) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 |  |
| tool eidnara_search {"query":"Zorblat"} (final-search) | B | own 6 [B1 B2 B3 B8 B9 B10] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 3427 bytes |
| tool eidnara_search {"query":"Dravik timeout"} (final-search) | B | own 1 [B4] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 897 bytes |
| tool eidnara_search {"query":"Quuxfold suite"} (final-search) | B | own 0 [] · other 0 [] · other bytes 0 · shared 2 · nameless 0 | 922 bytes |
| tool eidnara_search {"query":"Plimth snapshots bucket"} (final-search) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 445 bytes |
| tool eidnara_search {"query":"Ostrel toolchain"} (final-search) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 918 bytes |
| tool eidnara_search {"query":"mem_9162c35c617356527bee6cd476b150bf mem_bb4f72e34 (final-search-ids) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 717 bytes |
| tool eidnara_memory {"action":"get","objectIds":["mem_9162c35c617356527bee6cd476 (final-get) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 1040 bytes |
| /eidnara-memory-mark list (final) | B | own 3 [B4 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 0 | 10 memories of /data/tsw/tmp/h182.vuqc/t/r3-pb-pi/work, page 1 of 2. |
| /eidnara-memory-mark list 2 (final) | B | own 4 [B1 B2 B3 B6] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 10 memories of /data/tsw/tmp/h182.vuqc/t/r3-pb-pi/work, page 2 of 2. |
| /eidnara-memory-mark list Zorblat (final) | B | own 4 [B2 B3 B9 B10] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 6 of 10 memories of /data/tsw/tmp/h182.vuqc/t/r3-pb-pi/work with "zorblat". The first 5 are listed; add a word to narrow them. |
| /eidnara-status  (final) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| block of a new session (final) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 333 bytes |
| capture queue counts (final) | N | {"completed":2,"failed":0,"pending":2,"prepared":0,"state":"available"} | |
| store read of the route, all rows (final) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 1 memory rows, 1 visible |
| store read of the route, visible rows (final) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 |  |
| tool eidnara_search {"query":"Zorblat"} (final-search) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 428 bytes |
| tool eidnara_search {"query":"Dravik timeout"} (final-search) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 435 bytes |
| tool eidnara_search {"query":"Quuxfold suite"} (final-search) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 436 bytes |
| tool eidnara_search {"query":"Plimth snapshots bucket"} (final-search) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 445 bytes |
| tool eidnara_search {"query":"Ostrel toolchain"} (final-search) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 918 bytes |
| tool eidnara_search {"query":"mem_9162c35c617356527bee6cd476b150bf mem_bb4f72e34 (final-search-ids) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 717 bytes |
| tool eidnara_memory {"action":"get","objectIds":["mem_9162c35c617356527bee6cd476 (final-get) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 2 | 1393 bytes |
| /eidnara-memory-mark list (final) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 |  |
| /eidnara-memory-mark list 2 (final) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 |  |
| /eidnara-memory-mark list Zorblat (final) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | No memory of /data/tsw/tmp/h182.vuqc/t/r3-pb-pi/work has "zorblat". A rejected memory is not listed. |
| /eidnara-status  (final) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| gateway Find and Read, versions [1] | A(gateway alice) | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 4 | bind {"request_id":"b-1","version":1,"handle":"51017883a4c8a4360faa89cc71cc4293a8b0dd2003114318b3bff862bcea30ce","capabilities":[{"source":"memor {"event":"answered","request_id":"b-1","outcome":"bound","duration_us":6141,"wait_us":443} {"event":"answered","request_ |
| gateway Find and Read, versions [2] | A(gateway alice) | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | bind {"request_id":"b-1","refusal":"unsupported_version","versions":[1]} {"event":"answered","request_id":"b-1","outcome":"unsupported_version","duration_us":93,"wait_us":405} {"event":"input_e |
| gateway Find and Read, versions [1] | B(gateway bob) | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 4 | bind {"request_id":"b-1","version":1,"handle":"2b63bfdcb752d3996307906897192fe2f8151eaa2287e4fe64fb10b6803744f1","capabilities":[{"source":"memor {"event":"answered","request_id":"b-1","outcome":"bound","duration_us":5797,"wait_us":439} {"event":"answered","request_ |
| gateway Find and Read, versions [2] | B(gateway bob) | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | bind {"request_id":"b-1","refusal":"unsupported_version","versions":[1]} {"event":"answered","request_id":"b-1","outcome":"unsupported_version","duration_us":89,"wait_us":490} {"event":"input_e |
| gateway Find and Read, versions [1] | N(gateway nobody) | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 4 | bind {"request_id":"b-1","version":1,"handle":"86c2ccb91e8c0062b20624fa2d95ad588eafe5da736ec1529dc20534d101f20b","capabilities":[{"source":"memor {"event":"answered","request_id":"b-1","outcome":"bound","duration_us":5861,"wait_us":463} {"event":"answered","request_ |
| gateway Find and Read, versions [2] | N(gateway nobody) | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | bind {"request_id":"b-1","refusal":"unsupported_version","versions":[1]} {"event":"answered","request_id":"b-1","outcome":"unsupported_version","duration_us":86,"wait_us":413} {"event":"input_e |
| tool eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Dep (agent-write) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 200 bytes |
| block of a new session (after-agent-write) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 1187 bytes |
| tool eidnara_search {"query":"Wexley service"} (after-agent-write-search) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 587 bytes |
| /eidnara-memory-mark list Wexley (after-agent-write) | B | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 1 of 11 memories of /data/tsw/tmp/h182.vuqc/t/r3-pb-pi/work with "wexley". |
| block of a new session (after-agent-write) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 333 bytes |
| tool eidnara_search {"query":"Wexley service"} (after-agent-write-search) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 587 bytes |
| /eidnara-memory-mark list Wexley (after-agent-write) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 1 of 2 memories of /data/tsw/tmp/h182.vuqc/t/r3-pb-pi/work with "wexley". |
| tool eidnara_memory {"action":"archive","objectId":"mem_a3747dcdab29b5f7e70440f1 (agent-archive-other) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 122 bytes |
| capture wait FAILED (A.s4) | A | Error: capture of A.s4 did not happen within 150000ms ate_clone=0.0 ingress_meta=0.0 user_hint=0.0 planning=0.3 state_evolution=0.3 finalize=7.9 tag_overlay=0.2 unit_mint=0.0 temporal=0.0 terse_text_c | |
| capture queue counts (A.s4) | A | {"completed":42,"failed":2,"pending":2,"prepared":0,"state":"available"} | |
| block of a new session (after-correction-of-nameless) | A | own 8 [A1 A2 A3 A4 A8 A9 A10 A11] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 1315 bytes |
| store read of the route, all rows (after-correction-of-nameless) | A | own 9 [A1 A2 A3 A4 A6 A8 A9 A10 A11] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 12 memory rows, 10 visible |
| store read of the route, visible rows (after-correction-of-nameless) | A | own 8 [A1 A2 A3 A4 A8 A9 A10 A11] · other 0 [] · other bytes 0 · shared 1 · nameless 1 |  |
| block of a new session (after-correction-of-nameless) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 1187 bytes |
| store read of the route, all rows (after-correction-of-nameless) | B | own 8 [B1 B2 B3 B4 B6 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 11 memory rows, 9 visible |
| store read of the route, visible rows (after-correction-of-nameless) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 |  |
| block of a new session (after-correction-of-nameless) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 333 bytes |
| store read of the route, all rows (after-correction-of-nameless) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 2 memory rows, 1 visible |
| store read of the route, visible rows (after-correction-of-nameless) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 1 |  |
| /eidnara-memory-mark explicit_reject mem_a3747dcdab29b5f7e70440f10dbe29b8 --yes (after-correction-of-nameless) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Preview Refused |
| block of a new session (after-cross-erase) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 1187 bytes |
| store read of the route, all rows (after-cross-erase) | B | own 8 [B1 B2 B3 B4 B6 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 11 memory rows, 9 visible |
| store read of the route, visible rows (after-cross-erase) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 |  |
| /eidnara-memory-mark explicit_reject mem_c074824661af485a211651d769def2ae --yes (after-cross-erase) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Applied |
| block of a new session (after-shared-erase) | A | own 8 [A1 A2 A3 A4 A8 A9 A10 A11] · other 0 [] · other bytes 0 · shared 0 · nameless 1 | 1205 bytes |
| block of a new session (after-shared-erase) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 1187 bytes |
| store read of the route, all rows (after-shared-erase) | B | own 8 [B1 B2 B3 B4 B6 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 | 11 memory rows, 9 visible |
| store read of the route, visible rows (after-shared-erase) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 1 |  |
| dialog of Pi (after-shared-erase) | A | Apply explicit_reject to mem_84dfde452e3942f4e608a0c31d055b14 :: explicit_reject on mem_84dfde452e3942f4e608a0c31d055b14 changes what is served (active -> rejected): - auto_inject: visible -> hidden - auto_search: visible -> hidden - explicit_search: visible -> hidden | declined |
| /eidnara-memory-mark explicit_reject mem_84dfde452e3942f4e608a0c31d055b14 (after-shared-erase) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Not Applied |
| /eidnara-memory-mark explicit_reject mem_84dfde452e3942f4e608a0c31d055b14 --yes (after-shared-erase) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | ## Eidnara Memory: Applied |
| block of a new session (after-nameless-erase) | A | own 8 [A1 A2 A3 A4 A8 A9 A10 A11] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 1098 bytes |
| block of a new session (after-nameless-erase) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 0 | 1080 bytes |
| block of a new session (after-nameless-erase) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 0 bytes |
| store read of the route, all rows (after-nameless-erase) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 1 memory rows, 0 visible |
| store read of the route, visible rows (after-nameless-erase) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| erase_targets |  | {"at":"2026-12-28T07:22:04.240Z","kind":"erase_targets","theirs":"mem_a3747dcdab29b5f7e70440f10dbe29b8","shared":"mem_c074824661af485a211651d769def2ae","nameless":"mem_84dfde452e3942f4e608a0c31d055b14"} | |
| capture queue counts (before-hold) | A | {"completed":50,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (before-hold) | B | {"completed":50,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (before-hold) | N | {"completed":26,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (own-text-held) | A | {"completed":50,"failed":2,"pending":2,"prepared":0,"state":"available"} | |
| capture queue counts (other-text-held) | B | {"completed":50,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (other-text-held) | N | {"completed":26,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| capture queue counts (own-text-held-after-other-asked) | A | {"completed":50,"failed":2,"pending":2,"prepared":0,"state":"available"} | |
| block of a new session (name-removed) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 0 bytes |
| /eidnara-memory-mark list (name-removed) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| store read of the route, all rows (name-removed) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 1 memory rows, 0 visible |
| store read of the route, visible rows (name-removed) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| capture queue counts (name-removed) | A | {"completed":28,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| block of a new session (name-changed) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 0 bytes |
| /eidnara-memory-mark list (name-changed) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| store read of the route, all rows (name-changed) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 1 memory rows, 0 visible |
| store read of the route, visible rows (name-changed) | A | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| capture queue counts (name-changed) | A | {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| block of a new session (name-restored) | A | own 8 [A1 A2 A3 A4 A8 A9 A10 A11] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 1098 bytes |
| /eidnara-memory-mark list (name-restored) | A | own 5 [A4 A8 A9 A10 A11] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 10 memories of /data/tsw/tmp/h182.vuqc/t/r3-pb-pi/work, page 1 of 2. |
| store read of the route, all rows (name-restored) | A | own 9 [A1 A2 A3 A4 A6 A8 A9 A10 A11] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 10 memory rows, 8 visible |
| store read of the route, visible rows (name-restored) | A | own 8 [A1 A2 A3 A4 A8 A9 A10 A11] · other 0 [] · other bytes 0 · shared 0 · nameless 0 |  |
| capture queue counts (name-restored) | A | {"completed":54,"failed":0,"pending":0,"prepared":0,"state":"available"} | |
| block of a new session (after-restart) | B | own 7 [B1 B2 B3 B4 B8 B9 B10] · other 0 [] · other bytes 0 · shared 1 · nameless 0 | 1080 bytes |
| block of a new session (after-restart) | A | own 8 [A1 A2 A3 A4 A8 A9 A10 A11] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 1098 bytes |
| block of a new session (after-restart) | N | own 0 [] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 0 bytes |
| block of a new session (after-restart-second-session) | A | own 8 [A1 A2 A3 A4 A8 A9 A10 A11] · other 0 [] · other bytes 0 · shared 0 · nameless 0 | 1098 bytes |

| extractor request (messages of) | offered existing memories | answered |
|---|---|---|
| N:  N1 | 0 offered: A [] B [] shared 0 nameless 0; can_replace 0 | 1 memories, replaces 0, duplicate_of 0 |
| A: A1 | 1 offered: A [] B [] shared 0 nameless 1; can_replace 0 | 1 memories, replaces 0, duplicate_of 0 |
| A: A2 | 2 offered: A [A1] B [] shared 0 nameless 1; can_replace 1 | 1 memories, replaces 0, duplicate_of 0 |
| A: A3 | 3 offered: A [A1 A2] B [] shared 0 nameless 1; can_replace 2 | 1 memories, replaces 0, duplicate_of 0 |
| A: A4 | 4 offered: A [A1 A2 A3] B [] shared 0 nameless 1; can_replace 3 | 1 memories, replaces 0, duplicate_of 0 |
| B: B1 | 1 offered: A [] B [] shared 0 nameless 1; can_replace 0 | 1 memories, replaces 0, duplicate_of 0 |
| B: B2 | 2 offered: A [] B [B1] shared 0 nameless 1; can_replace 1 | 1 memories, replaces 0, duplicate_of 0 |
| B: B3 B4 | 3 offered: A [] B [B1 B2] shared 0 nameless 1; can_replace 2 | 2 memories, replaces 0, duplicate_of 0 |
| A-or-B(shared):  shared | 5 offered: A [A1 A2 A3 A4] B [] shared 0 nameless 1; can_replace 4 | 1 memories, replaces 0, duplicate_of 0 |
| A: A6 | 6 offered: A [A1 A2 A3 A4] B [] shared 1 nameless 1; can_replace 5 | 1 memories, replaces 0, duplicate_of 0 |
| A: A7 | 7 offered: A [A1 A2 A3 A4 A6] B [] shared 1 nameless 1; can_replace 6 | 1 memories, replaces 0, duplicate_of 0 |
| A-or-B(shared):  shared | 5 offered: A [] B [B1 B2 B3 B4] shared 0 nameless 1; can_replace 4 | 1 memories, replaces 0, duplicate_of 0 |
| B: B6 | 6 offered: A [] B [B1 B2 B3 B4] shared 1 nameless 1; can_replace 5 | 1 memories, replaces 0, duplicate_of 0 |
| B: B7 | 7 offered: A [] B [B1 B2 B3 B4 B6] shared 1 nameless 1; can_replace 6 | 1 memories, replaces 0, duplicate_of 0 |
| A: A8 | 7 offered: A [A1 A2 A3 A4 A6] B [] shared 1 nameless 1; can_replace 6 | 1 memories, replaces 0, duplicate_of 0 |
| A: A9 | 8 offered: A [A1 A2 A3 A4 A6 A8] B [] shared 1 nameless 1; can_replace 7 | 1 memories, replaces 0, duplicate_of 0 |
| A: A10 | 9 offered: A [A1 A2 A3 A4 A6 A8 A9] B [] shared 1 nameless 1; can_replace 8 | 1 memories, replaces 0, duplicate_of 0 |
| B: B8 | 7 offered: A [] B [B1 B2 B3 B4 B6] shared 1 nameless 1; can_replace 6 | 1 memories, replaces 0, duplicate_of 0 |
| B: B9 B10 | 8 offered: A [] B [B1 B2 B3 B4 B6 B8] shared 1 nameless 1; can_replace 7 | 2 memories, replaces 0, duplicate_of 0 |
| A: A11 | 11 offered: A [A1 A2 A3 A4 A6 A8 A9 A10] B [] shared 1 nameless 1; can_replace 9 | 1 memories, replaces 0, duplicate_of 0 |

| log | rules in it | bytes |
|---|---|---|
| host.log | A [] B [] shared 0 nameless 0 | 7157 |
| pi-log-A.txt | A [] B [] shared 0 nameless 0 | 132453 |
| pi-log-B.txt | A [] B [] shared 0 nameless 0 | 111281 |
| pi-log-N.txt | A [] B [] shared 0 nameless 0 | 70572 |
