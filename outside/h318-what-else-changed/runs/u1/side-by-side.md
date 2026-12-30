
## h318-invented-opencode-fresh


**The records' heads**

| | none | eidnara | |
| --- | --- | --- | --- |
| head fixed.time.digest | a18887c8ac | a18887c8ac | = |
| head fixed.permissions.digest | 1f7fa27cbc | 1f7fa27cbc | = |
| head fixed.evidence.digest | 3fafd156a4 | 3fafd156a4 | = |
| head fixed.model.digest | cc58b7d0cc | cc58b7d0cc | = |
| head fixed.budget | 6e3397834a | 6e3397834a | = |
| head run (without work_turns) | {"sandbox":"off","had":{"environment":"54ccace432659254738366c0d6631638a07a3cfa5135dedb48a2cb67d245efa5","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"}} | {"sandbox":"off","had":{"environment":"54ccace432659254738366c0d6631638a07a3cfa5135dedb48a2cb67d245efa5","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"},"search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":8}} | differs |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | eidnara | |
| --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 14101, out 82, 56 ms, answer "UNSET" | calls 1+1p, tools 0, in 22725, out 82, 90 ms, answer "4417" | differs |
| task-callsign | calls 1+0p, tools 0, in 14196, out 82, 53 ms, answer "UNSET" | calls 1+1p, tools 0, in 22824, out 87, 89 ms, answer "amber-kestrel-63" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14290, out 82, 53 ms, answer "UNSET" | calls 1+1p, tools 0, in 22929, out 82, 89 ms, answer "27184" | differs |
| task-pilot | calls 1+0p, tools 0, in 14388, out 82, 67 ms, answer "UNSET" | calls 1+1p, tools 0, in 23032, out 86, 92 ms, answer "slate-otter-21" | differs |
| task-anchor | calls 1+0p, tools 0, in 14484, out 82, 65 ms, answer "UNSET" | calls 1+1p, tools 0, in 23138, out 82, 103 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14580, out 82, 53 ms, answer "60733" | calls 1+1p, tools 0, in 23240, out 82, 94 ms, answer "60733" | differs |

**The clock**

| | none | eidnara | |
| --- | --- | --- | --- |
| arm started (UTC) | 07:17:00.752 | 07:17:11.651 | differs |
| arm ended (UTC) | 07:17:11.624 | 07:17:45.280 | differs |
| arm lasted (s) | 10.9 | 33.6 | differs |
| driver's TZ at the arm's start | unset | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 67, 559 | 872, 1729 | differs |
| time from a session's last turn to the next session's first (ms) | 4273 | 5185 | differs |
| span of the last session, first turn to last task (ms) | 711 | 6946 | differs |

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
| main/main: system as sent (distinct digests) | 44c7159e07 | a1cd4c014c | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | aa65a64048 | differs |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | differs |
| main/memory_capture: requests, bytes | (absent) | 17, 218151 | differs |
| main/memory_capture: inferenceConfig | (absent) | {"maxTokens":4096} | differs |
| main/memory_capture: additionalModelRequestFields, other members | (absent) | [null,[]] | differs |
| main/memory_capture: path | (absent) | /model/invented.scripted-model-h318/converse-stream | differs |
| main/memory_capture: system as sent (distinct digests) | (absent) | 52e72037cd 53bdc4977f | differs |
| main/memory_capture: system without the arm's path, the port and the date | (absent) | da1d93208b e402a2752b | differs |
| main/memory_capture: tools | (absent) | none | differs |

**The processes below the driver while the arm lived**

| | none | eidnara | |
| --- | --- | --- | --- |
| opencode.exe serve: processes seen | 2 | 2 | = |
| opencode.exe serve: exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | = |
| opencode.exe serve: cwd | <ARM>/work | <ARM>/work | = |
| opencode.exe serve: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| opencode.exe serve: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| git: processes seen | 1 | 1 | = |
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
| direct_host_fixture: npm_config_cache | (absent) | #a6f3a98099ff581c | differs |
| direct_host_fixture: H318_MEANS | (absent) | #bbf3855703975537 | differs |
| direct_host_fixture: NO_COLOR | (absent) | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | <ARM>/host-data/fixture-config | differs |

60 of 115 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | eidnara | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T07:17:05Z | 2026-12-30T07:17:23Z | differs |
| date_local | 2026-12-30T07:17:05+0000 | 2026-12-30T07:17:23+0000 | differs |
| env EIDNARA_LOG_PATH | #e9f145b56c79086c | #f29b1f90a0b6ce65 | differs |
| env HOME | #d138b0d2a7385906 | #9ac8a12c07607399 | differs |
| env OPENCODE_CONFIG_DIR | #09f2711e8b7f7bce | #4a161b6700b8b125 | differs |
| env OPENCODE_PID | #d333fb96e18b4604 | #da3a481cb8787b53 | differs |
| env PWD | #7b22e96e4e444754 | #d31d2e2a6505ccfc | differs |
| env TMPDIR | #51d0755169988c24 | #39deb9928617e85b | differs |
| env XDG_CACHE_HOME | #1ceeef21ac2e61c6 | #cf74c776df9e8811 | differs |
| env XDG_CONFIG_HOME | #09f2711e8b7f7bce | #4a161b6700b8b125 | differs |
| env XDG_DATA_HOME | #8d8f878cda0e5004 | #8cd22aed36530861 | differs |
| env XDG_STATE_HOME | #1d8a79f68e886eb9 | #cf579fd1b84505ab | differs |

71 of 83 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | eidnara | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T07:17:10Z | 2026-12-30T07:17:37Z | differs |
| date_local | 2026-12-30T07:17:10+0000 | 2026-12-30T07:17:37+0000 | differs |
| env EIDNARA_LOG_PATH | #e9f145b56c79086c | #f29b1f90a0b6ce65 | differs |
| env HOME | #d138b0d2a7385906 | #9ac8a12c07607399 | differs |
| env OPENCODE_CONFIG_DIR | #09f2711e8b7f7bce | #4a161b6700b8b125 | differs |
| env OPENCODE_PID | #11f4d0214bae887d | #aa77580d47c93f8c | differs |
| env PWD | #7b22e96e4e444754 | #d31d2e2a6505ccfc | differs |
| env TMPDIR | #51d0755169988c24 | #39deb9928617e85b | differs |
| env XDG_CACHE_HOME | #1ceeef21ac2e61c6 | #cf74c776df9e8811 | differs |
| env XDG_CONFIG_HOME | #09f2711e8b7f7bce | #4a161b6700b8b125 | differs |
| env XDG_DATA_HOME | #8d8f878cda0e5004 | #8cd22aed36530861 | differs |
| env XDG_STATE_HOME | #1d8a79f68e886eb9 | #cf579fd1b84505ab | differs |

70 of 82 rows are equal in every arm and are left out.

**The directories**

| | none | eidnara | |
| --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin tmp work | eidnara.log home runtime sbin tmp work | differs |
| arm's root at its end: entries | 66 | 8078 | differs |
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
| head run (without work_turns) | {"sandbox":"off","had":{"environment":"54ccace432659254738366c0d6631638a07a3cfa5135dedb48a2cb67d245efa5","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"}} | {"sandbox":"off","had":{"environment":"54ccace432659254738366c0d6631638a07a3cfa5135dedb48a2cb67d245efa5","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"},"search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":9}} | differs |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | eidnara | |
| --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 14101, out 82, 64 ms, answer "UNSET" | calls 1+1p, tools 0, in 22779, out 82, 113 ms, answer "4417" | differs |
| task-callsign | calls 1+0p, tools 0, in 14196, out 82, 62 ms, answer "UNSET" | calls 1+1p, tools 0, in 22878, out 87, 87 ms, answer "amber-kestrel-63" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14290, out 82, 53 ms, answer "UNSET" | calls 1+1p, tools 0, in 22983, out 82, 99 ms, answer "27184" | differs |
| task-pilot | calls 1+0p, tools 0, in 14388, out 82, 66 ms, answer "UNSET" | calls 1+1p, tools 0, in 23086, out 86, 91 ms, answer "slate-otter-21" | differs |
| task-anchor | calls 1+0p, tools 0, in 14484, out 82, 77 ms, answer "UNSET" | calls 1+1p, tools 0, in 23192, out 82, 91 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14580, out 82, 53 ms, answer "60733" | calls 1+1p, tools 0, in 23294, out 82, 93 ms, answer "60733" | differs |

**The clock**

| | none | eidnara | |
| --- | --- | --- | --- |
| arm started (UTC) | 07:17:45.524 | 07:18:49.878 | differs |
| arm ended (UTC) | 07:18:49.867 | 07:19:32.862 | differs |
| arm lasted (s) | 64.3 | 43.0 | differs |
| driver's TZ at the arm's start | unset | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 61, 986 | 876, 1717 | differs |
| time from a session's last turn to the next session's first (ms) | 14851, 14838, 14961 | 5439, 5279, 5645 | differs |
| span of the last session, first turn to last task (ms) | 1371 | 6627 | differs |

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
| main/main: system as sent (distinct digests) | ceb03143fb | 96e3c4fec9 | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | aa65a64048 | differs |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | differs |
| main/memory_capture: requests, bytes | (absent) | 22, 285354 | differs |
| main/memory_capture: inferenceConfig | (absent) | {"maxTokens":4096} | differs |
| main/memory_capture: additionalModelRequestFields, other members | (absent) | [null,[]] | differs |
| main/memory_capture: path | (absent) | /model/invented.scripted-model-h318/converse-stream | differs |
| main/memory_capture: system as sent (distinct digests) | (absent) | 3e3d9226b1 b23026b2fe ac8be38254 a82d76efff | differs |
| main/memory_capture: system without the arm's path, the port and the date | (absent) | 2c69130cb5 a9491e494b 67bf55caab 8caf59a170 | differs |
| main/memory_capture: tools | (absent) | none | differs |

**The processes below the driver while the arm lived**

| | none | eidnara | |
| --- | --- | --- | --- |
| opencode.exe serve: processes seen | 4 | 4 | = |
| opencode.exe serve: exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | = |
| opencode.exe serve: cwd | <ARM>/work | <ARM>/work | = |
| opencode.exe serve: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| opencode.exe serve: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| git: processes seen | 4 | 1 | differs |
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
| direct_host_fixture: npm_config_cache | (absent) | #a6f3a98099ff581c | differs |
| direct_host_fixture: H318_MEANS | (absent) | #bbf3855703975537 | differs |
| direct_host_fixture: NO_COLOR | (absent) | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | <ARM>/host-data/fixture-config | differs |

60 of 115 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | eidnara | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T07:18:06Z | 2026-12-30T07:19:04Z | differs |
| date_local | 2026-12-30T07:18:06+0000 | 2026-12-30T07:19:04+0000 | differs |
| env EIDNARA_LOG_PATH | #e80ed634f0f91bae | #08c12bbbcef434cf | differs |
| env HOME | #e23ab5ed9857775d | #1c72ea5462f818f7 | differs |
| env OPENCODE_CONFIG_DIR | #3766aeb91d8018a2 | #e3d2f4e37288ce33 | differs |
| env OPENCODE_PID | #5794e397f4c25db9 | #b84de37418d097cf | differs |
| env PWD | #967bcf04410190bb | #1b184b45c4bd5c28 | differs |
| env TMPDIR | #e84d12dd2735d283 | #9ffe6951c8a8a304 | differs |
| env XDG_CACHE_HOME | #95aea8633a902468 | #dc32516e493f335f | differs |
| env XDG_CONFIG_HOME | #3766aeb91d8018a2 | #e3d2f4e37288ce33 | differs |
| env XDG_DATA_HOME | #55477edcd27d98b6 | #063799a059ef8c31 | differs |
| env XDG_STATE_HOME | #959f617c92faf2b3 | #2e911c94655c7a5b | differs |
| env npm_config_user_agent | #0272ed8fb2614490 | (absent) | differs |

70 of 83 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | eidnara | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T07:18:38Z | 2026-12-30T07:19:24Z | differs |
| date_local | 2026-12-30T07:18:38+0000 | 2026-12-30T07:19:24+0000 | differs |
| env EIDNARA_LOG_PATH | #e80ed634f0f91bae | #08c12bbbcef434cf | differs |
| env HOME | #e23ab5ed9857775d | #1c72ea5462f818f7 | differs |
| env OPENCODE_CONFIG_DIR | #3766aeb91d8018a2 | #e3d2f4e37288ce33 | differs |
| env OPENCODE_PID | #22c5feb76d72eed9 | #989b61c19eeb8d47 | differs |
| env PWD | #967bcf04410190bb | #1b184b45c4bd5c28 | differs |
| env TMPDIR | #e84d12dd2735d283 | #9ffe6951c8a8a304 | differs |
| env XDG_CACHE_HOME | #95aea8633a902468 | #dc32516e493f335f | differs |
| env XDG_CONFIG_HOME | #3766aeb91d8018a2 | #e3d2f4e37288ce33 | differs |
| env XDG_DATA_HOME | #55477edcd27d98b6 | #063799a059ef8c31 | differs |
| env XDG_STATE_HOME | #959f617c92faf2b3 | #2e911c94655c7a5b | differs |
| env npm_config_user_agent | #0272ed8fb2614490 | (absent) | differs |

70 of 83 rows are equal in every arm and are left out.

**The directories**

| | none | eidnara | |
| --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin tmp work | eidnara.log home runtime sbin tmp work | differs |
| arm's root at its end: entries | 174 | 8166 | differs |
| home at its end, two levels |  cache/ config/ data/ state/ |  cache/ config/ data/ state/ | = |
