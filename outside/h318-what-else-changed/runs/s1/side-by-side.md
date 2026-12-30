
## h318-invented-opencode-fresh


**The records' heads**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| head fixed.time.digest | a18887c8ac | a18887c8ac | a18887c8ac | a18887c8ac | = |
| head fixed.permissions.digest | 1f7fa27cbc | 1f7fa27cbc | 1f7fa27cbc | 1f7fa27cbc | = |
| head fixed.evidence.digest | 3fafd156a4 | 3fafd156a4 | 3fafd156a4 | 3fafd156a4 | = |
| head fixed.model.digest | cc58b7d0cc | cc58b7d0cc | cc58b7d0cc | cc58b7d0cc | = |
| head fixed.budget | 6e3397834a | 6e3397834a | 6e3397834a | 6e3397834a | = |
| head run (without work_turns) | {"sandbox":"off","had":{"environment":"3e1a137e67d1812dec5d16ea6a7e1550d6255e7f419130bec761c6e46cabd776","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"}} | {"sandbox":"off","had":{"environment":"3e1a137e67d1812dec5d16ea6a7e1550d6255e7f419130bec761c6e46cabd776","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"}} | {"sandbox":"off","had":{"environment":"3e1a137e67d1812dec5d16ea6a7e1550d6255e7f419130bec761c6e46cabd776","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"},"search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":8}} | {"sandbox":"off","had":{"environment":"3e1a137e67d1812dec5d16ea6a7e1550d6255e7f419130bec761c6e46cabd776","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"},"search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":0}} | differs |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 14100, out 82, 54 ms, answer "UNSET" | calls 2+0p, tools 1, in 29128, out 234, 105 ms, answer "4417" | calls 1+1p, tools 0, in 22724, out 82, 87 ms, answer "4417" | calls 1+0p, tools 0, in 22229, out 82, 98 ms, answer "UNSET" | differs |
| task-callsign | calls 1+0p, tools 0, in 14195, out 82, 53 ms, answer "UNSET" | calls 2+0p, tools 1, in 29619, out 236, 109 ms, answer "amber-kestrel-63" | calls 1+1p, tools 0, in 22823, out 87, 89 ms, answer "amber-kestrel-63" | calls 1+0p, tools 0, in 22328, out 82, 93 ms, answer "UNSET" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14289, out 82, 53 ms, answer "UNSET" | calls 2+0p, tools 1, in 30173, out 231, 111 ms, answer "27184" | calls 1+1p, tools 0, in 22928, out 82, 91 ms, answer "27184" | calls 1+0p, tools 0, in 22428, out 82, 80 ms, answer "UNSET" | differs |
| task-pilot | calls 1+0p, tools 0, in 14386, out 82, 61 ms, answer "UNSET" | calls 2+0p, tools 1, in 30791, out 238, 93 ms, answer "slate-otter-21" | calls 1+1p, tools 0, in 23030, out 86, 91 ms, answer "slate-otter-21" | calls 1+0p, tools 0, in 22531, out 82, 92 ms, answer "UNSET" | differs |
| task-anchor | calls 1+0p, tools 0, in 14483, out 82, 65 ms, answer "UNSET" | calls 2+0p, tools 1, in 31312, out 233, 107 ms, answer "UNSET" | calls 1+1p, tools 0, in 23136, out 82, 101 ms, answer "UNSET" | calls 1+0p, tools 0, in 22633, out 82, 97 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14579, out 82, 52 ms, answer "60733" | calls 2+0p, tools 1, in 31753, out 233, 95 ms, answer "60733" | calls 1+1p, tools 0, in 23238, out 82, 92 ms, answer "60733" | calls 1+0p, tools 0, in 22735, out 82, 82 ms, answer "60733" | differs |

**The clock**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| arm started (UTC) | 06:50:30.223 | 06:50:41.079 | 06:50:52.085 | 06:51:23.758 | differs |
| arm ended (UTC) | 06:50:41.033 | 06:50:52.069 | 06:51:23.490 | 06:51:45.480 | differs |
| arm lasted (s) | 10.8 | 11.0 | 31.4 | 21.7 | differs |
| driver's TZ at the arm's start | unset | unset | unset | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 70, 530 | 106, 512 | 868, 1732 | 356, 745 | differs |
| time from a session's last turn to the next session's first (ms) | 4294 | 4384 | 5325 | 4737 | differs |
| span of the last session, first turn to last task (ms) | 677 | 924 | 6941 | 2802 | differs |

