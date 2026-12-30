
## h318-invented-pi-fresh


**The records' heads**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| head fixed.time.digest | a18887c8ac | a18887c8ac | a18887c8ac | a18887c8ac | = |
| head fixed.permissions.digest | 39ab1885b6 | 39ab1885b6 | 39ab1885b6 | 39ab1885b6 | = |
| head fixed.evidence.digest | 3fafd156a4 | 3fafd156a4 | 3fafd156a4 | 3fafd156a4 | = |
| head fixed.model.digest | cc58b7d0cc | cc58b7d0cc | cc58b7d0cc | cc58b7d0cc | = |
| head fixed.budget | 6e3397834a | 6e3397834a | 6e3397834a | 6e3397834a | = |
| head run (without work_turns) | {"sandbox":"off","had":{"environment":"b199cdb18b31c88f665490e95bbc64b6646f20fee0dbd7e6a5f736254dbeba92","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"}} | {"sandbox":"off","had":{"environment":"b199cdb18b31c88f665490e95bbc64b6646f20fee0dbd7e6a5f736254dbeba92","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"}} | {"sandbox":"off","had":{"environment":"b199cdb18b31c88f665490e95bbc64b6646f20fee0dbd7e6a5f736254dbeba92","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"},"search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":8}} | {"sandbox":"off","had":{"environment":"b199cdb18b31c88f665490e95bbc64b6646f20fee0dbd7e6a5f736254dbeba92","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"},"search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":0}} | differs |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 3063, out 82, 11 ms, answer "UNSET" | calls 2+0p, tools 1, in 7026, out 237, 16 ms, answer "4417" | calls 1+1p, tools 0, in 9099, out 82, 51 ms, answer "4417" | calls 1+0p, tools 0, in 8172, out 82, 37 ms, answer "UNSET" | differs |
| task-callsign | calls 1+0p, tools 0, in 3157, out 82, 5 ms, answer "UNSET" | calls 2+0p, tools 1, in 7537, out 239, 11 ms, answer "amber-kestrel-63" | calls 1+1p, tools 0, in 9198, out 87, 55 ms, answer "amber-kestrel-63" | calls 1+0p, tools 0, in 8272, out 82, 32 ms, answer "UNSET" | differs |
| task-cooldown | calls 1+0p, tools 0, in 3252, out 82, 5 ms, answer "UNSET" | calls 2+0p, tools 1, in 8112, out 234, 15 ms, answer "27184" | calls 1+1p, tools 0, in 9303, out 82, 51 ms, answer "27184" | calls 1+0p, tools 0, in 8372, out 82, 33 ms, answer "UNSET" | differs |
| task-pilot | calls 1+0p, tools 0, in 3349, out 82, 86 ms, answer "UNSET" | calls 2+0p, tools 1, in 8751, out 240, 11 ms, answer "slate-otter-21" | calls 1+1p, tools 0, in 9405, out 86, 54 ms, answer "slate-otter-21" | calls 1+0p, tools 0, in 8475, out 82, 29 ms, answer "UNSET" | differs |
| task-anchor | calls 1+0p, tools 0, in 3445, out 82, 5 ms, answer "UNSET" | calls 2+0p, tools 1, in 9292, out 235, 10 ms, answer "UNSET" | calls 1+1p, tools 0, in 9511, out 82, 53 ms, answer "UNSET" | calls 1+0p, tools 0, in 8577, out 82, 29 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 3541, out 82, 9 ms, answer "60733" | calls 2+0p, tools 1, in 9753, out 235, 10 ms, answer "60733" | calls 1+1p, tools 0, in 9613, out 82, 51 ms, answer "60733" | calls 1+0p, tools 0, in 8679, out 82, 29 ms, answer "60733" | differs |

**The clock**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| arm started (UTC) | 06:57:07.871 | 06:57:09.468 | 06:57:11.107 | 06:57:28.938 | differs |
| arm ended (UTC) | 06:57:09.467 | 06:57:11.106 | 06:57:28.937 | 06:57:39.174 | differs |
| arm lasted (s) | 1.6 | 1.6 | 17.8 | 10.2 | differs |
| driver's TZ at the arm's start | unset | unset | unset | unset | = |
| date lines in the agent's requests | none | none | none | none | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 7, 203 | 10, 205 | 827, 1061 | 292, 519 | differs |
| time from a session's last turn to the next session's first (ms) | 483 | 537 | 1592 | 1054 | differs |
| span of the last session, first turn to last task (ms) | 322 | 273 | 6040 | 2277 | differs |

**The requests at the arm's gateways, by gateway and caller**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| main/main: requests, bytes | 20, 150004 | 26, 235756 | 20, 415719 | 20, 395646 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | 93e65498c7 | 5fafaa22d7 | 664adeeebf | 78fa704955 | differs |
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
| direct_host_fixture: H318_HARNESS | (absent) | (absent) | #85b42e1702877c85 | #85b42e1702877c85 | differs |
| direct_host_fixture: NO_COLOR | (absent) | (absent) | 1 | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | (absent) | <ARM>/host-data/fixture-config | <ARM>/host-data/fixture-config | differs |

60 of 114 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T06:57:08Z | 2026-12-30T06:57:09Z | 2026-12-30T06:57:13Z | 2026-12-30T06:57:31Z | differs |
| date_local | 2026-12-30T06:57:08+0000 | 2026-12-30T06:57:09+0000 | 2026-12-30T06:57:13+0000 | 2026-12-30T06:57:31+0000 | differs |
| env EIDNARA_LOG_PATH | #8aede261acb4ae70 | #2f80cff5e7ff93f1 | #13c120236e7bbd9e | #ea9a152fb17493ce | differs |
| env HOME | #a8a18cf79bd690d0 | #dd178208fa9a8ee1 | #d92f66708cd183d0 | #632dc628d6f44fd5 | differs |
| env PATH | #952242dc68f2e608 | #84fc5c5be2df6932 | #dd4d2d615efa3e89 | #8072c91869d7b72b | differs |
| env PI_CODING_AGENT_DIR | #bea69cf5b44e319d | #f2fba875759981bf | #c454aa9cedc5ab60 | #8dd4fda4ac6e7466 | differs |
| env PI_SESSION_FILE | #d8e40656c510b6e6 | #7017827ee84727b4 | #33e82621442e936d | #71945871f793bba0 | differs |
| env PI_SESSION_ID | #806e80c5795acf46 | #d50e51e1a8d5ccc1 | #704152f68265d54c | #a6620c9605d0e3ef | differs |
| env PWD | #1b05942b2cc88217 | #edb7508e2d4ccbc2 | #c7abb197a7e0d2cd | #6b21aba39795e65e | differs |
| env TMPDIR | #3146866dbf95719f | #fd638f5608e7cafd | #4d2258e3dabc1e4d | #a9f20545ba9181ec | differs |
| env XDG_CACHE_HOME | #318a274332b3918c | #6c231bd8fe19c506 | #14bc117bf88ec991 | #7653e4002a7b0511 | differs |
| env XDG_CONFIG_HOME | #f230195409c7c81d | #ed657fa6b19c25b8 | #9aa89b42184cae1d | #8e1e7d02fa2f427d | differs |
| env XDG_DATA_HOME | #c7518572d1fdb516 | #69015cf4c6495cb4 | #df2f87a1e2f7e10d | #f003d6317708e793 | differs |

65 of 78 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T06:57:09Z | 2026-12-30T06:57:10Z | 2026-12-30T06:57:21Z | 2026-12-30T06:57:34Z | differs |
| date_local | 2026-12-30T06:57:09+0000 | 2026-12-30T06:57:10+0000 | 2026-12-30T06:57:21+0000 | 2026-12-30T06:57:34+0000 | differs |
| env EIDNARA_LOG_PATH | #8aede261acb4ae70 | #2f80cff5e7ff93f1 | #13c120236e7bbd9e | #ea9a152fb17493ce | differs |
| env HOME | #a8a18cf79bd690d0 | #dd178208fa9a8ee1 | #d92f66708cd183d0 | #632dc628d6f44fd5 | differs |
| env PATH | #952242dc68f2e608 | #84fc5c5be2df6932 | #dd4d2d615efa3e89 | #8072c91869d7b72b | differs |
| env PI_CODING_AGENT_DIR | #bea69cf5b44e319d | #f2fba875759981bf | #c454aa9cedc5ab60 | #8dd4fda4ac6e7466 | differs |
| env PI_SESSION_FILE | #798375fc560f0e51 | #83412b23aa8543ab | #dba8a178e439c562 | #b2ddd4c1c9c7a091 | differs |
| env PI_SESSION_ID | #a700b73360a254e5 | #c3124dd7bc9579d3 | #2fd29c8f405bd494 | #8e7b5ab08826786b | differs |
| env PWD | #1b05942b2cc88217 | #edb7508e2d4ccbc2 | #c7abb197a7e0d2cd | #6b21aba39795e65e | differs |
| env TMPDIR | #3146866dbf95719f | #fd638f5608e7cafd | #4d2258e3dabc1e4d | #a9f20545ba9181ec | differs |
| env XDG_CACHE_HOME | #318a274332b3918c | #6c231bd8fe19c506 | #14bc117bf88ec991 | #7653e4002a7b0511 | differs |
| env XDG_CONFIG_HOME | #f230195409c7c81d | #ed657fa6b19c25b8 | #9aa89b42184cae1d | #8e1e7d02fa2f427d | differs |
| env XDG_DATA_HOME | #c7518572d1fdb516 | #69015cf4c6495cb4 | #df2f87a1e2f7e10d | #f003d6317708e793 | differs |

65 of 78 rows are equal in every arm and are left out.

**The directories**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home tmp work | home keyed tmp work | eidnara.log home runtime tmp work | eidnara.log home runtime tmp work | differs |
| arm's root at its end: entries | 16 | 20 | 25 | 25 | differs |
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
| head run (without work_turns) | {"sandbox":"off","had":{"environment":"b199cdb18b31c88f665490e95bbc64b6646f20fee0dbd7e6a5f736254dbeba92","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"}} | {"sandbox":"off","had":{"environment":"b199cdb18b31c88f665490e95bbc64b6646f20fee0dbd7e6a5f736254dbeba92","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"}} | {"sandbox":"off","had":{"environment":"b199cdb18b31c88f665490e95bbc64b6646f20fee0dbd7e6a5f736254dbeba92","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"},"search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":9}} | {"sandbox":"off","had":{"environment":"b199cdb18b31c88f665490e95bbc64b6646f20fee0dbd7e6a5f736254dbeba92","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"},"search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":0}} | differs |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 3063, out 82, 8 ms, answer "UNSET" | calls 2+0p, tools 1, in 7085, out 237, 15 ms, answer "4417" | calls 1+1p, tools 0, in 9210, out 82, 51 ms, answer "4417" | calls 1+0p, tools 0, in 8172, out 82, 33 ms, answer "UNSET" | differs |
| task-callsign | calls 1+0p, tools 0, in 3157, out 82, 6 ms, answer "UNSET" | calls 2+0p, tools 1, in 7655, out 239, 11 ms, answer "amber-kestrel-63" | calls 1+1p, tools 0, in 9309, out 87, 56 ms, answer "amber-kestrel-63" | calls 1+0p, tools 0, in 8272, out 82, 31 ms, answer "UNSET" | differs |
| task-cooldown | calls 1+0p, tools 0, in 3252, out 82, 5 ms, answer "UNSET" | calls 2+0p, tools 1, in 8231, out 234, 15 ms, answer "27184" | calls 1+1p, tools 0, in 9414, out 82, 57 ms, answer "27184" | calls 1+0p, tools 0, in 8372, out 82, 33 ms, answer "UNSET" | differs |
| task-pilot | calls 1+0p, tools 0, in 3349, out 82, 4 ms, answer "UNSET" | calls 2+0p, tools 1, in 8869, out 240, 11 ms, answer "slate-otter-21" | calls 1+1p, tools 0, in 9517, out 86, 50 ms, answer "slate-otter-21" | calls 1+0p, tools 0, in 8475, out 82, 30 ms, answer "UNSET" | differs |
| task-anchor | calls 1+0p, tools 0, in 3445, out 82, 4 ms, answer "UNSET" | calls 2+0p, tools 1, in 9410, out 235, 10 ms, answer "UNSET" | calls 1+1p, tools 0, in 9623, out 82, 53 ms, answer "UNSET" | calls 1+0p, tools 0, in 8577, out 82, 30 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 3541, out 82, 8 ms, answer "60733" | calls 2+0p, tools 1, in 9873, out 235, 10 ms, answer "60733" | calls 1+1p, tools 0, in 9725, out 82, 49 ms, answer "60733" | calls 1+0p, tools 0, in 8679, out 82, 30 ms, answer "60733" | differs |

**The clock**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| arm started (UTC) | 06:57:39.175 | 06:57:41.692 | 06:57:44.465 | 06:58:08.117 | differs |
| arm ended (UTC) | 06:57:41.692 | 06:57:44.464 | 06:58:08.117 | 06:58:21.157 | differs |
| arm lasted (s) | 2.5 | 2.8 | 23.7 | 13.0 | differs |
| driver's TZ at the arm's start | unset | unset | unset | unset | = |
| date lines in the agent's requests | none | none | none | none | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 6, 204 | 11, 204 | 827, 1058 | 293, 512 | differs |
| time from a session's last turn to the next session's first (ms) | 485, 488, 486 | 536, 539, 540 | 1587, 1586, 1626 | 1063, 1060, 1083 | differs |
| span of the last session, first turn to last task (ms) | 238 | 274 | 6037 | 2275 | differs |

**The requests at the arm's gateways, by gateway and caller**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| main/main: requests, bytes | 27, 192899 | 33, 286415 | 27, 572351 | 27, 524244 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | 143629ad28 | 5bc220a51c | cd3e810546 | 8c6320c706 | differs |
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
| direct_host_fixture: H318_HARNESS | (absent) | (absent) | #85b42e1702877c85 | #85b42e1702877c85 | differs |
| direct_host_fixture: NO_COLOR | (absent) | (absent) | 1 | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | (absent) | <ARM>/host-data/fixture-config | <ARM>/host-data/fixture-config | differs |

60 of 114 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T06:57:40Z | 2026-12-30T06:57:42Z | 2026-12-30T06:57:49Z | 2026-12-30T06:58:11Z | differs |
| date_local | 2026-12-30T06:57:40+0000 | 2026-12-30T06:57:42+0000 | 2026-12-30T06:57:49+0000 | 2026-12-30T06:58:11+0000 | differs |
| env EIDNARA_LOG_PATH | #aa6aedfcdaeccfdb | #07c91aa1cf4363ab | #0e2a0f038534a2f1 | #4385f17560174c26 | differs |
| env HOME | #ba5dc0b53cf2c227 | #50a936938f11bbb5 | #4a22151a38f3ce5e | #845b5692997ae35f | differs |
| env PATH | #253682696d5cb3bc | #0571752555bcca39 | #93b4eba707257bea | #1c02f979375816d5 | differs |
| env PI_CODING_AGENT_DIR | #b61011d9b56fc097 | #ef3c781a0bd875bb | #c92fd23190ea99e6 | #077163297cc48ac4 | differs |
| env PI_SESSION_FILE | #687fb2bc2d7b8ef1 | #aa410898f84164a0 | #55d2e2683da72a11 | #18264204ae739871 | differs |
| env PI_SESSION_ID | #7c00e87b550472a1 | #723d20a91ee179f2 | #7be281db8671694f | #e1a44f9d9c660bd9 | differs |
| env PWD | #9d98ab95adb301a7 | #628770a1f2fb2ef2 | #78c189986b7a383e | #57f2342467bb5405 | differs |
| env TMPDIR | #8b1cde0e33faf1b0 | #eb0a9a92fcd7c352 | #c4fdf9f65d562fba | #9a251017a09c27dc | differs |
| env XDG_CACHE_HOME | #d3c450f1de674af6 | #7fe26ebaf24610c5 | #579de7a90f234ef4 | #d5c3963c1179a092 | differs |
| env XDG_CONFIG_HOME | #6c4f46240abcbe23 | #9dbfd4fd30571313 | #adc143a7753aa2d7 | #4ade9dd0b81f3762 | differs |
| env XDG_DATA_HOME | #7382ce0bbf4d4985 | #df20bf55e1b84872 | #592cd97c310b4e3b | #316d25c3fac6c94d | differs |

65 of 78 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T06:57:41Z | 2026-12-30T06:57:44Z | 2026-12-30T06:58:00Z | 2026-12-30T06:58:16Z | differs |
| date_local | 2026-12-30T06:57:41+0000 | 2026-12-30T06:57:44+0000 | 2026-12-30T06:58:00+0000 | 2026-12-30T06:58:16+0000 | differs |
| env EIDNARA_LOG_PATH | #aa6aedfcdaeccfdb | #07c91aa1cf4363ab | #0e2a0f038534a2f1 | #4385f17560174c26 | differs |
| env HOME | #ba5dc0b53cf2c227 | #50a936938f11bbb5 | #4a22151a38f3ce5e | #845b5692997ae35f | differs |
| env PATH | #253682696d5cb3bc | #0571752555bcca39 | #93b4eba707257bea | #1c02f979375816d5 | differs |
| env PI_CODING_AGENT_DIR | #b61011d9b56fc097 | #ef3c781a0bd875bb | #c92fd23190ea99e6 | #077163297cc48ac4 | differs |
| env PI_SESSION_FILE | #779f9e7a46d8ad8d | #e8b1ec79577b8ef3 | #fab854978cc968b9 | #dd78768d7cf331be | differs |
| env PI_SESSION_ID | #5ad6c52a4b195ba2 | #a811f98829ad2b4b | #3ab2fa4a6b4e558a | #a7811b84643b37f6 | differs |
| env PWD | #9d98ab95adb301a7 | #628770a1f2fb2ef2 | #78c189986b7a383e | #57f2342467bb5405 | differs |
| env TMPDIR | #8b1cde0e33faf1b0 | #eb0a9a92fcd7c352 | #c4fdf9f65d562fba | #9a251017a09c27dc | differs |
| env XDG_CACHE_HOME | #d3c450f1de674af6 | #7fe26ebaf24610c5 | #579de7a90f234ef4 | #d5c3963c1179a092 | differs |
| env XDG_CONFIG_HOME | #6c4f46240abcbe23 | #9dbfd4fd30571313 | #adc143a7753aa2d7 | #4ade9dd0b81f3762 | differs |
| env XDG_DATA_HOME | #7382ce0bbf4d4985 | #df20bf55e1b84872 | #592cd97c310b4e3b | #316d25c3fac6c94d | differs |

65 of 78 rows are equal in every arm and are left out.

**The directories**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home tmp work | home keyed tmp work | eidnara.log home runtime tmp work | eidnara.log home runtime tmp work | differs |
| arm's root at its end: entries | 18 | 22 | 29 | 29 | differs |
| home at its end, two levels |  .pi/ cache/ config/ data/ |  .pi/ cache/ config/ data/ |  .pi/ cache/ config/ data/ |  .pi/ cache/ config/ data/ | = |
