### The arm `eidnara` of x-eidn-64_: each task's answer and what carried its value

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

A second run of the same arm (x-eidn-64b) gives the same answer and the same carriers on 12 of 12 tasks.

### One capability off: what the carriers of the control arm predict, and what the arm answered

| off | run | turns by the carriers (every carrier of the value is closed) | turned in the arm | agree | where they part, and what held the value in the arm |
|---|---|---|---|---|---|
| history editing off (compaction.enabled) | v-foff-64_ | aged task-002 | aged task-002 | 12 of 12 |  |
| history editing off (compaction.enabled) | v-foff-64b | aged task-002 | aged task-002 | 12 of 12 |  |
| the search hint off (memory.auto_search) | x-hoff-64_ | none | none | 12 of 12 |  |

All rows: the two agree on 36 of 36 task cells.
