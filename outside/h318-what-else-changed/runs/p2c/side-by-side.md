
## h318-invented-opencode-fresh


**The records' heads**

| | none | eidnara_off | |
| --- | --- | --- | --- |
| head fixed.time.digest | a18887c8ac | a18887c8ac | = |
| head fixed.permissions.digest | 1f7fa27cbc | 1f7fa27cbc | = |
| head fixed.evidence.digest | 3fafd156a4 | 3fafd156a4 | = |
| head fixed.model.digest | cc58b7d0cc | cc58b7d0cc | = |
| head fixed.budget | 7d594ed539 | 7d594ed539 | = |
| head run (without work_turns) | {"sandbox":"off"} | {"sandbox":"off","search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":0}} | differs |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | eidnara_off | |
| --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 14089, out 82, 54 ms, answer "UNSET" | calls 1+0p, tools 0, in 22223, out 82, 81 ms, answer "UNSET" | differs |
| task-callsign | calls 1+0p, tools 0, in 14183, out 82, 54 ms, answer "UNSET" | calls 1+0p, tools 0, in 22323, out 82, 84 ms, answer "UNSET" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14278, out 82, 53 ms, answer "UNSET" | calls 1+1p, tools 0, in 22423, out 82, 92 ms, answer "UNSET" | differs |
| task-pilot | calls 1+0p, tools 0, in 14375, out 82, 65 ms, answer "UNSET" | calls 1+0p, tools 0, in 22526, out 82, 96 ms, answer "UNSET" | differs |
| task-anchor | calls 1+0p, tools 0, in 14471, out 82, 65 ms, answer "UNSET" | calls 1+0p, tools 0, in 22628, out 82, 95 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14568, out 82, 68 ms, answer "60733" | calls 1+0p, tools 0, in 22730, out 82, 87 ms, answer "60733" | differs |

**The clock**

| | none | eidnara_off | |
| --- | --- | --- | --- |
| arm started (UTC) | 05:28:24.341 | 05:28:35.151 | differs |
| arm ended (UTC) | 05:28:35.127 | 05:29:01.946 | differs |
| arm lasted (s) | 10.8 | 26.8 | differs |
| driver's TZ at the arm's start | unset | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 65, 520 | 363, 2896 | differs |
| time from a session's last turn to the next session's first (ms) | 4266 | 4799 | differs |
| span of the last session, first turn to last task (ms) | 705 | 5365 | differs |

**The requests at the arm's gateways, by gateway and caller**

| | none | eidnara_off | |
| --- | --- | --- | --- |
| main/title: requests, bytes | 2, 4876 | 2, 4876 | = |
| main/title: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/title: additionalModelRequestFields, other members | [null,[]] | [null,[]] | = |
| main/title: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/title: system as sent (distinct digests) | e93a9ac8ce | e93a9ac8ce | = |
| main/title: system without the arm's path, the port and the date | e93a9ac8ce | e93a9ac8ce | = |
| main/title: tools | none | none | = |
| main/main: requests, bytes | 20, 680798 | 20, 1071752 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | 7ebad75626 | da2d218bbc | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | aa65a64048 | differs |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | differs |
| closure/history_summarizer: requests, bytes | (absent) | 2, 168663 | differs |
| closure/history_summarizer: inferenceConfig | (absent) | {"maxTokens":32000} | differs |
| closure/history_summarizer: additionalModelRequestFields, other members | (absent) | [null,[]] | differs |
| closure/history_summarizer: path | (absent) | /model/invented.scripted-model-h318/converse-stream | differs |
| closure/history_summarizer: system as sent (distinct digests) | (absent) | 74991a228a | differs |
| closure/history_summarizer: system without the arm's path, the port and the date | (absent) | 062b398b66 | differs |
| closure/history_summarizer: tools | (absent) | none | differs |

**The processes below the driver while the arm lived**

| | none | eidnara_off | |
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
| opencode: processes seen | (absent) | 2 | differs |
| opencode: exe | (absent) | /data/tsw/tmp/h318.XT9z/p2c/arms/0-fresh-eidnara_off/host-data/harness-closures/e6d62f8390f77c3f22b53484548fe001f93af11b711f536d838655a4c5a82390/files/bin/opencode | differs |
| opencode: cwd | (absent) | <ARM>/host-data/eidnara/model_execution/cwd | differs |
| opencode: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | differs |
| opencode: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | differs |

**Their environment, where an arm differs (a value of the plain list, else #digest)**

| | none | eidnara_off | |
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
| direct_host_fixture: OLDPWD | (absent) | /data/tsw/tmp/h318.XT9z | differs |
| direct_host_fixture: TERM_PROGRAM | (absent) | #adb519257aeb1f37 | differs |
| direct_host_fixture: _ | (absent) | #21cc473fde0050ab | differs |
| direct_host_fixture: H318_MEANS | (absent) | #5a6eb84c48a9bb7e | differs |
| direct_host_fixture: H318_WINDOW | (absent) | #d55d01d0341ed0ba | differs |
| direct_host_fixture: H318_PLANT_ARM | (absent) | #2b6ab01ac8628559 | differs |
| direct_host_fixture: H318_PLANT | (absent) | #4c5ea05a79d9929e | differs |
| direct_host_fixture: NO_COLOR | (absent) | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | <ARM>/host-data/fixture-config | differs |

61 of 119 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | eidnara_off | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T05:28:28Z | 2026-12-30T05:28:43Z | differs |
| date_local | 2026-12-30T05:28:28+0000 | 2026-12-30T05:28:43+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #2f6f0ff284bd21c1 | #ad6695e21d6ad4c7 | differs |
| env HOME | #8ff0239ec362f3b0 | #92ba419c0ac83599 | differs |
| env OPENCODE_CONFIG_DIR | #d62da2559a2fe33d | #045f980b53172c56 | differs |
| env OPENCODE_PID | #f51f389dad1684dd | #2c238c95611417ec | differs |
| env PATH | #dd84e6074da39df7 | #909eaba6e602ed91 | differs |
| env PWD | #2fd88dcf9f2952bf | #9c99a5abef5be7ab | differs |
| env XDG_CACHE_HOME | #44814a9e267a05ca | #c2169247e5d5b848 | differs |
| env XDG_CONFIG_HOME | #d62da2559a2fe33d | #045f980b53172c56 | differs |
| env XDG_DATA_HOME | #5e9b200ec5809201 | #754df1e59e9a6888 | differs |
| env XDG_STATE_HOME | #0cee99ddcf79db41 | #f227219706917393 | differs |

71 of 85 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | eidnara_off | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T05:28:34Z | 2026-12-30T05:28:54Z | differs |
| date_local | 2026-12-30T05:28:34+0000 | 2026-12-30T05:28:54+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #2f6f0ff284bd21c1 | #ad6695e21d6ad4c7 | differs |
| env HOME | #8ff0239ec362f3b0 | #92ba419c0ac83599 | differs |
| env OPENCODE_CONFIG_DIR | #d62da2559a2fe33d | #045f980b53172c56 | differs |
| env OPENCODE_PID | #7c756a2e18d21a42 | #845fad12a14fa949 | differs |
| env PATH | #dd84e6074da39df7 | #909eaba6e602ed91 | differs |
| env PWD | #2fd88dcf9f2952bf | #9c99a5abef5be7ab | differs |
| env XDG_CACHE_HOME | #44814a9e267a05ca | #c2169247e5d5b848 | differs |
| env XDG_CONFIG_HOME | #d62da2559a2fe33d | #045f980b53172c56 | differs |
| env XDG_DATA_HOME | #5e9b200ec5809201 | #754df1e59e9a6888 | differs |
| env XDG_STATE_HOME | #0cee99ddcf79db41 | #f227219706917393 | differs |

70 of 84 rows are equal in every arm and are left out.

**The directories**

| | none | eidnara_off | |
| --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin work | eidnara.log home runtime sbin work | differs |
| arm's root at its end: entries | 155 | 8394 | differs |
| home at its end, two levels |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ | = |

## h318-invented-opencode-aged


**The records' heads**

| | none | eidnara_off | |
| --- | --- | --- | --- |
| head fixed.time.digest | a18887c8ac | a18887c8ac | = |
| head fixed.permissions.digest | 1f7fa27cbc | 1f7fa27cbc | = |
| head fixed.evidence.digest | def36d2aa0 | def36d2aa0 | = |
| head fixed.model.digest | cc58b7d0cc | cc58b7d0cc | = |
| head fixed.budget | 7d594ed539 | 7d594ed539 | = |
| head run (without work_turns) | {"sandbox":"off"} | {"sandbox":"off","search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":0}} | differs |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | eidnara_off | |
| --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 14088, out 82, 57 ms, answer "UNSET" | calls 1+0p, tools 0, in 22223, out 82, 82 ms, answer "UNSET" | differs |
| task-callsign | calls 1+0p, tools 0, in 14183, out 82, 55 ms, answer "UNSET" | calls 1+0p, tools 0, in 22322, out 82, 81 ms, answer "UNSET" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14277, out 82, 53 ms, answer "UNSET" | calls 1+0p, tools 0, in 22422, out 82, 86 ms, answer "UNSET" | differs |
| task-pilot | calls 1+0p, tools 0, in 14374, out 82, 63 ms, answer "UNSET" | calls 1+0p, tools 0, in 22525, out 82, 82 ms, answer "UNSET" | differs |
| task-anchor | calls 1+0p, tools 0, in 14470, out 82, 66 ms, answer "UNSET" | calls 1+0p, tools 0, in 22627, out 82, 103 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14567, out 82, 52 ms, answer "60733" | calls 1+0p, tools 0, in 22729, out 82, 99 ms, answer "60733" | differs |

**The clock**

| | none | eidnara_off | |
| --- | --- | --- | --- |
| arm started (UTC) | 05:29:02.209 | 05:29:21.113 | differs |
| arm ended (UTC) | 05:29:21.086 | 05:29:53.127 | differs |
| arm lasted (s) | 18.9 | 32.0 | differs |
| driver's TZ at the arm's start | unset | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 64, 358 | 360, 688 | differs |
| time from a session's last turn to the next session's first (ms) | 4171, 4238, 4184 | 4761, 4671, 4702 | differs |
| span of the last session, first turn to last task (ms) | 700 | 2810 | differs |

**The requests at the arm's gateways, by gateway and caller**

| | none | eidnara_off | |
| --- | --- | --- | --- |
| main/title: requests, bytes | 4, 9720 | 4, 9720 | = |
| main/title: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/title: additionalModelRequestFields, other members | [null,[]] | [null,[]] | = |
| main/title: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/title: system as sent (distinct digests) | e93a9ac8ce | e93a9ac8ce | = |
| main/title: system without the arm's path, the port and the date | e93a9ac8ce | e93a9ac8ce | = |
| main/title: tools | none | none | = |
| main/main: requests, bytes | 27, 910162 | 27, 1437723 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | 1300e0176b | 93e896e48c | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | aa65a64048 | differs |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | differs |

**The processes below the driver while the arm lived**

| | none | eidnara_off | |
| --- | --- | --- | --- |
| opencode.exe serve: processes seen | 4 | 4 | = |
| opencode.exe serve: exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | = |
| opencode.exe serve: cwd | <ARM>/work | <ARM>/work | = |
| opencode.exe serve: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| opencode.exe serve: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| git: processes seen | 3 | 2 | differs |
| git: exe | /usr/bin/git | /usr/bin/git | = |
| git: cwd | <ARM>/work | <ARM>/work | = |
| git: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| git: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| direct_host_fixture: processes seen | (absent) | 1 | differs |
| direct_host_fixture: exe | (absent) | /data/tsw/checkout/target/debug/examples/direct_host_fixture | differs |
| direct_host_fixture: cwd | (absent) | /data/tsw/checkout | differs |
| direct_host_fixture: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | differs |
| direct_host_fixture: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | differs |
| unread: ENOENT: processes seen | (absent) | 1 | differs |
| unread: ENOENT: exe | (absent) | unread: ENOENT | differs |
| unread: ENOENT: cwd | (absent) | <ARM>/work | differs |
| unread: ENOENT: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | differs |
| unread: ENOENT: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | differs |

**Their environment, where an arm differs (a value of the plain list, else #digest)**

| | none | eidnara_off | |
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
| direct_host_fixture: OLDPWD | (absent) | /data/tsw/tmp/h318.XT9z | differs |
| direct_host_fixture: TERM_PROGRAM | (absent) | #adb519257aeb1f37 | differs |
| direct_host_fixture: _ | (absent) | #21cc473fde0050ab | differs |
| direct_host_fixture: H318_MEANS | (absent) | #5a6eb84c48a9bb7e | differs |
| direct_host_fixture: H318_WINDOW | (absent) | #d55d01d0341ed0ba | differs |
| direct_host_fixture: H318_PLANT_ARM | (absent) | #2b6ab01ac8628559 | differs |
| direct_host_fixture: H318_PLANT | (absent) | #4c5ea05a79d9929e | differs |
| direct_host_fixture: NO_COLOR | (absent) | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | <ARM>/host-data/fixture-config | differs |

61 of 119 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | eidnara_off | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T05:29:10Z | 2026-12-30T05:29:35Z | differs |
| date_local | 2026-12-30T05:29:10+0000 | 2026-12-30T05:29:35+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #f44fc5e5aa6152ee | #90b451b0940c1c23 | differs |
| env HOME | #38262fac33e8c778 | #6cd665f9e6e57afd | differs |
| env OPENCODE_CONFIG_DIR | #d256b9b0aa61ccd4 | #e9929e323ac5313b | differs |
| env OPENCODE_PID | #85950912a214a1a0 | #4351cd882cf4ed46 | differs |
| env PATH | #dd84e6074da39df7 | #909eaba6e602ed91 | differs |
| env PWD | #7a8c9d9b5322de03 | #f1764dd2e16aade2 | differs |
| env XDG_CACHE_HOME | #a115ba5f20fc150d | #f15631e9c0ddb7c5 | differs |
| env XDG_CONFIG_HOME | #d256b9b0aa61ccd4 | #e9929e323ac5313b | differs |
| env XDG_DATA_HOME | #d468f3662e6a0d13 | #1fcb56b47841e460 | differs |
| env XDG_STATE_HOME | #cd335cee2aee4a2e | #b2fee9d7f09d882e | differs |

70 of 84 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | eidnara_off | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T05:29:20Z | 2026-12-30T05:29:48Z | differs |
| date_local | 2026-12-30T05:29:20+0000 | 2026-12-30T05:29:48+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #f44fc5e5aa6152ee | #90b451b0940c1c23 | differs |
| env HOME | #38262fac33e8c778 | #6cd665f9e6e57afd | differs |
| env OPENCODE_CONFIG_DIR | #d256b9b0aa61ccd4 | #e9929e323ac5313b | differs |
| env OPENCODE_PID | #932f53b01484c81c | #d8d65b173dab089b | differs |
| env PATH | #dd84e6074da39df7 | #909eaba6e602ed91 | differs |
| env PWD | #7a8c9d9b5322de03 | #f1764dd2e16aade2 | differs |
| env XDG_CACHE_HOME | #a115ba5f20fc150d | #f15631e9c0ddb7c5 | differs |
| env XDG_CONFIG_HOME | #d256b9b0aa61ccd4 | #e9929e323ac5313b | differs |
| env XDG_DATA_HOME | #d468f3662e6a0d13 | #1fcb56b47841e460 | differs |
| env XDG_STATE_HOME | #cd335cee2aee4a2e | #b2fee9d7f09d882e | differs |

70 of 84 rows are equal in every arm and are left out.

**The directories**

| | none | eidnara_off | |
| --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin work | eidnara.log home runtime sbin work | differs |
| arm's root at its end: entries | 67 | 8394 | differs |
| home at its end, two levels |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ | = |
