
## h318-invented-opencode-fresh


**The records' heads**

| | none | keyed | |
| --- | --- | --- | --- |
| head fixed.time.digest | a18887c8ac | a18887c8ac | = |
| head fixed.permissions.digest | 1f7fa27cbc | 1f7fa27cbc | = |
| head fixed.evidence.digest | 3fafd156a4 | 3fafd156a4 | = |
| head fixed.model.digest | cc58b7d0cc | cc58b7d0cc | = |
| head fixed.budget | 6c81d64b2c | 6c81d64b2c | = |
| head run (without work_turns) | {"sandbox":"off"} | {"sandbox":"off"} | = |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | keyed | |
| --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 14089, out 82, 54 ms, answer "UNSET" | calls 2+0p, tools 1, in 29108, out 234, 108 ms, OVER model calls, answer "4417" | differs |
| task-callsign | calls 1+0p, tools 0, in 14183, out 82, 53 ms, answer "UNSET" | calls 2+0p, tools 1, in 29599, out 236, 113 ms, OVER model calls, answer "amber-kestrel-63" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14278, out 82, 51 ms, answer "UNSET" | calls 2+0p, tools 1, in 30153, out 231, 112 ms, OVER model calls, answer "27184" | differs |
| task-pilot | calls 1+0p, tools 0, in 14375, out 82, 63 ms, answer "UNSET" | calls 2+0p, tools 1, in 30770, out 238, 96 ms, OVER model calls, answer "slate-otter-21" | differs |
| task-anchor | calls 1+0p, tools 0, in 14471, out 82, 66 ms, answer "UNSET" | calls 2+0p, tools 1, in 31290, out 233, 106 ms, OVER model calls, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14568, out 82, 52 ms, answer "60733" | calls 2+0p, tools 1, in 31732, out 233, 96 ms, OVER model calls, answer "60733" | differs |

**The clock**

| | none | keyed | |
| --- | --- | --- | --- |
| arm started (UTC) | 05:25:54.748 | 05:26:05.472 | differs |
| arm ended (UTC) | 05:26:05.456 | 05:26:16.407 | differs |
| arm lasted (s) | 10.7 | 10.9 | differs |
| driver's TZ at the arm's start | unset | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 64, 550 | 102, 502 | differs |
| time from a session's last turn to the next session's first (ms) | 4284 | 4310 | differs |
| span of the last session, first turn to last task (ms) | 698 | 945 | differs |

**The requests at the arm's gateways, by gateway and caller**

| | none | keyed | |
| --- | --- | --- | --- |
| main/title: requests, bytes | 2, 4876 | 2, 4876 | = |
| main/title: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/title: additionalModelRequestFields, other members | [null,[]] | [null,[]] | = |
| main/title: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/title: system as sent (distinct digests) | e93a9ac8ce | e93a9ac8ce | = |
| main/title: system without the arm's path, the port and the date | e93a9ac8ce | e93a9ac8ce | = |
| main/title: tools | none | none | = |
| main/main: requests, bytes | 20, 680798 | 26, 925692 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | 7fc4c373c3 | 7a34c17b3b | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | eeaf8988b9 | = |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,glob,grep,keyed_lookup,keyed_search,question,read,skill,task,todowrite,webfetch,write | differs |

**The processes below the driver while the arm lived**

| | none | keyed | |
| --- | --- | --- | --- |
| opencode.exe serve: processes seen | 2 | 2 | = |
| opencode.exe serve: exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | = |
| opencode.exe serve: cwd | <ARM>/work | <ARM>/work | = |
| opencode.exe serve: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| opencode.exe serve: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| git: processes seen | 1 | 1 | = |
| git: exe | /usr/bin/git | /usr/bin/git | = |
| git: cwd | <ARM>/work | <ARM>/work | = |
| git: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| git: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| bun keyed-server.ts: processes seen | (absent) | 2 | differs |
| bun keyed-server.ts: exe | (absent) | /usr/bin/bun | differs |
| bun keyed-server.ts: cwd | (absent) | <ARM>/work | differs |
| bun keyed-server.ts: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | differs |
| bun keyed-server.ts: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | differs |

**Their environment, where an arm differs (a value of the plain list, else #digest)**

| | none | keyed | |
| --- | --- | --- | --- |

60 of 60 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | keyed | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T05:25:59Z | 2026-12-30T05:26:09Z | differs |
| date_local | 2026-12-30T05:25:59+0000 | 2026-12-30T05:26:09+0000 | differs |
| env EIDNARA_LOG_PATH | #695c12d8a8e1aa74 | #c6e90bb6ace3aa5f | differs |
| env HOME | #bbfe19b3e7fd414b | #43c4f5cdcc35af78 | differs |
| env OPENCODE_CONFIG_DIR | #a4990c92d37e08ed | #a50a53819fca33f5 | differs |
| env OPENCODE_PID | #afd2f284b43f13ea | #ced0a87b04febd08 | differs |
| env PWD | #90c1322a31eefa7e | #c53429114176774c | differs |
| env XDG_CACHE_HOME | #ab5a84f744304725 | #377658e88e0a73d3 | differs |
| env XDG_CONFIG_HOME | #a4990c92d37e08ed | #a50a53819fca33f5 | differs |
| env XDG_DATA_HOME | #bcfcb1b6b78fe20d | #980488ac51c346ad | differs |
| env XDG_STATE_HOME | #6f1a6fb2b71170e0 | #fb1b52aa80a71a06 | differs |

72 of 83 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | keyed | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T05:26:04Z | 2026-12-30T05:26:15Z | differs |
| date_local | 2026-12-30T05:26:04+0000 | 2026-12-30T05:26:15+0000 | differs |
| env EIDNARA_LOG_PATH | #695c12d8a8e1aa74 | #c6e90bb6ace3aa5f | differs |
| env HOME | #bbfe19b3e7fd414b | #43c4f5cdcc35af78 | differs |
| env OPENCODE_CONFIG_DIR | #a4990c92d37e08ed | #a50a53819fca33f5 | differs |
| env OPENCODE_PID | #794734186a8a7491 | #1272ce3997a34a6f | differs |
| env PWD | #90c1322a31eefa7e | #c53429114176774c | differs |
| env XDG_CACHE_HOME | #ab5a84f744304725 | #377658e88e0a73d3 | differs |
| env XDG_CONFIG_HOME | #a4990c92d37e08ed | #a50a53819fca33f5 | differs |
| env XDG_DATA_HOME | #bcfcb1b6b78fe20d | #980488ac51c346ad | differs |
| env XDG_STATE_HOME | #6f1a6fb2b71170e0 | #fb1b52aa80a71a06 | differs |

71 of 82 rows are equal in every arm and are left out.

**The directories**

| | none | keyed | |
| --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin work | home keyed sbin work | differs |
| arm's root at its end: entries | 145 | 151 | differs |
| home at its end, two levels |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ | = |

## h318-invented-opencode-aged


**The records' heads**

| | none | keyed | |
| --- | --- | --- | --- |
| head fixed.time.digest | a18887c8ac | a18887c8ac | = |
| head fixed.permissions.digest | 1f7fa27cbc | 1f7fa27cbc | = |
| head fixed.evidence.digest | def36d2aa0 | def36d2aa0 | = |
| head fixed.model.digest | cc58b7d0cc | cc58b7d0cc | = |
| head fixed.budget | 6c81d64b2c | 6c81d64b2c | = |
| head run (without work_turns) | {"sandbox":"off"} | {"sandbox":"off"} | = |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | keyed | |
| --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 14088, out 82, 56 ms, answer "UNSET" | calls 2+0p, tools 1, in 29165, out 234, 108 ms, OVER model calls, answer "4417" | differs |
| task-callsign | calls 1+0p, tools 0, in 14183, out 82, 56 ms, answer "UNSET" | calls 2+0p, tools 1, in 29715, out 236, 110 ms, OVER model calls, answer "amber-kestrel-63" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14277, out 82, 53 ms, answer "UNSET" | calls 2+0p, tools 1, in 30269, out 231, 114 ms, OVER model calls, answer "27184" | differs |
| task-pilot | calls 1+0p, tools 0, in 14374, out 82, 65 ms, answer "UNSET" | calls 2+0p, tools 1, in 30887, out 238, 98 ms, OVER model calls, answer "slate-otter-21" | differs |
| task-anchor | calls 1+0p, tools 0, in 14470, out 82, 100 ms, answer "UNSET" | calls 2+0p, tools 1, in 31408, out 233, 108 ms, OVER model calls, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14567, out 82, 50 ms, answer "60733" | calls 2+0p, tools 1, in 31849, out 233, 95 ms, OVER model calls, answer "60733" | differs |

**The clock**

| | none | keyed | |
| --- | --- | --- | --- |
| arm started (UTC) | 05:26:16.423 | 05:26:35.545 | differs |
| arm ended (UTC) | 05:26:35.538 | 05:26:54.912 | differs |
| arm lasted (s) | 19.1 | 19.4 | differs |
| driver's TZ at the arm's start | unset | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 64, 340 | 100, 347 | differs |
| time from a session's last turn to the next session's first (ms) | 4248, 4206, 4308 | 4270, 4168, 4320 | differs |
| span of the last session, first turn to last task (ms) | 722 | 939 | differs |

**The requests at the arm's gateways, by gateway and caller**

| | none | keyed | |
| --- | --- | --- | --- |
| main/title: requests, bytes | 4, 9720 | 4, 9720 | = |
| main/title: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/title: additionalModelRequestFields, other members | [null,[]] | [null,[]] | = |
| main/title: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/title: system as sent (distinct digests) | e93a9ac8ce | e93a9ac8ce | = |
| main/title: system without the arm's path, the port and the date | e93a9ac8ce | e93a9ac8ce | = |
| main/title: tools | none | none | = |
| main/main: requests, bytes | 27, 910162 | 33, 1163156 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | a8b194b713 | f2e2a96c8b | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | eeaf8988b9 | = |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,glob,grep,keyed_lookup,keyed_search,question,read,skill,task,todowrite,webfetch,write | differs |

**The processes below the driver while the arm lived**

| | none | keyed | |
| --- | --- | --- | --- |
| opencode.exe serve: processes seen | 4 | 4 | = |
| opencode.exe serve: exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | = |
| opencode.exe serve: cwd | <ARM>/work | <ARM>/work | = |
| opencode.exe serve: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| opencode.exe serve: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| git: processes seen | 2 | 4 | differs |
| git: exe | /usr/bin/git | /usr/bin/git | = |
| git: cwd | <ARM>/work | <ARM>/work | = |
| git: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| git: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| unread: ENOENT: processes seen | 1 | (absent) | differs |
| unread: ENOENT: exe | unread: ENOENT | (absent) | differs |
| unread: ENOENT: cwd | <ARM>/work | (absent) | differs |
| unread: ENOENT: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | differs |
| unread: ENOENT: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | (absent) | differs |
| bun keyed-server.ts: processes seen | (absent) | 4 | differs |
| bun keyed-server.ts: exe | (absent) | /usr/bin/bun | differs |
| bun keyed-server.ts: cwd | (absent) | <ARM>/work | differs |
| bun keyed-server.ts: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | differs |
| bun keyed-server.ts: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | differs |

**Their environment, where an arm differs (a value of the plain list, else #digest)**

| | none | keyed | |
| --- | --- | --- | --- |

60 of 60 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | keyed | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T05:26:25Z | 2026-12-30T05:26:44Z | differs |
| date_local | 2026-12-30T05:26:25+0000 | 2026-12-30T05:26:44+0000 | differs |
| env EIDNARA_LOG_PATH | #1bbae28df86bef0c | #2ba62c01c6001117 | differs |
| env HOME | #db04309e10a94d00 | #08489266257507ca | differs |
| env OPENCODE_CONFIG_DIR | #c9d3d95320482d6a | #fce64443b9ca6ae5 | differs |
| env OPENCODE_PID | #afaecad6d4466e34 | #588567420bfa6852 | differs |
| env PWD | #97e26ce47506bfbc | #b12ff4515ad38359 | differs |
| env XDG_CACHE_HOME | #f0c2c994225d8fca | #3c20a54244c01c42 | differs |
| env XDG_CONFIG_HOME | #c9d3d95320482d6a | #fce64443b9ca6ae5 | differs |
| env XDG_DATA_HOME | #57ca1062e1d0f80f | #3495eea25325d4f7 | differs |
| env XDG_STATE_HOME | #614adc633eac419e | #1d2edd3a52eda378 | differs |

71 of 82 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | keyed | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T05:26:34Z | 2026-12-30T05:26:53Z | differs |
| date_local | 2026-12-30T05:26:34+0000 | 2026-12-30T05:26:53+0000 | differs |
| env EIDNARA_LOG_PATH | #1bbae28df86bef0c | #2ba62c01c6001117 | differs |
| env HOME | #db04309e10a94d00 | #08489266257507ca | differs |
| env OPENCODE_CONFIG_DIR | #c9d3d95320482d6a | #fce64443b9ca6ae5 | differs |
| env OPENCODE_PID | #12682a1ac4990b5e | #8f51764245a23861 | differs |
| env PWD | #97e26ce47506bfbc | #b12ff4515ad38359 | differs |
| env XDG_CACHE_HOME | #f0c2c994225d8fca | #3c20a54244c01c42 | differs |
| env XDG_CONFIG_HOME | #c9d3d95320482d6a | #fce64443b9ca6ae5 | differs |
| env XDG_DATA_HOME | #57ca1062e1d0f80f | #3495eea25325d4f7 | differs |
| env XDG_STATE_HOME | #614adc633eac419e | #1d2edd3a52eda378 | differs |

71 of 82 rows are equal in every arm and are left out.

**The directories**

| | none | keyed | |
| --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin work | home keyed sbin work | differs |
| arm's root at its end: entries | 67 | 70 | differs |
| home at its end, two levels |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ | = |
