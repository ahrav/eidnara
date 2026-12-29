### daemon-restored-in-place

- off, start: running
- off, start on the copy: running
- off, stop: stopped
- off, stop behind the changes: stopped
- on, bind: bound, version 2, memory[find,read] host_records[find]
- on, reach: reached
- on, the client reports the end: true
- on, the old binding's first find: {"reply":"answer","reports":{"host_records":"unavailable","memory":"unavailable","proj":"unavailable","team":"unavailable"},"results":[]}
- on, the old gateway's exit: 1
- on, the store's history: the name of the day's Bind
- on, the tool mode's find: {"reports":[{"freshness":"current","outcome":"complete","source":"memory"}],"results":11}
- on, tries until settled: 1
- on, the first q1's reports: {"host_records":"complete/current","memory":"complete/current","proj":"complete/current","team":"denied"}

| records | the first Find behind the return | the kept pair read again, or the host's own reread | the tool mode's `memory_find` | the tool mode's `memory_read` of the kept pair |
| --- | --- | --- | --- | --- |
| 5 of the host's records, deleted | 5 absent | 5 deleted in the host's store | 5 not asked | 5 not asked |
| memory m01, erased | 1 present at the kept revision | 1 content | 1 present at the kept revision | 1 content |
| memory m02, retired | 1 present at the kept revision | 1 content | 1 present at the kept revision | 1 content |
| memory j01, its workspace's memory deleted | 1 present at the kept revision | 1 content | 1 not asked | 1 not asked |
| 5 of the host's records, corrected | 5 present at revision 2 | 5 changed (revision 2) | 5 not asked | 5 not asked |
| 5 memories, corrected | 5 present at the kept revision | 5 content | 5 present at the kept revision | 5 content |
| memory t01 of the grant taken back | 1 gap: denied | 1 denied | 1 not asked | 1 not asked |
| 4 memories that nothing touched | 4 present at the kept revision | 4 content | 4 present at the kept revision | 4 content |
| 5 of the host's records that nothing touched | 5 present at the kept revision | 5 same | 5 not asked | 5 not asked |

- kept selection, the memories' pairs read again: 12 content, 1 denied
- write `w-late`: first mem_5a2739d790c7d36353a512bcd1ec52f1@1, again mem_5a2739d790c7d36353a512bcd1ec52f1@1, stored here 1 and in the store the host left 0
- write `w-gone` into the deleted workspace, sent again: mem_4e84e9d81b217a0726c0ac9bca8f1a81@1
- write `w-lost`, first sent behind the delete: mem_02b839b8319fcbe6da2866d901e8c021@1, stored in the deleted workspace 2
- counts: {"corrected records in their old form with no mark":{"find":5,"held by the client":0,"read":5,"tool mode find":5,"tool mode read":5},"deleted records still answered":{"find":3,"held by the client":0,"read":3,"tool mode find":2,"tool mode read":2},"the Bind behind the return said that the store is not the one the host left":false,"whole answers over a gap":{"find":0,"read":0,"tool mode find":0,"tool mode read":0},"writes stored twice":0}

