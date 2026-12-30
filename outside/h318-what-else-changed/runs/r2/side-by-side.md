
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
| task-interval | calls 1+0p, tools 0, in 14088, out 82, 819 ms, answer "UNSET" | calls 2+0p, tools 1, in 29106, out 234, 1351 ms, answer "4417" | calls 1+1p, tools 0, in 22714, out 82, 261 ms, answer "4417" | calls 1+0p, tools 0, in 22223, out 82, 315 ms, answer "UNSET" | differs |
| task-callsign | calls 1+0p, tools 0, in 14183, out 82, 731 ms, answer "UNSET" | calls 2+0p, tools 1, in 29597, out 236, 1209 ms, answer "amber-kestrel-63" | calls 1+1p, tools 0, in 22813, out 87, 259 ms, answer "amber-kestrel-63" | calls 1+0p, tools 0, in 22322, out 82, 255 ms, answer "UNSET" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14277, out 82, 653 ms, answer "UNSET" | calls 2+0p, tools 1, in 30151, out 231, 1190 ms, answer "27184" | calls 1+1p, tools 0, in 22918, out 82, 263 ms, answer "27184" | calls 1+0p, tools 0, in 22422, out 82, 241 ms, answer "UNSET" | differs |
| task-pilot | calls 1+0p, tools 0, in 14374, out 82, 627 ms, answer "UNSET" | calls 2+0p, tools 1, in 30768, out 238, 711 ms, answer "slate-otter-21" | calls 1+1p, tools 0, in 23021, out 86, 262 ms, answer "slate-otter-21" | calls 1+0p, tools 0, in 22525, out 82, 256 ms, answer "UNSET" | differs |
| task-anchor | calls 1+0p, tools 0, in 14470, out 82, 650 ms, answer "UNSET" | calls 2+0p, tools 1, in 31288, out 233, 700 ms, answer "UNSET" | calls 1+1p, tools 0, in 23127, out 82, 260 ms, answer "UNSET" | calls 1+0p, tools 0, in 22627, out 82, 254 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14567, out 82, 602 ms, answer "60733" | calls 2+0p, tools 1, in 31730, out 233, 678 ms, answer "60733" | calls 1+1p, tools 0, in 23229, out 82, 250 ms, answer "60733" | calls 1+0p, tools 0, in 22729, out 82, 258 ms, answer "60733" | differs |

