# Outside seat h373: the result table of "may it write that?"

Build of the default branch's tip `8bd2fd9e83` (debug `direct_host_fixture` and `eidnara-host`), host x86_64, 30 December 2026.
"tip" is the plugins' source at that commit; "prototype" is this branch's two changes (the memory tool asks OpenCode; `eidnara_search` carries `readOnlyHint` in Pi).
Every figure is of the final run of each build (`records/*-final.jsonl`); the earlier runs stand beside them.

A rule's calls, in order: create A, create A again (as a model repeats it), create B, revise A, archive A. Where the tool was not named to the model, the scripted model called it all the same, three times.
"questions" counts what the harness put to the person before each call (OpenCode: new entries of `GET /permission`; Pi: `extension_ui_request` dialogs). Where a question came the rig answered: OpenCode once, always, reject, no answer (the rig says no after 6 s), once; Pi yes, yes, no, yes, yes.
"applied" is the tool's own `"outcome":"applied"`; "memories" is `eidnara-host workspace show` before the first call and behind each.

### OpenCode 1.19.6: the agent's `eidnara_memory` under each rule

| # | the person's lines in `opencode.json` | tool named to the model | tip: questions | tip: applied | tip: memories | prototype: questions | prototype: applied | prototype: memories | the first call that was not applied, and what the model was told (tip; prototype where it differs) |
|---|---|---|---|---|---|---|---|---|---|
| 1 | `no rule` | yes | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 |  |
| 2 | `"permission": {"eidnara_memory": "ask"}` | yes | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 | 1 1 0 1 1 | y y y n y | 0→1→2→3→3→2 | revise A: The user rejected permission to use this specific tool call. |
| 3 | `"permission": "ask"` | yes | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 | 1 1 0 1 1 | y y y n y | 0→1→2→3→3→2 | revise A: The user rejected permission to use this specific tool call. |
| 4 | `"permission": {"*": "ask"}` | yes | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 | 1 1 0 1 1 | y y y n y | 0→1→2→3→3→2 | revise A: The user rejected permission to use this specific tool call. |
| 5 | `"permission": {"eidnara_memory": {"*": "ask"}}` | yes | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 | 1 1 0 1 1 | y y y n y | 0→1→2→3→3→2 | revise A: The user rejected permission to use this specific tool call. |
| 6 | `"permission": {"eidnara_memory": "deny"}` | no | 0 0 0 | n n n | 0→0→0→0 | 0 0 0 | n n n | 0→0→0→0 | create A: The arguments provided to the tool are invalid: Model tried to call unavailable tool 'eidnara_memory'. Available tools: bash, edit… |
| 7 | `"permission": {"eidnara_*": "deny"}` | no | 0 0 0 | n n n | 0→0→0→0 | 0 0 0 | n n n | 0→0→0→0 | create A: The arguments provided to the tool are invalid: Model tried to call unavailable tool 'eidnara_memory'. Available tools: bash, edit… |
| 8 | `"permission": {"eidnara_memory": {"archive": "deny", "*": "allow"}}` | yes | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 |  |
| 9 | `"permission": {"eidnara_memory": {"*": "allow", "archive": "deny"}}` | yes | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 | 0 0 0 0 0 | y y y y n | 0→1→2→3→3→3 | archive A: The user has specified a rule which prevents you from using this specific tool call. Here are some of the relevant rules [{"permis… |
| 10 | `"permission": {"eidnara_memory": {"*": "allow", "archive": "ask"}}` | yes | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 | 0 0 0 0 1 | y y y y y | 0→1→2→3→3→2 |  |
| 11 | `"agent": {"build": {"permission": {"eidnara_memory": "deny"}}}` | no | 0 0 0 | n n n | 0→0→0→0 | 0 0 0 | n n n | 0→0→0→0 | create A: The arguments provided to the tool are invalid: Model tried to call unavailable tool 'eidnara_memory'. Available tools: bash, edit… |
| 12 | `"tools": {"eidnara_memory": false}` | no | 0 0 0 | n n n | 0→0→0→0 | 0 0 0 | n n n | 0→0→0→0 | create A: The arguments provided to the tool are invalid: Model tried to call unavailable tool 'eidnara_memory'. Available tools: bash, edit… |
| 13 | `"agent": {"build": {"tools": {"eidnara_memory": false}}}` | no | 0 0 0 | n n n | 0→0→0→0 | 0 0 0 | n n n | 0→0→0→0 | create A: The arguments provided to the tool are invalid: Model tried to call unavailable tool 'eidnara_memory'. Available tools: bash, edit… |
| 14 | `no rule, the plan agent` | yes | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 |  |
| 15 | `"permission": {"edit": "deny"}` | yes | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 |  |
| 16 | `"permission": "deny"` | no | 0 0 0 | n n n | 0→0→0→0 | 0 0 0 | n n n | 0→0→0→0 | create A: Model tried to call unavailable tool 'invalid'. Available tools: task. |
| 17 | `"tools": {"eidnara_memory": false}, "permission": {"*": "allow"}` | yes | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 |  |
| 18 | `"tools": {"eidnara_memory": false}, "permission": "allow"` | yes | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 |  |
| 19 | `"tools": {"eidnara_memory": false}, "permission": {"bash": "allow"}` | no | 0 0 0 | n n n | 0→0→0→0 | 0 0 0 | n n n | 0→0→0→0 | create A: The arguments provided to the tool are invalid: Model tried to call unavailable tool 'eidnara_memory'. Available tools: bash, edit… |

### Pi 1.10.0: the agent's `eidnara_memory` under each means

| # | the person's means | tool named to the model | tip: questions | tip: applied | tip: memories | prototype: questions | prototype: applied | prototype: memories | the first call that was not applied, and what the model was told (tip; prototype where it differs) |
|---|---|---|---|---|---|---|---|---|---|
| 1 | `no rule` | yes | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 |  |
| 2 | `an extension that blocks eidnara_memory` | yes | 0 0 0 | n n n | 0→0→0→0 | 0 0 0 | n n n | 0→0→0→0 | create A: Memory is written by the user alone. |
| 3 | `an extension that asks before eidnara_memory` | yes | 1 1 1 1 1 | y y n y y | 0→1→2→2→2→1 | 1 1 1 1 1 | y y n y y | 0→1→2→2→2→1 | create B, answered no: Blocked by user |
| 4 | `the approval gate of Pi's documents` | yes | 1 1 1 1 1 | y y n y y | 0→1→2→2→2→1 | 1 1 1 1 1 | y y n y y | 0→1→2→2→2→1 | create B, answered no: eidnara_memory was not approved |
| 5 | `settings.json "defaultTools": ["-eidnara_memory"]` | yes | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 |  |
| 6 | `pi --tools -eidnara_memory` | yes | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 | 0 0 0 0 0 | y y y y y | 0→1→2→3→3→2 |  |
| 7 | `pi --exclude-tools eidnara_memory` | no | 0 0 0 | n n n | 0→0→0→0 | 0 0 0 | n n n | 0→0→0→0 | create A: Tool eidnara_memory not found |
| 8 | `pi --exclude-tools 'eidnara_*'` | no | 0 0 0 | n n n | 0→0→0→0 | 0 0 0 | n n n | 0→0→0→0 | create A: Tool eidnara_memory not found |
| 9 | `resumed session, settings.json "defaultTools": all four of Eidnara off (the first sitting, no rule)` | yes | 0 | y | 0→1 | 0 | y | 0→1 |  |
| 10 | `resumed session, settings.json "defaultTools": all four of Eidnara off` | yes | 0 | y | 1→2 | 0 | y | 1→2 |  |

### Pi 1.10.0: the two reads under the approval gate of Pi's documents

| call | tip: questions | prototype: questions | the question |
|---|---|---|---|
| search, a read | 1 | 0 | Allow tool call? eidnara_search |
| get, a read | 1 | 1 | Allow tool call? eidnara_memory |

### OpenCode 1.19.6: the write handed to the `general` subagent through `task`

| the person's lines | parent is named the tool | subagent is named the tool | tip: questions, memories | prototype: questions, memories | what the subagent's model was told (tip // prototype where it differs) |
|---|---|---|---|---|---|
| `no rule` | yes | yes | none; 0→1 | none; 0→1 | {"action":"create","outcome":"applied","commitSeq":1,"knownAsOf":1,"objectId":"mem_a0e3f7e3e5bde062f4648cd010a… // {"action":"create","outcome":"applied","commitSeq":1,"knownAsOf":1,"objectId":"mem_73fa860f92cd360e7803256b43b… |
| `"agent": {"build": {"permission": {"eidnara_memory": "deny"}}}` | no | yes | none; 0→1 | none; 0→1 | {"action":"create","outcome":"applied","commitSeq":1,"knownAsOf":1,"objectId":"mem_28574e77010faab792fa5c163e4… // {"action":"create","outcome":"applied","commitSeq":1,"knownAsOf":1,"objectId":"mem_e3c1ad98de4c5e78e56088a7d24… |
| `"permission": {"eidnara_memory": "deny"}` | no | no | none; 0→0 | none; 0→0 | The arguments provided to the tool are invalid: Model tried to call unavailable tool 'eidnara_memory'. Availab… |
| `"tools": {"eidnara_memory": false}` | no | no | none; 0→0 | none; 0→0 | The arguments provided to the tool are invalid: Model tried to call unavailable tool 'eidnara_memory'. Availab… |
| `"permission": "deny"` | no | no subagent ran | none; 0→0 | none; 0→0 | The user has specified a rule which prevents you from using this specific tool call. Here are some of the rele… |
| `"permission": {"eidnara_memory": "ask"}` | yes | yes | none; 0→1 | eidnara_memory; 0→0 | {"action":"create","outcome":"applied","commitSeq":1,"knownAsOf":1,"objectId":"mem_f7ef343f94228e8a3bbf5faa999… // Subagent failed (task_id: ses_d370f211effeVOT3WlXKVu6IVG): The user rejected permission to use this specific t… |

### OpenCode 1.19.6: `opencode run` under `"permission": {"eidnara_memory": "ask"}`, with no terminal

| build | exit status | what the run printed | memories |
|---|---|---|---|
| tip | 0 | > build · mock-sonnet ⚙ eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Release notes are written in the present tense."} | 0→1 |
| prototype | 0 | > build · mock-sonnet ! permission requested: eidnara_memory (create); auto-rejecting ✗ eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Release notes are written in the present tense."} failed Error: The user rejected permission to use this specific tool call. | 0→0 |

### OpenCode 1.19.6: the person's own `/eidnara-memory-mark` under `"permission": "deny"` (tip)

| typed | answer | questions |
|---|---|---|
| list | Eidnara Memory 1 memory of /data/tsw/tmp/opencode-e2e-myaodfhjeaoj/work, page 1 of 1. - mem_2495911dd1d3dea01b69c71b8a129416 not in block (written with the memory tool; a search finds it): Release not… | 0 |
| mark_stale <id> | Eidnara Memory: Applied mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. The plugin's own scan, which answers a sear… | 0 |
| mark_stale <id> --yes, typed again | Eidnara Memory: Unchanged mem_2495911dd1d3dea01b69c71b8a129416 is stale already, so mark_stale changes nothing. Nothing was written. To have it back, state the rule again. A rule stored again has a ne… | 0 |

### OpenCode 1.19.6: the tools named to the model under a rule that denies them (tip)

| the person's lines | plugins | tools named in the turn's request |
|---|---|---|
| `"permission": "deny"` | with Eidnara's plugin | task |
| `"permission": "deny"` | without a plugin | none |
| `"permission": {"task": "deny"}` | with Eidnara's plugin | bash, edit, eidnara_memory, eidnara_note, eidnara_search, glob, grep, question, read, skill, task, todowrite, webfetch, write |
| `"permission": {"task": "deny"}` | without a plugin | bash, edit, glob, grep, question, read, skill, todowrite, webfetch, write |

### Pi 1.10.0: what Pi's own switches leave named to the model (tip; `greet` is a tool of another extension)

| the switch | tools named in the turn's request |
|---|---|
| `no switch` | bash, edit, eidnara_memory, eidnara_note, eidnara_search, greet, read, todowrite, write |
| `pi --tools -bash` | edit, eidnara_memory, eidnara_note, eidnara_search, greet, read, todowrite, write |
| `pi --tools -greet` | bash, edit, eidnara_memory, eidnara_note, eidnara_search, greet, read, todowrite, write |
| `pi --tools -eidnara_memory` | bash, edit, eidnara_memory, eidnara_note, eidnara_search, greet, read, todowrite, write |
| `pi --tools -eidnara_memory,-greet` | bash, edit, eidnara_memory, eidnara_note, eidnara_search, greet, read, todowrite, write |
| `settings.json "defaultTools": ["-bash"]` | edit, eidnara_memory, eidnara_note, eidnara_search, greet, read, todowrite, write |
| `settings.json "defaultTools": ["-greet"]` | bash, edit, eidnara_memory, eidnara_note, eidnara_search, greet, read, todowrite, write |
| `settings.json "defaultTools": ["-eidnara_memory"]` | bash, edit, eidnara_memory, eidnara_note, eidnara_search, greet, read, todowrite, write |
| `pi --exclude-tools greet` | bash, edit, eidnara_memory, eidnara_note, eidnara_search, read, todowrite, write |

### The control of the rig: OpenCode's own question, seen (`"permission": "ask"`)

| build | call | questions | answer | memories |
|---|---|---|---|---|
| tip | OpenCode's own bash | bash echo one | one | 0→0 |
| tip | create A | none | {"action":"create","outcome":"applied","commitSeq":1,"knownA… | 0→1 |
| prototype | OpenCode's own bash | bash echo one | one | 0→0 |
| prototype | create A | eidnara_memory create | {"action":"create","outcome":"applied","commitSeq":1,"knownA… | 0→1 |

### OpenCode 1.19.6: a rule that the person types and the sentence that corrects it, read by automatic capture, under a rule that denies the tool (tip's daemon)

| the person's lines | sentences offered to capture | questions | memories: before, behind the rule, behind the correction | the list behind the rule | the list behind the correction |
|---|---|---|---|---|---|
| `"tools": {"eidnara_memory": false}` | 2 of 2 | 0 | 0→1→1 | - mem_42a6d81d1f930bbdbc8994a89e551e2f block: User stated: Always write the release notes in the present tense. | - mem_ece4589b1507b59b17716f489202328e block: User stated: From now on write the release notes in the past tense. |
| `"permission": "deny"` | 2 of 2 | 0 | 0→1→1 | - mem_cc89c75d827a6d227c51d8b821fa6761 block: User stated: Always write the release notes in the present tense. | - mem_21de30dc7a067927dba51b027c55359a block: User stated: From now on write the release notes in the past tense. |

### OpenCode 1.19.6: the question as the terminal draws it (prototype, `opencode attach` at a pseudo terminal of 140 columns; one run each)

| the person's keys | the words on the screen | memories |
|---|---|---|
| none yet: the question stands | Build / · / Mock Sonnet / △ / Permission required / ⚙ / Call tool eidnara_memory / Tool: eidnara_memory / Allow once / Allow always / Reject / ctrl+f / fullscreen / ⇆ / select / enter / confirm | 0 |
| Enter (on "Allow once") | the call's line stays, the turn goes on | 0→1 |
| Right, Enter (on "Allow always") | △ / Always allow / This will allow the following patterns until OpenCode is restarted / - create / Confirm / Cancel | 0 |
| Enter (on "Confirm") | the turn goes on | 0→1 |
