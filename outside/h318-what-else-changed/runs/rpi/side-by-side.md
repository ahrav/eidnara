
## h318-invented-pi-fresh


**The records' heads**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| head fixed.time.digest | a18887c8ac | a18887c8ac | a18887c8ac | a18887c8ac | = |
| head fixed.permissions.digest | 39ab1885b6 | 39ab1885b6 | 39ab1885b6 | 39ab1885b6 | = |
| head fixed.evidence.digest | 3fafd156a4 | 3fafd156a4 | 3fafd156a4 | 3fafd156a4 | = |
| head fixed.model.digest | cc58b7d0cc | cc58b7d0cc | cc58b7d0cc | cc58b7d0cc | = |
| head fixed.budget | 6e3397834a | 6e3397834a | 6e3397834a | 6e3397834a | = |
| head run (without work_turns) | {"sandbox":"off"} | {"sandbox":"off"} | {"sandbox":"off","search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":8}} | {"sandbox":"off","search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":0}} | differs |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 3063, out 82, 15 ms, answer "UNSET" | calls 2+0p, tools 1, in 7028, out 237, 31 ms, answer "4417" | calls 1+1p, tools 0, in 9101, out 82, 89 ms, answer "4417" | calls 1+0p, tools 0, in 8176, out 82, 64 ms, answer "UNSET" | differs |
| task-callsign | calls 1+0p, tools 0, in 3158, out 82, 11 ms, answer "UNSET" | calls 2+0p, tools 1, in 7539, out 239, 30 ms, answer "amber-kestrel-63" | calls 1+1p, tools 0, in 9200, out 87, 91 ms, answer "amber-kestrel-63" | calls 1+0p, tools 0, in 8275, out 82, 54 ms, answer "UNSET" | differs |
| task-cooldown | calls 1+0p, tools 0, in 3253, out 82, 18 ms, answer "UNSET" | calls 2+0p, tools 1, in 8115, out 234, 32 ms, answer "27184" | calls 1+1p, tools 0, in 9305, out 82, 78 ms, answer "27184" | calls 1+0p, tools 0, in 8375, out 82, 53 ms, answer "UNSET" | differs |
| task-pilot | calls 1+0p, tools 0, in 3350, out 82, 13 ms, answer "UNSET" | calls 2+0p, tools 1, in 8753, out 240, 26 ms, answer "slate-otter-21" | calls 1+1p, tools 0, in 9408, out 86, 85 ms, answer "slate-otter-21" | calls 1+0p, tools 0, in 8478, out 82, 44 ms, answer "UNSET" | differs |
| task-anchor | calls 1+0p, tools 0, in 3446, out 82, 8 ms, answer "UNSET" | calls 2+0p, tools 1, in 9294, out 235, 22 ms, answer "UNSET" | calls 1+1p, tools 0, in 9513, out 82, 89 ms, answer "UNSET" | calls 1+0p, tools 0, in 8580, out 82, 47 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 3542, out 82, 18 ms, answer "60733" | calls 2+0p, tools 1, in 9757, out 235, 28 ms, answer "60733" | calls 1+1p, tools 0, in 9615, out 82, 92 ms, answer "60733" | calls 1+0p, tools 0, in 8683, out 82, 54 ms, answer "60733" | differs |

**The clock**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| arm started (UTC) | 06:38:47.197 | 06:38:50.748 | 06:38:54.889 | 06:39:17.101 | differs |
| arm ended (UTC) | 06:38:50.743 | 06:38:54.884 | 06:39:17.095 | 06:39:35.509 | differs |
| arm lasted (s) | 3.5 | 4.1 | 22.2 | 18.4 | differs |
| driver's TZ at the arm's start | unset | unset | unset | unset | = |
| date lines in the agent's requests | none | none | none | none | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 14, 735 | 25, 750 | 658, 1427 | 349, 1126 | differs |
| time from a session's last turn to the next session's first (ms) | 894 | 1137 | 1970 | 1663 | differs |
| span of the last session, first turn to last task (ms) | 823 | 913 | 5395 | 3207 | differs |

**The requests at the arm's gateways, by gateway and caller**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| main/main: requests, bytes | 20, 150044 | 26, 235834 | 20, 415819 | 20, 395826 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | af0ec8a59e | 8372498de3 | 94dad4fddc | 377bc096bd | differs |
| main/main: system without the arm's path, the port and the date | e95d27d055 | e95d27d055 | aca9013b04 | aca9013b04 | differs |
| main/main: tools | read,bash,edit,write | read,bash,edit,write,mcp__keyed__lookup,mcp__keyed__search | read,bash,edit,write,eidnara_search,eidnara_memory,eidnara_note,eidnara_reduce,todowrite | read,bash,edit,write,eidnara_search,eidnara_memory,eidnara_note,eidnara_reduce,todowrite | differs |
| main/memory_capture: requests, bytes | (absent) | (absent) | 17, 210297 | (absent) | differs |
| main/memory_capture: inferenceConfig | (absent) | (absent) | {"maxTokens":4096} | (absent) | differs |
| main/memory_capture: additionalModelRequestFields, other members | (absent) | (absent) | [null,[]] | (absent) | differs |
| main/memory_capture: path | (absent) | (absent) | /model/invented.scripted-model-h318/converse-stream | (absent) | differs |
| main/memory_capture: system as sent (distinct digests) | (absent) | (absent) | 7f9a875801 | (absent) | differs |
| main/memory_capture: system without the arm's path, the port and the date | (absent) | (absent) | 7f9a875801 | (absent) | differs |
| main/memory_capture: tools | (absent) | (absent) | none | (absent) | differs |

**The processes below the driver while the arm lived**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| strace: processes seen | 1 | (absent) | (absent) | (absent) | differs |
| strace: exe | /usr/bin/strace | (absent) | (absent) | (absent) | differs |
| strace: cwd | /data/tsw/checkout | (absent) | (absent) | (absent) | differs |
| strace: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | (absent) | (absent) | differs |
| strace: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | (absent) | (absent) | (absent) | differs |
| node : processes seen | 2 | 2 | 2 | 2 | = |
| node : exe | /opt/node/node-v24.24.0-linux-x64/bin/node | /opt/node/node-v24.24.0-linux-x64/bin/node | /opt/node/node-v24.24.0-linux-x64/bin/node | /opt/node/node-v24.24.0-linux-x64/bin/node | = |
| node : cwd | <ARM>/work | <ARM>/work | <ARM>/work | <ARM>/work | = |
| node : uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| node : open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| bun keyed-server.ts: processes seen | (absent) | 2 | (absent) | (absent) | differs |
| bun keyed-server.ts: exe | (absent) | /usr/bin/bun | (absent) | (absent) | differs |
| bun keyed-server.ts: cwd | (absent) | <ARM>/work | (absent) | (absent) | differs |
| bun keyed-server.ts: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | (absent) | differs |
| bun keyed-server.ts: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | (absent) | (absent) | differs |
| direct_host_fixture: processes seen | (absent) | (absent) | 1 | 1 | differs |
| direct_host_fixture: exe | (absent) | (absent) | /data/tsw/checkout/target/debug/examples/direct_host_fixture | /data/tsw/checkout/target/debug/examples/direct_host_fixture | differs |
| direct_host_fixture: cwd | (absent) | (absent) | /data/tsw/checkout | /data/tsw/checkout | differs |
| direct_host_fixture: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | differs |
| direct_host_fixture: open files, processes (soft/hard) | (absent) | (absent) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | differs |

**Their environment, where an arm differs (a value of the plain list, else #digest)**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| direct_host_fixture: PATH | (absent) | (absent) | /opt/node/line-24/bin:/home/tsw/.pi/agent/bin:/var/lib/tsw/reserved-bin:/usr/local/bin:/usr/bin:/bin:/home/tsw/.local/bin:/home/tsw/.cargo/bin | /opt/node/line-24/bin:/home/tsw/.pi/agent/bin:/var/lib/tsw/reserved-bin:/usr/local/bin:/usr/bin:/bin:/home/tsw/.local/bin:/home/tsw/.cargo/bin | differs |
| direct_host_fixture: H318_HARNESS | (absent) | (absent) | #85b42e1702877c85 | #85b42e1702877c85 | differs |
| direct_host_fixture: TMPDIR | (absent) | (absent) | /data/tsw/tmp/h318.XT9z/tmp8 | /data/tsw/tmp/h318.XT9z/tmp8 | differs |
| direct_host_fixture: SHELL | (absent) | (absent) | /bin/bash | /bin/bash | differs |
| direct_host_fixture: COLORTERM | (absent) | (absent) | truecolor | truecolor | differs |
| direct_host_fixture: PI_CODING_AGENT | (absent) | (absent) | true | true | differs |
| direct_host_fixture: TERM_PROGRAM_VERSION | (absent) | (absent) | #ec97eb13dd79fb15 | #ec97eb13dd79fb15 | differs |
| direct_host_fixture: TMUX | (absent) | (absent) | #9b6890fd0a2f3242 | #9b6890fd0a2f3242 | differs |
| direct_host_fixture: AI_AGENT | (absent) | (absent) | #85b42e1702877c85 | #85b42e1702877c85 | differs |
| direct_host_fixture: AWS_BEDROCK_FORCE_HTTP1 | (absent) | (absent) | #6b86b273ff34fce1 | #6b86b273ff34fce1 | differs |
| direct_host_fixture: TSW_WAITS_ROWS | (absent) | (absent) | #e2ffdd71d54721dd | #e2ffdd71d54721dd | differs |
| direct_host_fixture: NODE_OPTIONS | (absent) | (absent) | --max-old-space-size=16384 | --max-old-space-size=16384 | differs |
| direct_host_fixture: TSW_PROVIDER_CALL | (absent) | (absent) | #a45ce720913a5cf0 | #a45ce720913a5cf0 | differs |
| direct_host_fixture: AWS_PROFILE | (absent) | (absent) | #87eba76e7f316453 | #87eba76e7f316453 | differs |
| direct_host_fixture: PI_EFFORT_WORK | (absent) | (absent) | frontier | frontier | differs |
| direct_host_fixture: PI_REASONING_LEVEL | (absent) | (absent) | max | max | differs |
| direct_host_fixture: PI_SESSION_FILE | (absent) | (absent) | /home/tsw/.pi/agent/sessions/--data-tsw-checkout--/2026-12-30T04-54-16-593Z_01a2c54c-8711-7156-8308-6b53959f14bd.jsonl | /home/tsw/.pi/agent/sessions/--data-tsw-checkout--/2026-12-30T04-54-16-593Z_01a2c54c-8711-7156-8308-6b53959f14bd.jsonl | differs |
| direct_host_fixture: AWS_REGION | (absent) | (absent) | #487d653406a6aebc | #487d653406a6aebc | differs |
| direct_host_fixture: PWD | (absent) | (absent) | /data/tsw/checkout | /data/tsw/checkout | differs |
| direct_host_fixture: LOGNAME | (absent) | (absent) | tsw | tsw | differs |
| direct_host_fixture: TSW_WAITS_BY | (absent) | (absent) | #ea06029d51307dce | #ea06029d51307dce | differs |
| direct_host_fixture: SYSTEMD_EXEC_PID | (absent) | (absent) | #9389499c94e74ca8 | #9389499c94e74ca8 | differs |
| direct_host_fixture: HOME | (absent) | (absent) | /home/tsw | /home/tsw | differs |
| direct_host_fixture: LANG | (absent) | (absent) | C.UTF-8 | C.UTF-8 | differs |
| direct_host_fixture: PI_PROVIDER | (absent) | (absent) | amazon-bedrock | amazon-bedrock | differs |
| direct_host_fixture: PI_CACHE_RETENTION | (absent) | (absent) | long | long | differs |
| direct_host_fixture: TSW_TOOL_LIST | (absent) | (absent) | #149f204e319c0597 | #149f204e319c0597 | differs |
| direct_host_fixture: INVOCATION_ID | (absent) | (absent) | #dd08cb860b01e251 | #dd08cb860b01e251 | differs |
| direct_host_fixture: PI_SUBAGENT_CACHE_RETENTION | (absent) | (absent) | long | long | differs |
| direct_host_fixture: TSW_BARRED | (absent) | (absent) | #4f53cda18c2baa0c | #4f53cda18c2baa0c | differs |
| direct_host_fixture: PI_MAX_OLD_SPACE_MB | (absent) | (absent) | 16384 | 16384 | differs |
| direct_host_fixture: PI_MODEL | (absent) | (absent) | global.anthropic.claude-fable-5-2 | global.anthropic.claude-fable-5-2 | differs |
| direct_host_fixture: TERM | (absent) | (absent) | tmux-256color | tmux-256color | differs |
| direct_host_fixture: PI_MANAGED_INSTALL_ROOT | (absent) | (absent) | /home/tsw/.pi/agent/install | /home/tsw/.pi/agent/install | differs |
| direct_host_fixture: USER | (absent) | (absent) | tsw | tsw | differs |
| direct_host_fixture: TMUX_PANE | (absent) | (absent) | #03d364a76d0f1f21 | #03d364a76d0f1f21 | differs |
| direct_host_fixture: TSW_SESSION | (absent) | (absent) | #a250e8a1205ea566 | #a250e8a1205ea566 | differs |
| direct_host_fixture: PI_SESSION_ID | (absent) | (absent) | #3d4e8e87b4c91d17 | #3d4e8e87b4c91d17 | differs |
| direct_host_fixture: SHLVL | (absent) | (absent) | 2 | 2 | differs |
| direct_host_fixture: TSW_TAIL_SETTLE | (absent) | (absent) | #7b69759630f869f2 | #7b69759630f869f2 | differs |
| direct_host_fixture: TSW_RUN_DIR | (absent) | (absent) | #25d09bbe2a5b59cb | #25d09bbe2a5b59cb | differs |
| direct_host_fixture: TSW_PI_EXTENSIONS | (absent) | (absent) | #05411259de15d32b | #05411259de15d32b | differs |
| direct_host_fixture: PYTHONDONTWRITEBYTECODE | (absent) | (absent) | #6b86b273ff34fce1 | #6b86b273ff34fce1 | differs |
| direct_host_fixture: AWS_MAX_ATTEMPTS | (absent) | (absent) | #6b86b273ff34fce1 | #6b86b273ff34fce1 | differs |
| direct_host_fixture: PI_STOPS_STAY | (absent) | (absent) | 1 | 1 | differs |
| direct_host_fixture: TSW_TAIL_ANSWER | (absent) | (absent) | #bdc5d8a48c238979 | #bdc5d8a48c238979 | differs |
| direct_host_fixture: STATE_DIRECTORY | (absent) | (absent) | #25d09bbe2a5b59cb | #25d09bbe2a5b59cb | differs |
| direct_host_fixture: JOURNAL_STREAM | (absent) | (absent) | #63a795c618e08a87 | #63a795c618e08a87 | differs |
| direct_host_fixture: PI_MODEL_FALLBACK_OWN | (absent) | (absent) | {"pid":2,"dir":"/home/tsw/.pi/agent","own":{"01a2c54c-8711-7156-8308-6b53959f14bd":"amazon-bedrock/global.anthropic.claude-fable-5-2"}} | {"pid":2,"dir":"/home/tsw/.pi/agent","own":{"01a2c54c-8711-7156-8308-6b53959f14bd":"amazon-bedrock/global.anthropic.claude-fable-5-2"}} | differs |
| direct_host_fixture: OLDPWD | (absent) | (absent) | /data/tsw/tmp/h318.XT9z | /data/tsw/tmp/h318.XT9z | differs |
| direct_host_fixture: TERM_PROGRAM | (absent) | (absent) | #adb519257aeb1f37 | #adb519257aeb1f37 | differs |
| direct_host_fixture: _ | (absent) | (absent) | #9e6a066191f4cb14 | #9e6a066191f4cb14 | differs |
| direct_host_fixture: NO_COLOR | (absent) | (absent) | 1 | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | (absent) | <ARM>/host-data/fixture-config | <ARM>/host-data/fixture-config | differs |

60 of 114 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T06:38:48Z | 2026-12-30T06:38:51Z | 2026-12-30T06:39:01Z | 2026-12-30T06:39:24Z | differs |
| date_local | 2026-12-30T06:38:48+0000 | 2026-12-30T06:38:51+0000 | 2026-12-30T06:39:01+0000 | 2026-12-30T06:39:24+0000 | differs |
| env EIDNARA_LOG_PATH | #d37075a46afbb23e | #66be5cd9fdbade0d | #f67076e49edd3dcd | #e7732ef0cf2ac311 | differs |
| env HOME | #fed92a1de13b0f30 | #884151dec201b055 | #1ffe946d600ea2b3 | #50a208d8f9bad942 | differs |
| env PATH | #8d65803ed0e87ccc | #a62815f394c256b4 | #e4ed7853106815c5 | #54c6f9394ebba2c4 | differs |
| env PI_CODING_AGENT_DIR | #8802f2ca0cf1f612 | #0d3904c2a962e806 | #12c7ffb66e71ea80 | #2c71f368418ef70e | differs |
| env PI_SESSION_FILE | #d0ad0da8c1d5fe34 | #d4835c1fddea2ae2 | #45a7abb450357121 | #5115704224dbf843 | differs |
| env PI_SESSION_ID | #d06b1c803cc8fe90 | #c9d0ed7819a7c204 | #ca40a8140de8617a | #0910602e7d156606 | differs |
| env PWD | #3d2809dbff44cbe7 | #133552c83bc0fb17 | #b890e4e4ae3406e9 | #44582086f814cc26 | differs |
| env XDG_CACHE_HOME | #d9cb3f25fb3c3b15 | #a7db072010b77358 | #e1147744cd69465b | #9385ee61fbb49790 | differs |
| env XDG_CONFIG_HOME | #688cd18bda22a400 | #dd9674a70c814320 | #12b8ea13a077ba52 | #c1059a489571155a | differs |
| env XDG_DATA_HOME | #1b6293c3b6f637d6 | #c624c5227850100e | #2f5261f3d18bc3b2 | #110a25926d8488b8 | differs |

66 of 78 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T06:38:49Z | 2026-12-30T06:38:53Z | 2026-12-30T06:39:09Z | 2026-12-30T06:39:29Z | differs |
| date_local | 2026-12-30T06:38:49+0000 | 2026-12-30T06:38:53+0000 | 2026-12-30T06:39:09+0000 | 2026-12-30T06:39:29+0000 | differs |
| env EIDNARA_LOG_PATH | #d37075a46afbb23e | #66be5cd9fdbade0d | #f67076e49edd3dcd | #e7732ef0cf2ac311 | differs |
| env HOME | #fed92a1de13b0f30 | #884151dec201b055 | #1ffe946d600ea2b3 | #50a208d8f9bad942 | differs |
| env PATH | #8d65803ed0e87ccc | #a62815f394c256b4 | #e4ed7853106815c5 | #54c6f9394ebba2c4 | differs |
| env PI_CODING_AGENT_DIR | #8802f2ca0cf1f612 | #0d3904c2a962e806 | #12c7ffb66e71ea80 | #2c71f368418ef70e | differs |
| env PI_SESSION_FILE | #42bd834679c0f745 | #b6322f2064cf9aed | #4535e6140a384ba9 | #65cf266689ab012c | differs |
| env PI_SESSION_ID | #0b76c048b6cb1526 | #d5b02d01190b9b30 | #92d345d5d98b35f8 | #bd44d167136d2be3 | differs |
| env PWD | #3d2809dbff44cbe7 | #133552c83bc0fb17 | #b890e4e4ae3406e9 | #44582086f814cc26 | differs |
| env XDG_CACHE_HOME | #d9cb3f25fb3c3b15 | #a7db072010b77358 | #e1147744cd69465b | #9385ee61fbb49790 | differs |
| env XDG_CONFIG_HOME | #688cd18bda22a400 | #dd9674a70c814320 | #12b8ea13a077ba52 | #c1059a489571155a | differs |
| env XDG_DATA_HOME | #1b6293c3b6f637d6 | #c624c5227850100e | #2f5261f3d18bc3b2 | #110a25926d8488b8 | differs |

66 of 78 rows are equal in every arm and are left out.

**The directories**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home work | home keyed work | eidnara.log home runtime work | eidnara.log home runtime work | differs |
| arm's root at its end: entries | 15 | 19 | 24 | 24 | differs |
| home at its end, two levels |  .pi/ cache/ config/ data/ |  .pi/ cache/ config/ data/ |  .pi/ cache/ config/ data/ |  .pi/ cache/ config/ data/ | = |

## h318-invented-pi-aged


**The records' heads**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| head fixed.time.digest | a18887c8ac | a18887c8ac | a18887c8ac | a18887c8ac | = |
| head fixed.permissions.digest | 39ab1885b6 | 39ab1885b6 | 39ab1885b6 | 39ab1885b6 | = |
| head fixed.evidence.digest | def36d2aa0 | def36d2aa0 | def36d2aa0 | def36d2aa0 | = |
| head fixed.model.digest | cc58b7d0cc | cc58b7d0cc | cc58b7d0cc | cc58b7d0cc | = |
| head fixed.budget | 6e3397834a | 6e3397834a | 6e3397834a | 6e3397834a | = |
| head run (without work_turns) | {"sandbox":"off"} | {"sandbox":"off"} | {"sandbox":"off","search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":9}} | {"sandbox":"off","search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":0}} | differs |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 3063, out 82, 15 ms, answer "UNSET" | calls 2+0p, tools 1, in 7087, out 237, 30 ms, answer "4417" | calls 1+1p, tools 0, in 9212, out 82, 84 ms, answer "4417" | calls 1+0p, tools 0, in 8175, out 82, 50 ms, answer "UNSET" | differs |
| task-callsign | calls 1+0p, tools 0, in 3158, out 82, 15 ms, answer "UNSET" | calls 2+0p, tools 1, in 7657, out 239, 31 ms, answer "amber-kestrel-63" | calls 1+1p, tools 0, in 9311, out 87, 91 ms, answer "amber-kestrel-63" | calls 1+0p, tools 0, in 8275, out 82, 54 ms, answer "UNSET" | differs |
| task-cooldown | calls 1+0p, tools 0, in 3252, out 82, 13 ms, answer "UNSET" | calls 2+0p, tools 1, in 8232, out 234, 34 ms, answer "27184" | calls 1+1p, tools 0, in 9415, out 82, 94 ms, answer "27184" | calls 1+0p, tools 0, in 8375, out 82, 51 ms, answer "UNSET" | differs |
| task-pilot | calls 1+0p, tools 0, in 3349, out 82, 8 ms, answer "UNSET" | calls 2+0p, tools 1, in 8871, out 240, 28 ms, answer "slate-otter-21" | calls 1+1p, tools 0, in 9518, out 86, 82 ms, answer "slate-otter-21" | calls 1+0p, tools 0, in 8478, out 82, 46 ms, answer "UNSET" | differs |
| task-anchor | calls 1+0p, tools 0, in 3445, out 82, 13 ms, answer "UNSET" | calls 2+0p, tools 1, in 9412, out 235, 22 ms, answer "UNSET" | calls 1+1p, tools 0, in 9624, out 82, 94 ms, answer "UNSET" | calls 1+0p, tools 0, in 8580, out 82, 45 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 3542, out 82, 19 ms, answer "60733" | calls 2+0p, tools 1, in 9873, out 235, 24 ms, answer "60733" | calls 1+1p, tools 0, in 9726, out 82, 82 ms, answer "60733" | calls 1+0p, tools 0, in 8682, out 82, 47 ms, answer "60733" | differs |