**The clock**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| arm started (UTC) | 05:19:18.488 | 05:20:01.904 | 05:20:51.270 | 05:21:44.564 | differs |
| arm ended (UTC) | 05:20:01.806 | 05:20:51.171 | 05:21:43.166 | 05:22:24.324 | differs |
| arm lasted (s) | 43.3 | 49.3 | 51.9 | 39.8 | differs |
| driver's TZ at the arm's start | unset | unset | unset | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 634, 3164 | 753, 5778 | 1111, 3430 | 571, 1837 | differs |
| time from a session's last turn to the next session's first (ms) | 14080 | 17313 | 6819 | 3749 | differs |
| span of the last session, first turn to last task (ms) | 7417 | 11452 | 9100 | 5207 | differs |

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
| main/main: system as sent (distinct digests) | b03a07c348 | ea04373364 | 6fc6ec1306 | ce932cf17c | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | eeaf8988b9 | aa65a64048 | aa65a64048 | differs |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,glob,grep,keyed_lookup,keyed_search,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | differs |
| main/memory_capture: requests, bytes | (absent) | (absent) | 18, 229947 | (absent) | differs |
| main/memory_capture: inferenceConfig | (absent) | (absent) | {"maxTokens":4096} | (absent) | differs |
| main/memory_capture: additionalModelRequestFields, other members | (absent) | (absent) | [null,[]] | (absent) | differs |
| main/memory_capture: path | (absent) | (absent) | /model/invented.scripted-model-h318/converse-stream | (absent) | differs |
| main/memory_capture: system as sent (distinct digests) | (absent) | (absent) | b242e9d7eb 15dd248502 | (absent) | differs |
| main/memory_capture: system without the arm's path, the port and the date | (absent) | (absent) | d388289e2e c64ec209ff | (absent) | differs |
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
| git: processes seen | 1 | 6 | 1 | 1 | differs |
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
| date_utc | 2026-12-30T05:19:24Z | 2026-12-30T05:20:05Z | 2026-12-30T05:21:13Z | 2026-12-30T05:22:07Z | differs |
| date_local | 2026-12-30T05:19:24+0000 | 2026-12-30T05:20:05+0000 | 2026-12-30T05:21:13+0000 | 2026-12-30T05:22:07+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #ead0530a6a65de9c | #d30f907b3821b370 | #4f779cd28b42050c | #6a35ac59850f1c57 | differs |
| env HOME | #6b7d21614ac63398 | #9aa7fcf7e003da77 | #1646542d5526a983 | #4658d10dbf8c7868 | differs |
| env OPENCODE_CONFIG_DIR | #44734509359c772f | #798c099b237dce55 | #ca3990da23858963 | #99a974cd23a363ff | differs |
| env OPENCODE_PID | #6ddc8ea529c08665 | #b434aab74f54b5ca | #0edfe86eace63e9b | #37f10a07adf8e85b | differs |
| env PATH | #dd84e6074da39df7 | #dd84e6074da39df7 | #909eaba6e602ed91 | #909eaba6e602ed91 | differs |
| env PWD | #17895ef5a0e5b0cf | #03f0abbbadbcb520 | #143825bc99486361 | #507f4dd3e7af746a | differs |
| env XDG_CACHE_HOME | #7144f42e432ef5fb | #3ef84b192932c82c | #c4a2c36e60590dc9 | #cd6f4de8b4877448 | differs |
| env XDG_CONFIG_HOME | #44734509359c772f | #798c099b237dce55 | #ca3990da23858963 | #99a974cd23a363ff | differs |
| env XDG_DATA_HOME | #76af1129b1423e9c | #ee431f6460858000 | #7c22efb52fa5c816 | #63314e7f1766e1be | differs |
| env XDG_STATE_HOME | #204f6b92b9141fba | #e3694a55386b02f0 | #41e3b3387e6f7d96 | #e746af6c177e5c1b | differs |

67 of 81 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T05:19:44Z | 2026-12-30T05:20:29Z | 2026-12-30T05:21:31Z | 2026-12-30T05:22:17Z | differs |
| date_local | 2026-12-30T05:19:44+0000 | 2026-12-30T05:20:29+0000 | 2026-12-30T05:21:31+0000 | 2026-12-30T05:22:17+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #ead0530a6a65de9c | #d30f907b3821b370 | #4f779cd28b42050c | #6a35ac59850f1c57 | differs |
| env HOME | #6b7d21614ac63398 | #9aa7fcf7e003da77 | #1646542d5526a983 | #4658d10dbf8c7868 | differs |
| env OPENCODE_CONFIG_DIR | #44734509359c772f | #798c099b237dce55 | #ca3990da23858963 | #99a974cd23a363ff | differs |
| env OPENCODE_PID | #b73a92335db3f06a | #874ca0eb8b50b5d8 | #851d27d4d9457eb1 | #6028c421b66a0f09 | differs |
| env PATH | #dd84e6074da39df7 | #dd84e6074da39df7 | #909eaba6e602ed91 | #909eaba6e602ed91 | differs |
| env PWD | #17895ef5a0e5b0cf | #03f0abbbadbcb520 | #143825bc99486361 | #507f4dd3e7af746a | differs |
| env XDG_CACHE_HOME | #7144f42e432ef5fb | #3ef84b192932c82c | #c4a2c36e60590dc9 | #cd6f4de8b4877448 | differs |
| env XDG_CONFIG_HOME | #44734509359c772f | #798c099b237dce55 | #ca3990da23858963 | #99a974cd23a363ff | differs |
| env XDG_DATA_HOME | #76af1129b1423e9c | #ee431f6460858000 | #7c22efb52fa5c816 | #63314e7f1766e1be | differs |
| env XDG_STATE_HOME | #204f6b92b9141fba | #e3694a55386b02f0 | #41e3b3387e6f7d96 | #e746af6c177e5c1b | differs |
| env npm_config_user_agent | #0272ed8fb2614490 | #0272ed8fb2614490 | (absent) | (absent) | differs |

