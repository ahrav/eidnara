
## h318-invented-opencode-fresh


**The records' heads**

| | none | eidnara | |
| --- | --- | --- | --- |
| head fixed.time.digest | a18887c8ac | a18887c8ac | = |
| head fixed.permissions.digest | 1f7fa27cbc | 1f7fa27cbc | = |
| head fixed.evidence.digest | 3fafd156a4 | 3fafd156a4 | = |
| head fixed.model.digest | cc58b7d0cc | cc58b7d0cc | = |
| head fixed.budget | 6e3397834a | 6e3397834a | = |
| head run (without work_turns) | {"sandbox":"off"} | {"sandbox":"off","search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":8}} | differs |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | eidnara | |
| --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 14089, out 82, 55 ms, answer "UNSET" | calls 1+1p, tools 0, in 22715, out 82, 106 ms, answer "4417" | differs |
| task-callsign | calls 1+0p, tools 0, in 14183, out 82, 53 ms, answer "UNSET" | calls 1+1p, tools 0, in 22814, out 87, 87 ms, answer "amber-kestrel-63" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14278, out 82, 51 ms, answer "UNSET" | calls 1+1p, tools 0, in 22919, out 82, 88 ms, answer "27184" | differs |
| task-pilot | calls 1+0p, tools 0, in 14375, out 82, 63 ms, answer "UNSET" | calls 1+1p, tools 0, in 23022, out 86, 89 ms, answer "slate-otter-21" | differs |
| task-anchor | calls 1+0p, tools 0, in 14471, out 82, 68 ms, answer "UNSET" | calls 1+1p, tools 0, in 23128, out 82, 96 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14568, out 82, 52 ms, answer "60733" | calls 1+1p, tools 0, in 23230, out 82, 89 ms, answer "60733" | differs |

**The clock**

| | none | eidnara | |
| --- | --- | --- | --- |
| arm started (UTC) | 05:20:53.173 | 05:21:03.944 | differs |
| arm ended (UTC) | 05:21:03.919 | 05:21:34.622 | differs |
| arm lasted (s) | 10.7 | 30.7 | differs |
| driver's TZ at the arm's start | unset | Etc/GMT+12 | differs |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 70, 580 | 868, 1752 | differs |
| time from a session's last turn to the next session's first (ms) | 4301 | 5175 | differs |
| span of the last session, first turn to last task (ms) | 690 | 6939 | differs |

**The requests at the arm's gateways, by gateway and caller**

| | none | eidnara | |
| --- | --- | --- | --- |
| main/title: requests, bytes | 2, 4876 | 2, 4876 | = |
| main/title: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/title: additionalModelRequestFields, other members | [null,[]] | [null,[]] | = |
| main/title: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/title: system as sent (distinct digests) | e93a9ac8ce | e93a9ac8ce | = |
| main/title: system without the arm's path, the port and the date | e93a9ac8ce | e93a9ac8ce | = |
| main/title: tools | none | none | = |
| main/main: requests, bytes | 20, 680798 | 20, 1082277 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | 3140c0315a | 95ab031fc1 | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | aa65a64048 | differs |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | differs |
| main/memory_capture: requests, bytes | (absent) | 17, 216995 | differs |
| main/memory_capture: inferenceConfig | (absent) | {"maxTokens":4096} | differs |
| main/memory_capture: additionalModelRequestFields, other members | (absent) | [null,[]] | differs |
| main/memory_capture: path | (absent) | /model/invented.scripted-model-h318/converse-stream | differs |
| main/memory_capture: system as sent (distinct digests) | (absent) | 4f41041858 27dd10df55 | differs |
| main/memory_capture: system without the arm's path, the port and the date | (absent) | fff5b13b48 bc28d489f7 | differs |
| main/memory_capture: tools | (absent) | none | differs |

**The processes below the driver while the arm lived**

