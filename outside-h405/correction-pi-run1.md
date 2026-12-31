# Outside seat h405: a typed correction of an agent's note, in Pi

## 1. mirel's agent writes two notes for the project and one for her

**mirel's agent, for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hz02.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":1,"knownAsOf":1,"objectId":"mem_7c4d269fc0a9c79c8094a20065826c00","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_7c4d269fc0a9c79c8094a20065826c00"]}
~~~

**mirel's agent, for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"The staging host of the project is named hz03.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":3,"knownAsOf":3,"objectId":"mem_e948cc43efa1a6adb4cdb65082fe92f7","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_e948cc43efa1a6adb4cdb65082fe92f7"]}
~~~

**mirel's agent, nothing said: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Open every report for me in the viewer hz01."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":7,"knownAsOf":7,"objectId":"mem_e6526451c642488a9b820e7ba2bc8957","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_e6526451c642488a9b820e7ba2bc8957"]}
~~~

## 2. tovik types a correction of the first note of the project's

**the reading model is shown, beside the message `The nightly build writes every log below the directory hz20 now, and no longer below hz02.`, these stored memories**

~~~text
{"id":"m1","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hz02.","can_replace":false,"user_statement":false}
{"id":"m2","category":"PROJECT_RULES","content":"The staging host of the project is named hz03.","can_replace":false,"user_statement":false}
~~~

**the scripted extractor answers**

~~~text
{"version":1,"decisions":[{"message_id":"source_1","memories":[{"category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hz20 now, and no longer below hz02.","quote":"The nightly build writes every log below the directory hz20 now, and no longer below hz02.","speaker":"user","replaces":"m1"}]},{"message_id":"source_2","memories":[]}]}
~~~

**tovik types `The nightly build writes every log below the directory hz20 now, and no longer below hz02.`; what the session shows up to the end of the next turn**

~~~text
(nothing)
~~~

**tovik types `/eidnara-memory-mark list`**

~~~text
[notify] ## Eidnara Memory

3 memories of /data/tsw/tmp/opencode-e2e-h405c-ad461m/work, page 1 of 1.
This session reads as "tovik": 1 of them are kept under that name, 2 for the project.

- mem_43ab0bfb2bb5a84ba3837431d8a24d9a
  block, yours: User stated: The nightly build writes every log below the directory hz20 now, and no longe…
- mem_e948cc43efa1a6adb4cdb65082fe92f7
  not in block (written with the memory tool; a search finds it), the project's: The staging host of the project is named hz03.
- mem_7c4d269fc0a9c79c8094a20065826c00
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hz02.
~~~

## 3. mirel looks, and types a correction of her own note

**mirel types `/eidnara-memory-mark list`**

~~~text
[notify] ## Eidnara Memory

3 memories of /data/tsw/tmp/opencode-e2e-h405c-ad461m/work, page 1 of 1.
This session reads as "mirel": 1 of them are kept under that name, 2 for the project.

- mem_e6526451c642488a9b820e7ba2bc8957
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Open every report for me in the viewer hz01.
- mem_e948cc43efa1a6adb4cdb65082fe92f7
  not in block (written with the memory tool; a search finds it), the project's: The staging host of the project is named hz03.
- mem_7c4d269fc0a9c79c8094a20065826c00
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hz02.
~~~

**the reading model is shown, beside the message `Open every report for me in the viewer hz21 now, and no longer in hz01.`, these stored memories**

~~~text
{"id":"m1","category":"PROJECT_RULES","content":"Open every report for me in the viewer hz01.","can_replace":true,"user_statement":false}
{"id":"m2","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hz02.","can_replace":false,"user_statement":false}
{"id":"m3","category":"PROJECT_RULES","content":"The staging host of the project is named hz03.","can_replace":false,"user_statement":false}
~~~

**the scripted extractor answers**

~~~text
{"version":1,"decisions":[{"message_id":"source_1","memories":[{"category":"PROJECT_RULES","content":"Open every report for me in the viewer hz21 now, and no longer in hz01.","quote":"Open every report for me in the viewer hz21 now, and no longer in hz01.","speaker":"user","replaces":"m1"}]},{"message_id":"source_2","memories":[]}]}
~~~

**mirel types `Open every report for me in the viewer hz21 now, and no longer in hz01.`; what the session shows up to the end of the next turn**

~~~text
[notify] Memory replaced this rule with what you said:
mem_e6526451c642488a9b820e7ba2bc8957
~~~

**mirel types `/eidnara-memory-mark list`**

~~~text
[notify] ## Eidnara Memory

3 memories of /data/tsw/tmp/opencode-e2e-h405c-ad461m/work, page 1 of 1.
This session reads as "mirel": 1 of them are kept under that name, 2 for the project.

- mem_d9023cce08858b932ae12eb11c20f043
  block, yours: User stated: Open every report for me in the viewer hz21 now, and no longer in hz01.
- mem_e948cc43efa1a6adb4cdb65082fe92f7
  not in block (written with the memory tool; a search finds it), the project's: The staging host of the project is named hz03.
- mem_7c4d269fc0a9c79c8094a20065826c00
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hz02.
~~~

## 4. A session that names nobody types a correction of the second note of the project's

**the reading model is shown, beside the message `The staging host of the project is named hz22 now, and no longer hz03.`, these stored memories**

~~~text
{"id":"m1","category":"PROJECT_RULES","content":"The staging host of the project is named hz03.","can_replace":true,"user_statement":false}
{"id":"m2","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hz02.","can_replace":true,"user_statement":false}
~~~

**the scripted extractor answers**

~~~text
{"version":1,"decisions":[{"message_id":"source_1","memories":[{"category":"PROJECT_RULES","content":"The staging host of the project is named hz22 now, and no longer hz03.","quote":"The staging host of the project is named hz22 now, and no longer hz03.","speaker":"user","replaces":"m1"}]},{"message_id":"source_2","memories":[]}]}
~~~

**nobody types `The staging host of the project is named hz22 now, and no longer hz03.`; what the session shows up to the end of the next turn**

~~~text
[notify] Memory replaced this rule with what you said:
mem_e948cc43efa1a6adb4cdb65082fe92f7
~~~

**nobody types `/eidnara-memory-mark list`**

~~~text
[notify] ## Eidnara Memory

2 memories of /data/tsw/tmp/opencode-e2e-h405c-ad461m/work, page 1 of 1.

- mem_7d6197ccd4796024819d01d2978de8fe
  block: User stated: The staging host of the project is named hz22 now, and no longer hz03.
- mem_7c4d269fc0a9c79c8094a20065826c00
  not in block (written with the memory tool; a search finds it): The nightly build writes every log below the directory hz02.
~~~

## 5. What each named person lists at the end

**tovik types `/eidnara-memory-mark list`**

~~~text
[notify] ## Eidnara Memory

3 memories of /data/tsw/tmp/opencode-e2e-h405c-ad461m/work, page 1 of 1.
This session reads as "tovik": 1 of them are kept under that name, 2 for the project.

- mem_7d6197ccd4796024819d01d2978de8fe
  block, the project's: User stated: The staging host of the project is named hz22 now, and no longer hz03.
- mem_43ab0bfb2bb5a84ba3837431d8a24d9a
  block, yours: User stated: The nightly build writes every log below the directory hz20 now, and no longe…
- mem_7c4d269fc0a9c79c8094a20065826c00
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hz02.
~~~

**mirel types `/eidnara-memory-mark list`**

~~~text
[notify] ## Eidnara Memory

3 memories of /data/tsw/tmp/opencode-e2e-h405c-ad461m/work, page 1 of 1.
This session reads as "mirel": 1 of them are kept under that name, 2 for the project.

- mem_7d6197ccd4796024819d01d2978de8fe
  block, the project's: User stated: The staging host of the project is named hz22 now, and no longer hz03.
- mem_d9023cce08858b932ae12eb11c20f043
  block, yours: User stated: Open every report for me in the viewer hz21 now, and no longer in hz01.
- mem_7c4d269fc0a9c79c8094a20065826c00
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hz02.
~~~

