### The artifact ingest (`kernel.artifact.ingest.begin`, `.page`, `.finish`): four cells, two with memory on and two with memory off

Builds of `e35d9790b`, 30 December 2026, 13:23 UTC. Three uploads in a cell: one of two pages on a route that stays open and that is never finished ahead of the kill (`ib`, `ia`, `ic`; its finish `if` comes behind the restart); one whose route closes behind its begin (`kb`, `kp`); one whole on one route behind the restart, with a search between its page and its finish (`jb`, `jp`, the search `staged`, `jf`, the search `finished`).

```
ingest ig0001: write calls with a word of an upload: 1; write eidnara/context/kernel/artifacts/tmp/.artifact-<sha256>-<n>.tmp [jp] 1619.4 ms behind the page's send, 2.4 ms behind the finish's send, -22.6 ms against its answer; refused steps: 0 of 9; ms to answer of the nine steps: 1,0,0,3,3,3,1,0,25
ingest ig0002: write calls with a word of an upload: 1; write eidnara/context/kernel/artifacts/tmp/.artifact-<sha256>-<n>.tmp [jp] 1620.2 ms behind the page's send, 2.2 ms behind the finish's send, -20.8 ms against its answer; refused steps: 0 of 9; ms to answer of the nine steps: 1,1,0,4,3,3,1,1,23
ingestoff ig0003: write calls with a word of an upload: 0; refused steps: 9 of 9; ms to answer of the nine steps: 1,0,1,3,3,3,1,0,2
ingestoff ig0004: write calls with a word of an upload: 0; refused steps: 9 of 9; ms to answer of the nine steps: 1,0,0,3,4,3,1,1,1
```

Eight more cells of the arm `ingest` with the fault `racejf:<ms>`: the daemon is ended by SIGKILL that long behind the send of the second upload's `finish`, the cell is searched, the daemon is started again and the cell is searched 1 s behind the start and behind the orderly stop. Each line: what the caller of `finish` had, and the places of the page's word (and of the payload's SHA-256 in the evidence row) at each search.

```
ingest racejf:3 ij0001: finish answered: THROWN {"code":"generation_retired","message":"connection ge; write calls with the page's word: 1; at the kill: kernel/artifacts/tmp/.artifact-<sha256>-<n>.tmp; 1 s behind the restart: nothing; behind the stop: nothing
ingest racejf:5 ij0002: finish answered: THROWN {"code":"generation_retired","message":"connection ge; write calls with the page's word: 1; at the kill: kernel/artifacts/tmp/.artifact-<sha256>-<n>.tmp; 1 s behind the restart: nothing; behind the stop: nothing
ingest racejf:8 ij0003: finish answered: THROWN {"code":"generation_retired","message":"connection ge; write calls with the page's word: 1; at the kill: kernel/artifacts/tmp/.artifact-<sha256>-<n>.tmp; 1 s behind the restart: nothing; behind the stop: nothing
ingest racejf:11 ij0004: finish answered: THROWN {"code":"generation_retired","message":"connection ge; write calls with the page's word: 1; at the kill: kernel/artifacts/objects/<2>/<62>; 1 s behind the restart: nothing; behind the stop: nothing
ingest racejf:14 ij0005: finish answered: THROWN {"code":"generation_retired","message":"connection ge; write calls with the page's word: 1; at the kill: kernel/artifacts/objects/<2>/<62>; 1 s behind the restart: nothing; behind the stop: nothing
ingest racejf:17 ij0006: finish answered: THROWN {"code":"generation_retired","message":"connection ge; write calls with the page's word: 1; at the kill: kernel/artifacts/objects/<2>/<62> + kernel.sqlite:evidence_meta.artifact_digest; 1 s behind the restart: kernel/artifacts/objects/<2>/<62> + kernel.sqlite:evidence_meta.artifact_digest; behind the stop: kernel/artifacts/objects/<2>/<62> + kernel.sqlite:evidence_meta.artifact_digest
ingest racejf:20 ij0007: finish answered: {"handle":{"digest":"f5f74eeefed5ee18f1ff9fae47ae6fad96f89b6; write calls with the page's word: 1; at the kill: kernel/artifacts/objects/<2>/<62> + kernel.sqlite:evidence_meta.artifact_digest; 1 s behind the restart: kernel/artifacts/objects/<2>/<62> + kernel.sqlite:evidence_meta.artifact_digest; behind the stop: kernel/artifacts/objects/<2>/<62> + kernel.sqlite:evidence_meta.artifact_digest
ingest racejf:24 ij0008: finish answered: {"handle":{"digest":"a0b6fcfc44bf350613501268c8baa42ad381173; write calls with the page's word: 1; at the kill: kernel/artifacts/objects/<2>/<62> + kernel.sqlite:evidence_meta.artifact_digest; 1 s behind the restart: kernel/artifacts/objects/<2>/<62> + kernel.sqlite:evidence_meta.artifact_digest; behind the stop: kernel/artifacts/objects/<2>/<62> + kernel.sqlite:evidence_meta.artifact_digest
```

So a kill between the artifact's write and the Kernel's commit leaves the bytes in the temporary file (3 to 8 ms) or in the object that no row names yet (11 and 14 ms), and the next start removes both; from 17 ms the row stands and the artifact stays, with the caller answered or not.

The rows of the nine steps in each cell (the other doors of a wire cell ran as in the arms `on` and `memoff` and are left out here; the reports hold them):

### arm `ingest`, fault `none`, cell `ig0001` (commit e35d9790b, 2026-12-30T13:23:20.908Z)

| door | answer | ms to answer | write calls with the word (file: calls; first one against the send, against the answer) | at rest | killed | restarted | stopped |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `ib` kernel.artifact.ingest.begin of two pages, on a route that stays open (no word of its own) | {"page_bytes_max":16777216,"state":{"kin | 1 | 0 | 0 | 0 | 0 | 0 |
| `ia` kernel.artifact.ingest.page 0 of that upload, which is not finished ahead of the kill | {"received_bytes":61,"received_pages":1, | 0 | 0 | 0 | 0 | 0 | 0 |
| `ic` kernel.artifact.ingest.page 1 of the same upload | {"received_bytes":108,"received_pages":2 | 0 | 0 | 0 | 0 | 0 | 0 |
| `kb` kernel.artifact.ingest.begin on a route that closes behind it (no word of its own) | {"page_bytes_max":16777216,"state":{"kin | 3 | 0 | 0 | 0 | 0 | 0 |
| `kp` kernel.artifact.ingest.page 0 of that upload, on another route | {"state":{"kind":"invalid","reason":"upl | 3 | 0 | 0 | 0 | 0 | 0 |
| `if` kernel.artifact.ingest.finish of the upload that was paged ahead of the kill (no word of its own) | {"state":{"kind":"invalid","reason":"upl | 3 | 0 | 0 | 0 | 0 | 0 |
| `jb` kernel.artifact.ingest.begin of one page, on one route with its page and its finish (no word of its own) | {"page_bytes_max":16777216,"state":{"kin | 1 | 0 | 0 | 0 | 0 | 0 |
| `jp` kernel.artifact.ingest.page 0 of the second upload | {"received_bytes":62,"received_pages":1, | 0 | context/kernel/artifacts/tmp/.artifact-c8e32d5af3c772d6cf6164865ad1adf7ec085826bd8f93f7ecc733ee7cb55379-3783885545193603072.tmp: 1; first 1619 ms behind the send, 1619 ms against the answer | 0 | 0 | 0 | context/kernel/artifacts/objects/c8/e32d5af3c772d6cf6164865ad1adf7ec085826bd8f93f7ecc733ee7cb55379; context/kernel/kernel.sqlite:evidence_meta.artifact_digest (digest) |
| `jf` kernel.artifact.ingest.finish of the second upload (no word of its own) | {"handle":{"digest":"c8e32d5af3c772d6cf6 | 25 | 0 | 0 | 0 | 0 | 0 |

Searched: behind-submit: 20 files, 2532124 bytes; at-rest: 20 files, 2556957 bytes; killed: 22 files, 2558711 bytes; restarted: 22 files, 2125878 bytes; staged: 22 files, 2125878 bytes; finished: 23 files, 2290740 bytes; stopped: 19 files, 1788159 bytes. Write calls of the daemon that carried a word of the cell: 25. Notes: [318 ms] the leased work shows 2 messages to the model fixture/deterministic / [5335 ms] the user's file behind the restart: {"history_summarizer":{"module_model":"fixture/deterministic"},"memory":{"enabled":true,"auto_capture":true,"auto_promote":true},"source_cap

### arm `ingest`, fault `none`, cell `ig0002` (commit e35d9790b, 2026-12-30T13:23:20.909Z)

| door | answer | ms to answer | write calls with the word (file: calls; first one against the send, against the answer) | at rest | killed | restarted | stopped |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `ib` kernel.artifact.ingest.begin of two pages, on a route that stays open (no word of its own) | {"page_bytes_max":16777216,"state":{"kin | 1 | 0 | 0 | 0 | 0 | 0 |
| `ia` kernel.artifact.ingest.page 0 of that upload, which is not finished ahead of the kill | {"received_bytes":61,"received_pages":1, | 1 | 0 | 0 | 0 | 0 | 0 |
| `ic` kernel.artifact.ingest.page 1 of the same upload | {"received_bytes":108,"received_pages":2 | 0 | 0 | 0 | 0 | 0 | 0 |
| `kb` kernel.artifact.ingest.begin on a route that closes behind it (no word of its own) | {"page_bytes_max":16777216,"state":{"kin | 4 | 0 | 0 | 0 | 0 | 0 |
| `kp` kernel.artifact.ingest.page 0 of that upload, on another route | {"state":{"kind":"invalid","reason":"upl | 3 | 0 | 0 | 0 | 0 | 0 |
| `if` kernel.artifact.ingest.finish of the upload that was paged ahead of the kill (no word of its own) | {"state":{"kind":"invalid","reason":"upl | 3 | 0 | 0 | 0 | 0 | 0 |
| `jb` kernel.artifact.ingest.begin of one page, on one route with its page and its finish (no word of its own) | {"page_bytes_max":16777216,"state":{"kin | 1 | 0 | 0 | 0 | 0 | 0 |
| `jp` kernel.artifact.ingest.page 0 of the second upload | {"received_bytes":62,"received_pages":1, | 1 | context/kernel/artifacts/tmp/.artifact-9ad3d2a6589602f9e54d4d98c9034c2bf00991cc905ed6019645679ebc394dc4-3784229099627610112.tmp: 1; first 1620 ms behind the send, 1619 ms against the answer | 0 | 0 | 0 | context/kernel/artifacts/objects/9a/d3d2a6589602f9e54d4d98c9034c2bf00991cc905ed6019645679ebc394dc4; context/kernel/kernel.sqlite:evidence_meta.artifact_digest (digest) |
| `jf` kernel.artifact.ingest.finish of the second upload (no word of its own) | {"handle":{"digest":"9ad3d2a6589602f9e54 | 23 | 0 | 0 | 0 | 0 | 0 |

Searched: behind-submit: 20 files, 2532128 bytes; at-rest: 20 files, 2556961 bytes; killed: 22 files, 2558715 bytes; restarted: 22 files, 2125880 bytes; staged: 22 files, 2125880 bytes; finished: 23 files, 2290742 bytes; stopped: 19 files, 1788159 bytes. Write calls of the daemon that carried a word of the cell: 25. Notes: [327 ms] the leased work shows 2 messages to the model fixture/deterministic / [5332 ms] the user's file behind the restart: {"history_summarizer":{"module_model":"fixture/deterministic"},"memory":{"enabled":true,"auto_capture":true,"auto_promote":true},"source_cap

### arm `ingestoff`, fault `none`, cell `ig0003` (commit e35d9790b, 2026-12-30T13:23:20.909Z)

| door | answer | ms to answer | write calls with the word (file: calls; first one against the send, against the answer) | at rest | killed | restarted | stopped |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `ib` kernel.artifact.ingest.begin of two pages, on a route that stays open (no word of its own) | {"state":{"kind":"invalid","reason":"adm | 1 | 0 | 0 | 0 | 0 | 0 |
| `ia` kernel.artifact.ingest.page 0 of that upload, which is not finished ahead of the kill | {"state":{"kind":"invalid","reason":"adm | 0 | 0 | 0 | 0 | 0 | 0 |
| `ic` kernel.artifact.ingest.page 1 of the same upload | {"state":{"kind":"invalid","reason":"adm | 1 | 0 | 0 | 0 | 0 | 0 |
| `kb` kernel.artifact.ingest.begin on a route that closes behind it (no word of its own) | {"state":{"kind":"invalid","reason":"adm | 3 | 0 | 0 | 0 | 0 | 0 |
| `kp` kernel.artifact.ingest.page 0 of that upload, on another route | {"state":{"kind":"invalid","reason":"adm | 3 | 0 | 0 | 0 | 0 | 0 |
| `if` kernel.artifact.ingest.finish of the upload that was paged ahead of the kill (no word of its own) | {"state":{"kind":"invalid","reason":"adm | 3 | 0 | 0 | 0 | 0 | 0 |
| `jb` kernel.artifact.ingest.begin of one page, on one route with its page and its finish (no word of its own) | {"state":{"kind":"invalid","reason":"adm | 1 | 0 | 0 | 0 | 0 | 0 |
| `jp` kernel.artifact.ingest.page 0 of the second upload | {"state":{"kind":"invalid","reason":"adm | 0 | 0 | 0 | 0 | 0 | 0 |
| `jf` kernel.artifact.ingest.finish of the second upload (no word of its own) | {"state":{"kind":"invalid","reason":"adm | 2 | 0 | 0 | 0 | 0 | 0 |

Searched: at-rest: 20 files, 2288975 bytes; killed: 22 files, 2290159 bytes; restarted: 22 files, 1853336 bytes; staged: 22 files, 1853336 bytes; finished: 22 files, 1853336 bytes; stopped: 18 files, 1779337 bytes. Write calls of the daemon that carried a word of the cell: 15. Notes: [3560 ms] the user's file behind the restart: {"history_summarizer":{"module_model":"fixture/deterministic"},"memory":{"enabled":false,"auto_capture":false,"auto_promote":true},"source_c

### arm `ingestoff`, fault `none`, cell `ig0004` (commit e35d9790b, 2026-12-30T13:23:20.909Z)

| door | answer | ms to answer | write calls with the word (file: calls; first one against the send, against the answer) | at rest | killed | restarted | stopped |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `ib` kernel.artifact.ingest.begin of two pages, on a route that stays open (no word of its own) | {"state":{"kind":"invalid","reason":"adm | 1 | 0 | 0 | 0 | 0 | 0 |
| `ia` kernel.artifact.ingest.page 0 of that upload, which is not finished ahead of the kill | {"state":{"kind":"invalid","reason":"adm | 0 | 0 | 0 | 0 | 0 | 0 |
| `ic` kernel.artifact.ingest.page 1 of the same upload | {"state":{"kind":"invalid","reason":"adm | 0 | 0 | 0 | 0 | 0 | 0 |
| `kb` kernel.artifact.ingest.begin on a route that closes behind it (no word of its own) | {"state":{"kind":"invalid","reason":"adm | 3 | 0 | 0 | 0 | 0 | 0 |
| `kp` kernel.artifact.ingest.page 0 of that upload, on another route | {"state":{"kind":"invalid","reason":"adm | 4 | 0 | 0 | 0 | 0 | 0 |
| `if` kernel.artifact.ingest.finish of the upload that was paged ahead of the kill (no word of its own) | {"state":{"kind":"invalid","reason":"adm | 3 | 0 | 0 | 0 | 0 | 0 |
| `jb` kernel.artifact.ingest.begin of one page, on one route with its page and its finish (no word of its own) | {"state":{"kind":"invalid","reason":"adm | 1 | 0 | 0 | 0 | 0 | 0 |
| `jp` kernel.artifact.ingest.page 0 of the second upload | {"state":{"kind":"invalid","reason":"adm | 1 | 0 | 0 | 0 | 0 | 0 |
| `jf` kernel.artifact.ingest.finish of the second upload (no word of its own) | {"state":{"kind":"invalid","reason":"adm | 1 | 0 | 0 | 0 | 0 | 0 |

Searched: at-rest: 20 files, 2288971 bytes; killed: 22 files, 2290155 bytes; restarted: 22 files, 1853332 bytes; staged: 22 files, 1853332 bytes; finished: 22 files, 1853332 bytes; stopped: 18 files, 1779337 bytes. Write calls of the daemon that carried a word of the cell: 15. Notes: [3524 ms] the user's file behind the restart: {"history_summarizer":{"module_model":"fixture/deterministic"},"memory":{"enabled":false,"auto_capture":false,"auto_promote":true},"source_c