| | none | eidnara | |
| --- | --- | --- | --- |
| opencode.exe serve: processes seen | 2 | 2 | = |
| opencode.exe serve: exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | = |
| opencode.exe serve: cwd | <ARM>/work | <ARM>/work | = |
| opencode.exe serve: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| opencode.exe serve: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| direct_host_fixture: processes seen | (absent) | 1 | differs |
| direct_host_fixture: exe | (absent) | /data/tsw/checkout/target/debug/examples/direct_host_fixture | differs |
| direct_host_fixture: cwd | (absent) | /data/tsw/checkout | differs |
| direct_host_fixture: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | differs |
| direct_host_fixture: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | differs |

**Their environment, where an arm differs (a value of the plain list, else #digest)**

| | none | eidnara | |
| --- | --- | --- | --- |
| opencode.exe serve: PATH | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| direct_host_fixture: SHELL | (absent) | /bin/bash | differs |
| direct_host_fixture: COLORTERM | (absent) | truecolor | differs |
| direct_host_fixture: PI_CODING_AGENT | (absent) | true | differs |
| direct_host_fixture: TERM_PROGRAM_VERSION | (absent) | #ec97eb13dd79fb15 | differs |
| direct_host_fixture: TMUX | (absent) | #9b6890fd0a2f3242 | differs |
| direct_host_fixture: AI_AGENT | (absent) | #85b42e1702877c85 | differs |
| direct_host_fixture: AWS_BEDROCK_FORCE_HTTP1 | (absent) | #6b86b273ff34fce1 | differs |
| direct_host_fixture: TSW_WAITS_ROWS | (absent) | #e2ffdd71d54721dd | differs |
| direct_host_fixture: NODE_OPTIONS | (absent) | --max-old-space-size=16384 | differs |
| direct_host_fixture: TSW_PROVIDER_CALL | (absent) | #a45ce720913a5cf0 | differs |
| direct_host_fixture: AWS_PROFILE | (absent) | #87eba76e7f316453 | differs |
| direct_host_fixture: PI_EFFORT_WORK | (absent) | frontier | differs |
| direct_host_fixture: PI_REASONING_LEVEL | (absent) | max | differs |
| direct_host_fixture: PI_SESSION_FILE | (absent) | /home/tsw/.pi/agent/sessions/--data-tsw-checkout--/2026-12-30T04-54-16-593Z_01a2c54c-8711-7156-8308-6b53959f14bd.jsonl | differs |
| direct_host_fixture: AWS_REGION | (absent) | #487d653406a6aebc | differs |
| direct_host_fixture: PWD | (absent) | /data/tsw/checkout | differs |
| direct_host_fixture: LOGNAME | (absent) | tsw | differs |
| direct_host_fixture: TSW_WAITS_BY | (absent) | #ea06029d51307dce | differs |
| direct_host_fixture: SYSTEMD_EXEC_PID | (absent) | #9389499c94e74ca8 | differs |
| direct_host_fixture: HOME | (absent) | /home/tsw | differs |
| direct_host_fixture: LANG | (absent) | C.UTF-8 | differs |
| direct_host_fixture: TMPDIR | (absent) | /data/tsw/tmp | differs |
| direct_host_fixture: PI_PROVIDER | (absent) | amazon-bedrock | differs |
| direct_host_fixture: PI_CACHE_RETENTION | (absent) | long | differs |
| direct_host_fixture: TSW_TOOL_LIST | (absent) | #149f204e319c0597 | differs |
| direct_host_fixture: INVOCATION_ID | (absent) | #dd08cb860b01e251 | differs |
| direct_host_fixture: PI_SUBAGENT_CACHE_RETENTION | (absent) | long | differs |
| direct_host_fixture: TSW_BARRED | (absent) | #4f53cda18c2baa0c | differs |
| direct_host_fixture: PI_MAX_OLD_SPACE_MB | (absent) | 16384 | differs |
| direct_host_fixture: PI_MODEL | (absent) | global.anthropic.claude-fable-5-2 | differs |
| direct_host_fixture: TERM | (absent) | tmux-256color | differs |
| direct_host_fixture: PI_MANAGED_INSTALL_ROOT | (absent) | /home/tsw/.pi/agent/install | differs |
| direct_host_fixture: USER | (absent) | tsw | differs |
| direct_host_fixture: TMUX_PANE | (absent) | #03d364a76d0f1f21 | differs |
| direct_host_fixture: TSW_SESSION | (absent) | #a250e8a1205ea566 | differs |
| direct_host_fixture: PI_SESSION_ID | (absent) | #3d4e8e87b4c91d17 | differs |
| direct_host_fixture: SHLVL | (absent) | 2 | differs |
| direct_host_fixture: TSW_TAIL_SETTLE | (absent) | #7b69759630f869f2 | differs |
| direct_host_fixture: TSW_RUN_DIR | (absent) | #25d09bbe2a5b59cb | differs |
| direct_host_fixture: TSW_PI_EXTENSIONS | (absent) | #05411259de15d32b | differs |
| direct_host_fixture: PYTHONDONTWRITEBYTECODE | (absent) | #6b86b273ff34fce1 | differs |
| direct_host_fixture: AWS_MAX_ATTEMPTS | (absent) | #6b86b273ff34fce1 | differs |
| direct_host_fixture: PI_STOPS_STAY | (absent) | 1 | differs |
| direct_host_fixture: TSW_TAIL_ANSWER | (absent) | #bdc5d8a48c238979 | differs |
| direct_host_fixture: STATE_DIRECTORY | (absent) | #25d09bbe2a5b59cb | differs |
| direct_host_fixture: JOURNAL_STREAM | (absent) | #63a795c618e08a87 | differs |
| direct_host_fixture: PATH | (absent) | /opt/node/line-24/bin:/home/tsw/.pi/agent/bin:/var/lib/tsw/reserved-bin:/usr/local/bin:/usr/bin:/bin:/home/tsw/.local/bin:/home/tsw/.cargo/bin | differs |
| direct_host_fixture: PI_MODEL_FALLBACK_OWN | (absent) | {"pid":2,"dir":"/home/tsw/.pi/agent","own":{"01a2c54c-8711-7156-8308-6b53959f14bd":"amazon-bedrock/global.anthropic.claude-fable-5-2"}} | differs |
| direct_host_fixture: OLDPWD | (absent) | /data/tsw/checkout | differs |
| direct_host_fixture: TERM_PROGRAM | (absent) | #adb519257aeb1f37 | differs |
| direct_host_fixture: _ | (absent) | #21cc473fde0050ab | differs |
| direct_host_fixture: H318_MEANS | (absent) | #bbf3855703975537 | differs |
| direct_host_fixture: H318_PLANT_ARM | (absent) | #cf2b468c9e79ebb8 | differs |
| direct_host_fixture: H318_PLANT | (absent) | #d5e48645b914d92e | differs |
| direct_host_fixture: NO_COLOR | (absent) | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | <ARM>/host-data/fixture-config | differs |

60 of 117 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | eidnara | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T05:20:57Z | 2026-12-30T05:21:12Z | differs |
| date_local | 2026-12-30T05:20:57+0000 | 2026-12-30T05:21:12+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #fe30b521057cfdee | #12c1c6938b9d17cf | differs |
| env HOME | #be03b3241ef03175 | #ada2cb3aac3e6dbc | differs |
| env OPENCODE_CONFIG_DIR | #4f44b0bb0405d278 | #0b2830da5a49b473 | differs |
| env OPENCODE_PID | #bbc7fc78a443f847 | #37d8ea1be4daad08 | differs |
| env PATH | #dd84e6074da39df7 | #909eaba6e602ed91 | differs |
| env PWD | #a20aaf4394eaffb7 | #a669325428dac073 | differs |
| env XDG_CACHE_HOME | #a6a789700708e8b3 | #d4aa5cf84e331c57 | differs |
| env XDG_CONFIG_HOME | #4f44b0bb0405d278 | #0b2830da5a49b473 | differs |
| env XDG_DATA_HOME | #4e64d477018a33e9 | #08f930dcc2c71bbd | differs |
| env XDG_STATE_HOME | #48e18c8558bd0ef7 | #78541088d43dfab0 | differs |

70 of 84 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | eidnara | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T05:21:03Z | 2026-12-30T05:21:25Z | differs |
| date_local | 2026-12-30T05:21:03+0000 | 2026-12-30T05:21:25+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #fe30b521057cfdee | #12c1c6938b9d17cf | differs |
| env HOME | #be03b3241ef03175 | #ada2cb3aac3e6dbc | differs |
| env OPENCODE_CONFIG_DIR | #4f44b0bb0405d278 | #0b2830da5a49b473 | differs |
| env OPENCODE_PID | #76d7909a5fe5c69f | #e6f3d524fcb3e19d | differs |
| env PATH | #dd84e6074da39df7 | #909eaba6e602ed91 | differs |
| env PWD | #a20aaf4394eaffb7 | #a669325428dac073 | differs |
| env XDG_CACHE_HOME | #a6a789700708e8b3 | #d4aa5cf84e331c57 | differs |
| env XDG_CONFIG_HOME | #4f44b0bb0405d278 | #0b2830da5a49b473 | differs |
| env XDG_DATA_HOME | #4e64d477018a33e9 | #08f930dcc2c71bbd | differs |
| env XDG_STATE_HOME | #48e18c8558bd0ef7 | #78541088d43dfab0 | differs |

69 of 83 rows are equal in every arm and are left out.

**The directories**

| | none | eidnara | |
| --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin work | eidnara.log home runtime sbin work | differs |
| arm's root at its end: entries | 156 | 8461 | differs |
| home at its end, two levels |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ | = |

## h318-invented-opencode-aged


**The records' heads**

| | none | eidnara | |
| --- | --- | --- | --- |
| head fixed.time.digest | a18887c8ac | a18887c8ac | = |
| head fixed.permissions.digest | 1f7fa27cbc | 1f7fa27cbc | = |
| head fixed.evidence.digest | def36d2aa0 | def36d2aa0 | = |
| head fixed.model.digest | cc58b7d0cc | cc58b7d0cc | = |
| head fixed.budget | 6e3397834a | 6e3397834a | = |
| head run (without work_turns) | {"sandbox":"off"} | {"sandbox":"off","search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":9}} | differs |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | eidnara | |
| --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 14088, out 82, 54 ms, answer "UNSET" | calls 1+1p, tools 0, in 22768, out 82, 139 ms, answer "4417" | differs |
| task-callsign | calls 1+0p, tools 0, in 14183, out 82, 53 ms, answer "UNSET" | calls 1+1p, tools 0, in 22868, out 87, 91 ms, answer "amber-kestrel-63" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14277, out 82, 52 ms, answer "UNSET" | calls 1+1p, tools 0, in 22972, out 82, 94 ms, answer "27184" | differs |
| task-pilot | calls 1+0p, tools 0, in 14374, out 82, 63 ms, answer "UNSET" | calls 1+1p, tools 0, in 23075, out 86, 95 ms, answer "slate-otter-21" | differs |
| task-anchor | calls 1+0p, tools 0, in 14470, out 82, 66 ms, answer "UNSET" | calls 1+1p, tools 0, in 23181, out 82, 89 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14567, out 82, 54 ms, answer "60733" | calls 1+1p, tools 0, in 23283, out 82, 92 ms, answer "60733" | differs |

