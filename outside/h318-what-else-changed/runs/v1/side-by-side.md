
## h318-invented-opencode-fresh


**The records' heads**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| head fixed.time.digest | a18887c8ac | a18887c8ac | a18887c8ac | a18887c8ac | = |
| head fixed.permissions.digest | 1f7fa27cbc | 1f7fa27cbc | 1f7fa27cbc | 1f7fa27cbc | = |
| head fixed.evidence.digest | 3fafd156a4 | 3fafd156a4 | 3fafd156a4 | 3fafd156a4 | = |
| head fixed.model.digest | cc58b7d0cc | cc58b7d0cc | cc58b7d0cc | cc58b7d0cc | = |
| head fixed.budget | 6e3397834a | 6e3397834a | 6e3397834a | 6e3397834a | = |
| head run (without work_turns) | {"sandbox":"off","had":{"environment":"4348d118088cee8c65bcc32aaf29ba8680a232c7adb4817a6ce940f6a3f7fe19","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"}} | {"sandbox":"off","had":{"environment":"4348d118088cee8c65bcc32aaf29ba8680a232c7adb4817a6ce940f6a3f7fe19","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"}} | {"sandbox":"off","had":{"environment":"4348d118088cee8c65bcc32aaf29ba8680a232c7adb4817a6ce940f6a3f7fe19","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"},"search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":8}} | {"sandbox":"off","had":{"environment":"4348d118088cee8c65bcc32aaf29ba8680a232c7adb4817a6ce940f6a3f7fe19","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"},"search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":0}} | differs |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 14101, out 82, 207 ms, answer "UNSET" | calls 2+0p, tools 1, in 29131, out 234, 407 ms, answer "4417" | calls 1+1p, tools 0, in 22725, out 82, 302 ms, answer "4417" | calls 1+0p, tools 0, in 22230, out 82, 270 ms, answer "UNSET" | differs |
| task-callsign | calls 1+0p, tools 0, in 14196, out 82, 202 ms, answer "UNSET" | calls 2+0p, tools 1, in 29621, out 236, 415 ms, answer "amber-kestrel-63" | calls 1+1p, tools 0, in 22824, out 87, 243 ms, answer "amber-kestrel-63" | calls 1+0p, tools 0, in 22330, out 82, 288 ms, answer "UNSET" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14290, out 82, 200 ms, answer "UNSET" | calls 2+0p, tools 1, in 30175, out 231, 468 ms, answer "27184" | calls 1+1p, tools 0, in 22929, out 82, 247 ms, answer "27184" | calls 1+0p, tools 0, in 22430, out 82, 234 ms, answer "UNSET" | differs |
| task-pilot | calls 1+0p, tools 0, in 14388, out 82, 219 ms, answer "UNSET" | calls 2+0p, tools 1, in 30794, out 238, 428 ms, answer "slate-otter-21" | calls 1+1p, tools 0, in 23032, out 86, 243 ms, answer "slate-otter-21" | calls 1+0p, tools 0, in 22533, out 82, 230 ms, answer "UNSET" | differs |
| task-anchor | calls 1+0p, tools 0, in 14484, out 82, 232 ms, answer "UNSET" | calls 2+0p, tools 1, in 31314, out 233, 410 ms, answer "UNSET" | calls 1+1p, tools 0, in 23138, out 82, 259 ms, answer "UNSET" | calls 1+0p, tools 0, in 22635, out 82, 247 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14580, out 82, 196 ms, answer "60733" | calls 2+0p, tools 1, in 31755, out 233, 397 ms, answer "60733" | calls 1+1p, tools 0, in 23240, out 82, 258 ms, answer "60733" | calls 1+0p, tools 0, in 22737, out 82, 228 ms, answer "60733" | differs |

**The clock**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| arm started (UTC) | 07:27:32.665 | 07:27:44.808 | 07:27:58.758 | 07:28:38.916 | differs |
| arm ended (UTC) | 07:27:44.791 | 07:27:58.742 | 07:28:38.876 | 07:29:09.514 | differs |
| arm lasted (s) | 12.1 | 13.9 | 40.1 | 30.6 | differs |
| driver's TZ at the arm's start | unset | unset | unset | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 216, 1242 | 402, 1296 | 1105, 3503 | 545, 1689 | differs |
| time from a session's last turn to the next session's first (ms) | 3209 | 3353 | 6897 | 5887 | differs |
| span of the last session, first turn to last task (ms) | 2523 | 3648 | 9020 | 5012 | differs |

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
| main/main: requests, bytes | 20, 681366 | 26, 926372 | 20, 1082677 | 20, 1071928 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | 39035fd702 | 33d4ef8c76 | 83cff16c14 | 149db1bb4f | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | eeaf8988b9 | aa65a64048 | aa65a64048 | differs |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,glob,grep,keyed_lookup,keyed_search,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | differs |
| main/memory_capture: requests, bytes | (absent) | (absent) | 18, 231171 | (absent) | differs |
| main/memory_capture: inferenceConfig | (absent) | (absent) | {"maxTokens":4096} | (absent) | differs |
| main/memory_capture: additionalModelRequestFields, other members | (absent) | (absent) | [null,[]] | (absent) | differs |
| main/memory_capture: path | (absent) | (absent) | /model/invented.scripted-model-h318/converse-stream | (absent) | differs |
| main/memory_capture: system as sent (distinct digests) | (absent) | (absent) | 08955a5199 2c048714f3 | (absent) | differs |
| main/memory_capture: system without the arm's path, the port and the date | (absent) | (absent) | 147aa7b71d 34a4bc6852 | (absent) | differs |
| main/memory_capture: tools | (absent) | (absent) | none | (absent) | differs |

**The processes below the driver while the arm lived**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| strace: processes seen | 1 | (absent) | (absent) | (absent) | differs |
| strace: exe | /usr/bin/strace | (absent) | (absent) | (absent) | differs |
| strace: cwd | /data/tsw/checkout | (absent) | (absent) | (absent) | differs |
| strace: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | (absent) | (absent) | differs |
| strace: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | (absent) | (absent) | (absent) | differs |
| opencode.exe serve: processes seen | 3 | 2 | 2 | 2 | differs |
| opencode.exe serve: exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | = |
| opencode.exe serve: cwd | <ARM>/work | <ARM>/work | <ARM>/work | <ARM>/work | = |
| opencode.exe serve: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| opencode.exe serve: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| git: processes seen | 2 | 4 | 1 | 1 | differs |
| git: exe | /usr/bin/git | /usr/bin/git | /usr/bin/git | /usr/bin/git | = |
| git: cwd | <ARM>/work | <ARM>/work | <ARM>/work | <ARM>/work | = |
| git: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| git: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| bun keyed-server.ts: processes seen | (absent) | 2 | (absent) | (absent) | differs |
| bun keyed-server.ts: exe | (absent) | /usr/bin/bun | (absent) | (absent) | differs |
| bun keyed-server.ts: cwd | (absent) | <ARM>/work | (absent) | (absent) | differs |
| bun keyed-server.ts: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | (absent) | differs |
| bun keyed-server.ts: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | (absent) | (absent) | differs |
| unread: ENOENT: processes seen | (absent) | 3 | 1 | (absent) | differs |
| unread: ENOENT: exe | (absent) | unread: ENOENT | unread: ENOENT | (absent) | differs |
| unread: ENOENT: cwd | (absent) | unread: ENOENT | unread: ENOENT | (absent) | differs |
| unread: ENOENT: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; ; 1; 0 | (absent) | differs |
| unread: ENOENT: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | (absent) | differs |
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
| direct_host_fixture: TMPDIR | (absent) | (absent) | /data/tsw/tmp/h318b.q8d0/tmp | /data/tsw/tmp/h318b.q8d0/tmp | differs |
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
| direct_host_fixture: PATH | (absent) | (absent) | /opt/node/line-24/bin:/home/tsw/.pi/agent/bin:/var/lib/tsw/reserved-bin:/usr/local/bin:/usr/bin:/bin:/home/tsw/.local/bin:/home/tsw/.cargo/bin | /opt/node/line-24/bin:/home/tsw/.pi/agent/bin:/var/lib/tsw/reserved-bin:/usr/local/bin:/usr/bin:/bin:/home/tsw/.local/bin:/home/tsw/.cargo/bin | differs |
| direct_host_fixture: PI_MODEL_FALLBACK_OWN | (absent) | (absent) | {"pid":2,"dir":"/home/tsw/.pi/agent","own":{"01a2c54c-8711-7156-8308-6b53959f14bd":"amazon-bedrock/global.anthropic.claude-fable-5-2"}} | {"pid":2,"dir":"/home/tsw/.pi/agent","own":{"01a2c54c-8711-7156-8308-6b53959f14bd":"amazon-bedrock/global.anthropic.claude-fable-5-2"}} | differs |
| direct_host_fixture: OLDPWD | (absent) | (absent) | /data/tsw/checkout | /data/tsw/checkout | differs |
| direct_host_fixture: TERM_PROGRAM | (absent) | (absent) | #adb519257aeb1f37 | #adb519257aeb1f37 | differs |
| direct_host_fixture: _ | (absent) | (absent) | #21cc473fde0050ab | #21cc473fde0050ab | differs |
| direct_host_fixture: NO_COLOR | (absent) | (absent) | 1 | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | (absent) | <ARM>/host-data/fixture-config | <ARM>/host-data/fixture-config | differs |

