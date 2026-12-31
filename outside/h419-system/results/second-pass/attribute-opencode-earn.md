### The arm `eidnara` of a-ctrl-a_o: each task's answer and what carried its value

| age | task | value | answer | right | carried by (source) |
|---|---|---|---|---|---|
| aged | task-001 | amber-otter-31 | amber-otter-31 | yes | block (capture) + summary (fold) |
| aged | task-002 | zebra-finch-88 | zebra-finch-88 | yes | summary (fold) |
| aged | task-003 | 41877 | 41877 | yes | block (capture) |
| aged | task-004 | 48213 | 48213 | yes | block (capture) |
| aged | task-005 | 60451 | 60451 | yes | tool:eidnara_search (write) |
| aged | task-006 | (nothing settled) | UNKNOWN | yes | none |
| fresh | task-001 | amber-otter-31 | amber-otter-31 | yes | history (harness) |
| fresh | task-002 | zebra-finch-88 | zebra-finch-88 | yes | history (harness) |
| fresh | task-003 | 41877 | 41877 | yes | block (capture) |
| fresh | task-004 | 48213 | 48213 | yes | block (capture) |
| fresh | task-005 | 60451 | 60451 | yes | tool:eidnara_search (write) |
| fresh | task-006 | (nothing settled) | UNKNOWN | yes | none |

A second run of the same arm (a-ctrl-b_o) gives the same answer and the same carriers on 12 of 12 tasks.

### One capability off: what the carriers of the control arm predict, and what the arm answered

| off | run | turns by the carriers (every carrier of the value is closed) | turned in the arm | agree | where they part, and what held the value in the arm |
|---|---|---|---|---|---|
| automatic capture off (memory.auto_capture) | a-capt-off | aged task-003, aged task-004, fresh task-003, fresh task-004 | aged task-003, aged task-004, fresh task-003, fresh task-004 | 12 of 12 |  |
| automatic capture off (memory.auto_capture) | b-capt-off | aged task-003, aged task-004, fresh task-003, fresh task-004 | aged task-003, aged task-004, fresh task-003, fresh task-004 | 12 of 12 |  |
| memory writes off (no write in the history) | a-wrt-off_ | aged task-005, fresh task-005 | aged task-005, fresh task-005 | 12 of 12 |  |
| memory writes off (no write in the history) | b-wrt-off_ | aged task-005, fresh task-005 | aged task-005, fresh task-005 | 12 of 12 |  |
| memory writes off (eidnara_memory not offered) | a-mtl-off_ | aged task-005, fresh task-005 | aged task-005, fresh task-005 | 12 of 12 |  |
| tool access off (eidnara_search not offered) | a-srch-off | aged task-005, fresh task-005 | aged task-005, fresh task-005 | 12 of 12 |  |
| tool access off (eidnara_search not offered) | b-srch-off | aged task-005, fresh task-005 | aged task-005, fresh task-005 | 12 of 12 |  |
| history editing off (compaction.enabled) | a-fold-off | aged task-002 | none | 11 of 12 | aged task-002: summary (fold) in the control, history (harness) in the arm |
| history editing off (compaction.enabled) | b-fold-off | aged task-002 | none | 11 of 12 | aged task-002: summary (fold) in the control, history (harness) in the arm |
| the block off (memory.auto_inject) | a-blk-off_ | aged task-003, aged task-004, fresh task-003, fresh task-004 | none | 8 of 12 | aged task-003: block (capture) in the control, tool:eidnara_search (capture) in the arm; aged task-004: block (capture) in the control, tool:eidnara_search (capture) in the arm; fresh task-003: block (capture) in the control, tool:eidnara_search (capture) in the arm; fresh task-004: block (capture) in the control, tool:eidnara_search (capture) in the arm |
| the block off (memory.auto_inject) | b-blk-off_ | aged task-003, aged task-004, fresh task-003, fresh task-004 | none | 8 of 12 | aged task-003: block (capture) in the control, tool:eidnara_search (capture) in the arm; aged task-004: block (capture) in the control, tool:eidnara_search (capture) in the arm; fresh task-003: block (capture) in the control, tool:eidnara_search (capture) in the arm; fresh task-004: block (capture) in the control, tool:eidnara_search (capture) in the arm |
| the search hint off (memory.auto_search) | a-hint-off | none | none | 12 of 12 |  |
| the search hint off (memory.auto_search) | b-hint-off | none | none | 12 of 12 |  |

All rows: the two agree on 146 of 156 task cells.
