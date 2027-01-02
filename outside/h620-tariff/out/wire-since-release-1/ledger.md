### L010 C+ | 1. Conformance and authority | C+@09db2e7af0
- lost:  | gained: `erase_decision` 7.16
- ... every Rust and TypeScript [-peer.-] {+peer; Section 7.16 says what the TypeScript client and its fake kernel do with `erase_decision`.+}

### L014 T | 1. Conformance and authority | T@3c1ce6641e
- lost:  | gained: 
- ... the one-build rule above [-keeps-] {+requires+} every running peer [-on-] {+to hold+} the same [-shape.-] {+shape, and the wire word shows a peer a host whose wire document is another.+}

### L022 T | 2. Profile, actors, and trust boundary | T@4c5694178b
- lost:  | gained: 
- ... request, route-gone, internal health, {+project-list,+} and shutdown callbacks and ...

### L076 T | 4.1 Canonical path and shape | T@3c1ce6641e
- lost:  | gained: 
- "daemon_ver": [-"eidnara-host/0.1.0"-] {+"eidnara-host/0.1.0",+}

### L152 T | 4.3 Lifecycle record and native state probe | T@7e14c8ef89
- lost:  | gained: 
- ... | `stopped`; nothing is [-unlinked-] {+unlinked.+}

### L213 T | 5.2 Messages and proofs | T@0382cd6eba
- lost:  | gained: 
- H-->>C: two ring descriptors + activation [-data-] {+data, or full+}

### L224 T | 5.2 Messages and proofs | T@b875ff9719
- lost:  | gained: 
- It is the only big-endian integer in {+the envelopes, messages, and proofs of+} this otherwise little-endian protocol; ...

### L381 C- | 7.2 `route.open` | C-@e50e0b7669 C+@6250aff6d9
- lost: `harness_unavailable` | gained: `credential_unavailable` `identity.provider_addresses` 13.7
- Before `session.send` creates a run, ModelExecution [-derives-] {+checks+} the requested [-provider row fingerprint from its frozen startup snapshot and incarnation bearer-] {+provider's credential+} and [-constant-time compares-] {+the route's entry of `identity.provider_addresses` for+} it [-with-] {+as Section 13.7 says, by what+} the [-route-frozen managed caller value; missing, oversize, unsupported, or changed rows return `harness_unavailable`-] {+route stated when it was opened; a send that it refuses returns `credential_unavailable`+} with the [-closed credential-] subreason and [-spawn-] {+spawns+} no child.

### L386 C- | 7.2 `route.open` | C-@97b6cc11e0 C2@74b2e19ffc
- lost: `session_unresolved` `this session's context lineage belongs to another project root; start a new session in this directory.` | gained: any
- [-Bound sessions retain their proven direct path, and a session with transform lineage under another root is refused on this one with `session_unresolved` and the message `this session's context lineage belongs to another project root; start a new session in this directory.`-] Transform lineage for a ... state for the session, [-or-] a live transform route bound for [-it;-] {+it, or+} a {+root that the daemon holds as the one whose route made the session's stored state ahead of any pass; a+} session is proven on ...

### L387 C2 | 7.2 `route.open` | C2@74b2e19ffc
- lost: not | gained: 
- ... transform lineage at all [-(a session that has not yet sent an accepted transform)-] is the conversation directly: ...

### L393 T | 7.3 `catalog.list` | T@4c5694178b
- lost:  | gained: 
- [-{"op":"catalog.list","generation":1,"modules":[],"host_ops":["route.open","catalog.list","host.shutdown","host.status"]}-] {+{"op":"catalog.list","generation":1,"modules":[],"host_ops":["route.open","catalog.list","host.shutdown","host.status","host.projects"]}+}

### L402 C+ | 7.3 `catalog.list` | C+@4c5694178b
- lost:  | gained: `host.projects`
- | `host_ops` | `route.open`, `catalog.list`, `host.shutdown`, [-`host.status`-] {+`host.status`, `host.projects`+}

### L408 C+ | 7.4 Operation classification | C+@4c5694178b
- lost:  | gained: `host.projects` 7.24
- `route.open`, `catalog.list`, `host.shutdown` (Section 7.6), [-and-] `host.status` (Section [-7.6)-] {+7.6), and `host.projects` (Section 7.24)+} are the only required channel-0 operations.

### L410 C+ | 7.4 Operation classification | C+@3c1ce6641e
- lost:  | gained: `shared_memory`
- ... connection and exposes only {+the host's wire word,+} closed component [-states and-] {+states,+} sanitized [-metrics,-] {+metrics and the `shared_memory` diagnostics,+} never handler detail text.

### L441 T | 7.5.1 Validation, bounds, and error codes | T@791526e891
- lost:  | gained: 
- ... route disappears, or shutdown [-starts-] {+signals its queued work+} before it obtains the CPU permit.

### L530 C+ | 7.6 `host.status` and `host.shutdown` | C+@3c1ce6641e
- lost:  | gained: `wire_digest` 1
- The response has `op:"host.status"`, `health:"ok|degraded|failing"`, {+`wire_digest` with the host's wire word (Section 1),+} and a sanitized `metrics.components` object.

### L531 C+ | 7.6 `host.status` and `host.shutdown` | C+@26625c1da1
- lost:  | gained: `ready` can least one
- ... `model_execution_state` as `ready | [-unavailable`.-] {+unavailable`: it is `ready` while the host has a runner for one harness at least and a credential that it can use.+}

### L541 T | 7.6 `host.status` and `host.shutdown` | T@7aeba529ee
- lost:  | gained: 
- ... are reported as `degraded` [-behind-] {+after+} the first need.

### L542 C2 | 7.6 `host.status` and `host.shutdown` | C2@7aeba529ee
- lost: every no not one | gained: may
- [-The-] {+A Linux start from stopped may use a recorded full+} check [-of-] {+that matches+} the {+selected+} generation's [-files is another one and comes ahead of every state here: a start uses no staged file that differs from its-] manifest [-entry, whether the lane is needed or not.-] {+and directory identity.+}

### L575 C+ | 7.6 `host.status` and `host.shutdown` | C+@09db2e7af0 C+@7a7600ad12
- lost:  | gained: `erase_decision` `erase_project` 7.16 7.17 every
- ... search lifecycle owner runs [-it-] {+it; an `erase_decision` and an `erase_project` wait on every registered outbox consumer (Sections 7.16 and 7.17)+}

### L582 C+ | 7.6 `host.status` and `host.shutdown` | C+@09db2e7af0
- lost:  | gained: 7.16
- ... removal, by the garbage [-collector-] {+collector, by an erase (Section 7.16)+} or by the cleanup ...

### L606 C+ | 7.6 `host.status` and `host.shutdown` | C+@eb59580494
- lost:  | gained: three
- ... in one closed state, [-or-] a byte [-total.-] {+total, or, for the three counters of the session review, a count of events that is process-local and starts at zero when the daemon starts.+}

### L610 C2 | 7.6 `host.status` and `host.shutdown` | C2@eb59580494
- lost:  | gained: without
- ... the worker's latest pass [-found-] {+listed+} a project [-to review-] under the user tier's [-`memory_reviewer.enabled`;-] {+`memory_reviewer.enabled` without a latched rejection, even if the project turns the review off;+} `unknown` before its first ...

### L641 C- | 7.6 `host.status` and `host.shutdown` | C-@b7559b9d2f
- lost: `documents_retired` | gained: first
- | `documents_unchanged`, [-`documents_retired`,-] `documents_missing`, `documents_not_regular`, `documents_oversize`, `documents_not_utf8`, ... against the live revision; [-retired after a verified removal;-] missing with no live [-revision;-] {+revision of this capture under the current repository identity;+} skipped as not a ... or unreadable; and reads {+dropped by+} a refusal, a deadline, [-or-] a failed [-commit dropped-] {+repository identity derivation, a failed Kernel read or commit, a deferred publication, the end of their handoff or job before it came to them, or a later composition of the project whose list was applied first+}

### L643 T | 7.6 `host.status` and `host.shutdown` | T@62bd8d0f9b
- lost:  | gained: 
- ... source or memory consent [-off;-] {+off, or+} a {+route that names a principal; a+} source id that names ...

### L648 C2 | 7.6 `host.status` and `host.shutdown` | C2@eb59580494
- lost: each | gained: 
- ... false) or `memory_reviewer.enabled` is [-on; the daemon ignores a project-tier value with a warning, and each plugin strips it from the project tier before merging.-] {+on.+}

### L664 C+ | 7.6 `host.status` and `host.shutdown` | C+@5afb150cae
- lost:  | gained: 7.20 not
- ... bounded background pass over [-each bound project's-] {+the+} live memory [-decisions,-] {+decisions of each bound project that is not archived (Section 7.20),+} which runs only while ...

### L690 C- | 7.6 `host.status` and `host.shutdown` | C-@cb695dbdf8 C+@ae54f9813a
- lost: `context` `session.status` exactly | gained: `content_filter` `over_host_bound`
- [-`session.status` of the `context` component-] {+It+} reports the models of ... model chain, each with [-exactly-] `model` and [-`cause`.-] {+`cause`, and with `content_filter` or `over_host_bound` where the table says so.+}

### L692 C+ | 7.6 `host.status` and `host.shutdown` | C+@ab3785125e
- lost:  | gained: `compaction.edits` `compaction.enabled` `false` `true` no
- ... authority is the harness's [-own.-] {+own, and on a route that was bound with `compaction.edits` at `true` and with no summarizer model in effect or `compaction.enabled` at `false`.+}

### L698 C+ | 7.6 `host.status` and `host.shutdown` | C2@e50e0b7669 C+@6250aff6d9
- lost:  | gained: 13.7 no one
- ... `credential_missing`: the run was [-refused, and-] {+refused for its credential or for+} the [-session had presented-] {+address of the session's calls: the daemon has+} no credential for the [-provider.-] {+provider, or another one than the session, or makes no call by what the session's route stated of where its harness calls the provider (Section 13.7).+}

### L703 C2 | 7.6 `host.status` and `host.shutdown` | C2@ff98a0090c
- lost:  | gained: not
- `unavailable`: the provider was {+not reached, was+} busy, over a limit, ...

### L705 C2 | 7.6 `host.status` and `host.shutdown` | C2@e50e0b7669 C2@7e14c8ef89
- lost: can | gained: not one
- ... can lack a verified [-copy-] {+copy,+} or [-which it can have been started with other credentials for;-] {+did not verify one in time;+} the reason itself is not reported.

### L706 T | 7.6 `host.status` and `host.shutdown` | T@ae54f9813a
- lost:  | gained: 
- `too_long`: the request was longer than the model [-takes.-] {+takes, or than the host takes for a run.+}

### L707 T | 7.6 `host.status` and `host.shutdown` | T@ae54f9813a
- lost:  | gained: 
- `unusable_answer`: validation refused the [-answer.-] {+answer, or the provider ended it, as by its content filter.+}

### L749 C+ | 7.6 `host.status` and `host.shutdown` | C+@4c5694178b
- lost:  | gained: `host.projects`
- ... and stream items, the [-`route.open` and-] {+`route.open`,+} `catalog.list` {+and `host.projects`+} responses, and a `host.status` ...

### L751 T | 7.6 `host.status` and `host.shutdown` | T@deaba95097
- lost:  | gained: 
- ... 2 s) while a {+wait stands beside it on the egress budget (a+} charge for another connection [-waits on-] {+that waits, or+} the [-egress budget;-] {+host's drain for a shutdown);+} the age is each ...

### L753 C2 | 7.6 `host.status` and `host.shutdown` | C2@deaba95097
- lost: nobody | gained: no
- ... waits, and a connection [-behind-] {+beside+} which [-nobody waits-] {+no such wait stands+} keeps the host's 30 ...

### L754 T | 7.6 `host.status` and `host.shutdown` | T@deaba95097
- lost:  | gained: 
- ... bound is retired while [-another connection's answer waits.-] {+such a wait stands.+}

### L756 D | 7.6 `host.status` and `host.shutdown` | D@deaba95097
- lost:  | gained: 
- [-A writer that waits to hand a received frame to the host's own receiver publishes nothing and reads no bound but the frame deadline: a holder in that wait keeps the frame deadline, the figures below do not hold behind it, and the frames it holds age through the wait, so a frame can stand past the stall bound at the wait's end though the peer read all it was offered.-]

### L757 C- | 7.6 `host.status` and `host.shutdown` | C-@0382cd6eba
- lost: `frame_deadline` | gained: 
- ... drops them or until [-`frame_deadline`, counted from when-] {+the bound of+} its [-charge was asked for,-] {+own wait+} closes its [-own-] connection; behind K such ...

### L760 T | 7.6 `host.status` and `host.shutdown` | T@deaba95097
- lost:  | gained: 
- One request owns the attempt {+and charges its 42-byte response ahead of the commit, which that response's publication makes,+} while the others wait without a [-charge, and-] {+charge;+} after the commit each {+waiting or later+} request charges its [-own 42-byte response, bounded by the pending-request permits, as the rejection of an admitted control request is.-] {+own.+}

### L790 C- | 7.7 Mandatory payload-pool setup | C-@4c5694178b
- lost: four | gained: `host.projects` five
- A host advertises exactly [-four-] {+five+} channel-0 operations in `host_ops`: `route.open`, `catalog.list`, `host.shutdown`, {+`host.status`,+} and [-`host.status`.-] {+`host.projects`.+}

### L797 C+ | 7.8 Context application protocol | C+@3c1ce6641e
- lost:  | gained: `disabled` `retrieval.*` `review.list` `review.read` except
- ... is an `invalid_params` transport [-error.-] {+error, except that on a route whose memory is off the `retrieval.*` methods, `review.list` and `review.read` answer `disabled` ahead of the body.+}

### L800 C+ | 7.8 Context application protocol | C+@3c1ce6641e
- lost:  | gained: 7.12
- ... approved receipt limit set, {+and on a route whose memory is off (Section 7.12) also behind that,+} every `retrieval.*` method answers `{"kind":"terminal","terminal":"disabled"}`.

### L807 T | 7.8 Context application protocol | T@26625c1da1
- lost:  | gained: 
- ... the backend once at [-startup-] {+startup, or at a bind after it has taken in a harness that a join brought,+} and each route latches ...

### L855 C+ | 7.8 Context application protocol | C+@6b128f7178
- lost:  | gained: 7.16 7.17 unless
- ... recorded under any operation [-key.-] {+key, unless an erase (Sections 7.16 and 7.17) has since overwritten the text of the memory that acceptance wrote.+}

### L857 C+ | 7.8 Context application protocol | C+@09db2e7af0
- lost:  | gained: `kernel_refused` no once
- ... that proposal then answers [-`review_expired`;-] {+`review_expired`, or `kernel_refused` once the Kernel store no longer holds the proposal's text;+} a release the store ...

### L862 T | 7.8 Context application protocol | T@5afb150cae
- lost:  | gained: 
- [-Acceptance-] {+After the route's state is answered and the body is decoded, acceptance is disabled on an archived project as above, and otherwise+} has its own gate.

### L864 T | 7.8 Context application protocol | T@6b128f7178
- lost:  | gained: 
- ... `not_selected` (as for `review.read`, [-or-] the request names another proposal than the receipt [-selects),-] {+selects, or an erase has since overwritten the text of the memory that the acceptance of the selected proposal wrote, whatever reference, target and operation key the request holds),+} `incarnation_mismatch`, `selection_mismatch` (each as ...

### L876 T | 7.8 Context application protocol | T@3c1ce6641e
- lost:  | gained: 
- No {+other+} answer and no error yields a zero count.

### L886 C+ | 7.8 Context application protocol | C+@3c1ce6641e
- lost:  | gained: 7.12
- A route whose frozen `contradiction_candidates.enabled` is [-false,-] {+false+} or {+whose memory is off (Section 7.12), or+} a root whose memories ...

### L891 C+ | 7.8 Context application protocol | C+@09db2e7af0
- lost:  | gained: `kernel.commit` 7.16
- Receipt [-state-] {+state, which here excludes the Kernel's stored `kernel.commit` receipts (Section 7.16),+} is in memory and ...

### L898 C+ | 7.8 Context application protocol | C+@f2270200c9
- lost: nothing | gained: `cli` 8.2 no
- ... holding it may call [-them;-] {+them, whatever its harness:+} the harness [-grants nothing.-] {+value adds no authority, and Section 8.2 gives what the value `cli` selects.+}

### L916 T | 7.8 Context application protocol | T@1780531dd3
- lost:  | gained: 
- ... and redacted before storage, [-and then runs the disable's cleanup again-] under the [-same request-] {+request's+} budget.

### L917 C- | 7.8 Context application protocol | C-@1780531dd3
- lost: `refused` only | gained: `deregistered` no
- [-It commits only while-] {+While+} more than one second ... the cleanup envelope remains, [-and-] {+it then runs the disable's cleanup again under that budget;+} otherwise [-answers `refused` with-] {+it runs no cleanup and marks+} the [-consumer still registered,-] {+record `deregistered` in the same call,+} so an authorized recovery remains available.

### L918 C2 | 7.8 Context application protocol | C2@1780531dd3
- lost:  | gained: no second
- ... the consumer already released [-runs-] {+but deregistration pending records no second abandonment and finishes by+} the [-cleanup again.-] {+same rule.+}

### L919 C+ | 7.8 Context application protocol | C+@09db2e7af0 C+@7a7600ad12
- lost:  | gained: `erase_decision` `erase_project` `pending` 7.16 7.17
- A default disable never abandons a [-consumer.-] {+consumer; a consumer left registered so keeps an `erase_decision` or an `erase_project` at `pending` (Sections 7.16 and 7.17).+}

### L932 C+ | 7.9 Native automatic memory capture | C+@cb695dbdf8
- lost:  | gained: `memory.capture.drop`
- `memory.capture`, `memory.capture.next`, `memory.capture.submit`, {+`memory.capture.status`,+} and [-`memory.capture.status`-] {+`memory.capture.drop`+} use the Context route.

### L938 C+ | 7.9 Native automatic memory capture | C+@f487efc903
- lost:  | gained: 1798000000000
- {"method":"memory.capture","session_id":"session-1","project_root":"/workspace/project","messages":[{"id":"native-message-1","role":"user","text":"Project conversation [-text."}]}-] {+text.","created_at_ms":1798000000000}]}+}

### L939 C+ | 7.9 Native automatic memory capture | C+@42e17ba45c C+@f487efc903
- lost:  | gained: `created_at_ms` `lead` `tail`
- ... exactly `id`, `role`, and [-`text`.-] {+`text`, and optional `lead`, `tail` and `created_at_ms`.+}

### L942 C+ | 7.9 Native automatic memory capture | C+@7e14c8ef89
- lost:  | gained: `str::trim`
- Text is [-nonblank-] {+nonblank, as Rust's `str::trim` reads it,+} and its aggregate size ...

### L943 C+ | 7.9 Native automatic memory capture | C+@7e14c8ef89
- lost:  | gained: 16 no
- Clients split larger native text on UTF-8 [-boundaries.-] {+boundaries, and send a message whose native id breaks these rules, or is no well-formed UTF-16, in the same split form; a lone surrogate in a text leaves as U+FFFD.+}

### L944 C+ | 7.9 Native automatic memory capture | C+@7e14c8ef89
- lost:  | gained: `question` except
- Reasoning, tool output, and synthetic summaries are [-excluded.-] {+excluded, except the typed answers of OpenCode's `question` tool and the comment of an OpenCode line-comment part.+}

### L945 T | 7.9 Native automatic memory capture | T@42e17ba45c
- lost:  | gained: 
- ... the text of its [-window.-] {+window, and the daemon splits and scans a long message of it by the same rule.+}

### L948 C+ | 7.9 Native automatic memory capture | C+@34770675e8 C2@f5f554ed33
- lost:  | gained: `typedLine` no none nothing
- ... the user typed it, {+and source capture takes no text from the row's `typedLine`,+} so the user's text ... an interface, the event's [-text-] {+text,+} or, {+where the event's line names a prompt template or a skill that Pi lists, the words behind the name, and nothing where there are none, or,+} for `/eidnara-aug`'s send, the prompt given to the [-command;-] {+command instead;+} or nothing), else the ...

### L952 C- | 7.9 Native automatic memory capture | C-@f5f554ed33
- lost: `/<name> <arguments>` | gained: 
- Where the user typed [-arguments,-] {+arguments+} and no text part [-that another plugin added carries-] {+took+} the [-line as that of a stored message,-] {+command's mark,+} the OpenCode plugin offers the [-line, `/<name> <arguments>`,-] {+words typed behind the command's name,+} once, as the command ...

### L954 T | 7.9 Native automatic memory capture | T@f5f554ed33
- lost:  | gained: 
- That is the entry's `id` where the [-line-] {+offered text+} is at most 16 KiB; [-a-] longer [-line-] {+text+} goes as fragments under ...

### L957 T | 7.9 Native automatic memory capture | T@d8fba31651 T@f5f554ed33
- lost:  | gained: 
- ... for a second try: [-a line-] {+words+} offered so [-is the-] {+are an+} exception to the rule ...

### L958 C- | 7.9 Native automatic memory capture | C-@f5f554ed33
- lost: 65536 | gained: can
- [-A line above 65,536 bytes takes-] {+The offer can take+} more than one request, ...

### L959 C+ | 7.9 Native automatic memory capture | C2@f5f554ed33 C+@78ac72c283
- lost: nothing | gained: `project_mismatch` all can none not
- A request adds [-nothing-] {+none of the command's text+} where {+it is not sent, where+} the daemon answers `disabled`, or {+where it answers+} `queue_full` or `project_mismatch` with an empty [-`accepted`, and-] {+`accepted`; behind a `project_mismatch` a part can be queued all the same+} where the [-session is deleted, or-] {+cause of+} the [-plugin closes or its process ends, before it is sent.-] {+refusal ends within the request.+}

### L960 C2 | 7.9 Native automatic memory capture | C2@f5f554ed33
- lost: each | gained: none
- The [-line is-] {+words are+} lost where [-that holds for each-] {+none+} of [-its requests.-] {+their requests added anything.+}

### L961 C2 | 7.9 Native automatic memory capture | C2@f5f554ed33
- lost:  | gained: may
- Where no answer [-comes,-] {+comes for a request that may have been sent,+} on `store_failed`, where a ... a fragment in `accepted`, [-and-] {+or+} where the daemon accepted an earlier [-request of the line,-] {+request,+} the daemon can hold all or part of [-it.-] {+the words.+}

### L968 T | 7.9 Native automatic memory capture | T@7e14c8ef89
- lost:  | gained: 
- A prompt {+or a typed answer+} of a session that ... the name, ten seconds [-from its submit-] at most, and each ...

### L975 C2 | 7.9 Native automatic memory capture | C2@7e14c8ef89
- lost:  | gained: can not once
- ... offered behind a later [-one.-] {+one, and so can a prompt or a typed answer that the daemon did not take at once.+}

### L980 C+ | 7.9 Native automatic memory capture | C+@42e17ba45c
- lost:  | gained: 11 one
- ... for a source that [-the-] {+a+} build [-before-] {+of scanner version 11+} queued and redacted less [-of:-] {+of, and for one that a later build queued whose rules redact+} the {+same of it as this build's: the+} answer then names that ...

### L982 C+ | 7.9 Native automatic memory capture | C+@8bd2fd9e83 C-@7f07b722b1
- lost: nothing nothing | gained: `memory.capture` every no
- [-An `accepted` whose `jobs` is empty answers a request-] {+Where the deletion passes over every message+} of a [-deleted session,-] {+`memory.capture` request (below), the answer is `accepted` with an empty `jobs`: no message is stored or is to be offered again,+} also when the request ... daemon before the deletion [-ended: nothing is stored, and nothing is to be offered again.-] {+ended but waited behind it.+}

### L983 C- | 7.9 Native automatic memory capture | C2@8bd2fd9e83 C-@75be92c08c
- lost: 4096 4096 | gained: each each every
- [-The daemon keeps the ids of-] {+A deletion is for+} the [-last 4,096 deleted sessions-] {+route's project+} and [-forgets them-] {+each project whose pending sources it abandons or deletes;+} when it [-stops, so a session that comes back under its old id, as-] {+selects from every queue+} by [-an import,-] {+the rule above, it+} is [-captured again after-] {+also for each project on which it finds stored transform lineage of+} the [-daemon restarts or behind 4,096 later deletions.-] {+session.+}

### L984 C2 | 7.9 Native automatic memory capture | C2@7f07b722b1
- lost: one | gained: 
- The [-id is added once-] {+store writes+} the [-memory store's-] {+marks in its+} delete of the [-session-] {+session, the daemon adds the id to the ids it remembers once that delete+} has committed, and `ok` waits for [-one step more,-] the truncation of the memory store's write-ahead log.

### L985 C2 | 7.9 Native automatic memory capture | C2@f88a5d2a11 C2@8bd2fd9e83 C2@7f07b722b1
- lost: no none not one | gained: neither nor
- A deletion that fails [-ahead of that delete,-] {+before+} or in [-it, adds no id and takes none out, and-] the {+memory store's delete of the+} session [-is captured, or is not, as it was before-] {+changes neither+} the [-call; one that fails in that delete has already retired-] {+marks nor+} the [-session's-] {+ids the daemon remembers, but pending+} sources [-in-] {+that+} the [-Kernel.-] {+deletion has already abandoned stay abandoned.+}

### L986 C- | 7.9 Native automatic memory capture | T@8bd2fd9e83 C-@7f07b722b1
- lost: `memory.capture` nothing | gained: not
- ... delete has retired those [-sources-] {+sources, written the marks+} and [-has-] added the id: [-a `memory.capture` request-] {+the messages+} of the session [-stores nothing,-] {+are passed over, or are not,+} as behind a deletion that answered `ok`.

### L987 C2 | 7.9 Native automatic memory capture | C2@97b6cc11e0 T@f88a5d2a11
- lost:  | gained: not
- `store_write_failed` answers a {+write that was to abandon the pending sources and failed, a+} delete that failed and ... store that is not [-open and also-] {+open,+} a {+lineage check that could not settle, or a+} deletion whose work did ...

### L988 C- | 7.9 Native automatic memory capture | C-@7f07b722b1
- lost: two may no one one | gained: `store_unavailable` `store_write_failed` cannot
- A caller that holds [-one-] {+`store_write_failed` or `store_unavailable` cannot tell whether this deletion now keeps a message out+} of [-the two takes the session as one that may be captured no longer;-] {+capture;+} a later `session.delete` [-of the session-] that [-passes the delete runs-] {+reaches+} the truncation {+tries it+} again, and one that answers `ok` has {+written the marks and+} added the [-id.-] {+id for its own deletion.+}

### L989 C2 | 7.9 Native automatic memory capture | C2@cb695dbdf8 T@7f07b722b1
- lost: alone | gained: 
- `memory.capture` [-alone-] asks for these [-ids;-] {+marks and ids, and so does+} what a transform stores of a session {+for capture; what else a transform stores of it+} does not.

### L990 C2 | 7.9 Native automatic memory capture | C2@78ac72c283
- lost:  | gained: first
- `queue_full`, `project_mismatch`, and `store_failed` include `accepted`, the [-identities queued-] {+job ids acknowledged+} before [-refusal;-] {+the first refusal or failure;+} on `store_failed` an empty ...

### L991 C2 | 7.9 Native automatic memory capture | C2@816eb497d3 C2@62bd8d0f9b T@7f9c098156 C2@8bd2fd9e83
- lost:  | gained: least least no none
- A conversation previously captured under a different {+project, where the store holds transform lineage of the session on that other+} project [-cannot be copied into-] {+or holds no transform lineage row for the session, or captured under+} this project {+and another principal or none, cannot be captured here+} while any of its ... expire, completed ones for {+at least+} 30 days after their ... enqueue, abandoned ones for {+at least+} 30 days after their [-abandonment.-] {+abandonment, by the host's clock and until a prune deletes them (below) or a deletion of their session takes them.+}

### L992 T | 7.9 Native automatic memory capture | T@f5f554ed33
- lost:  | gained: 
- ... for retry, but for [-a command's line that-] the OpenCode [-plugin offers-] {+plugin's offer for a subtask command+} under an id of its own making (above).

### L993 C2 | 7.9 Native automatic memory capture | C2@62bd8d0f9b
- lost:  | gained: each none
- Limits are 1,024 pending sources per [-project-] {+project, counted apart for each principal+} and {+for the routes that name none, and+} 8,192 overall.

### L994 C+ | 7.9 Native automatic memory capture | C+@7e14c8ef89 T@62bd8d0f9b T@7f9c098156
- lost:  | gained: 30 any once
- ... passed since its first [-enqueue:-] {+enqueue, by an enqueue of+} its {+own queue (below) or by the host's maintenance pass, and once more than 30 days have passed, by an enqueue of any other queue as well: its+} text is released, and ...

### L995 C+ | 7.9 Native automatic memory capture | T@62bd8d0f9b C+@7f9c098156
- lost:  | gained: two no
- An enqueue [-does this-] {+runs it before it counts the pending sources against these limits, and the maintenance pass runs it with no enqueue; the two together run it+} at most once an hour, [-before it counts the queue,-] for up to 256 sources, oldest first.

### L996 C2 | 7.9 Native automatic memory capture | C2@816eb497d3 C2@7f9c098156
- lost:  | gained: both either first may nothing one
- [-It reads-] {+Both read+} the clock of the [-host.-] {+host and share one kept reading: an enqueue or a pass keeps its reading, and runs the prune, when it is the first of either after the store opens or when that clock stands an hour or more from the last kept reading, ahead or behind; such a prune may expire nothing.+}

### L997 C2 | 7.9 Native automatic memory capture | C2@816eb497d3 T@7f9c098156
- lost: one | gained: 
- So [-it-] {+a prune+} expires nothing [-at-] {+when it is+} the first [-enqueue-] after the store opens, {+whichever runs it,+} nor when that clock stands behind [-its reading at-] the last [-such enqueue-] {+kept reading+} or more than two ... of it; the next [-one,-] {+prune,+} an hour later, [-can.-] {+can; while that clock stands less than an hour behind that reading, the reading stays and the hour counts from it.+}

### L1000 C+ | 7.9 Native automatic memory capture | C+@8bd2fd9e83 C2@7f07b722b1
- lost:  | gained: `jobs` nor not one
- A message offered again [-while-] {+in the queue that retains+} its identity is [-retained is-] named in `jobs` and ... when its text was [-dropped.-] {+dropped; but `jobs` does not name a message that a deletion of its session keeps out of capture (above), also where that deletion left the identity, nor one that the look at the user's file passes over (below).+}

### L1001 C2 | 7.9 Native automatic memory capture | C2@816eb497d3 T@7f9c098156 C2@8bd2fd9e83 T@7f07b722b1
- lost: first | gained: can can can each none not nothing
- [-The first such enqueue after the-] {+A prune that can expire sources (above) also deletes each identity whose+} 30 days [-deletes-] {+had already passed at+} the [-identity, and-] {+last kept reading before it, after which+} the message [-is-] {+can be+} queued [-anew when it is offered after that.-] {+anew, but not where a deletion of its session keeps the message out of capture (above); a prune that can expire nothing deletes none.+}

### L1006 T | 7.9 Native automatic memory capture | T@62bd8d0f9b
- lost:  | gained: 
- The host reserves at most one batch per [-project/harness pair,-] {+queue (below),+} with at most 16 ...

### L1007 C2 | 7.9 Native automatic memory capture | C2@816eb497d3 T@62bd8d0f9b
- lost:  | gained: each
- Each call reads two windows of the [-pair's-] {+queue's+} ripe [-sources, oldest first:-] {+sources in the order in which they were first queued, whatever the host's clock read+} at {+each enqueue: at+} most 32 frozen plans ...

### L1010 C2 | 7.9 Native automatic memory capture | C2@816eb497d3 T@f33db02f65
- lost:  | gained: first first
- ... stage of the window's [-oldest-] {+first+} source; when that stage is one or [-two failures,-] {+two,+} the [-oldest-] {+first+} source alone is issued.

### L1017 C2 | 7.9 Native automatic memory capture | C2@62bd8d0f9b
- lost:  | gained: one
- ... claiming route's project, harness, [-and session.-] {+session, and, where it names one, principal.+}

### L1027 T | 7.9 Native automatic memory capture | T@816eb497d3
- lost:  | gained: 
- ... absent, the model that [-extracts-] {+an extraction issued in place of+} the [-source.-] {+reading would name.+}

### L1042 C+ | 7.9 Native automatic memory capture | C2@816eb497d3 C+@f33db02f65
- lost:  | gained: two first one
- ... stage of the window's [-oldest-] {+first+} source (that source alone [-after a failure)-] {+at one or two)+} or, once each is ...

### L1050 T | 7.9 Native automatic memory capture | T@75be92c08c
- lost:  | gained: 
- [-Deleting a session-] {+Once the memory-store delete commits, the daemon+} releases the {+session's held+} readings [-of its sources at once.-] {+in the projects that deletion was for.+}

### L1063 C+ | 7.9 Native automatic memory capture | C+@f33db02f65
- lost: without without | gained: `lead` two
- ... their failure lines and, [-on a source extracted without reference memories,-] {+at the failure stage of two,+} their copies among the {+reference memories and the+} withheld rows (all [-below) without them.-] {+below), but at that stage the daemon judges a repeat with the standing, `lead` and class that a matching read statement would give it.+}

### L1064 C2 | 7.9 Native automatic memory capture | C2@774783badd
- lost: each | gained: 
- [-Then, for each statement-] {+For the remaining statements,+} in the order [-above,-] {+above and subject to+} the {+change reading below, the+} first of three rules that applies decides.

### L1065 C+ | 7.9 Native automatic memory capture | C+@842c776b7d
- lost:  | gained: `。` `！` `｡` no
- ... edge whitespace and one [-closing `.` or `!` of-] {+end mark that closes+} the statement [-aside,-] {+aside (the end marks are `.`, `!`, `。`, `｡`,+} and {+`！`, and no question mark), and+} either publication writes it ...

### L1086 C2 | 7.9 Native automatic memory capture | C2@774783badd
- lost:  | gained: no
- A change that {+still+} names a [-memory-] {+memory, or+} is {+kept under the rule for a later statement (below), is+} settled among the extractor's memories of its [-source, and-] {+source;+} a change [-whose links were released-] {+with no remaining link otherwise+} joins as a read statement does (above).

### L1089 T | 7.9 Native automatic memory capture | T@774783badd
- lost:  | gained: 
- With the change reading on, {+when+} a change [-that shares its category-] and [-quotation with-] a proposal of the extractor [-freezes with it-] {+freeze+} as one memory {+of the same category and quotation+} (below), [-which-] {+that memory+} keeps the change's judgement and [-link beside-] the [-extractor's.-] {+links that survive settlement.+}

### L1094 C2 | 7.9 Native automatic memory capture | C2@cb695dbdf8 C2@62bd8d0f9b
- lost:  | gained: can none none
- `ready` means the project has no pending [-sources-] {+source from routes that name the same principal, or from routes that name none where the calling route names none, that this session can get,+} and no checkpoint {+of theirs+} admitted by a transform ...

### L1099 T | 7.9 Native automatic memory capture | T@62bd8d0f9b
- lost:  | gained: 
- ... the judging of the [-project's-] unjudged lasting memories {+that the route reads+} (the `block-order` records, section ...

### L1100 T | 7.9 Native automatic memory capture | T@bdb3ad08b4
- lost:  | gained: 
- The run belongs to the daemon: [-it-] {+the call at work+} goes on after the ...

### L1104 T | 7.9 Native automatic memory capture | T@62bd8d0f9b
- lost:  | gained: 
- The candidates come from the {+route's+} plain delivery read of ...

### L1121 T | 7.9 Native automatic memory capture | T@bdb3ad08b4
- lost:  | gained: 
- ... counted as a deletion, {+a route of the project is open,+} and unjudged memories remain, ...

### L1123 C2 | 7.9 Native automatic memory capture | C2@ae54f9813a
- lost:  | gained: one
- ... such as a content [-filter or-] {+filter,+} of an OpenCode run {+that the provider's content filter ended, or of one+} whose provider answered with ...

### L1129 C2 | 7.9 Native automatic memory capture | C2@bdb3ad08b4
- lost:  | gained: no
- ... of the project's memories, [-and-] at a part whose session's deletion did not [-count.-] {+count, and at a project with no open route.+}

### L1149 T | 7.9 Native automatic memory capture | T@77c83f082c
- lost:  | gained: 
- Both forms carry `lease` and the common [-envelope:-] {+envelope.+}

### L1153 C+ | 7.9 Native automatic memory capture | C+@816eb497d3
- lost: any | gained: eight five
- On a source's last attempt, the one after [-two-] {+two, five or eight+} recorded failures (before its [-pause)-] {+pause+} or [-any dispatch from-] its [-ninth on (before its-] abandonment), a memory whose ...

### L1158 T | 7.9 Native automatic memory capture | T@816eb497d3
- lost:  | gained: 
- ... pauses after its third {+or sixth+} recorded failure or is abandoned at its [-dispatch bound.-] {+ninth.+}

### L1161 T | 7.9 Native automatic memory capture | C+@34770675e8 T@816eb497d3 C-@4ecec05eee
- lost:  | gained: 
- ... paused after its third {+or sixth+} recorded failure, or abandoned at its [-dispatch bound-] {+ninth+} or when it expires; ...

### L1165 C+ | 7.9 Native automatic memory capture | C+@fc15120e6d
- lost:  | gained: `unavailable` 8.2
- Other submission states include `stale`, `pending`, `disabled`, [-and `store_failed`;-] {+`store_failed`, and, on an observational route (Section 8.2), `unavailable`;+} mismatched models and malformed envelopes are errors.

### L1176 C2 | 7.9 Native automatic memory capture | C2@842c776b7d
- lost:  | gained: any
- [-The-] {+In any other paragraph the+} widened sentence does not ...

### L1181 C2 | 7.9 Native automatic memory capture | C+@34770675e8 R@4ecec05eee C2@774783badd
- lost:  | gained: one
- A proposal that names `replaces`, `also_replaces`, or `contests`, [-and-] one whose replacement the ... released as a contest, {+and one already kept under the rule for a later statement (below),+} is stored as proposed ...

### L1182 C- | 7.9 Native automatic memory capture | C-@842c776b7d
- lost: `!` `.` `auto_inject` `duplicate_of` | gained: two each
- A widened quotation [-whose `duplicate_of` names a fact served on `auto_inject` with another text names-] {+can name+} the [-served-] fact of its own ... that holds the widened [-sentence,-] {+text word for word,+} up to its attribution ... edge whitespace, and closing [-`.` or `!`, or drops that link and is-] {+end marks (in each comparison of two+} stored [-as the user's own statement: the extractor matched the clause it quoted, and the whole sentence can say-] {+texts+} the [-opposite.-] {+whitespace before those marks goes with them).+}

### L1186 C- | 7.9 Native automatic memory capture | C-@842c776b7d
- lost: `!` `.` | gained: 
- ... before its sentence's closing [-`.` or `!`-] {+end mark+} ends after that mark for this rule.

### L1188 C2 | 7.9 Native automatic memory capture | C2@842c776b7d
- lost:  | gained: alone
- ... such as one that [-starts with-] {+is+} an inline code [-span,-] {+span alone,+} is stored as proposed.

### L1192 C- | 7.9 Native automatic memory capture | C-@842c776b7d
- lost: `!` `.` `auto_inject` `duplicate_of` | gained: 
- ... the join as after [-it; a joined memory whose `duplicate_of` names a fact served on `auto_inject` with another text names the served fact of its own delivery class (below) that holds the joined text word for word, up to its attribution label, edge whitespace, and closing `.` or `!`, or drops the link.-] {+it.+}

### L1193 C2 | 7.9 Native automatic memory capture | C2@842c776b7d
- lost: every | gained: 
- The joined memories then freeze {+as one memory+} under the rule [-below-] for [-memories that share-] a {+shared+} category and [-quotation, as one memory: a later replacement of it supersedes the whole joined statement, every sentence of it.-] {+quotation (below).+}

### L1210 T | 7.9 Native automatic memory capture | T@774783badd
- lost:  | gained: 
- A quotation [-that capture approves-] {+eligible for approval+} as the user's [-own-] statement {+or kept under the rule for a later statement (below)+} keeps its exact text ...

### L1213 C+ | 7.9 Native automatic memory capture | C+@842c776b7d
- lost:  | gained: `。` `！` `？` `｡` first first first once one one one one one one one without without
- ... any replacement target among [-them;-] {+them, and proposals of the user whose quotations are, once widened and without the whitespace around them, one whole paragraph with Japanese or Chinese text or one of `。`, `｡`, `！`, and `？` in it take one category first, that of the first of them with a replacement target or else of the first, while one with another replacement target keeps its own, and a quotation and the same words without their one closing end mark are one quotation here: the memory keeps the one that is whole statements under the statement rule, or else the longer;+} distinct replacement targets keep ...

### L1214 C- | 7.9 Native automatic memory capture | C-@842c776b7d C+@f33db02f65
- lost: `!` `.` without | gained: two except
- ... same target, when the {+duplicate+} rule for [-a source extracted without reference memories-] {+the failure stage of two+} (below) names one, or ... edge whitespace, and closing [-`.` or `!`,-] {+end marks,+} is a duplicate of ... is kept, whatever its [-class.-] {+class, except by a user's statement of another text (below).+}

### L1219 C+ | 7.9 Native automatic memory capture | C+@f33db02f65
- lost: none none one one | gained: two alone
- ... on `auto_inject` (below) is [-applied, and quotations joined into one statement carry-] {+applied;+} the {+final copy lookup at the failure stage of two alone reads the+} class {+behind+} that [-holds longest among them, or none when one of them carries none (below).-] {+rule.+}

### L1230 C2 | 7.9 Native automatic memory capture | C2@62bd8d0f9b
- lost:  | gained: none
- [-The-] {+A+} capture queue is shared ... a project and harness {+that name the same principal, or by those that name none,+} and any of their ...

### L1234 C- | 7.9 Native automatic memory capture | C-@33c196b292
- lost: `eidnara.jsonc` | gained: `memory.capture.status`
- The value is read from the {+daemon's+} user tier alone [-(the user's `eidnara.jsonc`):-] {+(below, at `memory.capture.status`):+} no user file gives ...

### L1267 C+ | 7.9 Native automatic memory capture | C+@521d664248 T@efdde66b39
- lost:  | gained: `Evidence: ` `FINDING` `REJECTED_APPROACH` `Rationale: ` `decision_kind` 8 each each every one without
- ... result: the search tool [-shows-] {+holds each field described here to 1,024 bytes without splitting+} a [-memory's-] {+UTF-8 character and shows the+} stored [-text,-] {+text of+} a {+finding (`decision_kind` `FINDING`) as one field, followed, for a nonempty rationale, by an `Evidence: `+} line [-feed,-] {+whose value is a field of its own; it shows a rejected approach (`REJECTED_APPROACH`) as a warning whose rejected strategy, reason, safer alternative if present,+} and {+trigger are each a field, followed, for a nonempty rationale, by a `Rationale: ` line whose value is a field of+} its {+own; for every other memory, including a pasted block, it shows the stored text and, if the+} rationale {+is nonempty, a line feed and the rationale, together+} as one [-field cut at 1,024 bytes.-] {+field.+}

### L1274 T | 7.9 Native automatic memory capture | T@34f2822152
- lost:  | gained: 
- The memory {+of a pasted block+} carries `decision_kind` `PASTED_TEXT`, a ...

### L1276 T | 7.9 Native automatic memory capture | T@d8fba31651
- lost:  | gained: 
- ... queue again under another [-session, as the messages a forked Pi session copies from its parent do:-] {+session:+} a job is one ...

### L1285 T | 7.9 Native automatic memory capture | T@34f2822152
- lost:  | gained: 
- The statement's rationale, which a search result shows [-as stored-] within its field, holds ...

### L1294 C+ | 7.9 Native automatic memory capture | C+@fc15120e6d
- lost:  | gained: 8.2 except
- A canonical reference carries [-`created_commit_seq`:-] {+`created_commit_seq`, except on an observational route (Section 8.2):+} publishing claim descriptors for ...

### L1296 T | 7.9 Native automatic memory capture | T@fc15120e6d
- lost:  | gained: 
- A compact row omits the sequence and [-revision.-] {+revision, and so does a canonical reference on an observational route.+}

### L1303 T | 7.9 Native automatic memory capture | T@816eb497d3
- lost:  | gained: 
- ... pauses for six hours; {+storing+} the pause [-ends with-] {+starts+} a fresh failure allowance.

### L1304 C+ | 7.9 Native automatic memory capture | C+@f33db02f65
- lost:  | gained: three without
- The [-failures-] {+sum of+} a [-source has-] {+source's+} recorded [-in-] {+failures and+} its [-current allowance select-] {+counted ends without an answer, taken modulo three, is its failure stage and selects+} the shape of its next request.

### L1305 C2 | 7.9 Native automatic memory capture | C2@f33db02f65
- lost: none | gained: 
- [-With none,-] {+At zero,+} the source is extracted ... ripe sources at that [-count,-] {+stage,+} beside the reference memories selected for the batch.

### L1306 T | 7.9 Native automatic memory capture | T@f33db02f65
- lost:  | gained: 
- [-After-] {+At+} one, it is extracted ...

### L1307 C+ | 7.9 Native automatic memory capture | C+@f33db02f65
- lost:  | gained: 4 8 each only
- [-After-] {+At+} two, it is extracted alone and its [-prompt-] {+prompt's `existing_memories`+} carries [-an empty `existing_memories`.-] {+only replaceable reference memories: in the order they were selected for the request, each is kept when fewer than 8 are kept and its content fits what the kept ones leave of 4 KiB.+}

### L1308 C2 | 7.9 Native automatic memory capture | C2@f33db02f65
- lost:  | gained: not
- Every target an answer to that request names {+that its prompt does not carry+} is [-released.-] {+released; a target it carries meets the same checks on the answer's links as at the earlier stages.+}

### L1309 C- | 7.9 Native automatic memory capture | C-@842c776b7d C+@f33db02f65
- lost: `!` `.` | gained: `duplicate_of` `replaces` no
- The daemon marks a frozen memory {+with no `replaces` or `duplicate_of` target+} a duplicate of a ... edge whitespace, and closing [-`.` or `!`;-] {+end marks;+} a whole user statement ...

### L1310 C2 | 7.9 Native automatic memory capture | C2@f33db02f65
- lost:  | gained: no no
- The daemon [-writes-] {+hands+} every other frozen memory {+that keeps no target to publication+} as a new row ... row it restates or [-corrects.-] {+corrects; if the lookup among the same reader's statement records finds an approved match under the rules below, publication writes no new fact for that memory.+}

### L1311 D | 7.9 Native automatic memory capture | D@f33db02f65
- lost:  | gained: 
- [-A memory frozen from that request keeps no `replaces`, `also_replaces`, or `contests` target, so it ends no live work in progress and records no contest.-]

### L1314 T | 7.9 Native automatic memory capture | T@816eb497d3
- lost:  | gained: 
- A new store owner clears pauses [-and resets failures-] only for unfinished, unprepared sources while preserving {+failure counts,+} dispatch counts and deadlines.

### L1317 T | 7.9 Native automatic memory capture | T@816eb497d3
- lost:  | gained: 
- [-Dispatches-] {+Recorded model/output failures+} are capped at nine per source across owners: [-a model/output failure on or after-] the ninth [-dispatch-] abandons the source.

### L1318 C+ | 7.9 Native automatic memory capture | C+@816eb497d3 T@919f27eb5b
- lost:  | gained: nine
- ... delay doubles with the {+dispatch+} count, and the refusal that [-reaches-] {+brings+} the [-ninth dispatch-] {+plan count to nine or more+} abandons the source with ...

### L1319 C+ | 7.9 Native automatic memory capture | C+@816eb497d3 C2@7e14c8ef89 T@919f27eb5b T@afb24390b6
- lost:  | gained: nine any
- [-A-] {+Any other+} Kernel conflict, [-which means-] {+for example where+} a target moved under the [-plan, the Kernel holds another receipt for the source,-] {+plan+} or a successor id ... the delay of its {+dispatch+} count, and [-the-] {+a+} conflict met [-on the ninth dispatch-] {+at a plan count of nine or more+} abandons it.

### L1320 T | 7.9 Native automatic memory capture | T@919f27eb5b
- lost:  | gained: 
- ... delay of the current {+dispatch+} count.

### L1322 T | 7.9 Native automatic memory capture | T@8bd2fd9e83
- lost:  | gained: 
- ... nothing for a message [-whose-] {+that a deletion of its+} session [-was deleted-] {+took+} since, also when that message was queued again.

### L1326 C2 | 7.9 Native automatic memory capture | C2@ab39af4d8b
- lost: first may need | gained: 
- ... harness or expire (`memory.capture`, [-above), and an abandoned lease may first need to expire.-] {+above).+}

### L1328 C2 | 7.9 Native automatic memory capture | C2@62bd8d0f9b
- lost:  | gained: none none
- ... `prepared`, `completed`, and `failed` [-source counts,-] {+counts of the sources from routes that name the same principal,+} or {+from routes that name none where the calling route names none, or+} `store_failed`.

### L1329 C+ | 7.9 Native automatic memory capture | C2@cb695dbdf8 C+@7a7600ad12 C+@f88a5d2a11 C+@54f4fc7b65 C+@78ac72c283
- lost:  | gained: `erase_project` `memory.capture` `session.delete` 7.17 7.20 neither
- Abandoned sources count as `failed`, not [-`pending`.-] {+`pending`, but for those that the user dropped, that a `session.delete` ended, that an `erase_project` abandoned (Section 7.17) or that the restore of an archived project abandoned (Section 7.20), which count as neither, as the record of a refused message does (`memory.capture`, above).+}

### L1331 C2 | 7.9 Native automatic memory capture | C2@cfc9d61ee6
- lost: only | gained: 
- `memory.auto_capture` [-is user-only and-] defaults to true.

### L1333 C+ | 7.9 Native automatic memory capture | C+@cfc9d61ee6
- lost:  | gained: `memory.auto_capture`
- A project tier may only turn [-`memory.enabled` or-] {+`memory.enabled`,+} `memory.auto_promote` {+or `memory.auto_capture`+} off: over a user-tier ...

### L1334 C+ | 7.9 Native automatic memory capture | C2@f487efc903 C+@cfc9d61ee6 C+@edfd2077ce
- lost: both | gained: `$serde_json::private::RawValue` `memory.auto_capture` `memory.auto_promote` `memory.enabled` any without
- ... is no regular file, [-or-] is a link that its tier does not [-follow),-] {+follow, is+} or {+lies below a link without a target, or holds at any depth an object with the key `$serde_json::private::RawValue`, which this daemon refuses), or+} whose path or link's ... be looked up, turns [-both-] {+`memory.enabled`, `memory.auto_promote` and `memory.auto_capture`+} off for every route ...

### L1337 C+ | 7.9 Native automatic memory capture | C+@eb59580494
- lost: only | gained: `source_capture.enabled` alone can
- [-The user-only-] `memory_reviewer.enabled` (default [-false)-] {+false), which the user tier alone turns on and a project tier can turn off for its project,+} also turns [-it-] {+`source_capture.enabled`+} on, together with `contradiction_candidates.enabled`, ...

### L1339 C+ | 7.9 Native automatic memory capture | C+@7e14c8ef89
- lost:  | gained: `kind` `metadata.marker` `user` 7.9 no no
- ... each absent or `false`, {+that are no line comment (section 7.9)+} and {+that, in a `user` message, no plugin marked with a `metadata.marker` that has a `kind`, and+} it admits those of ...

### L1340 C+ | 7.9 Native automatic memory capture | C+@34770675e8
- lost:  | gained: `"userTyped": false` `typedLine` no no
- ... not a `user` message, {+and a row whose `typedLine` is no nonempty string or stands beside no `"userTyped": false`,+} contributes no source and ...

### L1341 C+ | 7.9 Native automatic memory capture | C+@62bd8d0f9b
- lost: never | gained: 7.2 no no
- ... and `memory.enabled` both permit [-it, and a session-] {+it; no pass+} marked `is_subagent` [-never-] {+captures, and no pass whose route names a principal (Section 7.2)+} captures.

### L1365 C+ | 7.9 Native automatic memory capture | C+@842c776b7d
- lost:  | gained: `*` `_` `か` `吗` `嗎` not
- ... `﹖`; the list is [-finite) and-] {+finite),+} does not start with a [-backtick.-] {+backtick, and does not close on `か`, `吗`, or `嗎`, with whitespace, `*`, `_`, and terminators (listed above) behind it aside, since a full stop closes a question in Japanese and Chinese too.+}

### L1376 C- | 7.9 Native automatic memory capture | C-@842c776b7d
- lost: `!` `!` `.` `.` neither nor | gained: no
- When the quotation ends in [-neither `.` nor `!`,-] {+no end mark,+} the comparison at each occurrence includes one [-`.` or `!`-] {+end mark+} that directly follows it, ...

### L1383 C+ | 7.9 Native automatic memory capture | C+@774783badd
- lost:  | gained: `lead` every every not not
- ... speaker or to none, {+does not hold the words of a fact of the message kept under the rule for a later statement (below) at every place the message has them, does not stand within those words at every place the message has the `lead`,+} and fits 2,048 bytes ...

### L1384 C+ | 7.9 Native automatic memory capture | C+@774783badd
- lost: neither | gained: `typed_before`
- [-An-] {+In an+} extractor's answer [-names neither:-] a [-`stands_alone` or-] {+`stands_alone`,+} `lead` {+or `typed_before`+} member of [-an extraction-] {+a+} proposal is read as ...

### L1397 T | 7.9 Native automatic memory capture | T@afb24390b6
- lost:  | gained: 
- ... statement of the user [-ends-] {+ends, supersedes, or retires+} it (below), within the ...

### L1398 C2 | 7.9 Native automatic memory capture | C2@62bd8d0f9b
- lost:  | gained: may one
- ... a fact served on [-`auto_inject`,-] {+`auto_inject` (on a route that names a principal, one that may be replaced there),+} after the links of ...

### L1401 C- | 7.9 Native automatic memory capture | C-@7e14c8ef89
- lost: `reconciliation_conflict` | gained: nothing
- ... source under other bytes [-is `reconciliation_conflict`;-] {+completes it too+} and {+writes nothing; and+} a decoded plan with ...

### L1404 C2 | 7.9 Native automatic memory capture | C2@afb24390b6
- lost: nothing | gained: 
- ... stored in the same [-way and changes nothing:-] {+way, but+} such a fact is never the user's statement.

### L1405 C+ | 7.9 Native automatic memory capture | C+@09db2e7af0 C+@7a7600ad12
- lost:  | gained: `erase_decision` `erase_project` 7.16 7.17
- ... it is refused as [-`invalid_input`.-] {+`invalid_input`; an `erase_decision` and an `erase_project` change rows of the domain as Sections 7.16 and 7.17 state.+}

### L1407 C+ | 7.9 Native automatic memory capture | C+@09db2e7af0 C+@7a7600ad12
- lost:  | gained: `erase_project` 7.16 7.17
- ... correction supersedes or retires [-it.-] {+it, or an erase or an `erase_project` retires it (Sections 7.16 and 7.17).+}

### L1409 C2 | 7.9 Native automatic memory capture | C2@62bd8d0f9b
- lost:  | gained: alone unless
- ... either attempt and stays [-uncounted.-] {+uncounted, unless its route names a principal and the fact stands under the project alone.+}

### L1410 C2 | 7.9 Native automatic memory capture | C2@afb24390b6
- lost: either no | gained: 
- ... each such fact the {+frozen+} plan names as a ... fact that is itself [-labeled; live work in progress that the plan names is ended in either attempt (below), since ending it needs no approval.-] {+labeled.+}

### L1413 C- | 7.9 Native automatic memory capture | C-@842c776b7d C-@774783badd
- lost: `duplicate_of` `lasting` `lifetime` `unsettled` two both can may no | gained: first
- [-A proposal that names `duplicate_of` writes no fact, with two exceptions, may still record a contest through the fact it duplicates, and can settle a contest when it is the user's word-for-word statement of a contested fact and the statement's own `lifetime` is `lasting`, `unsettled`, or absent, under the conditions below (both below):-] {+The first exception:+} a user's statement that ...

### L1414 C2 | 7.9 Native automatic memory capture | C2@842c776b7d
- lost: second | gained: third
- [-A second exception-] {+The third+} keeps a user's words ...

### L1421 C+ | 7.9 Native automatic memory capture | C2@dceebcec97 C+@027f3421b5
- lost:  | gained: 7.2 alone one
- ... m0 holds the live, [-project-scoped,-] positive-category facts visible on [-`auto_inject`,-] {+`auto_inject` that are kept for the project and, on a route that names a principal, those kept for that principal alone (Section 7.2),+} selected newest first until ... from that session's own [-messages.-] {+messages, with one exception.+}

### L1422 T | 7.9 Native automatic memory capture | T@dceebcec97
- lost:  | gained: 
- Where [-it is there,-] the block is {+there, it is+} the last section of ...

### L1423 C+ | 7.9 Native automatic memory capture | C+@a7420be9db
- lost:  | gained: two
- The Pi plugin reads [-it-] {+the profile and the memory+} by [-that place,-] {+these places,+} and writes m0 without [-it-] {+the two+} into Pi's session file when it folds.

### L1427 C2 | 7.9 Native automatic memory capture | C2@027f3421b5
- lost:  | gained: alone
- ... replacement and day in [-it;-] {+it and the words that say it is kept for the route's principal alone;+} a `NAMED_FILES` line's digest covers its path alone.

### L1428 C+ | 7.9 Native automatic memory capture | C+@a90cd67be2
- lost:  | gained: `CHANGED_SINCE_STATED`
- A synthetic line such as [-`ALSO_IN_MEMORY`-] {+`ALSO_IN_MEMORY`, `CHANGED_SINCE_STATED`+} or `CHANGED_DOCS` enters none of it.

### L1431 C- | 7.9 Native automatic memory capture | C-@06ea250745
- lost: 0 | gained: unless
- ... changes only a minute [-that ends-] {+at+} the {+end of the+} statement's own text [-keeps m0.-] {+leaves the line's digest unchanged unless a contest or replacement mark follows it in the text the digest takes.+}

### L1441 T | 7.9 Native automatic memory capture | T@5972eccf45
- lost:  | gained: 
- Turning memory [-off,-] {+off by+} a {+route's configuration, a+} move to another project, ...

### L1450 C2 | 7.9 Native automatic memory capture | C2@62bd8d0f9b
- lost:  | gained: one
- ... Kernel domain `block-order`, scoped {+as its memory is, or+} to the [-project,-] {+route's principal where a route that names one finds the memory gone,+} with source kind `block_order_judge`, ...

### L1458 C+ | 7.9 Native automatic memory capture | C+@7a7600ad12
- lost:  | gained: `erase_project` 7.17
- The daemon alone writes and changes the [-domain:-] {+domain, including when it takes rows in an `erase_project` (Section 7.17):+} a `kernel.commit` operation that ...

### L1460 C2 | 7.9 Native automatic memory capture | C2@9bea264d29
- lost: one | gained: first
- [-A block's last line, before its closing tag, is one fixed sentence: it-] {+The first+} says that the lines ...

### L1461 T | 7.9 Native automatic memory capture | T@9bea264d29
- lost:  | gained: 
- The [-sentence-] {+line+} is charged to the ...

### L1463 C2 | 7.9 Native automatic memory capture | C2@9bea264d29
- lost:  | gained: alone can first
- A session replays the m0 an earlier build [-composed-] {+composed, whose last line can hold the first sentence alone,+} until its next recomposition, ... composes ends with the [-sentence.-] {+line.+}

### L1464 C2 | 7.9 Native automatic memory capture | C2@06ea250745
- lost:  | gained: any
- ... in progress opens with [-the-] {+its handle (the+} fact's id {+or its number in the block), then any contest, replacement or recorded-time mark, then a colon+} and a [-colon.-] {+space.+}

### L1465 C+ | 7.9 Native automatic memory capture | C+@06ea250745 C+@a90cd67be2
- lost:  | gained: `CHANGED_DOCS` `CHANGED_SINCE_STATED`
- ... those lines, and a [-`NAMED_FILES`-] {+`NAMED_FILES`, `ALSO_IN_MEMORY`, `CHANGED_DOCS`+} or [-`ALSO_IN_MEMORY`-] {+`CHANGED_SINCE_STATED`+} line takes none.

### L1467 T | 7.9 Native automatic memory capture | T@06ea250745
- lost:  | gained: 
- The budget charges each numbered line its {+mark and its+} text without the number, ...

### L1470 T | 7.9 Native automatic memory capture | T@06ea250745
- lost:  | gained: 
- ... a numbered row's id [-and-] {+apart from+} its [-text apart,-] {+mark and text,+} so a `NUMBERED_BLOCK` that ...

### L1481 T | 7.9 Native automatic memory capture | T@54de8f1f33
- lost:  | gained: 
- [-A project with-] {+Where the route reads+} no memory row and no named-file [-row lists nothing;-] {+row, nothing is listed;+} the beginning is the ...

### L1489 C+ | 7.9 Native automatic memory capture | C+@34770675e8
- lost: not | gained: `typedLine` neither
- ... also reads the row's [-`userTyped`,-] {+`userTyped` and `typedLine`, neither of+} which the recorder [-does not):-] {+reads):+} a part that opens ...

### L1508 C- | 7.9 Native automatic memory capture | C-@54de8f1f33
- lost: `named_file_use` `session` `source` `used_ms` | gained: 
- ... the Kernel domain `named-files`, [-scoped to the project,-] with source kind [-`named_file_recorder`, whose summary is the path and whose rationale holds `source` (`named_file_use`), `session`, and `used_ms`, the time of the pass.-] {+`named_file_recorder`.+}

### L1509 C2 | 7.9 Native automatic memory capture | C2@54de8f1f33
- lost:  | gained: one
- Its id derives from the project, the {+route's principal where it names one, the+} session, and the path, ...

### L1514 T | 7.9 Native automatic memory capture | T@75be92c08c T@54de8f1f33
- lost:  | gained: 
- ... before a `session.delete` that {+passes the check under the capture gate and that+} its write follows, also when [-the-] {+that+} delete ends partway, a session id {+or a principal's name that+} the redaction would rewrite, ...

### L1518 C+ | 7.9 Native automatic memory capture | C+@7a7600ad12
- lost:  | gained: `erase_project` 7.17
- The daemon alone writes and changes the [-domain:-] {+domain, including when it takes rows in an `erase_project` (Section 7.17):+} a `kernel.commit` operation that ...

### L1520 C2 | 7.9 Native automatic memory capture | C2@5f3d5bc5f2
- lost:  | gained: none
- A pass reads the newest records {+that are kept for its route's principal, or for the project on a route that names none,+} under the read's row ...

### L1548 C2 | 7.9 Native automatic memory capture | C2@06ea250745
- lost:  | gained: none
- ... as the user's statement [-ends with-] {+takes+} ` [-[<time>]`,-] {+[<time>]` behind its line's handle,+} the UTC minute of ... commit log in one [-statement-] {+query+} for the [-pass.-] {+pass; a fact of the session's own that stands in the block behind a summary (above) takes none.+}

### L1550 C- | 7.9 Native automatic memory capture | C-@06ea250745
- lost: `eidnara_search` `stated <day>` no no no no one second | gained: without
- [-A statement shown with its contest already carries the day it was first recorded, as `stated <day>`, and takes no second mark, a-] {+An otherwise unmarked+} statement whose {+first+} commit [-the log holds-] {+has+} no time [-for,-] {+in the log+} or [-that names a commit-] {+is+} later than the [-one-] {+commit+} that wrote its [-row, takes no mark and-] {+row+} keeps its [-rendered line, the two-span-] line {+without a mark, including its two spans+} when its rationale holds a [-`lead`, the facts carry the mark also when the budget then admits no line of the element, and `eidnara_search` shows no such mark.-] {+`lead`.+}

### L1554 T | 7.9 Native automatic memory capture | T@06ea250745
- lost:  | gained: 
- ... also sets, that a [-`User stated` line that ends with a-] time in [-square-] brackets {+behind a `User stated` line's handle is when it+} was [-recorded then,-] {+recorded,+} at or after the ...

### L1566 C+ | 7.9 Native automatic memory capture | C+@a90cd67be2
- lost:  | gained: `CHANGED_SINCE_STATED`
- ... last element of the [-block,-] {+block but for `CHANGED_SINCE_STATED`,+} so the element is paid for inside `memory.injection_budget_tokens`.

### L1578 C+ | 7.9 Native automatic memory capture | C+@6f5e80eb5e
- lost:  | gained: two alone each no no none one one
- ... than common English function [-words)-] {+words; a stretch of Japanese or Chinese letters (kana, bopomofo, an ideograph, or a mark that repeats one), which are written with no space between two words, is no part of such a run+} and {+ends the run beside it, and in its place each pair of its neighbouring letters is+} a {+content word, less the pairs of hiragana alone, so one such letter by itself gives none; Thai, Lao, Khmer and Burmese text, which is written so too, gives its runs as other text does) and a+} replaced memory the host ...

### L1579 C- | 7.9 Native automatic memory capture | C-@f2836c297c
- lost: `auto_inject` | gained: `explicit_search` `quarantined` `rejected` no
- ... tool, is not served {+as approved+} on [-`auto_inject`,-] {+`explicit_search`, has no current `rejected` or `quarantined` mark of its own,+} and states the replaced ...

### L1613 C2 | 7.9 Native automatic memory capture | C2@34770675e8 R@4ecec05eee C2@774783badd
- lost:  | gained: any neither
- ... not provide becomes no [-contest.-] {+contest, and neither does a later statement or any target that the rule for a later statement releases (below).+}

### L1617 C- | 7.9 Native automatic memory capture | C-@afb24390b6
- lost: `replaces` any each | gained: `current_work` unless
- A whole statement of the user [-of any class that names-] {+ends the+} live work in progress [-as-] its {+frozen plan names under+} `replaces` [-target,-] or [-as an `also_replaces` target beside a `replaces` target it keeps, ends it: a remark-] {+`also_replaces`, unless+} that {+plan classes+} the [-work is finished, a cancellation,-] {+statement `current_work`+} and [-a newer plan each do.-] {+the Kernel accepts its approval.+}

### L1618 C2 | 7.9 Native automatic memory capture | C2@afb24390b6
- lost:  | gained: not not
- Lines capture appends to the [-statement's-] stored text [-leave that judgment as it is, since it reads-] {+do not change whether+} the [-quotation.-] {+quotation is a whole statement, but a fact whose stored text keeps such a line is not eligible for approval.+}

### L1621 T | 7.9 Native automatic memory capture | T@afb24390b6
- lost:  | gained: 
- ... a cancelling `request` are [-labeled-] {+labeled,+} and a newer plan classed `current_work` [-is the live work in progress when-] {+whose approval+} the Kernel [-accepts its approval, and-] {+refuses is+} a labeled [-fact when it refuses.-] {+fact.+}

### L1637 C2 | 7.9 Native automatic memory capture | C2@774783badd T@afb24390b6
- lost: each | gained: once
- ... so the rule below [-shows it-] no longer [-than until-] {+shows it once a commit ends+} the work in progress [-is ended, contested,-] or [-settled, each of which supersedes the fact.-] {+replaces it with a newer plan.+}

### L1638 T | 7.9 Native automatic memory capture | T@774783badd
- lost:  | gained: 
- ... writes, and a target {+that+} the commit replaced, retired, {+settled,+} or [-settled-] {+recorded a repeat on+} is passed over.

### L1647 C2 | 7.9 Native automatic memory capture | C2@90e2b6da20
- lost: nothing | gained: 
- A later {+eligible+} contest by another fact ... and names that newer [-fact, and a contest by the fact already named writes nothing.-] {+fact.+}

### L1649 C- | 7.9 Native automatic memory capture | C-@842c776b7d
- lost: `!` `.` | gained: 
- ... whitespace and one closing [-`.` or `!`-] {+end mark with the whitespace before it+} are dropped.

### L1655 C- | 7.9 Native automatic memory capture | C-@06ea250745
- lost: `<project-memory>` `<statement> (stated <date>; it replaces a value recorded <date> that the user had not stated)` every no none nothing | gained: cannot
- The [-`<project-memory>` block renders a statement whose rationale holds the record as `<statement> (stated <date>; it replaces a value recorded <date> that the user had not stated)` on every pass that shows no contest of the statement, a pass whose Kernel serves the contesting fact no longer among them, the-] dates [-being-] {+are+} the UTC days [-on which-] {+of+} the statement's first commit and the commit `recorded_seq` [-names were recorded, `unknown date` when-] {+names, respectively; a date+} the [-commit-] log [-holds none-] {+cannot supply+} or [-the record names-] a [-commit-] {+sequence+} later than the row's [-own;-] {+own commit gives `unknown date`, and+} a record of another shape [-marks nothing.-] {+gives no replacement mark.+}

### L1657 C- | 7.9 Native automatic memory capture | C-@06ea250745
- lost: `<project-memory>` two two | gained: any both
- The [-`<project-memory>` block renders-] {+text of+} a {+capture+} statement whose rationale holds a `lead` [-as-] {+reads+} `User stated: <lead> […] [-<quotation>`:-] {+<quotation>` in the block, with `[…]` between the+} two spans of one [-message, the mark `[…]` separating them,-] {+message+} whether or not [-the message holds-] text {+stood+} between [-the two;-] {+them;+} the stored summary is `User stated: <quotation>`, and [-the contest, replacement, and recorded-time forms wrap-] {+any mark on+} the [-two-span text.-] {+line precedes both spans.+}

### L1658 C- | 7.9 Native automatic memory capture | C-@774783badd C-@06ea250745
- lost: `<project-memory>` `<statement> (stated <date>; contested <date> by <fact id>: "<excerpt>")` `unknown date` none | gained: first second
- The [-`<project-memory>` block renders a contested statement as `<statement> (stated <date>; contested <date> by <fact id>: "<excerpt>")`, the dates being-] {+first date is+} the UTC [-days-] {+day+} on which the statement's first commit {+was recorded,+} and the [-newest contest's commit were recorded, `unknown date` when-] {+second+} the [-commit log holds none or-] {+UTC day on which+} the [-record names a-] commit [-later than-] {+that wrote+} the [-row's own.-] {+contested fact's row was recorded.+}

### L1660 T | 7.9 Native automatic memory capture | T@efdde66b39
- lost:  | gained: 
- ... id leads to the [-full text through `eidnara_search`.-] {+fact's result in the plugins' `eidnara_search`, subject to its search field bound.+}

### L1661 C2 | 7.9 Native automatic memory capture | C2@90e2b6da20
- lost: not | gained: neither nor
- ... while that read serves [-the fact:-] {+a+} live, [-not hidden, and-] {+nonhidden fact+} of normal [-sensitivity.-] {+sensitivity whose governing disposition at that snapshot is neither stale nor disputed.+}

### L1662 T | 7.9 Native automatic memory capture | T@90e2b6da20
- lost:  | gained: 
- A [-labeled-] {+stale or disputed+} fact, [-such as an assistant's report, is served there;-] a fact a disposition ...

### L1665 C2 | 7.9 Native automatic memory capture | C2@dceebcec97
- lost: one | gained: 
- ... whose message recorded it [-included: the excerpt is the one text from a session's own messages that its block carries,-] {+included,+} because that session's observation ... a fold while the [-statement, which came from another session,-] {+statement+} stays in its block.

### L1666 C2 | 7.9 Native automatic memory capture | C2@dceebcec97 C2@62b482c810
- lost: every neither nor | gained: 
- The session whose message made the statement [-is delivered neither-] {+gets+} the statement [-nor-] {+and+} its [-contest, as with every fact captured from-] {+visible contest together where+} its [-own messages.-] {+block admits the statement by the rule above, also where the answer serves that message beside a segment.+}

### L1667 C- | 7.9 Native automatic memory capture | C-@90e2b6da20
- lost: `Contested by <fact id>` cannot | gained: 
- ... of that fact's served [-text; when the contesting fact cannot be read, the line is `Contested by <fact id>` and a note says so.-] {+text.+}

### L1676 C2 | 7.9 Native automatic memory capture | T@8f4363d8c5 C2@3da6638898
- lost: neither | gained: 
- ... and state for a [-fact, and neither route selects facts by class or by approval.-] {+fact.+}

### L1677 C- | 7.9 Native automatic memory capture | C-@842c776b7d
- lost: `!` `.` | gained: 
- ... whitespace and its closing [-`.` or `!`,-] {+end marks,+} which names it under ...

### L1678 T | 7.9 Native automatic memory capture | T@842c776b7d
- lost:  | gained: 
- [-A user statement of another text that-] {+Otherwise, when it+} names a contested fact under [-`duplicate_of`-] {+`duplicate_of`, it+} is stored as its ...

### L1679 C+ | 7.9 Native automatic memory capture | C+@f33db02f65
- lost: without | gained: two no
- ... it; a `current_work` repeat [-extracted without reference memories-] {+left with no target at the failure stage of two+} takes that link only ...

### L1682 C+ | 7.9 Native automatic memory capture | C+@09db2e7af0 C+@7a7600ad12
- lost:  | gained: `erase_decision` `erase_project` 7.16 7.17
- ... on an approval, answers [-`invalid:admission_policy`.-] {+`invalid:admission_policy`, but for an `erase_decision` (Section 7.16) or an `erase_project` (Section 7.17).+}

### L1685 C- | 7.9 Native automatic memory capture | C-@99528c8245
- lost: `<new-user-profile>` `<project-memory>` 0 0 1 neither no nor | gained: 
- [-False composes m0 with neither the `<project-memory>` nor the user-profile block and m1 with no `<new-user-profile>` delta, and turning it off rebuilds m0, while explicit-] {+Explicit+} search and capture are [-unchanged-] {+unchanged,+} and the history summarizer ...

### L1686 C+ | 7.9 Native automatic memory capture | C+@8bd2fd9e83
- lost:  | gained: 7.9
- Session deletion fences publication and removes {+the+} queued [-sources;-] {+sources it takes under Section 7.9;+} committed memories remain project-owned.

### L1689 C2 | 7.9 Native automatic memory capture | C2@cb695dbdf8 C2@7e14c8ef89 C2@eea4d6fb04
- lost: only | gained: each first no once third
- [-Pi's status line shows pending or unconfirmed capture;-] {+Of a failed extraction, whose sources the daemon gives out again, each tells its user once in a process, whatever the project and also where the opening of a session began the drain, with the kind of cause: Pi, where it has a UI, at the first, and+} OpenCode [-warns only when-] {+at the third since+} a [-checkpoint or-] drain [-fails.-] {+of the project last ended with no work left.+}

### L1694 C+ | 7.9 Native automatic memory capture | C+@62bd8d0f9b
- lost:  | gained: 7.2 no
- ... the session is primary, {+the pass's route names no principal (Section 7.2),+} and the request's serializer ...

### L1814 C2 | 7.9 Native automatic memory capture | C2@5da9ad248d
- lost:  | gained: both
- ... `object_id`; retiring either stays [-open.-] {+open, and the fold and the retirement are both subject to what a route that names a principal is refused (above).+}

### L1817 C2 | 7.9 Native automatic memory capture | C2@5da9ad248d
- lost:  | gained: alone
- After the check of the replaced fact's user [-authority,-] {+authority and, on+} a {+route that names a principal, of whether the fact stands under the project alone (above), a+} replaced fact on a ...

### L1821 T | 7.9 Native automatic memory capture | T@5da9ad248d
- lost:  | gained: 
- ... disposition on it stay [-open.-] {+open, but for what a route that names a principal is refused (above).+}

### L1830 C- | 7.9 Native automatic memory capture | C-@75be92c08c
- lost: `session.delete` | gained: 
- {+A+} `session.delete` [-holds-] {+that passes+} the [-same-] {+check under the capture+} gate [-and-] retires the session's place ... task handed off before [-a `session.delete` of its session,-] {+that delete+} or while it holds the [-gate,-] {+gate+} writes nothing after it, ...

### L1836 T | 7.9 Native automatic memory capture | T@97b6cc11e0
- lost:  | gained: 
- ... nothing, and a `session.delete` {+served+} on a route of ...

### L1845 C+ | 7.10.1 Per-session admission and `session_busy` | C+@7d01f26486
- lost: first | gained: 7.2 once
- [-The daemon admits-] {+Once+} a transform pass {+has passed the check of Section 7.2, the daemon admits it+} through its global [-admission first;-] {+admission;+} a pass the global ...

### L1853 C- | 7.10.1 Per-session admission and `session_busy` | C-@5b43f5f59e
- lost: `authority_transform_page_in_progress` `session_busy` | gained: neither nor
- A [-paged pass refuses a concurrent unpaged pass of the same session with `authority_transform_page_in_progress` before that pass reaches the lane, and a-] waiting unpaged pass [-is refused the same way-] {+checks again+} when it activates [-if-] {+and neither discards+} a [-page stream of its session-] {+collection that+} began [-staging-] while it [-waited; so while the waiting place is held by a paged pass,-] {+waited nor runs alongside+} a [-further unpaged pass receives-] {+page series+} that [-error rather than `session_busy`.-] {+would have refused it before the lane.+}

### L1863 C+ | 7.10.2 `transform.boundary` | C+@80417dae2d
- lost: any | gained: `before_sequence` `session_id`
- ... a field named `v`, {+a missing, non-string+} or [-failing any of these rules,-] {+blank `session_id`, or an invalid `before_sequence`+} answers [-the-] `invalid_params` [-error.-] {+before the route is checked.+}

### L1865 C+ | 7.10.2 `transform.boundary` | C+@80417dae2d
- lost:  | gained: `session_unresolved`
- A consumer MUST treat any error answer, including [-`unrecognized_request_shape`,-] {+`unrecognized_request_shape` and `session_unresolved`,+} as a declined discovery, ...

### L1871 C2 | 7.10.2 `transform.boundary` | C2@763569c599 C2@a271ad8363
- lost: never no one | gained: 
- ... rendered boundary is never [-listed, so a correct consumer never declares one; a daemon that holds no coverage answers an empty page.-] {+listed.+}

### L1890 T | 7.10.3 The `transform` request | T@f5f554ed33
- lost:  | gained: 
- ... paired with the entry, [-a-] typed [-line-] {+text+} or nothing, else the ... than the stored text, [-a-] typed [-line-] {+text+} that differs or nothing, ...

### L1891 T | 7.10.3 The `transform` request | T@34770675e8
- lost:  | gained: 
- `false` is the member's only [-value;-] {+value, and+} the plugin never sends [-`true` or the typed line, and-] {+`true`;+} a row that carries ...

### L1892 C+ | 7.10.3 The `transform` request | C+@34770675e8 C+@f487efc903
- lost: no | gained: `typedAt` `typedAt` `typedLine` `userTyped` none
- [-The member-] {+None of `userTyped`, `typedLine` and `typedAt`+} enters [-no-] {+a+} source-unit digest, memo key, cache key or model [-input;-] {+input as a member, and `typedAt` is+} the {+revision of the row's source units where it is the earlier time; the+} client's whole-row history digest ... transform page digest cover [-it-] {+them+} as they cover every key of a row.

### L1903 C+ | 7.10.3 The `transform` request | C+@ae54f9813a
- lost:  | gained: `details` one
- A row holds the message the handler [-returned.-] {+returned, but for the `details` of one that the walk refuses.+}

### L1905 C- | 7.10.3 The `transform` request | C-@34770675e8 C+@f487efc903
- lost: `parentId` `type` `type` `userTyped` `userTyped` 7.9 any | gained: `"userTyped": false` `typedAt` `typedLine` `typedLine` `typedLine` `user` no not not without without
- [-The daemon reads `type`, `parentId`, and `userTyped` for source capture, `userTyped` for the summarizer's lift evidence, which takes no text of a row that carries the member, with any value, as the user's, and `type` for failed-command facts (section 7.9): a-] {+A+} row without `type` or ... a value other than [-`false`,-] {+`false`+} or stands beside a ... role is not `user`, {+a row whose `typedLine` is not a nonempty string or stands beside no `"userTyped": false`, and a row whose `typedAt` is no such integer or stands beside a message whose role is not `user`,+} contributes no source and ... adapter refusal, and the {+lift evidence reads a row with such a `typedLine` as it reads the row without it; the+} text of a row ... admitted as untrusted repository [-text.-] {+text, with or without a `typedLine`, the line's own bytes included.+}

### L1906 C- | 7.10.3 The `transform` request | C-@34770675e8 C-@f487efc903
- lost: three no | gained: `typedAt` `typedLine` `typedLine` five first neither
- None of the [-three-] {+five+} members enters the CK ... row that carries the [-member,-] {+member; of a `typedLine` that the lift evidence reads, the line's length in bytes on the row's first text block;+} and the daemon serializes [-no such mark);-] {+neither);+} a recipe matches whole ... a row's `type`, `parentId`, {+`userTyped`, `typedLine`,+} and [-`userTyped`-] {+`typedAt`+} can decide whether an ...

### L1924 T | 7.10.3 The `transform` request | T@7d01f26486
- lost:  | gained: 
- ... edge; absent means no [-switch-] {+switch.+}

### L1942 C2 | 7.10.3 The `transform` request | C2@34770675e8
- lost:  | gained: alone alone first nothing one only
- ... guarantee too, in one [-direction:-] {+direction for+} a {+whole row: a+} record that holds another ... out of the user's [-words,-] {+words (for the lift evidence alone, one whose nonempty start of the stored text opens the row's first text block takes out only what stands behind that start),+} and no record puts one [-back,-] {+back (for the lift evidence alone, a later record that holds such a start puts back that start and nothing behind it),+} since a record that ...

### L1945 C2 | 7.10.3 The `transform` request | C2@1a71686c21 C2@85fe7f3336
- lost:  | gained: alone cannot without without
- ... a hash of the [-message),-] {+message, which the daemon alone takes and which on a route whose list names a tool, is invalid or cannot be read is made without what the message holds of a transient result or of a transient given file and without the parts of a summary that OpenCode made itself),+} leaving out only a ...

### L1949 C- | 7.10.3 The `transform` request | C-@a271ad8363
- lost: `boundary` | gained: not only
- [-A message's-] {+Only this+} ordinal [-is the daemon's: the head of a window with a non-null `boundary` takes-] {+and+} the [-declared segment's-] {+matching+} end [-ordinal,-] {+identity are proved, not the synthetic message's content;+} each later non-synthetic message {+takes+} the next integer; with ...

### L1956 C+ | 7.10.3 The `transform` request | C+@68f63b551b
- lost:  | gained: `boundary` without
- ... as the consumer counts [-them),-] {+them, without+} the {+message that `boundary` names, since a segment covers it), the+} window ends at the ...

### L1966 C+ | 7.10.3 The `transform` request | C+@68f63b551b
- lost: alone | gained: 7.9 no no no only
- ... transform has been observed, {+gives no message the mark of a pause before the current prompt, records no named file (Section 7.9),+} and [-takes `mid_turn` alone-] {+holds no pass back+} for [-whether the turn-] {+a tool call that+} waits for {+its result, since that call stands behind the window; `mid_turn` says only that+} a [-tool.-] {+turn is under way.+}

### L1967 C2 | 7.10.3 The `transform` request | C2@a271ad8363
- lost:  | gained: not
- ... selected message that is [-there.-] {+there, or from a window that reaches the last number of the run's range, or behind a message that the run does not read and that stands under a number of that range.+}

### L1968 C- | 7.10.3 The `transform` request | C-@a271ad8363
- lost: `null` 4 7.10 not | gained: nothing one
- Where the [-resolution-] {+last number+} of [-Section 7.10.4 is a revert, with a declared segment or with `null`, or where-] the [-session's newest history-] {+rendered+} segment [-ends on-] {+or of+} a [-message that is not-] {+later one lies behind the window's last number, and nothing+} in the [-window,-] {+window speaks against that segment, as its end message under another number does,+} the daemon under Eidnara's ...

### L1986 C- | 7.10.4 Outcomes and errors | C-@a271ad8363
- lost: 5 7.10 | gained: `boundary` `null`
- The declared segment is older than the rendered [-boundary and the rendered boundary's message-] {+boundary, or `boundary`+} is [-in the window:-] {+`null` and+} the [-daemon slices-] {+session holds coverage:+} the window [-at that message and serves-] {+shows messages ahead of+} the [-rest (a stale slice);-] {+rendered segment's end, and+} the [-consumer's coordinates are unchanged (Section 7.10.5).-] {+daemon asks whether that segment stands in it.+}

### L1987 C2 | 7.10.4 Outcomes and errors | C2@a271ad8363
- lost: not | gained: no
- [-The declared-] {+A+} segment [-is older and-] {+at or below+} the rendered [-boundary's-] {+boundary stands where its end+} message is [-not-] in the [-window: a revert through-] {+window under+} the [-declared segment.-] {+segment's own number and no message ahead of it there is unknown.+}

### L1988 C2 | 7.10.4 Outcomes and errors | C2@a271ad8363
- lost: every | gained: may one
- [-The pass defers with-] {+With+} a [-pending reconcile and serves every window message after the-] declared [-segment's end message, and a later pass removes-] {+segment,+} the [-history after-] {+end message of+} the [-declared segment and folds again.-] {+rendered one may also stand ahead of its number.+}

### L1989 C- | 7.10.4 Outcomes and errors | C-@a271ad8363
- lost: `boundary` `null` | gained: 
- [-`boundary` is `null` and the session holds coverage: the newest segment at or below the rendered boundary whose end message is in the window at its derived ordinal is taken as the anchor (a stale slice at it; a-] {+A+} newer segment is never ... messages are not yet [-rendered).-] {+rendered.+}

### L1990 C2 | 7.10.4 Outcomes and errors | C2@a271ad8363
- lost: no no | gained: not one one one one
- [-Where that anchor is older than the rendered boundary, the rendered segment stays in use-] {+It does not stand,+} and [-covers by its stored numbers: the daemon serves-] {+an older one does: a revert through+} the [-window behind its end number, so where-] {+newest one that stands, which with+} a [-message under it was deleted, as many messages-] {+declared segment is that one or one+} behind [-its end message are in no request and in no summary.-] {+it.+}

### L1991 C2 | 7.10.4 Outcomes and errors | C2@a271ad8363
- lost: no no | gained: 
- [-With none, the end message of no such segment stands at its derived ordinal, since the host no longer holds it or has moved it:-] {+None stands:+} the daemon resets the ...

### L1992 C- | 7.10.4 Outcomes and errors | C-@a271ad8363
- lost: `null` every except first | gained: can
- A request carrying `lineage_switched` is [-the exception: its pass is served as the raw window and the session's history is kept, except that a session descended from a lineage anchor takes the reconcile, which removes every segment, and-] {+an exception, since+} its [-next `null` pass is a first pass.-] {+array can be another conversation's.+}

### L1993 C2 | 7.10.4 Outcomes and errors | C2@ab3785125e
- lost: never | gained: none
- [-A-] {+Under native fold authority the+} daemon [-with compaction disabled never resets:-] {+makes none of these automatic removals:+} it serves the pass additively and keeps the [-session's history.-] {+stored history segments.+}

### L1995 C2 | 7.10.4 Outcomes and errors | C2@68f63b551b T@ab3785125e
- lost:  | gained: can no one
- While Eidnara holds the session's fold [-authority,-] {+authority and makes its summaries,+} a first pass whose ... newest quarter of the [-cap,-] {+cap (through the last message of a window that a suffix follows, where no earlier one can end the span),+} under the summarizer's usual ...

### L2001 C- | 7.10.4 Outcomes and errors | C+@763569c599 C-@a271ad8363
- lost: `sequence` no no | gained: `transform.boundary` none
- The declared [-`sequence` names no segment, or the session has no rendered boundary,-] {+pair is none that `transform.boundary` would list now,+} or a window that ...

### L2003 C+ | 7.10.4 Outcomes and errors | C+@a271ad8363
- lost:  | gained: `null` `null` either one
- A consumer {+that declared a boundary+} rediscovers through [-`transform.boundary`-] {+`transform.boundary`, one that sent `null` sends `null` again,+} and {+either+} sends the pass again ...

### L2004 T | 7.10.4 Outcomes and errors | T@a271ad8363
- lost:  | gained: 
- ... the window no longer [-holds, as after the host compacted that history itself,-] {+holds+} runs `HARD` (a `SOFT` ...

### L2005 C2 | 7.10.4 Outcomes and errors | C2@a271ad8363
- lost: no | gained: 
- [-With no reconcile pending, the fold-] {+It+} keeps the newest segment ...

### L2009 C- | 7.10.4 Outcomes and errors | C-@a271ad8363
- lost: `summary: true` each every one one | gained: may may no no
- [-Each message-] {+The messages+} that [-one of them-] {+a segment+} starts [-or-] {+and+} ends [-on, up to the newest one whose end message is in the window, has-] {+on have+} to stand in the window under the segment's [-number, and-] {+numbers, no visible message before its end may lack+} the [-daemon has to know every-] {+segment's proved identity, as said above, and no+} message [-of `summary: true` among those numbers from an earlier pass.-] {+with a block may stand between it and the segment before it.+}

### L2010 C2 | 7.10.4 Outcomes and errors | C2@a271ad8363
- lost: all | gained: 
- ... is served with the [-others; where the session holds more of these segments than the window holds messages, all of them are removed.-] {+others.+}

### L2012 C2 | 7.10.4 Outcomes and errors | C2@a271ad8363
- lost: one | gained: 
- The numbers begin behind the rendered segment, [-also where the window starts at an older one,-] or at the window's ...

### L2013 C2 | 7.10.4 Outcomes and errors | C2@a271ad8363
- lost: first only | gained: 
- A {+covered+} message that left [-a segment while another came into it-] can go [-unseen, since only the first and-] {+unseen where a message that+} the [-last are asked for.-] {+session holds took its place.+}

### L2014 C2 | 7.10.4 Outcomes and errors | C2@a271ad8363
- lost: one | gained: 
- Not asked are a pass that [-resolves as a revert, one that-] carries `lineage_switched`, a first ...

### L2018 C2 | 7.10.4 Outcomes and errors | C2@a271ad8363
- lost: one | gained: no
- A [-pending-] revert [-defers one pass and-] {+folds in+} the [-next folds;-] {+pass that sees it;+} a failed lineage anchor ... pass until the check [-passes.-] {+passes, and no segment is removed meanwhile.+}

### L2019 C2 | 7.10.4 Outcomes and errors | C2@9f5602f00c T@ab3785125e
- lost:  | gained: no
- [-A-] {+While Eidnara makes the session's summaries, a+} window at the cap ... backoff holds, no rewrite {+and no reconcile+} is pending, and a ...

### L2020 C2 | 7.10.4 Outcomes and errors | C2@9f5602f00c
- lost:  | gained: no
- While a failure backoff [-holds-] {+holds,+} and no rewrite {+and no reconcile+} is pending, a pass ...

### L2028 T | 7.10.4 Outcomes and errors | T@a271ad8363
- lost:  | gained: 
- The {+removal itself leaves the+} reconcile [-stays-] pending.

### L2029 C2 | 7.10.4 Outcomes and errors | C2@a271ad8363
- lost:  | gained: one
- ... pass after a crash, [-declares-] {+resolves against+} that segment, [-resolves as-] {+whatever else of+} the [-rendered boundary,-] {+removed one is still in the window,+} and folds from the ...

### L2035 C- | 7.10.4 Outcomes and errors | C-@763569c599
- lost: `boundary.mid` not | gained: 
- ... is not `boundary.mid`; a [-declared segment whose end message is not `boundary.mid`; a declared segment newer than the rendered boundary; a-] repeated `mid` in the ...

### L2039 C+ | 7.10.4 Outcomes and errors | C+@21055758b1 C2@19d5f0b1c2
- lost:  | gained: `session_unresolved` `store_unavailable` 7.2 can each
- | `route_unbound`, `session_mismatch`, `store_unavailable` | route and store [-preconditions-] {+preconditions; Section 7.2 can also answer `store_unavailable` in place of `session_unresolved` at each check that the next row names, those behind the checkpoints among them+}

### L2040 T | 7.10.4 Outcomes and errors | T@5b43f5f59e
- lost:  | gained: 
- ... pass while a page [-stream-] {+series+} of its session is [-staging-] {+applying, another bound route has a live collection, or a different collection is present when the waiting pass activates+}

### L2044 C2 | 7.10.4 Outcomes and errors | C2@3c1ce6641e
- lost:  | gained: one
- ... raw array for that [-pass.-] {+pass, or its last applied output with the messages appended since, where it holds one.+}

### L2054 T | 7.10.5 The response and recipe coordinates | T@a271ad8363
- lost:  | gained: 
- | `boundary` | the [-rendered-] {+next allowed+} coverage [-boundary after the pass,-] {+boundary,+} `{"mid", "sequence"}` as `transform.boundary` ... the session holds no [-coverage; the consumer declares it on its next pass-] {+coverage.+}

### L2058 C+ | 7.10.5 The response and recipe coordinates | C+@34770675e8
- lost:  | gained: `unavailable:store_unavailable` two each not
- ... cannot use the Kernel [-store;-] {+store, and `unavailable:store_unavailable` that the store could not be opened or read;+} a consumer tells its user [-once.-] {+once for each of the two.+}

### L2059 T | 7.10.5 The response and recipe coordinates | T@b07bf8d297
- lost:  | gained: 
- ... memory or automatic injection [-off-] {+off.+}

### L2072 C2 | 7.10.5 The response and recipe coordinates | C2@68f63b551b
- lost:  | gained: can
- ... a run of the [-session,-] {+session whose summary can still+} be {+stored, be+} it one that [-it-] {+a pass+} began or one [-of an earlier process-] that [-it-] {+a later pass+} has taken up.

### L2073 T | 7.10.5 The response and recipe coordinates | T@68f63b551b
- lost:  | gained: 
- ... only behind the answer [-`false`: a pass that begins while a run that was taken up is alive keeps its summary from being stored.-] {+`false`.+}

### L2083 C+ | 7.10.5 The response and recipe coordinates | C+@34770675e8
- lost:  | gained: `typedLine`
- ... carries no `type`, `parentId`, {+`userTyped`,+} or [-`userTyped`;-] {+`typedLine`;+} a row the daemon ...

### L2105 C+ | 7.11 Memory review classifier work | C+@3c1ce6641e
- lost:  | gained: 7.12
- `disabled`: the {+route's memory is off (Section 7.12), or the+} configuration the route loaded ...

### L2106 C+ | 7.11 Memory review classifier work | C+@eb59580494
- lost:  | gained: `false`
- ... change to the user [-tier-] {+tier, or to a project's `false` for the review switch,+} answers by the changed value.

### L2107 T | 7.11 Memory review classifier work | T@3c1ce6641e
- lost:  | gained: 
- ... `error`, so a `submit` [-of-] {+on+} such a [-project-] {+route+} answers `disabled` whatever those fields hold.

### L2134 C+ | 7.12 `kernel.chain` | C+@09db2e7af0 C+@7a7600ad12 C+@5afb150cae
- lost:  | gained: `archive.state` `erase.state` 7.16 7.17 7.20
- ... defined in `crates/daemon/src/kernel_routes/mod.rs` and [-`kernel_routes/state.rs`.-] {+`kernel_routes/state.rs`; Sections 7.16 and 7.17 define `erase.state` separately, and Section 7.20 `archive.state`.+}

### L2138 C- | 7.12 `kernel.chain` | C+@816eb497d3 C-@6ff8864a91 C+@5afb150cae
- lost: `false` `memory.enabled` | gained: 7.20 7.9 one
- ... opened under a configuration [-that sets `memory.enabled` to `false`,-] {+for which the daemon's reading of the configuration turned memory off, as Section 7.9 gives, or one whose project is archived (Section 7.20),+} neither the Kernel's state ...

### L2139 D | 7.12 `kernel.chain` | D@6ff8864a91
- lost:  | gained: 
- [-The memory of a route of any harness is off also where a tier file turned `memory.enabled` off at its open, as Section 7.9 gives.-]

### L2178 C+ | 7.13 `kernel.read` matching pages | C+@4f77235b71
- lost:  | gained: `applies_to` `author` every
- ... a matching page adds, [-and-] for what fails a matching {+page, and for the payload members `author` and `applies_to` of every+} page; it does not {+otherwise+} restate the route.

### L2189 C+ | 7.13 `kernel.read` matching pages | C+@473f3996b9
- lost:  | gained: five one
- [-A member-] {+One of the five+} that is `null` reads ...

### L2190 C+ | 7.13 `kernel.read` matching pages | C+@4f77235b71
- lost:  | gained: `applies_to` `author` five
- A body without the {+five+} members gets an answer ... rules, that stood before [-them.-] {+them, but for the payload members `author` and `applies_to`.+}

### L2192 C+ | 7.13 `kernel.read` matching pages | C+@09db2e7af0 C+@7a7600ad12 C+@77cc66a206
- lost:  | gained: `erase_project` 7.16 7.17 7.22 no
- ... before it as `before`, {+and no erase, batch of an `erase_project` or overwrite of a host's reference landing between+} the {+reads (Sections 7.16, 7.17 and 7.22), the+} matching pages hold exactly ...

### L2193 C+ | 7.13 `kernel.read` matching pages | C2@b5e3278569 C+@77cc66a206
- lost:  | gained: 7.22 each
- ... masks in a decision's {+kind and its+} two texts what the ... of the running build [-finds:-] {+finds, each by itself, but for a rationale of the form that Section 7.22 gives:+} an earlier build stored ...

### L2194 C- | 7.13 `kernel.read` matching pages | C+@b5e3278569 C-@cbd49ffe3e C+@45d36df0fe
- lost: `mirror.pull` without | gained: `kernel.project.export` 7.23 cannot one
- [-The-] {+So do the answer to `kernel.project.export` (Section 7.23), the+} page of history segments of `session.status`, [-`mirror.pull`,-] {+the content and the condition of the note that+} `note.evaluation.next` {+hands out,+} and the notes that `eidnara_note` [-reads give stored-] {+reads; a+} text [-without-] {+whose scan fails is one placeholder there, and in a decision rationale read as a JSON object, a token+} that [-scan.-] {+cannot be scanned is replaced on its own.+}

### L2196 C+ | 7.13 `kernel.read` matching pages | C+@09db2e7af0 C+@7a7600ad12 C+@77cc66a206
- lost:  | gained: `erase_project` 7.16 7.17 7.22 no
- ... values in the same [-order,-] {+order where no erase, batch of an `erase_project` or overwrite of a host's reference lands between the reads (Sections 7.16, 7.17 and 7.22),+} with equal `known_as_of`, and ...

### L2217 C2 | 7.13 `kernel.read` matching pages | C2@aa90b55155
- lost:  | gained: every not
- ... walk kept, of every [-domain-] {+domain,+} and {+of+} every [-visibility.-] {+visibility but that of a decision whose own newest admission hides it on every surface, whose text the walk does not test.+}

### L2221 C2 | 7.13 `kernel.read` matching pages | C2@aa90b55155
- lost:  | gained: every not
- ... the surface hides among [-them:-] {+them where its own newest admission does not hide+} it {+on every surface: it+} is an upper bound ...

### L2233 T | 7.13 `kernel.read` matching pages | T@aa90b55155
- lost:  | gained: 
- ... decision the walk would [-test-] {+count toward its bounds+} and did not, with an empty `object_id`.

### L2266 C2 | 8.1 Startup and readiness | C2@4c5694178b
- lost:  | gained: not unless
- [-A storage-dependent-] {+Unless the operation specifies another answer, an admitted+} request {+that needs a store not yet open+} during that window receives ...

### L2295 C+ | 8.2 Route allocation and bind | C+@b875ff9719
- lost:  | gained: `principal` one
- A bind stores `project_root`, `harness`, [-and `session`-] {+`session`, and, where the request names one, `principal`+} as handler scope.

### L2297 C+ | 8.2 Route allocation and bind | C+@7a7600ad12 C+@0efa80edca C+@5afb150cae C+@45d36df0fe C+@0e89bbf5c1
- lost:  | gained: `archive_project` `erase_decision` `erase_project` `kernel.project.export` `kernel.project.show` 7.16 7.17 7.19 7.20 7.23 alone
- ... or that root's resolved [-form.-] {+form, but for that of an `erase_decision`, of an `erase_project`, of an `archive_project`, of a `kernel.project.show` and of a `kernel.project.export`, which are accepted in the resolved form alone (Sections 7.16, 7.17, 7.19, 7.20 and 7.23).+}

### L2298 C+ | 8.2 Route allocation and bind | T@deaba95097 C+@74b2e19ffc
- lost:  | gained: `session.flush` `state_sync` `todo_state.set`
- ... capture and classifier scope, [-and-] the {+resolved form through which the project tier of the configuration is read again behind the open, the+} lineage the daemon records for a [-pass;-] {+pass, and+} the {+lineage row that a `todo_state.set`, a `session.flush` or a `state_sync` writes in the Memory Store where it makes the session's stored state; the+} configured documents a pass reads, the [-configuration read again behind the open, the-] memories and notes authority ... review ledger), and the [-Memory Store's-] lineage row {+that a pass's commit or a descent's copy writes in the Memory Store+} follow the path the ...

### L2302 C+ | 8.2 Route allocation and bind | C+@816eb497d3
- lost: nothing | gained: `harness` any can every no
- `harness` remains a scoping claim (Section [-2);-] {+2) and no authority:+} the [-value-] {+connection key+} grants [-nothing.-] {+every operation, and a client that holds it can claim any `harness`.+}

### L2344 C+ | 8.3 Request identity and allocation | C+@deaba95097
- lost:  | gained: `host.shutdown` 32 33 except no
- ... terminal `server_busy` for that [-correlation;-] {+correlation, except at a connection's own bound of 32 unsettled `host.shutdown` requests and no-dispatch rejections together, whose 33rd closes the connection;+} `target_unavailable` is reserved for ...

### L2514 C- | 13.1 Startup, route, call, close | C-@3c1ce6641e
- lost: `route.open` | gained: `host.status` `wire_digest` 1
- Client sends channel-0 [-`route.open`-] {+`host.status`+} correlation 1 through the [-ring.-] {+ring and finds its own wire word in the answer's `wire_digest` (Section 1).+}

### L2523 C+ | 13.2 Storage opening | C+@4c5694178b
- lost:  | gained: `host.projects` 8.1 not unless
- [-A storage-dependent-] {+An admitted+} request {+that needs a store not yet open+} returns terminal [-`store_unavailable`.-] {+`store_unavailable` unless its operation specifies another answer, as `host.projects` does (Section 8.1).+}

### L2543 C2 | 13.5 Timeout after write | C2@e50e0b7669
- lost: can not | gained: 
- That terminal answers the [-`Cancel` and does not say that the work has ended: a commit can still be stored behind it.-] {+`Cancel`.+}

### L2552 C+ | 13.6 Host restart | C+@3c1ce6641e
- lost:  | gained: 13.1 4
- Client invalidates old state, rereads file, authenticates, {+takes the wire word again as in step 4 of Section 13.1,+} and opens new routes.

### L2556 C2 | 13.7 Source binding | C2@5a9e4c6b5e
- lost: one | gained: 
- ... requires `AWS_REGION`; an absent {+or empty+} `AWS_PROFILE` selects the nonrefreshable environment [-mode; an empty one is invalid.-] {+mode, as in the AWS SDK.+}

### L2558 C2 | 13.7 Source binding | C2@5a9e4c6b5e
- lost:  | gained: one
- `AWS_CONFIG_FILE` and `AWS_SHARED_CREDENTIALS_FILE` overrides are [-absolute;-] {+absolute, and an empty one counts as absent;+} defaults and `sso_cache_root` derive ...

### L2566 C2 | 13.7 Source binding | C2@2963442015
- lost:  | gained: one
- A running host keeps its [-selector: an-] {+selector, also where a joining+} owner {+supplies a different one; a restart+} that supplies a different one is refused.

### L2568 C2 | 13.7 Source binding | C2@26625c1da1
- lost:  | gained: nothing
- A selection of any other shape is [-invalid:-] {+invalid, and so is+} a {+link at its name, which nothing follows: a+} fresh start replaces it, ...

### L2569 C+ | 13.7 Source binding | C+@26625c1da1 C2@2963442015
- lost: no no without | gained: `aws_source` `credential_identities` each one
- ... the committed selection lacks [-is admitted without it:-] {+adds that harness if+} the {+running generation records the launcher's own production inputs lock and the join shows each of the selection's `credential_identities`, and its `aws_source` where it has one: the+} launcher copies [-no-] {+and validates its+} closure [-for that harness, the selection keeps it out,-] and {+writes its digest down under+} the [-running host serves no model calls for it until a fresh start selects it.-] {+lifecycle transaction lock.+}

### L2571 C- | 13.7 Source binding | C2@26625c1da1 C-@2963442015
- lost: `credential_identities` `harness_unavailable` | gained: not not not one
- A join [-that changes `credential_identities`-] {+whose credentials+} or `aws_source` {+are not the selection's+} is [-refused-] {+admitted, and the selection keeps its own; a restart that would change them is refused, though not one+} with [-`harness_unavailable`.-] {+other static AWS keys, which the selection does not hold and which the new host then has.+}

### L2587 C+ | 14. Conformance scenario matrix | C+@4c5694178b
- lost:  | gained: `host.projects` 8.1 unless
- ... opens | Auth/catalog/bind work; [-storage-] {+an admitted+} call {+that needs the unopened store+} returns terminal `store_unavailable` {+unless its operation specifies another answer (`host.projects`: Section 8.1)+}

### L2646 C- | 14.1 Fixture oracle | C-@4c5694178b
- lost: 55 | gained: 57
- [-V1-V55-] {+V1-V57+} define deterministic cases.

### L2671 C+ | 17. Scope boundaries | C+@09db2e7af0 C+@7a7600ad12 C+@4f77235b71 C+@0efa80edca C+@5afb150cae C+@45d36df0fe C+@77cc66a206
- lost:  | gained: `applies_to` `archive_project` `archive` `author` `erase_decision` `erase_project` `kernel.project.export` `kernel.project.show` `refer_reference` `reference` `retire_reference` 7.16 7.17 7.19 7.20 7.22 7.23 every
- ... `next`, `ranked` and `ranked_at_most`, [-and-] what fails a matching {+page, and the payload members `author` and `applies_to` of every+} page are normative in Section 7.13; the {+`erase_decision` operation is normative in Section 7.16 and the `erase_project` operation in Section 7.17; the `kernel.project.show` literal, body, and answer shapes are normative in Section 7.19; the `archive_project` operation and the member `archive` are normative in Section 7.20; the `refer_reference` and `retire_reference` operations and the member `reference` are normative in Section 7.22; the `kernel.project.export` literal, body, and answer shapes are normative in Section 7.23; the+} daemon's ranking route (`retrieval.query`) is handler business semantics.

### L2672 C+ | 17. Scope boundaries | C+@09db2e7af0 C+@7a7600ad12 C+@0efa80edca C+@5afb150cae C+@45d36df0fe C+@6279b97407 C+@4c5694178b C+@77cc66a206
- lost:  | gained: `kernel.egress.decide` `kernel.eligibility.batch` 7.12 7.16 7.17 7.19 7.20 7.22 7.23 7.24 except
- ... remain outside this wire [-contract.-] {+contract except where this document expressly specifies them, including what Section 7.12 states of the artifact judgment of `kernel.egress.decide` and `kernel.eligibility.batch` and what Sections 7.16, 7.17, 7.19, 7.20, 7.22, 7.23 and 7.24 state.+}
