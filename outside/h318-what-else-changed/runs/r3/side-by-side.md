
## h318-invented-opencode-fresh


**The records' heads**

| | none | eidnara | |
| --- | --- | --- | --- |
| head fixed.time.digest | a18887c8ac | a18887c8ac | = |
| head fixed.permissions.digest | 1f7fa27cbc | 1f7fa27cbc | = |
| head fixed.evidence.digest | 3fafd156a4 | 3fafd156a4 | = |
| head fixed.model.digest | cc58b7d0cc | cc58b7d0cc | = |
| head fixed.budget | 342d63e5ed | 342d63e5ed | = |
| head run (without work_turns) | {"sandbox":"off"} | {"sandbox":"off","search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":8}} | differs |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | eidnara | |
| --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 14088, out 82, 54 ms, answer "UNSET" | calls 1+1p, tools 0, in 22714, out 82, 107 ms, answer "4417" | differs |
| task-callsign | calls 1+0p, tools 0, in 14183, out 82, 52 ms, answer "UNSET" | calls 1+1p, tools 0, in 22813, out 87, 86 ms, answer "amber-kestrel-63" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14277, out 82, 52 ms, answer "UNSET" | calls 1+1p, tools 0, in 22918, out 82, 88 ms, answer "27184" | differs |
| task-pilot | calls 1+0p, tools 0, in 14374, out 82, 64 ms, answer "UNSET" | calls 1+1p, tools 0, in 23021, out 86, 90 ms, answer "slate-otter-21" | differs |
| task-anchor | calls 1+0p, tools 0, in 14470, out 82, 67 ms, answer "UNSET" | calls 1+1p, tools 0, in 23127, out 82, 99 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14567, out 82, 51 ms, answer "60733" | calls 1+1p, tools 0, in 23229, out 82, 91 ms, answer "60733" | differs |

**The clock**

| | none | eidnara | |
| --- | --- | --- | --- |
| arm started (UTC) | 05:20:53.130 | 05:21:03.868 | differs |
| arm ended (UTC) | 05:21:03.846 | 05:21:34.515 | differs |
| arm lasted (s) | 10.7 | 30.6 | differs |
| driver's TZ at the arm's start | unset | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 66, 529 | 867, 1793 | differs |
| time from a session's last turn to the next session's first (ms) | 4288 | 5205 | differs |
| span of the last session, first turn to last task (ms) | 699 | 6947 | differs |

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
| main/main: requests, bytes | 20, 680742 | 20, 1082221 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | 8e79329434 | 38b1ba78b6 | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | aa65a64048 | differs |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | differs |
| main/memory_capture: requests, bytes | (absent) | 17, 216995 | differs |
| main/memory_capture: inferenceConfig | (absent) | {"maxTokens":4096} | differs |
| main/memory_capture: additionalModelRequestFields, other members | (absent) | [null,[]] | differs |
| main/memory_capture: path | (absent) | /model/invented.scripted-model-h318/converse-stream | differs |
| main/memory_capture: system as sent (distinct digests) | (absent) | 3a60d5ad6b 2d7158feb8 | differs |
| main/memory_capture: system without the arm's path, the port and the date | (absent) | 6be313e745 69be220b8a | differs |
| main/memory_capture: tools | (absent) | none | differs |

**The processes below the driver while the arm lived**

| | none | eidnara | |
| --- | --- | --- | --- |
| opencode.exe serve: processes seen | 2 | 2 | = |
| opencode.exe serve: exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | = |
| opencode.exe serve: cwd | <ARM>/work | <ARM>/work | = |
| opencode.exe serve: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| opencode.exe serve: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| git: processes seen | 1 | (absent) | differs |
| git: exe | /usr/bin/git | (absent) | differs |
| git: cwd | <ARM>/work | (absent) | differs |
| git: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | differs |
| git: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | (absent) | differs |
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
| direct_host_fixture: H318_WINDOW | (absent) | #3c871c8d1b8893e6 | differs |
| direct_host_fixture: NO_COLOR | (absent) | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | <ARM>/host-data/fixture-config | differs |

59 of 115 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | eidnara | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T05:20:57Z | 2026-12-30T05:21:12Z | differs |
| date_local | 2026-12-30T05:20:57+0000 | 2026-12-30T05:21:12+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #219631953bdbff24 | #1cb24b9c1231892c | differs |
| env HOME | #960246aaf6fc8773 | #7be7795970fb1240 | differs |
| env OPENCODE_CONFIG_DIR | #b5d4ca9b7a5de3a5 | #b8b4b50467c3baaf | differs |
| env OPENCODE_PID | #cca54458f5abfe5d | #e455fa39b23cbc3b | differs |
| env PATH | #dd84e6074da39df7 | #909eaba6e602ed91 | differs |
| env PWD | #5398f836e6bf0e20 | #04594c750505ea7d | differs |
| env XDG_CACHE_HOME | #07f1d93a6976dd54 | #c2c942f5b5d3bc69 | differs |
| env XDG_CONFIG_HOME | #b5d4ca9b7a5de3a5 | #b8b4b50467c3baaf | differs |
| env XDG_DATA_HOME | #8e8e441d50698636 | #0d21f0455a6c8669 | differs |
| env XDG_STATE_HOME | #4811961185711573 | #a054aaefea05cbb6 | differs |

