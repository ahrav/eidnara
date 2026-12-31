| slip | what the person wrote | wants off | took (Pi / OpenCode where they part) | extraction requests Pi / OpenCode | summaries Pi / OpenCode | block bytes in the 2nd, 4th session | Eidnara tools offered | went beside it | Pi: notices of the file in 4 starts | doctor PASS/WARN/FAIL, Pi | doctor, OpenCode |
|---|---|---|---|---|---|---|---|---|---|---|---|
| none | `(nothing)` | nothing | - | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 8/0/0 | 10/0/0 |
| ok-cap | `memory: "auto_capture": false` | capture | yes | 0 / 0 | 4 / 3 | 0, 0 | 4 | - | 0 | 8/0/0 | 10/0/0 |
| t-cap-str | `memory: "auto_capture": "false"` | capture | yes | 0 / 0 | 4 / 3 | 0, 0 | 4 | - | 0 | 7/2/0 | 9/2/0 |
| t-cap-num | `memory: "auto_capture": 0` | capture | yes | 0 / 0 | 4 / 3 | 0, 0 | 4 | - | 0 | 7/2/0 | 9/2/0 |
| o-cap | `memory: "auto_capture": { "enabled": false }` | capture | yes | 0 / 0 | 4 / 3 | 0, 0 | 4 | - | 0 | 7/2/0 | 9/2/0 |
| d-cap-first | `"memory": { "auto_capture": false } (a second block, ahead of setup's)` | capture | NO | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 7/1/0 | 9/1/0 |
| d-cap-last | `"memory": { "auto_capture": false } (a second block, behind setup's)` | capture | yes | 0 / 0 | 4 / 3 | 0, 0 | 4 | - | 0 | 7/1/0 | 9/1/0 |
| f-json | `eidnara.json beside setup's eidnara.jsonc: { "memory": { "auto_capture": false } }` | capture | NO | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 8/0/0 | 10/0/0 |
| f-proj-cap | `.eidnara/eidnara.jsonc of the project: { "memory": { "auto_capture": false } }` | capture | yes | 0 / 0 | 4 / 3 | 0, 0 | 4 | - | 0 | 9/0/0 | 12/0/0 |
| s-comma | `memory: "auto_capture": false with no comma behind it` | capture | memory off whole | 0 / 0 | 0 / 0 | 0, 0 | 3 | summaries, the edit, explicit memory, search of stored memories | 2 | 6/4/1 | 7/5/2 |
| s-bom | `memory: "auto_capture": false, the file saved with a byte order mark` | capture | yes | 0 / 0 | 4 / 3 | 0, 0 | 4 | - | 0 | 8/0/0 | 10/0/0 |
| s-word | `memory: "auto_capture": False` | capture | memory off whole | 0 / 0 | 0 / 0 | 0, 0 | 3 | summaries, the edit, explicit memory, search of stored memories | 2 | 6/4/1 | 7/5/2 |
| ok-inj | `memory: "auto_inject": { "enabled": false }` | the block | yes | 25 / 29 | 4 / 3 | 0, 0 | 4 | - | 0 | 8/0/0 | 10/0/0 |
| t-inj-str | `memory: "auto_inject": { "enabled": "false" }` | the block | NO | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 7/1/0 | 9/1/0 |
| t-inj-str-r2 | `memory: "auto_inject": { "enabled": "false" }` | the block | NO | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 7/1/0 | 9/1/0 |
| t-inj-num | `memory: "auto_inject": { "enabled": 0 }` | the block | NO | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 7/1/0 | 9/1/0 |
| o-inj | `memory: "auto_inject": false` | the block | NO | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 7/1/0 | 9/1/0 |
| o-inj-r2 | `memory: "auto_inject": false` | the block | NO | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 7/1/0 | 9/1/0 |
| u-inj | `memory: "auto_inject": { "enable": false }` | the block | all of Eidnara off | 0 / 0 | 0 / 0 | 0, 0 | 0 | the two tools, capture, the block, summaries, the edit | 1 | 7/0/1 | 8/1/2 |
| d-inj-first | `"memory": { "auto_inject": { "enabled": false } } (a second block, ahead of setup's)` | the block | NO | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 7/1/0 | 9/1/0 |
| f-proj-inj | `.eidnara/eidnara.jsonc of the project: { "memory": { "auto_inject": { "enabled": false } } }` | the block | NO | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 8/1/0 | 11/1/0 |
| ok-hint | `memory: "auto_search": { "enabled": false }` | the hint | not shown by a run | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 8/0/0 | 10/0/0 |
| t-hint-str | `memory: "auto_search": { "enabled": "false" }` | the hint | not shown by a run | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 7/2/0 | 9/2/0 |
| o-hint | `memory: "auto_search": false` | the hint | not shown by a run | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 7/2/0 | 9/2/0 |
| u-hint | `memory: "auto_search": { "enable": false }` | the hint | all of Eidnara off | 0 / 0 | 0 / 0 | 0, 0 | 0 | the two tools, capture, the block, summaries, the edit | 1 | 7/0/1 | 8/1/2 |
| f-proj-hint | `.eidnara/eidnara.jsonc of the project: { "memory": { "auto_search": { "enabled": false } } }` | the hint | not shown by a run | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 9/0/0 | 12/0/0 |
| ok-win | `"compaction": { "enabled": false }` | summaries and the edit | yes | 29 / 31 | 0 / 0 | 586, 693 | 3 | - | 0 | 8/0/0 | 10/0/0 |
| ok-win-r2 | `"compaction": { "enabled": false }` | summaries and the edit | yes | 29 / 32 | 0 / 0 | 586, 693 | 3 | - | 0 | 8/0/0 | 10/0/0 |
| t-win-str | `"compaction": { "enabled": "false" }` | summaries and the edit | yes | 0 / 0 | 0 / 0 | 0, 0 | 3 | capture | 1 | 7/2/0 | 8/3/1 |
| t-win-str-r2 | `"compaction": { "enabled": "false" }` | summaries and the edit | yes | 0 / 0 | 0 / 0 | 0, 0 | 3 | capture | 1 | 7/2/0 | 8/3/1 |
| t-win-num | `"compaction": { "enabled": 0 }` | summaries and the edit | yes | 0 / 0 | 0 / 0 | 0, 0 | 3 | capture | 1 | 7/2/0 | 8/3/1 |
| o-win | `"compaction": false` | summaries and the edit | yes | 0 / 0 | 0 / 0 | 0, 0 | 3 | capture | 1 | 7/2/0 | 8/3/1 |
| p-win | `"compaction": { "disable": true }` | summaries and the edit | all of Eidnara off | 0 / 0 | 0 / 0 | 0, 0 | 0 | the two tools, capture, the block, summaries, the edit | 1 | 7/0/1 | 8/1/2 |
| f-proj-win | `.eidnara/eidnara.jsonc of the project: { "compaction": { "enabled": false } }` | summaries and the edit | NO | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 8/1/0 | 11/1/0 |
| ok-sum | `history_summarizer: "disable": true` | the summarizer (summaries, capture) | yes | 0 / 0 | 0 / 0 | 0, 0 | 3 | - | 1 | 8/0/0 | 10/0/0 |
| t-sum-str | `history_summarizer: "disable": "true"` | the summarizer (summaries, capture) | yes | 0 / 0 | 0 / 0 | 0, 0 | 3 | - | 1 | 7/2/0 | 8/3/1 |
| t-sum-num | `history_summarizer: "disable": 1` | the summarizer (summaries, capture) | yes | 0 / 0 | 0 / 0 | 0, 0 | 3 | - | 1 | 7/2/0 | 8/3/1 |
| o-sum | `"history_summarizer": false (in the place of setup's block)` | the summarizer (summaries, capture) | yes | 0 / 0 | 0 / 0 | 0, 0 | 3 | - | 1 | 7/2/0 | 8/3/1 |
| p-sum | `history_summarizer: "enabled": false` | the summarizer (summaries, capture) | all of Eidnara off | 0 / 0 | 0 / 0 | 0, 0 | 0 | the two tools, capture, the block, summaries, the edit | 1 | 7/0/1 | 8/1/2 |
| d-sum-first | `"history_summarizer": { "disable": true } (a second block, ahead of setup's)` | the summarizer (summaries, capture) | NO | 25 / 28 | 4 / 3 | 586, 693 | 4 | - | 0 | 7/1/0 | 9/1/0 |
| f-proj-sum | `.eidnara/eidnara.jsonc of the project: { "history_summarizer": { "disable": true } }` | the summarizer (summaries, capture) | NO | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 8/1/0 | 11/1/0 |
| none-r2 | `(nothing)` | nothing | - | 25 / 29 | 4 / 3 | 586, 693 | 4 | - | 0 | 8/0/0 | 10/0/0 |
| t-inj-str-fix | `memory: "auto_inject": { "enabled": "false" }` | the block | yes | 25 / 29 | 4 / 3 | 0, 0 | 4 | - | 0 | 7/1/0 | 9/1/0 |
| t-win-str-fix | `"compaction": { "enabled": "false" }` | summaries and the edit | yes | 24 / 26 | 0 / 0 | 586, 693 | 3 | - | 1 | 7/2/0 | 8/3/1 |