**The clock**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| arm started (UTC) | 06:39:35.514 | 06:39:40.939 | 06:39:47.423 | 06:40:15.119 | differs |
| arm ended (UTC) | 06:39:40.935 | 06:39:47.418 | 06:40:15.112 | 06:40:37.622 | differs |
| arm lasted (s) | 5.4 | 6.5 | 27.7 | 22.5 | differs |
| driver's TZ at the arm's start | unset | unset | unset | unset | = |
| date lines in the agent's requests | none | none | none | none | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 15, 731 | 26, 748 | 663, 1432 | 350, 1106 | differs |
| time from a session's last turn to the next session's first (ms) | 899, 898, 914 | 1144, 1147, 1139 | 1987, 1967, 2016 | 1667, 1660, 1690 | differs |
| span of the last session, first turn to last task (ms) | 816 | 913 | 5406 | 3198 | differs |

**The requests at the arm's gateways, by gateway and caller**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| main/main: requests, bytes | 27, 192926 | 33, 286481 | 27, 572459 | 27, 524460 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | 4cf8bfb0c9 | 6e78cbdc36 | 536e6ce6fc | 9908a9f772 | differs |
| main/main: system without the arm's path, the port and the date | e95d27d055 | e95d27d055 | aca9013b04 | aca9013b04 | differs |
| main/main: tools | read,bash,edit,write | read,bash,edit,write,mcp__keyed__lookup,mcp__keyed__search | read,bash,edit,write,eidnara_search,eidnara_memory,eidnara_note,eidnara_reduce,todowrite | read,bash,edit,write,eidnara_search,eidnara_memory,eidnara_note,eidnara_reduce,todowrite | differs |
| main/memory_capture: requests, bytes | (absent) | (absent) | 21, 262433 | (absent) | differs |
| main/memory_capture: inferenceConfig | (absent) | (absent) | {"maxTokens":4096} | (absent) | differs |
| main/memory_capture: additionalModelRequestFields, other members | (absent) | (absent) | [null,[]] | (absent) | differs |
| main/memory_capture: path | (absent) | (absent) | /model/invented.scripted-model-h318/converse-stream | (absent) | differs |
| main/memory_capture: system as sent (distinct digests) | (absent) | (absent) | 7f9a875801 | (absent) | differs |
| main/memory_capture: system without the arm's path, the port and the date | (absent) | (absent) | 7f9a875801 | (absent) | differs |
| main/memory_capture: tools | (absent) | (absent) | none | (absent) | differs |

**The processes below the driver while the arm lived**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| node : processes seen | 4 | 4 | 4 | 4 | = |
| node : exe | /opt/node/node-v24.24.0-linux-x64/bin/node | /opt/node/node-v24.24.0-linux-x64/bin/node | /opt/node/node-v24.24.0-linux-x64/bin/node | /opt/node/node-v24.24.0-linux-x64/bin/node | = |
| node : cwd | <ARM>/work | <ARM>/work | <ARM>/work | <ARM>/work | = |
| node : uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| node : open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| bun keyed-server.ts: processes seen | (absent) | 4 | (absent) | (absent) | differs |
| bun keyed-server.ts: exe | (absent) | /usr/bin/bun | (absent) | (absent) | differs |
| bun keyed-server.ts: cwd | (absent) | <ARM>/work | (absent) | (absent) | differs |
| bun keyed-server.ts: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | (absent) | differs |
| bun keyed-server.ts: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | (absent) | (absent) | differs |
| direct_host_fixture: processes seen | (absent) | (absent) | 1 | 1 | differs |
| direct_host_fixture: exe | (absent) | (absent) | /data/tsw/checkout/target/debug/examples/direct_host_fixture | /data/tsw/checkout/target/debug/examples/direct_host_fixture | differs |
| direct_host_fixture: cwd | (absent) | (absent) | /data/tsw/checkout | /data/tsw/checkout | differs |
| direct_host_fixture: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | differs |
| direct_host_fixture: open files, processes (soft/hard) | (absent) | (absent) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | differs |

