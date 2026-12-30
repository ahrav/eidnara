### The prototype that refuses the member `user_profile` of `state_sync`: the same cells on the build of `e35d9790b` and on the prototype

| build | rig, arm, cell | `state_sync` with a profile line answers | places of the line at rest | requests of the model that hold the line | behind `workspace delete-memory`, a new session | acts that failed |
| --- | --- | --- | --- | --- | --- | --- |
| base | Pi, `default`, `cb0003` | `"ok":true` | cache_state.core_state; user_memories.content | yes, the last one among them | not run | none |
| base | Pi, `default`, `cb0004` | `"ok":true` | cache_state.core_state; user_memories.content | yes, the last one among them | not run | none |
| base | Pi, `profile`, `cb0001` | `"ok":true` | cache_state.core_state; user_memories.content | yes, the last one among them | its request holds the line | none |
| base | Pi, `profile`, `cb0002` | `"ok":true` | cache_state.core_state; user_memories.content | yes, the last one among them | its request holds the line | none |
| base | OpenCode, `on`, `cb0005` | `"ok":true` | cache_state.core_state; user_memories.content | 2 of 3 | not run | none |
| base | OpenCode, `on`, `cb0006` | `"ok":true` | cache_state.core_state; user_memories.content | 2 of 3 | not run | none |
| base | wire, `memoff`, `cb0008` | `"ok":true` | user_memories.content | no session | not run | none |
| base | wire, `on`, `cb0007` | `"ok":true` | user_memories.content | no session | not run | none |
| proto | Pi, `default`, `cp0003` | refused: `invalid_params`, state_sync takes no user_profile | none | none of 30 | not run | none |
| proto | Pi, `default`, `cp0004` | refused: `invalid_params`, state_sync takes no user_profile | none | none of 30 | not run | none |
| proto | Pi, `profile`, `cp0001` | refused: `invalid_params`, state_sync takes no user_profile | none | none of 31 | its request holds no profile line | none |
| proto | Pi, `profile`, `cp0002` | refused: `invalid_params`, state_sync takes no user_profile | none | none of 31 | its request holds no profile line | none |
| proto | OpenCode, `on`, `cp0005` | refused: `invalid_params`, state_sync takes no user_profile | none | 0 of 3 | not run | none |
| proto | OpenCode, `on`, `cp0006` | refused: `invalid_params`, state_sync takes no user_profile | none | 0 of 3 | not run | none |
| proto | wire, `memoff`, `cp0008` | refused: `invalid_params`, state_sync takes no user_profile | none | no session | not run | none |
| proto | wire, `on`, `cp0007` | refused: `invalid_params`, state_sync takes no user_profile | none | no session | not run | none |