59 of 112 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T07:27:36Z | 2026-12-30T07:27:48Z | 2026-12-30T07:28:09Z | 2026-12-30T07:28:49Z | differs |
| date_local | 2026-12-30T07:27:36+0000 | 2026-12-30T07:27:48+0000 | 2026-12-30T07:28:09+0000 | 2026-12-30T07:28:49+0000 | differs |
| env EIDNARA_LOG_PATH | #743c1a7a717f2a41 | #112cd75c61a07647 | #f03f2822c1615572 | #2a430e2c82370769 | differs |
| env HOME | #347010e365daa2cc | #c71f59f9913b97bd | #045b6577fe30e6e6 | #ffaf5c381d039cd1 | differs |
| env OPENCODE_CONFIG_DIR | #877bfb37a7633dd7 | #18ed78057787b1e7 | #f1abdd97f9a91f85 | #55ef4d8b6a543200 | differs |
| env OPENCODE_PID | #ad36640f2ae7cd66 | #d969ee22355aa0bc | #594882782dea1c58 | #5d3e3fa8a781be6b | differs |
| env PWD | #c8133c97207594b7 | #e720e0fb2ba5755d | #e74c0c9dcee44799 | #7f6ff0ba82580857 | differs |
| env TMPDIR | #bc25a56e992cd4dd | #bda5086d8e4fd147 | #1f19883c8c404465 | #71d73b9861337a96 | differs |
| env XDG_CACHE_HOME | #626457d0ddc2ba89 | #33b9e51ec3303c73 | #fab30b9d85e3b011 | #746ee89e77e20d85 | differs |
| env XDG_CONFIG_HOME | #877bfb37a7633dd7 | #18ed78057787b1e7 | #f1abdd97f9a91f85 | #55ef4d8b6a543200 | differs |
| env XDG_DATA_HOME | #20089fa30d07ad33 | #cf66773b8377df1f | #cc77a35f301b696a | #8d6c9fb191a74503 | differs |
| env XDG_STATE_HOME | #3d22b67385e90894 | #5b7cc6b5ddf55948 | #4d0b7fcbf5f7ee35 | #268a3ca0a37f0f0c | differs |