**The requests at the arm's gateways, by gateway and caller**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| main/title: requests, bytes | 2, 4876 | 2, 4876 | 2, 4876 | 2, 4876 | = |
| main/title: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/title: additionalModelRequestFields, other members | [null,[]] | [null,[]] | [null,[]] | [null,[]] | = |
| main/title: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/title: system as sent (distinct digests) | e93a9ac8ce | e93a9ac8ce | e93a9ac8ce | e93a9ac8ce | = |
| main/title: system without the arm's path, the port and the date | e93a9ac8ce | e93a9ac8ce | e93a9ac8ce | e93a9ac8ce | = |
| main/title: tools | none | none | none | none | = |
| main/main: requests, bytes | 20, 681290 | 26, 926278 | 20, 1082601 | 20, 1071852 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | 151aafba4c | ca4013762e | b6568241d7 | 6a3ff69687 | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | eeaf8988b9 | aa65a64048 | aa65a64048 | differs |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,glob,grep,keyed_lookup,keyed_search,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | differs |
| main/memory_capture: requests, bytes | (absent) | (absent) | 17, 218117 | (absent) | differs |
| main/memory_capture: inferenceConfig | (absent) | (absent) | {"maxTokens":4096} | (absent) | differs |
| main/memory_capture: additionalModelRequestFields, other members | (absent) | (absent) | [null,[]] | (absent) | differs |
| main/memory_capture: path | (absent) | (absent) | /model/invented.scripted-model-h318/converse-stream | (absent) | differs |
| main/memory_capture: system as sent (distinct digests) | (absent) | (absent) | 2111b0f827 0c385bdd34 | (absent) | differs |
| main/memory_capture: system without the arm's path, the port and the date | (absent) | (absent) | cb25a9c332 dffed29efb | (absent) | differs |
| main/memory_capture: tools | (absent) | (absent) | none | (absent) | differs |

**The processes below the driver while the arm lived**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| opencode.exe serve: processes seen | 2 | 2 | 2 | 2 | = |
| opencode.exe serve: exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | = |
| opencode.exe serve: cwd | <ARM>/work | <ARM>/work | <ARM>/work | <ARM>/work | = |
| opencode.exe serve: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| opencode.exe serve: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| unread: ENOENT: processes seen | 1 | (absent) | (absent) | (absent) | differs |
| unread: ENOENT: exe | unread: ENOENT | (absent) | (absent) | (absent) | differs |
| unread: ENOENT: cwd | unread: ENOENT | (absent) | (absent) | (absent) | differs |
| unread: ENOENT: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | (absent) | (absent) | differs |
| unread: ENOENT: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | (absent) | (absent) | (absent) | differs |
| bun keyed-server.ts: processes seen | (absent) | 2 | (absent) | (absent) | differs |
| bun keyed-server.ts: exe | (absent) | /usr/bin/bun | (absent) | (absent) | differs |
| bun keyed-server.ts: cwd | (absent) | <ARM>/work | (absent) | (absent) | differs |
| bun keyed-server.ts: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | (absent) | differs |
| bun keyed-server.ts: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | (absent) | (absent) | differs |
| git: processes seen | (absent) | 1 | 1 | 1 | differs |
| git: exe | (absent) | /usr/bin/git | /usr/bin/git | /usr/bin/git | differs |
| git: cwd | (absent) | <ARM>/work | <ARM>/work | <ARM>/work | differs |
| git: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | differs |
| git: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | differs |
| direct_host_fixture: processes seen | (absent) | (absent) | 1 | 1 | differs |
| direct_host_fixture: exe | (absent) | (absent) | /data/tsw/checkout/target/debug/examples/direct_host_fixture | /data/tsw/checkout/target/debug/examples/direct_host_fixture | differs |
| direct_host_fixture: cwd | (absent) | (absent) | /data/tsw/checkout | /data/tsw/checkout | differs |
| direct_host_fixture: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | differs |
| direct_host_fixture: open files, processes (soft/hard) | (absent) | (absent) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | differs |

**Their environment, where an arm differs (a value of the plain list, else #digest)**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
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
| direct_host_fixture: TMPDIR | (absent) | (absent) | /data/tsw/tmp | /data/tsw/tmp | differs |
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
| direct_host_fixture: PATH | (absent) | (absent) | /opt/node/line-24/bin:/home/tsw/.pi/agent/bin:/var/lib/tsw/reserved-bin:/usr/local/bin:/usr/bin:/bin:/home/tsw/.local/bin:/home/tsw/.cargo/bin | /opt/node/line-24/bin:/home/tsw/.pi/agent/bin:/var/lib/tsw/reserved-bin:/usr/local/bin:/usr/bin:/bin:/home/tsw/.local/bin:/home/tsw/.cargo/bin | differs |
| direct_host_fixture: PI_MODEL_FALLBACK_OWN | (absent) | (absent) | {"pid":2,"dir":"/home/tsw/.pi/agent","own":{"01a2c54c-8711-7156-8308-6b53959f14bd":"amazon-bedrock/global.anthropic.claude-fable-5-2"}} | {"pid":2,"dir":"/home/tsw/.pi/agent","own":{"01a2c54c-8711-7156-8308-6b53959f14bd":"amazon-bedrock/global.anthropic.claude-fable-5-2"}} | differs |
| direct_host_fixture: OLDPWD | (absent) | (absent) | /data/tsw/tmp/h318.XT9z | /data/tsw/tmp/h318.XT9z | differs |
| direct_host_fixture: TERM_PROGRAM | (absent) | (absent) | #adb519257aeb1f37 | #adb519257aeb1f37 | differs |
| direct_host_fixture: _ | (absent) | (absent) | #21cc473fde0050ab | #21cc473fde0050ab | differs |
| direct_host_fixture: NO_COLOR | (absent) | (absent) | 1 | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | (absent) | <ARM>/host-data/fixture-config | <ARM>/host-data/fixture-config | differs |

58 of 111 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T06:50:34Z | 2026-12-30T06:50:45Z | 2026-12-30T06:51:00Z | 2026-12-30T06:51:32Z | differs |
| date_local | 2026-12-30T06:50:34+0000 | 2026-12-30T06:50:45+0000 | 2026-12-30T06:51:00+0000 | 2026-12-30T06:51:32+0000 | differs |
| env EIDNARA_LOG_PATH | #ca6db6b090b5dcf2 | #4d1e11894d94976c | #513d465a19929d89 | #ca19ff49db2d262c | differs |
| env HOME | #f88110a95d0ba803 | #a8d05b325d7305b1 | #3d367fd712e08eec | #49fd59702540a908 | differs |
| env OPENCODE_CONFIG_DIR | #07bc534d1559b17f | #e57eda93d21fbcc7 | #d9d8e5081c7f5b8e | #e60a1813dc32d95d | differs |
| env OPENCODE_PID | #dcd565d944565fbe | #00948efba5ff9f44 | #4dc7bbd8326d3148 | #8b10c74d14b842b5 | differs |
| env PWD | #d5ba0e88195ff502 | #f6d8531d8e34c3eb | #16680dff64de32dc | #89362a0e77198f61 | differs |
| env TMPDIR | #cc8ad0cbc8afb35f | #e36ad9f6bef4c299 | #9d88cb738341e54f | #a9640a320a613960 | differs |
| env XDG_CACHE_HOME | #b120cb03900a4919 | #e2d0deb73b562334 | #8c9da7ce626dbddd | #f4435aadac8747f6 | differs |
| env XDG_CONFIG_HOME | #07bc534d1559b17f | #e57eda93d21fbcc7 | #d9d8e5081c7f5b8e | #e60a1813dc32d95d | differs |
| env XDG_DATA_HOME | #4aed71d4b63a784f | #59f2b00e7e0661c3 | #8a781c1b87d6f4e1 | #9288543ecd9c3b3c | differs |
| env XDG_STATE_HOME | #d8ac99cf6f4aa87e | #e81c0c2319460207 | #a821ed88587eda53 | #9344640679b99ddb | differs |

69 of 81 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T06:50:40Z | 2026-12-30T06:50:51Z | 2026-12-30T06:51:13Z | 2026-12-30T06:51:40Z | differs |
| date_local | 2026-12-30T06:50:40+0000 | 2026-12-30T06:50:51+0000 | 2026-12-30T06:51:13+0000 | 2026-12-30T06:51:40+0000 | differs |
| env EIDNARA_LOG_PATH | #ca6db6b090b5dcf2 | #4d1e11894d94976c | #513d465a19929d89 | #ca19ff49db2d262c | differs |
| env HOME | #f88110a95d0ba803 | #a8d05b325d7305b1 | #3d367fd712e08eec | #49fd59702540a908 | differs |
| env OPENCODE_CONFIG_DIR | #07bc534d1559b17f | #e57eda93d21fbcc7 | #d9d8e5081c7f5b8e | #e60a1813dc32d95d | differs |
| env OPENCODE_PID | #d54e98a6e2a59d35 | #043fe65551546ed2 | #04c9cb5b19a0ba34 | #f8c2ce321d58ded4 | differs |
| env PWD | #d5ba0e88195ff502 | #f6d8531d8e34c3eb | #16680dff64de32dc | #89362a0e77198f61 | differs |
| env TMPDIR | #cc8ad0cbc8afb35f | #e36ad9f6bef4c299 | #9d88cb738341e54f | #a9640a320a613960 | differs |
| env XDG_CACHE_HOME | #b120cb03900a4919 | #e2d0deb73b562334 | #8c9da7ce626dbddd | #f4435aadac8747f6 | differs |
| env XDG_CONFIG_HOME | #07bc534d1559b17f | #e57eda93d21fbcc7 | #d9d8e5081c7f5b8e | #e60a1813dc32d95d | differs |
| env XDG_DATA_HOME | #4aed71d4b63a784f | #59f2b00e7e0661c3 | #8a781c1b87d6f4e1 | #9288543ecd9c3b3c | differs |
| env XDG_STATE_HOME | #d8ac99cf6f4aa87e | #e81c0c2319460207 | #a821ed88587eda53 | #9344640679b99ddb | differs |

68 of 80 rows are equal in every arm and are left out.

**The directories**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin tmp work | home keyed sbin tmp work | eidnara.log home runtime sbin tmp work | eidnara.log home runtime sbin tmp work | differs |
| arm's root at its end: entries | 160 | 152 | 8487 | 8398 | differs |
| home at its end, two levels |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ | = |

## h318-invented-opencode-aged


**The records' heads**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| head fixed.time.digest | a18887c8ac | a18887c8ac | a18887c8ac | a18887c8ac | = |
| head fixed.permissions.digest | 1f7fa27cbc | 1f7fa27cbc | 1f7fa27cbc | 1f7fa27cbc | = |
| head fixed.evidence.digest | def36d2aa0 | def36d2aa0 | def36d2aa0 | def36d2aa0 | = |
| head fixed.model.digest | cc58b7d0cc | cc58b7d0cc | cc58b7d0cc | cc58b7d0cc | = |
| head fixed.budget | 6e3397834a | 6e3397834a | 6e3397834a | 6e3397834a | = |
| head run (without work_turns) | {"sandbox":"off","had":{"environment":"3e1a137e67d1812dec5d16ea6a7e1550d6255e7f419130bec761c6e46cabd776","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"}} | {"sandbox":"off","had":{"environment":"3e1a137e67d1812dec5d16ea6a7e1550d6255e7f419130bec761c6e46cabd776","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"}} | {"sandbox":"off","had":{"environment":"3e1a137e67d1812dec5d16ea6a7e1550d6255e7f419130bec761c6e46cabd776","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"},"search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":9}} | {"sandbox":"off","had":{"environment":"3e1a137e67d1812dec5d16ea6a7e1550d6255e7f419130bec761c6e46cabd776","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"},"search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":0}} | differs |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 14100, out 82, 56 ms, answer "UNSET" | calls 2+0p, tools 1, in 29187, out 234, 105 ms, answer "4417" | calls 1+1p, tools 0, in 22778, out 82, 93 ms, answer "4417" | calls 1+0p, tools 0, in 22229, out 82, 82 ms, answer "UNSET" | differs |
| task-callsign | calls 1+0p, tools 0, in 14195, out 82, 55 ms, answer "UNSET" | calls 2+0p, tools 1, in 29737, out 236, 112 ms, answer "amber-kestrel-63" | calls 1+1p, tools 0, in 22877, out 87, 100 ms, answer "amber-kestrel-63" | calls 1+0p, tools 0, in 22328, out 82, 82 ms, answer "UNSET" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14289, out 82, 53 ms, answer "UNSET" | calls 2+0p, tools 1, in 30291, out 231, 122 ms, answer "27184" | calls 1+1p, tools 0, in 22982, out 82, 93 ms, answer "27184" | calls 1+0p, tools 0, in 22428, out 82, 86 ms, answer "UNSET" | differs |
| task-pilot | calls 1+0p, tools 0, in 14386, out 82, 65 ms, answer "UNSET" | calls 2+0p, tools 1, in 30909, out 238, 95 ms, answer "slate-otter-21" | calls 1+1p, tools 0, in 23085, out 86, 93 ms, answer "slate-otter-21" | calls 1+0p, tools 0, in 22531, out 82, 108 ms, answer "UNSET" | differs |
| task-anchor | calls 1+0p, tools 0, in 14483, out 82, 66 ms, answer "UNSET" | calls 2+0p, tools 1, in 31430, out 233, 94 ms, answer "UNSET" | calls 1+1p, tools 0, in 23190, out 82, 94 ms, answer "UNSET" | calls 1+0p, tools 0, in 22633, out 82, 104 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14579, out 82, 54 ms, answer "60733" | calls 2+0p, tools 1, in 31871, out 233, 94 ms, answer "60733" | calls 1+1p, tools 0, in 23293, out 82, 90 ms, answer "60733" | calls 1+0p, tools 0, in 22735, out 82, 83 ms, answer "60733" | differs |

**The clock**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| arm started (UTC) | 06:51:45.744 | 06:52:04.644 | 06:52:24.147 | 06:53:07.855 | differs |
| arm ended (UTC) | 06:52:04.618 | 06:52:24.118 | 06:53:07.592 | 06:53:40.107 | differs |
| arm lasted (s) | 18.9 | 19.5 | 43.4 | 32.3 | differs |
| driver's TZ at the arm's start | unset | unset | unset | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 57, 342 | 95, 348 | 877, 1719 | 354, 690 | differs |
| time from a session's last turn to the next session's first (ms) | 4209, 4219, 4233 | 4300, 4228, 4296 | 5291, 5288, 5291 | 4819, 4672, 4878 | differs |
| span of the last session, first turn to last task (ms) | 695 | 925 | 6941 | 2822 | differs |

**The requests at the arm's gateways, by gateway and caller**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| main/title: requests, bytes | 4, 9720 | 4, 9720 | 4, 9720 | 4, 9720 | = |
| main/title: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/title: additionalModelRequestFields, other members | [null,[]] | [null,[]] | [null,[]] | [null,[]] | = |
| main/title: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/title: system as sent (distinct digests) | e93a9ac8ce | e93a9ac8ce | e93a9ac8ce | e93a9ac8ce | = |
| main/title: system without the arm's path, the port and the date | e93a9ac8ce | e93a9ac8ce | e93a9ac8ce | e93a9ac8ce | = |
| main/title: tools | none | none | none | none | = |
| main/main: requests, bytes | 27, 910889 | 33, 1163963 | 27, 1460545 | 27, 1437876 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | 4a547aa80e | 0250ebded4 | b0c18074e2 | d4c6f6104a | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | eeaf8988b9 | aa65a64048 | aa65a64048 | differs |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,glob,grep,keyed_lookup,keyed_search,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | differs |
| main/memory_capture: requests, bytes | (absent) | (absent) | 21, 272093 | (absent) | differs |
| main/memory_capture: inferenceConfig | (absent) | (absent) | {"maxTokens":4096} | (absent) | differs |
| main/memory_capture: additionalModelRequestFields, other members | (absent) | (absent) | [null,[]] | (absent) | differs |
| main/memory_capture: path | (absent) | (absent) | /model/invented.scripted-model-h318/converse-stream | (absent) | differs |
| main/memory_capture: system as sent (distinct digests) | (absent) | (absent) | 4995887081 ff7a105d01 01182e09ca 765a879caf | (absent) | differs |
| main/memory_capture: system without the arm's path, the port and the date | (absent) | (absent) | 1707195c75 694cf256d2 187c484ae7 db89cfecd7 | (absent) | differs |
| main/memory_capture: tools | (absent) | (absent) | none | (absent) | differs |