**The clock**

| | none | eidnara | |
| --- | --- | --- | --- |
| arm started (UTC) | 05:21:34.883 | 05:21:53.834 | differs |
| arm ended (UTC) | 05:21:53.806 | 05:22:37.167 | differs |
| arm lasted (s) | 18.9 | 43.3 | differs |
| driver's TZ at the arm's start | unset | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 55, 345 | 871, 1711 | differs |
| time from a session's last turn to the next session's first (ms) | 4143, 4318, 4225 | 5168, 5215, 5594 | differs |
| span of the last session, first turn to last task (ms) | 688 | 6597 | differs |

**The requests at the arm's gateways, by gateway and caller**

| | none | eidnara | |
| --- | --- | --- | --- |
| main/title: requests, bytes | 4, 9720 | 4, 9720 | = |
| main/title: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/title: additionalModelRequestFields, other members | [null,[]] | [null,[]] | = |
| main/title: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/title: system as sent (distinct digests) | e93a9ac8ce | e93a9ac8ce | = |
| main/title: system without the arm's path, the port and the date | e93a9ac8ce | e93a9ac8ce | = |
| main/title: tools | none | none | = |
| main/main: requests, bytes | 27, 910162 | 27, 1460064 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | 2adad62b11 | a629f7a1f4 | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | aa65a64048 | differs |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | differs |
| main/memory_capture: requests, bytes | (absent) | 22, 283858 | differs |
| main/memory_capture: inferenceConfig | (absent) | {"maxTokens":4096} | differs |
| main/memory_capture: additionalModelRequestFields, other members | (absent) | [null,[]] | differs |
| main/memory_capture: path | (absent) | /model/invented.scripted-model-h318/converse-stream | differs |
| main/memory_capture: system as sent (distinct digests) | (absent) | c2a679a1a1 dce9c36e04 3e6a1aaeef c2b8f07631 | differs |
| main/memory_capture: system without the arm's path, the port and the date | (absent) | fa3cd07969 fddc8a1418 ad8766b172 6c22bd9430 | differs |
| main/memory_capture: tools | (absent) | none | differs |

