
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
| task-interval | calls 1+0p, tools 0, in 14088, out 82, 54 ms, answer "UNSET" | calls 2+0p, tools 1, in 29106, out 234, 111 ms, answer "4417" | calls 1+1p, tools 0, in 22714, out 82, 94 ms, answer "4417" | calls 1+0p, tools 0, in 22223, out 82, 87 ms, answer "UNSET" | differs |
| task-callsign | calls 1+0p, tools 0, in 14183, out 82, 53 ms, answer "UNSET" | calls 2+0p, tools 1, in 29597, out 236, 112 ms, answer "amber-kestrel-63" | calls 1+1p, tools 0, in 22813, out 87, 95 ms, answer "amber-kestrel-63" | calls 1+0p, tools 0, in 22322, out 82, 102 ms, answer "UNSET" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14277, out 82, 53 ms, answer "UNSET" | calls 2+0p, tools 1, in 30151, out 231, 115 ms, answer "27184" | calls 1+1p, tools 0, in 22918, out 82, 91 ms, answer "27184" | calls 1+0p, tools 0, in 22422, out 82, 84 ms, answer "UNSET" | differs |
| task-pilot | calls 1+0p, tools 0, in 14374, out 82, 63 ms, answer "UNSET" | calls 2+0p, tools 1, in 30768, out 238, 96 ms, answer "slate-otter-21" | calls 1+1p, tools 0, in 23021, out 86, 92 ms, answer "slate-otter-21" | calls 1+0p, tools 0, in 22525, out 82, 83 ms, answer "UNSET" | differs |
| task-anchor | calls 1+0p, tools 0, in 14470, out 82, 68 ms, answer "UNSET" | calls 2+0p, tools 1, in 31288, out 233, 109 ms, answer "UNSET" | calls 1+1p, tools 0, in 23127, out 82, 101 ms, answer "UNSET" | calls 1+0p, tools 0, in 22627, out 82, 125 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14567, out 82, 52 ms, answer "60733" | calls 2+0p, tools 1, in 31730, out 233, 98 ms, answer "60733" | calls 1+1p, tools 0, in 23229, out 82, 92 ms, answer "60733" | calls 1+0p, tools 0, in 22729, out 82, 84 ms, answer "60733" | differs |

**The clock**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| arm started (UTC) | 05:10:18.564 | 05:10:29.492 | 05:10:40.497 | 05:11:14.631 | differs |
| arm ended (UTC) | 05:10:29.468 | 05:10:40.478 | 05:11:14.362 | 05:11:34.515 | differs |
| arm lasted (s) | 10.9 | 11.0 | 33.9 | 19.9 | differs |
| driver's TZ at the arm's start | unset | unset | unset | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 72, 550 | 101, 509 | 869, 1726 | 357, 704 | differs |
| time from a session's last turn to the next session's first (ms) | 4318 | 4368 | 5265 | 4795 | differs |
| span of the last session, first turn to last task (ms) | 688 | 946 | 6951 | 2835 | differs |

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
| main/main: requests, bytes | 20, 680742 | 26, 925624 | 20, 1082221 | 20, 1071696 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | 938c179648 | db7b4b510d | ca1ae32113 | 59dc727731 | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | eeaf8988b9 | aa65a64048 | aa65a64048 | differs |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,glob,grep,keyed_lookup,keyed_search,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | differs |
| main/memory_capture: requests, bytes | (absent) | (absent) | 17, 216995 | (absent) | differs |
| main/memory_capture: inferenceConfig | (absent) | (absent) | {"maxTokens":4096} | (absent) | differs |
| main/memory_capture: additionalModelRequestFields, other members | (absent) | (absent) | [null,[]] | (absent) | differs |
| main/memory_capture: path | (absent) | (absent) | /model/invented.scripted-model-h318/converse-stream | (absent) | differs |
| main/memory_capture: system as sent (distinct digests) | (absent) | (absent) | 2aa6ca70c0 016b6f33fa | (absent) | differs |
| main/memory_capture: system without the arm's path, the port and the date | (absent) | (absent) | 1a49a9efba e20ff8ed8f | (absent) | differs |
| main/memory_capture: tools | (absent) | (absent) | none | (absent) | differs |

**The processes below the driver while the arm lived**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| opencode.exe serve: processes seen | 2 | 2 | 2 | 2 | = |
| opencode.exe serve: exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | = |
| opencode.exe serve: cwd | <ARM>/work | <ARM>/work | <ARM>/work | <ARM>/work | = |
| opencode.exe serve: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| opencode.exe serve: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| git: processes seen | 1 | 1 | 1 | 1 | = |
| git: exe | /usr/bin/git | /usr/bin/git | /usr/bin/git | /usr/bin/git | = |
| git: cwd | <ARM>/work | <ARM>/work | <ARM>/work | <ARM>/work | = |
| git: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| git: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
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
| unread: ENOENT: processes seen | (absent) | (absent) | 1 | (absent) | differs |
| unread: ENOENT: exe | (absent) | (absent) | unread: ENOENT | (absent) | differs |
| unread: ENOENT: cwd | (absent) | (absent) | <ARM>/work | (absent) | differs |
| unread: ENOENT: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | differs |
| unread: ENOENT: open files, processes (soft/hard) | (absent) | (absent) | 65535/65535; unlimited/unlimited | (absent) | differs |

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
| direct_host_fixture: SHLVL | (absent) | (absent) | 1 | 1 | differs |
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
| direct_host_fixture: OLDPWD | (absent) | (absent) | /data/tsw/checkout | /data/tsw/checkout | differs |
| direct_host_fixture: TERM_PROGRAM | (absent) | (absent) | #adb519257aeb1f37 | #adb519257aeb1f37 | differs |
| direct_host_fixture: _ | (absent) | (absent) | #9e6a066191f4cb14 | #9e6a066191f4cb14 | differs |
| direct_host_fixture: NO_COLOR | (absent) | (absent) | 1 | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | (absent) | <ARM>/host-data/fixture-config | <ARM>/host-data/fixture-config | differs |

57 of 111 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T05:10:23Z | 2026-12-30T05:10:33Z | 2026-12-30T05:10:53Z | 2026-12-30T05:11:23Z | differs |
| date_local | 2026-12-30T05:10:23+0000 | 2026-12-30T05:10:33+0000 | 2026-12-30T05:10:53+0000 | 2026-12-30T05:11:23+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #cae473e0e0ec66ae | #f90863a222b2ac77 | #da4dedf89d319edd | #0b9cd5105d2a95a2 | differs |
| env HOME | #a9b6e42fbad40136 | #2d04fcb048f9c7ac | #a02b9e4c7b51e227 | #466b7decd7e0a25a | differs |
| env OPENCODE_CONFIG_DIR | #2da4d8605b6e43a2 | #ea15fc62d87b9fc4 | #0ec239c3b540b447 | #5fac640609d9d63b | differs |
| env OPENCODE_PID | #e68588ff97e0b4b2 | #7c87e7cfd7d9abc6 | #7c61902c59cd4a3f | #5a4cbd745e9e3282 | differs |
| env PATH | #dd84e6074da39df7 | #dd84e6074da39df7 | #909eaba6e602ed91 | #909eaba6e602ed91 | differs |
| env PWD | #17aa1e8080071114 | #b113b743ad621396 | #e47255d1b96d20d6 | #947fef04e07a95b4 | differs |
| env XDG_CACHE_HOME | #a6fcbe53466cba36 | #bfeb936f7a454839 | #f110a329dc5860c1 | #bf1517cad271957d | differs |
| env XDG_CONFIG_HOME | #2da4d8605b6e43a2 | #ea15fc62d87b9fc4 | #0ec239c3b540b447 | #5fac640609d9d63b | differs |
| env XDG_DATA_HOME | #b37257e5ac351a02 | #81daf2f841d03c58 | #7d2c72fadc4d1afb | #fd4aca7ca759b78c | differs |
| env XDG_STATE_HOME | #45e82dccd64f83f2 | #c7fb295bf8ae6cd6 | #2086a73204490b16 | #adc485137ae1e361 | differs |