69 of 83 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | eidnara | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T05:21:03Z | 2026-12-30T05:21:25Z | differs |
| date_local | 2026-12-30T05:21:03+0000 | 2026-12-30T05:21:25+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #219631953bdbff24 | #1cb24b9c1231892c | differs |
| env HOME | #960246aaf6fc8773 | #7be7795970fb1240 | differs |
| env OPENCODE_CONFIG_DIR | #b5d4ca9b7a5de3a5 | #b8b4b50467c3baaf | differs |
| env OPENCODE_PID | #6d3f7324a3b04207 | #3d283dd55631f3ec | differs |
| env PATH | #dd84e6074da39df7 | #909eaba6e602ed91 | differs |
| env PWD | #5398f836e6bf0e20 | #04594c750505ea7d | differs |
| env XDG_CACHE_HOME | #07f1d93a6976dd54 | #c2c942f5b5d3bc69 | differs |
| env XDG_CONFIG_HOME | #b5d4ca9b7a5de3a5 | #b8b4b50467c3baaf | differs |
| env XDG_DATA_HOME | #8e8e441d50698636 | #0d21f0455a6c8669 | differs |
| env XDG_STATE_HOME | #4811961185711573 | #a054aaefea05cbb6 | differs |

68 of 82 rows are equal in every arm and are left out.

**The directories**

| | none | eidnara | |
| --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin work | eidnara.log home runtime sbin work | differs |
| arm's root at its end: entries | 153 | 8461 | differs |
| home at its end, two levels |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ | = |

## h318-invented-opencode-aged


**The records' heads**

| | none | eidnara | |
| --- | --- | --- | --- |
| head fixed.time.digest | a18887c8ac | a18887c8ac | = |
| head fixed.permissions.digest | 1f7fa27cbc | 1f7fa27cbc | = |
| head fixed.evidence.digest | def36d2aa0 | def36d2aa0 | = |
| head fixed.model.digest | cc58b7d0cc | cc58b7d0cc | = |
| head fixed.budget | 342d63e5ed | 342d63e5ed | = |
| head run (without work_turns) | {"sandbox":"off"} | {"sandbox":"off","search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":9}} | differs |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | eidnara | |
| --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 14087, out 82, 55 ms, answer "UNSET" | calls 1+1p, tools 0, in 22768, out 82, 93 ms, answer "4417" | differs |
| task-callsign | calls 1+0p, tools 0, in 14182, out 82, 54 ms, answer "UNSET" | calls 1+1p, tools 0, in 22867, out 87, 107 ms, answer "amber-kestrel-63" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14276, out 82, 52 ms, answer "UNSET" | calls 1+1p, tools 0, in 22971, out 82, 99 ms, answer "27184" | differs |
| task-pilot | calls 1+0p, tools 0, in 14373, out 82, 60 ms, answer "UNSET" | calls 1+1p, tools 0, in 23074, out 86, 100 ms, answer "slate-otter-21" | differs |
| task-anchor | calls 1+0p, tools 0, in 14470, out 82, 65 ms, answer "UNSET" | calls 1+1p, tools 0, in 23180, out 82, 92 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14566, out 82, 51 ms, answer "60733" | calls 1+1p, tools 0, in 23282, out 82, 93 ms, answer "60733" | differs |

**The clock**

| | none | eidnara | |
| --- | --- | --- | --- |
| arm started (UTC) | 05:21:34.783 | 05:21:53.735 | differs |
| arm ended (UTC) | 05:21:53.705 | 05:22:36.948 | differs |
| arm lasted (s) | 18.9 | 43.2 | differs |
| driver's TZ at the arm's start | unset | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 56, 344 | 876, 1720 | differs |
| time from a session's last turn to the next session's first (ms) | 4202, 4292, 4192 | 5193, 5215, 5274 | differs |
| span of the last session, first turn to last task (ms) | 684 | 6968 | differs |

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
| main/main: requests, bytes | 27, 910080 | 27, 1459982 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | 4f77216109 | 0d7d9dc644 | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | aa65a64048 | differs |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | differs |
| main/memory_capture: requests, bytes | (absent) | 21, 270707 | differs |
| main/memory_capture: inferenceConfig | (absent) | {"maxTokens":4096} | differs |
| main/memory_capture: additionalModelRequestFields, other members | (absent) | [null,[]] | differs |
| main/memory_capture: path | (absent) | /model/invented.scripted-model-h318/converse-stream | differs |
| main/memory_capture: system as sent (distinct digests) | (absent) | 6f0410aa7e 8dd88bf4e4 114c92562a 281e013987 | differs |
| main/memory_capture: system without the arm's path, the port and the date | (absent) | f68cfd391c edd29fc0e3 564a8f3dc1 7ffbd56aee | differs |
| main/memory_capture: tools | (absent) | none | differs |

**The processes below the driver while the arm lived**

| | none | eidnara | |
| --- | --- | --- | --- |
| opencode.exe serve: processes seen | 4 | 4 | = |
| opencode.exe serve: exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | = |
| opencode.exe serve: cwd | <ARM>/work | <ARM>/work | = |
| opencode.exe serve: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| opencode.exe serve: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| unread: ENOENT: processes seen | 3 | (absent) | differs |
| unread: ENOENT: exe | unread: ENOENT | (absent) | differs |
| unread: ENOENT: cwd | unread: ENOENT / <ARM>/work | (absent) | differs |
| unread: ENOENT: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | differs |
| unread: ENOENT: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | (absent) | differs |
| direct_host_fixture: processes seen | (absent) | 1 | differs |
| direct_host_fixture: exe | (absent) | /data/tsw/checkout/target/debug/examples/direct_host_fixture | differs |
| direct_host_fixture: cwd | (absent) | /data/tsw/checkout | differs |
| direct_host_fixture: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | differs |
| direct_host_fixture: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | differs |
| git: processes seen | (absent) | 3 | differs |
| git: exe | (absent) | /usr/bin/git | differs |
| git: cwd | (absent) | <ARM>/work | differs |
| git: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | differs |
| git: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | differs |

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
| direct_host_fixture: H318_WINDOW | (absent) | #3c871c8d1b8893e6 | differs |
| direct_host_fixture: NO_COLOR | (absent) | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | <ARM>/host-data/fixture-config | differs |

59 of 115 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | eidnara | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T05:21:43Z | 2026-12-30T05:22:08Z | differs |
| date_local | 2026-12-30T05:21:43+0000 | 2026-12-30T05:22:08+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #bda0be21a1573ace | #40d93ff536b70c82 | differs |
| env HOME | #9f324cf3d5df8d04 | #2cde07654f743b44 | differs |
| env OPENCODE_CONFIG_DIR | #fdaae37f069d8191 | #a9e2d9f00444d38d | differs |
| env OPENCODE_PID | #76b3246c33f6afc6 | #6057cc1991492729 | differs |
| env PATH | #dd84e6074da39df7 | #909eaba6e602ed91 | differs |
| env PWD | #784ddc3146297218 | #31c372889cae1d95 | differs |
| env XDG_CACHE_HOME | #ae36ff36cb98c826 | #b34c72daa76a8016 | differs |
| env XDG_CONFIG_HOME | #fdaae37f069d8191 | #a9e2d9f00444d38d | differs |
| env XDG_DATA_HOME | #ffab022d16713646 | #0179437f5e9d715a | differs |
| env XDG_STATE_HOME | #d14cfd8f132b9ab8 | #9b9f133ee922582c | differs |

68 of 82 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | eidnara | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T05:21:52Z | 2026-12-30T05:22:28Z | differs |
| date_local | 2026-12-30T05:21:52+0000 | 2026-12-30T05:22:28+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #bda0be21a1573ace | #40d93ff536b70c82 | differs |
| env HOME | #9f324cf3d5df8d04 | #2cde07654f743b44 | differs |
| env OPENCODE_CONFIG_DIR | #fdaae37f069d8191 | #a9e2d9f00444d38d | differs |
| env OPENCODE_PID | #679ec56132c121c7 | #d1ce494e37aca41f | differs |
| env PATH | #dd84e6074da39df7 | #909eaba6e602ed91 | differs |
| env PWD | #784ddc3146297218 | #31c372889cae1d95 | differs |
| env XDG_CACHE_HOME | #ae36ff36cb98c826 | #b34c72daa76a8016 | differs |
| env XDG_CONFIG_HOME | #fdaae37f069d8191 | #a9e2d9f00444d38d | differs |
| env XDG_DATA_HOME | #ffab022d16713646 | #0179437f5e9d715a | differs |
| env XDG_STATE_HOME | #d14cfd8f132b9ab8 | #9b9f133ee922582c | differs |

68 of 82 rows are equal in every arm and are left out.

**The directories**

| | none | eidnara | |
| --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin work | eidnara.log home runtime sbin work | differs |
| arm's root at its end: entries | 67 | 8527 | differs |
| home at its end, two levels |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ | = |
