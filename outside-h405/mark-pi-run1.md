# Outside seat h405: one typed mark of a second person on a note of the project's, in Pi

**mirel's agent writes a note for the project**

~~~text
{"action":"create","outcome":"applied","commitSeq":1,"knownAsOf":1,"objectId":"mem_10fb9f6d928106fc74a863de8810a0d9","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_10fb9f6d928106fc74a863de8810a0d9"]}
~~~

**tovik types `/eidnara-memory-mark list`**

~~~text
response: {"id":"pi-e2e-2","type":"response","command":"prompt","success":true,"data":{"disposition":"handled"}}
{"type":"extension_ui_request","id":"72a4aa7a-8730-4e25-bf4d-8dc5d2d00657","method":"notify","message":"## Eidnara Memory\n\n1 memory of /data/tsw/tmp/opencode-e2e-h405m-DDOAZc/work, page 1 of 1.\nThis session reads as \"tovik\": 0 of them are kept under that name, 1 for the project.\n\n- mem_10fb9f6d928106fc74a863de8810a0d9\n  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02.\n\n\"block\": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.\n\"yours\": kept under the name \"tovik\", for the sessions of this project that name it. A mark changes it for them alone.\n\"the project's\": kept for every session of this project, whatever name it has. A mark changes it for all of them.\nA memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).\nFind one by words of its text or by its id:\n/eidnara-memory-mark list WORDS\nTake one out of the block. You confirm it first, and it stays listed here:\n/eidnara-memory-mark mark_stale ID","notifyType":"info"}
{"type":"extension_ui_request","id":"030e14a7-5994-496c-841b-6db7b11a3501","method":"notify","message":"Your configuration sends the calls to anthropic to 127.0.0.1:43203, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.","notifyType":"warning"}
{"type":"extension_ui_request","id":"9eed423a-001b-4e25-9ad4-96a579ccbaae","method":"setStatus","statusKey":"eidnara-capture"}
{"type":"extension_ui_request","id":"a82dce0a-fea4-49c0-844f-f7ecfb5be7d0","method":"setStatus","statusKey":"eidnara-capture"}
~~~

**tovik types `/eidnara-memory-mark mark_stale mem_10fb9f6d928106fc74a863de8810a0d9`**

~~~text
response: {"id":"pi-e2e-3","type":"response","command":"prompt","success":true,"data":{"disposition":"handled"}}
{"type":"entry_appended","entry":{"type":"custom","customType":"eidnara-status","data":{"title":"/eidnara-memory-mark","text":"## Eidnara Memory: Applied\n\nmark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. The plugin's own scan, which answers a search of more than 16 words and any search while ranked search is not available, can still find it, behind the others. Its text stays in the store, and the model that reads your messages for memory can still be given it: `explicit_reject` hides it from every read.\nDisposition active -> stale, by mark_stale on mem_10fb9f6d928106fc74a863de8810a0d9\nTo have it back, state the rule again. A rule stored again has a new id.\nReceipt #2.\nThis memory is kept for the project and not under the name \"tovik\": a mark on it holds for every session of this project, whatever name it has.\nThis mark does not hold the rule back in a session that names a person: captured there again, it is kept under that session's name, and sessions of another name, or of none, stay without it.","level":"success","details":{"sessionId":"01a2ca73-7e95-7065-98d3-7fa334d0d5d0","outcome":{"kind":"applied","result":{"object_id":"mem_10fb9f6d928106fc74a863de8810a0d9","event":"mark_stale","outcome":"deny","previous_disposition":"active","disposition":"stale","denied":false},"commitSeq":2,"replayed":false,"visibilityChanged":false,"reach":"This memory is kept for the project and not under the name \"tovik\": a mark on it holds for every session of this project, whatever name it has."}}},"id":"69abed0f","parentId":"8f9be851","timestamp":"2026-12-31T04:55:00.669Z"}}
~~~

**mirel types `/eidnara-memory-mark list`**

~~~text
response: {"id":"pi-e2e-2","type":"response","command":"prompt","success":true,"data":{"disposition":"handled"}}
{"type":"extension_ui_request","id":"abdfabe1-bf66-4cb4-9248-cd17d8bf9348","method":"notify","message":"## Eidnara Memory\n\n1 memory of /data/tsw/tmp/opencode-e2e-h405m-DDOAZc/work, page 1 of 1.\nThis session reads as \"mirel\": 0 of them are kept under that name, 1 for the project.\n\n- mem_10fb9f6d928106fc74a863de8810a0d9\n  stale, not in block, the project's: The nightly build writes every log below the directory hx02.\n\n\"block\": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.\n\"yours\": kept under the name \"mirel\", for the sessions of this project that name it. A mark changes it for them alone.\n\"the project's\": kept for every session of this project, whatever name it has. A mark changes it for all of them.\n\"stale\": it was marked so. To have it back, state the rule again in a session that is captured: it is then kept under that session's name, or for the project where it has none.\nFind one by words of its text or by its id:\n/eidnara-memory-mark list WORDS\nTake one out of the block. You confirm it first, and it stays listed here:\n/eidnara-memory-mark mark_stale ID","notifyType":"info"}
{"type":"extension_ui_request","id":"76751e38-5bad-4394-8e89-160cccb1a9e9","method":"notify","message":"Your configuration sends the calls to anthropic to 127.0.0.1:43203, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.","notifyType":"warning"}
{"type":"extension_ui_request","id":"ae55387d-2d18-414f-9cb6-a04b27e415c7","method":"setStatus","statusKey":"eidnara-capture"}
{"type":"extension_ui_request","id":"5e64b9fd-3029-4fea-b3d2-5e413fc1530e","method":"setStatus","statusKey":"eidnara-capture"}
~~~