66 of 81 rows are equal in every arm and are left out.

**The directories**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin work | home keyed sbin work | eidnara.log home runtime sbin work | eidnara.log home runtime sbin work | differs |
| arm's root at its end: entries | 481 | 487 | 8461 | 8394 | differs |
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
| task-interval | calls 1+0p, tools 0, in 14087, out 82, 209 ms, answer "UNSET" | calls 2+0p, tools 1, in 29163, out 234, 421 ms, answer "4417" | calls 1+1p, tools 0, in 22768, out 82, 249 ms, answer "4417" | calls 1+0p, tools 0, in 22222, out 82, 243 ms, answer "UNSET" | differs |
| task-callsign | calls 1+0p, tools 0, in 14182, out 82, 209 ms, answer "UNSET" | calls 2+0p, tools 1, in 29713, out 236, 472 ms, answer "amber-kestrel-63" | calls 1+1p, tools 0, in 22867, out 87, 255 ms, answer "amber-kestrel-63" | calls 1+0p, tools 0, in 22321, out 82, 271 ms, answer "UNSET" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14276, out 82, 209 ms, answer "UNSET" | calls 2+0p, tools 1, in 30267, out 231, 477 ms, answer "27184" | calls 1+1p, tools 0, in 22971, out 82, 246 ms, answer "27184" | calls 1+0p, tools 0, in 22421, out 82, 252 ms, answer "UNSET" | differs |
| task-pilot | calls 1+0p, tools 0, in 14373, out 82, 209 ms, answer "UNSET" | calls 2+0p, tools 1, in 30885, out 238, 429 ms, answer "slate-otter-21" | calls 1+1p, tools 0, in 23074, out 86, 245 ms, answer "slate-otter-21" | calls 1+0p, tools 0, in 22524, out 82, 234 ms, answer "UNSET" | differs |
| task-anchor | calls 1+0p, tools 0, in 14470, out 82, 241 ms, answer "UNSET" | calls 2+0p, tools 1, in 31406, out 233, 411 ms, answer "UNSET" | calls 1+1p, tools 0, in 23180, out 82, 264 ms, answer "UNSET" | calls 1+0p, tools 0, in 22626, out 82, 249 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14566, out 82, 245 ms, answer "60733" | calls 2+0p, tools 1, in 31847, out 233, 428 ms, answer "60733" | calls 1+1p, tools 0, in 23282, out 82, 247 ms, answer "60733" | calls 1+0p, tools 0, in 22728, out 82, 255 ms, answer "60733" | differs |

**The clock**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| arm started (UTC) | 05:22:25.727 | 05:22:51.751 | 05:23:20.550 | 05:24:31.891 | differs |
| arm ended (UTC) | 05:22:51.733 | 05:23:20.522 | 05:24:30.473 | 05:25:26.851 | differs |
| arm lasted (s) | 26.0 | 28.8 | 69.9 | 55.0 | differs |
| driver's TZ at the arm's start | unset | unset | unset | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 216, 1341 | 414, 1414 | 1095, 3641 | 550, 1743 | differs |
| time from a session's last turn to the next session's first (ms) | 5239, 3035, 5361 | 3358, 5400, 5660 | 6822, 6768, 6598 | 5966, 5814, 6027 | differs |
| span of the last session, first turn to last task (ms) | 2620 | 3857 | 10244 | 5088 | differs |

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
| main/main: system as sent (distinct digests) | a824fa56e5 | 9dcb782ec9 | 0908d17841 | ec7dc1c110 | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | eeaf8988b9 | aa65a64048 | aa65a64048 | differs |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,glob,grep,keyed_lookup,keyed_search,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | differs |
| main/memory_capture: requests, bytes | (absent) | (absent) | 23, 295706 | (absent) | differs |
| main/memory_capture: inferenceConfig | (absent) | (absent) | {"maxTokens":4096} | (absent) | differs |
| main/memory_capture: additionalModelRequestFields, other members | (absent) | (absent) | [null,[]] | (absent) | differs |
| main/memory_capture: path | (absent) | (absent) | /model/invented.scripted-model-h318/converse-stream | (absent) | differs |
| main/memory_capture: system as sent (distinct digests) | (absent) | (absent) | a90832cf45 d3bef6afd8 74d20689d5 a8c5d19f02 | (absent) | differs |
| main/memory_capture: system without the arm's path, the port and the date | (absent) | (absent) | 3fcc8c5ba3 3b60ce0c1c 8aeb6285da dfaec9ccab | (absent) | differs |
| main/memory_capture: tools | (absent) | (absent) | none | (absent) | differs |

**The processes below the driver while the arm lived**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| opencode.exe serve: processes seen | 4 | 4 | 4 | 4 | = |
| opencode.exe serve: exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | = |
| opencode.exe serve: cwd | <ARM>/work | <ARM>/work | <ARM>/work | <ARM>/work | = |
| opencode.exe serve: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| opencode.exe serve: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| unread: ENOENT: processes seen | 1 | (absent) | 2 | (absent) | differs |
| unread: ENOENT: exe | unread: ENOENT | (absent) | unread: ENOENT | (absent) | differs |
| unread: ENOENT: cwd | unread: ENOENT | (absent) | unread: ENOENT | (absent) | differs |
| unread: ENOENT: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | differs |
| unread: ENOENT: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | (absent) | undefined; undefined / 65535/65535; unlimited/unlimited | (absent) | differs |
| git: processes seen | 1 | 5 | 5 | 1 | differs |
| git: exe | /usr/bin/git | /usr/bin/git | /usr/bin/git | /usr/bin/git | = |
| git: cwd | <ARM>/work | <ARM>/work | <ARM>/work | <ARM>/work | = |
| git: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| git: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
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
| sha256sum: processes seen | (absent) | (absent) | 1 | (absent) | differs |
| sha256sum: exe | (absent) | (absent) | /usr/bin/sha256sum | (absent) | differs |
| sha256sum: cwd | (absent) | (absent) | <ARM>/work | (absent) | differs |
| sha256sum: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | differs |
| sha256sum: open files, processes (soft/hard) | (absent) | (absent) | 65535/65535; unlimited/unlimited | (absent) | differs |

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
| date_utc | 2026-12-30T05:22:36Z | 2026-12-30T05:23:01Z | 2026-12-30T05:23:52Z | 2026-12-30T05:25:01Z | differs |
| date_local | 2026-12-30T05:22:36+0000 | 2026-12-30T05:23:01+0000 | 2026-12-30T05:23:52+0000 | 2026-12-30T05:25:01+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #5c3377f603de5b4f | #143a8c7fa23c7bab | #94b8b0383afa765b | #89179b8ebd82015d | differs |
| env HOME | #ee0c26d8b59235fa | #e9a0b219ff369519 | #d6f410266b8d062f | #3c8aa18c2c9a659d | differs |
| env OPENCODE_CONFIG_DIR | #e39cfbc2e9b1b0dc | #69568ce60da726e9 | #1586a2937b280e3a | #415c470784aa9d5f | differs |
| env OPENCODE_PID | #94707dccb7606030 | #f0e9868ed85ec06d | #ce976100a69629ab | #ffbb1bd0ce5499d3 | differs |
| env PATH | #dd84e6074da39df7 | #dd84e6074da39df7 | #909eaba6e602ed91 | #909eaba6e602ed91 | differs |
| env PWD | #a2cb58d9461df8d9 | #0cdcc976e9d0e0e6 | #a3272f1ac6380db5 | #4513c62edb62506d | differs |
| env XDG_CACHE_HOME | #64a95ed5173a50fa | #589df3c34cacf540 | #113246d3228fcb6a | #5fc6374904ed87a3 | differs |
| env XDG_CONFIG_HOME | #e39cfbc2e9b1b0dc | #69568ce60da726e9 | #1586a2937b280e3a | #415c470784aa9d5f | differs |
| env XDG_DATA_HOME | #02a9854f948bd7d1 | #e0efe7b57eeda204 | #49c5e45f887e7db5 | #93fc28819ef71a72 | differs |
| env XDG_STATE_HOME | #ffcf03907faf778b | #48a5b9cff3888e05 | #9bc4a304c24dd95d | #4dfbf443704731f0 | differs |

66 of 80 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T05:22:48Z | 2026-12-30T05:23:16Z | 2026-12-30T05:24:18Z | 2026-12-30T05:25:20Z | differs |
| date_local | 2026-12-30T05:22:48+0000 | 2026-12-30T05:23:16+0000 | 2026-12-30T05:24:18+0000 | 2026-12-30T05:25:20+0000 | differs |
| path | /usr/local/bin:/usr/bin:/bin | /usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | /opt/node/node-v24.24.0-linux-x64/bin:/usr/local/bin:/usr/bin:/bin | differs |
| node | /usr/bin/node v26.15.1 | /usr/bin/node v26.15.1 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | /opt/node/node-v24.24.0-linux-x64/bin/node v24.24.0 | differs |
| env EIDNARA_LOG_PATH | #5c3377f603de5b4f | #143a8c7fa23c7bab | #94b8b0383afa765b | #89179b8ebd82015d | differs |
| env HOME | #ee0c26d8b59235fa | #e9a0b219ff369519 | #d6f410266b8d062f | #3c8aa18c2c9a659d | differs |
| env OPENCODE_CONFIG_DIR | #e39cfbc2e9b1b0dc | #69568ce60da726e9 | #1586a2937b280e3a | #415c470784aa9d5f | differs |
| env OPENCODE_PID | #5b6dd4a875737eb0 | #86acb4d26d3c1208 | #53125c014500feaa | #4f22f9cc63980184 | differs |
| env PATH | #dd84e6074da39df7 | #dd84e6074da39df7 | #909eaba6e602ed91 | #909eaba6e602ed91 | differs |
| env PWD | #a2cb58d9461df8d9 | #0cdcc976e9d0e0e6 | #a3272f1ac6380db5 | #4513c62edb62506d | differs |
| env XDG_CACHE_HOME | #64a95ed5173a50fa | #589df3c34cacf540 | #113246d3228fcb6a | #5fc6374904ed87a3 | differs |
| env XDG_CONFIG_HOME | #e39cfbc2e9b1b0dc | #69568ce60da726e9 | #1586a2937b280e3a | #415c470784aa9d5f | differs |
| env XDG_DATA_HOME | #02a9854f948bd7d1 | #e0efe7b57eeda204 | #49c5e45f887e7db5 | #93fc28819ef71a72 | differs |
| env XDG_STATE_HOME | #ffcf03907faf778b | #48a5b9cff3888e05 | #9bc4a304c24dd95d | #4dfbf443704731f0 | differs |

66 of 80 rows are equal in every arm and are left out.

**The directories**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin work | home keyed sbin work | eidnara.log home runtime sbin work | eidnara.log home runtime sbin work | differs |
| arm's root at its end: entries | 67 | 112 | 8527 | 8394 | differs |
| home at its end, two levels |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ | = |
