
## h318-invented-opencode-fresh


**The records' heads**

| | none | eidnara | |
| --- | --- | --- | --- |
| head fixed.time.digest | a18887c8ac | a18887c8ac | = |
| head fixed.permissions.digest | 1f7fa27cbc | 1f7fa27cbc | = |
| head fixed.evidence.digest | 3fafd156a4 | 3fafd156a4 | = |
| head fixed.model.digest | cc58b7d0cc | cc58b7d0cc | = |
| head fixed.budget | 6e3397834a | 6e3397834a | = |
| head run (without work_turns) | {"sandbox":"off","had":{"environment":"d0a9f11a125bfbd7e3ce070351162c812e3d0011bda53c9d29e23fa8b07fa6a4","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"}} | {"sandbox":"off","had":{"environment":"d0a9f11a125bfbd7e3ce070351162c812e3d0011bda53c9d29e23fa8b07fa6a4","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"},"search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":8}} | differs |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | eidnara | |
| --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 14101, out 82, 202 ms, answer "UNSET" | calls 1+1p, tools 0, in 22725, out 82, 261 ms, answer "4417" | differs |
| task-callsign | calls 1+0p, tools 0, in 14196, out 82, 200 ms, answer "UNSET" | calls 1+1p, tools 0, in 22824, out 87, 246 ms, answer "amber-kestrel-63" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14290, out 82, 198 ms, answer "UNSET" | calls 1+1p, tools 0, in 22929, out 82, 251 ms, answer "27184" | differs |
| task-pilot | calls 1+0p, tools 0, in 14388, out 82, 237 ms, answer "UNSET" | calls 1+1p, tools 0, in 23032, out 86, 239 ms, answer "slate-otter-21" | differs |
| task-anchor | calls 1+0p, tools 0, in 14484, out 82, 220 ms, answer "UNSET" | calls 1+1p, tools 0, in 23138, out 82, 263 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14580, out 82, 206 ms, answer "60733" | calls 1+1p, tools 0, in 23240, out 82, 265 ms, answer "60733" | differs |

**The clock**

| | none | eidnara | |
| --- | --- | --- | --- |
| arm started (UTC) | 07:23:50.195 | 07:24:04.515 | differs |
| arm ended (UTC) | 07:24:04.499 | 07:24:42.695 | differs |
| arm lasted (s) | 14.3 | 38.2 | differs |
| driver's TZ at the arm's start | unset | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 217, 1258 | 1096, 3510 | differs |
| time from a session's last turn to the next session's first (ms) | 3196 | 4740 | differs |
| span of the last session, first turn to last task (ms) | 2533 | 9018 | differs |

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
| main/main: requests, bytes | 20, 681366 | 20, 1082677 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | ff987bdde2 | e8e7f446a2 | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | aa65a64048 | differs |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | differs |
| main/memory_capture: requests, bytes | (absent) | 18, 231171 | differs |
| main/memory_capture: inferenceConfig | (absent) | {"maxTokens":4096} | differs |
| main/memory_capture: additionalModelRequestFields, other members | (absent) | [null,[]] | differs |
| main/memory_capture: path | (absent) | /model/invented.scripted-model-h318/converse-stream | differs |
| main/memory_capture: system as sent (distinct digests) | (absent) | 6f2d3ea294 9e507837ef | differs |
| main/memory_capture: system without the arm's path, the port and the date | (absent) | 452de0127c e652cfab9b | differs |
| main/memory_capture: tools | (absent) | none | differs |

**The processes below the driver while the arm lived**