67 of 81 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T05:10:28Z | 2026-12-30T05:10:39Z | 2026-12-30T05:11:06Z | 2026-12-30T05:11:31Z | differs |
| date_local | 2026-12-30T05:10:28+0000 | 2026-12-30T05:10:39+0000 | 2026-12-30T05:11:06+0000 | 2026-12-30T05:11:31+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #cae473e0e0ec66ae | #f90863a222b2ac77 | #da4dedf89d319edd | #0b9cd5105d2a95a2 | differs |
| env HOME | #a9b6e42fbad40136 | #2d04fcb048f9c7ac | #a02b9e4c7b51e227 | #466b7decd7e0a25a | differs |
| env OPENCODE_CONFIG_DIR | #2da4d8605b6e43a2 | #ea15fc62d87b9fc4 | #0ec239c3b540b447 | #5fac640609d9d63b | differs |
| env OPENCODE_PID | #1ad259fa96ff1d1b | #4215924132aca06e | #ad6412789493c448 | #9c2bcbe38422b1c7 | differs |
| env PATH | #dd84e6074da39df7 | #dd84e6074da39df7 | #909eaba6e602ed91 | #909eaba6e602ed91 | differs |
| env PWD | #17aa1e8080071114 | #b113b743ad621396 | #e47255d1b96d20d6 | #947fef04e07a95b4 | differs |
| env XDG_CACHE_HOME | #a6fcbe53466cba36 | #bfeb936f7a454839 | #f110a329dc5860c1 | #bf1517cad271957d | differs |
| env XDG_CONFIG_HOME | #2da4d8605b6e43a2 | #ea15fc62d87b9fc4 | #0ec239c3b540b447 | #5fac640609d9d63b | differs |
| env XDG_DATA_HOME | #b37257e5ac351a02 | #81daf2f841d03c58 | #7d2c72fadc4d1afb | #fd4aca7ca759b78c | differs |
| env XDG_STATE_HOME | #45e82dccd64f83f2 | #c7fb295bf8ae6cd6 | #2086a73204490b16 | #adc485137ae1e361 | differs |

66 of 80 rows are equal in every arm and are left out.

**The directories**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin work | home keyed sbin work | eidnara.log home runtime sbin work | eidnara.log home runtime sbin work | differs |
| arm's root at its end: entries | 156 | 157 | 8461 | 8394 | differs |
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
| task-interval | calls 1+0p, tools 0, in 14087, out 82, 55 ms, answer "UNSET" | calls 2+0p, tools 1, in 29163, out 234, 108 ms, answer "4417" | calls 1+1p, tools 0, in 22768, out 82, 92 ms, answer "4417" | calls 1+0p, tools 0, in 22222, out 82, 83 ms, answer "UNSET" | differs |
| task-callsign | calls 1+0p, tools 0, in 14182, out 82, 54 ms, answer "UNSET" | calls 2+0p, tools 1, in 29713, out 236, 108 ms, answer "amber-kestrel-63" | calls 1+1p, tools 0, in 22867, out 87, 99 ms, answer "amber-kestrel-63" | calls 1+0p, tools 0, in 22321, out 82, 82 ms, answer "UNSET" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14276, out 82, 53 ms, answer "UNSET" | calls 2+0p, tools 1, in 30267, out 231, 118 ms, answer "27184" | calls 1+1p, tools 0, in 22971, out 82, 100 ms, answer "27184" | calls 1+0p, tools 0, in 22421, out 82, 87 ms, answer "UNSET" | differs |
| task-pilot | calls 1+0p, tools 0, in 14373, out 82, 64 ms, answer "UNSET" | calls 2+0p, tools 1, in 30885, out 238, 97 ms, answer "slate-otter-21" | calls 1+1p, tools 0, in 23074, out 86, 91 ms, answer "slate-otter-21" | calls 1+0p, tools 0, in 22524, out 82, 83 ms, answer "UNSET" | differs |
| task-anchor | calls 1+0p, tools 0, in 14470, out 82, 67 ms, answer "UNSET" | calls 2+0p, tools 1, in 31406, out 233, 106 ms, answer "UNSET" | calls 1+1p, tools 0, in 23180, out 82, 90 ms, answer "UNSET" | calls 1+0p, tools 0, in 22626, out 82, 129 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14566, out 82, 50 ms, answer "60733" | calls 2+0p, tools 1, in 31847, out 233, 97 ms, answer "60733" | calls 1+1p, tools 0, in 23282, out 82, 93 ms, answer "60733" | calls 1+0p, tools 0, in 22728, out 82, 83 ms, answer "60733" | differs |

**The clock**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| arm started (UTC) | 05:11:34.804 | 05:11:53.942 | 05:12:13.643 | 05:12:57.255 | differs |
| arm ended (UTC) | 05:11:53.916 | 05:12:13.618 | 05:12:56.990 | 05:13:27.730 | differs |
| arm lasted (s) | 19.1 | 19.7 | 43.3 | 30.5 | differs |
| driver's TZ at the arm's start | unset | unset | unset | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 57, 348 | 97, 362 | 875, 1712 | 355, 680 | differs |
| time from a session's last turn to the next session's first (ms) | 4246, 4336, 4240 | 4286, 4329, 4366 | 5284, 5413, 5308 | 4759, 4758, 4829 | differs |
| span of the last session, first turn to last task (ms) | 698 | 956 | 6928 | 2811 | differs |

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
| main/main: requests, bytes | 27, 910080 | 33, 1163062 | 27, 1459982 | 27, 1437641 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | 60ac561d5c | 84626a3589 | d19a86c0d3 | dedebf97f3 | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | eeaf8988b9 | aa65a64048 | aa65a64048 | differs |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,glob,grep,keyed_lookup,keyed_search,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | differs |
| main/memory_capture: requests, bytes | (absent) | (absent) | 21, 270707 | (absent) | differs |
| main/memory_capture: inferenceConfig | (absent) | (absent) | {"maxTokens":4096} | (absent) | differs |
| main/memory_capture: additionalModelRequestFields, other members | (absent) | (absent) | [null,[]] | (absent) | differs |
| main/memory_capture: path | (absent) | (absent) | /model/invented.scripted-model-h318/converse-stream | (absent) | differs |
| main/memory_capture: system as sent (distinct digests) | (absent) | (absent) | 73078e4bfe f2b31421d7 100f9142c1 b77a9e6e89 | (absent) | differs |
| main/memory_capture: system without the arm's path, the port and the date | (absent) | (absent) | 4efac4d554 79f5babc47 0c38a56a45 75493fa058 | (absent) | differs |
| main/memory_capture: tools | (absent) | (absent) | none | (absent) | differs |

**The processes below the driver while the arm lived**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| opencode.exe serve: processes seen | 4 | 4 | 4 | 4 | = |
| opencode.exe serve: exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | = |
| opencode.exe serve: cwd | <ARM>/work | <ARM>/work | <ARM>/work | <ARM>/work | = |
| opencode.exe serve: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| opencode.exe serve: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| git: processes seen | 4 | 2 | 2 | 3 | differs |
| git: exe | /usr/bin/git | /usr/bin/git | /usr/bin/git | /usr/bin/git | = |
| git: cwd | <ARM>/work | <ARM>/work | <ARM>/work | <ARM>/work | = |
| git: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| git: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| unread: ENOENT: processes seen | 1 | 5 | 1 | (absent) | differs |
| unread: ENOENT: exe | unread: ENOENT | unread: ENOENT | unread: ENOENT | (absent) | differs |
| unread: ENOENT: cwd | unread: ENOENT | <ARM>/work / unread: ENOENT | <ARM>/work | (absent) | differs |
| unread: ENOENT: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | differs |
| unread: ENOENT: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | (absent) | differs |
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
| direct_host_fixture: SHLVL | (absent) | (absent) | 1 | 1 | differs |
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
| direct_host_fixture: OLDPWD | (absent) | (absent) | /data/tsw/checkout | /data/tsw/checkout | differs |
| direct_host_fixture: TERM_PROGRAM | (absent) | (absent) | #adb519257aeb1f37 | #adb519257aeb1f37 | differs |
| direct_host_fixture: _ | (absent) | (absent) | #9e6a066191f4cb14 | #9e6a066191f4cb14 | differs |
| direct_host_fixture: NO_COLOR | (absent) | (absent) | 1 | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | (absent) | <ARM>/host-data/fixture-config | <ARM>/host-data/fixture-config | differs |