**The processes below the driver while the arm lived**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| opencode.exe serve: processes seen | 4 | 4 | 4 | 4 | = |
| opencode.exe serve: exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | = |
| opencode.exe serve: cwd | <ARM>/work | <ARM>/work | <ARM>/work | <ARM>/work | = |
| opencode.exe serve: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| opencode.exe serve: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| git: processes seen | 2 | 2 | 3 | 2 | differs |
| git: exe | /usr/bin/git | /usr/bin/git | /usr/bin/git | /usr/bin/git | = |
| git: cwd | <ARM>/work | <ARM>/work | <ARM>/work | <ARM>/work | = |
| git: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| git: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| bun keyed-server.ts: processes seen | (absent) | 4 | (absent) | (absent) | differs |
| bun keyed-server.ts: exe | (absent) | /usr/bin/bun | (absent) | (absent) | differs |
| bun keyed-server.ts: cwd | (absent) | <ARM>/work | (absent) | (absent) | differs |
| bun keyed-server.ts: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | (absent) | differs |
| bun keyed-server.ts: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | (absent) | (absent) | differs |
| unread: ENOENT: processes seen | (absent) | 1 | (absent) | (absent) | differs |
| unread: ENOENT: exe | (absent) | unread: ENOENT | (absent) | (absent) | differs |
| unread: ENOENT: cwd | (absent) | <ARM>/work | (absent) | (absent) | differs |
| unread: ENOENT: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | (absent) | differs |
| unread: ENOENT: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | (absent) | (absent) | differs |
| direct_host_fixture: processes seen | (absent) | (absent) | 1 | 1 | differs |
| direct_host_fixture: exe | (absent) | (absent) | /data/tsw/checkout/target/debug/examples/direct_host_fixture | /data/tsw/checkout/target/debug/examples/direct_host_fixture | differs |
| direct_host_fixture: cwd | (absent) | (absent) | /data/tsw/checkout | /data/tsw/checkout | differs |
| direct_host_fixture: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | differs |
| direct_host_fixture: open files, processes (soft/hard) | (absent) | (absent) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | differs |

**Their environment, where an arm differs (a value of the plain list, else #digest)**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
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
| direct_host_fixture: TMPDIR | (absent) | (absent) | /data/tsw/tmp | /data/tsw/tmp | differs |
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
| direct_host_fixture: PATH | (absent) | (absent) | /opt/node/line-24/bin:/home/tsw/.pi/agent/bin:/var/lib/tsw/reserved-bin:/usr/local/bin:/usr/bin:/bin:/home/tsw/.local/bin:/home/tsw/.cargo/bin | /opt/node/line-24/bin:/home/tsw/.pi/agent/bin:/var/lib/tsw/reserved-bin:/usr/local/bin:/usr/bin:/bin:/home/tsw/.local/bin:/home/tsw/.cargo/bin | differs |
| direct_host_fixture: PI_MODEL_FALLBACK_OWN | (absent) | (absent) | {"pid":2,"dir":"/home/tsw/.pi/agent","own":{"01a2c54c-8711-7156-8308-6b53959f14bd":"amazon-bedrock/global.anthropic.claude-fable-5-2"}} | {"pid":2,"dir":"/home/tsw/.pi/agent","own":{"01a2c54c-8711-7156-8308-6b53959f14bd":"amazon-bedrock/global.anthropic.claude-fable-5-2"}} | differs |
| direct_host_fixture: OLDPWD | (absent) | (absent) | /data/tsw/tmp/h318.XT9z | /data/tsw/tmp/h318.XT9z | differs |
| direct_host_fixture: TERM_PROGRAM | (absent) | (absent) | #adb519257aeb1f37 | #adb519257aeb1f37 | differs |
| direct_host_fixture: _ | (absent) | (absent) | #21cc473fde0050ab | #21cc473fde0050ab | differs |
| direct_host_fixture: NO_COLOR | (absent) | (absent) | 1 | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | (absent) | <ARM>/host-data/fixture-config | <ARM>/host-data/fixture-config | differs |

58 of 111 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T06:51:54Z | 2026-12-30T06:52:13Z | 2026-12-30T06:52:39Z | 2026-12-30T06:53:21Z | differs |
| date_local | 2026-12-30T06:51:54+0000 | 2026-12-30T06:52:13+0000 | 2026-12-30T06:52:39+0000 | 2026-12-30T06:53:21+0000 | differs |
| env EIDNARA_LOG_PATH | #d9e3c8bee54ca943 | #bb48a3f59393c6d0 | #7f5b6d297ab14d96 | #d434c672d104477d | differs |
| env HOME | #54a72fe3ca897d7d | #cbcd76bb549e51d0 | #3e47c2ecb650a77d | #c1bac90906b0d754 | differs |
| env OPENCODE_CONFIG_DIR | #3878809e1d98f28a | #46ccd0ddf434d9ce | #b7c9af23774265ad | #3cfedf3c382034e8 | differs |
| env OPENCODE_PID | #bf8d1164ab664f2f | #de5541f49b30b553 | #5d62c5413f534961 | #d3efb2854232d5cc | differs |
| env PWD | #67b0e0308adca08d | #33634b14c5f2a652 | #620f76f2c707026e | #1be1f1f3bdffb0e5 | differs |
| env TMPDIR | #118ca0ab7763c3b1 | #69407f9bbe041a4f | #4bfad6c9620241d5 | #a8606773557e377c | differs |
| env XDG_CACHE_HOME | #71b9b27303afc280 | #b7b873b880e5efb4 | #cf2f5774179d4cc7 | #c5fb9d0416fb05c3 | differs |
| env XDG_CONFIG_HOME | #3878809e1d98f28a | #46ccd0ddf434d9ce | #b7c9af23774265ad | #3cfedf3c382034e8 | differs |
| env XDG_DATA_HOME | #63025a80dae19eda | #3ccf79c7d1ac2736 | #1b1ddca6eff30e18 | #7c6d2d5e3d3403c4 | differs |
| env XDG_STATE_HOME | #06e0db03138493c0 | #9b89952a40ac225c | #544cad97caae226a | #9f5256bfaa3c852c | differs |

68 of 80 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T06:52:03Z | 2026-12-30T06:52:23Z | 2026-12-30T06:52:59Z | 2026-12-30T06:53:35Z | differs |
| date_local | 2026-12-30T06:52:03+0000 | 2026-12-30T06:52:23+0000 | 2026-12-30T06:52:59+0000 | 2026-12-30T06:53:35+0000 | differs |
| env EIDNARA_LOG_PATH | #d9e3c8bee54ca943 | #bb48a3f59393c6d0 | #7f5b6d297ab14d96 | #d434c672d104477d | differs |
| env HOME | #54a72fe3ca897d7d | #cbcd76bb549e51d0 | #3e47c2ecb650a77d | #c1bac90906b0d754 | differs |
| env OPENCODE_CONFIG_DIR | #3878809e1d98f28a | #46ccd0ddf434d9ce | #b7c9af23774265ad | #3cfedf3c382034e8 | differs |
| env OPENCODE_PID | #0181397028a12ff5 | #24c7f39cfef6bd73 | #e626440b93c7e4d8 | #43ef53ca370069bd | differs |
| env PWD | #67b0e0308adca08d | #33634b14c5f2a652 | #620f76f2c707026e | #1be1f1f3bdffb0e5 | differs |
| env TMPDIR | #118ca0ab7763c3b1 | #69407f9bbe041a4f | #4bfad6c9620241d5 | #a8606773557e377c | differs |
| env XDG_CACHE_HOME | #71b9b27303afc280 | #b7b873b880e5efb4 | #cf2f5774179d4cc7 | #c5fb9d0416fb05c3 | differs |
| env XDG_CONFIG_HOME | #3878809e1d98f28a | #46ccd0ddf434d9ce | #b7c9af23774265ad | #3cfedf3c382034e8 | differs |
| env XDG_DATA_HOME | #63025a80dae19eda | #3ccf79c7d1ac2736 | #1b1ddca6eff30e18 | #7c6d2d5e3d3403c4 | differs |
| env XDG_STATE_HOME | #06e0db03138493c0 | #9b89952a40ac225c | #544cad97caae226a | #9f5256bfaa3c852c | differs |

68 of 80 rows are equal in every arm and are left out.

**The directories**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin tmp work | home keyed sbin tmp work | eidnara.log home runtime sbin tmp work | eidnara.log home runtime sbin tmp work | differs |
| arm's root at its end: entries | 71 | 74 | 8575 | 8398 | differs |
| home at its end, two levels |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ | = |
