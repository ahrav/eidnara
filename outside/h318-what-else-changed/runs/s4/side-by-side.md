
## h318-invented-opencode-fresh


**The records' heads**

| | none | eidnara | |
| --- | --- | --- | --- |
| head fixed.time.digest | a18887c8ac | a18887c8ac | = |
| head fixed.permissions.digest | 1f7fa27cbc | 1f7fa27cbc | = |
| head fixed.evidence.digest | 3fafd156a4 | 3fafd156a4 | = |
| head fixed.model.digest | cc58b7d0cc | cc58b7d0cc | = |
| head fixed.budget | 6e3397834a | 6e3397834a | = |
| head run (without work_turns) | {"sandbox":"off","had":{"environment":"1ba06ca122187325a825b2c5533597aa69dfab990495b160b351f2b815944a1e","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"}} | {"sandbox":"off","had":{"environment":"39b4a7cad2de02e9617996a6c030b7bf1768332d7169a36d65a8113aa26e98b2","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"},"search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":8}} | differs |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | eidnara | |
| --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 14100, out 82, 55 ms, answer "UNSET" | calls 1+1p, tools 0, in 22724, out 82, 115 ms, answer "4417" | differs |
| task-callsign | calls 1+0p, tools 0, in 14195, out 82, 55 ms, answer "UNSET" | calls 1+1p, tools 0, in 22823, out 87, 100 ms, answer "amber-kestrel-63" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14289, out 82, 54 ms, answer "UNSET" | calls 1+1p, tools 0, in 22928, out 82, 87 ms, answer "27184" | differs |
| task-pilot | calls 1+0p, tools 0, in 14386, out 82, 65 ms, answer "UNSET" | calls 1+1p, tools 0, in 23030, out 86, 89 ms, answer "slate-otter-21" | differs |
| task-anchor | calls 1+0p, tools 0, in 14483, out 82, 69 ms, answer "UNSET" | calls 1+1p, tools 0, in 23136, out 82, 101 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14579, out 82, 53 ms, answer "60733" | calls 1+1p, tools 0, in 23238, out 82, 91 ms, answer "60733" | differs |

**The clock**

| | none | eidnara | |
| --- | --- | --- | --- |
| arm started (UTC) | 06:50:30.223 | 06:50:40.578 | differs |
| arm ended (UTC) | 06:50:40.551 | 06:51:12.094 | differs |
| arm lasted (s) | 10.3 | 31.5 | differs |
| driver's TZ at the arm's start | unset | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 58, 368 | 865, 1756 | differs |
| time from a session's last turn to the next session's first (ms) | 4298 | 5229 | differs |
| span of the last session, first turn to last task (ms) | 710 | 6958 | differs |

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
| main/main: requests, bytes | 20, 681290 | 20, 1082601 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | e9edca51fe | e525e76964 | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | aa65a64048 | differs |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | differs |
| main/memory_capture: requests, bytes | (absent) | 17, 218117 | differs |
| main/memory_capture: inferenceConfig | (absent) | {"maxTokens":4096} | differs |
| main/memory_capture: additionalModelRequestFields, other members | (absent) | [null,[]] | differs |
| main/memory_capture: path | (absent) | /model/invented.scripted-model-h318/converse-stream | differs |
| main/memory_capture: system as sent (distinct digests) | (absent) | bb54865ac3 26ecca1cee | differs |
| main/memory_capture: system without the arm's path, the port and the date | (absent) | 5bcba0cdea 03600540ea | differs |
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
| unread: ENOENT: processes seen | (absent) | 2 | differs |
| unread: ENOENT: exe | (absent) | unread: ENOENT | differs |
| unread: ENOENT: cwd | (absent) | <ARM>/work | differs |
| unread: ENOENT: uid, gid, groups, umask, NoNewPrivs, Seccomp | (absent) | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | differs |
| unread: ENOENT: open files, processes (soft/hard) | (absent) | 65535/65535; unlimited/unlimited | differs |

**Their environment, where an arm differs (a value of the plain list, else #digest)**

| | none | eidnara | |
| --- | --- | --- | --- |
| opencode.exe serve: NPM_CONFIG_REGISTRY | #59b7003c27a8fce5 | (absent) | differs |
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
| direct_host_fixture: H318_MEANS | (absent) | #bbf3855703975537 | differs |
| direct_host_fixture: H318_PLANT_ARM | (absent) | #6ef0f578012b0cbe | differs |
| direct_host_fixture: H318_PLANT | (absent) | #c2d632e44647fb8a | differs |
| direct_host_fixture: NO_COLOR | (absent) | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | <ARM>/host-data/fixture-config | differs |

61 of 118 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | eidnara | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T06:50:34Z | 2026-12-30T06:50:49Z | differs |
| date_local | 2026-12-30T06:50:34+0000 | 2026-12-30T06:50:49+0000 | differs |
| home_entries | cache config data state  | .npm cache config data state  | differs |
| env EIDNARA_LOG_PATH | #ef52f16c7be67de6 | #450b38ffb22f8844 | differs |
| env HOME | #f26e9428f0cf173f | #3f3836dfc3a51b77 | differs |
| env NPM_CONFIG_REGISTRY | #72f46b52b8b81927 | (absent) | differs |
| env OPENCODE_CONFIG_DIR | #3cc25286bf785307 | #e0661ea866ae6f73 | differs |
| env OPENCODE_PID | #ff6cb54325201a24 | #c2358e47f8c47351 | differs |
| env PWD | #19378c6b48eda9ce | #aad153489f4388a8 | differs |
| env TMPDIR | #c920d6823202797d | #71784baae3a1b7f1 | differs |
| env XDG_CACHE_HOME | #7206a3b5a25a93d6 | #5e1fe20121e2bce8 | differs |
| env XDG_CONFIG_HOME | #3cc25286bf785307 | #e0661ea866ae6f73 | differs |
| env XDG_DATA_HOME | #cb615b5f2b4de960 | #113940c84b251065 | differs |
| env XDG_STATE_HOME | #17bbea5161913e87 | #c3f5f8608c3fca4d | differs |

71 of 85 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | eidnara | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T06:50:39Z | 2026-12-30T06:51:02Z | differs |
| date_local | 2026-12-30T06:50:39+0000 | 2026-12-30T06:51:02+0000 | differs |
| home_entries | cache config data state  | .npm cache config data state  | differs |
| env EIDNARA_LOG_PATH | #ef52f16c7be67de6 | #450b38ffb22f8844 | differs |
| env HOME | #f26e9428f0cf173f | #3f3836dfc3a51b77 | differs |
| env NPM_CONFIG_REGISTRY | #72f46b52b8b81927 | (absent) | differs |
| env OPENCODE_CONFIG_DIR | #3cc25286bf785307 | #e0661ea866ae6f73 | differs |
| env OPENCODE_PID | #a683c9b9794d38ee | #e9bf0300e3b1de39 | differs |
| env PWD | #19378c6b48eda9ce | #aad153489f4388a8 | differs |
| env TMPDIR | #c920d6823202797d | #71784baae3a1b7f1 | differs |
| env XDG_CACHE_HOME | #7206a3b5a25a93d6 | #5e1fe20121e2bce8 | differs |
| env XDG_CONFIG_HOME | #3cc25286bf785307 | #e0661ea866ae6f73 | differs |
| env XDG_DATA_HOME | #cb615b5f2b4de960 | #113940c84b251065 | differs |
| env XDG_STATE_HOME | #17bbea5161913e87 | #c3f5f8608c3fca4d | differs |

70 of 84 rows are equal in every arm and are left out.

**The directories**

| | none | eidnara | |
| --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin tmp work | eidnara.log home runtime sbin tmp work | differs |
| arm's root at its end: entries | 66 | 8487 | differs |
| home at its end, two levels |  cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ | differs |

## h318-invented-opencode-aged


**The records' heads**

| | none | eidnara | |
| --- | --- | --- | --- |
| head fixed.time.digest | a18887c8ac | a18887c8ac | = |
| head fixed.permissions.digest | 1f7fa27cbc | 1f7fa27cbc | = |
| head fixed.evidence.digest | def36d2aa0 | def36d2aa0 | = |
| head fixed.model.digest | cc58b7d0cc | cc58b7d0cc | = |
| head fixed.budget | 6e3397834a | 6e3397834a | = |
| head run (without work_turns) | {"sandbox":"off","had":{"environment":"39b4a7cad2de02e9617996a6c030b7bf1768332d7169a36d65a8113aa26e98b2","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"}} | {"sandbox":"off","had":{"environment":"39b4a7cad2de02e9617996a6c030b7bf1768332d7169a36d65a8113aa26e98b2","workspace":"aa8820009ce7f5076db598342c1950ab3dc03b32368879c0146252570c6c52aa"},"search_route":"fixture_scan","fused_searches":[],"stored_memories":{"count":9}} | differs |

**What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)**

| | none | eidnara | |
| --- | --- | --- | --- |
| task-interval | calls 1+0p, tools 0, in 14100, out 82, 56 ms, answer "UNSET" | calls 1+1p, tools 0, in 22778, out 82, 107 ms, answer "4417" | differs |
| task-callsign | calls 1+0p, tools 0, in 14195, out 82, 55 ms, answer "UNSET" | calls 1+1p, tools 0, in 22877, out 87, 85 ms, answer "amber-kestrel-63" | differs |
| task-cooldown | calls 1+0p, tools 0, in 14289, out 82, 52 ms, answer "UNSET" | calls 1+1p, tools 0, in 22982, out 82, 90 ms, answer "27184" | differs |
| task-pilot | calls 1+0p, tools 0, in 14386, out 82, 67 ms, answer "UNSET" | calls 1+1p, tools 0, in 23085, out 86, 89 ms, answer "slate-otter-21" | differs |
| task-anchor | calls 1+0p, tools 0, in 14483, out 82, 87 ms, answer "UNSET" | calls 1+1p, tools 0, in 23190, out 82, 93 ms, answer "UNSET" | differs |
| task-shards | calls 1+0p, tools 0, in 14579, out 82, 52 ms, answer "60733" | calls 1+1p, tools 0, in 23293, out 82, 89 ms, answer "60733" | differs |

**The clock**

| | none | eidnara | |
| --- | --- | --- | --- |
| arm started (UTC) | 06:51:12.353 | 06:51:31.542 | differs |
| arm ended (UTC) | 06:51:31.515 | 06:52:14.869 | differs |
| arm lasted (s) | 19.2 | 43.3 | differs |
| driver's TZ at the arm's start | unset | unset | = |
| date lines in the agent's requests | Wed Dec 30 2026 | Wed Dec 30 2026 | = |
| time from one turn's first request to the next turn's, in a session (ms): median, longest | 65, 351 | 869, 1718 | differs |
| time from a session's last turn to the next session's first (ms) | 4296, 4335, 4222 | 5264, 5251, 5610 | differs |
| span of the last session, first turn to last task (ms) | 724 | 6573 | differs |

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
| main/main: requests, bytes | 27, 910889 | 27, 1460545 | differs |
| main/main: inferenceConfig | {"maxTokens":4096} | {"maxTokens":4096} | = |
| main/main: additionalModelRequestFields, other members | [null,[]] | [null,[]] | = |
| main/main: path | /model/invented.scripted-model-h318/converse-stream | /model/invented.scripted-model-h318/converse-stream | = |
| main/main: system as sent (distinct digests) | 64449d62ab | 93bc2e4598 | differs |
| main/main: system without the arm's path, the port and the date | eeaf8988b9 | aa65a64048 | differs |
| main/main: tools | bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write | bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write | differs |
| main/memory_capture: requests, bytes | (absent) | 22, 285310 | differs |
| main/memory_capture: inferenceConfig | (absent) | {"maxTokens":4096} | differs |
| main/memory_capture: additionalModelRequestFields, other members | (absent) | [null,[]] | differs |
| main/memory_capture: path | (absent) | /model/invented.scripted-model-h318/converse-stream | differs |
| main/memory_capture: system as sent (distinct digests) | (absent) | f05a2a5a49 49a78b09f4 af3f2f0fb9 85de8b7499 | differs |
| main/memory_capture: system without the arm's path, the port and the date | (absent) | feacb854b8 a6b033ca2f 4536453176 50e202457c | differs |
| main/memory_capture: tools | (absent) | none | differs |

**The processes below the driver while the arm lived**

| | none | eidnara | |
| --- | --- | --- | --- |
| opencode.exe serve: processes seen | 4 | 4 | = |
| opencode.exe serve: exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe | = |
| opencode.exe serve: cwd | <ARM>/work | <ARM>/work | = |
| opencode.exe serve: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| opencode.exe serve: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| git: processes seen | 1 | 2 | differs |
| git: exe | /usr/bin/git | /usr/bin/git | = |
| git: cwd | <ARM>/work | <ARM>/work / <ARM>/tmp/eidnara-capture-lEx3I2 | differs |
| git: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| git: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
| unread: ENOENT: processes seen | 1 | 1 | = |
| unread: ENOENT: exe | unread: ENOENT | unread: ENOENT | = |
| unread: ENOENT: cwd | <ARM>/work | unread: ENOENT | differs |
| unread: ENOENT: uid, gid, groups, umask, NoNewPrivs, Seccomp | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | 1001 1001 1001 1001; 1001 1001 1001 1001; 1001 ; 0022; 1; 0 | = |
| unread: ENOENT: open files, processes (soft/hard) | 65535/65535; unlimited/unlimited | 65535/65535; unlimited/unlimited | = |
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
| direct_host_fixture: H318_MEANS | (absent) | #bbf3855703975537 | differs |
| direct_host_fixture: H318_PLANT_ARM | (absent) | #6ef0f578012b0cbe | differs |
| direct_host_fixture: H318_PLANT | (absent) | #c2d632e44647fb8a | differs |
| direct_host_fixture: NO_COLOR | (absent) | 1 | differs |
| direct_host_fixture: XDG_CONFIG_HOME | (absent) | <ARM>/host-data/fixture-config | differs |

61 of 117 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 1**

| | none | eidnara | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T06:51:21Z | 2026-12-30T06:51:46Z | differs |
| date_local | 2026-12-30T06:51:21+0000 | 2026-12-30T06:51:46+0000 | differs |
| env EIDNARA_LOG_PATH | #aac4ddb4a361b0bd | #5eead849ebd83c53 | differs |
| env HOME | #4b98f71e8e47d3e1 | #d1ef1650d754650f | differs |
| env OPENCODE_CONFIG_DIR | #76aec7664a10985a | #319a560e44dae5b8 | differs |
| env OPENCODE_PID | #a4f1fe99d941c83b | #c9ac8c6f7033a693 | differs |
| env PWD | #7c99da88df9914ab | #3852fd938e3f37fa | differs |
| env TMPDIR | #2bae9891945acce8 | #2e0f03792fb8965f | differs |
| env XDG_CACHE_HOME | #c7c9ed969c8ab00d | #39d59e2d2465f2a9 | differs |
| env XDG_CONFIG_HOME | #76aec7664a10985a | #319a560e44dae5b8 | differs |
| env XDG_DATA_HOME | #015a0959c45d0c63 | #756f3f2e49090036 | differs |
| env XDG_STATE_HOME | #41a6bad3389e0ee7 | #e0c39d5c2ce9e84f | differs |

71 of 83 rows are equal in every arm and are left out.

**What the harness's shell saw in the workflow's self-check 2**

| | none | eidnara | |
| --- | --- | --- | --- |
| date_utc | 2026-12-30T06:51:30Z | 2026-12-30T06:52:07Z | differs |
| date_local | 2026-12-30T06:51:30+0000 | 2026-12-30T06:52:07+0000 | differs |
| env EIDNARA_LOG_PATH | #aac4ddb4a361b0bd | #5eead849ebd83c53 | differs |
| env HOME | #4b98f71e8e47d3e1 | #d1ef1650d754650f | differs |
| env OPENCODE_CONFIG_DIR | #76aec7664a10985a | #319a560e44dae5b8 | differs |
| env OPENCODE_PID | #f854f2b5d15335f7 | #f31034d4813b1e99 | differs |
| env PWD | #7c99da88df9914ab | #3852fd938e3f37fa | differs |
| env TMPDIR | #2bae9891945acce8 | #2e0f03792fb8965f | differs |
| env XDG_CACHE_HOME | #c7c9ed969c8ab00d | #39d59e2d2465f2a9 | differs |
| env XDG_CONFIG_HOME | #76aec7664a10985a | #319a560e44dae5b8 | differs |
| env XDG_DATA_HOME | #015a0959c45d0c63 | #756f3f2e49090036 | differs |
| env XDG_STATE_HOME | #41a6bad3389e0ee7 | #e0c39d5c2ce9e84f | differs |

71 of 83 rows are equal in every arm and are left out.

**The directories**

| | none | eidnara | |
| --- | --- | --- | --- |
| workspace at the arm's start: entries, digest of the listing | 6, 1a4eb495d2 | 6, 1a4eb495d2 | = |
| arm's root at its start | work/ | work/ | = |
| workspace at the arm's end without .probe/: entries, digest of the listing | 6, 627358db4b | 6, 627358db4b | = |
| arm's root at its end: top entries | home sbin tmp work | eidnara.log home runtime sbin tmp work | differs |
| arm's root at its end: entries | 71 | 8575 | differs |
| home at its end, two levels |  .npm/ cache/ config/ data/ state/ |  .npm/ cache/ config/ data/ state/ | = |
