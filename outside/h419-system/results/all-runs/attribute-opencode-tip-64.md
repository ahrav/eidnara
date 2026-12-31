### The arm `eidnara` of z-eidn-64_: each task's answer and what carried its value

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
| history editing off (compaction.enabled) | v-foff-64t | aged task-002 | aged task-001, aged task-002 | 11 of 12 | aged task-001: block (capture) + summary (fold) in the control, none in the arm |
| the search hint off (memory.auto_search) | z-hoff-64_ | none | none | 12 of 12 |  |

All rows: the two agree on 23 of 24 task cells.
