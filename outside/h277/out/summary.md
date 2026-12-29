
## contest-mark-settle: rule with an open contest; mark (stale) + correct

OpenCode marks the contested rule stale, Pi types zinc. 15 runs, 99.9 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 14 run(s) [0, 15, -15, 40, -40, 100, -100, 250, -250, 600, -600, 5, -5, 1500]: A[oc]=mark: Not Applied | B[pi]=Noted. | list at once: block=zinc; not in block=zinc | Find: zinc,zinc:inferred | Read by first id: content(zinc) | list at the cell's end: block=zinc; not in block=zinc | new Pi: block[zinc] search[zinc] | new OpenCode: block[zinc] search[zinc]
- 1 run(s) [restart]: RESTART A[oc]=mark: Not Applied | B[pi]=Noted. | list at once: block=zinc; not in block=zinc | Find: zinc,zinc:inferred | Read by first id: content(zinc) | list at the cell's end: block=zinc; not in block=zinc | new Pi: block[zinc] search[zinc] | new OpenCode: block[zinc] search[zinc]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- oc :: mark: Not Applied (15x): Eidnara Memory: Not Applied /  / mem_X is an earlier version of mem_X; this answer is for the newest. / - mem_X /   block, contested: User stated: For T we use amber. /  / Nothing was written. To mark the newest version, run: / /eidnara-memory-mark mark_stale mem_X
- pi :: Noted. (15x): Noted.

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:46:36.965 {\"request_id\":\"call-71\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## contest-mark-settle-v2: rule with an open contest; mark (stale) + correct

OpenCode marks the contested rule stale, Pi types zinc (second run: the mark names the id that the list shows behind the contest). 15 runs, 110.5 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 3 run(s) [0, -250, -600]: A[oc]=mark: Not Applied | B[pi]=Noted. | list at once: block=zinc; not in block=zinc | Find: zinc,zinc:inferred | Read by first id: content(zinc) | list at the cell's end: block=zinc; not in block=zinc | new Pi: block[zinc] search[zinc] | new OpenCode: block[zinc] search[zinc]
- 11 run(s) [15, -15, 40, -40, 100, -100, 250, 600, 5, -5, 1500]: A[oc]=mark: Applied | B[pi]=Noted. | list at once: block=zinc; not in block=zinc | Find: zinc,zinc:inferred | Read by first id: content(zinc) | list at the cell's end: block=zinc; not in block=zinc | new Pi: block[zinc] search[zinc] | new OpenCode: block[zinc] search[zinc]
- 1 run(s) [restart]: RESTART A[oc]=mark: Applied | B[pi]=Noted. | list at once: block=zinc; not in block=zinc | Find: zinc,zinc:inferred | Read by first id: content(zinc) | list at the cell's end: block=zinc; not in block=zinc | new Pi: block[zinc] search[zinc] | new OpenCode: block[zinc] search[zinc]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- oc :: mark: Not Applied (3x): Eidnara Memory: Not Applied /  / mem_X is an earlier version of mem_X; this answer is for the newest. / - mem_X /   block: User stated: For T we use zinc. /  / Nothing was written. To mark the newest version, run: / /eidnara-memory-mark mark_stale mem_X
- pi :: Noted. (15x): Noted.
- oc :: mark: Applied (12x): Eidnara Memory: Applied /  / mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. The plugin's own scan, which answers a search of more than 16 words and any search while ranked search is not available, can still find it, behind the others. Its text stays in the store, and the model that reads your messages for memory can still be given it: `explicit_reject` hides it from every read. / Disposition active -> stale, by mark_stale on mem_X / To have it back, state the rule again. A rule stored again has a new id. / Receipt #N.

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["18:34:37.397 {\"request_id\":\"call-71\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## contest-settle-settle: rule with an open contest; correct + correct (two ways to settle)

Pi repeats amber, OpenCode takes the observed zinc. 15 runs, 96 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 12 run(s) [0, 15, -15, 40, -40, 100, -100, 250, 600, 5, -5, 1500]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=zinc; not in block=zinc | Find: zinc,zinc:inferred | Read by first id: content(zinc) | list at the cell's end: block=zinc; not in block=zinc | new Pi: block[zinc] search[zinc] | new OpenCode: block[zinc] search[zinc]
- 2 run(s) [-250, -600]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=amber | Find: amber | Read by first id: content(amber) | list at the cell's end: block=amber | new Pi: block[amber] search[amber] | new OpenCode: block[amber] search[amber]
- 1 run(s) [restart]: RESTART A[pi]=Noted. | B[oc]=Noted. | list at once: block=zinc; not in block=zinc | Find: zinc,zinc:inferred | Read by first id: content(zinc) | list at the cell's end: block=zinc; not in block=zinc | new Pi: block[zinc] search[zinc] | new OpenCode: block[zinc] search[zinc]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: Noted. (15x): Noted.
- oc :: Noted. (15x): Noted.

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:44:57.468 {\"request_id\":\"call-69\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## contest-settle-settle-v2: rule with an open contest; correct + correct (two ways to settle)

Pi repeats amber, OpenCode takes the observed zinc (second run, on the second data root, with the scripted extractor following the capture prompt for a repeated contested statement). 15 runs, 81.3 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 8 run(s) [0, 15, -15, 40, 100, 250, 600, -5]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=zinc; not in block=zinc | Find: (nothing) | Read by first id: missing | list at the cell's end: block=zinc; not in block=zinc | new Pi: block[zinc] search[zinc] | new OpenCode: block[zinc] search[zinc]
- 3 run(s) [-40, 5, 1500]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=amber; not in block=zinc | Find: (nothing) | Read by first id: missing | list at the cell's end: block=zinc; not in block=zinc | new Pi: block[zinc] search[zinc] | new OpenCode: block[zinc] search[zinc]
- 1 run(s) [-100]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=zinc; not in block=zinc | Find: (nothing) | Read by first id: missing | list at the cell's end: block=amber | new Pi: block[amber] search[amber] | new OpenCode: block[amber] search[amber]
- 2 run(s) [-250, -600]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=amber | Find: (nothing) | Read by first id: missing | list at the cell's end: block=amber | new Pi: block[amber] search[amber] | new OpenCode: block[amber] search[amber]
- 1 run(s) [restart]: RESTART A[pi]=Noted. | B[oc]=Noted. | list at once: block=zinc; not in block=zinc | Find: (nothing) | Read by first id: missing | list at the cell's end: block=zinc; not in block=zinc | new Pi: block[zinc] search[zinc] | new OpenCode: block[zinc] search[zinc]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: Noted. (15x): Noted.
- oc :: Noted. (15x): Noted.

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:49:50.426 {\"request_id\":\"call-29\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## corr-correct-correct: rule corrected once; correct + correct (other words)

Pi types birch, OpenCode types cedar. 15 runs, 91.8 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 7 run(s) [0, 15, 40, 100, 250, 600, -5]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=cedar | Find: cedar | Read by first id: content(cedar) | list at the cell's end: block=cedar | new Pi: block[cedar] search[cedar] | new OpenCode: block[cedar] search[cedar]
- 3 run(s) [-15, -40, 5]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=cedar | new Pi: block[cedar] search[cedar] | new OpenCode: block[cedar] search[cedar]
- 1 run(s) [-100]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=cedar | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 2 run(s) [-250, -600]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 1 run(s) [1500]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=birch | Find: cedar | Read by first id: content(cedar) | list at the cell's end: block=cedar | new Pi: block[cedar] search[cedar] | new OpenCode: block[cedar] search[cedar]
- 1 run(s) [restart]: RESTART A[pi]=Noted. | B[oc]=Noted. | list at once: block=cedar | Find: cedar | Read by first id: content(cedar) | list at the cell's end: block=cedar | new Pi: block[cedar] search[cedar] | new OpenCode: block[cedar] search[cedar]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: Noted. (15x): Noted.
- oc :: Noted. (15x): Noted.

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:34:35.158 {\"request_id\":\"call-57\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## corr-correct-reject: rule corrected once; correct + archive (explicit_reject of the newest id)

Pi types birch, OpenCode rejects the newest version. 15 runs, 101.9 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 11 run(s) [0, 15, -15, 40, -40, 100, -100, -250, -600, 5, -5]: A[pi]=Noted. | B[oc]=mark: Applied | list at once: block=birch | Find: birch | Read by first id: missing | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 3 run(s) [250, 600, 1500]: A[pi]=Noted. | B[oc]=mark: Not Applied | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 1 run(s) [restart]: RESTART A[pi]=Noted. | B[oc]=mark: Not Applied | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: Noted. (15x): Noted.
- oc :: mark: Applied (11x): Eidnara Memory: Applied /  / explicit_reject: you do not want it. No list and no search shows it, and the same words of a rule that was approved for the block are normally kept out when you state them again. / Disposition active -> rejected, by explicit_reject on mem_X / The memory's text stays in the store and is hidden from every read while the memory is rejected. / To take it back, run: / /eidnara-memory-mark mark_stale mem_X / Once that is applied, state the rule again. A rule stored again has a new id. / The command is refused when this memory has no valid approval. / Another copy of the same words that you took out can still hold them back. / Receipt #N.
- oc :: mark: Not Applied (4x): Eidnara Memory: Not Applied /  / mem_X is an earlier version of mem_X; this answer is for the newest. / - mem_X /   block: User stated: For T we use birch. /  / Nothing was written. To mark the newest version, run: / /eidnara-memory-mark explicit_reject mem_X

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["18:40:37.430 {\"request_id\":\"call-46\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## corr-erase-correct: rule corrected once; erase (by the first id) + correct

operator erases under the rule's first id, Pi types birch. 15 runs, 107.7 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 12 run(s) [0, 15, -15, 40, -40, 100, -100, 250, 600, 5, -5, 1500]: A[operator]=erase pending (claim_artifacts) | B[pi]=Noted. | list at once: block=birch | Find: birch | Read by first id: missing | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 2 run(s) [-250, -600]: A[operator]=erase pending (claim_artifacts) | B[pi]=Noted. | list at once: (nothing) | Find: (nothing) | Read by first id: missing | list at the cell's end: (nothing) | new Pi: block[] search[] | new OpenCode: block[] search[]
- 1 run(s) [restart]: RESTART A[operator]=erase pending (claim_artifacts) | B[pi]=Noted. | list at once: block=birch | Find: birch | Read by first id: missing | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- operator :: erase pending (claim_artifacts) (15x): exit 1 | stdout: {"cause":"claim_artifacts","joined":[],"state":"pending"} | stderr: eidnara-host workspace: the memory's text is replaced in the store, and a file named by the cause may still hold it; an erase does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites, or a page that an earlier build freed
- pi :: Noted. (15x): Noted.

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["18:38:55.741 {\"request_id\":\"call-41\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## corr-mark-correct: rule corrected once; mark (stale, newest id) + correct

OpenCode marks the newest id stale, Pi types birch. 15 runs, 97.9 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 3 run(s) [0, -250, -600]: A[oc]=mark: Not Applied | B[pi]=Noted. | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 11 run(s) [15, -15, 40, -40, 100, -100, 250, 600, 5, -5, 1500]: A[oc]=mark: Applied | B[pi]=Noted. | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 1 run(s) [restart]: RESTART A[oc]=mark: Applied | B[pi]=Noted. | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- oc :: mark: Not Applied (3x): Eidnara Memory: Not Applied /  / mem_X is an earlier version of mem_X; this answer is for the newest. / - mem_X /   block: User stated: For T we use birch. /  / Nothing was written. To mark the newest version, run: / /eidnara-memory-mark mark_stale mem_X
- pi :: Noted. (15x): Noted.
- oc :: mark: Applied (12x): Eidnara Memory: Applied /  / mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. The plugin's own scan, which answers a search of more than 16 words and any search while ranked search is not available, can still find it, behind the others. Its text stays in the store, and the model that reads your messages for memory can still be given it: `explicit_reject` hides it from every read. / Disposition active -> stale, by mark_stale on mem_X / To have it back, state the rule again. A rule stored again has a new id. / Receipt #N.

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:36:12.209 {\"request_id\":\"call-57\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## finding-dispute-revise: finding with evidence; mark (disputed) + correct

OpenCode's person disputes with a file, Pi's agent revises to birch. 15 runs, 44.9 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 11 run(s) [0, 15, -15, 40, -40, 100, 250, 600, 5, -5, 1500]: A[oc]=mark: Applied | B[pi]=applied | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 3 run(s) [-100, -250, -600]: A[oc]=mark: Not Applied | B[pi]=applied | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [restart]: RESTART A[oc]=mark: Applied | B[pi]=applied | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- oc :: mark: Applied (12x): Eidnara Memory: Applied /  / mark_disputed: evidence speaks against it. It leaves the block and stays listed, and a search can still find it. / Disposition active -> disputed, by mark_disputed on mem_X / Receipt #N.
- pi :: applied (15x): TOOL SAID:  {"action":"revise","outcome":"applied","commitSeq":N,"knownAsOf":N,"objectId":"mem_X","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_X","mem_X"]}
- oc :: mark: Not Applied (3x): Eidnara Memory: Not Applied /  / mem_X is an earlier version of mem_X; this answer is for the newest. / - mem_X /   not in block (written with the memory tool; a search finds it): For T we use birch. /  / Nothing was written. To mark the newest version, run: / /eidnara-memory-mark mark_disputed mem_X --path README.md@310f3980a081a8b4db0c21b53c3994c75fb2e367 / Or, from a shell in this project's directory: / opencode run --command eidnara-memory-mark -- mark_disputed mem_X --path README.md@310f3980a081a8b4db0c21b53c3994c75fb2e367

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:17:54.069 {\"request_id\":\"call-57\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## finding-revise-archive: finding with evidence; correct + archive

Pi's agent revises to birch with evidence, OpenCode's agent archives. 15 runs, 66.9 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 4 run(s) [0, 100, 250, 1500]: A[pi]=applied | B[oc]=ERR not-found-or-not-visible | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 6 run(s) [15, -15, 40, -40, 5, -5]: A[pi]=ERR The object was retracted; read again and choose a liv | B[oc]=applied | list at once: (nothing) | Find: (nothing) | Read by first id: missing | list at the cell's end: (nothing) | new Pi: block[] search[] | new OpenCode: block[] search[]
- 3 run(s) [-100, -250, -600]: A[pi]=ERR not-found-or-not-visible | B[oc]=applied | list at once: (nothing) | Find: (nothing) | Read by first id: missing | list at the cell's end: (nothing) | new Pi: block[] search[] | new OpenCode: block[] search[]
- 1 run(s) [600]: A[pi]=applied | B[oc]=ERR not-found-or-not-visible | list at once: no room in block=birch; not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: no room in block=birch; not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [restart]: RESTART A[pi]=applied | B[oc]=ERR not-found-or-not-visible | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: applied (6x): TOOL SAID:  {"action":"revise","outcome":"applied","commitSeq":N,"knownAsOf":N,"objectId":"mem_X","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_X","mem_X"]}
- oc :: ERR not-found-or-not-visible (6x): TOOL SAID:  Error: memory not found or not visible from this project: mem_X
- pi :: ERR The object was retracted; read again and choose a liv (6x): TOOL SAID:  Error: The object was retracted; read again and choose a live object. Re-read mem_X with eidnara_memory get, then retry.
- oc :: applied (9x): TOOL SAID:  {"action":"archive","outcome":"applied","commitSeq":N,"knownAsOf":N,"objects":["mem_X"]}
- pi :: ERR not-found-or-not-visible (3x): TOOL SAID:  Error: memory not found or not visible from this project: mem_X

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["18:41:44.930 {\"request_id\":\"call-39\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## finding-revise-revise: finding with evidence; correct + correct (other words)

Pi's agent revises to birch, OpenCode's to cedar, each with evidence. 15 runs, 45.2 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 9 run(s) [0, 15, 40, 100, 250, 600, 5, -5, 1500]: A[pi]=applied | B[oc]=ERR not-found-or-not-visible | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [-15]: A[pi]=ERR superseded-reread | B[oc]=applied | list at once: not in block (written with the memory tool; a search finds it)=cedar | Find: cedar:inferred | Read by first id: content(cedar) | list at the cell's end: not in block (written with the memory tool; a search finds it)=cedar | new Pi: block[] search[cedar] | new OpenCode: block[] search[cedar]
- 4 run(s) [-40, -100, -250, -600]: A[pi]=ERR not-found-or-not-visible | B[oc]=applied | list at once: not in block (written with the memory tool; a search finds it)=cedar | Find: cedar:inferred | Read by first id: content(cedar) | list at the cell's end: not in block (written with the memory tool; a search finds it)=cedar | new Pi: block[] search[cedar] | new OpenCode: block[] search[cedar]
- 1 run(s) [restart]: RESTART A[pi]=applied | B[oc]=ERR not-found-or-not-visible | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: applied (10x): TOOL SAID:  {"action":"revise","outcome":"applied","commitSeq":N,"knownAsOf":N,"objectId":"mem_X","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_X","mem_X"]}
- oc :: ERR not-found-or-not-visible (10x): TOOL SAID:  Error: memory not found or not visible from this project: mem_X
- pi :: ERR superseded-reread (1x): TOOL SAID:  Error: The object was superseded; read again and target its replacement. Re-read mem_X with eidnara_memory get, then retry.
- oc :: applied (5x): TOOL SAID:  {"action":"revise","outcome":"applied","commitSeq":N,"knownAsOf":N,"objectId":"mem_X","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_X","mem_X"]}
- pi :: ERR not-found-or-not-visible (4x): TOOL SAID:  Error: memory not found or not visible from this project: mem_X

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:17:10.099 {\"request_id\":\"call-57\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## note-erase-revise: tool note; erase + correct

operator erases, Pi's agent revises to birch. 15 runs, 41.9 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 10 run(s) [0, 15, -15, 40, 100, 250, 600, 5, -5, 1500]: A[operator]=erase pending (claim_artifacts) | B[pi]=ERR not-found-or-not-visible | list at once: (nothing) | Find: (nothing) | Read by first id: missing | list at the cell's end: (nothing) | new Pi: block[] search[] | new OpenCode: block[] search[]
- 1 run(s) [-40]: A[operator]=erase pending (claim_artifacts) | B[pi]=ERR The object was retracted; read again and choose a liv | list at once: (nothing) | Find: (nothing) | Read by first id: missing | list at the cell's end: (nothing) | new Pi: block[] search[] | new OpenCode: block[] search[]
- 3 run(s) [-100, -250, -600]: A[operator]=erase pending (claim_artifacts) | B[pi]=applied | list at once: (nothing) | Find: (nothing) | Read by first id: missing | list at the cell's end: (nothing) | new Pi: block[] search[] | new OpenCode: block[] search[]
- 1 run(s) [restart]: RESTART A[operator]=erase pending (claim_artifacts) | B[pi]=ERR not-found-or-not-visible | list at once: (nothing) | Find: (nothing) | Read by first id: missing | list at the cell's end: (nothing) | new Pi: block[] search[] | new OpenCode: block[] search[]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- operator :: erase pending (claim_artifacts) (15x): exit 1 | stdout: {"cause":"claim_artifacts","joined":[],"state":"pending"} | stderr: eidnara-host workspace: the memory's text is replaced in the store, and a file named by the cause may still hold it; an erase does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites, or a page that an earlier build freed
- pi :: ERR not-found-or-not-visible (11x): TOOL SAID:  Error: memory not found or not visible from this project: mem_X
- pi :: ERR The object was retracted; read again and choose a liv (1x): TOOL SAID:  Error: The object was retracted; read again and choose a live object. Re-read mem_X with eidnara_memory get, then retry.
- pi :: applied (3x): TOOL SAID:  {"action":"revise","outcome":"applied","commitSeq":N,"knownAsOf":N,"objectId":"mem_X","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_X","mem_X"]}

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:15:00.588 {\"request_id\":\"call-29\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## note-mark-revise: tool note; mark (stale) + correct

OpenCode's person marks stale, Pi's agent revises to birch. 15 runs, 44.4 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 4 run(s) [0, -100, -250, -600]: A[oc]=mark: Not Applied | B[pi]=applied | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 10 run(s) [15, -15, 40, -40, 100, 250, 600, 5, -5, 1500]: A[oc]=mark: Applied | B[pi]=applied | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [restart]: RESTART A[oc]=mark: Applied | B[pi]=applied | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- oc :: mark: Not Applied (4x): Eidnara Memory: Not Applied /  / mem_X is an earlier version of mem_X; this answer is for the newest. / - mem_X /   not in block (written with the memory tool; a search finds it): For T we use birch. /  / Nothing was written. To mark the newest version, run: / /eidnara-memory-mark mark_stale mem_X
- pi :: applied (15x): TOOL SAID:  {"action":"revise","outcome":"applied","commitSeq":N,"knownAsOf":N,"objectId":"mem_X","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_X","mem_X"]}
- oc :: mark: Applied (11x): Eidnara Memory: Applied /  / mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. The plugin's own scan, which answers a search of more than 16 words and any search while ranked search is not available, can still find it, behind the others. Its text stays in the store, and the model that reads your messages for memory can still be given it: `explicit_reject` hides it from every read. / Disposition active -> stale, by mark_stale on mem_X / To have it back, state the rule again. A rule stored again has a new id. / Receipt #N.

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:13:30.507 {\"request_id\":\"call-57\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## note-merge-archive: two tool notes; merge + archive one of the two

Pi's agent merges both into birch, OpenCode's archives the first. 15 runs, 47.7 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 8 run(s) [0, 15, 40, 100, 250, 600, 5, 1500]: A[pi]=applied | B[oc]=ERR not-found-or-not-visible | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [-15]: A[pi]=ERR The object was retracted; read again and choose a liv | B[oc]=applied | list at once: not in block (written with the memory tool; a search finds it)=umber | Find: umber:inferred | Read by first id: missing | list at the cell's end: not in block (written with the memory tool; a search finds it)=umber | new Pi: block[] search[umber] | new OpenCode: block[] search[umber]
- 4 run(s) [-40, -100, -250, -600]: A[pi]=ERR not-found-or-not-visible | B[oc]=applied | list at once: not in block (written with the memory tool; a search finds it)=umber | Find: umber:inferred | Read by first id: missing | list at the cell's end: not in block (written with the memory tool; a search finds it)=umber | new Pi: block[] search[umber] | new OpenCode: block[] search[umber]
- 1 run(s) [-5]: A[pi]=applied | B[oc]=ERR superseded-reread | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [restart]: RESTART A[pi]=applied | B[oc]=ERR not-found-or-not-visible | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: applied (10x): TOOL SAID:  {"action":"merge","outcome":"applied","commitSeq":N,"knownAsOf":N,"objectId":"mem_X","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_X","mem_X","mem_X"]}
- oc :: ERR not-found-or-not-visible (9x): TOOL SAID:  Error: memory not found or not visible from this project: mem_X
- pi :: ERR The object was retracted; read again and choose a liv (1x): TOOL SAID:  Error: The object was retracted; read again and choose a live object. Re-read mem_X, mem_X with eidnara_memory get, then retry.
- oc :: applied (5x): TOOL SAID:  {"action":"archive","outcome":"applied","commitSeq":N,"knownAsOf":N,"objects":["mem_X"]}
- pi :: ERR not-found-or-not-visible (4x): TOOL SAID:  Error: memory not found or not visible from this project: mem_X
- oc :: ERR superseded-reread (1x): TOOL SAID:  Error: The object was superseded; read again and target its replacement. Re-read mem_X with eidnara_memory get, then retry.

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:14:19.004 {\"request_id\":\"call-52\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## note-merge-archive-proto: two tool notes; merge + archive one of the two

Pi's agent merges both into birch, OpenCode's archives the first (the same cell on the seat's prototype build: the tip with out/prototype-earlier-version-refusal.patch). 15 runs, 68.8 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 1 run(s) [0]: A[pi]=applied | B[oc]=ERR mem_d0faeedb41f959131f15a257c250f12d is an earlier ve | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 4 run(s) [15, 40, 5, -5]: A[pi]=ERR The object was retracted; read again and choose a liv | B[oc]=applied | list at once: not in block (written with the memory tool; a search finds it)=umber | Find: umber:inferred | Read by first id: missing | list at the cell's end: not in block (written with the memory tool; a search finds it)=umber | new Pi: block[] search[umber] | new OpenCode: block[] search[umber]
- 1 run(s) [-15]: A[pi]=applied | B[oc]=ERR mem_356d7dee36aa6f873150d42d08558bcc is an earlier ve | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [-40]: A[pi]=applied | B[oc]=ERR superseded-reread | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [100]: A[pi]=applied | B[oc]=ERR mem_d2df774bca7f954cf417afe2a5e93a57 is an earlier ve | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 3 run(s) [-100, -250, -600]: A[pi]=ERR not-found-or-not-visible | B[oc]=applied | list at once: not in block (written with the memory tool; a search finds it)=umber | Find: umber:inferred | Read by first id: missing | list at the cell's end: not in block (written with the memory tool; a search finds it)=umber | new Pi: block[] search[umber] | new OpenCode: block[] search[umber]
- 1 run(s) [250]: A[pi]=applied | B[oc]=ERR mem_df2f582a08b73b264d39a255e452b0fe is an earlier ve | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [600]: A[pi]=applied | B[oc]=ERR mem_4da23eb8160f315201edf66082f01dce is an earlier ve | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [1500]: A[pi]=applied | B[oc]=ERR mem_0906acbc6372483a47919a07d2dc0b31 is an earlier ve | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [restart]: RESTART A[pi]=applied | B[oc]=ERR mem_60884142e0beb250b3846c03f6d7fb64 is an earlier ve | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: applied (8x): TOOL SAID:  {"action":"merge","outcome":"applied","commitSeq":N,"knownAsOf":N,"objectId":"mem_X","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_X","mem_X","mem_X"]}
- oc :: ERR mem_d0faeedb41f959131f15a257c250f12d is an earlier ve (1x): TOOL SAID:  Error: mem_X is an earlier version of mem_X: a correction replaced it since you read it, and nothing was written. Read mem_X with eidnara_memory get, then act on the newest version.
- pi :: ERR The object was retracted; read again and choose a liv (4x): TOOL SAID:  Error: The object was retracted; read again and choose a live object. Re-read mem_X, mem_X with eidnara_memory get, then retry.
- oc :: applied (7x): TOOL SAID:  {"action":"archive","outcome":"applied","commitSeq":N,"knownAsOf":N,"objects":["mem_X"]}
- oc :: ERR mem_356d7dee36aa6f873150d42d08558bcc is an earlier ve (1x): TOOL SAID:  Error: mem_X is an earlier version of mem_X: a correction replaced it since you read it, and nothing was written. Read mem_X with eidnara_memory get, then act on the newest version.
- oc :: ERR superseded-reread (1x): TOOL SAID:  Error: The object was superseded; read again and target its replacement. Re-read mem_X with eidnara_memory get, then retry.
- oc :: ERR mem_d2df774bca7f954cf417afe2a5e93a57 is an earlier ve (1x): TOOL SAID:  Error: mem_X is an earlier version of mem_X: a correction replaced it since you read it, and nothing was written. Read mem_X with eidnara_memory get, then act on the newest version.
- pi :: ERR not-found-or-not-visible (3x): TOOL SAID:  Error: memory not found or not visible from this project: mem_X
- oc :: ERR mem_df2f582a08b73b264d39a255e452b0fe is an earlier ve (1x): TOOL SAID:  Error: mem_X is an earlier version of mem_X: a correction replaced it since you read it, and nothing was written. Read mem_X with eidnara_memory get, then act on the newest version.
- oc :: ERR mem_4da23eb8160f315201edf66082f01dce is an earlier ve (1x): TOOL SAID:  Error: mem_X is an earlier version of mem_X: a correction replaced it since you read it, and nothing was written. Read mem_X with eidnara_memory get, then act on the newest version.
- oc :: ERR mem_0906acbc6372483a47919a07d2dc0b31 is an earlier ve (1x): TOOL SAID:  Error: mem_X is an earlier version of mem_X: a correction replaced it since you read it, and nothing was written. Read mem_X with eidnara_memory get, then act on the newest version.
- oc :: ERR mem_60884142e0beb250b3846c03f6d7fb64 is an earlier ve (1x): TOOL SAID:  Error: mem_X is an earlier version of mem_X: a correction replaced it since you read it, and nothing was written. Read mem_X with eidnara_memory get, then act on the newest version.

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["18:17:11.903 {\"request_id\":\"call-50\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## note-new-same-words: no memory yet; the same new note twice

both agents create amber. 15 runs, 38.7 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 14 run(s) [0, 15, -15, 40, -40, 100, -100, 250, -250, 600, -600, 5, -5, 1500]: A[pi]=applied | B[oc]=applied | list at once: not in block (written with the memory tool; a search finds it)=amber; not in block (written with the memory tool; a search finds it)=amber | Find: amber:inferred,amber:inferred | Read by first id: - | list at the cell's end: not in block (written with the memory tool; a search finds it)=amber; not in block (written with the memory tool; a search finds it)=amber | new Pi: block[] search[amber] | new OpenCode: block[] search[amber]
- 1 run(s) [restart]: RESTART A[pi]=applied | B[oc]=applied | list at once: not in block (written with the memory tool; a search finds it)=amber; not in block (written with the memory tool; a search finds it)=amber | Find: amber:inferred,amber:inferred | Read by first id: - | list at the cell's end: not in block (written with the memory tool; a search finds it)=amber; not in block (written with the memory tool; a search finds it)=amber | new Pi: block[] search[amber] | new OpenCode: block[] search[amber]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: applied (15x): TOOL SAID:  {"action":"create","outcome":"applied","commitSeq":N,"knownAsOf":N,"objectId":"mem_X","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_X"]}
- oc :: applied (15x): TOOL SAID:  {"action":"create","outcome":"applied","commitSeq":N,"knownAsOf":N,"objectId":"mem_X","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_X"]}

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:16:24.604 {\"request_id\":\"call-43\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## note-revise-archive: tool note; correct + archive

Pi's agent revises to birch, OpenCode's archives. 15 runs, 44.3 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 9 run(s) [0, 15, 40, 100, 250, 600, 5, -5, 1500]: A[pi]=applied | B[oc]=ERR not-found-or-not-visible | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [-15]: A[pi]=ERR The object was retracted; read again and choose a liv | B[oc]=applied | list at once: (nothing) | Find: (nothing) | Read by first id: missing | list at the cell's end: (nothing) | new Pi: block[] search[] | new OpenCode: block[] search[]
- 4 run(s) [-40, -100, -250, -600]: A[pi]=ERR not-found-or-not-visible | B[oc]=applied | list at once: (nothing) | Find: (nothing) | Read by first id: missing | list at the cell's end: (nothing) | new Pi: block[] search[] | new OpenCode: block[] search[]
- 1 run(s) [restart]: RESTART A[pi]=applied | B[oc]=ERR not-found-or-not-visible | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: applied (10x): TOOL SAID:  {"action":"revise","outcome":"applied","commitSeq":N,"knownAsOf":N,"objectId":"mem_X","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_X","mem_X"]}
- oc :: ERR not-found-or-not-visible (10x): TOOL SAID:  Error: memory not found or not visible from this project: mem_X
- pi :: ERR The object was retracted; read again and choose a liv (1x): TOOL SAID:  Error: The object was retracted; read again and choose a live object. Re-read mem_X with eidnara_memory get, then retry.
- oc :: applied (5x): TOOL SAID:  {"action":"archive","outcome":"applied","commitSeq":N,"knownAsOf":N,"objects":["mem_X"]}
- pi :: ERR not-found-or-not-visible (4x): TOOL SAID:  Error: memory not found or not visible from this project: mem_X

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:12:46.759 {\"request_id\":\"call-47\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## note-revise-revise: tool note; correct + correct (other words)

Pi's agent revises to birch, OpenCode's to cedar. 15 runs, 45 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 9 run(s) [0, 15, 40, 100, 250, 600, 5, -5, 1500]: A[pi]=applied | B[oc]=ERR not-found-or-not-visible | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [-15]: A[pi]=applied | B[oc]=ERR superseded-reread | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 4 run(s) [-40, -100, -250, -600]: A[pi]=ERR not-found-or-not-visible | B[oc]=applied | list at once: not in block (written with the memory tool; a search finds it)=cedar | Find: cedar:inferred | Read by first id: content(cedar) | list at the cell's end: not in block (written with the memory tool; a search finds it)=cedar | new Pi: block[] search[cedar] | new OpenCode: block[] search[cedar]
- 1 run(s) [restart]: RESTART A[pi]=applied | B[oc]=ERR not-found-or-not-visible | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: applied (11x): TOOL SAID:  {"action":"revise","outcome":"applied","commitSeq":N,"knownAsOf":N,"objectId":"mem_X","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_X","mem_X"]}
- oc :: ERR not-found-or-not-visible (10x): TOOL SAID:  Error: memory not found or not visible from this project: mem_X
- oc :: ERR superseded-reread (1x): TOOL SAID:  Error: The object was superseded; read again and target its replacement. Re-read mem_X with eidnara_memory get, then retry.
- pi :: ERR not-found-or-not-visible (4x): TOOL SAID:  Error: memory not found or not visible from this project: mem_X
- oc :: applied (4x): TOOL SAID:  {"action":"revise","outcome":"applied","commitSeq":N,"knownAsOf":N,"objectId":"mem_X","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_X","mem_X"]}

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:12:02.439 {\"request_id\":\"call-57\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## note-revise-revise-proto: tool note; correct + correct (other words)

Pi's agent revises to birch, OpenCode's to cedar (the same cell on the seat's prototype build: the tip with out/prototype-earlier-version-refusal.patch). 15 runs, 67.2 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 1 run(s) [0]: A[pi]=applied | B[oc]=ERR mem_eb8355d0647eb495dd9fa3701ab8d358 is an earlier ve | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 4 run(s) [15, -40, 5, -5]: A[pi]=ERR superseded-reread | B[oc]=applied | list at once: not in block (written with the memory tool; a search finds it)=cedar | Find: cedar:inferred | Read by first id: content(cedar) | list at the cell's end: not in block (written with the memory tool; a search finds it)=cedar | new Pi: block[] search[cedar] | new OpenCode: block[] search[cedar]
- 1 run(s) [-15]: A[pi]=applied | B[oc]=ERR mem_fe29ff5412f33e8accd9f56b24e03851 is an earlier ve | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [40]: A[pi]=applied | B[oc]=ERR mem_c53d45730d179f7e45e4ca441a47f8e4 is an earlier ve | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [100]: A[pi]=applied | B[oc]=ERR mem_33d2dcff2f3c4b4f86486459cf474196 is an earlier ve | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [-100]: A[pi]=ERR mem_818d1b1a88a3c2df61d884e36542b247 is an earlier ve | B[oc]=applied | list at once: not in block (written with the memory tool; a search finds it)=cedar | Find: cedar:inferred | Read by first id: content(cedar) | list at the cell's end: not in block (written with the memory tool; a search finds it)=cedar | new Pi: block[] search[cedar] | new OpenCode: block[] search[cedar]
- 1 run(s) [250]: A[pi]=applied | B[oc]=ERR mem_a95d183335591e756587265b6c1cb774 is an earlier ve | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [-250]: A[pi]=ERR mem_97fec1082f641ff27cd60f18447a9ecf is an earlier ve | B[oc]=applied | list at once: not in block (written with the memory tool; a search finds it)=cedar | Find: cedar:inferred | Read by first id: content(cedar) | list at the cell's end: not in block (written with the memory tool; a search finds it)=cedar | new Pi: block[] search[cedar] | new OpenCode: block[] search[cedar]
- 1 run(s) [600]: A[pi]=applied | B[oc]=ERR mem_71464881d2c15b799023670c94301590 is an earlier ve | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [-600]: A[pi]=ERR mem_3d3e06bd57a5aa733709302f3cd547de is an earlier ve | B[oc]=applied | list at once: not in block (written with the memory tool; a search finds it)=cedar | Find: cedar:inferred | Read by first id: content(cedar) | list at the cell's end: not in block (written with the memory tool; a search finds it)=cedar | new Pi: block[] search[cedar] | new OpenCode: block[] search[cedar]
- 1 run(s) [1500]: A[pi]=applied | B[oc]=ERR mem_bc59eb58180c8dcbe3377850e7940138 is an earlier ve | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [restart]: RESTART A[pi]=applied | B[oc]=ERR mem_cf62680cb6386cd3f95263b782f84a21 is an earlier ve | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: applied (8x): TOOL SAID:  {"action":"revise","outcome":"applied","commitSeq":N,"knownAsOf":N,"objectId":"mem_X","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_X","mem_X"]}
- oc :: ERR mem_eb8355d0647eb495dd9fa3701ab8d358 is an earlier ve (1x): TOOL SAID:  Error: mem_X is an earlier version of mem_X: a correction replaced it since you read it, and nothing was written. Read mem_X with eidnara_memory get, then act on the newest version.
- pi :: ERR superseded-reread (4x): TOOL SAID:  Error: The object was superseded; read again and target its replacement. Re-read mem_X with eidnara_memory get, then retry.
- oc :: applied (7x): TOOL SAID:  {"action":"revise","outcome":"applied","commitSeq":N,"knownAsOf":N,"objectId":"mem_X","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_X","mem_X"]}
- oc :: ERR mem_fe29ff5412f33e8accd9f56b24e03851 is an earlier ve (1x): TOOL SAID:  Error: mem_X is an earlier version of mem_X: a correction replaced it since you read it, and nothing was written. Read mem_X with eidnara_memory get, then act on the newest version.
- oc :: ERR mem_c53d45730d179f7e45e4ca441a47f8e4 is an earlier ve (1x): TOOL SAID:  Error: mem_X is an earlier version of mem_X: a correction replaced it since you read it, and nothing was written. Read mem_X with eidnara_memory get, then act on the newest version.
- oc :: ERR mem_33d2dcff2f3c4b4f86486459cf474196 is an earlier ve (1x): TOOL SAID:  Error: mem_X is an earlier version of mem_X: a correction replaced it since you read it, and nothing was written. Read mem_X with eidnara_memory get, then act on the newest version.
- pi :: ERR mem_818d1b1a88a3c2df61d884e36542b247 is an earlier ve (1x): TOOL SAID:  Error: mem_X is an earlier version of mem_X: a correction replaced it since you read it, and nothing was written. Read mem_X with eidnara_memory get, then act on the newest version.
- oc :: ERR mem_a95d183335591e756587265b6c1cb774 is an earlier ve (1x): TOOL SAID:  Error: mem_X is an earlier version of mem_X: a correction replaced it since you read it, and nothing was written. Read mem_X with eidnara_memory get, then act on the newest version.
- pi :: ERR mem_97fec1082f641ff27cd60f18447a9ecf is an earlier ve (1x): TOOL SAID:  Error: mem_X is an earlier version of mem_X: a correction replaced it since you read it, and nothing was written. Read mem_X with eidnara_memory get, then act on the newest version.
- oc :: ERR mem_71464881d2c15b799023670c94301590 is an earlier ve (1x): TOOL SAID:  Error: mem_X is an earlier version of mem_X: a correction replaced it since you read it, and nothing was written. Read mem_X with eidnara_memory get, then act on the newest version.
- pi :: ERR mem_3d3e06bd57a5aa733709302f3cd547de is an earlier ve (1x): TOOL SAID:  Error: mem_X is an earlier version of mem_X: a correction replaced it since you read it, and nothing was written. Read mem_X with eidnara_memory get, then act on the newest version.
- oc :: ERR mem_bc59eb58180c8dcbe3377850e7940138 is an earlier ve (1x): TOOL SAID:  Error: mem_X is an earlier version of mem_X: a correction replaced it since you read it, and nothing was written. Read mem_X with eidnara_memory get, then act on the newest version.
- oc :: ERR mem_cf62680cb6386cd3f95263b782f84a21 is an earlier ve (1x): TOOL SAID:  Error: mem_X is an earlier version of mem_X: a correction replaced it since you read it, and nothing was written. Read mem_X with eidnara_memory get, then act on the newest version.

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["18:16:03.433 {\"request_id\":\"call-57\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## note-same-words: tool note; the same correction twice

both agents revise to birch. 15 runs, 45.2 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 9 run(s) [0, 15, 40, 100, 250, 600, 5, -5, 1500]: A[pi]=applied | B[oc]=ERR not-found-or-not-visible | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [-15]: A[pi]=ERR superseded-reread | B[oc]=applied | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 4 run(s) [-40, -100, -250, -600]: A[pi]=ERR not-found-or-not-visible | B[oc]=applied | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [restart]: RESTART A[pi]=applied | B[oc]=ERR not-found-or-not-visible | list at once: not in block (written with the memory tool; a search finds it)=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block (written with the memory tool; a search finds it)=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: applied (10x): TOOL SAID:  {"action":"revise","outcome":"applied","commitSeq":N,"knownAsOf":N,"objectId":"mem_X","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_X","mem_X"]}
- oc :: ERR not-found-or-not-visible (10x): TOOL SAID:  Error: memory not found or not visible from this project: mem_X
- pi :: ERR superseded-reread (1x): TOOL SAID:  Error: The object was superseded; read again and target its replacement. Re-read mem_X with eidnara_memory get, then retry.
- oc :: applied (5x): TOOL SAID:  {"action":"revise","outcome":"applied","commitSeq":N,"knownAsOf":N,"objectId":"mem_X","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_X","mem_X"]}
- pi :: ERR not-found-or-not-visible (4x): TOOL SAID:  Error: memory not found or not visible from this project: mem_X

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:15:45.936 {\"request_id\":\"call-57\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## note-typed-vs-tool: tool note; typed correction + tool revise

Pi's person types birch, OpenCode's agent revises to cedar. 15 runs, 75.8 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 6 run(s) [0, 40, 100, 250, 600, 1500]: A[pi]=Noted. | B[oc]=applied | list at once: block=birch; not in block (written with the memory tool; a search finds it)=cedar | Find: cedar:inferred,birch | Read by first id: content(cedar) | list at the cell's end: block=birch; not in block (written with the memory tool; a search finds it)=cedar | new Pi: block[birch] search[cedar,birch] | new OpenCode: block[birch] search[cedar,birch]
- 8 run(s) [15, -15, -40, -100, -250, -600, 5, -5]: A[pi]=Noted. | B[oc]=applied | list at once: block=birch; not in block (written with the memory tool; a search finds it)=cedar | Find: birch,cedar:inferred | Read by first id: content(cedar) | list at the cell's end: block=birch; not in block (written with the memory tool; a search finds it)=cedar | new Pi: block[birch] search[birch,cedar] | new OpenCode: block[birch] search[birch,cedar]
- 1 run(s) [restart]: RESTART A[pi]=Noted. | B[oc]=applied | list at once: block=birch; not in block (written with the memory tool; a search finds it)=cedar | Find: cedar:inferred,birch | Read by first id: content(cedar) | list at the cell's end: block=birch; not in block (written with the memory tool; a search finds it)=cedar | new Pi: block[birch] search[cedar,birch] | new OpenCode: block[birch] search[cedar,birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: Noted. (15x): Noted.
- oc :: applied (15x): TOOL SAID:  {"action":"revise","outcome":"applied","commitSeq":N,"knownAsOf":N,"objectId":"mem_X","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_X","mem_X"]}

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:37:28.500 {\"request_id\":\"call-71\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## own-correct-correct: rule kept for one person; correct + correct (other words)

the person's Pi types birch, the person's OpenCode types cedar. 15 runs, 90.2 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 6 run(s) [0, 40, 100, 250, 600, 1500]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=cedar | Find: cedar | Read by first id: content(cedar) | list at the cell's end: block=cedar | new Pi: block[cedar] search[cedar] | new OpenCode: block[cedar] search[cedar]
- 5 run(s) [15, -15, -40, 5, -5]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=cedar | new Pi: block[cedar] search[cedar] | new OpenCode: block[cedar] search[cedar]
- 1 run(s) [-100]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=cedar | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 2 run(s) [-250, -600]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 1 run(s) [restart]: RESTART A[pi]=Noted. | B[oc]=Noted. | list at once: block=cedar | Find: cedar | Read by first id: content(cedar) | list at the cell's end: block=cedar | new Pi: block[cedar] search[cedar] | new OpenCode: block[cedar] search[cedar]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: Noted. (15x): Noted.
- oc :: Noted. (15x): Noted.

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:49:11.865 {\"request_id\":\"call-57\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## own-erase-correct: rule kept for one person; erase + correct

operator erases with --principal, Pi types birch. 15 runs, 92.6 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 12 run(s) [0, 15, -15, 40, -40, 100, -100, 250, 600, 5, -5, 1500]: A[operator]=erase pending (claim_artifacts) | B[pi]=Noted. | list at once: block=birch | Find: birch | Read by first id: missing | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 2 run(s) [-250, -600]: A[operator]=erase pending (claim_artifacts) | B[pi]=Noted. | list at once: (nothing) | Find: (nothing) | Read by first id: missing | list at the cell's end: (nothing) | new Pi: block[] search[] | new OpenCode: block[] search[]
- 1 run(s) [restart]: RESTART A[operator]=erase pending (claim_artifacts) | B[pi]=Noted. | list at once: block=birch | Find: birch | Read by first id: missing | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- operator :: erase pending (claim_artifacts) (15x): exit 1 | stdout: {"cause":"claim_artifacts","joined":[],"state":"pending"} | stderr: eidnara-host workspace: the memory's text is replaced in the store, and a file named by the cause may still hold it; an erase does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites, or a page that an earlier build freed
- pi :: Noted. (15x): Noted.

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:50:43.852 {\"request_id\":\"call-41\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## own-mark-correct: rule kept for one person; mark (stale) + correct

OpenCode marks stale, Pi types birch. 15 runs, 94.3 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 12 run(s) [0, 15, -15, 40, -40, 100, -100, 250, 600, 5, -5, 1500]: A[oc]=mark: Applied | B[pi]=Noted. | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 2 run(s) [-250, -600]: A[oc]=mark: Not Applied | B[pi]=Noted. | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 1 run(s) [restart]: RESTART A[oc]=mark: Applied | B[pi]=Noted. | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- oc :: mark: Applied (13x): Eidnara Memory: Applied /  / mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. The plugin's own scan, which answers a search of more than 16 words and any search while ranked search is not available, can still find it, behind the others. Its text stays in the store, and the model that reads your messages for memory can still be given it: `explicit_reject` hides it from every read. / Disposition active -> stale, by mark_stale on mem_X / To have it back, state the rule again. A rule stored again has a new id. / Receipt #N.
- pi :: Noted. (15x): Noted.
- oc :: mark: Not Applied (2x): Eidnara Memory: Not Applied /  / mem_X is an earlier version of mem_X; this answer is for the newest. / - mem_X /   block: User stated: For T we use birch. /  / Nothing was written. To mark the newest version, run: / /eidnara-memory-mark mark_stale mem_X

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:52:17.744 {\"request_id\":\"call-57\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## plan-change-change: plan (open work); correct + correct (other words)

Pi changes the plan to birch, OpenCode to cedar. 15 runs, 83 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 2 run(s) [0, 40]: A[pi]=Noted. | B[oc]=Noted. | list at once: no room in block, open work=cedar; not in block, ended=birch | Find: cedar,birch:inferred | Read by first id: missing | list at the cell's end: no room in block, open work=cedar; not in block, ended=birch | new Pi: block[] search[birch,cedar] | new OpenCode: block[] search[birch,cedar]
- 2 run(s) [15, 250]: A[pi]=Noted. | B[oc]=Noted. | list at once: no room in block, open work=cedar; not in block, ended=birch | Find: birch:inferred,cedar | Read by first id: missing | list at the cell's end: no room in block, open work=cedar; not in block, ended=birch | new Pi: block[] search[birch,cedar] | new OpenCode: block[] search[birch,cedar]
- 3 run(s) [-15, -40, 5]: A[pi]=Noted. | B[oc]=Noted. | list at once: no room in block, open work=birch; not in block, ended=amber | Find: amber:inferred,birch | Read by first id: content(amber) | list at the cell's end: no room in block, open work=cedar; not in block, ended=birch | new Pi: block[] search[birch,cedar] | new OpenCode: block[] search[birch,cedar]
- 1 run(s) [100]: A[pi]=Noted. | B[oc]=Noted. | list at once: no room in block, open work=cedar; not in block, ended=birch | Find: birch:inferred,cedar | Read by first id: missing | list at the cell's end: no room in block, open work=cedar; not in block, ended=birch | new Pi: block[] search[cedar,birch] | new OpenCode: block[] search[cedar,birch]
- 1 run(s) [-100]: A[pi]=Noted. | B[oc]=Noted. | list at once: no room in block, open work=cedar; not in block, ended=amber | Find: birch,cedar:inferred | Read by first id: missing | list at the cell's end: no room in block, open work=birch; not in block, ended=cedar | new Pi: block[] search[birch,cedar] | new OpenCode: block[] search[birch,cedar]
- 1 run(s) [-250]: A[pi]=Noted. | B[oc]=Noted. | list at once: no room in block, open work=birch; not in block, ended=cedar | Find: cedar:inferred,birch | Read by first id: missing | list at the cell's end: no room in block, open work=birch; not in block, ended=cedar | new Pi: block[] search[cedar,birch] | new OpenCode: block[] search[cedar,birch]
- 1 run(s) [600]: A[pi]=Noted. | B[oc]=Noted. | list at once: block, open work=cedar; not in block, ended=birch | Find: cedar,birch:inferred | Read by first id: missing | list at the cell's end: no room in block, open work=cedar; not in block, ended=birch | new Pi: block[] search[birch,cedar] | new OpenCode: block[] search[birch,cedar]
- 1 run(s) [-600]: A[pi]=Noted. | B[oc]=Noted. | list at once: no room in block, open work=birch; not in block, ended=cedar | Find: birch,cedar:inferred | Read by first id: missing | list at the cell's end: no room in block, open work=birch; not in block, ended=cedar | new Pi: block[] search[cedar,birch] | new OpenCode: block[] search[cedar,birch]
- 1 run(s) [-5]: A[pi]=Noted. | B[oc]=Noted. | list at once: no room in block, open work=birch; not in block, ended=amber | Find: birch,amber:inferred | Read by first id: content(amber) | list at the cell's end: no room in block, open work=cedar; not in block, ended=birch | new Pi: block[] search[cedar,birch] | new OpenCode: block[] search[cedar,birch]
- 1 run(s) [1500]: A[pi]=Noted. | B[oc]=Noted. | list at once: no room in block, open work=birch; not in block, ended=amber | Find: birch:inferred,cedar | Read by first id: missing | list at the cell's end: no room in block, open work=cedar; not in block, ended=birch | new Pi: block[] search[birch,cedar] | new OpenCode: block[] search[birch,cedar]
- 1 run(s) [restart]: RESTART A[pi]=Noted. | B[oc]=Noted. | list at once: no room in block, open work=cedar; not in block, ended=birch | Find: birch:inferred,cedar | Read by first id: missing | list at the cell's end: no room in block, open work=cedar; not in block, ended=birch | new Pi: block[] search[cedar,birch] | new OpenCode: block[] search[cedar,birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: Noted. (15x): Noted.
- oc :: Noted. (15x): Noted.

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:38:50.550 {\"request_id\":\"call-61\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## plan-erase-change: plan (open work); erase + correct

operator erases the plan, Pi changes it to birch. 15 runs, 96.5 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 14 run(s) [0, 15, -15, 40, -40, 100, -100, 250, -250, 600, -600, 5, -5, 1500]: A[operator]=erase pending (claim_artifacts) | B[pi]=Noted. | list at once: no room in block, open work=birch | Find: birch | Read by first id: missing | list at the cell's end: no room in block, open work=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [restart]: RESTART A[operator]=erase pending (claim_artifacts) | B[pi]=Noted. | list at once: no room in block, open work=birch | Find: birch | Read by first id: missing | list at the cell's end: no room in block, open work=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- operator :: erase pending (claim_artifacts) (15x): exit 1 | stdout: {"cause":"claim_artifacts","joined":[],"state":"pending"} | stderr: eidnara-host workspace: the memory's text is replaced in the store, and a file named by the cause may still hold it; an erase does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites, or a page that an earlier build freed
- pi :: Noted. (15x): Noted.

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["18:43:20.330 {\"request_id\":\"call-43\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## plan-mark-change: plan (open work); mark (stale) + correct

OpenCode marks the plan stale, Pi changes it to birch. 15 runs, 88.9 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 12 run(s) [0, 15, -15, 40, -40, 100, -100, 250, 600, 5, -5, 1500]: A[oc]=mark: Applied | B[pi]=Noted. | list at once: no room in block, open work=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: no room in block, open work=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [-250]: A[oc]=mark: Not Applied | B[pi]=Noted. | list at once: no room in block, open work=birch; not in block, ended=amber | Find: birch,amber:inferred | Read by first id: content(amber) | list at the cell's end: no room in block, open work=birch; not in block, ended=amber | new Pi: block[] search[birch,amber] | new OpenCode: block[] search[birch,amber]
- 1 run(s) [-600]: A[oc]=mark: Not Applied | B[pi]=Noted. | list at once: no room in block, open work=birch; not in block, ended=amber | Find: amber:inferred,birch | Read by first id: content(amber) | list at the cell's end: no room in block, open work=birch; not in block, ended=amber | new Pi: block[] search[amber,birch] | new OpenCode: block[] search[amber,birch]
- 1 run(s) [restart]: RESTART A[oc]=mark: Applied | B[pi]=Noted. | list at once: no room in block, open work=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: no room in block, open work=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- oc :: mark: Applied (13x): Eidnara Memory: Applied /  / mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. The plugin's own scan, which answers a search of more than 16 words and any search while ranked search is not available, can still find it, behind the others. Its text stays in the store, and the model that reads your messages for memory can still be given it: `explicit_reject` hides it from every read. / Disposition active -> stale, by mark_stale on mem_X / To have it back, state the rule again. A rule stored again has a new id. / Receipt #N.
- pi :: Noted. (15x): Noted.
- oc :: mark: Not Applied (2x): Eidnara Memory: Not Applied /  / mem_X is an earlier version of mem_X; this answer is for the newest. / - mem_X /   not in block, ended: User stated: We plan to move T to amber next week. /  / Nothing was written. To mark the newest version, run: / /eidnara-memory-mark mark_stale mem_X

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:40:19.087 {\"request_id\":\"call-59\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## rule-correct-correct: typed rule; correct + correct (other words)

Pi types birch, OpenCode types cedar. 15 runs, 76.2 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 7 run(s) [0, 15, 40, 100, 250, 600, 5]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=cedar | Find: cedar | Read by first id: content(cedar) | list at the cell's end: block=cedar | new Pi: block[cedar] search[cedar] | new OpenCode: block[cedar] search[cedar]
- 3 run(s) [-15, -40, -5]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=cedar | new Pi: block[cedar] search[cedar] | new OpenCode: block[cedar] search[cedar]
- 1 run(s) [-100]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=cedar | Find: cedar | Read by first id: content(cedar) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 2 run(s) [-250, -600]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 1 run(s) [1500]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=birch | Find: cedar | Read by first id: content(cedar) | list at the cell's end: block=cedar | new Pi: block[cedar] search[cedar] | new OpenCode: block[cedar] search[cedar]
- 1 run(s) [restart]: RESTART A[pi]=Noted. | B[oc]=Noted. | list at once: block=cedar | Find: cedar | Read by first id: content(cedar) | list at the cell's end: block=cedar | new Pi: block[cedar] search[cedar] | new OpenCode: block[cedar] search[cedar]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: Noted. (15x): Noted.
- oc :: Noted. (15x): Noted.

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:24:11.221 {\"request_id\":\"call-57\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## rule-correct-reject: typed rule; correct + archive (explicit_reject)

Pi types birch, OpenCode rejects the rule. 15 runs, 73.4 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 1 run(s) [0]: A[pi]=Noted. | B[oc]=mark: Applied | list at once: (nothing) | Find: (nothing) | Read by first id: missing | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 9 run(s) [15, -15, 40, -40, -100, -250, -600, 5, -5]: A[pi]=Noted. | B[oc]=mark: Applied | list at once: block=birch | Find: birch | Read by first id: missing | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 4 run(s) [100, 250, 600, 1500]: A[pi]=Noted. | B[oc]=mark: Not Applied | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 1 run(s) [restart]: RESTART A[pi]=Noted. | B[oc]=mark: Not Applied | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: Noted. (15x): Noted.
- oc :: mark: Applied (10x): Eidnara Memory: Applied /  / explicit_reject: you do not want it. No list and no search shows it, and the same words of a rule that was approved for the block are normally kept out when you state them again. / Disposition active -> rejected, by explicit_reject on mem_X / The memory's text stays in the store and is hidden from every read while the memory is rejected. / To take it back, run: / /eidnara-memory-mark mark_stale mem_X / Once that is applied, state the rule again. A rule stored again has a new id. / The command is refused when this memory has no valid approval. / Another copy of the same words that you took out can still hold them back. / Receipt #N.
- oc :: mark: Not Applied (5x): Eidnara Memory: Not Applied /  / mem_X is an earlier version of mem_X; this answer is for the newest. / - mem_X /   block: User stated: For T we use birch. /  / Nothing was written. To mark the newest version, run: / /eidnara-memory-mark explicit_reject mem_X

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:25:23.854 {\"request_id\":\"call-46\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## rule-erase-correct: typed rule; erase + correct

operator erases, Pi types birch. 15 runs, 81.1 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 11 run(s) [0, 15, -15, 40, -40, 100, 250, 600, 5, -5, 1500]: A[operator]=erase pending (claim_artifacts) | B[pi]=Noted. | list at once: block=birch | Find: birch | Read by first id: missing | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 3 run(s) [-100, -250, -600]: A[operator]=erase pending (claim_artifacts) | B[pi]=Noted. | list at once: (nothing) | Find: (nothing) | Read by first id: missing | list at the cell's end: (nothing) | new Pi: block[] search[] | new OpenCode: block[] search[]
- 1 run(s) [restart]: RESTART A[operator]=erase pending (claim_artifacts) | B[pi]=Noted. | list at once: block=birch | Find: birch | Read by first id: missing | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- operator :: erase pending (claim_artifacts) (15x): exit 1 | stdout: {"cause":"claim_artifacts","joined":[],"state":"pending"} | stderr: eidnara-host workspace: the memory's text is replaced in the store, and a file named by the cause may still hold it; an erase does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites, or a page that an earlier build freed
- pi :: Noted. (15x): Noted.

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:28:06.855 {\"request_id\":\"call-40\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## rule-mark-correct: typed rule; mark (stale) + correct

OpenCode marks stale, Pi types birch. 15 runs, 82 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 2 run(s) [0, -100]: A[oc]=mark: Commit Refused | B[pi]=Noted. | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 10 run(s) [15, -15, 40, -40, 100, 250, 600, 5, -5, 1500]: A[oc]=mark: Applied | B[pi]=Noted. | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 2 run(s) [-250, -600]: A[oc]=mark: Not Applied | B[pi]=Noted. | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 1 run(s) [restart]: RESTART A[oc]=mark: Applied | B[pi]=Noted. | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- oc :: mark: Commit Refused (2x): Eidnara Memory: Commit Refused /  / The named object does not exist, is not live, or is not scoped to this project. (invalid:not_found)
- pi :: Noted. (15x): Noted.
- oc :: mark: Applied (11x): Eidnara Memory: Applied /  / mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. The plugin's own scan, which answers a search of more than 16 words and any search while ranked search is not available, can still find it, behind the others. Its text stays in the store, and the model that reads your messages for memory can still be given it: `explicit_reject` hides it from every read. / Disposition active -> stale, by mark_stale on mem_X / To have it back, state the rule again. A rule stored again has a new id. / Receipt #N.
- oc :: mark: Not Applied (2x): Eidnara Memory: Not Applied /  / mem_X is an earlier version of mem_X; this answer is for the newest. / - mem_X /   block: User stated: For T we use birch. /  / Nothing was written. To mark the newest version, run: / /eidnara-memory-mark mark_stale mem_X

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:26:45.779 {\"request_id\":\"call-57\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## rule-mark-mark: typed rule; the same mark twice

Pi and OpenCode both mark stale. 15 runs, 55.2 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 14 run(s) [0, 15, -15, 40, -40, 100, -100, 250, -250, 600, -600, 5, -5, 1500]: A[pi]=mark: Applied | B[oc]=mark: Applied | list at once: stale, not in block=amber | Find: amber:outdated | Read by first id: content(amber) | list at the cell's end: stale, not in block=amber | new Pi: block[] search[amber] | new OpenCode: block[] search[amber]
- 1 run(s) [restart]: RESTART A[pi]=mark: Applied | B[oc]=mark: Applied | list at once: stale, not in block=amber | Find: amber:outdated | Read by first id: content(amber) | list at the cell's end: stale, not in block=amber | new Pi: block[] search[amber] | new OpenCode: block[] search[amber]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: mark: Applied (15x): [entry] /eidnara-memory-mark :: ## Eidnara Memory: Applied /  / mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. The plugin's own scan, which answers a search of more than 16 words and any search while ranked search is not available, can still find it, behind the others. Its text stays in the store, and the model that reads your messages for memory can still be given it: `explicit_reject` hides it from every read. / Disposition active -> stale, by mark_stale on mem_X / To have it back, state the rule again. A rule stored again has a new id. / Receipt #N.
- oc :: mark: Applied (15x): Eidnara Memory: Applied /  / mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. The plugin's own scan, which answers a search of more than 16 words and any search while ranked search is not available, can still find it, behind the others. Its text stays in the store, and the model that reads your messages for memory can still be given it: `explicit_reject` hides it from every read. / Disposition stale -> stale, by mark_stale on mem_X / To have it back, state the rule again. A rule stored again has a new id. / Receipt #N.

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:22:18.568 {\"request_id\":\"call-43\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## rule-new-other-words: no memory yet; two new rules that say the opposite

Pi types amber, OpenCode types cedar. 15 runs, 65.1 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 1 run(s) [0]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=amber | Find: cedar | Read by first id: - | list at the cell's end: block=cedar | new Pi: block[cedar] search[cedar] | new OpenCode: block[cedar] search[cedar]
- 5 run(s) [15, -15, -40, 5, -5]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=cedar; block=amber | Find: cedar,amber | Read by first id: - | list at the cell's end: block=cedar; block=amber | new Pi: block[cedar,amber] search[cedar,amber] | new OpenCode: block[cedar,amber] search[cedar,amber]
- 5 run(s) [40, 100, 250, 600, 1500]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=cedar | Find: cedar | Read by first id: - | list at the cell's end: block=cedar | new Pi: block[cedar] search[cedar] | new OpenCode: block[cedar] search[cedar]
- 1 run(s) [-100]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=amber; block=cedar | Find: amber,cedar | Read by first id: - | list at the cell's end: block=amber; block=cedar | new Pi: block[amber,cedar] search[amber,cedar] | new OpenCode: block[amber,cedar] search[amber,cedar]
- 2 run(s) [-250, -600]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=amber | Find: amber | Read by first id: - | list at the cell's end: block=amber | new Pi: block[amber] search[amber] | new OpenCode: block[amber] search[amber]
- 1 run(s) [restart]: RESTART A[pi]=Noted. | B[oc]=Noted. | list at once: block=cedar | Find: cedar | Read by first id: - | list at the cell's end: block=cedar | new Pi: block[cedar] search[cedar] | new OpenCode: block[cedar] search[cedar]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: Noted. (15x): Noted.
- oc :: Noted. (15x): Noted.

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:47:42.313 {\"request_id\":\"call-35\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## rule-new-same-words: no memory yet; the same new rule twice

Pi and OpenCode both type amber. 15 runs, 58 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 14 run(s) [0, 15, -15, 40, -40, 100, -100, 250, -250, 600, -600, 5, -5, 1500]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=amber | Find: amber | Read by first id: - | list at the cell's end: block=amber | new Pi: block[amber] search[amber] | new OpenCode: block[amber] search[amber]
- 1 run(s) [restart]: RESTART A[pi]=Noted. | B[oc]=Noted. | list at once: block=amber | Find: amber | Read by first id: - | list at the cell's end: block=amber | new Pi: block[amber] search[amber] | new OpenCode: block[amber] search[amber]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: Noted. (15x): Noted.
- oc :: Noted. (15x): Noted.

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:30:23.153 {\"request_id\":\"call-29\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## rule-same-words: typed rule; the same correction twice

Pi and OpenCode both type birch. 15 runs, 78 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 14 run(s) [0, 15, -15, 40, -40, 100, -100, 250, -250, 600, -600, 5, -5, 1500]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 1 run(s) [restart]: RESTART A[pi]=Noted. | B[oc]=Noted. | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: Noted. (15x): Noted.
- oc :: Noted. (15x): Noted.

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:29:25.096 {\"request_id\":\"call-57\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## rule-typed-vs-create: typed rule; typed correction + tool create

Pi types birch, OpenCode's agent is asked to remember cedar. 15 runs, 81.7 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 6 run(s) [0, 40, 100, 250, 600, 1500]: A[pi]=Noted. | B[oc]=applied | list at once: block=birch; not in block (written with the memory tool; a search finds it)=cedar | Find: cedar:inferred,birch | Read by first id: content(birch) | list at the cell's end: block=birch; not in block (written with the memory tool; a search finds it)=cedar | new Pi: block[birch] search[cedar,birch] | new OpenCode: block[birch] search[cedar,birch]
- 8 run(s) [15, -15, -40, -100, -250, -600, 5, -5]: A[pi]=Noted. | B[oc]=applied | list at once: block=birch; not in block (written with the memory tool; a search finds it)=cedar | Find: birch,cedar:inferred | Read by first id: content(birch) | list at the cell's end: block=birch; not in block (written with the memory tool; a search finds it)=cedar | new Pi: block[birch] search[birch,cedar] | new OpenCode: block[birch] search[birch,cedar]
- 1 run(s) [restart]: RESTART A[pi]=Noted. | B[oc]=applied | list at once: block=birch; not in block (written with the memory tool; a search finds it)=cedar | Find: cedar:inferred,birch | Read by first id: content(birch) | list at the cell's end: block=birch; not in block (written with the memory tool; a search finds it)=cedar | new Pi: block[birch] search[cedar,birch] | new OpenCode: block[birch] search[cedar,birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: Noted. (15x): Noted.
- oc :: applied (15x): TOOL SAID:  {"action":"create","outcome":"applied","commitSeq":N,"knownAsOf":N,"objectId":"mem_X","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_X"]}

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:33:04.311 {\"request_id\":\"call-71\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## rule-typed-vs-tool: typed rule; typed correction + tool revise

Pi types birch, OpenCode's agent revises to cedar. 15 runs, 80 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 5 run(s) [0, 100, 250, 600, 1500]: A[pi]=Noted. | B[oc]=ERR not-found-or-not-visible | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 8 run(s) [15, -15, -40, -100, -250, -600, 5, -5]: A[pi]=Noted. | B[oc]=ERR users-own | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 1 run(s) [40]: A[pi]=Noted. | B[oc]=ERR superseded-reread | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]
- 1 run(s) [restart]: RESTART A[pi]=Noted. | B[oc]=ERR not-found-or-not-visible | list at once: block=birch | Find: birch | Read by first id: content(birch) | list at the cell's end: block=birch | new Pi: block[birch] search[birch] | new OpenCode: block[birch] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: Noted. (15x): Noted.
- oc :: ERR not-found-or-not-visible (6x): TOOL SAID:  Error: memory not found or not visible from this project: mem_X
- oc :: ERR users-own (8x): TOOL SAID:  Error: This memory rests on the user's own statement or on an approval, and this tool does not change or archive it; nothing was written. Tell the user the two ways, in a session opened at the root of this project: state the new rule in a message as a plain sentence, which normally replaces it while memory capture is on, or run /eidnara-memory-mark mark_stale mem_X to take it out. If memory was switched off for this session since this call read the memory, that is the cause instead.
- oc :: ERR superseded-reread (1x): TOOL SAID:  Error: The object was superseded; read again and target its replacement. Re-read mem_X with eidnara_memory get, then retry.

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:31:42.909 {\"request_id\":\"call-57\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## seed-correct-correct: host-seeded record; correct + correct (two hosts)

one host corrects to birch, a second to cedar. 15 runs, 41.8 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 8 run(s) [0, 15, 40, 100, 250, 600, 5, 1500]: A[host]=seed ok | B[host]=seed rejected (invalid: operation_key_reused) | list at once: not in block=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 6 run(s) [-15, -40, -100, -250, -600, -5]: A[host]=seed rejected (invalid: operation_key_reused) | B[host]=seed ok | list at once: not in block=cedar | Find: cedar:inferred | Read by first id: content(cedar) | list at the cell's end: not in block=cedar | new Pi: block[] search[cedar] | new OpenCode: block[] search[cedar]
- 1 run(s) [restart]: RESTART A[host]=seed ok | B[host]=seed rejected (invalid: operation_key_reused) | list at once: not in block=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- host :: seed ok (15x): exit 0 | stdout: {"object_id":"mem_X","revision":2} | stderr: 
- host :: seed rejected (invalid: operation_key_reused) (15x): exit 1 | stdout:  | stderr: eidnara-host gateway: seeding rejected (invalid: operation_key_reused); nothing was written

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:20:39.122 {\"request_id\":\"call-57\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## seed-correct-revise: host-seeded record; correct + correct (other words)

the host corrects to birch, Pi's agent revises to cedar. 15 runs, 42.8 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 10 run(s) [0, 15, -15, 40, 100, 250, 600, 5, -5, 1500]: A[host]=seed ok | B[pi]=ERR not-found-or-not-visible | list at once: not in block=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [-40]: A[host]=seed ok | B[pi]=ERR superseded-reread | list at once: not in block=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 3 run(s) [-100, -250, -600]: A[host]=seed rejected (invalid: not_found) | B[pi]=applied | list at once: not in block=cedar | Find: cedar:inferred | Read by first id: content(cedar) | list at the cell's end: not in block=cedar | new Pi: block[] search[cedar] | new OpenCode: block[] search[cedar]
- 1 run(s) [restart]: RESTART A[host]=seed ok | B[pi]=ERR not-found-or-not-visible | list at once: not in block=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- host :: seed ok (12x): exit 0 | stdout: {"object_id":"mem_X","revision":2} | stderr: 
- pi :: ERR not-found-or-not-visible (11x): TOOL SAID:  Error: memory not found or not visible from this project: mem_X
- pi :: ERR superseded-reread (1x): TOOL SAID:  Error: The object was superseded; read again and target its replacement. Re-read mem_X with eidnara_memory get, then retry.
- host :: seed rejected (invalid: not_found) (3x): exit 1 | stdout:  | stderr: eidnara-host gateway: seeding rejected (invalid: not_found); nothing was written
- pi :: applied (3x): TOOL SAID:  {"action":"revise","outcome":"applied","commitSeq":N,"knownAsOf":N,"objectId":"mem_X","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_X","mem_X"]}

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:18:37.041 {\"request_id\":\"call-57\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## seed-erase-correct: host-seeded record; erase + correct

operator erases, the host corrects to birch. 15 runs, 39.3 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 7 run(s) [0, -15, -40, -100, -250, -600, -5]: A[operator]=erase pending (claim_artifacts) | B[host]=seed ok | list at once: (nothing) | Find: (nothing) | Read by first id: missing | list at the cell's end: (nothing) | new Pi: block[] search[] | new OpenCode: block[] search[]
- 7 run(s) [15, 40, 100, 250, 600, 5, 1500]: A[operator]=erase pending (claim_artifacts) | B[host]=seed rejected (invalid: not_found) | list at once: (nothing) | Find: (nothing) | Read by first id: missing | list at the cell's end: (nothing) | new Pi: block[] search[] | new OpenCode: block[] search[]
- 1 run(s) [restart]: RESTART A[operator]=erase pending (claim_artifacts) | B[host]=seed rejected (invalid: not_found) | list at once: (nothing) | Find: (nothing) | Read by first id: missing | list at the cell's end: (nothing) | new Pi: block[] search[] | new OpenCode: block[] search[]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- operator :: erase pending (claim_artifacts) (15x): exit 1 | stdout: {"cause":"claim_artifacts","joined":[],"state":"pending"} | stderr: eidnara-host workspace: the memory's text is replaced in the store, and a file named by the cause may still hold it; an erase does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites, or a page that an earlier build freed
- host :: seed ok (7x): exit 0 | stdout: {"object_id":"mem_X","revision":2} | stderr: 
- host :: seed rejected (invalid: not_found) (8x): exit 1 | stdout:  | stderr: eidnara-host gateway: seeding rejected (invalid: not_found); nothing was written

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:19:57.945 {\"request_id\":\"call-29\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## seed-mark-correct: host-seeded record; mark (stale) + correct

Pi's person marks stale, the host corrects to birch. 15 runs, 44.9 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 6 run(s) [0, -15, -40, -100, -250, -600]: A[pi]=mark: Not Applied | B[host]=seed ok | list at once: not in block=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 7 run(s) [15, 40, 100, 250, 600, 5, 1500]: A[pi]=mark: Applied | B[host]=seed ok | list at once: not in block=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [-5]: A[pi]=mark: Commit Refused | B[host]=seed ok | list at once: not in block=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]
- 1 run(s) [restart]: RESTART A[pi]=mark: Applied | B[host]=seed ok | list at once: not in block=birch | Find: birch:inferred | Read by first id: content(birch) | list at the cell's end: not in block=birch | new Pi: block[] search[birch] | new OpenCode: block[] search[birch]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: mark: Not Applied (6x): [notify] ## Eidnara Memory: Not Applied /  / mem_X is an earlier version of mem_X; this answer is for the newest. / - mem_X /   not in block: For T we use birch. /  / Nothing was written. To mark the newest version, run: / /eidnara-memory-mark mark_stale mem_X
- host :: seed ok (15x): exit 0 | stdout: {"object_id":"mem_X","revision":2} | stderr: 
- pi :: mark: Applied (8x): [entry] /eidnara-memory-mark :: ## Eidnara Memory: Applied /  / mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. The plugin's own scan, which answers a search of more than 16 words and any search while ranked search is not available, can still find it, behind the others. Its text stays in the store, and the model that reads your messages for memory can still be given it: `explicit_reject` hides it from every read. / Disposition active -> stale, by mark_stale on mem_X / To have it back, state the rule again. A rule stored again has a new id. / Receipt #N.
- pi :: mark: Commit Refused (1x): [entry] /eidnara-memory-mark :: ## Eidnara Memory: Commit Refused /  / The named object does not exist, is not live, or is not scoped to this project. (invalid:not_found)

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:21:24.023 {\"request_id\":\"call-57\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## seed-retire-revise: host-seeded record; correct + archive (retire)

the host retires, OpenCode's agent revises to cedar. 15 runs, 41.4 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 11 run(s) [0, 15, -15, 40, -40, 100, 250, 600, 5, -5, 1500]: A[host]=seed ok | B[oc]=ERR not-found-or-not-visible | list at once: (nothing) | Find: (nothing) | Read by first id: missing | list at the cell's end: (nothing) | new Pi: block[] search[] | new OpenCode: block[] search[]
- 3 run(s) [-100, -250, -600]: A[host]=seed rejected (invalid: not_found) | B[oc]=applied | list at once: not in block=cedar | Find: cedar:inferred | Read by first id: content(cedar) | list at the cell's end: not in block=cedar | new Pi: block[] search[cedar] | new OpenCode: block[] search[cedar]
- 1 run(s) [restart]: RESTART A[host]=seed ok | B[oc]=ERR not-found-or-not-visible | list at once: (nothing) | Find: (nothing) | Read by first id: missing | list at the cell's end: (nothing) | new Pi: block[] search[] | new OpenCode: block[] search[]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- host :: seed ok (12x): exit 0 | stdout: {"object_id":"mem_X","revision":1} | stderr: 
- oc :: ERR not-found-or-not-visible (12x): TOOL SAID:  Error: memory not found or not visible from this project: mem_X
- host :: seed rejected (invalid: not_found) (3x): exit 1 | stdout:  | stderr: eidnara-host gateway: seeding rejected (invalid: not_found); nothing was written
- oc :: applied (3x): TOOL SAID:  {"action":"revise","outcome":"applied","commitSeq":N,"knownAsOf":N,"objectId":"mem_X","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_X","mem_X"]}

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:19:19.254 {\"request_id\":\"call-35\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## stale-reject-restate: rule marked stale; archive (explicit_reject) + restate

OpenCode rejects the stale rule, Pi types its words again. 15 runs, 92.9 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 12 run(s) [0, 15, -15, 40, -40, 100, -100, 250, 600, 5, -5, 1500]: A[oc]=mark: Applied | B[pi]=Noted. | list at once: (nothing) | Find: (nothing) | Read by first id: missing | list at the cell's end: (nothing) | new Pi: block[] search[] | new OpenCode: block[] search[]
- 2 run(s) [-250, -600]: A[oc]=mark: Applied | B[pi]=Noted. | list at once: block=amber | Find: amber | Read by first id: missing | list at the cell's end: block=amber | new Pi: block[amber] search[amber] | new OpenCode: block[amber] search[amber]
- 1 run(s) [restart]: RESTART A[oc]=mark: Applied | B[pi]=Noted. | list at once: (nothing) | Find: (nothing) | Read by first id: missing | list at the cell's end: (nothing) | new Pi: block[] search[] | new OpenCode: block[] search[]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- oc :: mark: Applied (15x): Eidnara Memory: Applied /  / explicit_reject: you do not want it. No list and no search shows it, and the same words of a rule that was approved for the block are normally kept out when you state them again. / Disposition stale -> rejected, by explicit_reject on mem_X / The memory's text stays in the store and is hidden from every read while the memory is rejected. / To take it back, run: / /eidnara-memory-mark mark_stale mem_X / Once that is applied, state the rule again. A rule stored again has a new id. / The command is refused when this memory has no valid approval. / Another copy of the same words that you took out can still hold them back. / Receipt #N.
- pi :: Noted. (15x): Noted.

Told unasked during the runs (beside a command's own answer): 
- (13x) pi: [notify] You took this rule out of memory before, so it stays out: "For T we use amber.…". To bring it back, try this and then state it again: / /eidnara-memory-mark mark_stale mem_X
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:43:21.752 {\"request_id\":\"call-31\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr

## stale-restate-correct: rule marked stale; restate + correct

Pi types the stale words again, OpenCode types cedar. 15 runs, 90.2 s.

Runs by outcome (B's offset behind A in ms, or restart):

- 5 run(s) [0, 100, 250, 600, 1500]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=cedar | Find: cedar | Read by first id: missing | list at the cell's end: block=cedar | new Pi: block[cedar] search[cedar] | new OpenCode: block[cedar] search[cedar]
- 4 run(s) [15, -15, 5, -5]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=cedar; block=amber | Find: cedar,amber | Read by first id: content(cedar) | list at the cell's end: block=cedar; block=amber | new Pi: block[cedar,amber] search[cedar,amber] | new OpenCode: block[cedar,amber] search[cedar,amber]
- 2 run(s) [40, -40]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=cedar; block=amber | Find: cedar,amber | Read by first id: content(cedar) | list at the cell's end: block=cedar; block=amber | new Pi: block[amber,cedar] search[cedar,amber] | new OpenCode: block[amber,cedar] search[cedar,amber]
- 1 run(s) [-100]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=cedar | Find: amber | Read by first id: content(amber) | list at the cell's end: block=amber | new Pi: block[amber] search[amber] | new OpenCode: block[amber] search[amber]
- 2 run(s) [-250, -600]: A[pi]=Noted. | B[oc]=Noted. | list at once: block=amber | Find: amber | Read by first id: content(amber) | list at the cell's end: block=amber | new Pi: block[amber] search[amber] | new OpenCode: block[amber] search[amber]
- 1 run(s) [restart]: RESTART A[pi]=Noted. | B[oc]=Noted. | list at once: block=cedar | Find: cedar | Read by first id: missing | list at the cell's end: block=cedar | new Pi: block[cedar] search[cedar] | new OpenCode: block[cedar] search[cedar]

Answers, word for word (first of each kind; mem_X an id, T the topic word):

- pi :: Noted. (15x): Noted.
- oc :: Noted. (15x): Noted.

Told unasked during the runs (beside a command's own answer): nothing
At the open windows' next turn: pi told []; oc told []
New sessions told: pi []; oc []. Host relaunches: 1 ["17:41:49.173 {\"request_id\":\"call-58\",\"results\":[],\"sources\":[{\"outcome\":\"unavailable\",\"source\":\"memory\"}]}"]
Restart said: exit 0 | Daemon restart: running (started) Effects: stop_committed=true start_committed=true Check artifact.current_generation: pass (healthy) Check lifecycle.fences: pass (healthy) Check lifecycle.publication: pass (healthy) Versions: release=0.1.0 proof=curr
