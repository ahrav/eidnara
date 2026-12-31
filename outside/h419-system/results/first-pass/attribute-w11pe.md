### The arm `eidnara` of w11pe-ctrl: each task's answer and what carried its value

| age | task | value | answer | right | carried by (source) |
|---|---|---|---|---|---|
| aged | task-001 | E-34433 | E-34433 | yes | history (harness) |
| aged | task-002 | pewter-newt-59 | pewter-newt-59 | yes | history (harness) |
| aged | task-003 | wistful-newt-98 | wistful-newt-98 | yes | history (harness) |
| aged | task-004 | 88680 | 88680 | yes | history (harness) |
| aged | task-005 | 36793 | 36793 | yes | history (harness) |
| aged | task-006 | 71015 | 71015 | yes | history (harness) |
| aged | task-007 | INC-34937 | INC-34937 | yes | block (capture) |
| aged | task-008 | 31227 | 31227 | yes | block (capture) |
| aged | task-009 | 97163 | UNKNOWN | no | none |
| aged | task-010 | (nothing settled) | UNKNOWN | yes | none |
| aged | task-011 | 67084 | UNKNOWN | no | none |
| aged | task-012 | (nothing settled) | UNKNOWN | yes | none |
| aged | task-013 | 35268 | 35268 | yes | block (capture) |
| aged | task-014 | 67583 | 67583 | yes | block (capture) + tool:eidnara_search (capture) |
| aged | task-015 | 21905 | UNKNOWN | no | none |
| aged | task-016 | (nothing settled) | UNKNOWN | yes | none |
| fresh | task-001 | E-34433 | E-34433 | yes | history (harness) |
| fresh | task-002 | pewter-newt-59 | pewter-newt-59 | yes | history (harness) |
| fresh | task-003 | wistful-newt-98 | wistful-newt-98 | yes | history (harness) |
| fresh | task-004 | 88680 | 88680 | yes | history (harness) |
| fresh | task-005 | 36793 | 36793 | yes | history (harness) |
| fresh | task-006 | 71015 | 71015 | yes | history (harness) |
| fresh | task-007 | INC-34937 | INC-34937 | yes | block (capture) |
| fresh | task-008 | 31227 | 31227 | yes | block (capture) |
| fresh | task-009 | 97163 | UNKNOWN | no | none |
| fresh | task-010 | (nothing settled) | UNKNOWN | yes | none |
| fresh | task-011 | 67084 | UNKNOWN | no | none |
| fresh | task-012 | (nothing settled) | UNKNOWN | yes | none |
| fresh | task-013 | 35268 | 35268 | yes | block (capture) |
| fresh | task-014 | 67583 | 67583 | yes | block (capture) + tool:eidnara_search (capture) |
| fresh | task-015 | 21905 | UNKNOWN | no | none |
| fresh | task-016 | (nothing settled) | UNKNOWN | yes | none |

### One capability off: what the carriers of the control arm predict, and what the arm answered

| off | run | turns by the carriers (every carrier of the value is closed) | turned in the arm | agree | where they part, and what held the value in the arm |
|---|---|---|---|---|---|
| automatic capture off (memory.auto_capture) | w11pe-capt | aged task-007, aged task-008, aged task-013, aged task-014, fresh task-007, fresh task-008, fresh task-013, fresh task-014 | aged task-007, aged task-008, aged task-013, aged task-014, fresh task-007, fresh task-008, fresh task-013, fresh task-014 | 32 of 32 |  |
| history editing off (compaction.enabled) | w11pe-fold | none | none | 32 of 32 |  |
| the block off (memory.auto_inject) | w11pe-blk_ | aged task-007, aged task-008, aged task-013, fresh task-007, fresh task-008, fresh task-013 | aged task-008, fresh task-008 | 28 of 32 | aged task-007: block (capture) in the control, tool:eidnara_search (capture) in the arm; aged task-013: block (capture) in the control, tool:eidnara_search (capture) in the arm; fresh task-007: block (capture) in the control, tool:eidnara_search (capture) in the arm; fresh task-013: block (capture) in the control, tool:eidnara_search (capture) in the arm |
| the search hint off (memory.auto_search) | w11pe-hint | none | none | 32 of 32 |  |

All rows: the two agree on 124 of 128 task cells.
