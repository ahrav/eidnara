# Outside seat h405: a typed correction of an agent's note, in OpenCode

## 1. mirel's agent writes two notes for the project and one for her

**mirel's agent, for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hz02.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":1,"knownAsOf":1,"objectId":"mem_aec2567cfe5c387ce7fc2e02bab82809","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_aec2567cfe5c387ce7fc2e02bab82809"]}
~~~

**mirel's agent, for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"The staging host of the project is named hz03.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":3,"knownAsOf":3,"objectId":"mem_283086198a4ca02ab9364085662f6f12","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_283086198a4ca02ab9364085662f6f12"]}
~~~

**mirel's agent, nothing said: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Open every report for me in the viewer hz01."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":4,"knownAsOf":4,"objectId":"mem_1ff00d18fe48e69fd342dfdb0ab9e99f","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_1ff00d18fe48e69fd342dfdb0ab9e99f"]}
~~~

## 2. tovik types a correction of the first note of the project's

**the reading model is shown, beside the message `The nightly build writes every log below the directory hz20 now, and no longer below hz02.`, these stored memories**

~~~text
{"id":"m1","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hz02.","can_replace":false,"user_statement":false}
{"id":"m2","category":"PROJECT_RULES","content":"The staging host of the project is named hz03.","can_replace":false,"user_statement":false}
~~~

**tovik types `The nightly build writes every log below the directory hz20 now, and no longer below hz02.`; the toasts of the server up to the end of the next turn**

~~~text
(none)
~~~

**tovik types `/eidnara-memory-mark list`**

~~~text
Eidnara Memory

3 memories of /data/tsw/tmp/opencode-e2e-h405d-NIw9OK/work, page 1 of 1.
This session reads as "tovik": 1 of them are kept under that name, 2 for the project.

- mem_734d8eb9b17cc45e7ba6beaba92be0bb
  block, yours: User stated: The nightly build writes every log below the directory hz20 now, and no longe…
- mem_283086198a4ca02ab9364085662f6f12
  not in block (written with the memory tool; a search finds it), the project's: The staging host of the project is named hz03.
- mem_aec2567cfe5c387ce7fc2e02bab82809
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hz02.
~~~

## 3. mirel types a correction of her own note

**the reading model is shown, beside the message `Open every report for me in the viewer hz21 now, and no longer in hz01.`, these stored memories**

~~~text
{"id":"m1","category":"PROJECT_RULES","content":"Open every report for me in the viewer hz01.","can_replace":true,"user_statement":false}
{"id":"m2","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hz02.","can_replace":false,"user_statement":false}
{"id":"m3","category":"PROJECT_RULES","content":"The staging host of the project is named hz03.","can_replace":false,"user_statement":false}
~~~

**mirel types `Open every report for me in the viewer hz21 now, and no longer in hz01.`; the toasts of the server up to the end of the next turn**

~~~text
(none)
~~~

**mirel types `/eidnara-memory-mark list`**

~~~text
Eidnara Memory

3 memories of /data/tsw/tmp/opencode-e2e-h405d-NIw9OK/work, page 1 of 1.
This session reads as "mirel": 1 of them are kept under that name, 2 for the project.

- mem_f70e20fdc26f80469a116768a8c55367
  block, yours: User stated: Open every report for me in the viewer hz21 now, and no longer in hz01.
- mem_283086198a4ca02ab9364085662f6f12
  not in block (written with the memory tool; a search finds it), the project's: The staging host of the project is named hz03.
- mem_aec2567cfe5c387ce7fc2e02bab82809
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hz02.
~~~

## 4. A session that names nobody types a correction of the second note of the project's

**the reading model is shown, beside the message `The staging host of the project is named hz22 now, and no longer hz03.`, these stored memories**

~~~text
{"id":"m1","category":"PROJECT_RULES","content":"The staging host of the project is named hz03.","can_replace":true,"user_statement":false}
{"id":"m2","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hz02.","can_replace":true,"user_statement":false}
~~~

**nobody types `The staging host of the project is named hz22 now, and no longer hz03.`; the toasts of the server up to the end of the next turn**

~~~text
(none)
~~~

**nobody types `/eidnara-memory-mark list`**

~~~text
Eidnara Memory

2 memories of /data/tsw/tmp/opencode-e2e-h405d-NIw9OK/work, page 1 of 1.

- mem_b2191ffeb49b31f557a9a1ab7f6d5d10
  block: User stated: The staging host of the project is named hz22 now, and no longer hz03.
- mem_aec2567cfe5c387ce7fc2e02bab82809
  not in block (written with the memory tool; a search finds it): The nightly build writes every log below the directory hz02.
~~~

## 5. What each named person lists at the end

**tovik types `/eidnara-memory-mark list`**

~~~text
Eidnara Memory

3 memories of /data/tsw/tmp/opencode-e2e-h405d-NIw9OK/work, page 1 of 1.
This session reads as "tovik": 1 of them are kept under that name, 2 for the project.

- mem_b2191ffeb49b31f557a9a1ab7f6d5d10
  block, the project's: User stated: The staging host of the project is named hz22 now, and no longer hz03.
- mem_734d8eb9b17cc45e7ba6beaba92be0bb
  block, yours: User stated: The nightly build writes every log below the directory hz20 now, and no longe…
- mem_aec2567cfe5c387ce7fc2e02bab82809
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hz02.
~~~

**mirel types `/eidnara-memory-mark list`**

~~~text
Eidnara Memory

3 memories of /data/tsw/tmp/opencode-e2e-h405d-NIw9OK/work, page 1 of 1.
This session reads as "mirel": 1 of them are kept under that name, 2 for the project.

- mem_b2191ffeb49b31f557a9a1ab7f6d5d10
  block, the project's: User stated: The staging host of the project is named hz22 now, and no longer hz03.
- mem_f70e20fdc26f80469a116768a8c55367
  block, yours: User stated: Open every report for me in the viewer hz21 now, and no longer in hz01.
- mem_aec2567cfe5c387ce7fc2e02bab82809
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hz02.
~~~

