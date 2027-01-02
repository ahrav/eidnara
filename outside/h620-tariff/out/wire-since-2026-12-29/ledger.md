### L027 T | 2. Profile, actors, and trust boundary | T@4c5694178b
- lost:  | gained: 
- ... request, route-gone, internal health, {+project-list,+} and shutdown callbacks and ...

### L429 C+ | 7.2 `route.open` | C+@0efa80edca
- lost:  | gained: `kernel.project.show` `memory` 7.19
- An `erase_project` includes such a [-record-] {+record, and `kernel.project.show` counts it where it is a live decision of the domain `memory`,+} even on a route ... another principal or none [-(Section 7.17).-] {+(Sections 7.17 and 7.19).+}

### L467 C- | 7.2 `route.open` | C-@74b2e19ffc C+@75be92c08c
- lost: `session_unresolved` `this session is not open on this route; start a new session.` one | gained: `session.delete` 7.9 except not
- [-Bound sessions retain their proven direct path, and a session with transform lineage under another root is refused on this one with `session_unresolved` and the message `this session is not open on this route; start a new session.`-] The Context methods `session.delete`, ... changes nothing of the [-session.-] {+session, except that a `session.delete` refused in the memory store's delete does not undo the steps it has already taken (Section 7.9).+}

### L470 C+ | 7.2 `route.open` | C+@e5bbd38335
- lost: no | gained: 7.9 all any every
- ... the session has no [-stored identity and no-] history [-segment,-] {+segment and every stored message identity, if any, records that the daemon withheld some or all of that message under the transient tool rule of Section 7.9,+} by the ids alone ...

### L472 C2 | 7.2 `route.open` | C2@80417dae2d
- lost: not | gained: only only
- `transform.boundary` [-is not refused by-] {+asks only the principal's part of+} this [-rule.-] {+rule, and only on a route that names a principal.+}

### L473 C+ | 7.2 `route.open` | C+@5949291285
- lost:  | gained: `session_unresolved`
- ... formed (Section 7.10.3) is [-also refused so,-] {+answered the same `session_unresolved` refusal,+} and copies nothing, where ... on the route's own, {+or is refused to the route's principal as above,+} whatever the window shows.

### L474 C2 | 7.2 `route.open` | C2@5949291285
- lost:  | gained: no
- ... if the pass later [-fails.-] {+fails; the copy counts as an accepted transform of no principal.+}

### L475 C+ | 7.2 `route.open` | C+@75be92c08c C2@21055758b1 C2@19d5f0b1c2
- lost: every | gained: `store_write_failed` any each except first first
- ... this refusal fails, or {+if the daemon runs out of attempts because+} deletions of sessions [-overtake every attempt at-] {+keep overtaking+} a durable lineage [-lookup,-] {+lookup or first accepted transforms of a principal, first lineage of a root or other descents that write, each on any session, keep overtaking a descent,+} it answers `store_unavailable`, not [-`session_unresolved`.-] {+`session_unresolved`, except that a failed read inside the memory store's delete of the session answers `store_write_failed`.+}

### L476 C2 | 7.2 `route.open` | C2@5949291285
- lost:  | gained: nothing
- ... these name no other [-root.-] {+root and hold nothing that refuses the session to the route's principal as above.+}

### L477 C2 | 7.2 `route.open` | C2@74b2e19ffc
- lost:  | gained: any one
- ... state for the session, [-or-] a live transform route bound for [-it;-] {+it, or+} a {+root that the daemon holds as the one whose route made the session's stored state ahead of any pass; a+} session is proven on ...

### L478 C2 | 7.2 `route.open` | C2@74b2e19ffc
- lost: not | gained: 
- ... transform lineage at all [-(a session that has not yet sent an accepted transform)-] is the conversation directly: ...

### L484 T | 7.3 `catalog.list` | T@4c5694178b
- lost:  | gained: 
- [-{"op":"catalog.list","generation":1,"modules":[],"host_ops":["route.open","catalog.list","host.shutdown","host.status"]}-] {+{"op":"catalog.list","generation":1,"modules":[],"host_ops":["route.open","catalog.list","host.shutdown","host.status","host.projects"]}+}

### L493 C+ | 7.3 `catalog.list` | C+@4c5694178b
- lost:  | gained: `host.projects`
- | `host_ops` | `route.open`, `catalog.list`, `host.shutdown`, [-`host.status`-] {+`host.status`, `host.projects`+}

### L499 C+ | 7.4 Operation classification | C+@4c5694178b
- lost:  | gained: `host.projects` 7.24
- `route.open`, `catalog.list`, `host.shutdown` (Section 7.6), [-and-] `host.status` (Section [-7.6)-] {+7.6), and `host.projects` (Section 7.24)+} are the only required channel-0 operations.

### L532 T | 7.5.1 Validation, bounds, and error codes | T@791526e891
- lost:  | gained: 
- ... route disappears, or shutdown [-starts-] {+signals its queued work+} before it obtains the CPU permit.

### L712 C+ | 7.6 `host.status` and `host.shutdown` | C+@eb59580494
- lost:  | gained: three
- ... in one closed state, [-or-] a byte [-total.-] {+total, or, for the three counters of the session review, a count of events that is process-local and starts at zero when the daemon starts.+}

### L716 C2 | 7.6 `host.status` and `host.shutdown` | C2@eb59580494
- lost:  | gained: without
- ... the worker's latest pass [-found-] {+listed+} a project [-to review-] under the user tier's [-`memory_reviewer.enabled`;-] {+`memory_reviewer.enabled` without a latched rejection, even if the project turns the review off;+} `unknown` before its first ...

### L743 C2 | 7.6 `host.status` and `host.shutdown` | C2@e5bbd38335
- lost:  | gained: one
- ... because the result was {+transient, or because the message holds a+} transient {+answer or what is withheld with one (below)+}

### L744 T | 7.6 `host.status` and `host.shutdown` | T@e5bbd38335
- lost:  | gained: 
- ... because the result was {+transient, or its call stood in a+} transient {+answer+}

### L749 C- | 7.6 `host.status` and `host.shutdown` | C-@b7559b9d2f
- lost: `documents_retired` | gained: first
- | `documents_unchanged`, [-`documents_retired`,-] `documents_missing`, `documents_not_regular`, `documents_oversize`, `documents_not_utf8`, ... against the live revision; [-retired after a verified removal;-] missing with no live [-revision;-] {+revision of this capture under the current repository identity;+} skipped as not a ... or unreadable; and reads {+dropped by+} a refusal, a deadline, [-or-] a failed [-commit dropped-] {+repository identity derivation, a failed Kernel read or commit, a deferred publication, the end of their handoff or job before it came to them, or a later composition of the project whose list was applied first+}

### L756 C2 | 7.6 `host.status` and `host.shutdown` | C2@eb59580494
- lost: each | gained: 
- ... false) or `memory_reviewer.enabled` is [-on; the daemon ignores a project-tier value with a warning, and each plugin strips it from the project tier before merging.-] {+on.+}

### L772 C+ | 7.6 `host.status` and `host.shutdown` | C+@5afb150cae
- lost:  | gained: 7.20 not
- ... bounded background pass over [-each bound project's-] {+the+} live memory [-decisions,-] {+decisions of each bound project that is not archived (Section 7.20),+} which runs only while ...

### L800 C2 | 7.6 `host.status` and `host.shutdown` | C2@3e3647d13c
- lost:  | gained: can
- [-The next-] {+A later+} session of that queue [-sends-] {+can send+} them, under the credentials that it has.

### L807 T | 7.6 `host.status` and `host.shutdown` | T@77c83f082c
- lost:  | gained: 
- `session.status` can also carry `model_usage`, [-the daemon's observed,-] {+counts of+} settled model [-runs.-] {+runs that the daemon observed or that a harness reported to it under a capture lease.+}

### L809 C2 | 7.6 `host.status` and `host.shutdown` | C2@f5a9b2ba07
- lost: only | gained: alone each one
- `session` has [-only a-] `summary` [-row-] {+rows alone,+} for the route's bound project, harness and [-session.-] {+session: one for each model that a counted run asked.+}

### L810 C+ | 7.6 `host.status` and `host.shutdown` | C+@77c83f082c
- lost:  | gained: `extraction`
- `project` can have [-`sorting` and-] {+`sorting`,+} `review` {+and `extraction`+} rows for its bound project, one per kind.

### L812 T | 7.6 `host.status` and `host.shutdown` | T@77c83f082c
- lost:  | gained: 
- No [-observed-] {+counted+} call means no row, not a zero measurement.

### L819 C- | 7.6 `host.status` and `host.shutdown` | C-@75be92c08c
- lost: 4096 once only | gained: `summary` 7.9 any each every
- A [-deleted-] {+deletion of a+} session [-ID is counted again only once-] {+drops its `summary` count under every harness in each project that+} the [-daemon has restarted or has seen 4,096 further deletions.-] {+deletion was for (Section 7.9), and leaves the count of the same session ID under any other project as it is.+}

### L820 T | 7.6 `host.status` and `host.shutdown` | T@77c83f082c
- lost:  | gained: 
- A [-run-] {+daemon-run call+} that could not reach ...

### L821 C+ | 7.6 `host.status` and `host.shutdown` | C+@f5a9b2ba07
- lost:  | gained: `summary` eight
- ... session and 64 project [-accounts,-] {+accounts+} and {+to eight named `summary` rows in a session account, and+} are not billing records.

### L839 C2 | 7.6 `host.status` and `host.shutdown` | C2@77c83f082c
- lost: only | gained: 
- [-Only daemon-run-] {+Daemon-run+} summary, sorting and hosted review are counted.

### L840 T | 7.6 `host.status` and `host.shutdown` | T@77c83f082c
- lost:  | gained: 
- ... owner's recorded approval and {+the other+} harness-run calls, including [-capture,-] typed classification and `/eidnara-aug`, are excluded.

### L845 C+ | 7.6 `host.status` and `host.shutdown` | C+@5afb150cae
- lost:  | gained: 7.20
- ... when the route was [-bound.-] {+bound, or the route's project is archived (Section 7.20).+}

### L846 T | 7.6 `host.status` and `host.shutdown` | T@5afb150cae
- lost:  | gained: 
- [-It-] {+Otherwise it+} is `"on"` where the ...

### L849 C+ | 7.6 `host.status` and `host.shutdown` | C+@0674f79024
- lost: nothing | gained: `"looks": true` `"refused"` only
- A request without [-that member-] {+`"looks": true`+} brings no look {+at the user's file+} and no [-write:-] {+write of+} its [-answer goes by-] {+word: of+} the {+file it reports only the+} last no, and [-says nothing of a yes.-] {+`"refused"` comes from the store.+}

### L851 C- | 7.6 `host.status` and `host.shutdown` | C+@8bd2fd9e83 C+@0674f79024 C-@7f07b722b1
- lost: `"off"` one unless | gained: 
- ... word withholds (Section 13.7), [-for one that the daemon knows as deleted, unless the member says `"off"` of it,-] and where the store ...

### L852 C+ | 7.6 `host.status` and `host.shutdown` | C2@29f952fce4 C+@0674f79024
- lost:  | gained: `"refused"` may nothing
- ... hand in what is [-said, as in a subagent's session,-] {+said+} says nothing of [-`"on"` and `"unanswered"`.-] {+`"on"`, `"unanswered"` or `"refused"`; in a session of the user's own it may say instead that it takes nothing now.+}

### L856 C+ | 7.6 `host.status` and `host.shutdown` | C+@ab3785125e
- lost:  | gained: `compaction.edits` `compaction.enabled` `false` `true` no
- ... authority is the harness's [-own.-] {+own, and on a route that was bound with `compaction.edits` at `true` and with no summarizer model in effect or `compaction.enabled` at `false`.+}

### L880 C+ | 7.6 `host.status` and `host.shutdown` | C+@ab3785125e
- lost:  | gained: `model_failures`
- ... is the harness's own, {+on a route for which `model_failures` is absent by its configuration,+} and behind a restart of the daemon.

### L912 C2 | 7.6 `host.status` and `host.shutdown` | C2@f88a5d2a11
- lost:  | gained: each once
- | `ended` | unsigned integer | pending sources [-deleted with-] {+that a deletion of+} their session {+abandoned or deleted+} since the daemon opened its [-store-] {+store; each counts once+}

### L961 C+ | 7.6 `host.status` and `host.shutdown` | C+@4c5694178b
- lost:  | gained: `host.projects`
- ... and stream items, the [-`route.open` and-] {+`route.open`,+} `catalog.list` {+and `host.projects`+} responses, and a `host.status` ...

### L1017 C- | 7.7 Mandatory payload-pool setup | C-@4c5694178b
- lost: four | gained: `host.projects` five
- A host advertises exactly [-four-] {+five+} channel-0 operations in `host_ops`: `route.open`, `catalog.list`, `host.shutdown`, {+`host.status`,+} and [-`host.status`.-] {+`host.projects`.+}

### L1067 C+ | 7.8 Context application protocol | C+@5afb150cae
- lost:  | gained: 7.20
- ... nothing of the memory [-switch.-] {+switch, but where the project is archived (Section 7.20) it answers the same terminal, behind the Kernel's state and the parse of the body.+}

### L1091 T | 7.8 Context application protocol | T@5afb150cae
- lost:  | gained: 
- [-Acceptance-] {+After the route's state is answered and the body is decoded, acceptance is disabled on an archived project as above, and otherwise+} has its own gate.

### L1190 C+ | 7.9 Native automatic memory capture | C+@fc15120e6d
- lost:  | gained: `offer`
- ... said, by its harness, {+or, for a part that the portable contract's gateway hands in, when the line of its `offer` arrived,+} in milliseconds: an integer ...

### L1203 C2 | 7.9 Native automatic memory capture | C+@54f4fc7b65 C-@7f07b722b1
- lost: only | gained: once
- It decides [-only-] {+which messages a deletion of the session passes over, as set out below, as well as which are passed over+} behind a time that the user had capture [-off and-] {+off,+} behind a change of ... on the way to [-it-] {+it, and in a project restored from an archive once the time of its last restore is known+} (below).

### L1223 C2 | 7.9 Native automatic memory capture | C2@f5f554ed33
- lost:  | gained: none nothing
- ... an interface, the event's [-text-] {+text,+} or, {+where the event's line names a prompt template or a skill that Pi lists, the words behind the name, and nothing where there are none, or,+} for `/eidnara-aug`'s send, the prompt given to the [-command;-] {+command instead;+} or nothing), else the ...

### L1224 C2 | 7.9 Native automatic memory capture | C2@f5f554ed33
- lost:  | gained: no not nothing
- The OpenCode plugin offers for a user message {+whose record names a command that it knows+} the [-line-] {+words+} the user typed [-for a command,-] {+behind the command's name,+} in place of the command's [-body;-] {+body, and no text of+} the {+message's own where no word stands behind the name; a+} message [-of-] {+whose record names+} a command that [-OpenCode runs in a child session holds no text.-] {+it does not know offers nothing.+}

### L1225 T | 7.9 Native automatic memory capture | T@f5f554ed33
- lost:  | gained: 
- ... with a slash into [-that-] {+the command's+} line and writes each ...

### L1227 C- | 7.9 Native automatic memory capture | C-@f5f554ed33
- lost: `/eidnara-aug <words>` none | gained: 
- [-The-] {+Where the editor cut shortens the+} prompt that `/eidnara-aug` [-sends is offered as `/eidnara-aug <words>`, cut in-] {+sends,+} the [-same way, where it holds such an attachment,-] {+OpenCode plugin records the shortened command line+} and [-as-] {+reads+} it [-stands where-] {+by the same command rule; otherwise+} it [-holds none.-] {+reads the sent prompt as ordinary message text.+}

### L1238 C- | 7.9 Native automatic memory capture | C-@f5f554ed33
- lost: `/<name> <arguments>` | gained: 
- Where the user typed [-arguments,-] {+arguments+} and no text part [-that another plugin added carries-] {+took+} the [-line as that of a stored message,-] {+command's mark,+} the OpenCode plugin offers the [-line, `/<name> <arguments>`,-] {+words typed behind the command's name,+} once, as the command ...

### L1240 T | 7.9 Native automatic memory capture | T@f5f554ed33
- lost:  | gained: 
- That is the entry's `id` where the [-line-] {+offered text+} is at most 16 KiB; [-a-] longer [-line-] {+text+} goes as fragments under ...

### L1243 T | 7.9 Native automatic memory capture | T@f5f554ed33
- lost:  | gained: 
- ... for a second try: [-a line-] {+words+} offered so [-is-] {+are+} an exception to the ...

### L1244 C- | 7.9 Native automatic memory capture | C-@f5f554ed33
- lost: 65536 | gained: can
- [-A line above 65,536 bytes takes-] {+The offer can take+} more than one request, ...

### L1245 C+ | 7.9 Native automatic memory capture | C2@f5f554ed33 C+@78ac72c283
- lost: nothing | gained: `project_mismatch` all can none not
- A request adds [-nothing-] {+none of the command's text+} where {+it is not sent, where+} the daemon answers `disabled`, or {+where it answers+} `queue_full` or `project_mismatch` with an empty [-`accepted`, and-] {+`accepted`; behind a `project_mismatch` a part can be queued all the same+} where the [-session is deleted, or-] {+cause of+} the [-plugin closes or its process ends, before it is sent.-] {+refusal ends within the request.+}

### L1246 C2 | 7.9 Native automatic memory capture | C2@f5f554ed33
- lost: each | gained: none
- The [-line is-] {+words are+} lost where [-that holds for each-] {+none+} of [-its requests.-] {+their requests added anything.+}

### L1247 C2 | 7.9 Native automatic memory capture | C2@f5f554ed33
- lost:  | gained: may
- Where no answer [-comes,-] {+comes for a request that may have been sent,+} on `store_failed`, where a ... a fragment in `accepted`, [-and-] {+or+} where the daemon accepted an earlier [-request of the line,-] {+request,+} the daemon can hold all or part of [-it.-] {+the words.+}

### L1269 C+ | 7.9 Native automatic memory capture | C+@8bd2fd9e83 C-@7f07b722b1
- lost: nothing nothing | gained: `memory.capture` every no
- [-An `accepted` whose `jobs` is empty answers a request-] {+Where the deletion passes over every message+} of a [-deleted session,-] {+`memory.capture` request (below), the answer is `accepted` with an empty `jobs`: no message is stored or is to be offered again,+} also when the request ... daemon before the deletion [-ended: nothing is stored, and nothing is to be offered again.-] {+ended but waited behind it.+}

### L1270 C- | 7.9 Native automatic memory capture | C2@8bd2fd9e83 C-@75be92c08c
- lost: 4096 4096 | gained: each each every
- [-The daemon keeps the ids of-] {+A deletion is for+} the [-last 4,096 deleted sessions-] {+route's project+} and [-forgets them-] {+each project whose pending sources it abandons or deletes;+} when it [-stops, so a session that comes back under its old id, as-] {+selects from every queue+} by [-an import,-] {+the rule above, it+} is [-captured again after-] {+also for each project on which it finds stored transform lineage of+} the [-daemon restarts or behind 4,096 later deletions.-] {+session.+}

### L1271 C2 | 7.9 Native automatic memory capture | C2@7f07b722b1
- lost: one | gained: 
- The [-id is added once-] {+store writes+} the [-memory store's-] {+marks in its+} delete of the [-session-] {+session, the daemon adds the id to the ids it remembers once that delete+} has committed, and `ok` waits for [-one step more,-] the truncation of the memory store's write-ahead log.

### L1272 C2 | 7.9 Native automatic memory capture | C2@f88a5d2a11 C2@8bd2fd9e83 C2@7f07b722b1
- lost: no none not one | gained: neither nor
- A deletion that fails [-ahead of that delete,-] {+before+} or in [-it, adds no id and takes none out, and-] the {+memory store's delete of the+} session [-is captured, or is not, as it was before-] {+changes neither+} the [-call; one that fails in that delete has already retired-] {+marks nor+} the [-session's-] {+ids the daemon remembers, but pending+} sources [-in-] {+that+} the [-Kernel.-] {+deletion has already abandoned stay abandoned.+}

### L1273 C- | 7.9 Native automatic memory capture | T@8bd2fd9e83 C-@7f07b722b1
- lost: `memory.capture` nothing | gained: not
- ... delete has retired those [-sources-] {+sources, written the marks+} and [-has-] added the id: [-a `memory.capture` request-] {+the messages+} of the session [-stores nothing,-] {+are passed over, or are not,+} as behind a deletion that answered `ok`.

### L1274 T | 7.9 Native automatic memory capture | T@f88a5d2a11
- lost:  | gained: 
- `store_write_failed` answers a {+write that was to abandon the pending sources and failed, a+} delete that failed and ...

### L1275 C- | 7.9 Native automatic memory capture | C-@7f07b722b1
- lost: two may no one one | gained: `store_unavailable` `store_write_failed` cannot
- A caller that holds [-one-] {+`store_write_failed` or `store_unavailable` cannot tell whether this deletion now keeps a message out+} of [-the two takes the session as one that may be captured no longer;-] {+capture;+} a later `session.delete` [-of the session-] that [-passes the delete runs-] {+reaches+} the truncation {+tries it+} again, and one that answers `ok` has {+written the marks and+} added the [-id.-] {+id for its own deletion.+}

### L1276 T | 7.9 Native automatic memory capture | T@7f07b722b1
- lost:  | gained: 
- `memory.capture` asks for these {+marks and+} ids, and so does ...

### L1277 C2 | 7.9 Native automatic memory capture | C2@78ac72c283
- lost:  | gained: first
- `queue_full`, `project_mismatch`, and `store_failed` include `accepted`, the [-identities queued-] {+job ids acknowledged+} before [-refusal;-] {+the first refusal or failure;+} on `store_failed` an empty ...

### L1278 C2 | 7.9 Native automatic memory capture | C2@8bd2fd9e83
- lost:  | gained: no
- A conversation previously captured under a different project, {+where the store holds transform lineage of the session on that other project+} or {+holds no transform lineage row for the session, or captured+} under {+this project and+} another principal or none, ... deletes them (below) or {+a deletion of+} their session [-is deleted.-] {+takes them.+}

### L1279 T | 7.9 Native automatic memory capture | T@f5f554ed33
- lost:  | gained: 
- ... for retry, but for [-a command's line that-] the OpenCode [-plugin offers-] {+plugin's offer for a subtask command+} under an id of its own making (above).

### L1295 C+ | 7.9 Native automatic memory capture | C+@8bd2fd9e83 C2@7f07b722b1
- lost:  | gained: `jobs` nor not one
- A message offered again [-while-] {+in the queue that retains+} its identity is [-retained is-] named in `jobs` and ... when its text was [-dropped.-] {+dropped; but `jobs` does not name a message that a deletion of its session keeps out of capture (above), also where that deletion left the identity, nor one that the look at the user's file passes over (below).+}

### L1296 C2 | 7.9 Native automatic memory capture | C2@8bd2fd9e83 T@7f07b722b1
- lost:  | gained: can not
- ... kept reading before it, [-and a-] {+after which the+} message [-is-] {+can be+} queued [-anew when it is offered after that;-] {+anew, but not where+} a {+deletion of its session keeps the message out of capture (above); a+} prune that can expire nothing deletes none.

### L1308 T | 7.9 Native automatic memory capture | T@f33db02f65
- lost:  | gained: 
- ... stage is one or [-two failures,-] {+two,+} the first source alone is issued.

### L1326 C+ | 7.9 Native automatic memory capture | C+@8bd2fd9e83 C+@2ab6b5c7cc
- lost:  | gained: `all` `at_ms` `erase_project` 7.17 7.20 can first
- ... without a frozen plan [-expires-] {+can expire+} as above, and one ... until such a route [-opens or-] {+opens, a deletion of+} its session [-is deleted.-] {+takes it (above), a drop with `all` takes it (below), an `erase_project` of its project abandons it (Section 7.17), or a restore of its project abandons it because it was first queued at or after the archive's `at_ms` (Section 7.20).+}

### L1347 C+ | 7.9 Native automatic memory capture | C+@f33db02f65
- lost:  | gained: two one
- ... source (that source alone [-after a failure)-] {+at one or two)+} or, once each is ...

### L1355 T | 7.9 Native automatic memory capture | T@75be92c08c
- lost:  | gained: 
- [-Deleting a session-] {+Once the memory-store delete commits, the daemon+} releases the {+session's held+} readings [-of its sources at once.-] {+in the projects that deletion was for.+}

### L1368 C+ | 7.9 Native automatic memory capture | C+@f33db02f65
- lost: without without | gained: `lead` two
- ... their failure lines and, [-on a source extracted without reference memories,-] {+at the failure stage of two,+} their copies among the {+reference memories and the+} withheld rows (all [-below) without them.-] {+below), but at that stage the daemon judges a repeat with the standing, `lead` and class that a matching read statement would give it.+}

### L1369 C2 | 7.9 Native automatic memory capture | C2@774783badd
- lost: each | gained: 
- [-Then, for each statement-] {+For the remaining statements,+} in the order [-above,-] {+above and subject to+} the {+change reading below, the+} first of three rules that applies decides.

### L1391 C2 | 7.9 Native automatic memory capture | C2@774783badd
- lost:  | gained: no
- A change that {+still+} names a [-memory-] {+memory, or+} is {+kept under the rule for a later statement (below), is+} settled among the extractor's memories of its [-source, and-] {+source;+} a change [-whose links were released-] {+with no remaining link otherwise+} joins as a read statement does (above).

### L1394 T | 7.9 Native automatic memory capture | T@774783badd
- lost:  | gained: 
- With the change reading on, {+when+} a change [-that shares its category-] and [-quotation with-] a proposal of the extractor [-freezes with it-] {+freeze+} as one memory {+of the same category and quotation+} (below), [-which-] {+that memory+} keeps the change's judgement and [-link beside-] the [-extractor's.-] {+links that survive settlement.+}

### L1420 C+ | 7.9 Native automatic memory capture | C+@75be92c08c
- lost:  | gained: 7.9
- ... restart of the daemon [-or the-] {+drops what waits, as does a+} deletion of the session [-drops what waits.-] {+for the projects that it was for (Section 7.9).+}

### L1424 T | 7.9 Native automatic memory capture | T@bdb3ad08b4
- lost:  | gained: 
- The run belongs to the daemon: [-it-] {+the call at work+} goes on after the ...

### L1447 T | 7.9 Native automatic memory capture | T@bdb3ad08b4
- lost:  | gained: 
- ... counted as a deletion, {+a route of the project is open,+} and unjudged memories remain, ...

### L1455 C2 | 7.9 Native automatic memory capture | C2@bdb3ad08b4
- lost:  | gained: no
- ... of the project's memories, [-and-] at a part whose session's deletion did not [-count.-] {+count, and at a project with no open route.+}

### L1480 T | 7.9 Native automatic memory capture | T@77c83f082c
- lost:  | gained: 
- Both forms carry `lease` and the common [-envelope:-] {+envelope.+}

### L1496 C+ | 7.9 Native automatic memory capture | C+@fc15120e6d
- lost:  | gained: `unavailable` 8.2
- Other submission states include `stale`, `pending`, `disabled`, [-and `store_failed`;-] {+`store_failed`, and, on an observational route (Section 8.2), `unavailable`;+} mismatched models and malformed envelopes are errors.

### L1523 C2 | 7.9 Native automatic memory capture | C2@774783badd
- lost:  | gained: one
- A proposal that names `replaces`, `also_replaces`, or `contests`, [-and-] one whose replacement the ... released as a contest, {+and one already kept under the rule for a later statement (below),+} is stored as proposed ...

### L1557 T | 7.9 Native automatic memory capture | T@774783badd
- lost:  | gained: 
- A quotation [-that capture approves-] {+eligible for approval+} as the user's [-own-] statement {+or kept under the rule for a later statement (below)+} keeps its exact text ...

### L1561 C+ | 7.9 Native automatic memory capture | C+@f33db02f65
- lost: without | gained: two
- ... same target, when the {+duplicate+} rule for [-a source extracted without reference memories-] {+the failure stage of two+} (below) names one, or ...

### L1566 C+ | 7.9 Native automatic memory capture | C+@f33db02f65
- lost: none none one one | gained: two alone
- ... on `auto_inject` (below) is [-applied, and quotations joined into one statement carry-] {+applied;+} the {+final copy lookup at the failure stage of two alone reads the+} class {+behind+} that [-holds longest among them, or none when one of them carries none (below).-] {+rule.+}

### L1614 T | 7.9 Native automatic memory capture | T@efdde66b39
- lost:  | gained: 
- ... result: the search tool [-cuts-] {+holds+} each field described here [-at-] {+to+} 1,024 bytes without splitting ...

### L1621 T | 7.9 Native automatic memory capture | T@34f2822152
- lost:  | gained: 
- The memory {+of a pasted block+} carries `decision_kind` `PASTED_TEXT`, a ...

### L1632 T | 7.9 Native automatic memory capture | T@34f2822152
- lost:  | gained: 
- The statement's rationale, which a search result shows [-as stored-] within its field, holds ...

### L1641 C+ | 7.9 Native automatic memory capture | C+@fc15120e6d
- lost:  | gained: 8.2 except
- A canonical reference carries [-`created_commit_seq`:-] {+`created_commit_seq`, except on an observational route (Section 8.2):+} publishing claim descriptors for ...

### L1643 T | 7.9 Native automatic memory capture | T@fc15120e6d
- lost:  | gained: 
- A compact row omits the sequence and [-revision.-] {+revision, and so does a canonical reference on an observational route.+}

### L1651 C+ | 7.9 Native automatic memory capture | C+@f33db02f65
- lost:  | gained: three without
- The [-failures-] {+sum of+} a [-source has-] {+source's+} recorded [-in-] {+failures and+} its [-current allowance select-] {+counted ends without an answer, taken modulo three, is its failure stage and selects+} the shape of its next request.

### L1652 C2 | 7.9 Native automatic memory capture | C2@f33db02f65
- lost: none | gained: 
- [-With none,-] {+At zero,+} the source is extracted ... ripe sources at that [-count,-] {+stage,+} beside the reference memories selected for the batch.

### L1653 T | 7.9 Native automatic memory capture | T@f33db02f65
- lost:  | gained: 
- [-After-] {+At+} one, it is extracted ...

### L1654 C+ | 7.9 Native automatic memory capture | C+@f33db02f65
- lost:  | gained: 4 8 each only
- [-After-] {+At+} two, it is extracted alone and its [-prompt-] {+prompt's `existing_memories`+} carries [-an empty `existing_memories`.-] {+only replaceable reference memories: in the order they were selected for the request, each is kept when fewer than 8 are kept and its content fits what the kept ones leave of 4 KiB.+}

### L1655 C2 | 7.9 Native automatic memory capture | C2@f33db02f65
- lost:  | gained: not
- Every target an answer to that request names {+that its prompt does not carry+} is [-released.-] {+released; a target it carries meets the same checks on the answer's links as at the earlier stages.+}

### L1656 C+ | 7.9 Native automatic memory capture | C+@f33db02f65
- lost:  | gained: `duplicate_of` `replaces` no
- The daemon marks a frozen memory {+with no `replaces` or `duplicate_of` target+} a duplicate of a ...

### L1657 C2 | 7.9 Native automatic memory capture | C2@f33db02f65
- lost:  | gained: no no
- The daemon [-writes-] {+hands+} every other frozen memory {+that keeps no target to publication+} as a new row ... row it restates or [-corrects.-] {+corrects; if the lookup among the same reader's statement records finds an approved match under the rules below, publication writes no new fact for that memory.+}

### L1658 D | 7.9 Native automatic memory capture | D@f33db02f65
- lost:  | gained: 
- [-A memory frozen from that request keeps no `replaces`, `also_replaces`, or `contests` target, so it ends no live work in progress and records no contest.-]

### L1670 C2 | 7.9 Native automatic memory capture | C2@3081c94d76
- lost: both each no one | gained: 
- [-A restart of the daemon begins that count again at zero; for-] {+If+} a plan [-that is-] {+stays+} frozen across [-it,-] {+a restart,+} the first refused publication [-behind-] {+of that plan after+} the restart sets the {+plan+} count to the source's dispatch count, [-that publication included, so each earlier dispatch of the source, also one-] {+including+} that [-stored no plan, then counts towards both bounds.-] {+refusal.+}

### L1672 C- | 7.9 Native automatic memory capture | C-@f33db02f65
- lost: three without | gained: two two two one
- It [-moves the failure stage of-] {+advances+} each [-of its sources as a recorded-] {+source's+} failure [-does,-] {+stage+} in the daemon's memory: the [-next extraction of the source goes alone and to-] {+stage selects+} the [-next-] model [-of-] {+from+} the [-chain,-] {+chain where+} the {+work names one, the source is extracted alone at+} one [-behind it without-] {+or two,+} the [-stored rows as well,-] {+rules above for reference memories+} and {+duplicates also apply at two, and+} such an end that [-makes three, recorded failures included,-] {+takes the stage from two to zero+} holds the source [-back-] for [-the-] {+up to+} six hours [-of a pause.-] {+as below.+}

### L1686 T | 7.9 Native automatic memory capture | T@afb24390b6
- lost:  | gained: 
- Any other Kernel conflict, [-which means-] {+for example where+} a target moved under ...

### L1689 T | 7.9 Native automatic memory capture | T@8bd2fd9e83
- lost:  | gained: 
- ... nothing for a message [-whose-] {+that a deletion of its+} session [-was deleted-] {+took+} since, also when that message was queued again.

### L1692 C+ | 7.9 Native automatic memory capture | C+@f88a5d2a11 C+@54f4fc7b65 C+@78ac72c283
- lost:  | gained: `memory.capture` `session.delete` 7.20
- ... those that the user [-dropped or-] {+dropped,+} that {+a `session.delete` ended, that+} an `erase_project` abandoned (Section [-7.17).-] {+7.17), that the restore of an archived project abandoned (Section 7.20), or the records of messages refused for the principal of their conversation (`memory.capture`, above).+}

### L1716 C+ | 7.9 Native automatic memory capture | C+@f3f162da0e
- lost:  | gained: `not_replaced` `replaced` each no
- ... the unattended calls (above), [-and-] each id of `rejected_repeats` ... the rule was last [-stated.-] {+stated, and each id of `replaced` and of `not_replaced` that no unattended answer has carried since a statement last replaced or named it.+}

### L1722 C+ | 7.9 Native automatic memory capture | C+@f3f162da0e
- lost:  | gained: `not_replaced` `replaced`
- Its answer takes [-`rejected_repeats` along,-] {+along the ids of `rejected_repeats`, `replaced` and `not_replaced` that it carries,+} though nobody may see ... call is answered with [-them.-] {+those.+}

### L1736 C2 | 7.9 Native automatic memory capture | C2@6a0fde8007 C2@3e3647d13c
- lost: nor one | gained: cannot cannot no
- It [-does-] {+also skips+} the [-same-] {+opening drain+} while a deletion [-of one of-] {+note for+} the [-project's sessions is still noted, neither confirmed nor given up;-] {+project remains that names the plugin's connection file, even by another name, names no connection file, as in an earlier build, or names+} a [-deletion note-] {+file+} the plugin cannot {+tell from its own because a look found neither file; if the plugin cannot tell what notes are there, or a note remains from which it cannot+} read [-holds back-] {+a deletion, it skips+} opening drains for every project.

### L1740 C2 | 7.9 Native automatic memory capture | C2@2ab6b5c7cc
- lost: no | gained: one only without without
- ... user, the pending sources [-that hold no-] {+of the route's queue, with or without a+} frozen [-plan: those that `waiting_messages`-] {+plan (`waiting_messages`+} of `session.status` [-counts,-] {+counts only those without one),+} or with `all` those ...

### L1746 C2 | 7.9 Native automatic memory capture | C2@8bd2fd9e83 C2@2ab6b5c7cc
- lost:  | gained: any least
- ... that expires (`memory.capture`, above): {+the queue releases+} its text [-is released,-] {+and any frozen plan but keeps+} its identity [-is retained for-] {+until a prune deletes it at least+} 30 days {+after the drop+} or [-until-] {+a deletion of+} its session [-is deleted, and-] {+takes it;+} an extraction that is out stores nothing {+more+} for [-it.-] {+it, and what the Kernel has already committed stays.+}

### L1751 T | 7.9 Native automatic memory capture | T@eb59580494
- lost:  | gained: 
- So behind a switch [-that is-] turned [-off,-] {+off in the user's own file,+} only what is at ...

### L1762 C+ | 7.9 Native automatic memory capture | C+@2ab6b5c7cc
- lost:  | gained: five no not
- Where the store refuses, {+or where a drop waits up to five seconds for+} the {+capture gate and does not take it, the+} answer is [-`store_failed`.-] {+`store_failed`; a drop whose wait ends this way changes no queue row.+}

### L1766 C+ | 7.9 Native automatic memory capture | C+@f88a5d2a11 C+@54f4fc7b65 C+@78ac72c283
- lost:  | gained: `memory.capture` `session.delete` 7.20
- ... those that the user [-dropped or-] {+dropped,+} that {+a `session.delete` ended, that+} an `erase_project` abandoned (Section [-7.17),-] {+7.17) or that the restore of an archived project abandoned (Section 7.20),+} which count as [-neither.-] {+neither, as the record of a refused message does (`memory.capture`, above).+}

### L1774 C+ | 7.9 Native automatic memory capture | T@29f952fce4 C+@5afb150cae
- lost:  | gained: `memory.enabled` 7.20
- ... when it was bound, {+but `memory.enabled` counts as off while the route's project is archived (Section 7.20),+} and capture asks the ... of the plugins, which [-a running one-] {+stops+} no [-longer reads:-] {+running one:+} ahead of a request's ...

### L1779 C+ | 7.9 Native automatic memory capture | C+@fc15120e6d
- lost:  | gained: `disabled`
- ... such a key alone, [-that answer-] {+the `disabled`+} of `memory.capture`, `next` or ...

### L1790 C2 | 7.9 Native automatic memory capture | C2@54f4fc7b65
- lost:  | gained: no
- Each look {+at the user's own file+} is a sample: [-what it-] {+changing the file does not stop the step the look+} let [-in is finished, what is queued stays queued and can still expire (`memory.capture`, above), and-] {+in, take+} a {+source out of the queue or cancel a+} call that a harness has [-begun is not cancelled.-] {+begun; a waiting source with no frozen plan can still expire (`memory.capture`, above).+}

### L1801 C2 | 7.9 Native automatic memory capture | C2@1005dd0067
- lost: nobody | gained: no
- ... and an `eidnara.json`, which [-nobody reads-] {+gives no setting+} beside it, says yes ...

### L1830 C+ | 7.9 Native automatic memory capture | C+@eb59580494
- lost:  | gained: `memory_reviewer.enabled`
- ... gives the route its [-`memory.enabled` and-] {+`memory.enabled`,+} `memory.auto_capture` {+and `memory_reviewer.enabled`+} opt-outs and nothing else: ...

### L1833 C+ | 7.9 Native automatic memory capture | C+@eb59580494
- lost: only | gained: `source_capture.enabled` alone can
- [-The user-only-] `memory_reviewer.enabled` (default [-false)-] {+false), which the user tier alone turns on and a project tier can turn off for its project,+} also turns [-it-] {+`source_capture.enabled`+} on, together with `contradiction_candidates.enabled`, ...

### L1835 C+ | 7.9 Native automatic memory capture | C2@e5bbd38335 T@dfaae28164 C+@1a71686c21 C2@85fe7f3336
- lost:  | gained: `retention.transient_tools` no one
- It retains no {+transient+} result {+and no text+} of a transient [-tool (below).-] {+answer or of a withheld summary of the harness's own, as described under `retention.transient_tools` below; a Pi message with a transient given file, and the text of one that an editor attached, it retains with the placeholder in the file's place, as described there.+}

### L1890 C+ | 7.9 Native automatic memory capture | C+@774783badd
- lost:  | gained: `lead` every every not not
- ... speaker or to none, {+does not hold the words of a fact of the message kept under the rule for a later statement (below) at every place the message has them, does not stand within those words at every place the message has the `lead`,+} and fits 2,048 bytes ...

### L1891 C+ | 7.9 Native automatic memory capture | C+@774783badd
- lost: neither | gained: `typed_before`
- [-An-] {+In an+} extractor's answer [-names neither:-] a [-`stands_alone` or-] {+`stands_alone`,+} `lead` {+or `typed_before`+} member of [-an extraction-] {+a+} proposal is read as ...

### L1910 C+ | 7.9 Native automatic memory capture | C+@5a867a6f50
- lost:  | gained: `Assistant reported:` `Relayed text:` `lead` except no not
- ... `lead` matches that one [-alone.-] {+alone, except that the lookup uses no `lead` for a quotation under `Assistant reported:` or `Relayed text:` when it checks a fact that explicit search does not serve as approved.+}

### L1911 C- | 7.9 Native automatic memory capture | C-@5a867a6f50
- lost: `rejected` not | gained: 
- ... and matches both delivery [-classes, so in the words of such a fact it is stored `rejected` and not for explicit search.-] {+classes.+}

### L1912 T | 7.9 Native automatic memory capture | T@5a867a6f50
- lost:  | gained: 
- The {+lookup reads the memory's own+} mark [-counts-] as the store holds ...

### L1914 T | 7.9 Native automatic memory capture | T@afb24390b6
- lost:  | gained: 
- ... statement of the user [-ends-] {+ends, supersedes, or retires+} it (below), within the ...

### L1921 C2 | 7.9 Native automatic memory capture | C2@afb24390b6
- lost: nothing | gained: 
- ... stored in the same [-way and changes nothing:-] {+way, but+} such a fact is never the user's statement.

### L1927 C2 | 7.9 Native automatic memory capture | C2@afb24390b6
- lost: either no | gained: 
- ... each such fact the {+frozen+} plan names as a ... fact that is itself [-labeled; live work in progress that the plan names is ended in either attempt (below), since ending it needs no approval.-] {+labeled.+}

### L1930 C- | 7.9 Native automatic memory capture | C-@774783badd
- lost: `duplicate_of` `lasting` `lifetime` `unsettled` three both can may no | gained: first
- [-A proposal that names `duplicate_of` writes no fact, with three exceptions, may still record a contest through the fact it duplicates, and can settle a contest when it is the user's word-for-word statement of a contested fact and the statement's own `lifetime` is `lasting`, `unsettled`, or absent, under the conditions below (both below):-] {+The first exception:+} a user's statement that ...

### L1941 C2 | 7.9 Native automatic memory capture | C2@62b482c810
- lost: not | gained: unless
- ... fact of the session's [-own whose-] {+own, unless its+} message {+stands in+} the [-request does not send-] {+window+} behind {+the message+} that [-summary.-] {+the summary ends on.+}

### L1945 T | 7.9 Native automatic memory capture | T@62b482c810
- lost:  | gained: 
- [-A summary that takes such a message away-] {+Where the fold changes which of the session's own facts the block holds, it+} composes m0 anew for ...

### L1952 T | 7.9 Native automatic memory capture | T@62b482c810
- lost:  | gained: 
- ... each one whose message [-is sent-] {+stands in the window behind the message that the summary ends on+} goes.

### L1960 T | 7.9 Native automatic memory capture | T@99528c8245
- lost:  | gained: 
- The user's profile, where {+a stored+} m0 has one, is ...

### L1961 C- | 7.9 Native automatic memory capture | C-@99528c8245
- lost: two each first | gained: 
- The [-daemon escapes what stands-] {+text+} in these [-three,-] {+three sections is escaped,+} a blank line [-stands behind each of-] {+follows+} the [-first two,-] {+documents+} and {+the profile where present, and+} a covered system message ...

### L1964 C- | 7.9 Native automatic memory capture | C-@99528c8245
- lost: two first one | gained: 
- Where [-one of-] the [-first two-] {+documents or the profile+} does not end and ...

### L1980 C+ | 7.9 Native automatic memory capture | C+@99528c8245
- lost:  | gained: `<new-user-profile>` any any
- ... a line of its [-own; the user's changed profile-] {+own, then any stored `<new-user-profile>` delta+} and [-notes follow them.-] {+any notes.+}

### L1981 C- | 7.9 Native automatic memory capture | C-@0c854a800f
- lost: two can not | gained: `<memory-updates>` `<new-history_segments>` `<new-notes>`
- The daemon escapes [-what stands-] {+the corrections+} in [-these two blocks, and not-] {+`<memory-updates>`,+} the [-text-] {+titles and bodies+} of [-a note, which can hold-] the [-same tags.-] {+summaries in `<new-history_segments>`, and the content, condition and ready reason it writes into `<new-notes>`.+}

### L1991 C+ | 7.9 Native automatic memory capture | C+@a90cd67be2
- lost:  | gained: `CHANGED_SINCE_STATED`
- A synthetic line such as [-`ALSO_IN_MEMORY`-] {+`ALSO_IN_MEMORY`, `CHANGED_SINCE_STATED`+} or `CHANGED_DOCS` enters none of it.

### L1994 C- | 7.9 Native automatic memory capture | C-@06ea250745
- lost: 0 | gained: unless
- ... changes only a minute [-that ends-] {+at+} the {+end of the+} statement's own text [-keeps m0.-] {+leaves the line's digest unchanged unless a contest or replacement mark follows it in the text the digest takes.+}

### L2005 C2 | 7.9 Native automatic memory capture | C2@5949291285
- lost: none one one | gained: not
- A pass [-on a route-] that [-names another principal than the route of-] {+is not refused under Section 7.2 and differs from+} the pass that composed m0 [-(Section 7.2), that names one where that-] {+in the principal its+} route [-named none, or that-] names [-none where it named one,-] {+(including a change to or from none)+} rebuilds m0 in the ...

### L2027 C2 | 7.9 Native automatic memory capture | C2@9bea264d29
- lost: one | gained: first
- [-A block's last line, before its closing tag, is one fixed sentence: it-] {+The first+} says that the lines ...

### L2028 T | 7.9 Native automatic memory capture | T@9bea264d29
- lost:  | gained: 
- The [-sentence-] {+line+} is charged to the ...

### L2030 C2 | 7.9 Native automatic memory capture | C2@9bea264d29
- lost:  | gained: alone can first
- A session replays the m0 an earlier build [-composed-] {+composed, whose last line can hold the first sentence alone,+} until its next recomposition, ... composes ends with the [-sentence.-] {+line.+}

### L2031 C2 | 7.9 Native automatic memory capture | C2@06ea250745
- lost:  | gained: any
- ... in progress opens with [-the-] {+its handle (the+} fact's id {+or its number in the block), then any contest, replacement or recorded-time mark, then a colon+} and a [-colon.-] {+space.+}

### L2032 C- | 7.9 Native automatic memory capture | C-@06ea250745
- lost: `<id or number>: (for this user alone) <text>` | gained: `(for this user alone)`
- [-The line of-] {+For+} a fact or [-of-] work in progress kept for the route's principal [-alone reads `<id or number>: (for-] {+alone, the daemon puts `(for+} this user [-alone) <text>`;-] {+alone)` and a space before+} the {+text after the colon; the+} words in parentheses are ...

### L2033 C+ | 7.9 Native automatic memory capture | C+@06ea250745 C+@a90cd67be2
- lost:  | gained: `CHANGED_DOCS` `CHANGED_SINCE_STATED`
- ... those lines, and a [-`NAMED_FILES`-] {+`NAMED_FILES`, `ALSO_IN_MEMORY`, `CHANGED_DOCS`+} or [-`ALSO_IN_MEMORY`-] {+`CHANGED_SINCE_STATED`+} line takes none.

### L2035 T | 7.9 Native automatic memory capture | T@06ea250745
- lost:  | gained: 
- The budget charges each numbered line its {+mark and its+} text without the number, ...

### L2038 T | 7.9 Native automatic memory capture | T@06ea250745
- lost:  | gained: 
- ... a numbered row's id [-and-] {+apart from+} its [-text apart,-] {+mark and text,+} so a `NUMBERED_BLOCK` that ...

### L2049 T | 7.9 Native automatic memory capture | T@54de8f1f33
- lost:  | gained: 
- [-A project with-] {+Where the route reads+} no memory row and no named-file [-row lists nothing;-] {+row, nothing is listed;+} the beginning is the ...

### L2077 C- | 7.9 Native automatic memory capture | C-@54de8f1f33
- lost: `named_file_use` `session` `source` `used_ms` | gained: 
- ... the Kernel domain `named-files`, [-scoped to the project,-] with source kind [-`named_file_recorder`, whose summary is the path and whose rationale holds `source` (`named_file_use`), `session`, and `used_ms`, the time of the pass.-] {+`named_file_recorder`.+}

### L2078 C2 | 7.9 Native automatic memory capture | C2@54de8f1f33
- lost:  | gained: one
- Its id derives from the project, the {+route's principal where it names one, the+} session, and the path, ...

### L2083 T | 7.9 Native automatic memory capture | T@75be92c08c T@54de8f1f33
- lost:  | gained: 
- ... before a `session.delete` that {+passes the check under the capture gate and that+} its write follows, also when [-the-] {+that+} delete ends partway, a session id {+or a principal's name that+} the redaction would rewrite, ...

### L2089 C2 | 7.9 Native automatic memory capture | C2@5f3d5bc5f2
- lost:  | gained: none
- A pass reads the newest records {+that are kept for its route's principal, or for the project on a route that names none,+} under the read's row ...

### L2117 C2 | 7.9 Native automatic memory capture | C2@06ea250745
- lost:  | gained: none
- ... as the user's statement [-ends with-] {+takes+} ` [-[<time>]`,-] {+[<time>]` behind its line's handle,+} the UTC minute of ... commit log in one [-statement-] {+query+} for the [-pass.-] {+pass; a fact of the session's own that stands in the block behind a summary (above) takes none.+}

### L2119 C- | 7.9 Native automatic memory capture | C-@06ea250745
- lost: `eidnara_search` `stated <day>` no no no no one second | gained: without
- [-A statement shown with its contest already carries the day it was first recorded, as `stated <day>`, and takes no second mark, a-] {+An otherwise unmarked+} statement whose {+first+} commit [-the log holds-] {+has+} no time [-for,-] {+in the log+} or [-that names a commit-] {+is+} later than the [-one-] {+commit+} that wrote its [-row, takes no mark and-] {+row+} keeps its [-rendered line, the two-span-] line {+without a mark, including its two spans+} when its rationale holds a [-`lead`, the facts carry the mark also when the budget then admits no line of the element, and `eidnara_search` shows no such mark.-] {+`lead`.+}

### L2123 T | 7.9 Native automatic memory capture | T@06ea250745
- lost:  | gained: 
- ... also sets, that a [-`User stated` line that ends with a-] time in [-square-] brackets {+behind a `User stated` line's handle is when it+} was [-recorded then,-] {+recorded,+} at or after the ...

### L2135 C+ | 7.9 Native automatic memory capture | C+@a90cd67be2
- lost:  | gained: `CHANGED_SINCE_STATED`
- ... last element of the [-block,-] {+block but for `CHANGED_SINCE_STATED`,+} so the element is paid for inside `memory.injection_budget_tokens`.

### L2147 C+ | 7.9 Native automatic memory capture | C+@6f5e80eb5e
- lost:  | gained: two alone each no no none one one
- ... than common English function [-words)-] {+words; a stretch of Japanese or Chinese letters (kana, bopomofo, an ideograph, or a mark that repeats one), which are written with no space between two words, is no part of such a run+} and {+ends the run beside it, and in its place each pair of its neighbouring letters is+} a {+content word, less the pairs of hiragana alone, so one such letter by itself gives none; Thai, Lao, Khmer and Burmese text, which is written so too, gives its runs as other text does) and a+} replaced memory the host ...

### L2185 C2 | 7.9 Native automatic memory capture | C2@1a71686c21
- lost:  | gained: can most
- [-It-] {+While Eidnara holds the session's fold authority, it+} stores that the result ... in the session, its [-place,-] {+place and+} its [-kind-] {+kind,+} and {+can store+} its token [-count.-] {+count; in a session that the harness folds it stores at most its place and its kind.+}

### L2186 C- | 7.9 Native automatic memory capture | C-@af792197a2
- lost: `<call>; <status>; bytes=N` | gained: `<call>; <status>; bytes=N; output withheld`
- The History Summarizer is shown the call, the [-status-] {+status, the size+} and the [-size,-] {+fixed words that the output was withheld,+} `<call>; <status>; [-bytes=N`.-] {+bytes=N; output withheld`.+}

### L2188 C2 | 7.9 Native automatic memory capture | C2@e5bbd38335
- lost:  | gained: unless
- ... arguments as any call [-is.-] {+is, unless the call is part of a transient answer.+}

### L2197 C2 | 7.9 Native automatic memory capture | C2@774783badd
- lost:  | gained: any neither
- ... not provide becomes no [-contest.-] {+contest, and neither does a later statement or any target that the rule for a later statement releases (below).+}

### L2201 C- | 7.9 Native automatic memory capture | C-@afb24390b6
- lost: `replaces` any each | gained: `current_work` unless
- A whole statement of the user [-of any class that names-] {+ends the+} live work in progress [-as-] its {+frozen plan names under+} `replaces` [-target,-] or [-as an `also_replaces` target beside a `replaces` target it keeps, ends it: a remark-] {+`also_replaces`, unless+} that {+plan classes+} the [-work is finished, a cancellation,-] {+statement `current_work`+} and [-a newer plan each do.-] {+the Kernel accepts its approval.+}

### L2202 C2 | 7.9 Native automatic memory capture | C2@afb24390b6
- lost:  | gained: not not
- Lines capture appends to the [-statement's-] stored text [-leave that judgment as it is, since it reads-] {+do not change whether+} the [-quotation.-] {+quotation is a whole statement, but a fact whose stored text keeps such a line is not eligible for approval.+}

### L2205 T | 7.9 Native automatic memory capture | T@afb24390b6
- lost:  | gained: 
- ... a cancelling `request` are [-labeled-] {+labeled,+} and a newer plan classed `current_work` [-is the live work in progress when-] {+whose approval+} the Kernel [-accepts its approval, and-] {+refuses is+} a labeled [-fact when it refuses.-] {+fact.+}

### L2221 C2 | 7.9 Native automatic memory capture | C2@774783badd T@afb24390b6
- lost: each | gained: once
- ... so the rule below [-shows it-] no longer [-than until-] {+shows it once a commit ends+} the work in progress [-is ended, contested,-] or [-settled, each of which supersedes the fact.-] {+replaces it with a newer plan.+}

### L2222 T | 7.9 Native automatic memory capture | T@774783badd
- lost:  | gained: 
- ... writes, and a target {+that+} the commit replaced, retired, {+settled,+} or [-settled-] {+recorded a repeat on+} is passed over.

### L2242 C- | 7.9 Native automatic memory capture | C-@06ea250745
- lost: `<project-memory>` `<statement> (stated <date>; it replaces a value recorded <date> that the user had not stated)` every no none nothing | gained: cannot
- The [-`<project-memory>` block renders a statement whose rationale holds the record as `<statement> (stated <date>; it replaces a value recorded <date> that the user had not stated)` on every pass that shows no contest of the statement, a pass whose Kernel serves the contesting fact no longer among them, the-] dates [-being-] {+are+} the UTC days [-on which-] {+of+} the statement's first commit and the commit `recorded_seq` [-names were recorded, `unknown date` when-] {+names, respectively; a date+} the [-commit-] log [-holds none-] {+cannot supply+} or [-the record names-] a [-commit-] {+sequence+} later than the row's [-own;-] {+own commit gives `unknown date`, and+} a record of another shape [-marks nothing.-] {+gives no replacement mark.+}

### L2244 C- | 7.9 Native automatic memory capture | C-@06ea250745
- lost: `<project-memory>` two two | gained: any both
- The [-`<project-memory>` block renders-] {+text of+} a {+capture+} statement whose rationale holds a `lead` [-as-] {+reads+} `User stated: <lead> […] [-<quotation>`:-] {+<quotation>` in the block, with `[…]` between the+} two spans of one [-message, the mark `[…]` separating them,-] {+message+} whether or not [-the message holds-] text {+stood+} between [-the two;-] {+them;+} the stored summary is `User stated: <quotation>`, and [-the contest, replacement, and recorded-time forms wrap-] {+any mark on+} the [-two-span text.-] {+line precedes both spans.+}

### L2245 C- | 7.9 Native automatic memory capture | C-@774783badd C-@06ea250745
- lost: `<project-memory>` `<statement> (stated <date>; contested <date> by <fact id>: "<excerpt>")` `unknown date` none | gained: first second
- The [-`<project-memory>` block renders a contested statement as `<statement> (stated <date>; contested <date> by <fact id>: "<excerpt>")`, the dates being-] {+first date is+} the UTC [-days-] {+day+} on which the statement's first commit {+was recorded,+} and the [-newest contest's commit were recorded, `unknown date` when-] {+second+} the [-commit log holds none or-] {+UTC day on which+} the [-record names a-] commit [-later than-] {+that wrote+} the [-row's own.-] {+contested fact's row was recorded.+}

### L2247 T | 7.9 Native automatic memory capture | T@efdde66b39
- lost:  | gained: 
- ... id leads to the [-full text through `eidnara_search`.-] {+fact's result in the plugins' `eidnara_search`, subject to its search field bound.+}

### L2254 C2 | 7.9 Native automatic memory capture | C2@62b482c810
- lost: both neither nor once | gained: 
- The session whose message made the statement [-is delivered neither-] {+gets+} the statement [-nor-] {+and+} its {+visible+} contest [-while its conversation holds that message, and both once-] {+together where+} its block [-has-] {+admits+} the statement [-(above).-] {+by the rule above, also where the answer serves that message beside a segment.+}

### L2260 C+ | 7.9 Native automatic memory capture | C+@9bea264d29
- lost:  | gained: `contested` only
- [-The caution reports the head's own marks, so a governing-] {+A contesting fact marked stale or disputed only by its source+} lineage [-mark-] can still [-leave an excerpt-] {+be quoted+} in search [-or a contest label-] {+and named and quoted under `contested`+} in the list.

### L2270 C2 | 7.9 Native automatic memory capture | C2@3da6638898
- lost: neither | gained: 
- ... and state for a [-fact, and neither route selects facts by class.-] {+fact.+}

### L2279 C2 | 7.9 Native automatic memory capture | C2@774783badd
- lost:  | gained: except
- This check applies to widened, joined and collapsed [-quotations as well,-] {+quotations, except those kept under the rule for a later statement (above),+} and a statement reading ...

### L2280 C- | 7.9 Native automatic memory capture | C-@774783badd
- lost: two not | gained: `duplicate_of` `request` no
- [-Which-] {+A word-for-word repeat under `duplicate_of`+} of [-the two the user said later is not asked:-] a [-message that waited is stored beside-] {+contested later statement (above) settles no contest and follows the duplicate rule (above) as+} a [-newer fact that it names.-] {+`request`.+}

### L2281 C+ | 7.9 Native automatic memory capture | C+@774783badd
- lost:  | gained: `typed_before` each each not
- The frozen plan lists [-an-] {+under `beside` each+} uncontested fact {+that+} a new statement is written [-beside under `beside`; where it moved since the claim read it the commit is a conflict-] {+beside,+} and [-the source is extracted again.-] {+each later statement named under `typed_before`, contested or not.+}

### L2282 C+ | 7.9 Native automatic memory capture | C+@f33db02f65
- lost: without | gained: two no
- ... it; a `current_work` repeat [-extracted without reference memories-] {+left with no target at the failure stage of two+} takes that link only ...

### L2288 C- | 7.9 Native automatic memory capture | C-@99528c8245
- lost: `<new-user-profile>` `<project-memory>` 0 0 1 neither no nor | gained: 
- [-False composes m0 with neither the `<project-memory>` nor the user-profile block and m1 with no `<new-user-profile>` delta, and turning it off rebuilds m0, while explicit-] {+Explicit+} search and capture are [-unchanged-] {+unchanged,+} and the history summarizer ...

### L2301 C+ | 7.9 Native automatic memory capture | C+@5949291285
- lost: none one one | gained: 7.2 either not
- ... with none: a pass [-on a route-] that [-names another principal, that names one where that-] {+is not refused under Section 7.2 and differs from the composing pass in the principal its+} route [-named none, or that-] names [-none where it named one,-] {+(including a change to or from none)+} removes the block and {+either+} composes the block of ...

### L2304 C+ | 7.9 Native automatic memory capture | C+@8bd2fd9e83
- lost:  | gained: 7.9
- Session deletion fences publication and removes {+the+} queued [-sources;-] {+sources it takes under Section 7.9;+} committed memories remain project-owned.

### L2321 T | 7.9 Native automatic memory capture | T@e5bbd38335
- lost:  | gained: 
- A transient tool {+result, or the+} result {+of a call that stands in a transient answer,+} produces no failed-command fact; ...

### L2453 C+ | 7.9 Native automatic memory capture | C+@77cc66a206
- lost:  | gained: `hrd_` `hrp_` `hrr_`
- ... `nfd_`, `bom_`, `bod_`, `bor_`, {+`hrp_`, `hrd_`, `hrr_`,+} `srcev-object:`, `anchorobj_`, `curcapobj:` and `memory-classification:`.

### L2464 C- | 7.9 Native automatic memory capture | C-@75be92c08c
- lost: `session.delete` | gained: 
- {+A+} `session.delete` [-holds-] {+that passes+} the [-same-] {+check under the capture+} gate [-and-] retires the session's place ... task handed off before [-a `session.delete` of its session,-] {+that delete+} or while it holds the [-gate,-] {+gate+} writes nothing after it, ...

### L2499 C+ | 7.10.2 `transform.boundary` | C+@80417dae2d
- lost: any | gained: `before_sequence` `session_id`
- ... a field named `v`, {+a missing, non-string+} or [-failing any of these rules,-] {+blank `session_id`, or an invalid `before_sequence`+} answers [-the-] `invalid_params` [-error.-] {+before the route is checked.+}

### L2501 C+ | 7.10.2 `transform.boundary` | C+@80417dae2d
- lost:  | gained: `session_unresolved`
- A consumer MUST treat any error answer, including [-`unrecognized_request_shape`,-] {+`unrecognized_request_shape` and `session_unresolved`,+} as a declined discovery, ...

### L2509 T | 7.10.2 `transform.boundary` | T@80417dae2d
- lost:  | gained: 
- A [-daemon that holds no coverage-] {+successful discovery+} answers an empty [-page.-] {+page where the daemon holds no coverage.+}

### L2528 T | 7.10.3 The `transform` request | T@f5f554ed33
- lost:  | gained: 
- ... paired with the entry, [-a-] typed [-line-] {+text+} or nothing, else the ... than the stored text, [-a-] typed [-line-] {+text+} that differs or nothing, ...

### L2535 C2 | 7.10.3 The `transform` request | C2@f5f554ed33
- lost: not | gained: 
- ... it offers nothing, or [-a line-] {+text+} that the stored text does not begin [-with (a prompt template's entry holds the template's body and not the line that named it).-] {+with.+}

### L2546 C+ | 7.10.3 The `transform` request | C+@dfaae28164
- lost: not | gained: `fullOutputPath` `truncation.truncated` only
- ... goes without its `details`, {+of+} which the daemon [-does not read,-] {+reads only `fullOutputPath` and `truncation.truncated`,+} so that the value ...

### L2608 C2 | 7.10.3 The `transform` request | C2@1a71686c21 C2@85fe7f3336
- lost:  | gained: alone cannot without without
- ... a hash of the [-message),-] {+message, which the daemon alone takes and which on a route whose list names a tool, is invalid or cannot be read is made without what the message holds of a transient result or of a transient given file and without the parts of a summary that OpenCode made itself),+} leaving out only a ...

### L2676 T | 7.10.4 Outcomes and errors | T@62b482c810
- lost:  | gained: 
- ... daemon slices the window {+to start+} at its end message and serves {+that window by+} the [-rest-] {+rules of this section+} (a stale slice); the ...

### L2693 C2 | 7.10.4 Outcomes and errors | C2@ab3785125e
- lost: never | gained: none
- [-A-] {+Under native fold authority the+} daemon [-with compaction disabled never resets:-] {+makes none of these automatic removals:+} it serves the pass additively and keeps the [-session's history.-] {+stored history segments.+}

### L2696 T | 7.10.4 Outcomes and errors | T@ab3785125e
- lost:  | gained: 
- While Eidnara holds the session's fold [-authority,-] {+authority and makes its summaries,+} a first pass whose ...

### L2716 C2 | 7.10.4 Outcomes and errors | C2@e5bbd38335 T@dfaae28164 C2@1a71686c21
- lost: nothing | gained: no one only
- A change {+only to the content+} of a {+block previously withheld as part of a+} transient [-tool's result-] {+result, a transient answer, what+} is {+withheld with one, or the harness's own summary is+} not [-seen,-] {+seen if the block keeps its kind,+} since the daemon [-keeps nothing to compare it with.-] {+stored no digest of that content.+}

### L2718 D | 7.10.4 Outcomes and errors | D@62b482c810
- lost:  | gained: 
- [-Under a rendered segment no change is seen, since the message stands ahead of the window.-]

### L2719 C+ | 7.10.4 Outcomes and errors | C+@62b482c810
- lost:  | gained: `mid` not once
- [-That begins with-] {+A change of content under+} the {+same `mid` does not take back a segment once a+} response [-that-] {+has+} rendered it, [-also-] {+even+} where [-the-] {+that+} response was lost on ...

### L2739 T | 7.10.4 Outcomes and errors | T@ab3785125e
- lost:  | gained: 
- [-A-] {+While Eidnara makes the session's summaries, a+} window at the cap ...

### L2766 C+ | 7.10.4 Outcomes and errors | C+@21055758b1 C2@19d5f0b1c2
- lost:  | gained: `session_unresolved` `store_unavailable` 7.2 can each
- | `route_unbound`, `session_mismatch`, `store_unavailable` | route and store [-preconditions-] {+preconditions; Section 7.2 can also answer `store_unavailable` in place of `session_unresolved` at each check that the next row names, those behind the checkpoints among them+}

### L2767 C- | 7.10.4 Outcomes and errors | C2@21055758b1 C-@19d5f0b1c2
- lost: `session_unresolved` 7.2 | gained: `pass_trace.receive_count` can either nor not not without
- [-| `session_unresolved` | Section 7.2 refuses the pass on this route; the-] {+A+} refusal [-is decided before the pass reaches its checkpoints, ahead-] {+at either+} of {+these later checks can follow a memory capture or failed-command handoff from+} the pass's [-admission-] {+own submitted window+} and [-again when the pass has-] {+does not undo+} its [-turn in-] {+live transform route's registration, nor the stored state that a descent without a copy gave+} its [-session's lane,-] {+target, but it records no accepted transform+} and {+does not count+} the [-route's root gains no lineage-] {+pass in `pass_trace.receive_count`.+}

### L2811 C2 | 7.10.5 The response and recipe coordinates | C2@ab3785125e
- lost: once one only | gained: nothing
- ... the member is `true` [-only for the moment in which-] {+from+} the [-daemon looks for-] {+time a pass takes up+} the earlier [-one, and-] {+run until+} the daemon [-begins-] {+lets+} it [-once more,-] {+go, for+} a [-minute later.-] {+moment where nothing of the run is left.+}

### L2813 C+ | 7.10.5 The response and recipe coordinates | C+@ab3785125e
- lost:  | gained: `"compaction_off"` `"no_models"` `compaction.edits` `true` each without
- ... answers `no_fire` with `"superseded"`, [-which-] {+or with `"no_models"` or `"compaction_off"` on a route that was bound with `compaction.edits` at `true` and without summaries; each+} names no run to ...

### L2814 C2 | 7.10.5 The response and recipe coordinates | C2@ab3785125e
- lost: either | gained: 
- `"no_models"`, `"eidnara_off"`, `"compaction_off"` and `"config_unread"` [-name-] {+say that the pass began+} no [-run either:-] {+run:+} the daemon [-makes-] {+begins+} no new summary until {+a summarizer model is in effect and+} the user's file [-names a model, turns none off,-] can be read, {+turns none off,+} and holds no key ... in `compaction` that the [-schema-] {+daemon+} does not [-name.-] {+know.+}

### L2863 C+ | 7.11 Memory review classifier work | C+@eb59580494
- lost:  | gained: `false`
- ... change to the user [-tier-] {+tier, or to a project's `false` for the review switch,+} answers by the changed value.

### L2891 C+ | 7.12 `kernel.chain` | C+@5afb150cae
- lost:  | gained: `archive.state` 7.20
- ... and 7.17 define `erase.state` [-separately.-] {+separately, and Section 7.20 `archive.state`.+}

### L2895 C+ | 7.12 `kernel.chain` | C+@5afb150cae
- lost:  | gained: 7.20 one
- ... as Section 7.9 gives, {+or one whose project is archived (Section 7.20),+} neither the Kernel's state ...

### L2897 C- | 7.12 `kernel.chain` | C-@473f3996b9
- lost: `invalid` `project_mismatch` `project_root` first neither nor nothing | gained: `approval_object_id` `disposition` `event` `explicit_reject` `mark_stale` `quarantine` any no no not without
- ... another harness than `cli`, [-`kernel.commit` answers `invalid` with `admission_policy`,-] {+`kernel.commit`,+} for a commit and for its preview, [-and writes nothing; a `project_root` the binding does not accept-] answers [-`invalid`/`project_mismatch` first, and neither-] {+`invalid` with `admission_policy` without reading+} the Kernel's state [-nor-] {+or+} its store {+or writing anything if its body does not parse, if it has no operation, or if any operation+} is [-read.-] {+not a `disposition` whose `event` is `mark_stale`, `explicit_reject` or `quarantine` and which names no `approval_object_id`.+}

### L2899 T | 7.12 `kernel.chain` | T@473f3996b9
- lost:  | gained: 
- [-It-] {+The refusal+} comes ahead of the ... repeat of a commit {+outside the exception+} that was applied earlier ...

### L2900 C+ | 7.12 `kernel.chain` | C+@5afb150cae
- lost:  | gained: 7.20 except
- On a [-route opened with the harness `cli`,-] {+`cli` route,+} `kernel.commit` [-commits-] {+is answered+} as [-on a route whose-] {+with+} memory [-is on.-] {+on, except for the restrictions on an archived project in Section 7.20.+}

### L2906 C2 | 7.12 `kernel.chain` | C2@473f3996b9
- lost:  | gained: first no no
- ... route that names no [-principal-] {+principal, where no other refusal and no stored receipt answers first,+} the operation answers `invalid` ...

### L2965 C+ | 7.13 `kernel.read` matching pages | C+@473f3996b9
- lost:  | gained: five one
- [-A member-] {+One of the five+} that is `null` reads ...

### L2968 C+ | 7.13 `kernel.read` matching pages | C+@77cc66a206
- lost: no | gained: 7.22
- ... as `before`, and no [-erase and no-] {+erase,+} batch of an `erase_project` {+or overwrite of a host's reference+} landing between the reads (Sections [-7.16-] {+7.16, 7.17+} and [-7.17),-] {+7.22),+} the matching pages hold ...

### L2969 C+ | 7.13 `kernel.read` matching pages | C+@77cc66a206
- lost:  | gained: 7.22
- ... build finds, each by [-itself:-] {+itself, but for a rationale of the form that Section 7.22 gives:+} an earlier build stored ...

### L2970 C+ | 7.13 `kernel.read` matching pages | C+@45d36df0fe
- lost:  | gained: `kernel.project.export` 7.23 cannot
- So do the {+answer to `kernel.project.export` (Section 7.23), the+} page of history segments ... fails is one placeholder [-there.-] {+there, and in a decision rationale read as a JSON object, a token that cannot be scanned is replaced on its own.+}

### L2973 C+ | 7.13 `kernel.read` matching pages | C+@0c854a800f
- lost: nothing one one | gained: `<new-notes>` 1 four two alone any both each each may no
- [-An-] {+For each nonblank content or condition in an+} `update` of [-`eidnara_note`-] {+`eidnara_note`, the daemon+} compares {+the supplied text with these forms of the current field, ignoring white space at both ends of each text: the form for+} a [-content or-] {+read, from which the sender may omit any four spaces that stand alone between two line feeds, the masked text itself and, for+} a [-condition-] {+note created+} with {+a condition,+} the [-one that-] {+form the daemon would write into `<new-notes>` before scanning m1 as+} a [-read shows: an equal one changes nothing,-] {+whole; a match is no edit to that field,+} and any other {+nonblank text+} is {+treated as+} an edit.

### L2974 C2 | 7.13 `kernel.read` matching pages | C2@0c854a800f
- lost:  | gained: nor
- A ready reason (Section 7.14) is [-neither.-] {+neither a content nor a condition.+}

### L2976 C+ | 7.13 `kernel.read` matching pages | C+@77cc66a206
- lost: no | gained: 7.22
- ... same order where no [-erase and no-] {+erase,+} batch of an `erase_project` {+or overwrite of a host's reference+} lands between the reads (Sections [-7.16-] {+7.16, 7.17+} and [-7.17),-] {+7.22),+} with equal `known_as_of`, and ...

### L2997 C2 | 7.13 `kernel.read` matching pages | C2@aa90b55155
- lost:  | gained: every not
- ... walk kept, of every [-domain-] {+domain,+} and {+of+} every [-visibility.-] {+visibility but that of a decision whose own newest admission hides it on every surface, whose text the walk does not test.+}

### L3001 C2 | 7.13 `kernel.read` matching pages | C2@aa90b55155
- lost:  | gained: every not
- ... the surface hides among [-them:-] {+them where its own newest admission does not hide+} it {+on every surface: it+} is an upper bound ...

### L3013 T | 7.13 `kernel.read` matching pages | T@aa90b55155
- lost:  | gained: 
- ... decision the walk would [-test-] {+count toward its bounds+} and did not, with an empty `object_id`.

### L3071 C- | 7.16 Erasing a record's text | C+@77cc66a206 C-@0e89bbf5c1
- lost: `block-order` `named-files` `object_id` | gained: 
- ... 1 to 512 bytes; [-an `object_id` that names-] a [-statement record or a row of the domains `named-files` and `block-order`; a-] preview that holds an `erase_decision`.

### L3078 C- | 7.16 Erasing a record's text | C-@8aeee79ad1
- lost: five | gained: six
- `done` says [-five-] {+six+} things and no more: ... other live evidence names; [-and-] that no retired evidence ... artifact's address or byte [-length.-] {+length; and that this call emptied the Memory Store's write-ahead log.+}

### L3079 T | 7.16 Erasing a record's text | T@8aeee79ad1
- lost:  | gained: 
- Where the first four {+and the sixth+} hold, the daemon then ...

### L3081 T | 7.16 Erasing a record's text | T@8aeee79ad1
- lost:  | gained: 
- It runs the {+Kernel store's+} checkpoint once more where ... held back either and [-the-] {+that+} log is empty.

### L3082 C2 | 7.16 Erasing a record's text | C2@6fef0fdd4b T@8aeee79ad1
- lost:  | gained: each one unless
- ... the Memory Store's capture [-plans and write-ahead log;-] {+plans;+} the staged facts that ... was shown the record; [-a source message that-] the [-record cites; the-] address of such an ... to give them one; {+a stored source message that the record cites, for as long as a live source descriptor or another live row cites it,+} and {+of one that is retired+} the {+artifact, unless evidence of the record's revisions names that artifact too, and the address and byte length in the row of its evidence and the address in each source descriptor that cites it; and the+} request digest of each ...

### L3084 C- | 7.16 Erasing a record's text | T@6fef0fdd4b C-@8aeee79ad1
- lost: five | gained: six
- `pending` says that {+a check for+} one of the [-five does-] {+six did+} not [-hold.-] {+pass, as where a retirement behind the commit failed.+}

### L3085 C2 | 7.16 Erasing a record's text | T@6fef0fdd4b C2@8aeee79ad1
- lost: either | gained: one
- ... daemon cannot tell, or {+a retirement behind+} the {+commit failed, or the+} overwrite of the address ... is `write_ahead_log`, also where [-either checkpoint-] {+one of the checkpoints+} could not be run.

### L3098 C+ | 7.16 Erasing a record's text | C+@5afb150cae C+@77cc66a206
- lost:  | gained: `archive_project` `refer_reference`
- ... record into, by an [-`insert_decision`-] {+`insert_decision`, a `supersede_decision`+} or a [-`supersede_decision`,-] {+`refer_reference`,+} each later `kernel.commit` under ... one that holds an [-`erase_decision`-] {+`erase_decision`, an `erase_project`+} or an [-`erase_project`,-] {+`archive_project`,+} and each preview of ...

### L3121 T | 7.17 Erasing a project's records | T@6fef0fdd4b
- lost:  | gained: 
- Evidence {+published from the records' text+} that a live row ...

### L3122 T | 7.17 Erasing a project's records | T@6fef0fdd4b
- lost:  | gained: 
- Evidence {+published from the records' text+} that a live observation ...

### L3123 C- | 7.17 Erasing a project's records | C-@8aeee79ad1
- lost: five | gained: six
- ... is live, and the [-five-] {+six+} things that Section 7.16 gives.

### L3134 C2 | 7.17 Erasing a project's records | C2@6fef0fdd4b
- lost: one | gained: all
- `pending` says that [-one-] {+the daemon did not find all+} of these [-does not-] {+to+} hold.

### L3139 C+ | 7.17 Erasing a project's records | C+@6fef0fdd4b
- lost: no no no | gained: 7.16 one only
- ... text of the project's [-decisions, and takes no-] {+decisions; of+} stored source [-message, no record of which decisions-] {+messages, it retires only the evidence that+} a [-session was served,-] {+decision of the project cited+} and {+that+} no {+live+} row {+still cites, as Section 7.16 says+} of [-another project, and it stops no writer.-] {+one record.+}

### L3140 T | 7.17 Erasing a project's records | T@8aeee79ad1
- lost:  | gained: 
- ... takes under every scope, {+and+} the capture plans of the messages that it [-abandoned and the log that it truncated.-] {+abandoned.+}

### L3150 C2 | 7.18 `kernel.read` with `block_room` | C2@62b482c810
- lost:  | gained: only
- ... though its own block [-leaves-] {+admits+} it [-out while its messages hold it.-] {+only by the rule for a session's own facts above.+}

### L3152 C+ | 7.18 `kernel.read` with `block_room` | C+@473f3996b9
- lost:  | gained: `true` `user_list` not
- ... is off for the [-route;-] {+route and `user_list` is not `true`;+} where the configuration, as ...

### L3173 C2 | 8.1 Startup and readiness | C2@4c5694178b
- lost:  | gained: not unless
- [-A storage-dependent-] {+Unless the operation specifies another answer, an admitted+} request {+that needs a store not yet open+} during that window receives ...

### L3204 C+ | 8.2 Route allocation and bind | C+@0efa80edca C+@5afb150cae C+@45d36df0fe C+@0e89bbf5c1
- lost:  | gained: `archive_project` `erase_decision` `kernel.project.export` `kernel.project.show` 7.16 7.19 7.20 7.23
- ... for that of an {+`erase_decision`, of an+} `erase_project`, {+of an `archive_project`, of a `kernel.project.show` and of a `kernel.project.export`,+} which [-is-] {+are+} accepted in the resolved form alone [-(Section 7.17).-] {+(Sections 7.16, 7.17, 7.19, 7.20 and 7.23).+}

### L3205 C+ | 8.2 Route allocation and bind | C+@74b2e19ffc
- lost:  | gained: `session.flush` `state_sync` `todo_state.set`
- ... again behind the open, [-and-] the lineage the daemon records for a [-pass;-] {+pass, and+} the {+lineage row that a `todo_state.set`, a `session.flush` or a `state_sync` writes in the Memory Store where it makes the session's stored state; the+} configured documents a pass ... review ledger), and the [-Memory Store's-] lineage row {+that a pass's commit or a descent's copy writes in the Memory Store+} follow the path the ...

### L3214 C- | 8.2 Route allocation and bind | C-@5afb150cae C-@473f3996b9
- lost: two every | gained: 7.20
- The value `cli`, and no other value, [-selects two behaviours:-] {+makes+} the route [-is observational,-] {+observational+} and [-on a route whose memory is off-] {+exempts+} `kernel.commit` [-commits where a route of every other harness is refused (Section 7.12).-] {+from the memory-off refusal in Section 7.12, subject to Section 7.20 on an archived project.+}

### L3215 C+ | 8.2 Route allocation and bind | C2@5afb150cae C+@473f3996b9
- lost: nothing | gained: `kernel.commit` 7.12 can without
- ... switch is stale from [-writing, and-] {+making `kernel.commit` writes other than the marks that Section 7.12 excepts on a route of another harness whose memory is off;+} it is no [-boundary:-] {+boundary, because+} a client that holds the key [-and opens a route with-] {+can claim+} `cli` [-writes into a project whose memory is off, and the host checks nothing but the claim.-] {+without further authority.+}

### L3296 C+ | 9.2 Cancellation | C+@8bd2fd9e83 C2@7f07b722b1
- lost: nothing | gained: 7.9 no
- ... its session it stores [-nothing.-] {+no message that Section 7.9 keeps out of capture.+}

### L3455 C+ | 13.2 Storage opening | C+@4c5694178b
- lost:  | gained: `host.projects` 8.1 not unless
- [-A storage-dependent-] {+An admitted+} request {+that needs a store not yet open+} returns terminal [-`store_unavailable`.-] {+`store_unavailable` unless its operation specifies another answer, as `host.projects` does (Section 8.1).+}

### L3600 C+ | 14. Conformance scenario matrix | C+@4c5694178b
- lost:  | gained: `host.projects` 8.1 unless
- ... opens | Auth/catalog/bind work; [-storage-] {+an admitted+} call {+that needs the unopened store+} returns terminal `store_unavailable` {+unless its operation specifies another answer (`host.projects`: Section 8.1)+}

### L3660 C- | 14.1 Fixture oracle | C-@4c5694178b
- lost: 55 | gained: 57
- [-V1-V55-] {+V1-V57+} define deterministic cases.

### L3685 C+ | 17. Scope boundaries | C+@0efa80edca C+@5afb150cae C+@45d36df0fe C+@77cc66a206
- lost:  | gained: `archive_project` `archive` `kernel.project.export` `kernel.project.show` `refer_reference` `reference` `retire_reference` 7.19 7.20 7.22 7.23
- ... in Section 7.17; the {+`kernel.project.show` literal, body, and answer shapes are normative in Section 7.19; the `archive_project` operation and the member `archive` are normative in Section 7.20; the `refer_reference` and `retire_reference` operations and the member `reference` are normative in Section 7.22; the `kernel.project.export` literal, body, and answer shapes are normative in Section 7.23; the+} daemon's ranking route (`retrieval.query`) is handler business semantics.

### L3686 C+ | 17. Scope boundaries | C+@0efa80edca C+@5afb150cae C+@45d36df0fe C+@6279b97407 C+@4c5694178b C+@77cc66a206
- lost:  | gained: `kernel.egress.decide` `kernel.eligibility.batch` 7.12 7.19 7.20 7.22 7.23 7.24 except
- ... remain outside this wire [-contract, but for-] {+contract except where this document expressly specifies them, including+} what {+Section 7.12 states of the artifact judgment of `kernel.egress.decide` and `kernel.eligibility.batch` and what+} Sections [-7.16-] {+7.16, 7.17, 7.19, 7.20, 7.22, 7.23+} and [-7.17-] {+7.24+} state.
