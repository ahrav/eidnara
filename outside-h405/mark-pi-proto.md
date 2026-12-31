# Outside seat h405: one typed mark of a second person on a note of the project's, in Pi

**mirel's agent writes a note for the project**

~~~text
{"action":"create","outcome":"applied","commitSeq":1,"knownAsOf":1,"objectId":"mem_5417d3138d7e4ba7c6a7463e4839834c","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_5417d3138d7e4ba7c6a7463e4839834c"]}
~~~

**tovik types `/eidnara-memory-mark list`**

~~~text
response: {"id":"pi-e2e-2","type":"response","command":"prompt","success":true,"data":{"disposition":"handled"}}
{"type":"extension_ui_request","id":"c38bf71f-6957-4e52-8a1f-6bef30a07c43","method":"notify","message":"## Eidnara Memory\n\n1 memory of /data/tsw/tmp/opencode-e2e-h405m-92jV0y/work, page 1 of 1.\nThis session reads as \"tovik\": 0 of them are kept under that name, 1 for the project.\n\n- mem_5417d3138d7e4ba7c6a7463e4839834c\n  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02.\n\n\"block\": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.\n\"yours\": kept under the name \"tovik\", for the sessions of this project that name it. A mark changes it for them alone.\n\"the project's\": kept for every session of this project, whatever name it has. A mark changes it for all of them.\nA memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).\nFind one by words of its text or by its id:\n/eidnara-memory-mark list WORDS\nTake one out of the block. You confirm it first, and it stays listed here:\n/eidnara-memory-mark mark_stale ID","notifyType":"info"}
{"type":"extension_ui_request","id":"066307aa-3238-44ef-b30b-c28c0c8fdcec","method":"notify","message":"Your configuration sends the calls to anthropic to 127.0.0.1:40127, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.","notifyType":"warning"}
{"type":"extension_ui_request","id":"5c3757a7-6602-4ab7-862c-84c420f47ead","method":"setStatus","statusKey":"eidnara-capture"}
{"type":"extension_ui_request","id":"34829451-1e3b-445f-bbaf-1dd9b4956db3","method":"setStatus","statusKey":"eidnara-capture"}
~~~

**tovik types `/eidnara-memory-mark mark_stale mem_5417d3138d7e4ba7c6a7463e4839834c`**

~~~text
response: "Error: Timed out after 180000ms waiting for Pi RPC response to prompt"
{"type":"extension_ui_request","id":"3be9e533-cb43-4826-94f7-3fa02ad4cc44","method":"confirm","title":"Apply mark_stale to mem_5417d3138d7e4ba7c6a7463e4839834c","message":"The memory, as the list shows it:\n- mem_5417d3138d7e4ba7c6a7463e4839834c\n  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02.\n\nmark_stale on mem_5417d3138d7e4ba7c6a7463e4839834c changes how it is marked (active -> stale), and no surface that serves it.\nThis memory is kept for the project and not under the name \"tovik\": a mark on it holds for every session of this project, whatever name it has."}
~~~

**mirel types `/eidnara-memory-mark list`**

~~~text
response: {"id":"pi-e2e-2","type":"response","command":"prompt","success":true,"data":{"disposition":"handled"}}
{"type":"extension_ui_request","id":"bf2b588d-eb5a-40a6-9cd3-a2a972e70912","method":"notify","message":"## Eidnara Memory\n\n1 memory of /data/tsw/tmp/opencode-e2e-h405m-92jV0y/work, page 1 of 1.\nThis session reads as \"mirel\": 0 of them are kept under that name, 1 for the project.\n\n- mem_5417d3138d7e4ba7c6a7463e4839834c\n  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02.\n\n\"block\": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.\n\"yours\": kept under the name \"mirel\", for the sessions of this project that name it. A mark changes it for them alone.\n\"the project's\": kept for every session of this project, whatever name it has. A mark changes it for all of them.\nA memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).\nFind one by words of its text or by its id:\n/eidnara-memory-mark list WORDS\nTake one out of the block. You confirm it first, and it stays listed here:\n/eidnara-memory-mark mark_stale ID","notifyType":"info"}
{"type":"extension_ui_request","id":"49b93f78-1dc5-4625-b6b1-7bdb6d8f8100","method":"notify","message":"Your configuration sends the calls to anthropic to 127.0.0.1:40127, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.","notifyType":"warning"}
{"type":"extension_ui_request","id":"e227364e-1315-4c6a-b770-e41bc9e27297","method":"setStatus","statusKey":"eidnara-capture"}
{"type":"extension_ui_request","id":"2bcd4145-33e8-480c-ab6e-ae667531bdec","method":"setStatus","statusKey":"eidnara-capture"}
~~~