70 of 82 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T07:27:42Z | 2026-12-30T07:27:54Z | 2026-12-30T07:28:27Z | 2026-12-30T07:29:01Z | differs |
| date_local | 2026-12-30T07:27:42+0000 | 2026-12-30T07:27:54+0000 | 2026-12-30T07:28:27+0000 | 2026-12-30T07:29:01+0000 | differs |
| env EIDNARA_LOG_PATH | #743c1a7a717f2a41 | #112cd75c61a07647 | #f03f2822c1615572 | #2a430e2c82370769 | differs |
| env HOME | #347010e365daa2cc | #c71f59f9913b97bd | #045b6577fe30e6e6 | #ffaf5c381d039cd1 | differs |
| env OPENCODE_CONFIG_DIR | #877bfb37a7633dd7 | #18ed78057787b1e7 | #f1abdd97f9a91f85 | #55ef4d8b6a543200 | differs |
| env OPENCODE_PID | #824f5efc897e8cd5 | #5e5e0a536775821a | #ae4536576f81d848 | #13ff250b82ec9172 | differs |
| env PWD | #c8133c97207594b7 | #e720e0fb2ba5755d | #e74c0c9dcee44799 | #7f6ff0ba82580857 | differs |
| env TMPDIR | #bc25a56e992cd4dd | #bda5086d8e4fd147 | #1f19883c8c404465 | #71d73b9861337a96 | differs |
| env XDG_CACHE_HOME | #626457d0ddc2ba89 | #33b9e51ec3303c73 | #fab30b9d85e3b011 | #746ee89e77e20d85 | differs |
| env XDG_CONFIG_HOME | #877bfb37a7633dd7 | #18ed78057787b1e7 | #f1abdd97f9a91f85 | #55ef4d8b6a543200 | differs |
| env XDG_DATA_HOME | #20089fa30d07ad33 | #cf66773b8377df1f | #cc77a35f301b696a | #8d6c9fb191a74503 | differs |
| env XDG_STATE_HOME | #3d22b67385e90894 | #5b7cc6b5ddf55948 | #4d0b7fcbf5f7ee35 | #268a3ca0a37f0f0c | differs |

70 of 82 rows are equal in every arm and are left out.

**The directories**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin tmp work | home keyed sbin tmp work | eidnara.log home runtime sbin tmp work | eidnara.log home runtime sbin tmp work | differs |
| arm's root at its end: entries | 60 | 63 | 220 | 131 | differs |
| home at its end, two levels |  cache/ config/ data/ state/ |  cache/ config/ data/ state/ |  cache/ config/ data/ state/ |  cache/ config/ data/ state/ | = |

## h318-invented-opencode-aged


**The records' heads**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| head fixed.time.digest | a18887c8ac | a18887c8ac | a18887c8ac | a18887c8ac | = |
| head fixed.permissions.digest | 1f7fa27cbc | 1f7fa27cbc | 1f7fa27cbc | 1f7fa27cbc | = |
| head fixed.evidence.digest | def36d2aa0 | def36d2aa0 | def36d2aa0 | def36d2aa0 | = |
| head fixed.model.digest | cc58b7d0cc | cc58b7d0cc | cc58b7d0cc | cc58b7d0cc | = |
| head fixed.budget | 6e3397834a | 6e3397834a | 6e3397834a | 6e3397834a | = |
| head run (without work_turns) | {"sandbox":"off","had":{"environment":"4348d118088cee8c65bcc32aaf29ba8680a232c7adb4817a6ce940f6a3f7fe19","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"}} | {"sandbox":"off","had":{"environment":"4348d118088cee8c65bcc32aaf29ba8680a232c7adb4817a6ce940f6a3f7fe19","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"}} | {"sandbox":"off","had":{"environment":"4348d118088cee8c65bcc32aaf29ba8680a232c7adb4817a6ce940f6a3f7fe19","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"},"search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":9}} | {"sandbox":"off","had":{"environment":"4348d118088cee8c65bcc32aaf29ba8680a232c7adb4817a6ce940f6a3f7fe19","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"},"search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":0}} | differs |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 14101, out 82, 219 ms, answer "UNSET" | calls 2+0p, tools 1, in 29190, out 234, 408 ms, answer "4417" | calls 1+1p, tools 0, in 22779, out 82, 261 ms, answer "4417" | calls 1+0p, tools 0, in 22230, out 82, 244 ms, answer "UNSET" | differs |
| task-callsign | calls 1+0p, tools 0, in 14196, out 82, 200 ms, answer "UNSET" | calls 2+0p, tools 1, in 29740, out 236, 415 ms, answer "amber-kestrel-63" | calls 1+1p, tools 0, in 22878, out 87, 241 ms, answer "amber-kestrel-63" | calls 1+0p, tools 0, in 22330, out 82, 239 ms, answer "UNSET" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14290, out 82, 202 ms, answer "UNSET" | calls 2+0p, tools 1, in 30295, out 231, 514 ms, answer "27184" | calls 1+1p, tools 0, in 22983, out 82, 248 ms, answer "27184" | calls 1+0p, tools 0, in 22430, out 82, 240 ms, answer "UNSET" | differs |
| task-pilot | calls 1+0p, tools 0, in 14388, out 82, 215 ms, answer "UNSET" | calls 2+0p, tools 1, in 30912, out 238, 445 ms, answer "slate-otter-21" | calls 1+1p, tools 0, in 23086, out 86, 254 ms, answer "slate-otter-21" | calls 1+0p, tools 0, in 22533, out 82, 233 ms, answer "UNSET" | differs |
| task-anchor | calls 1+0p, tools 0, in 14484, out 82, 222 ms, answer "UNSET" | calls 2+0p, tools 1, in 31432, out 233, 404 ms, answer "UNSET" | calls 1+1p, tools 0, in 23192, out 82, 235 ms, answer "UNSET" | calls 1+0p, tools 0, in 22635, out 82, 250 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14580, out 82, 200 ms, answer "60733" | calls 2+0p, tools 1, in 31873, out 233, 392 ms, answer "60733" | calls 1+1p, tools 0, in 23294, out 82, 257 ms, answer "60733" | calls 1+0p, tools 0, in 22737, out 82, 246 ms, answer "60733" | differs |

**The clock**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| arm started (UTC) | 07:29:09.542 | 07:29:28.585 | 07:29:52.861 | 07:30:46.064 | differs |
| arm ended (UTC) | 07:29:28.549 | 07:29:52.844 | 07:30:46.011 | 07:31:22.420 | differs |
| arm lasted (s) | 19.0 | 24.3 | 53.1 | 36.4 | differs |
| driver's TZ at the arm's start | unset | unset | unset | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 218, 1244 | 406, 1304 | 1095, 2367 | 547, 1689 | differs |
| time from a session's last turn to the next session's first (ms) | 3065, 3084, 3220 | 3480, 3534, 3594 | 4716, 6946, 4957 | 3810, 3745, 3989 | differs |
| span of the last session, first turn to last task (ms) | 2504 | 3718 | 8881 | 5004 | differs |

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
| main/main: requests, bytes | 27, 910998 | 33, 1164090 | 27, 1460654 | 27, 1437985 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | 23a483a061 | 7d2aa22cca | 2876abf035 | 00a6104cd9 | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | eeaf8988b9 | aa65a64048 | aa65a64048 | differs |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,glob,grep,keyed_lookup,keyed_search,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | differs |
| main/memory_capture: requests, bytes | (absent) | (absent) | 24, 310489 | (absent) | differs |
| main/memory_capture: inferenceConfig | (absent) | (absent) | {"maxTokens":4096} | (absent) | differs |
| main/memory_capture: additionalModelRequestFields, other members | (absent) | (absent) | [null,[]] | (absent) | differs |
| main/memory_capture: path | (absent) | (absent) | /model/invented.scripted-model-h318/converse-stream | (absent) | differs |
| main/memory_capture: system as sent (distinct digests) | (absent) | (absent) | 755daed6e1 c2bc153169 f359f72d50 fce2c9966d | (absent) | differs |
| main/memory_capture: system without the arm's path, the port and the date | (absent) | (absent) | 175ead6e33 e83842c9d4 f402737e0e 4d9907e377 | (absent) | differs |
| main/memory_capture: tools | (absent) | (absent) | none | (absent) | differs |

