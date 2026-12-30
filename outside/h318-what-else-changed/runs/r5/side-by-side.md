
## h318-invented-opencode-fresh


**The records' heads**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| head fixed.time.digest | a18887c8ac | a18887c8ac | a18887c8ac | a18887c8ac | = |
| head fixed.permissions.digest | 1f7fa27cbc | 1f7fa27cbc | 1f7fa27cbc | 1f7fa27cbc | = |
| head fixed.evidence.digest | 3fafd156a4 | 3fafd156a4 | 3fafd156a4 | 3fafd156a4 | = |
| head fixed.model.digest | cc58b7d0cc | cc58b7d0cc | cc58b7d0cc | cc58b7d0cc | = |
| head fixed.budget | 6e3397834a | 6e3397834a | 6e3397834a | 6e3397834a | = |
| head run (without work_turns) | {"sandbox":"off"} | {"sandbox":"off"} | {"sandbox":"off","search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":8}} | {"sandbox":"off","search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":0}} | differs |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 14100, out 82, 828 ms, answer "UNSET" | calls 2+0p, tools 1, in 29128, out 234, 1241 ms, answer "4417" | calls 1+1p, tools 0, in 22724, out 82, 248 ms, answer "4417" | calls 1+0p, tools 0, in 22229, out 82, 262 ms, answer "UNSET" | differs |
| task-callsign | calls 1+0p, tools 0, in 14195, out 82, 688 ms, answer "UNSET" | calls 2+0p, tools 1, in 29619, out 236, 1240 ms, answer "amber-kestrel-63" | calls 1+1p, tools 0, in 22823, out 87, 251 ms, answer "amber-kestrel-63" | calls 1+0p, tools 0, in 22328, out 82, 283 ms, answer "UNSET" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14289, out 82, 622 ms, answer "UNSET" | calls 2+0p, tools 1, in 30173, out 231, 1217 ms, answer "27184" | calls 1+1p, tools 0, in 22928, out 82, 246 ms, answer "27184" | calls 1+0p, tools 0, in 22428, out 82, 267 ms, answer "UNSET" | differs |
| task-pilot | calls 1+0p, tools 0, in 14386, out 82, 578 ms, answer "UNSET" | calls 2+0p, tools 1, in 30791, out 238, 1187 ms, answer "slate-otter-21" | calls 1+1p, tools 0, in 23030, out 86, 248 ms, answer "slate-otter-21" | calls 1+0p, tools 0, in 22531, out 82, 248 ms, answer "UNSET" | differs |
| task-anchor | calls 1+0p, tools 0, in 14483, out 82, 628 ms, answer "UNSET" | calls 2+0p, tools 1, in 31312, out 233, 692 ms, answer "UNSET" | calls 1+1p, tools 0, in 23136, out 82, 272 ms, answer "UNSET" | calls 1+0p, tools 0, in 22633, out 82, 249 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14579, out 82, 577 ms, answer "60733" | calls 2+0p, tools 1, in 31753, out 233, 691 ms, answer "60733" | calls 1+1p, tools 0, in 23238, out 82, 254 ms, answer "60733" | calls 1+0p, tools 0, in 22735, out 82, 251 ms, answer "60733" | differs |

**The clock**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| arm started (UTC) | 06:29:15.403 | 06:30:00.661 | 06:30:50.930 | 06:31:45.599 | differs |
| arm ended (UTC) | 06:30:00.563 | 06:30:50.833 | 06:31:44.198 | 06:32:27.309 | differs |
| arm lasted (s) | 45.2 | 50.2 | 53.3 | 41.7 | differs |
| driver's TZ at the arm's start | unset | unset | unset | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 660, 3073 | 899, 4212 | 1101, 3678 | 560, 1893 | differs |
| time from a session's last turn to the next session's first (ms) | 16167 | 16789 | 6460 | 5887 | differs |
| span of the last session, first turn to last task (ms) | 7192 | 10352 | 10249 | 5148 | differs |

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
| main/main: system as sent (distinct digests) | 7d86eb895b | e69aac4d5b | 973717d29f | 88d29af4ec | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | eeaf8988b9 | aa65a64048 | aa65a64048 | differs |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,glob,grep,keyed_lookup,keyed_search,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | differs |
| main/memory_capture: requests, bytes | (absent) | (absent) | 17, 218117 | (absent) | differs |
| main/memory_capture: inferenceConfig | (absent) | (absent) | {"maxTokens":4096} | (absent) | differs |
| main/memory_capture: additionalModelRequestFields, other members | (absent) | (absent) | [null,[]] | (absent) | differs |
| main/memory_capture: path | (absent) | (absent) | /model/invented.scripted-model-h318/converse-stream | (absent) | differs |
| main/memory_capture: system as sent (distinct digests) | (absent) | (absent) | 4945f38afb 99d33f1742 | (absent) | differs |
| main/memory_capture: system without the arm's path, the port and the date | (absent) | (absent) | 484d368461 9b85cbe4ac | (absent) | differs |
| main/memory_capture: tools | (absent) | (absent) | none | (absent) | differs |

**The processes below the driver while the arm lived**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| strace: processes seen | 1 | (absent) | (absent) | (absent) | differs |
| strace: exe | /usr/bin/strace | (absent) | (absent) | (absent) | differs |
| strace: cwd | /data/tsw/checkout | (absent) | (absent) | (absent) | differs |
| strace: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | (absent) | (absent) | differs |
| strace: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | (absent) | (absent) | (absent) | differs |
| opencode.exe serve: processes seen | 2 | 2 | 2 | 2 | = |
| opencode.exe serve: exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | = |
| opencode.exe serve: cwd | <ARM>/work | <ARM>/work | <ARM>/work | <ARM>/work | = |
| opencode.exe serve: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| opencode.exe serve: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| git: processes seen | 3 | 3 | 1 | 1 | differs |
| git: exe | /usr/bin/git | /usr/bin/git | /usr/bin/git | /usr/bin/git | = |
| git: cwd | <ARM>/work | <ARM>/work | <ARM>/work | <ARM>/work | = |
| git: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| git: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| bun keyed-server.ts: processes seen | (absent) | 2 | (absent) | (absent) | differs |
| bun keyed-server.ts: exe | (absent) | /usr/bin/bun | (absent) | (absent) | differs |
| bun keyed-server.ts: cwd | (absent) | <ARM>/work | (absent) | (absent) | differs |
| bun keyed-server.ts: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | (absent) | differs |
| bun keyed-server.ts: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | (absent) | (absent) | differs |
| unread: ENOENT: processes seen | (absent) | 2 | (absent) | (absent) | differs |
| unread: ENOENT: exe | (absent) | unread: ENOENT | (absent) | (absent) | differs |
| unread: ENOENT: cwd | (absent) | unread: ENOENT | (absent) | (absent) | differs |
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
| opencode.exe serve: PATH | /usr/local/bin:/usr/bin:/bin | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| direct_host_fixture: PATH | (absent) | (absent) | /opt/node/line-24/bin:/home/tsw/.pi/agent/bin:/var/lib/tsw/reserved-bin:/usr/local/bin:/usr/bin:/bin:/home/tsw/.local/bin:/home/tsw/.cargo/bin | /opt/node/line-24/bin:/home/tsw/.pi/agent/bin:/var/lib/tsw/reserved-bin:/usr/local/bin:/usr/bin:/bin:/home/tsw/.local/bin:/home/tsw/.cargo/bin | differs |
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
| direct_host_fixture: PI_MODEL_FALLBACK_OWN | (absent) | (absent) | {"pid":2,"dir":"/home/tsw/.pi/agent","own":{"01a2c54c-8711-7156-8308-6b53959f14bd":"amazon-bedrock/global.anthropic.claude-fable-5-2"}} | {"pid":2,"dir":"/home/tsw/.pi/agent","own":{"01a2c54c-8711-7156-8308-6b53959f14bd":"amazon-bedrock/global.anthropic.claude-fable-5-2"}} | differs |
| direct_host_fixture: OLDPWD | (absent) | (absent) | /data/tsw/tmp/h318.XT9z | /data/tsw/tmp/h318.XT9z | differs |
| direct_host_fixture: TERM_PROGRAM | (absent) | (absent) | #adb519257aeb1f37 | #adb519257aeb1f37 | differs |
| direct_host_fixture: _ | (absent) | (absent) | #9e6a066191f4cb14 | #9e6a066191f4cb14 | differs |
| direct_host_fixture: NO_COLOR | (absent) | (absent) | 1 | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | (absent) | <ARM>/host-data/fixture-config | <ARM>/host-data/fixture-config | differs |

57 of 111 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T06:29:21Z | 2026-12-30T06:30:06Z | 2026-12-30T06:31:13Z | 2026-12-30T06:32:08Z | differs |
| date_local | 2026-12-30T06:29:21+0000 | 2026-12-30T06:30:06+0000 | 2026-12-30T06:31:13+0000 | 2026-12-30T06:32:08+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #3f75f7adf32a1df0 | #844270c80e34df95 | #a6e3ae0697fbfcb1 | #f364e1c6a0b6e594 | differs |
| env HOME | #de4921e1e9314891 | #ca7c8bd863ae0909 | #939df0fd59a6ca1b | #2da68cfed7569d8d | differs |
| env OPENCODE_CONFIG_DIR | #5cc62b1eaaa70e40 | #f1aa2fecb0e4be0f | #26d445282e09326f | #2ee1fbff1dc0ccfc | differs |
| env OPENCODE_PID | #4b7216c4e9b6b091 | #5d6a428eb7659c21 | #4c4cc6e02ad02949 | #1ea3f644f9675aa9 | differs |
| env PATH | #dd84e6074da39df7 | #dd84e6074da39df7 | #909eaba6e602ed91 | #909eaba6e602ed91 | differs |
| env PWD | #a92c864158174a5b | #cbec748caba3109f | #c5584f5bca8c3537 | #ff8be10433c56f85 | differs |
| env TMPDIR | #6d35ea4cefae250b | #469eca806bf537c5 | #1024ae3155c1fd1d | #110d685ca612f102 | differs |
| env XDG_CACHE_HOME | #fb44a3c2101e8bbf | #09ebf6f587a54e32 | #da9eea39028176d0 | #948b0b90954e389b | differs |
| env XDG_CONFIG_HOME | #5cc62b1eaaa70e40 | #f1aa2fecb0e4be0f | #26d445282e09326f | #2ee1fbff1dc0ccfc | differs |
| env XDG_DATA_HOME | #26a31a965d516c38 | #3a5210519bb6b0d1 | #ab104751afbe2582 | #e43bc0eafe84ece2 | differs |
| env XDG_STATE_HOME | #446c1bb6ec559114 | #dfb35797535889b7 | #e5705dd6c367e8d9 | #6526c3971d250486 | differs |

66 of 81 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T06:29:43Z | 2026-12-30T06:30:29Z | 2026-12-30T06:31:31Z | 2026-12-30T06:32:20Z | differs |
| date_local | 2026-12-30T06:29:43+0000 | 2026-12-30T06:30:29+0000 | 2026-12-30T06:31:31+0000 | 2026-12-30T06:32:20+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #3f75f7adf32a1df0 | #844270c80e34df95 | #a6e3ae0697fbfcb1 | #f364e1c6a0b6e594 | differs |
| env HOME | #de4921e1e9314891 | #ca7c8bd863ae0909 | #939df0fd59a6ca1b | #2da68cfed7569d8d | differs |
| env OPENCODE_CONFIG_DIR | #5cc62b1eaaa70e40 | #f1aa2fecb0e4be0f | #26d445282e09326f | #2ee1fbff1dc0ccfc | differs |
| env OPENCODE_PID | #8fc9c60c9c9e6d32 | #a9c0e99855acb263 | #79a7cba1931b3377 | #eec69846c221b10c | differs |
| env PATH | #dd84e6074da39df7 | #dd84e6074da39df7 | #909eaba6e602ed91 | #909eaba6e602ed91 | differs |
| env PWD | #a92c864158174a5b | #cbec748caba3109f | #c5584f5bca8c3537 | #ff8be10433c56f85 | differs |
| env TMPDIR | #6d35ea4cefae250b | #469eca806bf537c5 | #1024ae3155c1fd1d | #110d685ca612f102 | differs |
| env XDG_CACHE_HOME | #fb44a3c2101e8bbf | #09ebf6f587a54e32 | #da9eea39028176d0 | #948b0b90954e389b | differs |
| env XDG_CONFIG_HOME | #5cc62b1eaaa70e40 | #f1aa2fecb0e4be0f | #26d445282e09326f | #2ee1fbff1dc0ccfc | differs |
| env XDG_DATA_HOME | #26a31a965d516c38 | #3a5210519bb6b0d1 | #ab104751afbe2582 | #e43bc0eafe84ece2 | differs |
| env XDG_STATE_HOME | #446c1bb6ec559114 | #dfb35797535889b7 | #e5705dd6c367e8d9 | #6526c3971d250486 | differs |
| env npm_config_user_agent | #0272ed8fb2614490 | #0272ed8fb2614490 | (absent) | (absent) | differs |

65 of 81 rows are equal in every arm and are left out.

**The directories**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin tmp work | home keyed sbin tmp work | eidnara.log home runtime sbin tmp work | eidnara.log home runtime sbin tmp work | differs |
| arm's root at its end: entries | 472 | 481 | 8487 | 8398 | differs |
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
| head run (without work_turns) | {"sandbox":"off"} | {"sandbox":"off"} | {"sandbox":"off","search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":9}} | {"sandbox":"off","search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":0}} | differs |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 14100, out 82, 205 ms, answer "UNSET" | calls 2+0p, tools 1, in 29187, out 234, 423 ms, answer "4417" | calls 1+1p, tools 0, in 22778, out 82, 262 ms, answer "4417" | calls 1+0p, tools 0, in 22229, out 82, 240 ms, answer "UNSET" | differs |
| task-callsign | calls 1+0p, tools 0, in 14195, out 82, 205 ms, answer "UNSET" | calls 2+0p, tools 1, in 29737, out 236, 448 ms, answer "amber-kestrel-63" | calls 1+1p, tools 0, in 22877, out 87, 249 ms, answer "amber-kestrel-63" | calls 1+0p, tools 0, in 22328, out 82, 266 ms, answer "UNSET" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14289, out 82, 210 ms, answer "UNSET" | calls 2+0p, tools 1, in 30291, out 231, 433 ms, answer "27184" | calls 1+1p, tools 0, in 22982, out 82, 249 ms, answer "27184" | calls 1+0p, tools 0, in 22428, out 82, 246 ms, answer "UNSET" | differs |
| task-pilot | calls 1+0p, tools 0, in 14386, out 82, 219 ms, answer "UNSET" | calls 2+0p, tools 1, in 30909, out 238, 454 ms, answer "slate-otter-21" | calls 1+1p, tools 0, in 23085, out 86, 289 ms, answer "slate-otter-21" | calls 1+0p, tools 0, in 22531, out 82, 237 ms, answer "UNSET" | differs |
| task-anchor | calls 1+0p, tools 0, in 14483, out 82, 214 ms, answer "UNSET" | calls 2+0p, tools 1, in 31430, out 233, 435 ms, answer "UNSET" | calls 1+1p, tools 0, in 23190, out 82, 265 ms, answer "UNSET" | calls 1+0p, tools 0, in 22633, out 82, 268 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14579, out 82, 237 ms, answer "60733" | calls 2+0p, tools 1, in 31871, out 233, 439 ms, answer "60733" | calls 1+1p, tools 0, in 23293, out 82, 247 ms, answer "60733" | calls 1+0p, tools 0, in 22735, out 82, 241 ms, answer "60733" | differs |

**The clock**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| arm started (UTC) | 06:32:28.699 | 06:32:54.620 | 06:33:25.551 | 06:34:36.893 | differs |
| arm ended (UTC) | 06:32:54.602 | 06:33:25.522 | 06:34:35.484 | 06:35:31.226 | differs |
| arm lasted (s) | 25.9 | 30.9 | 69.9 | 54.3 | differs |
| driver's TZ at the arm's start | unset | unset | unset | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 219, 1326 | 432, 1377 | 1113, 2447 | 575, 1759 | differs |
| time from a session's last turn to the next session's first (ms) | 5269, 3052, 5311 | 5505, 5493, 5661 | 6843, 6833, 7071 | 5941, 5911, 6044 | differs |
| span of the last session, first turn to last task (ms) | 2620 | 3817 | 9090 | 5089 | differs |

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
| main/main: system as sent (distinct digests) | 675d07935c | 7ff133a4b9 | c462f9762c | 7ed204f3b8 | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | eeaf8988b9 | aa65a64048 | aa65a64048 | differs |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,glob,grep,keyed_lookup,keyed_search,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | differs |
| main/memory_capture: requests, bytes | (absent) | (absent) | 24, 310441 | (absent) | differs |
| main/memory_capture: inferenceConfig | (absent) | (absent) | {"maxTokens":4096} | (absent) | differs |
| main/memory_capture: additionalModelRequestFields, other members | (absent) | (absent) | [null,[]] | (absent) | differs |
| main/memory_capture: path | (absent) | (absent) | /model/invented.scripted-model-h318/converse-stream | (absent) | differs |
| main/memory_capture: system as sent (distinct digests) | (absent) | (absent) | dd81532af4 6df6021bb4 d5ec2e7635 8c8048d134 | (absent) | differs |
| main/memory_capture: system without the arm's path, the port and the date | (absent) | (absent) | c5ea26b06a 54d0a0eea9 7ffe583bd4 73446cf8cb | (absent) | differs |
| main/memory_capture: tools | (absent) | (absent) | none | (absent) | differs |

**The processes below the driver while the arm lived**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| opencode.exe serve: processes seen | 4 | 4 | 4 | 4 | = |
| opencode.exe serve: exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | = |
| opencode.exe serve: cwd | <ARM>/work | <ARM>/work | <ARM>/work | <ARM>/work | = |
| opencode.exe serve: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| opencode.exe serve: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| git: processes seen | 2 | 6 | 4 | 1 | differs |
| git: exe | /usr/bin/git | /usr/bin/git | /usr/bin/git | /usr/bin/git | = |
| git: cwd | <ARM>/work | <ARM>/work | <ARM>/work | <ARM>/work | = |
| git: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| git: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| bun keyed-server.ts: processes seen | (absent) | 4 | (absent) | (absent) | differs |
| bun keyed-server.ts: exe | (absent) | /usr/bin/bun | (absent) | (absent) | differs |
| bun keyed-server.ts: cwd | (absent) | <ARM>/work | (absent) | (absent) | differs |
| bun keyed-server.ts: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | (absent) | differs |
| bun keyed-server.ts: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | (absent) | (absent) | differs |
| unread: ENOENT: processes seen | (absent) | 3 | (absent) | (absent) | differs |
| unread: ENOENT: exe | (absent) | unread: ENOENT | (absent) | (absent) | differs |
| unread: ENOENT: cwd | (absent) | unread: ENOENT / <ARM>/work | (absent) | (absent) | differs |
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
| opencode.exe serve: PATH | /usr/local/bin:/usr/bin:/bin | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| direct_host_fixture: PATH | (absent) | (absent) | /opt/node/line-24/bin:/home/tsw/.pi/agent/bin:/var/lib/tsw/reserved-bin:/usr/local/bin:/usr/bin:/bin:/home/tsw/.local/bin:/home/tsw/.cargo/bin | /opt/node/line-24/bin:/home/tsw/.pi/agent/bin:/var/lib/tsw/reserved-bin:/usr/local/bin:/usr/bin:/bin:/home/tsw/.local/bin:/home/tsw/.cargo/bin | differs |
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
| direct_host_fixture: PI_MODEL_FALLBACK_OWN | (absent) | (absent) | {"pid":2,"dir":"/home/tsw/.pi/agent","own":{"01a2c54c-8711-7156-8308-6b53959f14bd":"amazon-bedrock/global.anthropic.claude-fable-5-2"}} | {"pid":2,"dir":"/home/tsw/.pi/agent","own":{"01a2c54c-8711-7156-8308-6b53959f14bd":"amazon-bedrock/global.anthropic.claude-fable-5-2"}} | differs |
| direct_host_fixture: OLDPWD | (absent) | (absent) | /data/tsw/tmp/h318.XT9z | /data/tsw/tmp/h318.XT9z | differs |
| direct_host_fixture: TERM_PROGRAM | (absent) | (absent) | #adb519257aeb1f37 | #adb519257aeb1f37 | differs |
| direct_host_fixture: _ | (absent) | (absent) | #9e6a066191f4cb14 | #9e6a066191f4cb14 | differs |
| direct_host_fixture: NO_COLOR | (absent) | (absent) | 1 | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | (absent) | <ARM>/host-data/fixture-config | <ARM>/host-data/fixture-config | differs |

57 of 111 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T06:32:39Z | 2026-12-30T06:33:06Z | 2026-12-30T06:33:57Z | 2026-12-30T06:35:05Z | differs |
| date_local | 2026-12-30T06:32:39+0000 | 2026-12-30T06:33:06+0000 | 2026-12-30T06:33:57+0000 | 2026-12-30T06:35:05+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #d0f64f64a0e8778d | #8f2be1440f35367a | #a272dc01233d4c42 | #f5f9578cdc76ce0d | differs |
| env HOME | #393e43646117d6c9 | #47981d479448929f | #8f6526ddf7127ba0 | #640b3f144cbe4226 | differs |
| env OPENCODE_CONFIG_DIR | #4ca0c307ce81ba62 | #2edc1d4c894f0ec8 | #c34c0ca67412cba8 | #d776ba2827eb1556 | differs |
| env OPENCODE_PID | #74646ce7089ccd59 | #c2c3f5dac5b8d750 | #85f4e9026fec066a | #a2dfed88c2580127 | differs |
| env PATH | #dd84e6074da39df7 | #dd84e6074da39df7 | #909eaba6e602ed91 | #909eaba6e602ed91 | differs |
| env PWD | #ab728f6d988556f1 | #dea8ddba5b7017b4 | #6ce72300b15a91fa | #586f7ffd77cb6070 | differs |
| env TMPDIR | #8b662710be431ca0 | #e69b5ba96b592247 | #1d14963e1d5ed082 | #11de70a92b9910a7 | differs |
| env XDG_CACHE_HOME | #415fa3bb0ec3dc05 | #43ecf28391b4b2e6 | #f2c8bb894e6ea944 | #72e700c111a0e108 | differs |
| env XDG_CONFIG_HOME | #4ca0c307ce81ba62 | #2edc1d4c894f0ec8 | #c34c0ca67412cba8 | #d776ba2827eb1556 | differs |
| env XDG_DATA_HOME | #add928d40ecf8d17 | #33b628f37a0d390e | #309a81f84d668ac3 | #2efae1dda6603984 | differs |
| env XDG_STATE_HOME | #0a6b08eaf104200d | #e5290471ec1ea5f7 | #9fcdcf3953cf994f | #2e98691433631e3e | differs |

65 of 80 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T06:32:51Z | 2026-12-30T06:33:21Z | 2026-12-30T06:34:24Z | 2026-12-30T06:35:24Z | differs |
| date_local | 2026-12-30T06:32:51+0000 | 2026-12-30T06:33:21+0000 | 2026-12-30T06:34:24+0000 | 2026-12-30T06:35:24+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #d0f64f64a0e8778d | #8f2be1440f35367a | #a272dc01233d4c42 | #f5f9578cdc76ce0d | differs |
| env HOME | #393e43646117d6c9 | #47981d479448929f | #8f6526ddf7127ba0 | #640b3f144cbe4226 | differs |
| env OPENCODE_CONFIG_DIR | #4ca0c307ce81ba62 | #2edc1d4c894f0ec8 | #c34c0ca67412cba8 | #d776ba2827eb1556 | differs |
| env OPENCODE_PID | #41b1f3a822f8671c | #68a6c82535c2a7a9 | #b91a5359ce4ba460 | #9284c6b979c99898 | differs |
| env PATH | #dd84e6074da39df7 | #dd84e6074da39df7 | #909eaba6e602ed91 | #909eaba6e602ed91 | differs |
| env PWD | #ab728f6d988556f1 | #dea8ddba5b7017b4 | #6ce72300b15a91fa | #586f7ffd77cb6070 | differs |
| env TMPDIR | #8b662710be431ca0 | #e69b5ba96b592247 | #1d14963e1d5ed082 | #11de70a92b9910a7 | differs |
| env XDG_CACHE_HOME | #415fa3bb0ec3dc05 | #43ecf28391b4b2e6 | #f2c8bb894e6ea944 | #72e700c111a0e108 | differs |
| env XDG_CONFIG_HOME | #4ca0c307ce81ba62 | #2edc1d4c894f0ec8 | #c34c0ca67412cba8 | #d776ba2827eb1556 | differs |
| env XDG_DATA_HOME | #add928d40ecf8d17 | #33b628f37a0d390e | #309a81f84d668ac3 | #2efae1dda6603984 | differs |
| env XDG_STATE_HOME | #0a6b08eaf104200d | #e5290471ec1ea5f7 | #9fcdcf3953cf994f | #2e98691433631e3e | differs |

65 of 80 rows are equal in every arm and are left out.

**The directories**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin tmp work | home keyed sbin tmp work | eidnara.log home runtime sbin tmp work | eidnara.log home runtime sbin tmp work | differs |
| arm's root at its end: entries | 71 | 117 | 8575 | 8398 | differs |
| home at its end, two levels |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ | = |
