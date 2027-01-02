### L001 T | Portable contract | T@463e8f7a48
- lost:  | gained: 
- ... memory this repository's daemon [-keeps.-] {+keeps, and Find over the records that a host sends with it.+}

### L013 C+ | Roles and framing | C+@3c1ce6641e
- lost:  | gained: `reach` 2 alone
- Bind, which the host alone sends, carries the [-grant;-] {+grant, and so does `reach` in version 2, which the host alone sends too;+} a Find or a ...

### L039 C+ | JSON form | C+@3c1ce6641e C+@2fe2744861 C+@4cb89076b7 C+@6633489a9d
- lost:  | gained: `capture` `end` `reach` `write` 2
- ... `bind`, `find` or `read`, {+or `reach`, `end`, `write` or `capture`, which version 2 defines,+} and its value is the request object:

### L060 C2 | How a request is checked | C2@75df4d0ac6
- lost: every no | gained: 
- ... the host owns allows [-it; the build's capabilities are the same for every binding, so this check needs no handle.-] {+it.+}

### L062 C+ | How a request is checked | C+@3c1ce6641e C+@2fe2744861 C+@4cb89076b7 C+@6633489a9d
- lost:  | gained: `capture` `end` `reach` `write`
- [-Find-] {+Find, Read, `reach`, `end`, `write`+} and [-Read-] {+`capture`+} name the handle of ...

### L078 C2 | How a request is checked | C2@4cb89076b7
- lost: no one | gained: 
- ... it is no idempotency [-key, and the contract defines no write for one to guard.-] {+key.+}

### L085 C+ | How a request is checked | C+@81b44f9494
- lost:  | gained: `denied` `offer` `source` `unsupported_use` one
- ... of its budget is [-spent.-] {+spent, and so does an `offer` that [Capture](#capture) answers `denied` or refuses with `unsupported_use` for the `source` of a part or for the lack of one.+}

### L103 C+ | Bind's request | C+@463e8f7a48 T@3c1ce6641e
- lost: one | gained: `candidates` `host_records` `host_records` two nothing only
- The contract defines [-one source, `memory`:-] {+two sources by name: `memory`,+} the [-workspace's-] memory {+of Bind's own workspace+} that the daemon [-keeps.-] {+keeps, and `host_records`, the records of its own that the host sends in a Find's `candidates`, of which the provider keeps nothing; a build serves `host_records` only where its capabilities list it, as the section on records the host owns gives.+}

### L108 C+ | Bind's request | C+@3c1ce6641e
- lost:  | gained: `reach` either
- ... no statement maps share [-nothing,-] {+nothing but the memory that a `reach` of either maps,+} whatever else they hold ...

### L118 C2 | Bind's request | C2@5da5575cfe
- lost: one | gained: 
- Memory that an integration captured under another [-root, as one integration's capture does for a session in a subdirectory of a checkout,-] {+root+} is not reached by it.

### L174 C+ | Bind's answer | C+@3219dd2fd9
- lost:  | gained: 16 no
- ... that is no list, {+a list with no entry+} or {+with more than 16, or+} a list with one ...

### L182 C+ | Bind's answer | C+@2fe2744861
- lost:  | gained: `end` one
- | `already_bound` | this gateway already holds a [-binding-] {+binding, or held one that an `end` has ended+}

### L186 C+ | Bind's answer | C+@3c1ce6641e
- lost:  | gained: 1 except no
- ... did not open the {+route, or, except in release 1, the gateway found the running daemon to be of another build and asked it for no+} route

### L222 C+ | Records the host owns | C+@75df4d0ac6
- lost:  | gained: 1
- ... list answers no results, [-and-] {+and, under version 1,+} an absent `candidates` member is no candidates.

### L226 C+ | Records the host owns | C+@75df4d0ac6
- lost:  | gained: `candidates` 2 except no
- ... under what Find promises [-gives.-] {+gives, and except for a source that takes candidates in a Find of version 2 that carries no `candidates` member, which reports as this section gives above.+}

### L252 C+ | Find's answer | C+@3c1ce6641e C+@2fe2744861
- lost:  | gained: `end` `reach` 2 no one
- ... for another operation than [-Find-] {+Find, or, under version 2, an alias that no `reach` has mapped, or one that an `end` has ended+}

### L290 C+ | What Find promises | C+@3c1ce6641e
- lost:  | gained: `sources` 2
- ... ranked, query and limit, {+and under version 2 the same order of the Find's `sources`,+} with the same memories ...

### L322 C2 | What Find promises | C2@0d8f771836
- lost:  | gained: no
- ... it is, expired or [-not.-] {+not, and no member of its answer says which.+}

### L356 C2 | Read's answer | C2@3c1ce6641e
- lost:  | gained: one
- ... memory the binding reaches, {+belongs to another source of the binding than the one the Read names,+} was retired, is not ...

### L357 C+ | Read's answer | C+@3c1ce6641e C+@2fe2744861
- lost:  | gained: `end` `reach` 2 no one
- ... the handle is unknown, [-or-] no Bind came [-first-] {+first, or, under version 2, the source is an alias that no `reach` has mapped, or one that an `end` has ended+}

### L370 T | Read's answer | T@eba055fbc8
- lost:  | gained: 
- ... as the writer named [-it | yes-] {+it.+}

### L373 T | Read's answer | T@4f77235b71
- lost:  | gained: 
- ... is shared by its [-principals | yes-] {+principals.+}

### L382 T | Keys and revisions | T@a075ecd200
- lost:  | gained: 
- [-It-] {+A key+} is an opaque string ...

### L389 C- | Keys and revisions | C-@0d8f771836
- lost: 1 | gained: `content` both can no
- A store restored from a backup is outside [-version 1.-] {+both versions: a pair saved ahead of the restore can then answer `content` with another text, and no answer tells a host of the restore.+}

### L399 C2 | Keys and revisions | C2@f1adad0bb1
- lost:  | gained: every
- **A retirement** [-removes-] {+takes+} the [-record:-] {+record out of every answer and leaves its text in the store:+} Find leaves it out ...

### L419 C+ | The caller's action for each word | C+@4cb89076b7
- lost:  | gained: `write`
- | `changed` | [-Read-] {+Read, `write`+} | Read again with ...

### L420 C+ | The caller's action for each word | T@3c1ce6641e C+@4cb89076b7
- lost:  | gained: `write`
- | `missing` | [-Read-] {+Read, `write`+} | Drop the {+key+} stored [-key;-] {+for that source;+} the record is gone, never was [-the binding's,-] {+that source's,+} or is hidden from [-it.-] {+the binding.+}

### L421 C+ | The caller's action for each word | C+@3c1ce6641e C+@2fe2744861 C+@4cb89076b7 C+@6633489a9d
- lost:  | gained: `capture` `end` `reach` `write`
- | `denied` | Find, [-Read-] {+Read, `reach`, `end`, `write`, `capture`+} | Do not resend; ...

### L423 C+ | The caller's action for each word | C+@4cb89076b7 C+@6633489a9d
- lost:  | gained: `capture` `write`
- | `unavailable` | Find, [-Read-] {+Read, `write`, `capture`+} | Resend a bounded ...

### L424 C+ | The caller's action for each word | C+@3c1ce6641e C+@2fe2744861
- lost:  | gained: `end` `end` `reach` 2 each one without
- ... gateway and bind again, {+and, where the binding had a map and the new one is of version 2, send its `reach` again without each source that the host has ended, by an `end` or by ending the gateway in order to take it, where an entry is left,+} unless the client rule on `version` says to [-stop.-] {+stop or the host has sent an `end` for the whole binding or has begun to end the gateway in order to end the binding.+}

### L425 C+ | The caller's action for each word | C+@3c1ce6641e C+@2fe2744861 C+@4cb89076b7 C+@6633489a9d
- lost:  | gained: `capture` `end` `reach` `write`
- | an unknown outcome | Find, [-Read-] {+Read, `reach`, `end`, `write`, `capture`+} | [-Read-] {+For a Find and a Read, read+} it as `unavailable`.

### L434 C+ | The caller's action for each word | C+@3c1ce6641e C+@2fe2744861 C+@4cb89076b7 C+@6633489a9d
- lost:  | gained: `capture` `end` `reach` `write`
- | `malformed_request` | Bind, Find, [-Read-] {+Read, `reach`, `end`, `write`, `capture`+} | Fix the request; ...

### L435 C+ | The caller's action for each word | C+@3c1ce6641e
- lost:  | gained: `reach`
- | `directory_unresolved` | [-Bind-] {+Bind, `reach`+} | Fix the directory: ...

### L436 C+ | The caller's action for each word | C+@3c1ce6641e
- lost:  | gained: `reach`
- | `reserved_path_present` | [-Bind-] {+Bind, `reach`+} | The machine has ...

### L437 C+ | The caller's action for each word | C+@3c1ce6641e
- lost:  | gained: `reach`
- | `daemon_unreachable` | [-Bind-] {+Bind, `reach`+} | Where no daemon ...

### L441 C+ | The caller's action for each word | C+@3c1ce6641e
- lost:  | gained: `reach`
- | `daemon_busy` | [-Bind-] {+Bind, `reach`+} | Start no daemon: ...

### L442 C+ | The caller's action for each word | C+@3c1ce6641e C+@2fe2744861 C+@4cb89076b7 C+@6633489a9d
- lost:  | gained: `capture` `end` `reach` `write`
- | an unknown refusal | Bind, Find, [-Read-] {+Read, `reach`, `end`, `write`, `capture`+} | Read it as not retryable.

### L455 C+ | Client rules | C+@3c1ce6641e C+@2fe2744861
- lost:  | gained: `end` `reach`
- For Bind, {+`reach` and `end`,+} which [-has-] {+have+} no deadline, it chooses its own wait.

### L462 C+ | Client rules | C+@2fe2744861
- lost:  | gained: `end` 2 may
- ... after the client's own [-`unavailable`.-] {+`unavailable`; under version 2 an `end` may occupy it past its answer, as the section on End gives.+}

### L468 C+ | Client rules | C+@3c1ce6641e C+@2fe2744861
- lost:  | gained: `end` `reach`
- ... one too; a pending [-Bind-] {+Bind, `reach` or `end`+} returns the client's own ...

### L469 C+ | Client rules | C+@2fe2744861
- lost:  | gained: `end`
- ... `version` above says to [-stop,-] {+stop or the host has sent an `end` for the whole binding or has begun to end the gateway in order to end the binding,+} starts a new gateway ...

### L478 C- | Evolution | C-@3c1ce6641e C-@2fe2744861 C-@4cb89076b7 C-@8397cba6aa
- lost: five | gained: `capture` `end` `host_records` `memory` `reach` `source` `source` `source` `write` nine each neither nor
- [-Five-] {+Nine+} places take any word ... of its Find's `sources`, [-and-] a Read's [-`source`.-] {+`source`, a `write`'s `source`, the `source` of a part of a `capture`, and the `source` of an entry of `reach` and of an `end`, each of which is neither `memory` nor `host_records`.+}

### L479 C+ | Evolution | C+@3c1ce6641e
- lost:  | gained: `reach` 2 every
- [-A-] {+Every+} well-formed word there that the build does not [-serve-] {+serve, other than, under version 2, an alias that a `reach` has mapped,+} is served nowhere: a ...

### L482 C- | Evolution | C-@3c1ce6641e
- lost: `unavailable` | gained: 
- ... a string reads as [-`unavailable`,-] an {+unknown outcome does, an+} entry of a capability's ...

### L483 C+ | Evolution | C+@3c1ce6641e C+@2fe2744861 C+@6633489a9d
- lost:  | gained: `already_bound` `capture` `end` `reach` `unsupported_version`
- ... than `malformed_request` on a [-Find-] {+Find, Read, `end`+} or [-Read-] {+`capture`+} answer is an unknown refusal [-there.-] {+there, and so is `already_bound` or `unsupported_version` on a `reach` answer.+}

### L491 T | Evolution | T@3219dd2fd9
- lost:  | gained: 
- ... text still hold for [-it.-] {+it and, where its value is the object that the contract defines for it, inside that object as they do under the outcome that carries it; a value of another type is passed over whatever it holds.+}

### L494 C+ | Evolution | C+@a075ecd200
- lost:  | gained: 2 only
- ... above; a capability; a [-source;-] {+source, within version 2 only under the form of name that the paragraph below gives;+} an operation with a ...

### L510 C+ | What is opaque or unspecified | C+@3c1ce6641e C+@2fe2744861
- lost:  | gained: `end` `reach`
- ... the next section, and [-Bind's time;-] {+the time of Bind, of `reach` and of `end`;+}

### L547 T | The principal's limit | T@5afb150cae
- lost:  | gained: 
- ... the section on Bind {+gives, and apart from an archived workspace, as the section on deployment+} gives: one principal finds ...

### L548 C+ | The principal's limit | C+@3c1ce6641e
- lost:  | gained: `reach` neither
- ... statement maps to one [-project.-] {+project, and sends for neither a `reach` that maps memory the other reaches.+}

### L558 C+ | Untrusted text | C+@463e8f7a48 C+@a075ecd200
- lost:  | gained: `host_records` `host_references`
- ... send back in Read, {+or for `host_records` and `host_references` the host's own key, and+} not a name to trust.

### L561 C+ | Read-only | C+@3c1ce6641e C+@2fe2744861
- lost:  | gained: `end` `reach`
- Bind, {+`reach`, `end`,+} Find and Read change ...

### L666 C+ | What a build of release 1 serves | C+@0382cd6eba
- lost:  | gained: five
- ... rounds on a release [-build,-] {+build whose daemon had a bound of five connections,+} each a Bind sent ... with the daemon at [-its-] {+that+} bound, the Bind was ...

### L676 C2 | Deployment | C2@463e8f7a48
- lost:  | gained: each most
- ... the whole kernel database [-once,-] {+at most once for each try of its open,+} to check its structure, ...

### L679 C2 | Deployment | C2@463e8f7a48
- lost: may | gained: 
- A daemon whose store [-did-] {+is+} not open [-when it started-] answers `unavailable` to each ... Read that reads the [-store, until it is started again; while it waits on a lease of the store that another process holds, it answers the same and may still open the-] store.

### L681 C2 | Deployment | C2@deaba95097 T@463e8f7a48
- lost:  | gained: each not one
- [-An operator sees-] {+Such+} a {+start needs free room in the own directory of each+} store {+or database so inspected for one more copy of its database file and of the files+} that [-did-] {+stand beside it under its name, its write-ahead log among them; where the copy is refused for lack of that room, the store or database does+} not {+open, and does not+} open [-today as-] {+at+} a {+further try or start until the room is there, and the+} line of the daemon's ... says the store's open [-failed.-] {+failed names the store's file and the bytes the copy needed.+}

### L688 C2 | Deployment | C2@5afb150cae
- lost:  | gained: not
- ... or reads what it [-wrote.-] {+wrote, but not into an archived workspace.+}
