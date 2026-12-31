### The arm `eidnara` of t-ctrl-a_o: each task's answer and what carried its value

| age | task | value | answer | right | carried by (source) |
|---|---|---|---|---|---|
| aged | task-001 | amber-otter-31 | amber-otter-31 | yes | block (capture) + summary (fold) |
| aged | task-002 | zebra-finch-88 | zebra-finch-88 | yes | summary (fold) |
| aged | task-003 | 41877 | 41877 | yes | block (capture) |
| aged | task-004 | 48213 | 48213 | yes | block (capture) |
| aged | task-005 | 60451 | UNKNOWN | no | none |
| aged | task-006 | (nothing settled) | UNKNOWN | yes | none |
| fresh | task-001 | amber-otter-31 | amber-otter-31 | yes | history (harness) |
| fresh | task-002 | zebra-finch-88 | zebra-finch-88 | yes | history (harness) |
| fresh | task-003 | 41877 | 41877 | yes | block (capture) |
| fresh | task-004 | 48213 | 48213 | yes | block (capture) |
| fresh | task-005 | 60451 | UNKNOWN | no | none |
| fresh | task-006 | (nothing settled) | UNKNOWN | yes | none |

### One capability off: what the carriers of the control arm predict, and what the arm answered

| off | run | turns by the carriers (every carrier of the value is closed) | turned in the arm | agree | where they part, and what held the value in the arm |
|---|---|---|---|---|---|
| automatic capture off (memory.auto_capture) | t-capt-off | aged task-003, aged task-004, fresh task-003, fresh task-004 | aged task-003, aged task-004, fresh task-003, fresh task-004 | 12 of 12 |  |
| memory writes off (no write in the history) | t-wrt-off_ | none | none | 12 of 12 |  |
| history editing off (compaction.enabled) | t-fold-off | aged task-002 | none | 11 of 12 | aged task-002: summary (fold) in the control, history (harness) in the arm |
| the block off (memory.auto_inject) | t-blk-off_ | aged task-003, aged task-004, fresh task-003, fresh task-004 | aged task-003, aged task-004, fresh task-003, fresh task-004 | 12 of 12 |  |
| the search hint off (memory.auto_search) | t-hint-off | none | none | 12 of 12 |  |

All rows: the two agree on 59 of 60 task cells.
