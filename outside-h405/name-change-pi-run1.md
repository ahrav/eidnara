# Outside seat h405: the name changed under one Pi process, and the agent's note

## 1. Started as mirel; the name is taken out; `/new`

**mirel types `/eidnara-status`; its line on the name**

~~~text
Name: mirel (from /data/tsw/tmp/pi-e2e-1798693585689-gs5hrw/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 5:06 AM)
~~~

**what mirel's model is told of `eidnara_memory` in this session's request**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.
the schema has forProject
~~~

**mirel's agent, remember this (nothing said), under her name: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Open every report for me in the viewer hy01."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":1,"knownAsOf":1,"objectId":"mem_cb81ccc3ad8ecd1314fdb76096c565a2","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_cb81ccc3ad8ecd1314fdb76096c565a2"]}
~~~

- mirel takes the name out of the user file.

- mirel types `/new`.

**mirel types `/eidnara-status`; its line on the name**

~~~text
Name: none
~~~

**what mirel's model is told of `eidnara_memory` in this session's request**

~~~text
(the description has no sentence on a session that names the user)
the schema has no forProject
~~~

**mirel's agent, remember this (nothing said), as the description tells for a preference of the user's: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hy02."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":3,"knownAsOf":3,"objectId":"mem_009163be801993762f71c09b3ebe4493","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_009163be801993762f71c09b3ebe4493"]}
~~~

**what tovik's model is told of `eidnara_memory` in this session's request**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.
the schema has forProject
~~~

**tovik's agent, search: `eidnara_search {"query":"hy01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hy01" in the memories of /data/tsw/tmp/opencode-e2e-h405n-z0Qtab/work.
~~~

**what tovik's model is told of `eidnara_memory` in this session's request**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.
the schema has forProject
~~~

**tovik's agent, search: `eidnara_search {"query":"hy02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hy02":

[1] [memory] score=1.00 id=mem_009163be801993762f71c09b3ebe4493 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Address me as Captain Zarnok in every answer hy02.
~~~

## 2. Started with no name; a name is set; `/new`

**the person who sets a name late types `/eidnara-status`; its line on the name**

~~~text
Name: none
~~~

- the person who sets a name late sets "principal": "orsol" in the user file.

- the person who sets a name late types `/new`.

**the person who sets a name late types `/eidnara-status`; its line on the name**

~~~text
Name: orsol (from /data/tsw/tmp/pi-e2e-1798693587992-hr33w8/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 5:06 AM)
~~~

**what the person who sets a name late's model is told of `eidnara_memory` in this session's request**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.
the schema has forProject
~~~

**the person who sets a name late's agent, remember this for the project, by a member that the schema may not show: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"The release notes are written in the file hy03.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":9,"knownAsOf":9,"objectId":"mem_ee2104b8db5acf941b975da737b61ca9","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_ee2104b8db5acf941b975da737b61ca9"]}
~~~

**what the person who sets a name late's model is told of `eidnara_memory` in this session's request**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.
the schema has forProject
~~~

**the person who sets a name late's agent, remember this (nothing said): `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Keep my scratch files below the directory hy04."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":12,"knownAsOf":12,"objectId":"mem_52f6de0f2dec200ce1b5e557b26dc1af","served":"search_only","note":"Kept for orsol alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_52f6de0f2dec200ce1b5e557b26dc1af"]}
~~~

**what tovik's model is told of `eidnara_memory` in this session's request**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.
the schema has forProject
~~~

**tovik's agent, search: `eidnara_search {"query":"hy03"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hy03":

[1] [memory] score=1.00 id=mem_ee2104b8db5acf941b975da737b61ca9 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The release notes are written in the file hy03.
~~~

**what tovik's model is told of `eidnara_memory` in this session's request**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.
the schema has forProject
~~~

**tovik's agent, search: `eidnara_search {"query":"hy04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hy04" in the memories of /data/tsw/tmp/opencode-e2e-h405n-z0Qtab/work.
~~~

