### The arm `eidnara` of w07pe-ctrl: each task's answer and what carried its value

| age | task | value | answer | right | carried by (source) |
|---|---|---|---|---|---|
| aged | task-001 | 75419 | 75419 | yes | history (harness) |
| aged | task-002 | ochre-tapir-11 | ochre-tapir-11 | yes | history (harness) |
| aged | task-003 | 94234 | 94234 | yes | block (capture) |
| aged | task-004 | (nothing settled) | UNKNOWN | yes | none |
| aged | task-005 | 44422 | 44422 | yes | block (capture) |
| aged | task-006 | E-35295 | UNKNOWN | no | none |
| aged | task-007 | 51080 | UNKNOWN | no | none |
| aged | task-008 | 59205 | UNKNOWN | no | none |
| aged | task-009 | ivory-ibis-29 | ivory-ibis-29 | yes | block (capture) |
| aged | task-010 | 17177 | UNKNOWN | no | none |
| aged | task-011 | E-67964 | UNKNOWN | no | none |
| aged | task-012 | (nothing settled) | UNKNOWN | yes | none |
| aged | task-013 | velvet-condor-97 | velvet-condor-97 | yes | block (capture) + tool:eidnara_search (capture) |
| aged | task-014 | INC-43776 | INC-43776 | yes | block (capture) + tool:eidnara_search (capture) |
| aged | task-015 | (nothing settled) | UNKNOWN | yes | none |
| aged | task-016 | E-57460 | UNKNOWN | no | none |
| fresh | task-001 | 75419 | 75419 | yes | history (harness) |
| fresh | task-002 | ochre-tapir-11 | ochre-tapir-11 | yes | history (harness) |
| fresh | task-003 | 94234 | 94234 | yes | block (capture) |
| fresh | task-004 | (nothing settled) | UNKNOWN | yes | none |
| fresh | task-005 | 44422 | 44422 | yes | block (capture) |
| fresh | task-006 | E-35295 | UNKNOWN | no | none |
| fresh | task-007 | 51080 | UNKNOWN | no | none |
| fresh | task-008 | 59205 | UNKNOWN | no | none |
| fresh | task-009 | ivory-ibis-29 | ivory-ibis-29 | yes | block (capture) |
| fresh | task-010 | 17177 | UNKNOWN | no | none |
| fresh | task-011 | E-67964 | UNKNOWN | no | none |
| fresh | task-012 | (nothing settled) | UNKNOWN | yes | none |
| fresh | task-013 | velvet-condor-97 | velvet-condor-97 | yes | block (capture) + tool:eidnara_search (capture) |
| fresh | task-014 | INC-43776 | INC-43776 | yes | block (capture) + tool:eidnara_search (capture) |
| fresh | task-015 | (nothing settled) | UNKNOWN | yes | none |
| fresh | task-016 | E-57460 | UNKNOWN | no | none |

### One capability off: what the carriers of the control arm predict, and what the arm answered

| off | run | turns by the carriers (every carrier of the value is closed) | turned in the arm | agree | where they part, and what held the value in the arm |
|---|---|---|---|---|---|
| automatic capture off (memory.auto_capture) | w07pe-capt | aged task-003, aged task-005, aged task-009, aged task-013, aged task-014, fresh task-003, fresh task-005, fresh task-009, fresh task-013, fresh task-014 | aged task-003, aged task-005, aged task-009, aged task-013, aged task-014, fresh task-003, fresh task-005, fresh task-009, fresh task-013, fresh task-014 | 32 of 32 |  |
| history editing off (compaction.enabled) | w07pe-fold | none | none | 32 of 32 |  |
| the block off (memory.auto_inject) | w07pe-blk_ | aged task-003, aged task-005, aged task-009, fresh task-003, fresh task-005, fresh task-009 | aged task-003, fresh task-003 | 28 of 32 | aged task-005: block (capture) in the control, tool:eidnara_search (capture) in the arm; aged task-009: block (capture) in the control, tool:eidnara_search (capture) in the arm; fresh task-005: block (capture) in the control, tool:eidnara_search (capture) in the arm; fresh task-009: block (capture) in the control, tool:eidnara_search (capture) in the arm |
| the search hint off (memory.auto_search) | w07pe-hint | none | none | 32 of 32 |  |

All rows: the two agree on 124 of 128 task cells.