| | none | eidnara | |
| --- | --- | --- | --- |
| strace: processes seen | 1 | (absent) | differs |
| strace: exe | /usr/bin/strace | (absent) | differs |
| strace: cwd | /data/tsw/checkout | (absent) | differs |
| strace: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | differs |
| strace: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | (absent) | differs |
| opencode.exe serve: processes seen | 2 | 2 | = |
| opencode.exe serve: exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | = |
| opencode.exe serve: cwd | <ARM>/work | <ARM>/work | = |
| opencode.exe serve: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| opencode.exe serve: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| git: processes seen | 4 | 1 | differs |
| git: exe | /usr/bin/git | /usr/bin/git | = |
| git: cwd | <ARM>/work | <ARM>/work | = |
| git: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| git: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| unread: ENOENT: processes seen | 1 | (absent) | differs |
| unread: ENOENT: exe | unread: ENOENT | (absent) | differs |
| unread: ENOENT: cwd | unread: ENOENT | (absent) | differs |
| unread: ENOENT: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | (absent) | differs |
| unread: ENOENT: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | (absent) | differs |
| direct_host_fixture: processes seen | (absent) | 1 | differs |
| direct_host_fixture: exe | (absent) | /data/tsw/checkout/target/debug/examples/direct_host_fixture | differs |
| direct_host_fixture: cwd | (absent) | /data/tsw/checkout | differs |
| direct_host_fixture: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | differs |
| direct_host_fixture: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | differs |

**Their environment, where an arm differs (a value of the plain list, else #digest)**

| | none | eidnara | |
| --- | --- | --- | --- |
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
| direct_host_fixture: TMPDIR | (absent) | /data/tsw/tmp/h318b.q8d0/tmp | differs |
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
| direct_host_fixture: SHLVL | (absent) | 1 | differs |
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
| direct_host_fixture: npm_config_offline | (absent) | #b5bea41b6c623f7c | differs |
| direct_host_fixture: H318_MEANS | (absent) | #bbf3855703975537 | differs |
| direct_host_fixture: NO_COLOR | (absent) | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | <ARM>/host-data/fixture-config | differs |

60 of 115 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | eidnara | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T07:23:55Z | 2026-12-30T07:24:15Z | differs |
| date_local | 2026-12-30T07:23:55+0000 | 2026-12-30T07:24:15+0000 | differs |
| env EIDNARA_LOG_PATH | #3c4c7c45e938729d | #dcb28c9c0d9ea428 | differs |
| env HOME | #33166d1d8137832c | #9dc722e47090181f | differs |
| env OPENCODE_CONFIG_DIR | #16f8966fdc467113 | #956bd3142c4b7bd0 | differs |
| env OPENCODE_PID | #a7f0b1ae556e9de8 | #e4f7d687f89d1c05 | differs |
| env PWD | #4d8497e43e1f60b5 | #88506a26bb04216a | differs |
| env TMPDIR | #aa9db18719cd583e | #1a4e8011a040d7be | differs |
| env XDG_CACHE_HOME | #e454b2bfbd7f8c50 | #cc3606128d80689b | differs |
| env XDG_CONFIG_HOME | #16f8966fdc467113 | #956bd3142c4b7bd0 | differs |
| env XDG_DATA_HOME | #bd2f0297458110f4 | #0264c9691e9d2456 | differs |
| env XDG_STATE_HOME | #58c1e35c27e2d636 | #12230d68fd0fd931 | differs |

71 of 83 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | eidnara | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T07:24:01Z | 2026-12-30T07:24:31Z | differs |
| date_local | 2026-12-30T07:24:01+0000 | 2026-12-30T07:24:31+0000 | differs |
| env EIDNARA_LOG_PATH | #3c4c7c45e938729d | #dcb28c9c0d9ea428 | differs |
| env HOME | #33166d1d8137832c | #9dc722e47090181f | differs |
| env OPENCODE_CONFIG_DIR | #16f8966fdc467113 | #956bd3142c4b7bd0 | differs |
| env OPENCODE_PID | #defd978a63e97a2c | #bce0b598319db60b | differs |
| env PWD | #4d8497e43e1f60b5 | #88506a26bb04216a | differs |
| env TMPDIR | #aa9db18719cd583e | #1a4e8011a040d7be | differs |
| env XDG_CACHE_HOME | #e454b2bfbd7f8c50 | #cc3606128d80689b | differs |
| env XDG_CONFIG_HOME | #16f8966fdc467113 | #956bd3142c4b7bd0 | differs |
| env XDG_DATA_HOME | #bd2f0297458110f4 | #0264c9691e9d2456 | differs |
| env XDG_STATE_HOME | #58c1e35c27e2d636 | #12230d68fd0fd931 | differs |

71 of 83 rows are equal in every arm and are left out.

**The directories**

| | none | eidnara | |
| --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin tmp work | eidnara.log home runtime sbin tmp work | differs |
| arm's root at its end: entries | 60 | 220 | differs |
| home at its end, two levels |  cache/ config/ data/ state/ |  cache/ config/ data/ state/ | = |

## h318-invented-opencode-aged


**The records' heads**

| | none | eidnara | |
| --- | --- | --- | --- |
| head fixed.time.digest | a18887c8ac | a18887c8ac | = |
| head fixed.permissions.digest | 1f7fa27cbc | 1f7fa27cbc | = |
| head fixed.evidence.digest | def36d2aa0 | def36d2aa0 | = |
| head fixed.model.digest | cc58b7d0cc | cc58b7d0cc | = |
| head fixed.budget | 6e3397834a | 6e3397834a | = |
| head run (without work_turns) | {"sandbox":"off","had":{"environment":"d0a9f11a125bfbd7e3ce070351162c812e3d0011bda53c9d29e23fa8b07fa6a4","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"}} | {"sandbox":"off","had":{"environment":"d0a9f11a125bfbd7e3ce070351162c812e3d0011bda53c9d29e23fa8b07fa6a4","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"},"search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":9}} | differs |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | eidnara | |
| --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 14101, out 82, 201 ms, answer "UNSET" | calls 1+1p, tools 0, in 22779, out 82, 263 ms, answer "4417" | differs |
| task-callsign | calls 1+0p, tools 0, in 14196, out 82, 206 ms, answer "UNSET" | calls 1+1p, tools 0, in 22878, out 87, 241 ms, answer "amber-kestrel-63" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14290, out 82, 204 ms, answer "UNSET" | calls 1+1p, tools 0, in 22983, out 82, 265 ms, answer "27184" | differs |
| task-pilot | calls 1+0p, tools 0, in 14388, out 82, 200 ms, answer "UNSET" | calls 1+1p, tools 0, in 23086, out 86, 253 ms, answer "slate-otter-21" | differs |
| task-anchor | calls 1+0p, tools 0, in 14484, out 82, 222 ms, answer "UNSET" | calls 1+1p, tools 0, in 23192, out 82, 241 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14580, out 82, 206 ms, answer "60733" | calls 1+1p, tools 0, in 23294, out 82, 258 ms, answer "60733" | differs |