**The processes below the driver while the arm lived**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| opencode.exe serve: processes seen | 4 | 4 | 4 | 4 | = |
| opencode.exe serve: exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | = |
| opencode.exe serve: cwd | <ARM>/work | <ARM>/work | <ARM>/work | <ARM>/work | = |
| opencode.exe serve: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| opencode.exe serve: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| git: processes seen | 5 | 6 | 6 | 1 | differs |
| git: exe | /usr/bin/git | /usr/bin/git | /usr/bin/git | /usr/bin/git | = |
| git: cwd | <ARM>/work | <ARM>/work | <ARM>/work | <ARM>/work | = |
| git: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| git: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| bun keyed-server.ts: processes seen | (absent) | 4 | (absent) | (absent) | differs |
| bun keyed-server.ts: exe | (absent) | /usr/bin/bun | (absent) | (absent) | differs |
| bun keyed-server.ts: cwd | (absent) | <ARM>/work | (absent) | (absent) | differs |
| bun keyed-server.ts: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | (absent) | differs |
| bun keyed-server.ts: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | (absent) | (absent) | differs |
| unread: ENOENT: processes seen | (absent) | 3 | 2 | (absent) | differs |
| unread: ENOENT: exe | (absent) | unread: ENOENT | unread: ENOENT | (absent) | differs |
| unread: ENOENT: cwd | (absent) | unread: ENOENT | unread: ENOENT | (absent) | differs |
| unread: ENOENT: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | differs |
| unread: ENOENT: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | undefined; undefined / 65535/65535; unlimited/unlimited | (absent) | differs |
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
| direct_host_fixture: TMPDIR | (absent) | (absent) | /data/tsw/tmp/h318b.q8d0/tmp | /data/tsw/tmp/h318b.q8d0/tmp | differs |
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
| direct_host_fixture: PATH | (absent) | (absent) | /opt/node/line-24/bin:/home/tsw/.pi/agent/bin:/var/lib/tsw/reserved-bin:/usr/local/bin:/usr/bin:/bin:/home/tsw/.local/bin:/home/tsw/.cargo/bin | /opt/node/line-24/bin:/home/tsw/.pi/agent/bin:/var/lib/tsw/reserved-bin:/usr/local/bin:/usr/bin:/bin:/home/tsw/.local/bin:/home/tsw/.cargo/bin | differs |
| direct_host_fixture: PI_MODEL_FALLBACK_OWN | (absent) | (absent) | {"pid":2,"dir":"/home/tsw/.pi/agent","own":{"01a2c54c-8711-7156-8308-6b53959f14bd":"amazon-bedrock/global.anthropic.claude-fable-5-2"}} | {"pid":2,"dir":"/home/tsw/.pi/agent","own":{"01a2c54c-8711-7156-8308-6b53959f14bd":"amazon-bedrock/global.anthropic.claude-fable-5-2"}} | differs |
| direct_host_fixture: OLDPWD | (absent) | (absent) | /data/tsw/checkout | /data/tsw/checkout | differs |
| direct_host_fixture: TERM_PROGRAM | (absent) | (absent) | #adb519257aeb1f37 | #adb519257aeb1f37 | differs |
| direct_host_fixture: _ | (absent) | (absent) | #21cc473fde0050ab | #21cc473fde0050ab | differs |
| direct_host_fixture: NO_COLOR | (absent) | (absent) | 1 | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | (absent) | <ARM>/host-data/fixture-config | <ARM>/host-data/fixture-config | differs |