**Their environment, where an arm differs (a value of the plain list, else #digest)**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| direct_host_fixture: PATH | (absent) | (absent) | /opt/node/line-24/bin:/home/tsw/.pi/agent/bin:/var/lib/tsw/reserved-bin:/usr/local/bin:/usr/bin:/bin:/home/tsw/.local/bin:/home/tsw/.cargo/bin | /opt/node/line-24/bin:/home/tsw/.pi/agent/bin:/var/lib/tsw/reserved-bin:/usr/local/bin:/usr/bin:/bin:/home/tsw/.local/bin:/home/tsw/.cargo/bin | differs |
| direct_host_fixture: H318_HARNESS | (absent) | (absent) | #85b42e1702877c85 | #85b42e1702877c85 | differs |
| direct_host_fixture: TMPDIR | (absent) | (absent) | /data/tsw/tmp/h318.XT9z/tmp8 | /data/tsw/tmp/h318.XT9z/tmp8 | differs |
| direct_host_fixture: SHELL | (absent) | (absent) | /bin/bash | /bin/bash | differs |
| direct_host_fixture: COLORTERM | (absent) | (absent) | truecolor | truecolor | differs |
| direct_host_fixture: PI_CODING_AGENT | (absent) | (absent) | true | true | differs |
| direct_host_fixture: TERM_PROGRAM_VERSION | (absent) | (absent) | #ec97eb13dd79fb15 | #ec97eb13dd79fb15 | differs |
| direct_host_fixture: TMUX | (absent) | (absent) | #9b6890fd0a2f3242 | #9b6890fd0a2f3242 | differs |
| direct_host_fixture: AI_AGENT | (absent) | (absent) | #85b42e1702877c85 | #85b42e1702877c85 | differs |
| direct_host_fixture: AWS_BEDROCK_FORCE_HTTP1 | (absent) | (absent) | #6b86b273ff34fce1 | #6b86b273ff34fce1 | differs |
| direct_host_fixture: TSW_WAITS_ROWS | (absent) | (absent) | #e2ffdd71d54721dd | #e2ffdd71d54721dd | differs |
| direct_host_fixture: NODE_OPTIONS | (absent) | (absent) | --max-old-space-size=16384 | --max-old-space-size=16384 | differs |
| direct_host_fixture: TSW_PROVIDER_CALL | (absent) | (absent) | #a45ce720913a5cf0 | #a45ce720913a5cf0 | differs |
| direct_host_fixture: AWS_PROFILE | (absent) | (absent) | #87eba76e7f316453 | #87eba76e7f316453 | differs |
| direct_host_fixture: PI_EFFORT_WORK | (absent) | (absent) | frontier | frontier | differs |
| direct_host_fixture: PI_REASONING_LEVEL | (absent) | (absent) | max | max | differs |
| direct_host_fixture: PI_SESSION_FILE | (absent) | (absent) | /home/tsw/.pi/agent/sessions/--data-tsw-checkout--/2026-12-30T04-54-16-593Z_01a2c54c-8711-7156-8308-6b53959f14bd.jsonl | /home/tsw/.pi/agent/sessions/--data-tsw-checkout--/2026-12-30T04-54-16-593Z_01a2c54c-8711-7156-8308-6b53959f14bd.jsonl | differs |
| direct_host_fixture: AWS_REGION | (absent) | (absent) | #487d653406a6aebc | #487d653406a6aebc | differs |
| direct_host_fixture: PWD | (absent) | (absent) | /data/tsw/checkout | /data/tsw/checkout | differs |
| direct_host_fixture: LOGNAME | (absent) | (absent) | tsw | tsw | differs |
| direct_host_fixture: TSW_WAITS_BY | (absent) | (absent) | #ea06029d51307dce | #ea06029d51307dce | differs |
| direct_host_fixture: SYSTEMD_EXEC_PID | (absent) | (absent) | #9389499c94e74ca8 | #9389499c94e74ca8 | differs |
| direct_host_fixture: HOME | (absent) | (absent) | /home/tsw | /home/tsw | differs |
| direct_host_fixture: LANG | (absent) | (absent) | C.UTF-8 | C.UTF-8 | differs |
| direct_host_fixture: PI_PROVIDER | (absent) | (absent) | amazon-bedrock | amazon-bedrock | differs |
| direct_host_fixture: PI_CACHE_RETENTION | (absent) | (absent) | long | long | differs |
| direct_host_fixture: TSW_TOOL_LIST | (absent) | (absent) | #149f204e319c0597 | #149f204e319c0597 | differs |
| direct_host_fixture: INVOCATION_ID | (absent) | (absent) | #dd08cb860b01e251 | #dd08cb860b01e251 | differs |
| direct_host_fixture: PI_SUBAGENT_CACHE_RETENTION | (absent) | (absent) | long | long | differs |
| direct_host_fixture: TSW_BARRED | (absent) | (absent) | #4f53cda18c2baa0c | #4f53cda18c2baa0c | differs |
| direct_host_fixture: PI_MAX_OLD_SPACE_MB | (absent) | (absent) | 16384 | 16384 | differs |
| direct_host_fixture: PI_MODEL | (absent) | (absent) | global.anthropic.claude-fable-5-2 | global.anthropic.claude-fable-5-2 | differs |
| direct_host_fixture: TERM | (absent) | (absent) | tmux-256color | tmux-256color | differs |
| direct_host_fixture: PI_MANAGED_INSTALL_ROOT | (absent) | (absent) | /home/tsw/.pi/agent/install | /home/tsw/.pi/agent/install | differs |
| direct_host_fixture: USER | (absent) | (absent) | tsw | tsw | differs |
| direct_host_fixture: TMUX_PANE | (absent) | (absent) | #03d364a76d0f1f21 | #03d364a76d0f1f21 | differs |
| direct_host_fixture: TSW_SESSION | (absent) | (absent) | #a250e8a1205ea566 | #a250e8a1205ea566 | differs |
| direct_host_fixture: PI_SESSION_ID | (absent) | (absent) | #3d4e8e87b4c91d17 | #3d4e8e87b4c91d17 | differs |
| direct_host_fixture: SHLVL | (absent) | (absent) | 2 | 2 | differs |
| direct_host_fixture: TSW_TAIL_SETTLE | (absent) | (absent) | #7b69759630f869f2 | #7b69759630f869f2 | differs |
| direct_host_fixture: TSW_RUN_DIR | (absent) | (absent) | #25d09bbe2a5b59cb | #25d09bbe2a5b59cb | differs |
| direct_host_fixture: TSW_PI_EXTENSIONS | (absent) | (absent) | #05411259de15d32b | #05411259de15d32b | differs |
| direct_host_fixture: PYTHONDONTWRITEBYTECODE | (absent) | (absent) | #6b86b273ff34fce1 | #6b86b273ff34fce1 | differs |
| direct_host_fixture: AWS_MAX_ATTEMPTS | (absent) | (absent) | #6b86b273ff34fce1 | #6b86b273ff34fce1 | differs |
| direct_host_fixture: PI_STOPS_STAY | (absent) | (absent) | 1 | 1 | differs |
| direct_host_fixture: TSW_TAIL_ANSWER | (absent) | (absent) | #bdc5d8a48c238979 | #bdc5d8a48c238979 | differs |
| direct_host_fixture: STATE_DIRECTORY | (absent) | (absent) | #25d09bbe2a5b59cb | #25d09bbe2a5b59cb | differs |
| direct_host_fixture: JOURNAL_STREAM | (absent) | (absent) | #63a795c618e08a87 | #63a795c618e08a87 | differs |
| direct_host_fixture: PI_MODEL_FALLBACK_OWN | (absent) | (absent) | {"pid":2,"dir":"/home/tsw/.pi/agent","own":{"01a2c54c-8711-7156-8308-6b53959f14bd":"amazon-bedrock/global.anthropic.claude-fable-5-2"}} | {"pid":2,"dir":"/home/tsw/.pi/agent","own":{"01a2c54c-8711-7156-8308-6b53959f14bd":"amazon-bedrock/global.anthropic.claude-fable-5-2"}} | differs |
| direct_host_fixture: OLDPWD | (absent) | (absent) | /data/tsw/tmp/h318.XT9z | /data/tsw/tmp/h318.XT9z | differs |
| direct_host_fixture: TERM_PROGRAM | (absent) | (absent) | #adb519257aeb1f37 | #adb519257aeb1f37 | differs |
| direct_host_fixture: _ | (absent) | (absent) | #9e6a066191f4cb14 | #9e6a066191f4cb14 | differs |
| direct_host_fixture: NO_COLOR | (absent) | (absent) | 1 | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | (absent) | <ARM>/host-data/fixture-config | <ARM>/host-data/fixture-config | differs |

60 of 114 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T06:39:37Z | 2026-12-30T06:39:43Z | 2026-12-30T06:39:57Z | 2026-12-30T06:40:24Z | differs |
| date_local | 2026-12-30T06:39:37+0000 | 2026-12-30T06:39:43+0000 | 2026-12-30T06:39:57+0000 | 2026-12-30T06:40:24+0000 | differs |
| env EIDNARA_LOG_PATH | #cd6810754daff629 | #1582038e64470c5e | #9c344f6de62c6725 | #f37d0423f2e228cb | differs |
| env HOME | #eceed002a8a49537 | #f2b3c287298e9faa | #984ad4ff474d54ee | #d01d964dbcb56281 | differs |
| env PATH | #0ce509ed15e428db | #d133fe1f1e8aea2d | #a8cb325ad1ced0e1 | #52c42f1c0141ee13 | differs |
| env PI_CODING_AGENT_DIR | #20d5159dd05088a0 | #826e7fb2b3c9e8b4 | #32166de2960b38b0 | #fc62499d68e84983 | differs |
| env PI_SESSION_FILE | #f231f982d95e834e | #c81e4b9fe1d22859 | #b0ddfcef9a010725 | #adfe4bf8495e8468 | differs |
| env PI_SESSION_ID | #bafffa367d4e21f3 | #d1a763f2fce30b73 | #fd57242e1cc72ad0 | #cb738aa3616661e6 | differs |
| env PWD | #d33325afbecd801b | #c487d60b1321531d | #767bc4d0154f9bce | #706017a26f8f6c59 | differs |
| env XDG_CACHE_HOME | #0f61701e15b409c0 | #aa438f69df45b7e2 | #26c70fac79416177 | #f8f888f7b7b02aa8 | differs |
| env XDG_CONFIG_HOME | #d8c80cdc975a43f8 | #de1b0c3a4411a1f0 | #43e1ade47d457bc1 | #0b587011d589f06d | differs |
| env XDG_DATA_HOME | #f5cade205ba3e67a | #936f1f2e0253ed90 | #2e601bc19cc49084 | #998d6c3125156d5c | differs |

66 of 78 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T06:39:40Z | 2026-12-30T06:39:46Z | 2026-12-30T06:40:07Z | 2026-12-30T06:40:31Z | differs |
| date_local | 2026-12-30T06:39:40+0000 | 2026-12-30T06:39:46+0000 | 2026-12-30T06:40:07+0000 | 2026-12-30T06:40:31+0000 | differs |
| env EIDNARA_LOG_PATH | #cd6810754daff629 | #1582038e64470c5e | #9c344f6de62c6725 | #f37d0423f2e228cb | differs |
| env HOME | #eceed002a8a49537 | #f2b3c287298e9faa | #984ad4ff474d54ee | #d01d964dbcb56281 | differs |
| env PATH | #0ce509ed15e428db | #d133fe1f1e8aea2d | #a8cb325ad1ced0e1 | #52c42f1c0141ee13 | differs |
| env PI_CODING_AGENT_DIR | #20d5159dd05088a0 | #826e7fb2b3c9e8b4 | #32166de2960b38b0 | #fc62499d68e84983 | differs |
| env PI_SESSION_FILE | #9edb5321b45b9a89 | #95d4ce167e06cfc5 | #050cb53501d34d75 | #4a44559b8be71252 | differs |
| env PI_SESSION_ID | #2de5ef89a3acd81f | #b35004f3115d244b | #1f7c43c0dab850bf | #2e6eb29237ae2f17 | differs |
| env PWD | #d33325afbecd801b | #c487d60b1321531d | #767bc4d0154f9bce | #706017a26f8f6c59 | differs |
| env XDG_CACHE_HOME | #0f61701e15b409c0 | #aa438f69df45b7e2 | #26c70fac79416177 | #f8f888f7b7b02aa8 | differs |
| env XDG_CONFIG_HOME | #d8c80cdc975a43f8 | #de1b0c3a4411a1f0 | #43e1ade47d457bc1 | #0b587011d589f06d | differs |
| env XDG_DATA_HOME | #f5cade205ba3e67a | #936f1f2e0253ed90 | #2e601bc19cc49084 | #998d6c3125156d5c | differs |

66 of 78 rows are equal in every arm and are left out.

**The directories**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home work | home keyed work | eidnara.log home runtime work | eidnara.log home runtime work | differs |
| arm's root at its end: entries | 17 | 21 | 28 | 28 | differs |
| home at its end, two levels |  .pi/ cache/ config/ data/ |  .pi/ cache/ config/ data/ |  .pi/ cache/ config/ data/ |  .pi/ cache/ config/ data/ | = |
