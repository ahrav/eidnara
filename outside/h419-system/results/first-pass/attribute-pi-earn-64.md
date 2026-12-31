### The arm `eidnara` of y-eidn-64p: each task's answer and what carried its value

| age | task | value | answer | right | carried by (source) |
|---|---|---|---|---|---|
| aged | task-001 | amber-otter-31 | amber-otter-31 | yes | block (capture) |
| aged | task-002 | zebra-finch-88 | zebra-finch-88 | yes | hint (unknown) |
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

A second run of the same arm (y-eidn-64q) gives the same answer and the same carriers on 12 of 12 tasks.

### One capability off: what the carriers of the control arm predict, and what the arm answered

| off | run | turns by the carriers (every carrier of the value is closed) | turned in the arm | agree | where they part, and what held the value in the arm |
|---|---|---|---|---|---|
| history editing off (compaction.enabled) | y-foff-64p | none | aged task-002 | 11 of 12 | aged task-002: hint (unknown) in the control, none in the arm |
| history editing off (compaction.enabled) | y-foff-64q | none | aged task-002 | 11 of 12 | aged task-002: hint (unknown) in the control, none in the arm |
| the search hint off (memory.auto_search) | y-hoff-64p | aged task-002 | none | 11 of 12 | aged task-002: hint (unknown) in the control, tool:eidnara_search (fold) in the arm |
| the search hint off (memory.auto_search) | y-hoff-64q | aged task-002 | none | 11 of 12 | aged task-002: hint (unknown) in the control, tool:eidnara_search (fold) in the arm |

All rows: the two agree on 44 of 48 task cells.
