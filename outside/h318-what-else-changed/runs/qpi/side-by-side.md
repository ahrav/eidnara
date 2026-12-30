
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
| task-interval | calls 1+0p, tools 0, in 3063, out 82, 9 ms, answer "UNSET" | calls 2+0p, tools 1, in 7026, out 237, 16 ms, answer "4417" | calls 1+1p, tools 0, in 9099, out 82, 49 ms, answer "4417" | calls 1+0p, tools 0, in 8172, out 82, 37 ms, answer "UNSET" | differs |
| task-callsign | calls 1+0p, tools 0, in 3157, out 82, 6 ms, answer "UNSET" | calls 2+0p, tools 1, in 7537, out 239, 11 ms, answer "amber-kestrel-63" | calls 1+1p, tools 0, in 9198, out 87, 55 ms, answer "amber-kestrel-63" | calls 1+0p, tools 0, in 8272, out 82, 32 ms, answer "UNSET" | differs |
| task-cooldown | calls 1+0p, tools 0, in 3252, out 82, 5 ms, answer "UNSET" | calls 2+0p, tools 1, in 8112, out 234, 14 ms, answer "27184" | calls 1+1p, tools 0, in 9303, out 82, 60 ms, answer "27184" | calls 1+0p, tools 0, in 8372, out 82, 33 ms, answer "UNSET" | differs |
| task-pilot | calls 1+0p, tools 0, in 3349, out 82, 5 ms, answer "UNSET" | calls 2+0p, tools 1, in 8751, out 240, 11 ms, answer "slate-otter-21" | calls 1+1p, tools 0, in 9405, out 86, 71 ms, answer "slate-otter-21" | calls 1+0p, tools 0, in 8475, out 82, 29 ms, answer "UNSET" | differs |
| task-anchor | calls 1+0p, tools 0, in 3445, out 82, 76 ms, answer "UNSET" | calls 2+0p, tools 1, in 9292, out 235, 10 ms, answer "UNSET" | calls 1+1p, tools 0, in 9511, out 82, 52 ms, answer "UNSET" | calls 1+0p, tools 0, in 8577, out 82, 29 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 3541, out 82, 9 ms, answer "60733" | calls 2+0p, tools 1, in 9753, out 235, 11 ms, answer "60733" | calls 1+1p, tools 0, in 9613, out 82, 49 ms, answer "60733" | calls 1+0p, tools 0, in 8679, out 82, 30 ms, answer "60733" | differs |

**The clock**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| arm started (UTC) | 05:50:45.047 | 05:50:46.610 | 05:50:48.243 | 05:51:06.233 | differs |
| arm ended (UTC) | 05:50:46.610 | 05:50:48.243 | 05:51:06.232 | 05:51:16.473 | differs |
| arm lasted (s) | 1.6 | 1.6 | 18.0 | 10.2 | differs |
| driver's TZ at the arm's start | unset | unset | unset | unset | = |
| date lines in the agent's requests | none | none | none | none | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 7, 201 | 11, 204 | 826, 1057 | 293, 538 | differs |
| time from a session's last turn to the next session's first (ms) | 478 | 534 | 1583 | 1055 | differs |
| span of the last session, first turn to last task (ms) | 315 | 273 | 6047 | 2283 | differs |

**The requests at the arm's gateways, by gateway and caller**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| main/main: requests, bytes | 20, 150004 | 26, 235756 | 20, 415719 | 20, 395646 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | 938fcbe05d | 54047a8fb8 | 7a0dc477bf | 8ac5c35b4b | differs |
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
| date_utc | 2026-12-30T05:50:45Z | 2026-12-30T05:50:47Z | 2026-12-30T05:50:50Z | 2026-12-30T05:51:08Z | differs |
| date_local | 2026-12-30T05:50:45+0000 | 2026-12-30T05:50:47+0000 | 2026-12-30T05:50:50+0000 | 2026-12-30T05:51:08+0000 | differs |
| env EIDNARA_LOG_PATH | #81dc49e392af7aba | #626830391aa59660 | #91f7e7bf22bfbfb1 | #4a61364268a29c72 | differs |
| env HOME | #3667049beed5160a | #056aac504ec6d9fb | #db2c814098f1bd68 | #5dfefe1304942986 | differs |
| env PATH | #e6b98c0900fb1f18 | #ce91968db96f51df | #056b00ab4ba4c1f6 | #457d10f4d0fc750f | differs |
| env PI_CODING_AGENT_DIR | #5cad7d6022b83e47 | #d65d073208625198 | #d0a8192a2068a2f9 | #b99f964ca97699ee | differs |
| env PI_SESSION_FILE | #18d77cb96767881e | #c6cb52ea9525ec0f | #0b75fc2150a669cc | #ed1362d1b8da19de | differs |
| env PI_SESSION_ID | #069b4d049bdca97a | #a4ccb05d5526400b | #11bbf06bfc62135b | #95021dcf5254be9e | differs |
| env PWD | #30fc3bb823ec8242 | #47b470f1343d585b | #41cd12b80b4d0a98 | #abc2269c62d8e5ce | differs |
| env TMPDIR | #1e041b4df437cb25 | #6dcf044b2be7a109 | #e1398c502ba163af | #1f2223243a97d579 | differs |
| env XDG_CACHE_HOME | #a108f632cd5a2170 | #49545471e59bd624 | #edf22adc1baf9a72 | #b55d817eda1c65df | differs |
| env XDG_CONFIG_HOME | #5932ccb8539a7574 | #7803400bcdb688f9 | #0b1d992954c8847b | #f70afae4e130e197 | differs |
| env XDG_DATA_HOME | #9380cf6c6f3949b4 | #d59e2c84e6dff2c8 | #71296f3c51fdfe82 | #51e4acb59f561806 | differs |

65 of 78 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T05:50:46Z | 2026-12-30T05:50:47Z | 2026-12-30T05:50:58Z | 2026-12-30T05:51:12Z | differs |
| date_local | 2026-12-30T05:50:46+0000 | 2026-12-30T05:50:47+0000 | 2026-12-30T05:50:58+0000 | 2026-12-30T05:51:12+0000 | differs |
| env EIDNARA_LOG_PATH | #81dc49e392af7aba | #626830391aa59660 | #91f7e7bf22bfbfb1 | #4a61364268a29c72 | differs |
| env HOME | #3667049beed5160a | #056aac504ec6d9fb | #db2c814098f1bd68 | #5dfefe1304942986 | differs |
| env PATH | #e6b98c0900fb1f18 | #ce91968db96f51df | #056b00ab4ba4c1f6 | #457d10f4d0fc750f | differs |
| env PI_CODING_AGENT_DIR | #5cad7d6022b83e47 | #d65d073208625198 | #d0a8192a2068a2f9 | #b99f964ca97699ee | differs |
| env PI_SESSION_FILE | #4322bd111152d50d | #eee78ced29f72f1f | #5a93b65f18634c5c | #5ba6840325267491 | differs |
| env PI_SESSION_ID | #cc2382c6f18b6f49 | #7004a0d6d7201cc9 | #21278c9ebefff026 | #ae46f60ecec1c2e8 | differs |
| env PWD | #30fc3bb823ec8242 | #47b470f1343d585b | #41cd12b80b4d0a98 | #abc2269c62d8e5ce | differs |
| env TMPDIR | #1e041b4df437cb25 | #6dcf044b2be7a109 | #e1398c502ba163af | #1f2223243a97d579 | differs |
| env XDG_CACHE_HOME | #a108f632cd5a2170 | #49545471e59bd624 | #edf22adc1baf9a72 | #b55d817eda1c65df | differs |
| env XDG_CONFIG_HOME | #5932ccb8539a7574 | #7803400bcdb688f9 | #0b1d992954c8847b | #f70afae4e130e197 | differs |
| env XDG_DATA_HOME | #9380cf6c6f3949b4 | #d59e2c84e6dff2c8 | #71296f3c51fdfe82 | #51e4acb59f561806 | differs |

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
| head run (without work_turns) | {"sandbox":"off"} | {"sandbox":"off"} | {"sandbox":"off","search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":9}} | {"sandbox":"off","search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":0}} | differs |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 3063, out 82, 8 ms, answer "UNSET" | calls 2+0p, tools 1, in 7085, out 237, 16 ms, answer "4417" | calls 1+1p, tools 0, in 9210, out 82, 50 ms, answer "4417" | calls 1+0p, tools 0, in 8172, out 82, 32 ms, answer "UNSET" | differs |
| task-callsign | calls 1+0p, tools 0, in 3157, out 82, 6 ms, answer "UNSET" | calls 2+0p, tools 1, in 7655, out 239, 11 ms, answer "amber-kestrel-63" | calls 1+1p, tools 0, in 9309, out 87, 61 ms, answer "amber-kestrel-63" | calls 1+0p, tools 0, in 8272, out 82, 32 ms, answer "UNSET" | differs |
| task-cooldown | calls 1+0p, tools 0, in 3252, out 82, 5 ms, answer "UNSET" | calls 2+0p, tools 1, in 8231, out 234, 15 ms, answer "27184" | calls 1+1p, tools 0, in 9414, out 82, 57 ms, answer "27184" | calls 1+0p, tools 0, in 8372, out 82, 32 ms, answer "UNSET" | differs |
| task-pilot | calls 1+0p, tools 0, in 3349, out 82, 5 ms, answer "UNSET" | calls 2+0p, tools 1, in 8869, out 240, 11 ms, answer "slate-otter-21" | calls 1+1p, tools 0, in 9517, out 86, 49 ms, answer "slate-otter-21" | calls 1+0p, tools 0, in 8475, out 82, 30 ms, answer "UNSET" | differs |
| task-anchor | calls 1+0p, tools 0, in 3445, out 82, 4 ms, answer "UNSET" | calls 2+0p, tools 1, in 9410, out 235, 10 ms, answer "UNSET" | calls 1+1p, tools 0, in 9623, out 82, 53 ms, answer "UNSET" | calls 1+0p, tools 0, in 8577, out 82, 29 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 3541, out 82, 8 ms, answer "60733" | calls 2+0p, tools 1, in 9873, out 235, 10 ms, answer "60733" | calls 1+1p, tools 0, in 9725, out 82, 49 ms, answer "60733" | calls 1+0p, tools 0, in 8679, out 82, 30 ms, answer "60733" | differs |

**The clock**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| arm started (UTC) | 05:51:16.474 | 05:51:18.971 | 05:51:21.736 | 05:51:46.111 | differs |
| arm ended (UTC) | 05:51:18.970 | 05:51:21.735 | 05:51:46.110 | 05:51:59.145 | differs |
| arm lasted (s) | 2.5 | 2.8 | 24.4 | 13.0 | differs |
| driver's TZ at the arm's start | unset | unset | unset | unset | = |
| date lines in the agent's requests | none | none | none | none | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 6, 200 | 11, 203 | 829, 1056 | 295, 512 | differs |
| time from a session's last turn to the next session's first (ms) | 479, 485, 487 | 531, 538, 541 | 1598, 1586, 1619 | 1057, 1061, 1081 | differs |
| span of the last session, first turn to last task (ms) | 237 | 273 | 6041 | 2274 | differs |

**The requests at the arm's gateways, by gateway and caller**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| main/main: requests, bytes | 27, 192899 | 33, 286415 | 27, 572351 | 27, 524244 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | aaf7f2bf27 | 1195b19a55 | a345b7fd94 | 1a63f6b044 | differs |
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
| date_utc | 2026-12-30T05:51:17Z | 2026-12-30T05:51:20Z | 2026-12-30T05:51:26Z | 2026-12-30T05:51:49Z | differs |
| date_local | 2026-12-30T05:51:17+0000 | 2026-12-30T05:51:20+0000 | 2026-12-30T05:51:26+0000 | 2026-12-30T05:51:49+0000 | differs |
| env EIDNARA_LOG_PATH | #52c2b2c7bcf76b9f | #7bb885a9bf1ccc7e | #e2275e9991ab3271 | #c03794da2561340d | differs |
| env HOME | #ea3a30738e184b4a | #2f80c77722169962 | #12c9c822f155d5bd | #97a0f014076f6961 | differs |
| env PATH | #db32dd0400b2c484 | #9229c4e36f3921cf | #018b089e78cd84a2 | #992fa5c0fee77114 | differs |
| env PI_CODING_AGENT_DIR | #e673f92221370112 | #453b848a9c35a8e5 | #d2acac52beca9514 | #80391974f50c4304 | differs |
| env PI_SESSION_FILE | #bc88b6846412095c | #4a8b0110c7632ba4 | #46d52a97de181fdc | #4de28180b029bb06 | differs |
| env PI_SESSION_ID | #9584da6ea83dc946 | #ab9af19f993e3c1b | #fecfea257d170ccc | #7be73712574a8161 | differs |
| env PWD | #ffd1caff7896bc74 | #fe7b91c8f5d45d05 | #d0abaeb97a575902 | #d0d5e3459aa7b75e | differs |
| env TMPDIR | #3609bfbd429c6c17 | #50d4c3e71eb1d407 | #b43bc5c240dad839 | #075bba055a19d6e4 | differs |
| env XDG_CACHE_HOME | #35ef888e8301648b | #f2dbd0619eacf3dc | #6df525dce71160e6 | #99924be3a5e5cb95 | differs |
| env XDG_CONFIG_HOME | #df2d3ae7ea620fe9 | #9c427cf849d31277 | #f8e1309130b3a8d5 | #b45633e0121e6b90 | differs |
| env XDG_DATA_HOME | #ec3111506745a136 | #a6a38d13099c8838 | #acb73e2e3c5e4af7 | #1eaaac444939c11c | differs |

65 of 78 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T05:51:18Z | 2026-12-30T05:51:21Z | 2026-12-30T05:51:37Z | 2026-12-30T05:51:54Z | differs |
| date_local | 2026-12-30T05:51:18+0000 | 2026-12-30T05:51:21+0000 | 2026-12-30T05:51:37+0000 | 2026-12-30T05:51:54+0000 | differs |
| env EIDNARA_LOG_PATH | #52c2b2c7bcf76b9f | #7bb885a9bf1ccc7e | #e2275e9991ab3271 | #c03794da2561340d | differs |
| env HOME | #ea3a30738e184b4a | #2f80c77722169962 | #12c9c822f155d5bd | #97a0f014076f6961 | differs |
| env PATH | #db32dd0400b2c484 | #9229c4e36f3921cf | #018b089e78cd84a2 | #992fa5c0fee77114 | differs |
| env PI_CODING_AGENT_DIR | #e673f92221370112 | #453b848a9c35a8e5 | #d2acac52beca9514 | #80391974f50c4304 | differs |
| env PI_SESSION_FILE | #5935dc5f2d567a52 | #940487c66073c4aa | #76df14f04c49f712 | #1505f5c5c3a6770b | differs |
| env PI_SESSION_ID | #94260567390dd40a | #5a8b5ca06649075b | #f1decbcdc913c2eb | #00f6b463081044a0 | differs |
| env PWD | #ffd1caff7896bc74 | #fe7b91c8f5d45d05 | #d0abaeb97a575902 | #d0d5e3459aa7b75e | differs |
| env TMPDIR | #3609bfbd429c6c17 | #50d4c3e71eb1d407 | #b43bc5c240dad839 | #075bba055a19d6e4 | differs |
| env XDG_CACHE_HOME | #35ef888e8301648b | #f2dbd0619eacf3dc | #6df525dce71160e6 | #99924be3a5e5cb95 | differs |
| env XDG_CONFIG_HOME | #df2d3ae7ea620fe9 | #9c427cf849d31277 | #f8e1309130b3a8d5 | #b45633e0121e6b90 | differs |
| env XDG_DATA_HOME | #ec3111506745a136 | #a6a38d13099c8838 | #acb73e2e3c5e4af7 | #1eaaac444939c11c | differs |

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
