
## h318-invented-opencode-fresh


**The records' heads**

| | eidnara | |
| --- | --- | --- |
| head fixed.time.digest | a18887c8ac | = |
| head fixed.permissions.digest | 1f7fa27cbc | = |
| head fixed.evidence.digest | 3fafd156a4 | = |
| head fixed.model.digest | cc58b7d0cc | = |
| head fixed.budget | 6e3397834a | = |
| head run (without work_turns) | {"sandbox":"off","search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":8}} | = |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | eidnara | |
| --- | --- | --- |
| task-interval | calls 1+1p, tools 0, in 22726, out 82, 90 ms, answer "4417" | = |
| task-callsign | calls 1+1p, tools 0, in 22825, out 87, 90 ms, answer "amber-kestrel-63" | = |
| task-cooldown | calls 1+1p, tools 0, in 22930, out 82, 90 ms, answer "27184" | = |
| task-pilot | calls 1+1p, tools 0, in 23033, out 86, 91 ms, answer "slate-otter-21" | = |
| task-anchor | calls 1+1p, tools 0, in 23139, out 82, 100 ms, answer "UNSET" | = |
| task-shards | calls 1+1p, tools 0, in 23241, out 82, 92 ms, answer "60733" | = |

**The clock**

| | eidnara | |
| --- | --- | --- |
| arm started (UTC) | 06:03:44.602 | = |
| arm ended (UTC) | 06:04:14.592 | = |
| arm lasted (s) | 30.0 | = |
| driver's TZ at the arm's start | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 867, 1756 | = |
| time from a session's last turn to the next session's first (ms) | 5250 | = |
| span of the last session, first turn to last task (ms) | 6949 | = |

**The requests at the arm's gateways, by gateway and caller**

| | eidnara | |
| --- | --- | --- |
| main/title: requests, bytes | 2, 4876 | = |
| main/title: inferenceConfig | {"maxTokens":4096} | = |
| main/title: additionalModelRequestFields, other members | [null,[]] | = |
| main/title: path | /model/invented.scripted-model-h318/converse-stream | = |
| main/title: system as sent (distinct digests) | e93a9ac8ce | = |
| main/title: system without the arm's path, the port and the date | e93a9ac8ce | = |
| main/title: tools | none | = |
| main/main: requests, bytes | 20, 1082753 | = |
| main/main: inferenceConfig | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | 69dd6236bf | = |
| main/main: system without the arm's path, the port and the date | aa65a64048 | = |
| main/main: tools | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | = |
| main/memory_capture: requests, bytes | 17, 218185 | = |
| main/memory_capture: inferenceConfig | {"maxTokens":4096} | = |
| main/memory_capture: additionalModelRequestFields, other members | [null,[]] | = |
| main/memory_capture: path | /model/invented.scripted-model-h318/converse-stream | = |
| main/memory_capture: system as sent (distinct digests) | 0844041acf 281c7e135b | = |
| main/memory_capture: system without the arm's path, the port and the date | 9781ab0f9a b922eea51c | = |
| main/memory_capture: tools | none | = |

**The processes below the driver while the arm lived**

| | eidnara | |
| --- | --- | --- |
| direct_host_fixture: processes seen | 1 | = |
| direct_host_fixture: exe | /data/tsw/checkout/target/debug/examples/direct_host_fixture | = |
| direct_host_fixture: cwd | /data/tsw/checkout | = |
| direct_host_fixture: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| direct_host_fixture: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | = |
| opencode.exe serve: processes seen | 2 | = |
| opencode.exe serve: exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | = |
| opencode.exe serve: cwd | <ARM>/work | = |
| opencode.exe serve: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| opencode.exe serve: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | = |
| git: processes seen | 1 | = |
| git: exe | /usr/bin/git | = |
| git: cwd | <ARM>/work | = |
| git: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| git: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | = |

**Their environment, where an arm differs (a value of the plain list, else #digest)**

| | eidnara | |
| --- | --- | --- |

117 of 117 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | eidnara | |
| --- | --- | --- |

84 of 84 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | eidnara | |
| --- | --- | --- |

83 of 83 rows are equal in every arm and are left out.

**The directories**

| | eidnara | |
| --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | = |
| arm's root at its end: top entries | eidnara.log home runtime sbin tmp work | = |
| arm's root at its end: entries | 8487 | = |
| home at its end, two levels |  .npm/ cache/ config/ data/ state/ | = |

## h318-invented-opencode-aged


**The records' heads**

| | eidnara | |
| --- | --- | --- |
| head fixed.time.digest | a18887c8ac | = |
| head fixed.permissions.digest | 1f7fa27cbc | = |
| head fixed.evidence.digest | def36d2aa0 | = |
| head fixed.model.digest | cc58b7d0cc | = |
| head fixed.budget | 6e3397834a | = |
| head run (without work_turns) | {"sandbox":"off","search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":9}} | = |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | eidnara | |
| --- | --- | --- |
| task-interval | calls 1+1p, tools 0, in 22787, out 82, 96 ms, answer "4417" | = |
| task-callsign | calls 1+1p, tools 0, in 22886, out 87, 97 ms, answer "amber-kestrel-63" | = |
| task-cooldown | calls 1+1p, tools 0, in 22991, out 82, 94 ms, answer "27184" | = |
| task-pilot | calls 1+1p, tools 0, in 23094, out 86, 91 ms, answer "slate-otter-21" | = |
| task-anchor | calls 1+1p, tools 0, in 23200, out 82, 92 ms, answer "UNSET" | = |
| task-shards | calls 1+1p, tools 0, in 23302, out 82, 92 ms, answer "60733" | = |

**The clock**

| | eidnara | |
| --- | --- | --- |
| arm started (UTC) | 06:04:14.872 | = |
| arm ended (UTC) | 06:04:58.472 | = |
| arm lasted (s) | 43.6 | = |
| driver's TZ at the arm's start | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 870, 1720 | = |
| time from a session's last turn to the next session's first (ms) | 5306, 5351, 5471 | = |
| span of the last session, first turn to last task (ms) | 6942 | = |

**The requests at the arm's gateways, by gateway and caller**

| | eidnara | |
| --- | --- | --- |
| main/title: requests, bytes | 4, 9720 | = |
| main/title: inferenceConfig | {"maxTokens":4096} | = |
| main/title: additionalModelRequestFields, other members | [null,[]] | = |
| main/title: path | /model/invented.scripted-model-h318/converse-stream | = |
| main/title: system as sent (distinct digests) | e93a9ac8ce | = |
| main/title: system without the arm's path, the port and the date | e93a9ac8ce | = |
| main/title: tools | none | = |
| main/main: requests, bytes | 27, 1461195 | = |
| main/main: inferenceConfig | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | bf800bf075 | = |
| main/main: system without the arm's path, the port and the date | aa65a64048 | = |
| main/main: tools | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | = |
| main/memory_capture: requests, bytes | 21, 272177 | = |
| main/memory_capture: inferenceConfig | {"maxTokens":4096} | = |
| main/memory_capture: additionalModelRequestFields, other members | [null,[]] | = |
| main/memory_capture: path | /model/invented.scripted-model-h318/converse-stream | = |
| main/memory_capture: system as sent (distinct digests) | 8799c0e6ba 4abc6239b6 d1f35084c2 ebbf166634 | = |
| main/memory_capture: system without the arm's path, the port and the date | f17101cab3 af74ee260c 317470ba0f 66c0c21287 | = |
| main/memory_capture: tools | none | = |

**The processes below the driver while the arm lived**

| | eidnara | |
| --- | --- | --- |
| direct_host_fixture: processes seen | 1 | = |
| direct_host_fixture: exe | /data/tsw/checkout/target/debug/examples/direct_host_fixture | = |
| direct_host_fixture: cwd | /data/tsw/checkout | = |
| direct_host_fixture: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| direct_host_fixture: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | = |
| opencode.exe serve: processes seen | 4 | = |
| opencode.exe serve: exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | = |
| opencode.exe serve: cwd | <ARM>/work | = |
| opencode.exe serve: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| opencode.exe serve: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | = |
| git: processes seen | 1 | = |
| git: exe | /usr/bin/git | = |
| git: cwd | <ARM>/work | = |
| git: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| git: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | = |

**Their environment, where an arm differs (a value of the plain list, else #digest)**

| | eidnara | |
| --- | --- | --- |

117 of 117 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | eidnara | |
| --- | --- | --- |

83 of 83 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | eidnara | |
| --- | --- | --- |

83 of 83 rows are equal in every arm and are left out.

**The directories**

| | eidnara | |
| --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | = |
| arm's root at its end: top entries | eidnara.log home runtime sbin tmp work | = |
| arm's root at its end: entries | 8575 | = |
| home at its end, two levels |  .npm/ cache/ config/ data/ state/ | = |