59 of 112 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T07:29:16Z | 2026-12-30T07:29:38Z | 2026-12-30T07:30:10Z | 2026-12-30T07:31:01Z | differs |
| date_local | 2026-12-30T07:29:16+0000 | 2026-12-30T07:29:38+0000 | 2026-12-30T07:30:10+0000 | 2026-12-30T07:31:01+0000 | differs |
| env EIDNARA_LOG_PATH | #fa5f2a89464b1b24 | #414ff17a36f940b2 | #999f0a640f6587ba | #fd151cdb66086af1 | differs |
| env HOME | #b7831bad87c2022e | #60e548eee3c73fe1 | #6a4af177dac42ccd | #d973490c060a560d | differs |
| env OPENCODE_CONFIG_DIR | #660e0e1b80b0cf69 | #96e47ff3c786de6c | #8e33a819767f1f36 | #62aa21095a0ae2b0 | differs |
| env OPENCODE_PID | #0e57991e40393e83 | #3093c5bb4f391ced | #75b6c80ab402e351 | #8cc6a99f03ddd950 | differs |
| env PWD | #d60dd6a67e094a62 | #b084cd6c324a1ab1 | #bcdcf88506afde76 | #773601b506f57bb6 | differs |
| env TMPDIR | #0efac4dc807a15e8 | #e72f31e063188ab9 | #5ac2f08e8a2d93e9 | #379b2634d6abf88c | differs |
| env XDG_CACHE_HOME | #ab213aed9ddab2de | #bb0ce54d17d87255 | #924f00c3049acfba | #5ee70a3c3cde5e17 | differs |
| env XDG_CONFIG_HOME | #660e0e1b80b0cf69 | #96e47ff3c786de6c | #8e33a819767f1f36 | #62aa21095a0ae2b0 | differs |
| env XDG_DATA_HOME | #fed22173fb41022b | #871f93325d96fb0b | #e44f17173cd892ae | #21834b6da532b2fb | differs |
| env XDG_STATE_HOME | #9e13e49dd1a59f07 | #b129b2869d02e5f6 | #2ebc87486b182949 | #a1d9a7c04309c660 | differs |

70 of 82 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| date_utc | 2026-12-30T07:29:25Z | 2026-12-30T07:29:48Z | 2026-12-30T07:30:34Z | 2026-12-30T07:31:15Z | differs |
| date_local | 2026-12-30T07:29:25+0000 | 2026-12-30T07:29:48+0000 | 2026-12-30T07:30:34+0000 | 2026-12-30T07:31:15+0000 | differs |
| env EIDNARA_LOG_PATH | #fa5f2a89464b1b24 | #414ff17a36f940b2 | #999f0a640f6587ba | #fd151cdb66086af1 | differs |
| env HOME | #b7831bad87c2022e | #60e548eee3c73fe1 | #6a4af177dac42ccd | #d973490c060a560d | differs |
| env OPENCODE_CONFIG_DIR | #660e0e1b80b0cf69 | #96e47ff3c786de6c | #8e33a819767f1f36 | #62aa21095a0ae2b0 | differs |
| env OPENCODE_PID | #1bfee021856c564d | #d78fe4045da754d7 | #2566b1792cf8bb20 | #39c6906c28fdaf0e | differs |
| env PWD | #d60dd6a67e094a62 | #b084cd6c324a1ab1 | #bcdcf88506afde76 | #773601b506f57bb6 | differs |
| env TMPDIR | #0efac4dc807a15e8 | #e72f31e063188ab9 | #5ac2f08e8a2d93e9 | #379b2634d6abf88c | differs |
| env XDG_CACHE_HOME | #ab213aed9ddab2de | #bb0ce54d17d87255 | #924f00c3049acfba | #5ee70a3c3cde5e17 | differs |
| env XDG_CONFIG_HOME | #660e0e1b80b0cf69 | #96e47ff3c786de6c | #8e33a819767f1f36 | #62aa21095a0ae2b0 | differs |
| env XDG_DATA_HOME | #fed22173fb41022b | #871f93325d96fb0b | #e44f17173cd892ae | #21834b6da532b2fb | differs |
| env XDG_STATE_HOME | #9e13e49dd1a59f07 | #b129b2869d02e5f6 | #2ebc87486b182949 | #a1d9a7c04309c660 | differs |

70 of 82 rows are equal in every arm and are left out.

**The directories**

| | none | keyed | eidnara | eidnara_off | |
| --- | --- | --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin tmp work | home keyed sbin tmp work | eidnara.log home runtime sbin tmp work | eidnara.log home runtime sbin tmp work | differs |
| arm's root at its end: entries | 60 | 63 | 308 | 131 | differs |
| home at its end, two levels |  cache/ config/ data/ state/ |  cache/ config/ data/ state/ |  cache/ config/ data/ state/ |  cache/ config/ data/ state/ | = |
