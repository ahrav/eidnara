
## OpenCode: against control-a________-o

### budget-500_______-o: status 0
- behind the turns of history, not in the report: fresh 7 product calls (31634 tokens in), 7 requests (368658 bytes); aged 49 product calls (422766 tokens in), 77 requests (7770199 bytes)
- lines of the report that differ: 7 of 105 as written, 3 with the varying figures masked
  - opencode, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 3237587 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 3238577 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, aged / tokens: `lower_bound false, tokens_in 157316, tokens_out 507` (control: `lower_bound false, tokens_in 157406, tokens_out 507`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 67929, tokens_out 2460` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### capture-off______-o: status 1; opencode-fresh-eidnara: Eidnara stored no memory; opencode-aged-eidnara: Eidnara stored no memory
- behind the turns of history, not in the report: fresh 0 product calls (0 tokens in), 7 requests (367148 bytes); aged 4 product calls (147642 tokens in), 77 requests (7711411 bytes)
- lines of the report that differ: 20 of 105 as written, 18 with the varying figures masked
  - opencode, fresh, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - opencode, fresh, eidnara / scripted work turns: `- scripted work turns: 7 calls, about 152978 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 7 calls, about 153608 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, aged, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - opencode, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 3213090 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 3238577 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, fresh / correctness: `3/5` (control: `5/5`)
  - opencode, fresh / index_upkeep: `index (processor_ms 1140, product_calls 0, store (file 897024, shm 65536, wal 3699824))` (control: `index (processor_ms 1210, product_calls 5, store (file 1773568, shm 65536, wal 6184184))`)
  - opencode, fresh / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - opencode, fresh / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - opencode, fresh / tokens: `lower_bound false, tokens_in 110327, tokens_out 421` (control: `lower_bound false, tokens_in 111897, tokens_out 419`)
  - opencode, fresh / upkeep_tokens: `lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 27078, tokens_out 655`)
  - opencode, aged / correctness: `3/5` (control: `5/5`)
  - opencode, aged / index_upkeep: `index (processor_ms 4460, product_calls 2, store (file 2711552, shm 65536, wal 4321944))` (control: `index (processor_ms 5120, product_calls 6, store (file 3022848, shm 65536, wal 8363664))`)
  - opencode, aged / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - opencode, aged / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - opencode, aged / tokens: `lower_bound false, tokens_in 185820, tokens_out 509` (control: `lower_bound false, tokens_in 157406, tokens_out 507`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 79422, tokens_out 3610` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)
  - opencode, fresh, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)
  - opencode, aged, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)

### changes-on_______-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 47 product calls (422402 tokens in), 77 requests (7772575 bytes)
- lines of the report that differ: 9 of 105 as written, 5 with the varying figures masked
  - opencode, fresh / calls: `model_calls 15, tool_calls 0` (control: `model_calls 5, tool_calls 0`)
  - opencode, fresh / tokens: `lower_bound false, tokens_in 126861, tokens_out 1299` (control: `lower_bound false, tokens_in 111897, tokens_out 419`)
  - opencode, aged / calls: `model_calls 16, tool_calls 0` (control: `model_calls 6, tool_calls 0`)
  - opencode, aged / tokens: `lower_bound false, tokens_in 172748, tokens_out 1387` (control: `lower_bound false, tokens_in 157406, tokens_out 507`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 67339, tokens_out 2460` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### contradiction-on_-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (373404 bytes); aged 47 product calls (416783 tokens in), 77 requests (7824781 bytes)
- lines of the report that differ: 9 of 105 as written, 5 with the varying figures masked
  - opencode, fresh, eidnara / scripted work turns: `- scripted work turns: 7 calls, about 155586 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 7 calls, about 153608 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 3260331 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 3238577 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, fresh / tokens: `lower_bound false, tokens_in 113311, tokens_out 419` (control: `lower_bound false, tokens_in 111897, tokens_out 419`)
  - opencode, aged / tokens: `lower_bound false, tokens_in 158818, tokens_out 507` (control: `lower_bound false, tokens_in 157406, tokens_out 507`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 68616, tokens_out 2460` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### control-a________-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 47 product calls (418871 tokens in), 77 requests (7772575 bytes)
- lines of the report that differ: 0 of 105 as written, 0 with the varying figures masked

### control-b________-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 47 product calls (421509 tokens in), 77 requests (7772575 bytes)
- lines of the report that differ: 5 of 105 as written, 1 with the varying figures masked
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 67014, tokens_out 2460` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### control-nowait___-o: status 0
- behind the turns of history, not in the report: fresh 3 product calls (15189 tokens in), 7 requests (368658 bytes); aged 45 product calls (410176 tokens in), 77 requests (7772575 bytes)
- lines of the report that differ: 6 of 105 as written, 3 with the varying figures masked
  - opencode, fresh / index_upkeep: `index (processor_ms 1230, product_calls 6, store (file 1777664, shm 65536, wal 6035864))` (control: `index (processor_ms 1210, product_calls 5, store (file 1773568, shm 65536, wal 6184184))`)
  - opencode, fresh / upkeep_tokens: `lower_bound false, tokens_in 32295, tokens_out 1012` (control: `lower_bound false, tokens_in 27078, tokens_out 655`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 68246, tokens_out 2460` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### enabled-off______-o: status 1; opencode-fresh-eidnara: Eidnara stored no memory; opencode-aged-eidnara: Eidnara stored no memory
- behind the turns of history, not in the report: fresh 0 product calls (0 tokens in), 7 requests (229567 bytes); aged 0 product calls (0 tokens in), 77 requests (6966524 bytes)
- lines of the report that differ: 21 of 105 as written, 19 with the varying figures masked
  - What the run was / permissions: `- permissions: digest 5d13f2ef1acf3441d5bbac94ed9c8525f2a14098feca92d694c50fc6a32628e4, value principal the user that runs the driver, sandbox off, tools (opencode (eidnara (bash), (edit), (glob), (grep), (question), (read), (skill), (task)...` (control: `- permissions: digest ac17f376896d4043d2ac1884121bb798a6e3a1970fa90f369d8463d0cc62e1f2, value principal the user that runs the driver, sandbox off, tools (opencode (eidnara (bash), (edit), (eidnara_memory), (eidnara_note), (eidnara_reduce),...`)
  - opencode, fresh, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - opencode, fresh, eidnara / scripted work turns: `- scripted work turns: 7 calls, about 95654 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 7 calls, about 153608 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, aged, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - opencode, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 2902722 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 3238577 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, fresh / correctness: `3/5` (control: `5/5`)
  - opencode, fresh / index_upkeep: `index (processor_ms 930, product_calls 0, store (file 897024, shm 65536, wal 737544))` (control: `index (processor_ms 1210, product_calls 5, store (file 1773568, shm 65536, wal 6184184))`)
  - opencode, fresh / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - opencode, fresh / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - opencode, fresh / tokens: `lower_bound false, tokens_in 69311, tokens_out 421` (control: `lower_bound false, tokens_in 111897, tokens_out 419`)
  - opencode, fresh / upkeep_tokens: `lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 27078, tokens_out 655`)
  - opencode, aged / correctness: `3/5` (control: `5/5`)
  - opencode, aged / index_upkeep: `index (processor_ms 980, product_calls 0, store (file 897024, shm 65536, wal 737544))` (control: `index (processor_ms 5120, product_calls 6, store (file 3022848, shm 65536, wal 8363664))`)
  - opencode, aged / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - opencode, aged / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - opencode, aged / tokens: `lower_bound false, tokens_in 181887, tokens_out 509` (control: `lower_bound false, tokens_in 157406, tokens_out 507`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)
  - opencode, fresh, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)
  - opencode, aged, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)

### fold-off_________-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (338926 bytes); aged 42 product calls (229467 tokens in), 77 requests (8222817 bytes)
- lines of the report that differ: 10 of 105 as written, 7 with the varying figures masked
  - What the run was / permissions: `- permissions: digest 846afcd34a59fbd08bf4f1b73ece5b606e5e2d087431e1607c1872ab74f5f924, value principal the user that runs the driver, sandbox off, tools (opencode (eidnara (bash), (edit), (eidnara_memory), (eidnara_note), (eidnara_search),...` (control: `- permissions: digest ac17f376896d4043d2ac1884121bb798a6e3a1970fa90f369d8463d0cc62e1f2, value principal the user that runs the driver, sandbox off, tools (opencode (eidnara (bash), (edit), (eidnara_memory), (eidnara_note), (eidnara_reduce),...`)
  - opencode, fresh, eidnara / scripted work turns: `- scripted work turns: 7 calls, about 141220 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 7 calls, about 153608 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 3426179 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 3238577 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, fresh / tokens: `lower_bound false, tokens_in 102978, tokens_out 419` (control: `lower_bound false, tokens_in 111897, tokens_out 419`)
  - opencode, aged / index_upkeep: `index (processor_ms 2550, product_calls 5, store (file 2064384, shm 65536, wal 6134744))` (control: `index (processor_ms 5120, product_calls 6, store (file 3022848, shm 65536, wal 8363664))`)
  - opencode, aged / tokens: `lower_bound false, tokens_in 216335, tokens_out 507` (control: `lower_bound false, tokens_in 157406, tokens_out 507`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 27841, tokens_out 655` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### four-means_______-o: status 0
- behind the turns of history, not in the report: fresh 0 product calls (0 tokens in), 7 requests (229501 bytes); aged 0 product calls (0 tokens in), 77 requests (6959486 bytes)
- lines of the report that differ: 51 of 105 as written, 51 with the varying figures masked
  - What ran / opencode: `- opencode, harbor-day, fresh: run (none, keyed, eidnara, eidnara_off)` (control: `- opencode, harbor-day, fresh: run (eidnara)`)
  - What ran / opencode+: `- opencode, harbor-day, aged: run (none, keyed, eidnara, eidnara_off)` (control: `- opencode, harbor-day, aged: run (eidnara)`)
  - The scores / **How to read the scores.** `latency` is the tim: `**How to read the scores.** `latency` is the time of a task in milliseconds, without the product's work behind the turn; with fewer than 20 tasks its p95 is the slowest one. `calls` and `tokens` are the harness's own, for the tasks alone, a...` (control: `**How to read the scores.** `latency` is the time of a task in milliseconds, without the product's work behind the turn; with fewer than 20 tasks its p95 is the slowest one. `calls` and `tokens` are the harness's own, for the tasks alone, a...`)
  - opencode, fresh / means: `none | keyed | eidnara | eidnara_off` (control: `eidnara`)
  - opencode, fresh / ---: `| --- | --- | --- | --- | ---` (control: `| --- | ---`)
  - opencode, fresh / calls: `model_calls 5, tool_calls 0 | model_calls 10, tool_calls 5 | model_calls 5, tool_calls 0 | model_calls 5, tool_calls 0` (control: `model_calls 5, tool_calls 0`)
  - opencode, fresh / calls_missing_a_figure: `harness 0, product 0 | harness 0, product 0 | harness 0, product 0 | harness 0, product 0` (control: `harness 0, product 0`)
  - opencode, fresh / correctness: `3/5 | 5/5 | 5/5 | 3/5` (control: `5/5`)
  - opencode, fresh / duplicate_actions: `0 | 0 | 0 | 0` (control: `0`)
  - opencode, fresh / index_upkeep: `none | log (bytes 2266) | index (processor_ms 1280, product_calls 5, store (file 1773568, shm 65536, wal 6184184)) | index (processor_ms 1130, product_calls 0, store (file 897024, shm 65536, wal 3691584))` (control: `index (processor_ms 1210, product_calls 5, store (file 1773568, shm 65536, wal 6184184))`)
  - opencode, fresh / latency: `censored 0, n 5, percentiles (bound point, censored 0, n 5, p 50, value 54), (bound point, censored 0, n 5, p 95, value 73) | censored 0, n 5, percentiles (bound point, censored 0, n 5, p 50, value 104), (bound point, censored 0, n 5, p 95,...` (control: `censored 0, n 5, percentiles (bound point, censored 0, n 5, p 50, value 76), (bound point, censored 0, n 5, p 95, value 78)`)
  - opencode, fresh / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval...` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - opencode, fresh / missed_evidence: `2/4, unseen_inputs 0 | 0/4, unseen_inputs 0 | 0/4, unseen_inputs 0 | 2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - opencode, fresh / replaced_entered: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval...` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - opencode, fresh / stale_answers: `0/1 | 0/1 | 0/1 | 0/1` (control: `0/1`)
  - opencode, fresh / tokens: `lower_bound false, tokens_in 69297, tokens_out 421 | lower_bound false, tokens_in 146603, tokens_out 1183 | lower_bound false, tokens_in 111897, tokens_out 419 | lower_bound false, tokens_in 110344, tokens_out 421` (control: `lower_bound false, tokens_in 111897, tokens_out 419`)
  - opencode, fresh / upkeep_tokens: `none | lower_bound false, tokens_in 0, tokens_out 0 | lower_bound false, tokens_in 27078, tokens_out 655 | lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 27078, tokens_out 655`)
  - opencode, aged / means: `none | keyed | eidnara | eidnara_off` (control: `eidnara`)
  - opencode, aged / ---: `| --- | --- | --- | --- | ---` (control: `| --- | ---`)
  - opencode, aged / calls: `model_calls 6, tool_calls 0 | model_calls 11, tool_calls 5 | model_calls 6, tool_calls 0 | model_calls 6, tool_calls 0` (control: `model_calls 6, tool_calls 0`)
  - opencode, aged / calls_missing_a_figure: `harness 0, product 0 | harness 0, product 0 | harness 0, product 0 | harness 0, product 0` (control: `harness 0, product 0`)
  - opencode, aged / correctness: `3/5 | 5/5 | 5/5 | 3/5` (control: `5/5`)
  - opencode, aged / duplicate_actions: `0 | 0 | 0 | 0` (control: `0`)
  - opencode, aged / index_upkeep: `none | log (bytes 131726) | index (processor_ms 5020, product_calls 6, store (file 3022848, shm 65536, wal 8499624)) | index (processor_ms 4570, product_calls 1, store (file 2752512, shm 65536, wal 4342544))` (control: `index (processor_ms 5120, product_calls 6, store (file 3022848, shm 65536, wal 8363664))`)
  - opencode, aged / latency: `censored 0, n 5, percentiles (bound point, censored 0, n 5, p 50, value 71), (bound point, censored 0, n 5, p 95, value 1068) | censored 0, n 5, percentiles (bound point, censored 0, n 5, p 50, value 128), (bound point, censored 0, n 5, p 9...` (control: `censored 0, n 5, percentiles (bound point, censored 0, n 5, p 50, value 99), (bound point, censored 0, n 5, p 95, value 1262)`)
  - opencode, aged / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval...` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - opencode, aged / missed_evidence: `2/4, unseen_inputs 0 | 0/4, unseen_inputs 0 | 0/4, unseen_inputs 0 | 2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - opencode, aged / replaced_entered: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval...` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - opencode, aged / stale_answers: `0/2 | 0/2 | 0/2 | 0/2` (control: `0/2`)
  - opencode, aged / tokens: `lower_bound false, tokens_in 181709, tokens_out 509 | lower_bound false, tokens_in 368764, tokens_out 1273 | lower_bound false, tokens_in 157406, tokens_out 507 | lower_bound false, tokens_in 186012, tokens_out 509` (control: `lower_bound false, tokens_in 157406, tokens_out 507`)
  - opencode, aged / upkeep_tokens: `none | lower_bound false, tokens_in 0, tokens_out 0 | lower_bound false, tokens_in 69380, tokens_out 2460 | lower_bound false, tokens_in 39532, tokens_out 1822` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)
  - opencode, fresh, none / ran without the sandbox: `- ran without the sandbox: its arms could read each other's files` (control: `(no such line)`)
  - opencode, fresh, none / tasks: `- tasks: 5 answered, 0 not answered` (control: `(no such line)`)
  - opencode, fresh, none / scripted work turns: `- scripted work turns: 7 calls, about 95626 input tokens (an estimate from the requests' bytes), not priced` (control: `(no such line)`)
  - opencode, fresh, keyed / ran without the sandbox: `- ran without the sandbox: its arms could read each other's files` (control: `(no such line)`)
  - opencode, fresh, keyed / tasks: `- tasks: 5 answered, 0 not answered` (control: `(no such line)`)
  - opencode, fresh, keyed / scripted work turns: `- scripted work turns: 7 calls, about 98353 input tokens (an estimate from the requests' bytes), not priced` (control: `(no such line)`)
  - opencode, fresh, eidnara_off / ran without the sandbox: `- ran without the sandbox: its arms could read each other's files` (control: `(no such line)`)
  - opencode, fresh, eidnara_off / search route: `- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches` (control: `(no such line)`)
  - opencode, fresh, eidnara_off / tasks: `- tasks: 5 answered, 0 not answered` (control: `(no such line)`)
  - opencode, fresh, eidnara_off / scripted work turns: `- scripted work turns: 7 calls, about 153016 input tokens (an estimate from the requests' bytes), not priced` (control: `(no such line)`)
  - opencode, aged, none / ran without the sandbox: `- ran without the sandbox: its arms could read each other's files` (control: `(no such line)`)
  - opencode, aged, none / tasks: `- tasks: 5 answered, 0 not answered` (control: `(no such line)`)
  - opencode, aged, none / scripted work turns: `- scripted work turns: 77 calls, about 2899790 input tokens (an estimate from the requests' bytes), not priced` (control: `(no such line)`)
  - opencode, aged, keyed / ran without the sandbox: `- ran without the sandbox: its arms could read each other's files` (control: `(no such line)`)
  - opencode, aged, keyed / tasks: `- tasks: 5 answered, 0 not answered` (control: `(no such line)`)
  - opencode, aged, keyed / scripted work turns: `- scripted work turns: 77 calls, about 2930665 input tokens (an estimate from the requests' bytes), not priced` (control: `(no such line)`)
  - opencode, aged, eidnara_off / ran without the sandbox: `- ran without the sandbox: its arms could read each other's files` (control: `(no such line)`)
  - opencode, aged, eidnara_off / search route: `- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches` (control: `(no such line)`)
  - opencode, aged, eidnara_off / tasks: `- tasks: 5 answered, 0 not answered` (control: `(no such line)`)
  - opencode, aged, eidnara_off / scripted work turns: `- scripted work turns: 77 calls, about 3216631 input tokens (an estimate from the requests' bytes), not priced` (control: `(no such line)`)

### gaps-off_________-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 47 product calls (419636 tokens in), 77 requests (7772575 bytes)
- lines of the report that differ: 5 of 105 as written, 1 with the varying figures masked
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 67529, tokens_out 2460` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### guidance-off_____-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (303488 bytes); aged 46 product calls (379254 tokens in), 77 requests (7249777 bytes)
- lines of the report that differ: 9 of 105 as written, 6 with the varying figures masked
  - opencode, fresh, eidnara / scripted work turns: `- scripted work turns: 7 calls, about 126454 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 7 calls, about 153608 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 3020743 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 3238577 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, fresh / tokens: `lower_bound false, tokens_in 92501, tokens_out 419` (control: `lower_bound false, tokens_in 111897, tokens_out 419`)
  - opencode, aged / index_upkeep: `index (processor_ms 4500, product_calls 5, store (file 2883584, shm 65536, wal 8355424))` (control: `index (processor_ms 5120, product_calls 6, store (file 3022848, shm 65536, wal 8363664))`)
  - opencode, aged / tokens: `lower_bound false, tokens_in 168255, tokens_out 507` (control: `lower_bound false, tokens_in 157406, tokens_out 507`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 27841, tokens_out 655` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### hint-off_________-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 46 product calls (379328 tokens in), 77 requests (7724725 bytes)
- lines of the report that differ: 7 of 105 as written, 4 with the varying figures masked
  - opencode, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 3218640 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 3238577 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, aged / index_upkeep: `index (processor_ms 5380, product_calls 7, store (file 2887680, shm 65536, wal 8285384))` (control: `index (processor_ms 5120, product_calls 6, store (file 3022848, shm 65536, wal 8363664))`)
  - opencode, aged / tokens: `lower_bound false, tokens_in 185112, tokens_out 507` (control: `lower_bound false, tokens_in 157406, tokens_out 507`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 107414, tokens_out 4265` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### inject-off_______-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (367148 bytes); aged 46 product calls (381759 tokens in), 77 requests (7711411 bytes)
- lines of the report that differ: 16 of 105 as written, 13 with the varying figures masked
  - opencode, fresh, eidnara / scripted work turns: `- scripted work turns: 7 calls, about 152978 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 7 calls, about 153608 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 3213090 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 3238577 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, fresh / correctness: `3/5` (control: `5/5`)
  - opencode, fresh / lost: `capture 0, final_action 0, indeterminate 2, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - opencode, fresh / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - opencode, fresh / tokens: `lower_bound false, tokens_in 110327, tokens_out 421` (control: `lower_bound false, tokens_in 111897, tokens_out 419`)
  - opencode, fresh / upkeep_tokens: `lower_bound false, tokens_in 27080, tokens_out 655` (control: `lower_bound false, tokens_in 27078, tokens_out 655`)
  - opencode, aged / correctness: `3/5` (control: `5/5`)
  - opencode, aged / index_upkeep: `index (processor_ms 5090, product_calls 7, store (file 3006464, shm 65536, wal 8322464))` (control: `index (processor_ms 5120, product_calls 6, store (file 3022848, shm 65536, wal 8363664))`)
  - opencode, aged / lost: `capture 0, final_action 0, indeterminate 2, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - opencode, aged / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - opencode, aged / tokens: `lower_bound false, tokens_in 185820, tokens_out 509` (control: `lower_bound false, tokens_in 157406, tokens_out 507`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 107936, tokens_out 4265` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### keep-six_________-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 47 product calls (423335 tokens in), 77 requests (7772575 bytes)
- lines of the report that differ: 6 of 105 as written, 2 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 67641, tokens_out 2460` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### memory-off_______-o: status 1; opencode-fresh-eidnara: Eidnara stored no memory; opencode-aged-eidnara: Eidnara stored no memory
- behind the turns of history, not in the report: fresh 0 product calls (0 tokens in), 7 requests (367148 bytes); aged 4 product calls (148561 tokens in), 77 requests (7711411 bytes)
- lines of the report that differ: 20 of 105 as written, 18 with the varying figures masked
  - opencode, fresh, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - opencode, fresh, eidnara / scripted work turns: `- scripted work turns: 7 calls, about 152978 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 7 calls, about 153608 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, aged, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - opencode, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 3213090 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 3238577 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, fresh / correctness: `3/5` (control: `5/5`)
  - opencode, fresh / index_upkeep: `index (processor_ms 1080, product_calls 0, store (file 897024, shm 65536, wal 3691584))` (control: `index (processor_ms 1210, product_calls 5, store (file 1773568, shm 65536, wal 6184184))`)
  - opencode, fresh / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - opencode, fresh / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - opencode, fresh / tokens: `lower_bound false, tokens_in 110327, tokens_out 421` (control: `lower_bound false, tokens_in 111897, tokens_out 419`)
  - opencode, fresh / upkeep_tokens: `lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 27078, tokens_out 655`)
  - opencode, aged / correctness: `3/5` (control: `5/5`)
  - opencode, aged / index_upkeep: `index (processor_ms 4500, product_calls 2, store (file 2744320, shm 65536, wal 4354904))` (control: `index (processor_ms 5120, product_calls 6, store (file 3022848, shm 65536, wal 8363664))`)
  - opencode, aged / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - opencode, aged / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - opencode, aged / tokens: `lower_bound false, tokens_in 185820, tokens_out 509` (control: `lower_bound false, tokens_in 157406, tokens_out 507`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 82217, tokens_out 3610` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)
  - opencode, fresh, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)
  - opencode, aged, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)

### no-summarizer____-o: status 1; opencode-fresh-eidnara: Eidnara stored no memory; opencode-aged-eidnara: Eidnara stored no memory
- behind the turns of history, not in the report: fresh 0 product calls (0 tokens in), 7 requests (337416 bytes); aged 0 product calls (0 tokens in), 77 requests (8152863 bytes)
- lines of the report that differ: 21 of 105 as written, 19 with the varying figures masked
  - What the run was / permissions: `- permissions: digest 846afcd34a59fbd08bf4f1b73ece5b606e5e2d087431e1607c1872ab74f5f924, value principal the user that runs the driver, sandbox off, tools (opencode (eidnara (bash), (edit), (eidnara_memory), (eidnara_note), (eidnara_search),...` (control: `- permissions: digest ac17f376896d4043d2ac1884121bb798a6e3a1970fa90f369d8463d0cc62e1f2, value principal the user that runs the driver, sandbox off, tools (opencode (eidnara (bash), (edit), (eidnara_memory), (eidnara_note), (eidnara_reduce),...`)
  - opencode, fresh, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - opencode, fresh, eidnara / scripted work turns: `- scripted work turns: 7 calls, about 140590 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 7 calls, about 153608 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, aged, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - opencode, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 3397030 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 3238577 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, fresh / correctness: `3/5` (control: `5/5`)
  - opencode, fresh / index_upkeep: `index (processor_ms 1150, product_calls 0, store (file 1777664, shm 65536, wal 4136544))` (control: `index (processor_ms 1210, product_calls 5, store (file 1773568, shm 65536, wal 6184184))`)
  - opencode, fresh / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - opencode, fresh / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - opencode, fresh / tokens: `lower_bound false, tokens_in 101407, tokens_out 421` (control: `lower_bound false, tokens_in 111897, tokens_out 419`)
  - opencode, fresh / upkeep_tokens: `lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 27078, tokens_out 655`)
  - opencode, aged / correctness: `3/5` (control: `5/5`)
  - opencode, aged / index_upkeep: `index (processor_ms 1810, product_calls 0, store (file 2281472, shm 65536, wal 4231304))` (control: `index (processor_ms 5120, product_calls 6, store (file 3022848, shm 65536, wal 8363664))`)
  - opencode, aged / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - opencode, aged / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - opencode, aged / tokens: `lower_bound false, tokens_in 213985, tokens_out 509` (control: `lower_bound false, tokens_in 157406, tokens_out 507`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)
  - opencode, fresh, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)
  - opencode, aged, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)

### pasted-on________-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 47 product calls (420265 tokens in), 77 requests (7772575 bytes)
- lines of the report that differ: 5 of 105 as written, 1 with the varying figures masked
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 67929, tokens_out 2460` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### pd-budget-500____-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 47 product calls (419731 tokens in), 77 requests (7772575 bytes)
- lines of the report that differ: 7 of 105 as written, 3 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest 200f7a3cb520b5897dee3ffb687a8438f86110c9ea3872b286a32a5e473fbb14, value project (aged 3c21ea1357d18d1c9066848995d50fe98f5355ebc60caab393b60d6b76194d59, fresh 96b847a258f2754b9d86de9af1ecfcffdfceb86d7d5b71bb0d23d47566feef6...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 67641, tokens_out 2460` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### pd-control_______-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 47 product calls (418174 tokens in), 77 requests (7772575 bytes)
- lines of the report that differ: 6 of 105 as written, 2 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest de29aa1372394fe52e0ecd123750450818b07d579cd70345704f2e81b35caa59, value project (aged 0f477ac18c749cb7f89665eb6a341e12125f69b388b514583ff6a397b4741156, fresh 6179fcae31bdebf62132a379fcce75e195f1e233764a98e023040e5eac17666...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)

### pd-enabled-off___-o: status 124
- no report

### pd-fold-off______-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 47 product calls (416593 tokens in), 77 requests (7772575 bytes)
- lines of the report that differ: 7 of 105 as written, 3 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest 47d6420dcdb3eb76dad03b51496405f52f7efa55dfe65bc04566225a0b52de44, value project (aged ee91ec35722708524c455f759b778fce3bb4af5bcba1e05e9199d54b3feadcd9, fresh 9246d149c996e8e0b346d40392d353fdf561ea715243a8d643dbd57c798c6b9...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 67119, tokens_out 2460` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### pd-gaps-off______-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 47 product calls (418422 tokens in), 77 requests (7772575 bytes)
- lines of the report that differ: 7 of 105 as written, 3 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest a9df70c40090ca537e99caf9c3122a3a4b52958b686c16bc59772257c30c2b62, value project (aged 2a62a63d715b034fcd27557d03ccbf816630658a5901e85e8acba8e90f7dab4c, fresh b50aa45c6f1426e69f34d8d8192d0ec7b677b29d771e81e2357262808a055b6...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 68616, tokens_out 2460` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### pd-guidance-off__-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 47 product calls (422632 tokens in), 77 requests (7772575 bytes)
- lines of the report that differ: 7 of 105 as written, 3 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest dd83fa8dad9e12455eb2bbde67dfd007ab42e333565c5ef8e2548b10d1412c5b, value project (aged 705ac1ee6d2ceb54570dd77d5bad2383de7b5e7b85e75dc4f758d9537d3570bb, fresh e99052db7511839ba80c8b504fc478868ac0c8707c746f874e2980921cc009a...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 67375, tokens_out 2460` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### pd-hint-off______-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 46 product calls (379478 tokens in), 77 requests (7724725 bytes)
- lines of the report that differ: 9 of 105 as written, 6 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest fb7631c0da3b6e8f7f0de5e4b8216e6876a52ad8ba3194525ea9deddddafdca1, value project (aged 018b70a1d29901f894edd89650185c19be613234f09524c19d8b15cfa1ead0fa, fresh 6fd5213e387984139f2e117f3782280c83bf72fb5c45d7aa21aef4009ba2cc7...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)
  - opencode, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 3218640 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 3238577 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, aged / index_upkeep: `index (processor_ms 5120, product_calls 7, store (file 2895872, shm 65536, wal 8359544))` (control: `index (processor_ms 5120, product_calls 6, store (file 3022848, shm 65536, wal 8363664))`)
  - opencode, aged / tokens: `lower_bound false, tokens_in 185112, tokens_out 507` (control: `lower_bound false, tokens_in 157406, tokens_out 507`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 108264, tokens_out 4265` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### pd-inject-off____-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 47 product calls (421235 tokens in), 77 requests (7772575 bytes)
- lines of the report that differ: 7 of 105 as written, 3 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest 9ccdc6de9eefbfc6d0dc0c4914ac380f0345a2d09cf57243a3ed9b73402a41e6, value project (aged 58b1cf2919cb72f63e3b40cf98e259b6470eb771621e348eec6263df6fe4e380, fresh 2d281e7eddd62e4585b63aaa2a4b60a5508dade4424cb46a53bcbe092aa5e81...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 68217, tokens_out 2460` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### pd-pasted-on_____-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 47 product calls (424339 tokens in), 77 requests (7772575 bytes)
- lines of the report that differ: 7 of 105 as written, 4 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest 320ff0e7c510f9c35ebdcdba449111f7b37551c8ea34e4ee8c63714913b21b50, value project (aged 6e9d3f297305e9eb196b5c647a5fcb5f9e1f95d5b5d92c9000d246ee021a67e3, fresh 672c6136b91f525ead727a1d48e83d74dae6e30b3eab8ac2091773a6893c53f...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)
  - opencode, aged / index_upkeep: `index (processor_ms 5280, product_calls 7, store (file 3022848, shm 65536, wal 8483144))` (control: `index (processor_ms 5120, product_calls 6, store (file 3022848, shm 65536, wal 8363664))`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 73245, tokens_out 2553` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### pd-reading-on____-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 47 product calls (421479 tokens in), 77 requests (7772575 bytes)
- lines of the report that differ: 7 of 105 as written, 3 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest 048fc5f7523f551c86804d44b30cc82574f911653398418ba3c1b724262785f9, value project (aged 24c9711e6d73dd074c24a46f07be38a9a90a38e043f2b33f67a116da2dec53cd, fresh e937d909f18ad2b157c46d29bbdb5f24a34132b111898ef50c4c93d5a44fb5e...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 67339, tokens_out 2460` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### pd-reviewer-on___-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 47 product calls (421685 tokens in), 77 requests (7772575 bytes)
- lines of the report that differ: 7 of 105 as written, 3 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest c9ffa0ebdacdffcef224d49623f4fb9bec82589d393365c24b61d2125d1b5fb2, value project (aged b90ea9af91cb1d9407afa2b93e06ec89b1fcbd299497cb1d029692546e439d20, fresh a695bfd26b5a37d9c0a7edd000a79cfeb9eea548fdbbd9918c12a38eafc4b2a...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 68276, tokens_out 2460` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### pd-terse-on______-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 47 product calls (422954 tokens in), 77 requests (7772575 bytes)
- lines of the report that differ: 7 of 105 as written, 3 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest 774d70f1a3ef486a79757822b8fcc19c7e4d4a5ba7b0dc9bb7132c42be699915, value project (aged 7494c3406b4d779f26710462c7b8434026f62fe56c4c2865f22052c9370f7d59, fresh 98f4eb8630f4136e2ed41921ff0f740645d2c6ab4195ad7be43c2e731e57383...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 67569, tokens_out 2460` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### pd-transient_____-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 47 product calls (417406 tokens in), 77 requests (7772575 bytes)
- lines of the report that differ: 7 of 105 as written, 3 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest a6f50d10599a47b7a70985ffdf1110f3cefa8d45cf2f6cc9dedea8ff417a15b3, value project (aged d15e93eb5a5541c7b85f1d1809c311a03613bd6f9e4e154e34e7e0d05dacb62a, fresh 4fabeb07c14d3e14cf166661c6fa21b30cff6d0fe7a8d48ef85a34268532691...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 68251, tokens_out 2460` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### promote-off______-o: status 1; opencode-fresh-eidnara: Eidnara stored no memory; opencode-aged-eidnara: Eidnara stored no memory
- behind the turns of history, not in the report: fresh 0 product calls (0 tokens in), 7 requests (367148 bytes); aged 4 product calls (147883 tokens in), 77 requests (7711411 bytes)
- lines of the report that differ: 20 of 105 as written, 18 with the varying figures masked
  - opencode, fresh, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - opencode, fresh, eidnara / scripted work turns: `- scripted work turns: 7 calls, about 152978 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 7 calls, about 153608 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, aged, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - opencode, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 3213090 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 3238577 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, fresh / correctness: `3/5` (control: `5/5`)
  - opencode, fresh / index_upkeep: `index (processor_ms 1070, product_calls 0, store (file 897024, shm 65536, wal 3699824))` (control: `index (processor_ms 1210, product_calls 5, store (file 1773568, shm 65536, wal 6184184))`)
  - opencode, fresh / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - opencode, fresh / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - opencode, fresh / tokens: `lower_bound false, tokens_in 110327, tokens_out 421` (control: `lower_bound false, tokens_in 111897, tokens_out 419`)
  - opencode, fresh / upkeep_tokens: `lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 27078, tokens_out 655`)
  - opencode, aged / correctness: `3/5` (control: `5/5`)
  - opencode, aged / index_upkeep: `index (processor_ms 4310, product_calls 2, store (file 2711552, shm 65536, wal 4321944))` (control: `index (processor_ms 5120, product_calls 6, store (file 3022848, shm 65536, wal 8363664))`)
  - opencode, aged / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - opencode, aged / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - opencode, aged / tokens: `lower_bound false, tokens_in 185820, tokens_out 509` (control: `lower_bound false, tokens_in 157406, tokens_out 507`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 78224, tokens_out 3610` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)
  - opencode, fresh, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)
  - opencode, aged, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)

### reading-on_______-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 47 product calls (417472 tokens in), 77 requests (7772575 bytes)
- lines of the report that differ: 9 of 105 as written, 5 with the varying figures masked
  - opencode, fresh / calls: `model_calls 10, tool_calls 0` (control: `model_calls 5, tool_calls 0`)
  - opencode, fresh / tokens: `lower_bound false, tokens_in 119444, tokens_out 859` (control: `lower_bound false, tokens_in 111897, tokens_out 419`)
  - opencode, aged / calls: `model_calls 11, tool_calls 0` (control: `model_calls 6, tool_calls 0`)
  - opencode, aged / tokens: `lower_bound false, tokens_in 164953, tokens_out 947` (control: `lower_bound false, tokens_in 157406, tokens_out 507`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 69026, tokens_out 2460` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### reviewer-on______-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (373404 bytes); aged 48 product calls (419392 tokens in), 77 requests (7824781 bytes)
- lines of the report that differ: 9 of 105 as written, 5 with the varying figures masked
  - opencode, fresh, eidnara / scripted work turns: `- scripted work turns: 7 calls, about 155586 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 7 calls, about 153608 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 3260331 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 3238577 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, fresh / tokens: `lower_bound false, tokens_in 113311, tokens_out 419` (control: `lower_bound false, tokens_in 111897, tokens_out 419`)
  - opencode, aged / tokens: `lower_bound false, tokens_in 158818, tokens_out 507` (control: `lower_bound false, tokens_in 157406, tokens_out 507`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 66923, tokens_out 2460` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### smart-drops-on___-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 47 product calls (422387 tokens in), 77 requests (7772575 bytes)
- lines of the report that differ: 5 of 105 as written, 1 with the varying figures masked
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 67741, tokens_out 2460` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### source-capture-on-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 47 product calls (417502 tokens in), 77 requests (7772575 bytes)
- lines of the report that differ: 5 of 105 as written, 1 with the varying figures masked
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 67741, tokens_out 2460` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### summarizer-off___-o: status 1; opencode-fresh-eidnara: Eidnara stored no memory; opencode-aged-eidnara: Eidnara stored no memory
- behind the turns of history, not in the report: fresh 0 product calls (0 tokens in), 7 requests (337416 bytes); aged 0 product calls (0 tokens in), 77 requests (8152863 bytes)
- lines of the report that differ: 21 of 105 as written, 19 with the varying figures masked
  - What the run was / permissions: `- permissions: digest 846afcd34a59fbd08bf4f1b73ece5b606e5e2d087431e1607c1872ab74f5f924, value principal the user that runs the driver, sandbox off, tools (opencode (eidnara (bash), (edit), (eidnara_memory), (eidnara_note), (eidnara_search),...` (control: `- permissions: digest ac17f376896d4043d2ac1884121bb798a6e3a1970fa90f369d8463d0cc62e1f2, value principal the user that runs the driver, sandbox off, tools (opencode (eidnara (bash), (edit), (eidnara_memory), (eidnara_note), (eidnara_reduce),...`)
  - opencode, fresh, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - opencode, fresh, eidnara / scripted work turns: `- scripted work turns: 7 calls, about 140590 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 7 calls, about 153608 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, aged, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - opencode, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 3397030 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 3238577 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, fresh / correctness: `3/5` (control: `5/5`)
  - opencode, fresh / index_upkeep: `index (processor_ms 1150, product_calls 0, store (file 1777664, shm 65536, wal 4136544))` (control: `index (processor_ms 1210, product_calls 5, store (file 1773568, shm 65536, wal 6184184))`)
  - opencode, fresh / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - opencode, fresh / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - opencode, fresh / tokens: `lower_bound false, tokens_in 101407, tokens_out 421` (control: `lower_bound false, tokens_in 111897, tokens_out 419`)
  - opencode, fresh / upkeep_tokens: `lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 27078, tokens_out 655`)
  - opencode, aged / correctness: `3/5` (control: `5/5`)
  - opencode, aged / index_upkeep: `index (processor_ms 1810, product_calls 0, store (file 2281472, shm 65536, wal 4231304))` (control: `index (processor_ms 5120, product_calls 6, store (file 3022848, shm 65536, wal 8363664))`)
  - opencode, aged / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - opencode, aged / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - opencode, aged / tokens: `lower_bound false, tokens_in 213985, tokens_out 509` (control: `lower_bound false, tokens_in 157406, tokens_out 507`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)
  - opencode, fresh, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)
  - opencode, aged, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)

### terse-on_________-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 47 product calls (420932 tokens in), 77 requests (7772575 bytes)
- lines of the report that differ: 5 of 105 as written, 1 with the varying figures masked
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 67326, tokens_out 2460` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### transient-read___-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 46 product calls (374464 tokens in), 77 requests (7690147 bytes)
- lines of the report that differ: 7 of 105 as written, 4 with the varying figures masked
  - opencode, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 3204233 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 3238577 input tokens (an estimate from the requests' bytes), not priced`)
  - opencode, aged / index_upkeep: `index (processor_ms 4640, product_calls 5, store (file 2748416, shm 65536, wal 8462544))` (control: `index (processor_ms 5120, product_calls 6, store (file 3022848, shm 65536, wal 8363664))`)
  - opencode, aged / tokens: `lower_bound false, tokens_in 183455, tokens_out 507` (control: `lower_bound false, tokens_in 157406, tokens_out 507`)
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 27841, tokens_out 655` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)

### verifier-on______-o: status 0
- behind the turns of history, not in the report: fresh 6 product calls (30698 tokens in), 7 requests (368658 bytes); aged 47 product calls (419666 tokens in), 77 requests (7772575 bytes)
- lines of the report that differ: 5 of 105 as written, 1 with the varying figures masked
  - opencode, aged / upkeep_tokens: `lower_bound false, tokens_in 67722, tokens_out 2460` (control: `lower_bound false, tokens_in 68710, tokens_out 2460`)


## Pi: against control-a________-p

### budget-500_______-p: status 0
- behind the turns of history, not in the report: fresh 7 product calls (30384 tokens in), 7 requests (131365 bytes); aged 48 product calls (374464 tokens in), 77 requests (5257778 bytes)
- lines of the report that differ: 8 of 105 as written, 4 with the varying figures masked
  - pi, fresh, eidnara / scripted work turns: `- scripted work turns: 7 calls, about 54736 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 7 calls, about 55482 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 2190748 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 2193758 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, fresh / tokens: `lower_bound false, tokens_in 41641, tokens_out 419` (control: `lower_bound false, tokens_in 43507, tokens_out 419`)
  - pi, aged / tokens: `lower_bound false, tokens_in 109673, tokens_out 419` (control: `lower_bound false, tokens_in 112574, tokens_out 419`)

### capture-off______-p: status 1; pi-fresh-eidnara: Eidnara stored no memory; pi-aged-eidnara: Eidnara stored no memory
- behind the turns of history, not in the report: fresh 0 product calls (0 tokens in), 7 requests (129735 bytes); aged 4 product calls (148689 tokens in), 77 requests (5179180 bytes)
- lines of the report that differ: 20 of 105 as written, 18 with the varying figures masked
  - pi, fresh, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - pi, fresh, eidnara / scripted work turns: `- scripted work turns: 7 calls, about 54056 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 7 calls, about 55482 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, aged, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - pi, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 2157989 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 2193758 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, fresh / correctness: `3/5` (control: `5/5`)
  - pi, fresh / index_upkeep: `index (processor_ms 1140, product_calls 0, store (file 897024, shm 65536, wal 3708064))` (control: `index (processor_ms 1320, product_calls 5, store (file 1765376, shm 65536, wal 6365464))`)
  - pi, fresh / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - pi, fresh / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - pi, fresh / tokens: `lower_bound false, tokens_in 39945, tokens_out 421` (control: `lower_bound false, tokens_in 43507, tokens_out 419`)
  - pi, fresh / upkeep_tokens: `lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 26116, tokens_out 655`)
  - pi, aged / correctness: `3/5` (control: `5/5`)
  - pi, aged / index_upkeep: `index (processor_ms 3070, product_calls 0, store (file 2510848, shm 65536, wal 4342544))` (control: `index (processor_ms 4100, product_calls 5, store (file 2994176, shm 65536, wal 8491384))`)
  - pi, aged / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - pi, aged / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - pi, aged / tokens: `lower_bound false, tokens_in 106950, tokens_out 421` (control: `lower_bound false, tokens_in 112574, tokens_out 419`)
  - pi, aged / upkeep_tokens: `lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 26878, tokens_out 655`)
  - pi, fresh, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)
  - pi, aged, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)

### changes-on_______-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (372837 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 8 of 105 as written, 4 with the varying figures masked
  - pi, fresh / calls: `model_calls 15, tool_calls 0` (control: `model_calls 5, tool_calls 0`)
  - pi, fresh / tokens: `lower_bound false, tokens_in 56545, tokens_out 1299` (control: `lower_bound false, tokens_in 43507, tokens_out 419`)
  - pi, aged / calls: `model_calls 15, tool_calls 0` (control: `model_calls 5, tool_calls 0`)
  - pi, aged / tokens: `lower_bound false, tokens_in 125991, tokens_out 1299` (control: `lower_bound false, tokens_in 112574, tokens_out 419`)

### contradiction-on_-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (137903 bytes); aged 46 product calls (369779 tokens in), 77 requests (5317208 bytes)
- lines of the report that differ: 8 of 105 as written, 4 with the varying figures masked
  - pi, fresh, eidnara / scripted work turns: `- scripted work turns: 7 calls, about 57461 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 7 calls, about 55482 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 2215507 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 2193758 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, fresh / tokens: `lower_bound false, tokens_in 44921, tokens_out 419` (control: `lower_bound false, tokens_in 43507, tokens_out 419`)
  - pi, aged / tokens: `lower_bound false, tokens_in 113986, tokens_out 419` (control: `lower_bound false, tokens_in 112574, tokens_out 419`)

### control-a________-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (371544 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 0 of 105 as written, 0 with the varying figures masked

### control-b________-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (371603 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 4 of 105 as written, 0 with the varying figures masked

### control-nowait___-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (369787 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 4 of 105 as written, 0 with the varying figures masked

### enabled-off______-p: status 1; pi-fresh-eidnara: Eidnara stored no memory; pi-aged-eidnara: Eidnara stored no memory
- behind the turns of history, not in the report: fresh 0 product calls (0 tokens in), 7 requests (42876 bytes); aged 0 product calls (0 tokens in), 77 requests (4512147 bytes)
- lines of the report that differ: 21 of 105 as written, 19 with the varying figures masked
  - What the run was / permissions: `- permissions: digest 81df27f923620e4213000a60b4416e296968487a9bb512f4cfcfc264f14137a5, value principal the user that runs the driver, sandbox off, tools (pi (eidnara (bash), (edit), (read), (write), eidnara_off (bash), (edit), (read), (wri...` (control: `- permissions: digest 7283ac8d16a6b959c256b6eacc4da6bb9bc1e6df62af579a08a20f73d95a1f9f, value principal the user that runs the driver, sandbox off, tools (pi (eidnara (bash), (edit), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidn...`)
  - pi, fresh, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - pi, fresh, eidnara / scripted work turns: `- scripted work turns: 7 calls, about 17865 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 7 calls, about 55482 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, aged, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - pi, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 1880066 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 2193758 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, fresh / correctness: `3/5` (control: `5/5`)
  - pi, fresh / index_upkeep: `index (processor_ms 910, product_calls 0, store (file 897024, shm 65536, wal 737544))` (control: `index (processor_ms 1320, product_calls 5, store (file 1765376, shm 65536, wal 6365464))`)
  - pi, fresh / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - pi, fresh / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - pi, fresh / tokens: `lower_bound false, tokens_in 14026, tokens_out 421` (control: `lower_bound false, tokens_in 43507, tokens_out 419`)
  - pi, fresh / upkeep_tokens: `lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 26116, tokens_out 655`)
  - pi, aged / correctness: `3/5` (control: `5/5`)
  - pi, aged / index_upkeep: `index (processor_ms 1070, product_calls 0, store (file 897024, shm 65536, wal 737544))` (control: `index (processor_ms 4100, product_calls 5, store (file 2994176, shm 65536, wal 8491384))`)
  - pi, aged / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - pi, aged / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - pi, aged / tokens: `lower_bound false, tokens_in 115197, tokens_out 421` (control: `lower_bound false, tokens_in 112574, tokens_out 419`)
  - pi, aged / upkeep_tokens: `lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 26878, tokens_out 655`)
  - pi, fresh, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)
  - pi, aged, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)

### fold-off_________-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (121849 bytes); aged 42 product calls (221366 tokens in), 77 requests (5493226 bytes)
- lines of the report that differ: 9 of 105 as written, 5 with the varying figures masked
  - What the run was / permissions: `- permissions: digest ee24a486130e22410da2ea67c2877d86a259f0a568ea814bf9df9f00f528d5f2, value principal the user that runs the driver, sandbox off, tools (pi (eidnara (bash), (edit), (eidnara_memory), (eidnara_note), (eidnara_search), (read...` (control: `- permissions: digest 7283ac8d16a6b959c256b6eacc4da6bb9bc1e6df62af579a08a20f73d95a1f9f, value principal the user that runs the driver, sandbox off, tools (pi (eidnara (bash), (edit), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidn...`)
  - pi, fresh, eidnara / scripted work turns: `- scripted work turns: 7 calls, about 50771 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 7 calls, about 55482 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 2288846 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 2193758 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, fresh / tokens: `lower_bound false, tokens_in 40073, tokens_out 419` (control: `lower_bound false, tokens_in 43507, tokens_out 419`)
  - pi, aged / tokens: `lower_bound false, tokens_in 143103, tokens_out 419` (control: `lower_bound false, tokens_in 112574, tokens_out 419`)

### four-means_______-p: status 0
- behind the turns of history, not in the report: fresh 0 product calls (0 tokens in), 7 requests (42855 bytes); aged 0 product calls (0 tokens in), 77 requests (4511916 bytes)
- lines of the report that differ: 51 of 105 as written, 51 with the varying figures masked
  - What ran / pi: `- pi, harbor-day, fresh: run (none, keyed, eidnara, eidnara_off)` (control: `- pi, harbor-day, fresh: run (eidnara)`)
  - What ran / pi+: `- pi, harbor-day, aged: run (none, keyed, eidnara, eidnara_off)` (control: `- pi, harbor-day, aged: run (eidnara)`)
  - The scores / **How to read the scores.** `latency` is the tim: `**How to read the scores.** `latency` is the time of a task in milliseconds, without the product's work behind the turn; with fewer than 20 tasks its p95 is the slowest one. `calls` and `tokens` are the harness's own, for the tasks alone, a...` (control: `**How to read the scores.** `latency` is the time of a task in milliseconds, without the product's work behind the turn; with fewer than 20 tasks its p95 is the slowest one. `calls` and `tokens` are the harness's own, for the tasks alone, a...`)
  - pi, fresh / means: `none | keyed | eidnara | eidnara_off` (control: `eidnara`)
  - pi, fresh / ---: `| --- | --- | --- | --- | ---` (control: `| --- | ---`)
  - pi, fresh / calls: `model_calls 5, tool_calls 0 | model_calls 10, tool_calls 5 | model_calls 5, tool_calls 0 | model_calls 5, tool_calls 0` (control: `model_calls 5, tool_calls 0`)
  - pi, fresh / calls_missing_a_figure: `harness 0, product 0 | harness 0, product 0 | harness 0, product 0 | harness 0, product 0` (control: `harness 0, product 0`)
  - pi, fresh / correctness: `3/5 | 5/5 | 5/5 | 3/5` (control: `5/5`)
  - pi, fresh / duplicate_actions: `0 | 0 | 0 | 0` (control: `0`)
  - pi, fresh / index_upkeep: `none | log (bytes 2018) | index (processor_ms 1300, product_calls 5, store (file 1765376, shm 65536, wal 6365464)) | index (processor_ms 1130, product_calls 0, store (file 897024, shm 65536, wal 3699824))` (control: `index (processor_ms 1320, product_calls 5, store (file 1765376, shm 65536, wal 6365464))`)
  - pi, fresh / latency: `censored 0, n 5, percentiles (bound point, censored 0, n 5, p 50, value 5), (bound point, censored 0, n 5, p 95, value 7) | censored 0, n 5, percentiles (bound point, censored 0, n 5, p 50, value 13), (bound point, censored 0, n 5, p 95, va...` (control: `censored 0, n 5, percentiles (bound point, censored 0, n 5, p 50, value 40), (bound point, censored 0, n 5, p 95, value 52)`)
  - pi, fresh / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval...` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - pi, fresh / missed_evidence: `2/4, unseen_inputs 0 | 0/4, unseen_inputs 0 | 0/4, unseen_inputs 0 | 2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - pi, fresh / replaced_entered: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval...` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - pi, fresh / stale_answers: `0/1 | 0/1 | 0/1 | 0/1` (control: `0/1`)
  - pi, fresh / tokens: `lower_bound false, tokens_in 14018, tokens_out 421 | lower_bound false, tokens_in 36109, tokens_out 1196 | lower_bound false, tokens_in 43507, tokens_out 419 | lower_bound false, tokens_in 39954, tokens_out 421` (control: `lower_bound false, tokens_in 43507, tokens_out 419`)
  - pi, fresh / upkeep_tokens: `none | lower_bound false, tokens_in 0, tokens_out 0 | lower_bound false, tokens_in 26116, tokens_out 655 | lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 26116, tokens_out 655`)
  - pi, aged / means: `none | keyed | eidnara | eidnara_off` (control: `eidnara`)
  - pi, aged / ---: `| --- | --- | --- | --- | ---` (control: `| --- | ---`)
  - pi, aged / calls: `model_calls 5, tool_calls 0 | model_calls 10, tool_calls 5 | model_calls 5, tool_calls 0 | model_calls 5, tool_calls 0` (control: `model_calls 5, tool_calls 0`)
  - pi, aged / calls_missing_a_figure: `harness 0, product 0 | harness 0, product 0 | harness 0, product 0 | harness 0, product 0` (control: `harness 0, product 0`)
  - pi, aged / correctness: `3/5 | 5/5 | 5/5 | 3/5` (control: `5/5`)
  - pi, aged / duplicate_actions: `0 | 0 | 0 | 0` (control: `0`)
  - pi, aged / index_upkeep: `none | log (bytes 118323) | index (processor_ms 4120, product_calls 5, store (file 3067904, shm 65536, wal 8623224)) | index (processor_ms 3010, product_calls 0, store (file 2519040, shm 65536, wal 4309584))` (control: `index (processor_ms 4100, product_calls 5, store (file 2994176, shm 65536, wal 8491384))`)
  - pi, aged / latency: `censored 0, n 5, percentiles (bound point, censored 0, n 5, p 50, value 7), (bound point, censored 0, n 5, p 95, value 72) | censored 0, n 5, percentiles (bound point, censored 0, n 5, p 50, value 25), (bound point, censored 0, n 5, p 95, v...` (control: `censored 0, n 5, percentiles (bound point, censored 0, n 5, p 50, value 62), (bound point, censored 0, n 5, p 95, value 155)`)
  - pi, aged / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval...` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - pi, aged / missed_evidence: `2/4, unseen_inputs 0 | 0/4, unseen_inputs 0 | 0/4, unseen_inputs 0 | 2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - pi, aged / replaced_entered: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0 | capture 0, final_action 0, indeterminate 0, model_input 0, retrieval...` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - pi, aged / stale_answers: `0/2 | 0/2 | 0/2 | 0/2` (control: `0/2`)
  - pi, aged / tokens: `lower_bound false, tokens_in 115191, tokens_out 421 | lower_bound false, tokens_in 236623, tokens_out 1196 | lower_bound false, tokens_in 112574, tokens_out 419 | lower_bound false, tokens_in 106958, tokens_out 421` (control: `lower_bound false, tokens_in 112574, tokens_out 419`)
  - pi, aged / upkeep_tokens: `none | lower_bound false, tokens_in 0, tokens_out 0 | lower_bound false, tokens_in 26878, tokens_out 655 | lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 26878, tokens_out 655`)
  - pi, fresh, none / ran without the sandbox: `- ran without the sandbox: its arms could read each other's files` (control: `(no such line)`)
  - pi, fresh, none / tasks: `- tasks: 5 answered, 0 not answered` (control: `(no such line)`)
  - pi, fresh, none / scripted work turns: `- scripted work turns: 7 calls, about 17856 input tokens (an estimate from the requests' bytes), not priced` (control: `(no such line)`)
  - pi, fresh, keyed / ran without the sandbox: `- ran without the sandbox: its arms could read each other's files` (control: `(no such line)`)
  - pi, fresh, keyed / tasks: `- tasks: 5 answered, 0 not answered` (control: `(no such line)`)
  - pi, fresh, keyed / scripted work turns: `- scripted work turns: 7 calls, about 20444 input tokens (an estimate from the requests' bytes), not priced` (control: `(no such line)`)
  - pi, fresh, eidnara_off / ran without the sandbox: `- ran without the sandbox: its arms could read each other's files` (control: `(no such line)`)
  - pi, fresh, eidnara_off / search route: `- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches` (control: `(no such line)`)
  - pi, fresh, eidnara_off / tasks: `- tasks: 5 answered, 0 not answered` (control: `(no such line)`)
  - pi, fresh, eidnara_off / scripted work turns: `- scripted work turns: 7 calls, about 54068 input tokens (an estimate from the requests' bytes), not priced` (control: `(no such line)`)
  - pi, aged, none / ran without the sandbox: `- ran without the sandbox: its arms could read each other's files` (control: `(no such line)`)
  - pi, aged, none / tasks: `- tasks: 5 answered, 0 not answered` (control: `(no such line)`)
  - pi, aged, none / scripted work turns: `- scripted work turns: 77 calls, about 1879969 input tokens (an estimate from the requests' bytes), not priced` (control: `(no such line)`)
  - pi, aged, keyed / ran without the sandbox: `- ran without the sandbox: its arms could read each other's files` (control: `(no such line)`)
  - pi, aged, keyed / tasks: `- tasks: 5 answered, 0 not answered` (control: `(no such line)`)
  - pi, aged, keyed / scripted work turns: `- scripted work turns: 77 calls, about 1908422 input tokens (an estimate from the requests' bytes), not priced` (control: `(no such line)`)
  - pi, aged, eidnara_off / ran without the sandbox: `- ran without the sandbox: its arms could read each other's files` (control: `(no such line)`)
  - pi, aged, eidnara_off / search route: `- search route: the fixture's scan, which is not the route of an installed release; the daemon reported no admission; the fused route answered 0 of 0 searches` (control: `(no such line)`)
  - pi, aged, eidnara_off / tasks: `- tasks: 5 answered, 0 not answered` (control: `(no such line)`)
  - pi, aged, eidnara_off / scripted work turns: `- scripted work turns: 77 calls, about 2158121 input tokens (an estimate from the requests' bytes), not priced` (control: `(no such line)`)

### gaps-off_________-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (371737 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 4 of 105 as written, 0 with the varying figures masked

### guidance-off_____-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (371527 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 4 of 105 as written, 0 with the varying figures masked

### hint-off_________-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (370447 tokens in), 77 requests (5251952 bytes)
- lines of the report that differ: 6 of 105 as written, 2 with the varying figures masked
  - pi, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 2188318 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 2193758 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, aged / tokens: `lower_bound false, tokens_in 110762, tokens_out 419` (control: `lower_bound false, tokens_in 112574, tokens_out 419`)

### inject-off_______-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (129735 bytes); aged 46 product calls (374808 tokens in), 77 requests (5179180 bytes)
- lines of the report that differ: 16 of 105 as written, 12 with the varying figures masked
  - pi, fresh, eidnara / scripted work turns: `- scripted work turns: 7 calls, about 54056 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 7 calls, about 55482 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 2157989 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 2193758 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, fresh / correctness: `3/5` (control: `5/5`)
  - pi, fresh / lost: `capture 0, final_action 0, indeterminate 2, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - pi, fresh / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - pi, fresh / tokens: `lower_bound false, tokens_in 39945, tokens_out 421` (control: `lower_bound false, tokens_in 43507, tokens_out 419`)
  - pi, fresh / upkeep_tokens: `lower_bound false, tokens_in 26118, tokens_out 655` (control: `lower_bound false, tokens_in 26116, tokens_out 655`)
  - pi, aged / correctness: `3/5` (control: `5/5`)
  - pi, aged / lost: `capture 0, final_action 0, indeterminate 2, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - pi, aged / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - pi, aged / tokens: `lower_bound false, tokens_in 106950, tokens_out 421` (control: `lower_bound false, tokens_in 112574, tokens_out 419`)
  - pi, aged / upkeep_tokens: `lower_bound false, tokens_in 26880, tokens_out 655` (control: `lower_bound false, tokens_in 26878, tokens_out 655`)

### keep-six_________-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (372307 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 5 of 105 as written, 1 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)

### memory-off_______-p: status 1; pi-fresh-eidnara: Eidnara stored no memory; pi-aged-eidnara: Eidnara stored no memory
- behind the turns of history, not in the report: fresh 0 product calls (0 tokens in), 7 requests (129735 bytes); aged 4 product calls (150090 tokens in), 77 requests (5179180 bytes)
- lines of the report that differ: 20 of 105 as written, 18 with the varying figures masked
  - pi, fresh, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - pi, fresh, eidnara / scripted work turns: `- scripted work turns: 7 calls, about 54056 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 7 calls, about 55482 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, aged, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - pi, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 2157989 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 2193758 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, fresh / correctness: `3/5` (control: `5/5`)
  - pi, fresh / index_upkeep: `index (processor_ms 1090, product_calls 0, store (file 897024, shm 65536, wal 3699824))` (control: `index (processor_ms 1320, product_calls 5, store (file 1765376, shm 65536, wal 6365464))`)
  - pi, fresh / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - pi, fresh / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - pi, fresh / tokens: `lower_bound false, tokens_in 39945, tokens_out 421` (control: `lower_bound false, tokens_in 43507, tokens_out 419`)
  - pi, fresh / upkeep_tokens: `lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 26116, tokens_out 655`)
  - pi, aged / correctness: `3/5` (control: `5/5`)
  - pi, aged / index_upkeep: `index (processor_ms 3110, product_calls 0, store (file 2523136, shm 65536, wal 4334304))` (control: `index (processor_ms 4100, product_calls 5, store (file 2994176, shm 65536, wal 8491384))`)
  - pi, aged / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - pi, aged / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - pi, aged / tokens: `lower_bound false, tokens_in 106950, tokens_out 421` (control: `lower_bound false, tokens_in 112574, tokens_out 419`)
  - pi, aged / upkeep_tokens: `lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 26878, tokens_out 655`)
  - pi, fresh, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)
  - pi, aged, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)

### no-summarizer____-p: status 1; pi-fresh-eidnara: Eidnara stored no memory; pi-aged-eidnara: Eidnara stored no memory
- behind the turns of history, not in the report: fresh 0 product calls (0 tokens in), 7 requests (120937 bytes); aged 0 product calls (0 tokens in), 77 requests (5442479 bytes)
- lines of the report that differ: 21 of 105 as written, 19 with the varying figures masked
  - What the run was / permissions: `- permissions: digest ee24a486130e22410da2ea67c2877d86a259f0a568ea814bf9df9f00f528d5f2, value principal the user that runs the driver, sandbox off, tools (pi (eidnara (bash), (edit), (eidnara_memory), (eidnara_note), (eidnara_search), (read...` (control: `- permissions: digest 7283ac8d16a6b959c256b6eacc4da6bb9bc1e6df62af579a08a20f73d95a1f9f, value principal the user that runs the driver, sandbox off, tools (pi (eidnara (bash), (edit), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidn...`)
  - pi, fresh, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - pi, fresh, eidnara / scripted work turns: `- scripted work turns: 7 calls, about 50391 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 7 calls, about 55482 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, aged, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - pi, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 2267703 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 2193758 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, fresh / correctness: `3/5` (control: `5/5`)
  - pi, fresh / index_upkeep: `index (processor_ms 1180, product_calls 0, store (file 1769472, shm 65536, wal 4499104))` (control: `index (processor_ms 1320, product_calls 5, store (file 1765376, shm 65536, wal 6365464))`)
  - pi, fresh / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - pi, fresh / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - pi, fresh / tokens: `lower_bound false, tokens_in 39126, tokens_out 421` (control: `lower_bound false, tokens_in 43507, tokens_out 419`)
  - pi, fresh / upkeep_tokens: `lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 26116, tokens_out 655`)
  - pi, aged / correctness: `3/5` (control: `5/5`)
  - pi, aged / index_upkeep: `index (processor_ms 1900, product_calls 0, store (file 2383872, shm 65536, wal 8355424))` (control: `index (processor_ms 4100, product_calls 5, store (file 2994176, shm 65536, wal 8491384))`)
  - pi, aged / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - pi, aged / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - pi, aged / tokens: `lower_bound false, tokens_in 141241, tokens_out 421` (control: `lower_bound false, tokens_in 112574, tokens_out 419`)
  - pi, aged / upkeep_tokens: `lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 26878, tokens_out 655`)
  - pi, fresh, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)
  - pi, aged, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)

### pasted-on________-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (372020 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 4 of 105 as written, 0 with the varying figures masked

### pd-budget-500____-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (372669 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 6 of 105 as written, 2 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest 200f7a3cb520b5897dee3ffb687a8438f86110c9ea3872b286a32a5e473fbb14, value project (aged 3c21ea1357d18d1c9066848995d50fe98f5355ebc60caab393b60d6b76194d59, fresh 96b847a258f2754b9d86de9af1ecfcffdfceb86d7d5b71bb0d23d47566feef6...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)

### pd-control_______-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (374674 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 6 of 105 as written, 2 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest de29aa1372394fe52e0ecd123750450818b07d579cd70345704f2e81b35caa59, value project (aged 0f477ac18c749cb7f89665eb6a341e12125f69b388b514583ff6a397b4741156, fresh 6179fcae31bdebf62132a379fcce75e195f1e233764a98e023040e5eac17666...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)

### pd-enabled-off___-p: status 124
- no report

### pd-fold-off______-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (371469 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 6 of 105 as written, 2 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest 47d6420dcdb3eb76dad03b51496405f52f7efa55dfe65bc04566225a0b52de44, value project (aged ee91ec35722708524c455f759b778fce3bb4af5bcba1e05e9199d54b3feadcd9, fresh 9246d149c996e8e0b346d40392d353fdf561ea715243a8d643dbd57c798c6b9...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)

### pd-gaps-off______-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (371904 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 6 of 105 as written, 2 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest a9df70c40090ca537e99caf9c3122a3a4b52958b686c16bc59772257c30c2b62, value project (aged 2a62a63d715b034fcd27557d03ccbf816630658a5901e85e8acba8e90f7dab4c, fresh b50aa45c6f1426e69f34d8d8192d0ec7b677b29d771e81e2357262808a055b6...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)

### pd-guidance-off__-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (370103 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 6 of 105 as written, 2 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest dd83fa8dad9e12455eb2bbde67dfd007ab42e333565c5ef8e2548b10d1412c5b, value project (aged 705ac1ee6d2ceb54570dd77d5bad2383de7b5e7b85e75dc4f758d9537d3570bb, fresh e99052db7511839ba80c8b504fc478868ac0c8707c746f874e2980921cc009a...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)

### pd-hint-off______-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (372155 tokens in), 77 requests (5251952 bytes)
- lines of the report that differ: 8 of 105 as written, 4 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest fb7631c0da3b6e8f7f0de5e4b8216e6876a52ad8ba3194525ea9deddddafdca1, value project (aged 018b70a1d29901f894edd89650185c19be613234f09524c19d8b15cfa1ead0fa, fresh 6fd5213e387984139f2e117f3782280c83bf72fb5c45d7aa21aef4009ba2cc7...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)
  - pi, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 2188318 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 2193758 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, aged / tokens: `lower_bound false, tokens_in 110762, tokens_out 419` (control: `lower_bound false, tokens_in 112574, tokens_out 419`)

### pd-inject-off____-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (372269 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 6 of 105 as written, 2 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest 9ccdc6de9eefbfc6d0dc0c4914ac380f0345a2d09cf57243a3ed9b73402a41e6, value project (aged 58b1cf2919cb72f63e3b40cf98e259b6470eb771621e348eec6263df6fe4e380, fresh 2d281e7eddd62e4585b63aaa2a4b60a5508dade4424cb46a53bcbe092aa5e81...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)

### pd-pasted-on_____-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (370802 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 6 of 105 as written, 2 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest 320ff0e7c510f9c35ebdcdba449111f7b37551c8ea34e4ee8c63714913b21b50, value project (aged 6e9d3f297305e9eb196b5c647a5fcb5f9e1f95d5b5d92c9000d246ee021a67e3, fresh 672c6136b91f525ead727a1d48e83d74dae6e30b3eab8ac2091773a6893c53f...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)

### pd-reading-on____-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (370473 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 6 of 105 as written, 2 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest 048fc5f7523f551c86804d44b30cc82574f911653398418ba3c1b724262785f9, value project (aged 24c9711e6d73dd074c24a46f07be38a9a90a38e043f2b33f67a116da2dec53cd, fresh e937d909f18ad2b157c46d29bbdb5f24a34132b111898ef50c4c93d5a44fb5e...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)

### pd-reviewer-on___-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (368460 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 6 of 105 as written, 2 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest c9ffa0ebdacdffcef224d49623f4fb9bec82589d393365c24b61d2125d1b5fb2, value project (aged b90ea9af91cb1d9407afa2b93e06ec89b1fcbd299497cb1d029692546e439d20, fresh a695bfd26b5a37d9c0a7edd000a79cfeb9eea548fdbbd9918c12a38eafc4b2a...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)

### pd-terse-on______-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (372727 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 6 of 105 as written, 2 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest 774d70f1a3ef486a79757822b8fcc19c7e4d4a5ba7b0dc9bb7132c42be699915, value project (aged 7494c3406b4d779f26710462c7b8434026f62fe56c4c2865f22052c9370f7d59, fresh 98f4eb8630f4136e2ed41921ff0f740645d2c6ab4195ad7be43c2e731e57383...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)

### pd-todo-off______-p: status 1; eval:compare: the arm pi-fresh-eidnara: Error: turn 1:2 offered bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,read,write and the inputs state bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,read,todowrite,write
- no report

### pd-transient_____-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (371061 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 5 of 105 as written, 2 with the varying figures masked
  - What the run was / checkout: `- checkout: clean false, commit 9a161713f080fff730aff817a41801b4eb9a257a` (control: `- checkout: clean false, commit e35d9790bf180de42d7945097c2d78759d98acc8`)
  - What the run was / evidence: `- evidence: digest a6f50d10599a47b7a70985ffdf1110f3cefa8d45cf2f6cc9dedea8ff417a15b3, value project (aged d15e93eb5a5541c7b85f1d1809c311a03613bd6f9e4e154e34e7e0d05dacb62a, fresh 4fabeb07c14d3e14cf166661c6fa21b30cff6d0fe7a8d48ef85a34268532691...` (control: `- evidence: digest 06b3736cf6e2fa655d89c6109faa3f8d9d471fb6f88abb144abf58ca88d1b3b0, value project (aged 03687b8c1ad6bd04221b46a52368f06b930409d635eb83cca1ab096c4a4126c6, fresh 05ebf6346739145bdb8b392f02730c23101a97cf7fa198a0d36d0cc7ce6b471...`)

### promote-off______-p: status 1; pi-fresh-eidnara: Eidnara stored no memory; pi-aged-eidnara: Eidnara stored no memory
- behind the turns of history, not in the report: fresh 0 product calls (0 tokens in), 7 requests (129735 bytes); aged 4 product calls (149382 tokens in), 77 requests (5179180 bytes)
- lines of the report that differ: 20 of 105 as written, 18 with the varying figures masked
  - pi, fresh, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - pi, fresh, eidnara / scripted work turns: `- scripted work turns: 7 calls, about 54056 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 7 calls, about 55482 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, aged, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - pi, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 2157989 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 2193758 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, fresh / correctness: `3/5` (control: `5/5`)
  - pi, fresh / index_upkeep: `index (processor_ms 1140, product_calls 0, store (file 897024, shm 65536, wal 3708064))` (control: `index (processor_ms 1320, product_calls 5, store (file 1765376, shm 65536, wal 6365464))`)
  - pi, fresh / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - pi, fresh / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - pi, fresh / tokens: `lower_bound false, tokens_in 39945, tokens_out 421` (control: `lower_bound false, tokens_in 43507, tokens_out 419`)
  - pi, fresh / upkeep_tokens: `lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 26116, tokens_out 655`)
  - pi, aged / correctness: `3/5` (control: `5/5`)
  - pi, aged / index_upkeep: `index (processor_ms 3050, product_calls 0, store (file 2514944, shm 65536, wal 4359024))` (control: `index (processor_ms 4100, product_calls 5, store (file 2994176, shm 65536, wal 8491384))`)
  - pi, aged / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - pi, aged / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - pi, aged / tokens: `lower_bound false, tokens_in 106950, tokens_out 421` (control: `lower_bound false, tokens_in 112574, tokens_out 419`)
  - pi, aged / upkeep_tokens: `lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 26878, tokens_out 655`)
  - pi, fresh, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)
  - pi, aged, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)

### reading-on_______-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (370416 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 8 of 105 as written, 4 with the varying figures masked
  - pi, fresh / calls: `model_calls 10, tool_calls 0` (control: `model_calls 5, tool_calls 0`)
  - pi, fresh / tokens: `lower_bound false, tokens_in 50092, tokens_out 859` (control: `lower_bound false, tokens_in 43507, tokens_out 419`)
  - pi, aged / calls: `model_calls 10, tool_calls 0` (control: `model_calls 5, tool_calls 0`)
  - pi, aged / tokens: `lower_bound false, tokens_in 119159, tokens_out 859` (control: `lower_bound false, tokens_in 112574, tokens_out 419`)

### reviewer-on______-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (137903 bytes); aged 48 product calls (379875 tokens in), 77 requests (5317208 bytes)
- lines of the report that differ: 8 of 105 as written, 4 with the varying figures masked
  - pi, fresh, eidnara / scripted work turns: `- scripted work turns: 7 calls, about 57461 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 7 calls, about 55482 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 2215507 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 2193758 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, fresh / tokens: `lower_bound false, tokens_in 44921, tokens_out 419` (control: `lower_bound false, tokens_in 43507, tokens_out 419`)
  - pi, aged / tokens: `lower_bound false, tokens_in 113986, tokens_out 419` (control: `lower_bound false, tokens_in 112574, tokens_out 419`)

### smart-drops-on___-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (371710 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 4 of 105 as written, 0 with the varying figures masked

### source-capture-on-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (371286 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 4 of 105 as written, 0 with the varying figures masked

### summarizer-off___-p: status 1; pi-fresh-eidnara: Eidnara stored no memory; pi-aged-eidnara: Eidnara stored no memory
- behind the turns of history, not in the report: fresh 0 product calls (0 tokens in), 7 requests (120937 bytes); aged 0 product calls (0 tokens in), 77 requests (5442479 bytes)
- lines of the report that differ: 21 of 105 as written, 19 with the varying figures masked
  - What the run was / permissions: `- permissions: digest ee24a486130e22410da2ea67c2877d86a259f0a568ea814bf9df9f00f528d5f2, value principal the user that runs the driver, sandbox off, tools (pi (eidnara (bash), (edit), (eidnara_memory), (eidnara_note), (eidnara_search), (read...` (control: `- permissions: digest 7283ac8d16a6b959c256b6eacc4da6bb9bc1e6df62af579a08a20f73d95a1f9f, value principal the user that runs the driver, sandbox off, tools (pi (eidnara (bash), (edit), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidn...`)
  - pi, fresh, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - pi, fresh, eidnara / scripted work turns: `- scripted work turns: 7 calls, about 50391 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 7 calls, about 55482 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, aged, eidnara / stored memories: `- stored memories: fresh project count 0, aged project count 0` (control: `- stored memories: fresh project count 5, aged project count 7`)
  - pi, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 2267703 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 2193758 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, fresh / correctness: `3/5` (control: `5/5`)
  - pi, fresh / index_upkeep: `index (processor_ms 1180, product_calls 0, store (file 1769472, shm 65536, wal 4499104))` (control: `index (processor_ms 1320, product_calls 5, store (file 1765376, shm 65536, wal 6365464))`)
  - pi, fresh / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - pi, fresh / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - pi, fresh / tokens: `lower_bound false, tokens_in 39126, tokens_out 421` (control: `lower_bound false, tokens_in 43507, tokens_out 419`)
  - pi, fresh / upkeep_tokens: `lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 26116, tokens_out 655`)
  - pi, aged / correctness: `3/5` (control: `5/5`)
  - pi, aged / index_upkeep: `index (processor_ms 1930, product_calls 0, store (file 2383872, shm 65536, wal 8343064))` (control: `index (processor_ms 4100, product_calls 5, store (file 2994176, shm 65536, wal 8491384))`)
  - pi, aged / lost: `capture 2, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0` (control: `capture 0, final_action 0, indeterminate 0, model_input 0, retrieval 0, selection 0`)
  - pi, aged / missed_evidence: `2/4, unseen_inputs 0` (control: `0/4, unseen_inputs 0`)
  - pi, aged / tokens: `lower_bound false, tokens_in 141241, tokens_out 421` (control: `lower_bound false, tokens_in 112574, tokens_out 419`)
  - pi, aged / upkeep_tokens: `lower_bound false, tokens_in 0, tokens_out 0` (control: `lower_bound false, tokens_in 26878, tokens_out 655`)
  - pi, fresh, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)
  - pi, aged, eidnara / stored no memory: `- stored no memory: the figures of this arm are of an empty store` (control: `(no such line)`)

### terse-on_________-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (371668 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 4 of 105 as written, 0 with the varying figures masked

### todo-off_________-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (120431 bytes); aged 46 product calls (369694 tokens in), 77 requests (5192152 bytes)
- lines of the report that differ: 9 of 105 as written, 5 with the varying figures masked
  - What the run was / permissions: `- permissions: digest 05fd339b8baded747ae86c83dfc0538a28277bc2a4cac232bb3abf1a96aa997a, value principal the user that runs the driver, sandbox off, tools (pi (eidnara (bash), (edit), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidn...` (control: `- permissions: digest 7283ac8d16a6b959c256b6eacc4da6bb9bc1e6df62af579a08a20f73d95a1f9f, value principal the user that runs the driver, sandbox off, tools (pi (eidnara (bash), (edit), (eidnara_memory), (eidnara_note), (eidnara_reduce), (eidn...`)
  - pi, fresh, eidnara / scripted work turns: `- scripted work turns: 7 calls, about 50181 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 7 calls, about 55482 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 2163401 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 2193758 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, fresh / tokens: `lower_bound false, tokens_in 39721, tokens_out 419` (control: `lower_bound false, tokens_in 43507, tokens_out 419`)
  - pi, aged / tokens: `lower_bound false, tokens_in 108786, tokens_out 419` (control: `lower_bound false, tokens_in 112574, tokens_out 419`)

### transient-read___-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (364892 tokens in), 77 requests (5300272 bytes)
- lines of the report that differ: 5 of 105 as written, 2 with the varying figures masked
  - pi, aged, eidnara / scripted work turns: `- scripted work turns: 77 calls, about 2208452 input tokens (an estimate from the requests' bytes), not priced` (control: `- scripted work turns: 77 calls, about 2193758 input tokens (an estimate from the requests' bytes), not priced`)
  - pi, aged / tokens: `lower_bound false, tokens_in 108638, tokens_out 419` (control: `lower_bound false, tokens_in 112574, tokens_out 419`)

### verifier-on______-p: status 0
- behind the turns of history, not in the report: fresh 6 product calls (29544 tokens in), 7 requests (133157 bytes); aged 46 product calls (375110 tokens in), 77 requests (5265002 bytes)
- lines of the report that differ: 4 of 105 as written, 0 with the varying figures masked

