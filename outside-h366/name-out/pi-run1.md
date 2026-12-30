# h366, the name out again, Pi, 2026-12-30T20:23:08.712Z

## 1: a session under no name; R0 is typed and captured

session 01a2c89f-0d1f-738c-a6ed-d7b965ffd565, project /data/tsw/tmp/h366.qA7b4O/w1/h366n-WyiI4P/proj
**typed R0: what Pi told her**

~~~text
(no notice)
~~~

**wait on the store for vark18**

~~~text
a row with vark18 stood in the store after 0.3 s; the session's queue, asked last: {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"}
~~~

**/eidnara-status**

~~~text
[notify] ## Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 0 / 22.5k usable (0.0%) — window 30k − 7.5k output reserve [shared_upfront]

### Tail Hygiene
- Reclaimable / eligible: 0.0% · 0 / 10 tok
- Reasoning is excluded from both terms.

Name: none

### Memory Project
- /data/tsw/tmp/h366.qA7b4O/w1/h366n-WyiI4P/proj
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**the store**

~~~text
a route of alice reads 1 rows:
  {"object_id":"mem_da56f938374f90a999ac3daa2c79611a","scope_id":"project:d614349cd2a3a224e4ac39ee7d959ceda7a7798e6f7c61e5591275a21fb3366f","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Keep changelog entries under the heading vark18."}
a route of bex reads 1 rows:
  {"object_id":"mem_da56f938374f90a999ac3daa2c79611a","scope_id":"project:d614349cd2a3a224e4ac39ee7d959ceda7a7798e6f7c61e5591275a21fb3366f","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Keep changelog entries under the heading vark18."}
a route of no name reads 1 rows:
  {"object_id":"mem_da56f938374f90a999ac3daa2c79611a","scope_id":"project:d614349cd2a3a224e4ac39ee7d959ceda7a7798e6f7c61e5591275a21fb3366f","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Keep changelog entries under the heading vark18."}
~~~


## 2: she sets the name alice, reloads inside the session, and types the preference P1

**/test-reload**

~~~text
[setStatus] {"method":"setStatus","statusKey":"eidnara"}
---
[setStatus] {"method":"setStatus","statusKey":"eidnara-memory"}
---
[setStatus] {"method":"setStatus","statusKey":"eidnara","statusText":"eidnara: 20 (0%)"}
---
[setStatus] {"method":"setStatus","statusKey":"eidnara-memory"}
~~~

**/eidnara-status**

~~~text
[notify] ## Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 0 / 22.5k usable (0.0%) — window 30k − 7.5k output reserve [shared_upfront]

### Tail Hygiene
- Reclaimable / eligible: 0.0% · 0 / 10 tok · held until baseline refresh
- Reasoning is excluded from both terms.

Name: alice (from /data/tsw/tmp/h366.qA7b4O/w1/pi-e2e-1798662194974-64f6bi/config/eidnara/eidnara.jsonc, read at Dec 30, 2026, 8:23 PM)

### Memory Project
- /data/tsw/tmp/h366.qA7b4O/w1/h366n-WyiI4P/proj
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
---
[setStatus] {"method":"setStatus","statusKey":"eidnara-capture"}
~~~

**typed P1: what Pi told her**

~~~text
This session's memory belongs to another folder, so its messages are not queued for new memory here. Eidnara can still keep other records of the session for this folder. To save memory here, fork this session.
~~~

**wait on the store for nilm47, read as alice**

~~~text
no row with nilm47 stood in the store within 45.1 s; the session's queue, asked last: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
~~~

**the session's queue, read as no name**

~~~text
{"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"}
~~~

**/eidnara-status, behind P1**

~~~text
[notify] ## Eidnara Status

### Module Cache
- Usage: 10 / 22,500 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 10 / 22.5k usable (0.0%) — window 30k − 7.5k output reserve [shared_upfront]

### Tail Hygiene
- Reclaimable / eligible: 53.8% · 14 / 26 tok
- Reasoning is excluded from both terms.

Name: alice (from /data/tsw/tmp/h366.qA7b4O/w1/pi-e2e-1798662194974-64f6bi/config/eidnara/eidnara.jsonc, read at Dec 30, 2026, 8:23 PM)

### Memory Project
- /data/tsw/tmp/h366.qA7b4O/w1/h366n-WyiI4P/proj
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**the store**

~~~text
a route of alice reads 1 rows:
  {"object_id":"mem_da56f938374f90a999ac3daa2c79611a","scope_id":"project:d614349cd2a3a224e4ac39ee7d959ceda7a7798e6f7c61e5591275a21fb3366f","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Keep changelog entries under the heading vark18."}
a route of bex reads 1 rows:
  {"object_id":"mem_da56f938374f90a999ac3daa2c79611a","scope_id":"project:d614349cd2a3a224e4ac39ee7d959ceda7a7798e6f7c61e5591275a21fb3366f","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Keep changelog entries under the heading vark18."}
a route of no name reads 1 rows:
  {"object_id":"mem_da56f938374f90a999ac3daa2c79611a","scope_id":"project:d614349cd2a3a224e4ac39ee7d959ceda7a7798e6f7c61e5591275a21fb3366f","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Keep changelog entries under the heading vark18."}
~~~


## 3: she takes the name out again, reloads, and the session goes on

**/test-reload**

~~~text
[setStatus] {"method":"setStatus","statusKey":"eidnara"}
---
[setStatus] {"method":"setStatus","statusKey":"eidnara-memory"}
---
[setStatus] {"method":"setStatus","statusKey":"eidnara-capture","statusText":"Memory capture: refused, session of another folder"}
---
[setStatus] {"method":"setStatus","statusKey":"eidnara","statusText":"eidnara: 20 (0%)"}
---
[setStatus] {"method":"setStatus","statusKey":"eidnara-memory"}
~~~

**/eidnara-status**

~~~text
[notify] ## Eidnara Status

### Module Cache
- Usage: 10 / 22,500 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 10 / 22.5k usable (0.0%) — window 30k − 7.5k output reserve [shared_upfront]

### Tail Hygiene
- Reclaimable / eligible: 53.8% · 14 / 26 tok · held until baseline refresh
- Reasoning is excluded from both terms.

Name: none

### Memory Project
- /data/tsw/tmp/h366.qA7b4O/w1/h366n-WyiI4P/proj
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
---
[setStatus] {"method":"setStatus","statusKey":"eidnara-capture"}
~~~

**a question: what Pi told her**

~~~text
(no notice)
~~~

**wait on the store for nilm47, read as no name**

~~~text
a row with nilm47 stood in the store after 0.3 s; the session's queue, asked last: {"completed":6,"failed":0,"pending":0,"prepared":0,"state":"available"}
~~~

**the session's queue, read as alice**

~~~text
{"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
~~~

**/eidnara-status, behind the question**

~~~text
[notify] ## Eidnara Status

### Module Cache
- Usage: 10 / 22,500 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 10 / 22.5k usable (0.0%) — window 30k − 7.5k output reserve [shared_upfront]

### Tail Hygiene
- Reclaimable / eligible: 66.7% · 30 / 45 tok
- Reasoning is excluded from both terms.

Name: none

### Memory Project
- /data/tsw/tmp/h366.qA7b4O/w1/h366n-WyiI4P/proj
- Memories: 2 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**the store**

~~~text
a route of alice reads 2 rows:
  {"object_id":"mem_11f506a16e917b5dac6d46aa7c4da7a8","scope_id":"project:d614349cd2a3a224e4ac39ee7d959ceda7a7798e6f7c61e5591275a21fb3366f","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Indent every draft with two spaces, marked nilm47."}
  {"object_id":"mem_da56f938374f90a999ac3daa2c79611a","scope_id":"project:d614349cd2a3a224e4ac39ee7d959ceda7a7798e6f7c61e5591275a21fb3366f","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Keep changelog entries under the heading vark18."}
a route of bex reads 2 rows:
  {"object_id":"mem_11f506a16e917b5dac6d46aa7c4da7a8","scope_id":"project:d614349cd2a3a224e4ac39ee7d959ceda7a7798e6f7c61e5591275a21fb3366f","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Indent every draft with two spaces, marked nilm47."}
  {"object_id":"mem_da56f938374f90a999ac3daa2c79611a","scope_id":"project:d614349cd2a3a224e4ac39ee7d959ceda7a7798e6f7c61e5591275a21fb3366f","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Keep changelog entries under the heading vark18."}
a route of no name reads 2 rows:
  {"object_id":"mem_11f506a16e917b5dac6d46aa7c4da7a8","scope_id":"project:d614349cd2a3a224e4ac39ee7d959ceda7a7798e6f7c61e5591275a21fb3366f","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Indent every draft with two spaces, marked nilm47."}
  {"object_id":"mem_da56f938374f90a999ac3daa2c79611a","scope_id":"project:d614349cd2a3a224e4ac39ee7d959ceda7a7798e6f7c61e5591275a21fb3366f","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Keep changelog entries under the heading vark18."}
~~~

**the block of her own next request**

~~~text
(no block)
~~~


## 4: another person, bex, and a person under no name, each in a new session of the project

**bex asks: what Pi told them**

~~~text
(no notice)
~~~

**the block of the request of bex**

~~~text
<project-memory>
<PROJECT_RULES>
mem_11f506a16e917b5dac6d46aa7c4da7a8: User stated: Indent every draft with two spaces, marked nilm47.
mem_da56f938374f90a999ac3daa2c79611a: User stated: Keep changelog entries under the heading vark18.
</PROJECT_RULES>
The lines above are a partial record of this project's sessions: they hold what was said or recorded there, and conventions kept in the repository's files stay in those files. Where a line above and a file of the project disagree, neither outranks the other: tell the user of the disagreement before you act on either.

~~~

**no name asks: what Pi told them**

~~~text
(no notice)
~~~

**the block of the request of no name**

~~~text
<project-memory>
<PROJECT_RULES>
mem_11f506a16e917b5dac6d46aa7c4da7a8: User stated: Indent every draft with two spaces, marked nilm47.
mem_da56f938374f90a999ac3daa2c79611a: User stated: Keep changelog entries under the heading vark18.
</PROJECT_RULES>
The lines above are a partial record of this project's sessions: they hold what was said or recorded there, and conventions kept in the repository's files stay in those files. Where a line above and a file of the project disagree, neither outranks the other: tell the user of the disagreement before you act on either.

~~~

**the host's log, its lines on a refusal, a name or a principal**

~~~text
2026-12-30T20:23:16Z eidnara-pass-timing session=01a2c89f-0d1f-738c-a6ed-d7b965ffd565 total=25.5 handler_total=53.7 request_observed_to_handler=5.0 pass_state_load=0.1 side_channel_drain=0.2 project_memory_read=19.7 trace_received=0.0 projection_cache_lookup=0.0 projection_cache_store=0.0 native_attach=0.0 trace_complete=0.0 response_observation=0.0 retained_size=0.0 snapshot_store=0.0 projection=0.5 projection_reused_messages=0 projection_projected_messages=1 store_cache_state=0.0 store_tags=0.2 store_temporal=0.0 store_user_hints=0.0 store_channel1=0.0 store_overlay_frontier=0.0 store_notes=0.0 store_memories=3.5 pending_drops=0.1 coverage_resolve=0.1 identity_enforce=0.0 state_clone=0.0 ingress_meta=0.0 user_hint=0.0 planning=0.3 state_evolution=17.4 finalize=6.1 tag_overlay=0.1 unit_mint=0.0 temporal=0.0 terse_text_compression=0.0 tail_hygiene=0.2 tokenize_calls=3 tokenize_cache_hits=0 tokenize_cache_misses=1 tokenize_cache_bypassed=2 tokenize_bytes=131 tag_mint_candidates=1 tag_mint_new=1 tag_mint_tokenized_bytes=48 decide=0.0 seed_or_sync=0.4 compose_m0m1=17.0 selection=0.1 transition_detection=0.030 emergency_reasoning_exclusions=0 todo=0.0 blocks_by_mid=0.0 build_frozen_unit_index=0.0 full_drop_tool_ids=0.0 build_output=0.2 build_tail_loop=0.1 divergence=0.0 store_commit=6.1 trigger_ms=6.0 trigger_boundary_build=0.1 trigger_eval=0.5 trigger_cache_store=0.0 trigger_token_cache_hits=0 trigger_tokenized_blocks=1 emergency_wait=0.0 post_attach_ms=0.1 native_cache_reused_messages=0 native_cache_encoded_messages=3 native_cache_refused_store=0 native_cache_degraded_store=0 native_cache_evicted=0 response_encode=0.3 response_meta_encode=0.2 response_size_account=0.1 response_splice=0.0 frozen_units=2 tail_units_matched=0 projection_blocks=1 tail_messages_emitted=1
2026-12-30T20:23:21Z daemon: memory capture source checkpoint refused
2026-12-30T20:23:21Z eidnara-pass-timing session=01a2c89f-0d1f-738c-a6ed-d7b965ffd565 total=8.7 handler_total=14.7 request_observed_to_handler=4.0 pass_state_load=0.3 side_channel_drain=0.2 project_memory_read=2.1 trace_received=0.0 projection_cache_lookup=0.0 projection_cache_store=0.0 native_attach=0.1 trace_complete=0.0 response_observation=0.0 retained_size=0.0 snapshot_store=0.0 projection=0.1 projection_reused_messages=0 projection_projected_messages=3 store_cache_state=0.3 store_tags=0.1 store_temporal=0.0 store_user_hints=0.0 store_channel1=0.0 store_overlay_frontier=0.0 store_notes=0.0 store_memories=0.1 pending_drops=0.0 coverage_resolve=0.0 identity_enforce=0.0 state_clone=0.0 ingress_meta=0.0 user_hint=0.0 planning=0.3 state_evolution=1.2 finalize=5.8 tag_overlay=0.2 unit_mint=0.3 temporal=0.0 terse_text_compression=0.0 tail_hygiene=0.2 tokenize_calls=6 tokenize_cache_hits=1 tokenize_cache_misses=2 tokenize_cache_bypassed=3 tokenize_bytes=173 tag_mint_candidates=3 tag_mint_new=2 tag_mint_tokenized_bytes=69 decide=0.0 seed_or_sync=0.5 compose_m0m1=0.6 selection=0.1 transition_detection=0.023 emergency_reasoning_exclusions=0 todo=0.0 blocks_by_mid=0.0 build_frozen_unit_index=0.0 full_drop_tool_ids=0.0 build_output=0.2 build_tail_loop=0.1 divergence=0.0 store_commit=5.7 trigger_ms=0.8 trigger_boundary_build=0.1 trigger_eval=0.1 trigger_cache_store=0.0 trigger_token_cache_hits=0 trigger_tokenized_blocks=3 emergency_wait=0.0 post_attach_ms=0.1 native_cache_reused_messages=0 native_cache_encoded_messages=5 native_cache_refused_store=0 native_cache_degraded_store=0 native_cache_evicted=0 response_encode=0.3 response_meta_encode=0.2 response_size_account=0.1 response_splice=0.0 frozen_units=2 tail_units_matched=0 projection_blocks=3 tail_messages_emitted=3
2026-12-30T20:24:11Z eidnara-pass-timing session=01a2c89f-0d1f-738c-a6ed-d7b965ffd565 total=9.7 handler_total=21.3 request_observed_to_handler=4.0 pass_state_load=3.1 side_channel_drain=0.2 project_memory_read=1.2 trace_received=0.0 projection_cache_lookup=0.0 projection_cache_store=0.0 native_attach=0.1 trace_complete=0.0 response_observation=0.0 retained_size=0.0 snapshot_store=0.0 projection=0.2 projection_reused_messages=0 projection_projected_messages=5 store_cache_state=0.3 store_tags=0.2 store_temporal=0.0 store_user_hints=0.0 store_channel1=0.0 store_overlay_frontier=0.0 store_notes=0.0 store_memories=0.1 pending_drops=0.1 coverage_resolve=0.1 identity_enforce=0.0 state_clone=0.0 ingress_meta=0.0 user_hint=0.0 planning=0.4 state_evolution=1.1 finalize=6.5 tag_overlay=0.2 unit_mint=0.1 temporal=0.0 terse_text_compression=0.0 tail_hygiene=0.2 tokenize_calls=8 tokenize_cache_hits=4 tokenize_cache_misses=1 tokenize_cache_bypassed=3 tokenize_bytes=150 tag_mint_candidates=5 tag_mint_new=2 tag_mint_tokenized_bytes=67 decide=0.0 seed_or_sync=0.6 compose_m0m1=0.8 selection=0.1 transition_detection=0.023 emergency_reasoning_exclusions=0 todo=0.0 blocks_by_mid=0.0 build_frozen_unit_index=0.0 full_drop_tool_ids=0.0 build_output=0.3 build_tail_loop=0.2 divergence=0.0 store_commit=6.4 trigger_ms=0.8 trigger_boundary_build=0.1 trigger_eval=0.1 trigger_cache_store=0.0 trigger_token_cache_hits=0 trigger_tokenized_blocks=5 emergency_wait=0.0 post_attach_ms=0.1 native_cache_reused_messages=0 native_cache_encoded_messages=7 native_cache_refused_store=0 native_cache_degraded_store=0 native_cache_evicted=0 response_encode=0.3 response_meta_encode=0.2 response_size_account=0.1 response_splice=0.0 frozen_units=2 tail_units_matched=0 projection_blocks=5 tail_messages_emitted=5
2026-12-30T20:24:14Z eidnara-pass-timing session=01a2c89f-ee84-71f1-9c44-1de5e2c21a67 total=7.7 handler_total=16.2 request_observed_to_handler=5.0 pass_state_load=0.1 side_channel_drain=0.2 project_memory_read=1.4 trace_received=0.0 projection_cache_lookup=0.0 projection_cache_store=0.0 native_attach=0.0 trace_complete=0.0 response_observation=0.0 retained_size=0.0 snapshot_store=0.0 projection=0.1 projection_reused_messages=0 projection_projected_messages=1 store_cache_state=0.0 store_tags=0.1 store_temporal=0.0 store_user_hints=0.0 store_channel1=0.0 store_overlay_frontier=0.0 store_notes=0.0 store_memories=0.1 pending_drops=0.0 coverage_resolve=0.1 identity_enforce=0.0 state_clone=0.0 ingress_meta=0.0 user_hint=0.0 planning=0.3 state_evolution=1.0 finalize=5.6 tag_overlay=0.1 unit_mint=0.0 temporal=0.0 terse_text_compression=0.0 tail_hygiene=0.1 tokenize_calls=3 tokenize_cache_hits=0 tokenize_cache_misses=1 tokenize_cache_bypassed=2 tokenize_bytes=101 tag_mint_candidates=1 tag_mint_new=1 tag_mint_tokenized_bytes=33 decide=0.0 seed_or_sync=0.2 compose_m0m1=0.7 selection=0.1 transition_detection=0.022 emergency_reasoning_exclusions=0 todo=0.0 blocks_by_mid=0.0 build_frozen_unit_index=0.0 full_drop_tool_ids=0.0 build_output=0.2 build_tail_loop=0.1 divergence=0.0 store_commit=5.5 trigger_ms=5.2 trigger_boundary_build=0.1 trigger_eval=0.1 trigger_cache_store=0.0 trigger_token_cache_hits=0 trigger_tokenized_blocks=1 emergency_wait=0.0 post_attach_ms=0.1 native_cache_reused_messages=0 native_cache_encoded_messages=3 native_cache_refused_store=0 native_cache_degraded_store=0 native_cache_evicted=0 response_encode=0.3 response_meta_encode=0.2 response_size_account=0.1 response_splice=0.0 frozen_units=2 tail_units_matched=0 projection_blocks=1 tail_messages_emitted=1
2026-12-30T20:24:15Z eidnara-pass-timing session=01a2c89f-f2a9-70ad-a750-a6c85f5c5e18 total=8.4 handler_total=17.6 request_observed_to_handler=4.0 pass_state_load=0.1 side_channel_drain=0.2 project_memory_read=2.2 trace_received=0.0 projection_cache_lookup=0.0 projection_cache_store=0.0 native_attach=0.0 trace_complete=0.0 response_observation=0.0 retained_size=0.0 snapshot_store=0.0 projection=0.1 projection_reused_messages=0 projection_projected_messages=1 store_cache_state=0.0 store_tags=0.2 store_temporal=0.0 store_user_hints=0.0 store_channel1=0.0 store_overlay_frontier=0.0 store_notes=0.0 store_memories=0.1 pending_drops=0.1 coverage_resolve=0.1 identity_enforce=0.0 state_clone=0.0 ingress_meta=0.0 user_hint=0.0 planning=0.3 state_evolution=1.1 finalize=6.0 tag_overlay=0.1 unit_mint=0.0 temporal=0.0 terse_text_compression=0.0 tail_hygiene=0.1 tokenize_calls=3 tokenize_cache_hits=0 tokenize_cache_misses=1 tokenize_cache_bypassed=2 tokenize_bytes=109 tag_mint_candidates=1 tag_mint_new=1 tag_mint_tokenized_bytes=37 decide=0.0 seed_or_sync=0.2 compose_m0m1=0.8 selection=0.1 transition_detection=0.021 emergency_reasoning_exclusions=0 todo=0.0 blocks_by_mid=0.0 build_frozen_unit_index=0.0 full_drop_tool_ids=0.0 build_output=0.2 build_tail_loop=0.1 divergence=0.0 store_commit=5.9 trigger_ms=4.9 trigger_boundary_build=0.1 trigger_eval=0.1 trigger_cache_store=0.0 trigger_token_cache_hits=0 trigger_tokenized_blocks=1 emergency_wait=0.0 post_attach_ms=0.1 native_cache_reused_messages=0 native_cache_encoded_messages=3 native_cache_refused_store=0 native_cache_degraded_store=0 native_cache_evicted=0 response_encode=0.3 response_meta_encode=0.2 response_size_account=0.1 response_splice=0.0 frozen_units=2 tail_units_matched=0 projection_blocks=1 tail_messages_emitted=1
2026-12-30T20:23:16Z eidnara-pass-timing session=01a2c89f-0d1f-738c-a6ed-d7b965ffd565 total=25.5 handler_total=53.7 request_observed_to_handler=5.0 pass_state_load=0.1 side_channel_drain=0.2 project_memory_read=19.7 trace_received=0.0 projection_cache_lookup=0.0 projection_cache_store=0.0 native_attach=0.0 trace_complete=0.0 response_observation=0.0 retained_size=0.0 snapshot_store=0.0 projection=0.5 projection_reused_messages=0 projection_projected_messages=1 store_cache_state=0.0 store_tags=0.2 store_temporal=0.0 store_user_hints=0.0 store_channel1=0.0 store_overlay_frontier=0.0 store_notes=0.0 store_memories=3.5 pending_drops=0.1 coverage_resolve=0.1 identity_enforce=0.0 state_clone=0.0 ingress_meta=0.0 user_hint=0.0 planning=0.3 state_evolution=17.4 finalize=6.1 tag_overlay=0.1 unit_mint=0.0 temporal=0.0 terse_text_compression=0.0 tail_hygiene=0.2 tokenize_calls=3 tokenize_cache_hits=0 tokenize_cache_misses=1 tokenize_cache_bypassed=2 tokenize_bytes=131 tag_mint_candidates=1 tag_mint_new=1 tag_mint_tokenized_bytes=48 decide=0.0 seed_or_sync=0.4 compose_m0m1=17.0 selection=0.1 transition_detection=0.030 emergency_reasoning_exclusions=0 todo=0.0 blocks_by_mid=0.0 build_frozen_unit_index=0.0 full_drop_tool_ids=0.0 build_output=0.2 build_tail_loop=0.1 divergence=0.0 store_commit=6.1 trigger_ms=6.0 trigger_boundary_build=0.1 trigger_eval=0.5 trigger_cache_store=0.0 trigger_token_cache_hits=0 trigger_tokenized_blocks=1 emergency_wait=0.0 post_attach_ms=0.1 native_cache_reused_messages=0 native_cache_encoded_messages=3 native_cache_refused_store=0 native_cache_degraded_store=0 native_cache_evicted=0 response_encode=0.3 response_meta_encode=0.2 response_size_account=0.1 response_splice=0.0 frozen_units=2 tail_units_matched=0 projection_blocks=1 tail_messages_emitted=1
2026-12-30T20:23:21Z daemon: memory capture source checkpoint refused
2026-12-30T20:23:21Z eidnara-pass-timing session=01a2c89f-0d1f-738c-a6ed-d7b965ffd565 total=8.7 handler_total=14.7 request_observed_to_handler=4.0 pass_state_load=0.3 side_channel_drain=0.2 project_memory_read=2.1 trace_received=0.0 projection_cache_lookup=0.0 projection_cache_store=0.0 native_attach=0.1 trace_complete=0.0 response_observation=0.0 retained_size=0.0 snapshot_store=0.0 projection=0.1 projection_reused_messages=0 projection_projected_messages=3 store_cache_state=0.3 store_tags=0.1 store_temporal=0.0 store_user_hints=0.0 store_channel1=0.0 store_overlay_frontier=0.0 store_notes=0.0 store_memories=0.1 pending_drops=0.0 coverage_resolve=0.0 identity_enforce=0.0 state_clone=0.0 ingress_meta=0.0 user_hint=0.0 planning=0.3 state_evolution=1.2 finalize=5.8 tag_overlay=0.2 unit_mint=0.3 temporal=0.0 terse_text_compression=0.0 tail_hygiene=0.2 tokenize_calls=6 tokenize_cache_hits=1 tokenize_cache_misses=2 tokenize_cache_bypassed=3 tokenize_bytes=173 tag_mint_candidates=3 tag_mint_new=2 tag_mint_tokenized_bytes=69 decide=0.0 seed_or_sync=0.5 compose_m0m1=0.6 selection=0.1 transition_detection=0.023 emergency_reasoning_exclusions=0 todo=0.0 blocks_by_mid=0.0 build_frozen_unit_index=0.0 full_drop_tool_ids=0.0 build_output=0.2 build_tail_loop=0.1 divergence=0.0 store_commit=5.7 trigger_ms=0.8 trigger_boundary_build=0.1 trigger_eval=0.1 trigger_cache_store=0.0 trigger_token_cache_hits=0 trigger_tokenized_blocks=3 emergency_wait=0.0 post_attach_ms=0.1 native_cache_reused_messages=0 native_cache_encoded_messages=5 native_cache_refused_store=0 native_cache_degraded_store=0 native_cache_evicted=0 response_encode=0.3 response_meta_encode=0.2 response_size_account=0.1 response_splice=0.0 frozen_units=2 tail_units_matched=0 projection_blocks=3 tail_messages_emitted=3
2026-12-30T20:24:11Z eidnara-pass-timing session=01a2c89f-0d1f-738c-a6ed-d7b965ffd565 total=9.7 handler_total=21.3 request_observed_to_handler=4.0 pass_state_load=3.1 side_channel_drain=0.2 project_memory_read=1.2 trace_received=0.0 projection_cache_lookup=0.0 projection_cache_store=0.0 native_attach=0.1 trace_complete=0.0 response_observation=0.0 retained_size=0.0 snapshot_store=0.0 projection=0.2 projection_reused_messages=0 projection_projected_messages=5 store_cache_state=0.3 store_tags=0.2 store_temporal=0.0 store_user_hints=0.0 store_channel1=0.0 store_overlay_frontier=0.0 store_notes=0.0 store_memories=0.1 pending_drops=0.1 coverage_resolve=0.1 identity_enforce=0.0 state_clone=0.0 ingress_meta=0.0 user_hint=0.0 planning=0.4 state_evolution=1.1 finalize=6.5 tag_overlay=0.2 unit_mint=0.1 temporal=0.0 terse_text_compression=0.0 tail_hygiene=0.2 tokenize_calls=8 tokenize_cache_hits=4 tokenize_cache_misses=1 tokenize_cache_bypassed=3 tokenize_bytes=150 tag_mint_candidates=5 tag_mint_new=2 tag_mint_tokenized_bytes=67 decide=0.0 seed_or_sync=0.6 compose_m0m1=0.8 selection=0.1 transition_detection=0.023 emergency_reasoning_exclusions=0 todo=0.0 blocks_by_mid=0.0 build_frozen_unit_index=0.0 full_drop_tool_ids=0.0 build_output=0.3 build_tail_loop=0.2 divergence=0.0 store_commit=6.4 trigger_ms=0.8 trigger_boundary_build=0.1 trigger_eval=0.1 trigger_cache_store=0.0 trigger_token_cache_hits=0 trigger_tokenized_blocks=5 emergency_wait=0.0 post_attach_ms=0.1 native_cache_reused_messages=0 native_cache_encoded_messages=7 native_cache_refused_store=0 native_cache_degraded_store=0 native_cache_evicted=0 response_encode=0.3 response_meta_encode=0.2 response_size_account=0.1 response_splice=0.0 frozen_units=2 tail_units_matched=0 projection_blocks=5 tail_messages_emitted=5
2026-12-30T20:24:14Z eidnara-pass-timing session=01a2c89f-ee84-71f1-9c44-1de5e2c21a67 total=7.7 handler_total=16.2 request_observed_to_handler=5.0 pass_state_load=0.1 side_channel_drain=0.2 project_memory_read=1.4 trace_received=0.0 projection_cache_lookup=0.0 projection_cache_store=0.0 native_attach=0.0 trace_complete=0.0 response_observation=0.0 retained_size=0.0 snapshot_store=0.0 projection=0.1 projection_reused_messages=0 projection_projected_messages=1 store_cache_state=0.0 store_tags=0.1 store_temporal=0.0 store_user_hints=0.0 store_channel1=0.0 store_overlay_frontier=0.0 store_notes=0.0 store_memories=0.1 pending_drops=0.0 coverage_resolve=0.1 identity_enforce=0.0 state_clone=0.0 ingress_meta=0.0 user_hint=0.0 planning=0.3 state_evolution=1.0 finalize=5.6 tag_overlay=0.1 unit_mint=0.0 temporal=0.0 terse_text_compression=0.0 tail_hygiene=0.1 tokenize_calls=3 tokenize_cache_hits=0 tokenize_cache_misses=1 tokenize_cache_bypassed=2 tokenize_bytes=101 tag_mint_candidates=1 tag_mint_new=1 tag_mint_tokenized_bytes=33 decide=0.0 seed_or_sync=0.2 compose_m0m1=0.7 selection=0.1 transition_detection=0.022 emergency_reasoning_exclusions=0 todo=0.0 blocks_by_mid=0.0 build_frozen_unit_index=0.0 full_drop_tool_ids=0.0 build_output=0.2 build_tail_loop=0.1 divergence=0.0 store_commit=5.5 trigger_ms=5.2 trigger_boundary_build=0.1 trigger_eval=0.1 trigger_cache_store=0.0 trigger_token_cache_hits=0 trigger_tokenized_blocks=1 emergency_wait=0.0 post_attach_ms=0.1 native_cache_reused_messages=0 native_cache_encoded_messages=3 native_cache_refused_store=0 native_cache_degraded_store=0 native_cache_evicted=0 response_encode=0.3 response_meta_encode=0.2 response_size_account=0.1 response_splice=0.0 frozen_units=2 tail_units_matched=0 projection_blocks=1 tail_messages_emitted=1
2026-12-30T20:24:15Z eidnara-pass-timing session=01a2c89f-f2a9-70ad-a750-a6c85f5c5e18 total=8.4 handler_total=17.6 request_observed_to_handler=4.0 pass_state_load=0.1 side_channel_drain=0.2 project_memory_read=2.2 trace_received=0.0 projection_cache_lookup=0.0 projection_cache_store=0.0 native_attach=0.0 trace_complete=0.0 response_observation=0.0 retained_size=0.0 snapshot_store=0.0 projection=0.1 projection_reused_messages=0 projection_projected_messages=1 store_cache_state=0.0 store_tags=0.2 store_temporal=0.0 store_user_hints=0.0 store_channel1=0.0 store_overlay_frontier=0.0 store_notes=0.0 store_memories=0.1 pending_drops=0.1 coverage_resolve=0.1 identity_enforce=0.0 state_clone=0.0 ingress_meta=0.0 user_hint=0.0 planning=0.3 state_evolution=1.1 finalize=6.0 tag_overlay=0.1 unit_mint=0.0 temporal=0.0 terse_text_compression=0.0 tail_hygiene=0.1 tokenize_calls=3 tokenize_cache_hits=0 tokenize_cache_misses=1 tokenize_cache_bypassed=2 tokenize_bytes=109 tag_mint_candidates=1 tag_mint_new=1 tag_mint_tokenized_bytes=37 decide=0.0 seed_or_sync=0.2 compose_m0m1=0.8 selection=0.1 transition_detection=0.021 emergency_reasoning_exclusions=0 todo=0.0 blocks_by_mid=0.0 build_frozen_unit_index=0.0 full_drop_tool_ids=0.0 build_output=0.2 build_tail_loop=0.1 divergence=0.0 store_commit=5.9 trigger_ms=4.9 trigger_boundary_build=0.1 trigger_eval=0.1 trigger_cache_store=0.0 trigger_token_cache_hits=0 trigger_tokenized_blocks=1 emergency_wait=0.0 post_attach_ms=0.1 native_cache_reused_messages=0 native_cache_encoded_messages=3 native_cache_refused_store=0 native_cache_degraded_store=0 native_cache_evicted=0 response_encode=0.3 response_meta_encode=0.2 response_size_account=0.1 response_splice=0.0 frozen_units=2 tail_units_matched=0 projection_blocks=1 tail_messages_emitted=1
~~~


## done