**The processes below the driver while the arm lived**

| | none | eidnara | |
| --- | --- | --- | --- |
| opencode.exe serve: processes seen | 4 | 4 | = |
| opencode.exe serve: exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | = |
| opencode.exe serve: cwd | <ARM>/work | <ARM>/work | = |
| opencode.exe serve: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| opencode.exe serve: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| git: processes seen | 3 | 1 | differs |
| git: exe | /usr/bin/git | /usr/bin/git | = |
| git: cwd | <ARM>/work | <ARM>/work | = |
| git: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| git: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| direct_host_fixture: processes seen | (absent) | 1 | differs |
| direct_host_fixture: exe | (absent) | /data/tsw/checkout/target/debug/examples/direct_host_fixture | differs |
| direct_host_fixture: cwd | (absent) | /data/tsw/checkout | differs |
| direct_host_fixture: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | differs |
| direct_host_fixture: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | differs |

**Their environment, where an arm differs (a value of the plain list, else #digest)**

| | none | eidnara | |
| --- | --- | --- | --- |
| opencode.exe serve: PATH | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| direct_host_fixture: SHELL | (absent) | /bin/bash | differs |
| direct_host_fixture: COLORTERM | (absent) | truecolor | differs |
| direct_host_fixture: PI_CODING_AGENT | (absent) | true | differs |
| direct_host_fixture: TERM_PROGRAM_VERSION | (absent) | #ec97eb13dd79fb15 | differs |
| direct_host_fixture: TMUX | (absent) | #9b6890fd0a2f3242 | differs |
| direct_host_fixture: AI_AGENT | (absent) | #85b42e1702877c85 | differs |
| direct_host_fixture: AWS_BEDROCK_FORCE_HTTP1 | (absent) | #6b86b273ff34fce1 | differs |
| direct_host_fixture: TSW_WAITS_ROWS | (absent) | #e2ffdd71d54721dd | differs |
| direct_host_fixture: NODE_OPTIONS | (absent) | --max-old-space-size=16384 | differs |
| direct_host_fixture: TSW_PROVIDER_CALL | (absent) | #a45ce720913a5cf0 | differs |
| direct_host_fixture: AWS_PROFILE | (absent) | #87eba76e7f316453 | differs |
| direct_host_fixture: PI_EFFORT_WORK | (absent) | frontier | differs |
| direct_host_fixture: PI_REASONING_LEVEL | (absent) | max | differs |
| direct_host_fixture: PI_SESSION_FILE | (absent) | /home/tsw/.pi/agent/sessions/--data-tsw-checkout--/2026-12-30T04-54-16-593Z_01a2c54c-8711-7156-8308-6b53959f14bd.jsonl | differs |
| direct_host_fixture: AWS_REGION | (absent) | #487d653406a6aebc | differs |
| direct_host_fixture: PWD | (absent) | /data/tsw/checkout | differs |
| direct_host_fixture: LOGNAME | (absent) | tsw | differs |
| direct_host_fixture: TSW_WAITS_BY | (absent) | #ea06029d51307dce | differs |
| direct_host_fixture: SYSTEMD_EXEC_PID | (absent) | #9389499c94e74ca8 | differs |
| direct_host_fixture: HOME | (absent) | /home/tsw | differs |
| direct_host_fixture: LANG | (absent) | C.UTF-8 | differs |
| direct_host_fixture: TMPDIR | (absent) | /data/tsw/tmp | differs |
| direct_host_fixture: PI_PROVIDER | (absent) | amazon-bedrock | differs |
| direct_host_fixture: PI_CACHE_RETENTION | (absent) | long | differs |
| direct_host_fixture: TSW_TOOL_LIST | (absent) | #149f204e319c0597 | differs |
| direct_host_fixture: INVOCATION_ID | (absent) | #dd08cb860b01e251 | differs |
| direct_host_fixture: PI_SUBAGENT_CACHE_RETENTION | (absent) | long | differs |
| direct_host_fixture: TSW_BARRED | (absent) | #4f53cda18c2baa0c | differs |
| direct_host_fixture: PI_MAX_OLD_SPACE_MB | (absent) | 16384 | differs |
| direct_host_fixture: PI_MODEL | (absent) | global.anthropic.claude-fable-5-2 | differs |
| direct_host_fixture: TERM | (absent) | tmux-256color | differs |
| direct_host_fixture: PI_MANAGED_INSTALL_ROOT | (absent) | /home/tsw/.pi/agent/install | differs |
| direct_host_fixture: USER | (absent) | tsw | differs |
| direct_host_fixture: TMUX_PANE | (absent) | #03d364a76d0f1f21 | differs |
| direct_host_fixture: TSW_SESSION | (absent) | #a250e8a1205ea566 | differs |
| direct_host_fixture: PI_SESSION_ID | (absent) | #3d4e8e87b4c91d17 | differs |
| direct_host_fixture: SHLVL | (absent) | 2 | differs |
| direct_host_fixture: TSW_TAIL_SETTLE | (absent) | #7b69759630f869f2 | differs |
| direct_host_fixture: TSW_RUN_DIR | (absent) | #25d09bbe2a5b59cb | differs |
| direct_host_fixture: TSW_PI_EXTENSIONS | (absent) | #05411259de15d32b | differs |
| direct_host_fixture: PYTHONDONTWRITEBYTECODE | (absent) | #6b86b273ff34fce1 | differs |
| direct_host_fixture: AWS_MAX_ATTEMPTS | (absent) | #6b86b273ff34fce1 | differs |
| direct_host_fixture: PI_STOPS_STAY | (absent) | 1 | differs |
| direct_host_fixture: TSW_TAIL_ANSWER | (absent) | #bdc5d8a48c238979 | differs |
| direct_host_fixture: STATE_DIRECTORY | (absent) | #25d09bbe2a5b59cb | differs |
| direct_host_fixture: JOURNAL_STREAM | (absent) | #63a795c618e08a87 | differs |
| direct_host_fixture: PATH | (absent) | /opt/node/line-24/bin:/home/tsw/.pi/agent/bin:/var/lib/tsw/reserved-bin:/usr/local/bin:/usr/bin:/bin:/home/tsw/.local/bin:/home/tsw/.cargo/bin | differs |
| direct_host_fixture: PI_MODEL_FALLBACK_OWN | (absent) | {"pid":2,"dir":"/home/tsw/.pi/agent","own":{"01a2c54c-8711-7156-8308-6b53959f14bd":"amazon-bedrock/global.anthropic.claude-fable-5-2"}} | differs |
| direct_host_fixture: OLDPWD | (absent) | /data/tsw/checkout | differs |
| direct_host_fixture: TERM_PROGRAM | (absent) | #adb519257aeb1f37 | differs |
| direct_host_fixture: _ | (absent) | #21cc473fde0050ab | differs |
| direct_host_fixture: H318_MEANS | (absent) | #bbf3855703975537 | differs |
| direct_host_fixture: H318_PLANT_ARM | (absent) | #cf2b468c9e79ebb8 | differs |
| direct_host_fixture: H318_PLANT | (absent) | #d5e48645b914d92e | differs |
| direct_host_fixture: NO_COLOR | (absent) | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | <ARM>/host-data/fixture-config | differs |

60 of 117 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | eidnara | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T05:21:43Z | 2026-12-30T05:22:09Z | differs |
| date_local | 2026-12-30T05:21:43+0000 | 2026-12-30T05:22:09+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #b63a2b21bc7bcfb8 | #204d918395657873 | differs |
| env HOME | #7702f0b89bf298c0 | #b7ea502248482c0f | differs |
| env OPENCODE_CONFIG_DIR | #d20a0fa5b4f2fe20 | #11c6788be3908667 | differs |
| env OPENCODE_PID | #7ab6f5b1bf403321 | #13a9e0400ac66943 | differs |
| env PATH | #dd84e6074da39df7 | #909eaba6e602ed91 | differs |
| env PWD | #742b3d6243b79d23 | #dde03150be4bce40 | differs |
| env XDG_CACHE_HOME | #1f16061e28b25acc | #fa517438cebc26e5 | differs |
| env XDG_CONFIG_HOME | #d20a0fa5b4f2fe20 | #11c6788be3908667 | differs |
| env XDG_DATA_HOME | #c5742a3c63ac5084 | #81916422e8a8a366 | differs |
| env XDG_STATE_HOME | #25ffa0247955ac67 | #af0addcf296808e8 | differs |

69 of 83 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | eidnara | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T05:21:53Z | 2026-12-30T05:22:29Z | differs |
| date_local | 2026-12-30T05:21:53+0000 | 2026-12-30T05:22:29+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #b63a2b21bc7bcfb8 | #204d918395657873 | differs |
| env HOME | #7702f0b89bf298c0 | #b7ea502248482c0f | differs |
| env OPENCODE_CONFIG_DIR | #d20a0fa5b4f2fe20 | #11c6788be3908667 | differs |
| env OPENCODE_PID | #f161de40888a16d0 | #6ee7ebad74c22d5a | differs |
| env PATH | #dd84e6074da39df7 | #909eaba6e602ed91 | differs |
| env PWD | #742b3d6243b79d23 | #dde03150be4bce40 | differs |
| env XDG_CACHE_HOME | #1f16061e28b25acc | #fa517438cebc26e5 | differs |
| env XDG_CONFIG_HOME | #d20a0fa5b4f2fe20 | #11c6788be3908667 | differs |
| env XDG_DATA_HOME | #c5742a3c63ac5084 | #81916422e8a8a366 | differs |
| env XDG_STATE_HOME | #25ffa0247955ac67 | #af0addcf296808e8 | differs |

69 of 83 rows are equal in every arm and are left out.

**The directories**

| | none | eidnara | |
| --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin work | eidnara.log home runtime sbin work | differs |
| arm's root at its end: entries | 67 | 8527 | differs |
| home at its end, two levels |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ | = |
