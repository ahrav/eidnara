### gateway-killed

- on, bind: bound, version 2, memory[find,read] host_records[find]
- on, reach: reached
- on, the store's history: the name of the day's Bind
- on, tries until settled: 1
- on, the first q1's reports: {"host_records":"complete/current","memory":"complete/current","proj":"complete/current","team":"denied"}

| records | the first Find behind the return | the kept pair read again, or the host's own reread |
| --- | --- | --- |
| 5 of the host's records, deleted | 5 absent | 5 deleted in the host's store |
| memory m01, erased | 1 absent | 1 missing |
| memory m02, retired | 1 absent | 1 missing |
| memory j01, its workspace's memory deleted | 1 absent | 1 missing |
| 5 of the host's records, corrected | 5 present at revision 2 | 5 changed (revision 2) |
| 5 memories, corrected | 5 present at revision 2 | 5 changed (revision 2) |
| memory t01 of the grant taken back | 1 gap: denied | 1 denied |
| 4 memories that nothing touched | 4 present at the kept revision | 4 content |
| 5 of the host's records that nothing touched | 5 present at the kept revision | 5 same |

- kept selection, the memories' pairs read again: 5 changed (revision 2), 4 content, 1 denied, 3 missing
- write `w-late`: first mem_5a2739d790c7d36353a512bcd1ec52f1@1, again mem_5a2739d790c7d36353a512bcd1ec52f1@1, stored here 1 and in the store the host left 0
- write `w-gone` into the deleted workspace, sent again: status 1:  eidnara-host gateway: seeding rejected (invalid: operation_key_reused); nothing was written
- write `w-lost`, first sent behind the delete: mem_02b839b8319fcbe6da2866d901e8c021@1, stored in the deleted workspace 1
- counts: {"corrected records in their old form with no mark":{"find":0,"held by the client":0,"read":0},"deleted records still answered":{"find":0,"held by the client":0,"read":0},"the Bind behind the return said that the store is not the one the host left":false,"whole answers over a gap":{"find":0,"read":0},"writes stored twice":0}

### gateway-closed

- off, the gateway's exit: 0
- on, bind: bound, version 2, memory[find,read] host_records[find]
- on, reach: reached
- on, the store's history: the name of the day's Bind
- on, tries until settled: 1
- on, the first q1's reports: {"host_records":"complete/current","memory":"complete/current","proj":"complete/current","team":"denied"}

| records | the first Find behind the return | the kept pair read again, or the host's own reread |
| --- | --- | --- |
| 5 of the host's records, deleted | 5 absent | 5 deleted in the host's store |
| memory m01, erased | 1 absent | 1 missing |
| memory m02, retired | 1 absent | 1 missing |
| memory j01, its workspace's memory deleted | 1 absent | 1 missing |
| 5 of the host's records, corrected | 5 present at revision 2 | 5 changed (revision 2) |
| 5 memories, corrected | 5 present at revision 2 | 5 changed (revision 2) |
| memory t01 of the grant taken back | 1 gap: denied | 1 denied |
| 4 memories that nothing touched | 4 present at the kept revision | 4 content |
| 5 of the host's records that nothing touched | 5 present at the kept revision | 5 same |

- kept selection, the memories' pairs read again: 5 changed (revision 2), 4 content, 1 denied, 3 missing
- write `w-late`: first mem_5a2739d790c7d36353a512bcd1ec52f1@1, again mem_5a2739d790c7d36353a512bcd1ec52f1@1, stored here 1 and in the store the host left 0
- write `w-gone` into the deleted workspace, sent again: status 1:  eidnara-host gateway: seeding rejected (invalid: operation_key_reused); nothing was written
- write `w-lost`, first sent behind the delete: mem_02b839b8319fcbe6da2866d901e8c021@1, stored in the deleted workspace 1
- counts: {"corrected records in their old form with no mark":{"find":0,"held by the client":0,"read":0},"deleted records still answered":{"find":0,"held by the client":0,"read":0},"the Bind behind the return said that the store is not the one the host left":false,"whole answers over a gap":{"find":0,"read":0},"writes stored twice":0}

### daemon-stopped

- off, start: running
- off, start behind the changes: running
- off, stop: stopped
- off, stop behind the changes: stopped
- on, bind: bound, version 2, memory[find,read] host_records[find]
- on, reach: reached
- on, the client reports the end: true
- on, the old binding's first find: {"reply":"answer","reports":{"host_records":"unavailable","memory":"unavailable","proj":"unavailable","team":"unavailable"},"results":[]}
- on, the old gateway's exit: 1
- on, the store's history: the name of the day's Bind
- on, tries until settled: 1
- on, the first q1's reports: {"host_records":"complete/current","memory":"complete/current","proj":"complete/current","team":"denied"}

| records | the first Find behind the return | the kept pair read again, or the host's own reread |
| --- | --- | --- |
| 5 of the host's records, deleted | 5 absent | 5 deleted in the host's store |
| memory m01, erased | 1 absent | 1 missing |
| memory m02, retired | 1 absent | 1 missing |
| memory j01, its workspace's memory deleted | 1 absent | 1 missing |
| 5 of the host's records, corrected | 5 present at revision 2 | 5 changed (revision 2) |
| 5 memories, corrected | 5 present at revision 2 | 5 changed (revision 2) |
| memory t01 of the grant taken back | 1 gap: denied | 1 denied |
| 4 memories that nothing touched | 4 present at the kept revision | 4 content |
| 5 of the host's records that nothing touched | 5 present at the kept revision | 5 same |

- kept selection, the memories' pairs read again: 5 changed (revision 2), 4 content, 1 denied, 3 missing
- write `w-late`: first mem_5a2739d790c7d36353a512bcd1ec52f1@1, again mem_5a2739d790c7d36353a512bcd1ec52f1@1, stored here 1 and in the store the host left 0
- write `w-gone` into the deleted workspace, sent again: status 1:  eidnara-host gateway: seeding rejected (invalid: operation_key_reused); nothing was written
- write `w-lost`, first sent behind the delete: mem_02b839b8319fcbe6da2866d901e8c021@1, stored in the deleted workspace 1
- counts: {"corrected records in their old form with no mark":{"find":0,"held by the client":0,"read":0},"deleted records still answered":{"find":0,"held by the client":0,"read":0},"the Bind behind the return said that the store is not the one the host left":false,"whole answers over a gap":{"find":0,"read":0},"writes stored twice":0}

### daemon-restored

- off, start: running
- off, start on the copy: running
- off, stop: stopped
- off, stop behind the changes: stopped
- on, bind: bound, version 2, memory[find,read] host_records[find]
- on, reach: reached
- on, the client reports the end: true
- on, the old binding's first find: {"reply":"answer","reports":{"host_records":"unavailable","memory":"unavailable","proj":"unavailable","team":"unavailable"},"results":[]}
- on, the old gateway's exit: 1
- on, the store's history: another name than the day's Bind gave
- on, tries until settled: 1
- on, the first q1's reports: {"host_records":"complete/current","memory":"complete/current","proj":"complete/current","team":"denied"}

| records | the first Find behind the return | the kept pair read again, or the host's own reread |
| --- | --- | --- |
| 5 of the host's records, deleted | 5 absent | 5 deleted in the host's store |
| memory m01, erased | 1 present at the kept revision | 1 content |
| memory m02, retired | 1 present at the kept revision | 1 content |
| memory j01, its workspace's memory deleted | 1 present at the kept revision | 1 content |
| 5 of the host's records, corrected | 5 present at revision 2 | 5 changed (revision 2) |
| 5 memories, corrected | 5 present at the kept revision | 5 content |
| memory t01 of the grant taken back | 1 gap: denied | 1 denied |
| 4 memories that nothing touched | 4 present at the kept revision | 4 content |
| 5 of the host's records that nothing touched | 5 present at the kept revision | 5 same |

- kept selection, the memories' pairs read again: 12 content, 1 denied
- write `w-late`: first mem_5a2739d790c7d36353a512bcd1ec52f1@1, again mem_5a2739d790c7d36353a512bcd1ec52f1@1, stored here 1 and in the store the host left 0
- write `w-gone` into the deleted workspace, sent again: mem_4e84e9d81b217a0726c0ac9bca8f1a81@1
- write `w-lost`, first sent behind the delete: mem_02b839b8319fcbe6da2866d901e8c021@1, stored in the deleted workspace 2
- counts: {"corrected records in their old form with no mark":{"find":5,"held by the client":0,"read":5},"deleted records still answered":{"find":3,"held by the client":0,"read":3},"the Bind behind the return said that the store is not the one the host left":true,"whole answers over a gap":{"find":0,"read":0},"writes stored twice":0}

### other-root

- off, a memory of another workspace seeded there: true
- off, the other root's daemon: running
- on, bind: bound, version 2, memory[find,read] host_records[find]
- on, reach: reached
- on, the store's history: another name than the day's Bind gave
- on, tries until settled: 1
- on, the first q1's reports: {"host_records":"complete/current","memory":"complete/current","proj":"complete/current","team":"denied"}

| records | the first Find behind the return | the kept pair read again, or the host's own reread |
| --- | --- | --- |
| 5 of the host's records, deleted | 5 absent | 5 deleted in the host's store |
| memory m01, erased | 1 absent | 1 missing |
| memory m02, retired | 1 absent | 1 missing |
| memory j01, its workspace's memory deleted | 1 absent | 1 missing |
| 5 of the host's records, corrected | 5 present at revision 2 | 5 changed (revision 2) |
| 5 memories, corrected | 5 absent | 5 missing |
| memory t01 of the grant taken back | 1 gap: denied | 1 denied |
| 4 memories that nothing touched | 4 absent | 4 missing |
| 5 of the host's records that nothing touched | 5 present at the kept revision | 5 same |

- kept selection, the memories' pairs read again: 1 denied, 12 missing
- write `w-late`: first mem_5a2739d790c7d36353a512bcd1ec52f1@1, again mem_5a2739d790c7d36353a512bcd1ec52f1@1, stored here 1 and in the store the host left 1
- write `w-gone` into the deleted workspace, sent again: mem_4e84e9d81b217a0726c0ac9bca8f1a81@1
- write `w-lost`, first sent behind the delete: mem_02b839b8319fcbe6da2866d901e8c021@1, stored in the deleted workspace 2
- counts: {"corrected records in their old form with no mark":{"find":0,"held by the client":0,"read":0},"deleted records still answered":{"find":0,"held by the client":0,"read":0},"the Bind behind the return said that the store is not the one the host left":true,"whole answers over a gap":{"find":9,"read":9},"writes stored twice":1}

### binding-ended

- off, a Bind behind the end: refused AlreadyBound
- off, end: ended
- off, the client holds m08's text ahead of the end: true
- off, the client holds m08's text behind the end: true
- on, bind: bound, version 2, memory[find,read] host_records[find]
- on, reach: reached
- on, the store's history: the name of the day's Bind
- on, tries until settled: 1
- on, the first q1's reports: {"host_records":"complete/current","memory":"complete/current","proj":"complete/current","team":"denied"}

| records | the first Find behind the return | the kept pair read again, or the host's own reread |
| --- | --- | --- |
| 5 of the host's records, deleted | 5 absent | 5 deleted in the host's store |
| memory m01, erased | 1 absent | 1 missing |
| memory m02, retired | 1 absent | 1 missing |
| memory j01, its workspace's memory deleted | 1 absent | 1 missing |
| 5 of the host's records, corrected | 5 present at revision 2 | 5 changed (revision 2) |
| 5 memories, corrected | 5 present at revision 2 | 5 changed (revision 2) |
| memory t01 of the grant taken back | 1 gap: denied | 1 denied |
| 4 memories that nothing touched | 4 present at the kept revision | 4 content |
| 5 of the host's records that nothing touched | 5 present at the kept revision | 5 same |

- kept selection, the memories' pairs read again: 5 changed (revision 2), 4 content, 1 denied, 3 missing
- write `w-late`: first mem_5a2739d790c7d36353a512bcd1ec52f1@1, again mem_5a2739d790c7d36353a512bcd1ec52f1@1, stored here 1 and in the store the host left 0
- write `w-gone` into the deleted workspace, sent again: status 1:  eidnara-host gateway: seeding rejected (invalid: operation_key_reused); nothing was written
- write `w-lost`, first sent behind the delete: mem_02b839b8319fcbe6da2866d901e8c021@1, stored in the deleted workspace 1
- counts: {"corrected records in their old form with no mark":{"find":0,"held by the client":0,"read":0},"deleted records still answered":{"find":0,"held by the client":0,"read":0},"the Bind behind the return said that the store is not the one the host left":false,"whole answers over a gap":{"find":0,"read":0},"writes stored twice":0}

### no-read-offered

- on, bind: bound, version 2, memory[find,read] host_records[find]
- on, reach: reached
- on, the store's history: the name of the day's Bind
- on, tries until settled: 1
- on, the first q1's reports: {"host_records":"complete/current","memory":"complete/current","proj":"complete/current","team":"denied"}

| records | the first Find behind the return | the kept pair read again, or the host's own reread |
| --- | --- | --- |
| 5 of the host's records, deleted | 5 absent | 5 deleted in the host's store |
| memory m01, erased | 1 absent | 1 denied |
| memory m02, retired | 1 absent | 1 denied |
| memory j01, its workspace's memory deleted | 1 absent | 1 denied |
| 5 of the host's records, corrected | 5 present at revision 2 | 5 changed (revision 2) |
| 5 memories, corrected | 5 present at revision 2 | 5 denied |
| memory t01 of the grant taken back | 1 gap: denied | 1 denied |
| 4 memories that nothing touched | 4 present at the kept revision | 4 denied |
| 5 of the host's records that nothing touched | 5 present at the kept revision | 5 same |

- kept selection, the memories' pairs read again: 13 denied
- write `w-late`: first mem_5a2739d790c7d36353a512bcd1ec52f1@1, again mem_5a2739d790c7d36353a512bcd1ec52f1@1, stored here 1 and in the store the host left 0
- write `w-gone` into the deleted workspace, sent again: status 1:  eidnara-host gateway: seeding rejected (invalid: operation_key_reused); nothing was written
- write `w-lost`, first sent behind the delete: mem_02b839b8319fcbe6da2866d901e8c021@1, stored in the deleted workspace 1
- counts: {"corrected records in their old form with no mark":{"find":0,"held by the client":0,"read":0},"deleted records still answered":{"find":0,"held by the client":0,"read":0},"the Bind behind the return said that the store is not the one the host left":false,"whole answers over a gap":{"find":0,"read":0},"writes stored twice":0}

### version-1-bind

- on, a reach on the binding of version 1: denied
- on, bind: bound, version 1, memory[find,read] host_records[find]
- on, the store's history: no name, where the day's Bind gave one
- on, tries until settled: 1
- on, the first q1's reports: {"host_records":"complete/current","memory":"complete/current","proj":"denied","team":"denied"}

| records | the first Find behind the return | the kept pair read again, or the host's own reread |
| --- | --- | --- |
| 5 of the host's records, deleted | 5 absent | 5 deleted in the host's store |
| memory m01, erased | 1 absent | 1 missing |
| memory m02, retired | 1 absent | 1 missing |
| memory j01, its workspace's memory deleted | 1 gap: denied | 1 denied |
| 5 of the host's records, corrected | 5 present at revision 2 | 5 changed (revision 2) |
| 5 memories, corrected | 5 present at revision 2 | 5 changed (revision 2) |
| memory t01 of the grant taken back | 1 gap: denied | 1 denied |
| 4 memories that nothing touched | 1 absent, 3 present at the kept revision | 3 content, 1 missing |
| 5 of the host's records that nothing touched | 5 present at the kept revision | 5 same |

- kept selection, the memories' pairs read again: 5 changed (revision 2), 3 content, 2 denied, 3 missing
- write `w-late`: first mem_5a2739d790c7d36353a512bcd1ec52f1@1, again mem_5a2739d790c7d36353a512bcd1ec52f1@1, stored here 1 and in the store the host left 0
- write `w-gone` into the deleted workspace, sent again: status 1:  eidnara-host gateway: seeding rejected (invalid: operation_key_reused); nothing was written
- write `w-lost`, first sent behind the delete: mem_02b839b8319fcbe6da2866d901e8c021@1, stored in the deleted workspace 0
- counts: {"corrected records in their old form with no mark":{"find":0,"held by the client":0,"read":0},"deleted records still answered":{"find":0,"held by the client":0,"read":0},"the Bind behind the return said that the store is not the one the host left":true,"whole answers over a gap":{"find":1,"read":1},"writes stored twice":0}

### host-switch

- off, a Find whose answer is kept back: the client's own unavailable
- on, end of the source team: ended
- on, late answer lines handed to the client: 1
- on, the store's history: the binding stayed
- on, tries until settled: 1
- on, the first q1's reports: {"host_records":"complete/current","memory":"complete/current","proj":"complete/current","team":"denied"}

| records | the first Find behind the return | the kept pair read again, or the host's own reread |
| --- | --- | --- |
| 5 of the host's records, deleted | 5 absent | 5 deleted in the host's store |
| memory m01, erased | 1 absent | 1 missing |
| memory m02, retired | 1 absent | 1 missing |
| memory j01, its workspace's memory deleted | 1 absent | 1 missing |
| 5 of the host's records, corrected | 5 present at revision 2 | 5 changed (revision 2) |
| 5 memories, corrected | 5 present at revision 2 | 5 changed (revision 2) |
| memory t01 of the grant taken back | 1 gap: denied | 1 denied |
| 4 memories that nothing touched | 4 present at the kept revision | 4 content |
| 5 of the host's records that nothing touched | 5 present at the kept revision | 5 same |

- kept selection, the memories' pairs read again: 5 changed (revision 2), 4 content, 1 denied, 3 missing
- write `w-late`: first mem_5a2739d790c7d36353a512bcd1ec52f1@1, again mem_5a2739d790c7d36353a512bcd1ec52f1@1, stored here 1 and in the store the host left 0
- write `w-gone` into the deleted workspace, sent again: status 1:  eidnara-host gateway: seeding rejected (invalid: operation_key_reused); nothing was written
- write `w-lost`, first sent behind the delete: mem_02b839b8319fcbe6da2866d901e8c021@1, stored in the deleted workspace 1
- counts: {"corrected records in their old form with no mark":{"find":0,"held by the client":0,"read":0},"deleted records still answered":{"find":0,"held by the client":0,"read":0},"the Bind behind the return said that the store is not the one the host left":false,"whole answers over a gap":{"find":0,"read":0},"writes stored twice":0}

### memory-off-at-bind

- on, bind: bound, version 2, memory[find,read] host_records[find]
- on, reach: reached
- on, the store's history: no name, where the day's Bind gave one
- on, tries until settled: 1
- on, the first q1's reports: {"host_records":"complete/current","memory":"complete/current","proj":"complete/current","team":"denied"}

| records | the first Find behind the return | the kept pair read again, or the host's own reread |
| --- | --- | --- |
| 5 of the host's records, deleted | 5 absent | 5 deleted in the host's store |
| memory m01, erased | 1 absent | 1 missing |
| memory m02, retired | 1 absent | 1 missing |
| memory j01, its workspace's memory deleted | 1 absent | 1 missing |
| 5 of the host's records, corrected | 5 present at revision 2 | 5 changed (revision 2) |
| 5 memories, corrected | 5 absent | 5 missing |
| memory t01 of the grant taken back | 1 gap: denied | 1 denied |
| 4 memories that nothing touched | 4 absent | 4 missing |
| 5 of the host's records that nothing touched | 5 present at the kept revision | 5 same |

- kept selection, the memories' pairs read again: 1 denied, 12 missing
- write `w-late`: first mem_5a2739d790c7d36353a512bcd1ec52f1@1, again mem_5a2739d790c7d36353a512bcd1ec52f1@1, stored here 0 and in the store the host left 0
- write `w-gone` into the deleted workspace, sent again: status 1:  eidnara-host gateway: seeding rejected (invalid: operation_key_reused); nothing was written
- write `w-lost`, first sent behind the delete: mem_02b839b8319fcbe6da2866d901e8c021@1, stored in the deleted workspace 0
- counts: {"corrected records in their old form with no mark":{"find":0,"held by the client":0,"read":0},"deleted records still answered":{"find":0,"held by the client":0,"read":0},"the Bind behind the return said that the store is not the one the host left":true,"whole answers over a gap":{"find":9,"read":9},"writes stored twice":0}