**The clock**

| | none | eidnara | |
| --- | --- | --- | --- |
| arm started (UTC) | 07:24:42.736 | 07:25:04.142 | differs |
| arm ended (UTC) | 07:25:04.106 | 07:25:57.662 | differs |
| arm lasted (s) | 21.4 | 53.5 | differs |
| driver's TZ at the arm's start | unset | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 215, 1265 | 1098, 2388 | differs |
| time from a session's last turn to the next session's first (ms) | 3204, 3171, 3257 | 4828, 7032, 5032 | differs |
| span of the last session, first turn to last task (ms) | 2508 | 8915 | differs |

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
| main/main: requests, bytes | 27, 910998 | 27, 1460654 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | 3fabfe697f | 22d89c653a | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | aa65a64048 | differs |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | differs |
| main/memory_capture: requests, bytes | (absent) | 24, 310489 | differs |
| main/memory_capture: inferenceConfig | (absent) | {"maxTokens":4096} | differs |
| main/memory_capture: additionalModelRequestFields, other members | (absent) | [null,[]] | differs |
| main/memory_capture: path | (absent) | /model/invented.scripted-model-h318/converse-stream | differs |
| main/memory_capture: system as sent (distinct digests) | (absent) | 48cfb01f33 78a6fc5abc 1f063886d7 190a6bd710 | differs |
| main/memory_capture: system without the arm's path, the port and the date | (absent) | 94d277b2f3 0c68ac59c3 d72b693524 1212063a23 | differs |
| main/memory_capture: tools | (absent) | none | differs |

**The processes below the driver while the arm lived**

| | none | eidnara | |
| --- | --- | --- | --- |
| opencode.exe serve: processes seen | 4 | 4 | = |
| opencode.exe serve: exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | = |
| opencode.exe serve: cwd | <ARM>/work | <ARM>/work | = |
| opencode.exe serve: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| opencode.exe serve: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| git: processes seen | 6 | 5 | differs |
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
| unread: ENOENT: cwd | (absent) | unread: ENOENT | differs |
| unread: ENOENT: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | differs |
| unread: ENOENT: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | differs |

**Their environment, where an arm differs (a value of the plain list, else #digest)**

| | none | eidnara | |
| --- | --- | --- | --- |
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
| direct_host_fixture: TMPDIR | (absent) | /data/tsw/tmp/h318b.q8d0/tmp | differs |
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
| direct_host_fixture: SHLVL | (absent) | 1 | differs |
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
| direct_host_fixture: npm_config_offline | (absent) | #b5bea41b6c623f7c | differs |
| direct_host_fixture: H318_MEANS | (absent) | #bbf3855703975537 | differs |
| direct_host_fixture: NO_COLOR | (absent) | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | <ARM>/host-data/fixture-config | differs |

60 of 115 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | eidnara | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T07:24:51Z | 2026-12-30T07:25:22Z | differs |
| date_local | 2026-12-30T07:24:51+0000 | 2026-12-30T07:25:22+0000 | differs |
| env EIDNARA_LOG_PATH | #f47d972852ef00a1 | #ba7bb7c7d6b1219e | differs |
| env HOME | #59d9c6529dc003ca | #427c68daae900b3a | differs |
| env OPENCODE_CONFIG_DIR | #e60be9732e1581a2 | #47c5ed51cd9f8588 | differs |
| env OPENCODE_PID | #5707242640d2c33f | #90eac222dc8ba133 | differs |
| env PWD | #3e120274470af1da | #5d3b7352cd05e991 | differs |
| env TMPDIR | #cf817ef08250fccd | #ac8cb69a552a4a5a | differs |
| env XDG_CACHE_HOME | #c91687c397cbc410 | #03de87f3a6f9e439 | differs |
| env XDG_CONFIG_HOME | #e60be9732e1581a2 | #47c5ed51cd9f8588 | differs |
| env XDG_DATA_HOME | #141bc2eecbdc882d | #336b196c129ec2c9 | differs |
| env XDG_STATE_HOME | #c5d6f6bf7659c72f | #c4f5b231322c679c | differs |

71 of 83 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | eidnara | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T07:25:01Z | 2026-12-30T07:25:46Z | differs |
| date_local | 2026-12-30T07:25:01+0000 | 2026-12-30T07:25:46+0000 | differs |
| env EIDNARA_LOG_PATH | #f47d972852ef00a1 | #ba7bb7c7d6b1219e | differs |
| env HOME | #59d9c6529dc003ca | #427c68daae900b3a | differs |
| env OPENCODE_CONFIG_DIR | #e60be9732e1581a2 | #47c5ed51cd9f8588 | differs |
| env OPENCODE_PID | #aaac762b83261faf | #2d8fe4ad16b35e4b | differs |
| env PWD | #3e120274470af1da | #5d3b7352cd05e991 | differs |
| env TMPDIR | #cf817ef08250fccd | #ac8cb69a552a4a5a | differs |
| env XDG_CACHE_HOME | #c91687c397cbc410 | #03de87f3a6f9e439 | differs |
| env XDG_CONFIG_HOME | #e60be9732e1581a2 | #47c5ed51cd9f8588 | differs |
| env XDG_DATA_HOME | #141bc2eecbdc882d | #336b196c129ec2c9 | differs |
| env XDG_STATE_HOME | #c5d6f6bf7659c72f | #c4f5b231322c679c | differs |

71 of 83 rows are equal in every arm and are left out.

**The directories**

| | none | eidnara | |
| --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin tmp work | eidnara.log home runtime sbin tmp work | differs |
| arm's root at its end: entries | 60 | 308 | differs |
| home at its end, two levels |  cache/ config/ data/ state/ |  cache/ config/ data/ state/ | = |