57 of 111 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T05:11:43Z | 2026-12-30T05:12:02Z | 2026-12-30T05:12:29Z | 2026-12-30T05:13:11Z | differs |
| date_local | 2026-12-30T05:11:43+0000 | 2026-12-30T05:12:02+0000 | 2026-12-30T05:12:29+0000 | 2026-12-30T05:13:11+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #e55dc2e0052cf0bd | #c1c151ba51afe24b | #4057a9e3b8a9e4fc | #37c00d33fdacdaa6 | differs |
| env HOME | #efe609fe3084b7cf | #3dfd1fa8da6309a0 | #77689d05a7ed1478 | #07ad6e7dce8fc1ea | differs |
| env OPENCODE_CONFIG_DIR | #837f813459772781 | #13f56155debcf97c | #56e453cd591ee9c9 | #79c03f35c671c6e1 | differs |
| env OPENCODE_PID | #0cb00dff8db881d3 | #95d28a8a2a7cd036 | #91dd56c65f430428 | #4b05440cad8b74f4 | differs |
| env PATH | #dd84e6074da39df7 | #dd84e6074da39df7 | #909eaba6e602ed91 | #909eaba6e602ed91 | differs |
| env PWD | #9cd4eab696bf8819 | #e4d4f9ac88692d77 | #b3852a679292793d | #f4bacd49ec34c68a | differs |
| env XDG_CACHE_HOME | #91d573ecae2edb88 | #729c77ca4895913a | #2c42c3967ce0e5d1 | #e2cbd2634db8411a | differs |
| env XDG_CONFIG_HOME | #837f813459772781 | #13f56155debcf97c | #56e453cd591ee9c9 | #79c03f35c671c6e1 | differs |
| env XDG_DATA_HOME | #57de5a8ab08b8e96 | #d60c28951ca04c55 | #11f891a6cce21dc8 | #728f4690f94d4086 | differs |
| env XDG_STATE_HOME | #7b51b425b51c5bdf | #9f8c0c0093dbfd91 | #18ef16d181c6623e | #072f85dba9c79b9d | differs |

66 of 80 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T05:11:53Z | 2026-12-30T05:12:12Z | 2026-12-30T05:12:49Z | 2026-12-30T05:13:24Z | differs |
| date_local | 2026-12-30T05:11:53+0000 | 2026-12-30T05:12:12+0000 | 2026-12-30T05:12:49+0000 | 2026-12-30T05:13:24+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #e55dc2e0052cf0bd | #c1c151ba51afe24b | #4057a9e3b8a9e4fc | #37c00d33fdacdaa6 | differs |
| env HOME | #efe609fe3084b7cf | #3dfd1fa8da6309a0 | #77689d05a7ed1478 | #07ad6e7dce8fc1ea | differs |
| env OPENCODE_CONFIG_DIR | #837f813459772781 | #13f56155debcf97c | #56e453cd591ee9c9 | #79c03f35c671c6e1 | differs |
| env OPENCODE_PID | #41e782187d4ba9d5 | #f7b7cc842e6e79ad | #101e477407289ae5 | #e56b183c826715cd | differs |
| env PATH | #dd84e6074da39df7 | #dd84e6074da39df7 | #909eaba6e602ed91 | #909eaba6e602ed91 | differs |
| env PWD | #9cd4eab696bf8819 | #e4d4f9ac88692d77 | #b3852a679292793d | #f4bacd49ec34c68a | differs |
| env XDG_CACHE_HOME | #91d573ecae2edb88 | #729c77ca4895913a | #2c42c3967ce0e5d1 | #e2cbd2634db8411a | differs |
| env XDG_CONFIG_HOME | #837f813459772781 | #13f56155debcf97c | #56e453cd591ee9c9 | #79c03f35c671c6e1 | differs |
| env XDG_DATA_HOME | #57de5a8ab08b8e96 | #d60c28951ca04c55 | #11f891a6cce21dc8 | #728f4690f94d4086 | differs |
| env XDG_STATE_HOME | #7b51b425b51c5bdf | #9f8c0c0093dbfd91 | #18ef16d181c6623e | #072f85dba9c79b9d | differs |

66 of 80 rows are equal in every arm and are left out.

**The directories**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin work | home keyed sbin work | eidnara.log home runtime sbin work | eidnara.log home runtime sbin work | differs |
| arm's root at its end: entries | 67 | 70 | 8527 | 8394 | differs |
| home at its end, two levels |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ | = |
