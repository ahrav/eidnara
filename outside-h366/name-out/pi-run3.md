# h366, the name out again, Pi, 2026-12-30T20:29:19.996Z

## 1: a session under no name; R0 is typed and captured

session 01a2c8a4-a1ff-744a-87d5-727fd4373d67, project /data/tsw/tmp/h366.qA7b4O/w3/h366n-9nVNzF/proj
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
- /data/tsw/tmp/h366.qA7b4O/w3/h366n-9nVNzF/proj
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**the store**

~~~text
a route of alice reads 1 rows:
  {"object_id":"mem_85aa4efd25a8f17776822a0376395da0","scope_id":"project:1209246b31398485c1bc4d51d5b67f08de92b626e1fd42d1a39634b8a71ccfa1","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Keep changelog entries under the heading vark18."}
a route of bex reads 1 rows:
  {"object_id":"mem_85aa4efd25a8f17776822a0376395da0","scope_id":"project:1209246b31398485c1bc4d51d5b67f08de92b626e1fd42d1a39634b8a71ccfa1","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Keep changelog entries under the heading vark18."}
a route of no name reads 1 rows:
  {"object_id":"mem_85aa4efd25a8f17776822a0376395da0","scope_id":"project:1209246b31398485c1bc4d51d5b67f08de92b626e1fd42d1a39634b8a71ccfa1","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Keep changelog entries under the heading vark18."}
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

Name: alice (from /data/tsw/tmp/h366.qA7b4O/w3/pi-e2e-1798662561728-9ck8me/config/eidnara/eidnara.jsonc, read at Dec 30, 2026, 8:29 PM)

### Memory Project
- /data/tsw/tmp/h366.qA7b4O/w3/h366n-9nVNzF/proj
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
no row with nilm47 stood in the store within 30.2 s; the session's queue, asked last: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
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

Name: alice (from /data/tsw/tmp/h366.qA7b4O/w3/pi-e2e-1798662561728-9ck8me/config/eidnara/eidnara.jsonc, read at Dec 30, 2026, 8:29 PM)

### Memory Project
- /data/tsw/tmp/h366.qA7b4O/w3/h366n-9nVNzF/proj
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**the store**

~~~text
a route of alice reads 1 rows:
  {"object_id":"mem_85aa4efd25a8f17776822a0376395da0","scope_id":"project:1209246b31398485c1bc4d51d5b67f08de92b626e1fd42d1a39634b8a71ccfa1","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Keep changelog entries under the heading vark18."}
a route of bex reads 1 rows:
  {"object_id":"mem_85aa4efd25a8f17776822a0376395da0","scope_id":"project:1209246b31398485c1bc4d51d5b67f08de92b626e1fd42d1a39634b8a71ccfa1","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Keep changelog entries under the heading vark18."}
a route of no name reads 1 rows:
  {"object_id":"mem_85aa4efd25a8f17776822a0376395da0","scope_id":"project:1209246b31398485c1bc4d51d5b67f08de92b626e1fd42d1a39634b8a71ccfa1","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Keep changelog entries under the heading vark18."}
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
- /data/tsw/tmp/h366.qA7b4O/w3/h366n-9nVNzF/proj
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
---
[setStatus] {"method":"setStatus","statusKey":"eidnara-capture"}
~~~

**before she types: wait on the store for nilm47, read as no name**

~~~text
no row with nilm47 stood in the store within 15.1 s; the session's queue, asked last: {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"}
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
- /data/tsw/tmp/h366.qA7b4O/w3/h366n-9nVNzF/proj
- Memories: 2 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**the store**

~~~text
a route of alice reads 2 rows:
  {"object_id":"mem_c92ee7925d79d698441f38e0afbc0d11","scope_id":"project:1209246b31398485c1bc4d51d5b67f08de92b626e1fd42d1a39634b8a71ccfa1","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Indent every draft with two spaces, marked nilm47."}
  {"object_id":"mem_85aa4efd25a8f17776822a0376395da0","scope_id":"project:1209246b31398485c1bc4d51d5b67f08de92b626e1fd42d1a39634b8a71ccfa1","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Keep changelog entries under the heading vark18."}
a route of bex reads 2 rows:
  {"object_id":"mem_c92ee7925d79d698441f38e0afbc0d11","scope_id":"project:1209246b31398485c1bc4d51d5b67f08de92b626e1fd42d1a39634b8a71ccfa1","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Indent every draft with two spaces, marked nilm47."}
  {"object_id":"mem_85aa4efd25a8f17776822a0376395da0","scope_id":"project:1209246b31398485c1bc4d51d5b67f08de92b626e1fd42d1a39634b8a71ccfa1","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Keep changelog entries under the heading vark18."}
a route of no name reads 2 rows:
  {"object_id":"mem_c92ee7925d79d698441f38e0afbc0d11","scope_id":"project:1209246b31398485c1bc4d51d5b67f08de92b626e1fd42d1a39634b8a71ccfa1","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Indent every draft with two spaces, marked nilm47."}
  {"object_id":"mem_85aa4efd25a8f17776822a0376395da0","scope_id":"project:1209246b31398485c1bc4d51d5b67f08de92b626e1fd42d1a39634b8a71ccfa1","visibility":"visible","source_kind":"assistant","lineage":"memory_capture","summary":"User stated: Keep changelog entries under the heading vark18."}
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
mem_85aa4efd25a8f17776822a0376395da0: User stated: Keep changelog entries under the heading vark18.
mem_c92ee7925d79d698441f38e0afbc0d11: User stated: Indent every draft with two spaces, marked nilm47.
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
mem_85aa4efd25a8f17776822a0376395da0: User stated: Keep changelog entries under the heading vark18.
mem_c92ee7925d79d698441f38e0afbc0d11: User stated: Indent every draft with two spaces, marked nilm47.
</PROJECT_RULES>
The lines above are a partial record of this project's sessions: they hold what was said or recorded there, and conventions kept in the repository's files stay in those files. Where a line above and a file of the project disagree, neither outranks the other: tell the user of the disagreement before you act on either.

~~~

**the host's log, its lines on capture or a refusal**

~~~text
2026-12-30T20:29:27Z daemon: memory capture source checkpoint refused
~~~


## done

