# `host-runtime` Wire Protocol and Handshake

Status: normative direct-linked static three-target profile

## 1. Conformance and authority

The key words **MUST**, **MUST NOT**, **SHOULD**, **SHOULD NOT**, and **MAY** are normative as defined by RFC 2119 and RFC 8174.

This document is the direct-only wire authority. `host-runtime` owns the Rust wire, authentication, discovery, control, routing, and managed-client contracts. Repository implementations and conformance tests provide executable evidence; historical published-package behavior is provenance only and cannot enable a compatibility path.

The host wire has exactly one contract. It carries no version field, numbered revision, negotiation, or skew path, and the daemon, both plugins, the CLI, and the fixtures ship it from one build. Canonical literals are part of this contract; in particular `host_ops`, `connection.json`, `EIDNARA_MODULE_ID`, `EIDNARA_LAUNCH_NONCE`, `eidnara-server`, and `eidnara-client`. A change to any wire name, literal, or shape lands in one change with this document and every Rust and TypeScript peer; Section 7.16 says what the TypeScript client and its fake kernel do with `erase_decision`.

A build names its wire by one word, `wire_digest`: the lowercase hexadecimal SHA-256 of the bytes of this document as the build's source tree holds them. The word is an identity that is compared for equality alone: it is no version, has no order, is never negotiated, and opens no skew path. Another word shows another build; an equal word shows the same wire document, and not the same build. A host publishes its word in the connection file (Section 4.1) and in the answer of `host.status` (Section 7.6). A peer that finds there another word than its own, or none, MUST read the host as another build's, MUST report it, and MUST NOT open a route on it or send it a routed request; it MAY still send `host.status` and `host.shutdown`.

Connection identity, never a version number, fences a stale process. A client authenticates only against the incarnation whose publication it read: the proofs bind that publication's key, daemon ID, and daemon build string (Section 5.2), so a key or daemon ID from another incarnation or a replaced daemon process fails authentication before any envelope is exchanged, and a peer still computing the former proof domains fails the same way. Connection generations and route epochs then fence every later frame (Sections 8 and 12). Build identity across one release is fenced by the lifecycle payload-manifest digest the launcher checks at start (Section 4.3); the one-build rule above requires every running peer to hold the same shape, and the wire word shows a peer a host whose wire document is another.

## 2. Profile, actors, and trust boundary

`host-runtime` directly links one static composite handler and serves exactly three immutable modules: `context` (role `tool_provider`), `local_embeddings` (role `management_surface`), and `model_execution` (role `management_surface`). The composition is fixed at startup: there is no dynamic registration, catalog mutation, plugin loading, or module supervision, and `host-runtime` is not a remote transport.

Actors:

- **Host:** `host-runtime`; owns credentials, connection generations, ring setup, channels, epochs, correlations, and component lifecycle.
- **Managed TypeScript client:** `HostClient` and `HostModuleTransport`; own secure discovery, authentication, mandatory ring attachment, route epochs, deadlines, cancellation, Ping/Pong, and cleanup for plugin, LocalEmbeddings, wake-plane, CLI, and fixture callers.
- **Managed Rust client:** `host_runtime::Client`; owns the same boundary for `HistorySummarizerProducer` and Rust fixtures, including typed send outcomes, streaming, checked correlation allocation, reserved control admission, and deterministic close.
- **Handler:** the directly linked static composite; receives initialization, target-aware bind, request, route-gone, internal health, project-list, and shutdown callbacks and dispatches each to `context`, `local_embeddings`, or `model_execution`.

The 32-byte connection key is a bearer capability. Possession grants every direct-profile operation, including host-global `host.shutdown` (Section 7.6), and permits any `BindIdentity`. Client `role`, `consumer_identity`, `project_root`, `harness`, and `session` are claims or scoping metadata; none grants authority. A key reader MUST therefore be trusted as the same local security principal as the host, and every key reader is stop-capable: a diagnostic or proxy principal that holds the bearer is not read-only, whatever its role label or mount permissions claim.

**A host under a user of its own.** A host whose start names a person (Section 13.7) serves that person from another user than the person's. It has no key: `key` in its connection files is 32 zero bytes, which prove nothing and grant nothing, and the paragraph above does not hold for it. It listens at its own setup socket and at the *door* (Section 4.1). At each of the two it MUST ask the kernel for the user of the peer (`SO_PEERCRED`) ahead of the handshake, and that answer alone admits:

- the host's own user and root are the *operator*, whose connection has every operation;
- the user that the start names is the *person*;
- of any other user the host reads no byte, and it closes the socket without a word.

The mark stands for the life of the connection, and no field of any message changes it. A person gives the commands that one list of the host names, each for the place where it is given: an operation of channel 0, a target of `route.open`, a method or a tool of `context`, or an operation of `kernel.commit`. The list is the match in `Caller::may` of `crates/host-runtime/src/person.rs`. Every other command of a person, also one that the host does not know or that it knows at another place, MUST be answered `operator_only` and has no effect; one such operation in a `kernel.commit`, or one without a string `op`, refuses the whole commit. An operation of channel 0 that the host does not have stays `unsupported_operation`, and a target that it does not have stays `unknown_module`. So `host.shutdown`, the targets `local_embeddings` and `model_execution`, `kernel.project.export`, and with it an import, which first compares with an export, `review.accept`, each `search.lifecycle.` operation, `erase_decision`, `erase_project` and `archive_project` are among the operator's.

A person's `route.open` MUST be answered `outside_home` ahead of any call to a handler where its `project_root` lies in none of the homes that the start names, holds a parent segment, lies behind a link, or lies on a mount that is not both `ro` and `nosymfollow` at that moment. A root at or below `/proc/eidnara-workspace`, by which the portable gateway names a workspace without a folder, is none of a folder and is bound. In such a mount no reader of the host goes where a link's text, the words of a file or the way up lead out of it.

The limits of Section 8.3 are one person's and the operator's together: a person who takes every place leaves the operator's commands waiting, and a signal then ends the host. With the zero key the identities and claims that are made from the key (`credential_fingerprints` of Section 7.1, `credential_identities` of Section 13.7) are plain digests that anybody can compute, and they are the same from one start to the next.

Production application transport is the local shared-memory ring. The owner-only Unix setup socket carries authentication and descriptor transfer only, remains open as a peer-lifetime sentinel, and cannot carry application frames. Remote transport is unsupported.

Initial secure publication support is Unix-like systems. Windows support is deferred until atomic replacement, ACL validation, instance locking, link handling, and ownership-fenced cleanup have a reviewed contract.

```mermaid
flowchart TB
  CF[Owner-only connection file] -->|setup socket, key, daemon ID| TS[TypeScript clients]
  CF --> RC[Managed Rust clients]
  TS <-->|authenticate and receive descriptors| US[Owner-only Unix setup socket]
  RC <-->|authenticate and receive descriptors| US
  TS <-->|application frames| R[Shared-memory ring]
  RC <-->|application frames| R
  US --> H[host-runtime]
  R --> H
  H -->|initialize, bind, handle, route-gone, health| M[Linked Handler]
  M --> S[Project and session state]
  ID[Caller-supplied identity] -.->|scope, never authority| H
  RIG[Trusted drive-rig proxy] -.->|diagnostic exception| TS
```

## 3. Terms

- **Host incarnation:** one process lifetime with one fresh key and daemon ID. A host under a user of its own has the zero key in each (Section 2).
- **Connection generation:** client-local identity for one authenticated ring connection. It is not sent on wire.
- **Catalog generation:** `u64` catalog-state version returned by `catalog.list`; unrelated to connection generation.
- **Route handle:** `(channel, epoch)` created by the host before invoking handler bind and published to the client only after bind succeeds. A rejected bind still observed the handle, which is why route-gone fires exactly once on rejection (Section 8.2).
- **Live channel:** nonzero `u16` route slot from one host-global namespace across all consumer connections.
- **Route epoch:** nonzero `u32` incarnation of a channel. Reuse is allowed only after prior cleanup and at a strictly higher epoch.
- **Correlation:** nonzero `u64` request identity allocated monotonically within one connection generation. Each direction owns an independent correlation namespace: host-originated correlations (`Ping`) and consumer-originated correlations never collide even when numerically equal.
- **Full request identity:** `(connection generation, direction, channel, epoch, correlation)`. Direction is implied on wire by frame type, never encoded as bytes.
- **Terminal frame:** first matching `Response`, `Error`, or `StreamEnd` for a correlation.
- **`not_sent`:** sender proves the request frame was not published to the ring.
- **`outcome_unknown`:** any request with a partial, completed, or uncertain write whose terminal frame was not observed.
- **`terminal`:** matching terminal frame was observed; its success or failure applies only to that correlation.
- **Transport-ready:** setup socket bound, handler initialized, and connection file published.
- **Storage-ready:** linked handler can serve storage-dependent operations. Transport readiness does not imply it.

## 4. Discovery and credential publication

### 4.1 Canonical path and shape

Clients MUST read `${dataDir}/eidnara/run/connection.json`. Host and client configuration MAY supply an explicit equivalent path. The host MUST publish exactly this shape:

```json
{
  "setup_socket": "/home/user/.local/share/eidnara/run/setup.sock",
  "key": [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31],
  "daemon_id": [96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111],
  "pid": 4242,
  "daemon_ver": "eidnara-host/0.1.0",
  "wire_digest": "<64 lowercase hex>"
}
```

Example bytes are deterministic and non-secret. Real key and daemon-ID bytes MUST come from the OS CSPRNG, but for the zero key of a host under a user of its own (Section 2).

A client MUST:

1. open the parent and connection file without following links, then take one descriptor-anchored regular-file snapshot capped at 65,536 bytes;
2. reject a larger file before JSON parsing;
3. require a nonempty absolute `setup_socket` path, exactly 32 key bytes, exactly 16 daemon-ID bytes, a numeric PID, and a nonempty daemon version;
4. verify owner-only regular-file metadata before and after the read and verify the directory entry still names the same file;
5. dial `setup_socket` as a Unix stream socket;
6. reject a relative `setup_socket`, since the host resolves it from its own data directory and a relative path names a different socket for a client with another working directory;
7. reject replacement and insecure ownership or permissions.

**The door.** A host under a user of its own (Section 2) publishes a second connection file, of the same shape and the same incarnation, in the directory that its start names. That directory belongs to the host's user, and neither it nor the one above it is writable by group or other; each directory above meets the rule of Section 4.2 for the host and for the person, so as a rule each is root's. The host MUST NOT take its own runtime directory for a door. It walks to the directory once without following a link, holds it open, and does all that follows through it. It takes an exclusive lock on `door.lock` there, a file of its user alone that stays, and refuses to start where another host has that lock. The file is `connection.json` with mode `0644`, published as steps 2, 3 and 5 of Section 4.2 have it, and `setup_socket` in it names `setup.sock` beside it, with mode `0666`. When the host ends it removes each of the two where that is still the one it made, the file first, ahead of the lock.

A client that finds the directory of a connection file in the hands of another user than its own reads a door. It MUST refuse the file unless neither group nor other can write the file, its directory or the one above, sticky or not, the file belongs to the directory's user, that user is not the overflow id 65534, each directory above meets the rule of Section 4.2, and `key` is 32 zero bytes. The owner-only demands of steps 4 and 7 stand for every other connection file.

Zeros prove no host. So a client that reads them, at a door or in a file of its own user, MUST ask the kernel for the user who serves the setup socket, and MUST send nothing and take nothing there where that is not the user of the file. It attaches the shared memory of that user alone. This shows that the host runs as the file's user, and not that the user is the one that whoever configured the client had in mind.

`wire_digest` is the host's wire word (Section 1). No proof covers it, and authentication needs nothing of it: a client MUST NOT reject the file because the member is absent or is not 64 lowercase hexadecimal digits, and reads such a host, as it reads one with another word than its own, as another build's. A command that judges the host's wire without an authenticated connection, or ahead of one, takes the word from this file and answers a failure where it is not the command's own. Every other peer takes the word from `host.status` on its authenticated connection before it opens a route there. An absent or malformed file digest alone does not make the credential publication corrupt.

The validated descriptor snapshot is the sole source of credentials and setup-socket authority. A client MUST NOT validate by pathname and then reopen that pathname for the key, daemon ID, or setup socket.

Publication and acceptance require exactly 32 key bytes so all direct implementations use one credential shape.

### 4.2 File and link safety

The host MUST acquire a single-instance lock before minting credentials, binding, publishing, or removing the file. The runtime directory and lock MUST be owner-controlled. Publication MUST:

1. generate a fresh 32-byte key and 16-byte daemon ID for every host incarnation, but for the zero key of Section 2;
2. create a unique owner-only temporary regular file in the directory containing the resolved canonical path (by default `${dataDir}/eidnara/run/`; a configured equivalent path per Section 4.1 uses its own directory), so both names share one filesystem and `rename(2)` cannot fail `EXDEV`, without following links;
3. write complete JSON, flush it as required by deployment durability policy, and atomically rename it over the canonical path;
4. leave the final file mode `0600` with no group or other permission bits, but for a door's file (Section 4.1);
5. redact key bytes in logs, errors, panic formatting, metrics, and diagnostics.

Stale publication temporaries matching the host's private naming pattern MAY be removed after ten minutes. Cleanup is best effort and MUST NOT delay publication. The host MUST never publish through a symlink.

Host publication, client discovery, and cleanup MUST reject symbolic links and unsafe ancestors. The way to the data root, `${dataDir}`, is the one exception, since a home directory on another disk is often reached through a link: the host and every client MUST resolve the data root by the following rule before they derive a path from it. A link at the data root or on the way to it is followed where the data root as it is spelled is UTF-8, the running user or root owns the link, its target is UTF-8, and every part passed on the way to it is a directory and a safe ancestor: owned by the running user or root, and either not writable by group or other or sticky. The rule uses the owner and mode reported by each mounted filesystem. TypeScript clients refuse a selected root with a parent component or U+FFFD in its original spelling as `data_dir_insecure`; a genuinely spelled U+FFFD is also refused because the decoded environment string cannot distinguish it from a replacement. A connection-file spelling with a parent component is refused before discovery, whether absolute or relative; eligible data-root link targets use the walk described here. The directory that holds the link is not writable by group or other, sticky or not. The link's target is walked by the same rule, with at most 40 links in all. A parent segment in it leaves only a directory that the rule accepts, with all ahead of it. A part that does not exist yet is taken as it is spelled. A data root without a link is used as it is spelled. So is one with any other link, and the checks of this section then refuse it. `release/data-root-links.json` holds cases with their results. For TypeScript clients, a failed metadata lookup refuses the current attempt and a later attempt may retry the same spelling. A confirmed refusal or a resolved root stays settled. Rust keeps the original spelling for the life of the process after a failed lookup; a gateway is started anew to retry link selection (see the portable contract). The group's write bit also passes on an ancestor whose group's id is the process's primary group and equals the id of the user, who is neither root nor the overflow id 65534. The host MUST NOT let it pass on a directory that carries an access list, which it asks of the directory it has opened: an error for `system.posix_acl_access` counts as a list, but for the two that say that the directory has no such attribute or its file system keeps none. A client without a call for that MAY pass such a directory, and the host decides. The bit MUST NOT pass on the file system's root, nor on the directory that holds the connection file, nor on one named `eidnara` or `.eidnara-coordination`, nor on any below such a one, nor on one that a walk reaches by a relative path, which does not name what lies above it. A client may put its working directory in front of a relative path first and walk the whole path. The bit MUST NOT count for a link: the directory that holds one, each directory passed on the way to it, and each that a parent segment of a target leaves meet the rule above without this exception. A path's spelling MUST NOT make the check milder. An explicit equivalent path (Section 4.1) is not resolved, so a link on the way to it is refused. Deployment bind mounts are outside pathname traversal; the mounted file must still pass regular-file, owner, mode, bounded-read, replacement, and descriptor-identity checks. Managed bootstrap lookup and staging and `install-search-admission` MUST validate the resolved destination without following further links. A caller-owned bootstrap version directory with no group or other write bits can supply a verified retained launcher; staging and its post-promotion check require an owner-only version directory. Only a writer may create a missing suffix, and only beneath validated parents; it MUST NOT repair an existing unsafe ancestor. Staging and installation keep writes, promotion, and cleanup relative to the admitted directory descriptor. The daemon's admission refresh uses the same walk without creating or repairing entries, and reads both records relative to the opened directory.

Shutdown removal MUST occur while the instance lock is held, and a door's while its own lock is (Section 4.1). Before unlinking, the host MUST reread metadata without following links and confirm that the file is its own publication, including matching daemon ID. An old process MUST NOT remove a replacement host's credential. The handler is dropped before lock release.

### 4.3 Lifecycle record and native state probe

The host additionally maintains `${dataDir}/eidnara/run/host-lifecycle.json`, an owner-only (0600) strict record written atomically through the same pinned runtime-directory descriptor as the publication:

```json
{
  "phase": "running",
  "launch_id": "<32 lowercase hex>",
  "daemon_id": "<32 lowercase hex>",
  "payload_manifest_digest": "<64 lowercase hex>",
  "pid": 4242,
  "written_at_ms": 1755838080000
}
```

`payload_manifest_digest` is the canonical 64-character lowercase-hex payload manifest digest. Any other value is corruption, and the record is rejected as malformed.

`phase` is `starting` (after lock acquisition, before publication), `running` (after publication), or `stopping` (from graceful-shutdown step 1). `pid` is display metadata only: no reader may signal it, infer liveness from it, or authorize anything with it. Record cleanup is fenced by matching launch and daemon identity and runs under the instance lock before lock release, mirroring publication cleanup.

`payload_manifest_digest` is required payload identity: exactly 64 lowercase hex characters, validated as host input before any lock is taken, and byte-identical across every `starting`, `running`, and `stopping` record one incarnation writes. The record has one shape: exactly the keys above, each with a valid value. Bytes of any other shape, including an added, missing, or renamed key or an empty or noncanonical digest, are a corrupt record. A corrupt record never supports a `running` classification, and a host start under the fences replaces it with its own record.

Lifecycle state is derived from lock ownership plus this evidence, never from PID existence. Two locks participate: the stable lifetime fence (`lifetime.lock`, below) and the runtime-directory instance lock.

| Lifetime fence | Instance lock | Evidence | State |
| --- | --- | --- | --- |
| free | free | anything, including stale or corrupt record or publication | `stopped`; nothing is unlinked. `eidnara-host probe` and `status` answer `starting` while a start copies the daemon's files (below) |
| held | free (or the runtime directory is missing) | anything | `wedged` after a bounded reread: a live incarnation's namespace was replaced, or a start/teardown window persisted |
| free | held | anything | `wedged` after a bounded reread: a holder without the stable fence is never coherent |
| held | held | fresh `starting` record, with or without a predecessor's leftover publication | `starting` |
| held | held | `running` record and publication with the same daemon ID | `running` |
| held | held | `running` record with a missing or daemon-ID-mismatched publication | `wedged` |
| held | held | fresh `stopping` record, with or without a predecessor's leftover publication | `stopping` |
| held | held | missing, corrupt, insecure, or expired *record*, or a corrupt or insecure *publication* (any phase) | `wedged` |

The two locks tell of a daemon. `eidnara-host probe` and `eidnara-host status` tell of a start as well that has none yet. Where both locks are free and a start copies the daemon's files at that moment, they answer with the state and the reason `starting` in place of `stopped`. The writer holds the exclusive flock on `${dataDir}/eidnara/lifecycle/generations` from ahead of the copy until its files are the current ones, and the two commands ask for that lock. This `starting` does not say that a daemon holds a lock or has written a record, nor that one will come, and it can give way to `stopped` between that moment and the daemon's own locks. A copy lies there without a holder of the lock where it was cut off, and the answer stays `stopped`, as it does where a file system gives the writer no lock.

A missing publication is `wedged` only under a `running` record (the row above); `starting` and `stopping` require no publication at all. A free replacement runtime-directory lock is never proof that the first daemon ended; only the stable lifetime fence proves that.

A publication whose daemon ID differs from the record's is crash residue during `starting` and `stopping`: a killed incarnation leaves its publication behind, and its successor writes a `starting` record before its own publication overwrites the file (symmetrically, an incarnation that fails before publishing demotes to `stopping` without ever owning the leftover). Only the `running` claim requires the publication to match the record; the freshness windows still age a hung start or stop to `wedged`.

`wedged` is observational: probes and clients MUST NOT kill processes, break locks, or repair files. A probe judges directories as a start does: it takes a coordination directory of the caller's own that others can read and nobody else can write, which a start tightens, and where no daemon runs it answers `wedged` also for `eidnara`, `eidnara/lifecycle` or `eidnara/run` that a start refuses. A coordination directory that its owner cannot read or search is the exception: a probe answers `internal_error`, and a start restores its mode. Probes use a validation-only opener (no create, no chmod, no link following, and no blocking on a non-regular file), test the instance lock nonblockingly and in shared mode so concurrent probes cannot alias each other into a false holder reading, and reread evidence boundedly when identities change mid-sample. Because a daemon must hold the instance lock before it can write its `starting` record, a held lock with no record is rechecked over a bounded grace window before it classifies `wedged`. An evidence name that is present but not a secure regular file (a symlink, FIFO, directory, or wrong owner or mode) is `insecure`, never `missing`.

Cross-process lifecycle serialization lives in a fixed, version-neutral, owner-only directory directly under the data root: `${dataDir}/.eidnara-coordination/`, containing the never-renamed regular files `transaction.lock` and `lifetime.lock`. Supported code never renames, replaces, or unlinks the directory or either file; same-UID replacement of that root or an ancestor is trusted-policy replacement outside this boundary.

- `transaction.lock` carries the exclusive flock serializing mutating lifecycle transactions (launcher start/stop, owned by downstream packaging work); probes take it shared, without creating anything, when it exists. Shared acquisition is bounded, not awaited: four attempts 25 ms apart, after which a probe that still finds a mutator holding the lock samples on evidence alone. A probe therefore does not always exclude an in-flight mutation, and may observe an intermediate lifecycle state; the bounded reread loop, not the lock, is what makes such a sample coherent. Lock absence degrades the same way, since a probe never creates the coordination root.
- `lifetime.lock` carries the daemon's whole-incarnation exclusive flock, acquired before the runtime-directory instance lock and held through publication cleanup, component shutdown, and callback reaping.

Neither the runtime-directory inode nor a lock on the managed `${dataDir}/eidnara/lifecycle` directory prevents replacement-induced overlap on its own: both live inside the replaceable managed subtree, so renaming `run`, `lifecycle`, or the whole `eidnara` tree would let a successor anchor fresh inodes under the same names. Because the coordination files sit outside that subtree and are never renamed, replacing the managed subtree cannot split either lock: a mutator still contends on the same `transaction.lock` inode, and a successor daemon still blocks on the same `lifetime.lock` inode until the displaced incarnation fully tears down. The runtime-directory instance lock remains as the descriptor-relative publication/cleanup fence. A mutator holding `transaction.lock` must additionally anchor named-namespace mutations to retained `eidnara`/child descriptors and abort its named-namespace result when parent or child identity drifts.

## 5. Pre-envelope authentication

### 5.1 Admission and framing

Authentication starts when the owner-only setup socket accepts a peer and uses one absolute deadline across every length read, body read, write, comparison, descriptor transfer, and failed-handshake shutdown. Recommended host default is 2 seconds, matching current clients; deployment MAY shorten it but MUST publish a client-compatible value operationally.

The host MUST bound unauthenticated handshake slots separately from authenticated connections. Excess accepts MUST be closed immediately without reading client bytes. Every success, parse failure, proof failure, timeout, EOF, or shutdown MUST release its slot. Slot count is finite deployment policy, not a wire constant.

Each authentication message is `u32` little-endian byte length followed by that many UTF-8 JSON bytes. Length MUST be at most 4,096. Length 4,096 is valid; 4,097 is rejected before allocation. EOF during either prefix or body fails authentication.

### 5.2 Messages and proofs

Host-owned authentication uses these fixed parameters:

| Parameter | Value |
| --- | --- |
| Client nonce | 32 OS-CSPRNG bytes |
| Server nonce | 32 OS-CSPRNG bytes |
| Proof | 32-byte HMAC-SHA256 |
| Server domain | ASCII `eidnara-server` |
| Client domain | ASCII `eidnara-client` |

Only lengths and domains are constants. Both nonces MUST be freshly generated from the OS CSPRNG for every handshake attempt and MUST NOT be reused within or across connections or host incarnations. Server-nonce freshness is the replay defense: a reused server nonce would let an observer replay a previously captured `client_auth` under a replayed client nonce.

Exchange:

```mermaid
sequenceDiagram
  participant C as Client
  participant H as host-runtime
  C->>H: ClientHello {client_nonce, role}
  H-->>C: ServerProof {daemon_id, server_nonce, daemon_ver, server_proof}
  Note over C: verify server proof, then daemon ID, then daemon version
  C->>H: ClientAuth {client_auth}
  Note over H: constant-time verify
  H-->>C: two ring descriptors + activation data, or full
  Note over C,H: validate current identity, attach, commit; ring traffic enabled
```

Canonical JSON shapes:

```json
{"client_nonce":[32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63],"role":"client"}
```

```json
{"daemon_id":[96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111],"server_nonce":[64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95],"daemon_ver":"eidnara-host/0.1.0","server_proof":[221,41,211,39,105,38,36,227,218,146,108,140,44,161,195,104,113,23,2,206,170,141,151,35,1,27,126,57,158,85,209,112]}
```

```json
{"client_auth":[161,15,9,216,159,94,127,234,216,165,252,37,93,56,218,59,100,52,116,18,7,55,91,207,160,45,227,141,45,118,114,228]}
```

Those proofs use key bytes `00..1f`, client nonce `20..3f`, server nonce `40..5f`, daemon version `eidnara-host/0.1.0`, and daemon ID `60..6f`. For domain `D`, proof bytes are:

```text
HMAC-SHA256(key, ASCII(D) || client_nonce || server_nonce ||
            u32be(len(UTF8(daemon_ver))) || UTF8(daemon_ver) || daemon_id)
```

`u32be(len(daemon_ver))` is the byte length of the UTF-8 `daemon_ver` encoded as a **big-endian** `u32`. It is the only big-endian integer in the envelopes, messages, and proofs of this otherwise little-endian protocol; the length prefix keeps the transcript injective because `daemon_ver` is the only variable-length field between the fixed-length nonces and the trailing `daemon_id`. Binding `daemon_ver` into both proofs means a peer without the key cannot tamper with the reported daemon version: a substituted version fails the server-proof check on the client and the client-auth check on the host.

The client MUST compare server proof in constant time, then require `ServerProof.daemon_id` to equal the connection-file daemon ID, then require `ServerProof.daemon_ver` to equal the connection-file `daemon_ver`. It MUST emit no `ClientAuth` until all three checks succeed. The server MUST compare client proof in constant time. `role` is unverified reporting metadata and MUST NOT affect privilege, admission, or capacity.

The proofs authenticate the reported `daemon_ver`; the connection-file comparison separately requires that authenticated value to match the same discovery snapshot as the key and daemon ID. An attacker who can rewrite the owner-only connection file can replace all three values, so secure publication remains part of the trust boundary.

Any malformed JSON, wrong array length, oversized message, nonce-generation failure, proof mismatch, daemon-ID mismatch, daemon-version mismatch, EOF, or deadline expiry MUST close the socket. No envelope may be read or written on a failed handshake. Mixed-generation key, daemon-ID, and daemon-version values therefore fail closed.

## 6. Envelope framing

### 6.1 Header

After authentication, peers exchange a fixed 20-byte header followed by `len` opaque body bytes. Integers are little-endian.

| Offset | Width | Field | Constraint |
| ---: | ---: | --- | --- |
| 0 | 4 | `len: u32` | `0..=67,108,864` |
| 4 | 1 | `type: u8` | `0..=11` per table below |
| 5 | 1 | `flags: u8` | valid bit fields below |
| 6 | 2 | `channel: u16` | 0 is control; routed channels are nonzero |
| 8 | 4 | `epoch: u32` | 0 on channel 0; routed epochs are nonzero |
| 12 | 8 | `corr: u64` | request correlation; 0 only where this document permits |

A reader MUST read all 20 header bytes, validate the complete header, and only then allocate/read the body.

Flags:

| Bits | Meaning | Values |
| --- | --- | --- |
| 0 | body encoding hint | 0 JSON/opaque application bytes; 1 binary |
| 1-2 | priority | 0 Passive, 1 Interactive, 2 Background; 3 invalid |
| 3 | last | final frame of a streamed message |
| 4-5 | admission class | 0 Normal, 1 Expedite, 2 Sheddable; 3 invalid |
| 6-7 | reserved | MUST be zero |

`Sheddable` is legal only on `Push` and `StreamData`; a `Sheddable` admission class on any other frame type is invalid flags and closes the generation (Section 6.3). Pure-header frames (`Cancel`, `Ping`, `Pong`, `Goodbye`) MUST set `binary = 0`, `last = 0`, and admission class `Normal`; priority MAY be any valid value. A conforming `Ping` therefore never carries flags whose mandated `Pong` echo the host would have to reject. Admission classes are preserved and validated for numeric compatibility; this single-module profile defines no deployment admission policy from them.

### 6.2 Frame types and direct-profile classification

| Value | Type | Direct-profile status | Direction and use |
| ---: | --- | --- | --- |
| 0 | `Request` | required | consumer to host; channel-0 control or routed opaque request |
| 1 | `Response` | required | host to consumer; unary or control success terminal |
| 2 | `Push` | reserved | decoded and fenced; host does not emit it in this profile |
| 3 | `StreamData` | required | host to consumer; zero or more nonterminal stream items |
| 4 | `StreamEnd` | required | host to consumer; terminal, usually zero body |
| 5 | `Error` | required | host to consumer; terminal canonical `ErrorBody` |
| 6 | `Cancel` | required | consumer to host; best-effort cancellation of matching request |
| 7 | `Ping` | required | host to consumer liveness probe |
| 8 | `Pong` | required | consumer to host; echoes Ping control identity and flags |
| 9 | `Hello` | reserved, role-invalid | external provider registration is unsupported; never valid from a consumer |
| 10 | `HelloAck` | reserved, role-invalid | external provider registration is unsupported; never valid on a consumer connection |
| 11 | `Goodbye` | required | either direction; route or connection teardown |

`Cancel`, `Ping`, `Pong`, and `Goodbye` are pure-header frames and MUST declare `len = 0`. A nonzero body is malformed. `Hello` and `HelloAck` numeric assignments remain reserved, but receiving either on an authenticated consumer connection is a role violation. The host MUST close that generation; it MUST NOT reinterpret the peer as a provider.

A consumer-originated `Response`, `Push`, `StreamData`, `StreamEnd`, or `Error`, and every host-originated `Request`, are role-invalid. The receiver MUST close the generation rather than extend this profile implicitly.

Frame legality after header decoding:

| Type | Required channel / epoch / correlation | Body | State-invalid disposition |
| --- | --- | --- | --- |
| `Request` control | `0 / 0 / nonzero` | tagged JSON | unknown operation gets terminal `unsupported_operation` |
| `Request` routed | `nonzero / nonzero / nonzero` | opaque | absent or stale route gets terminal `unknown_channel`; no handler dispatch |
| `Response`, `Error` | exact pending identity, nonzero correlation | opaque / canonical error JSON | client drops unmatched or stale terminal |
| `StreamData`, `StreamEnd` | exact pending routed identity, nonzero correlation | opaque; direct-profile StreamEnd is empty | client drops unmatched, stale, duplicate, or post-terminal frame |
| `Push` | current nonzero route, correlation 0 | opaque | client drops absent/stale route; host never emits in direct profile |
| `Cancel` | current nonzero route and pending nonzero correlation | empty | stale route or unknown/terminal correlation is idempotent no-op |
| `Ping` | `0 / 0 / nonzero` | empty | client returns matching Pong |
| `Pong` | exact outstanding Ping identity | empty | host drops unmatched Pong |
| route `Goodbye` | current `nonzero / nonzero / 0` | empty | stale/unknown route is idempotent no-op |
| connection `Goodbye` | `0 / 0 / 0` | empty | orderly generation close |

Any structurally illegal channel, epoch, correlation, body, or direction closes the generation. `StreamEnd` is not a pure-header frame at the framing layer, but the direct profile requires an empty `StreamEnd` body: receiving `StreamEnd` with `len > 0` is a structurally illegal body under the table above and closes the generation, even though frame alignment itself is intact. Valid but stale state uses the explicit dispositions above; it is not framing corruption.

### 6.3 Reading, limits, and corruption

The interoperability body maximum is exactly 64 MiB (`67,108,864` bytes). A conforming implementation MUST be able to accept one otherwise valid maximum-size frame on an admitted authenticated connection. A deployment MAY cap concurrent connections, aggregate buffered bytes, routes, pending correlations, handler tasks, queues, and diagnostics, but MUST NOT advertise conformance while rejecting an otherwise valid frame solely because its declared length is at or below 64 MiB.

Aggregate resource policy takes effect between frames, before admitting more connections/work, or after a complete frame reaches a profile/application limit. For example, `Handler` may return terminal `invalid_params` for its 1 MiB facade or 32 MiB transform limits after transport framing accepts the body. Local limits never change header bytes.

Waiting for the next frame on an idle connection is unbounded at the framing layer; idle lifetime is governed separately by liveness policy (Section 9.3). A published pool descriptor names one block that holds one complete header and body. The receiver MUST validate the publication sequence, block id, reuse generation, body length, and copied header against its own geometry and per-block records before exposing an owned payload lease, as `docs/payload-pool-protocol.md` Section 6 specifies. The lease keeps its block mapped until its single return, independently of the endpoint that received it.

Clean `Goodbye` followed by joined teardown is orderly connection close. Unexpected setup-socket EOF, an invalid pool descriptor, truncated declared frame, unknown type, invalid flags, nonzero channel-0 epoch, zero epoch on a routed channel, pure-header body, or body declaration above 64 MiB retires the connection without resynchronization or reuse of uncertain storage.

Writers MUST verify header `len` equals body length, reserve one block from the smallest fitting class of the frame's inventory, fill the reservation, and publish exactly once. Each direction has one logical writer. Descriptor consumption is FIFO by publication sequence, and a class or descriptor exhaustion is backpressure, not a smaller frame limit. Queued admission order is not a cross-class publication promise: a writer MAY publish an eligible pure-header control or an unrelated terminal from the reserved control and terminal inventories while an ordinary frame waits for ordinary capacity, subject to the ordering rules of Sections 8-10 (increasing consumer Request correlations, per-stream data before its terminal, shutdown terminals before `Goodbye`). A channel-0 `Request` is not such a control. A failed or underfilled reservation aborts without publication. Once publication begins, a missing terminal leaves the request outcome unknown.

### 6.4 Byte examples

The compact canonical `route.open` request defined in Section 7.2 is 167 UTF-8 bytes. Its `Request` header uses Interactive/Normal flags, control channel, epoch 0, correlation 1:

```text
a7 00 00 00  00 02  00 00  00 00 00 00  01 00 00 00 00 00 00 00
|--- len ---| ty fl | ch  |--- epoch --|--------- corr ----------|
```

Hex without spacing: `a700000000020000000000000100000000000000`.

A routed 44-byte Background/Normal request on channel 7, epoch 77, correlation 2 has header:

```text
2c000000000407004d0000000200000000000000
```

## 7. Control and application messages

### 7.1 Body rules and metadata bounds

Channel 0 accepts UTF-8 JSON only (`binary = 0`), with tagged request and response objects using the `op` field. The direct profile caps a channel-0 body at 65,536 bytes even though framing permits more. Oversize control requests receive terminal `Error{code:"invalid_control_request"}`. A channel-0 header declaring `len` greater than 65,536 already proves the violation: the host MAY emit that terminal as soon as header validation completes, MUST NOT buffer the oversize body, and drains and discards the declared bytes under the frame's absolute deadline to preserve stream alignment (deadline expiry closes the generation as usual). The early terminal is authoritative for its correlation even if the declared body then truncates, stalls, or EOFs: that later failure closes the generation per Section 6.3 without a further `Error`, the already-settled correlation stays `terminal`, and only other pending work becomes `outcome_unknown` at the close. This early rejection does not violate the Section 6.3 acceptance requirement, which applies to otherwise valid frames. Routed application request and response bodies remain opaque to transport and may be JSON or binary as flags indicate.

Before filesystem work or handler bind, host MUST enforce these UTF-8 byte limits:

| Field | Limit and validation |
| --- | --- |
| `op` | 64 bytes; nonempty; no NUL. Value recognition is not structural validation: an unrecognized `op` dispatches to operation classification (Section 7.4) and gets terminal `unsupported_operation`, not `invalid_control_request` |
| `module_id` | 128 bytes; nonempty; no NUL |
| `project_root` | 4,096 bytes; absolute platform path; no NUL |
| `harness` | 128 bytes; nonempty; no NUL |
| `session` | 256 bytes; nonempty; no NUL |
| `identity.principal` | optional string; 256 bytes; nonempty; no NUL |
| `consumer_identity.module_id` | 128 bytes; no NUL |
| `consumer_identity.launch_nonce` | 256 bytes; no NUL |
| each consumer capability | 64 bytes; at most 32 entries |
| `admission_facts` | at most 8,192 encoded bytes and 32 nesting levels |
| `identity.credential_fingerprints` | optional object; keys only `amazon-bedrock`, `anthropic`, `google`, `openai`; at most 4 entries; each value exactly 64 lowercase hex |
| `identity.provider_addresses` | optional object; keys only `amazon-bedrock`, `anthropic`, `google`, `openai`; at most 4 entries; each value the string `not_moved` or, for a key other than `amazon-bedrock`, an address of 1 to 4,096 bytes of visible ASCII (0x21 to 0x7E): `http://` or `https://` in lower case, a host of one or more ASCII letters in lower case, digits, `.`, `-` and `_`, or an IPv6 address in brackets, written with one or more hexadecimal digits in lower case, `:` and `.`, an optional `:` with a port of 1 to 5 digits, the first not `0`, from 1 to 65,535, and then nothing or a path that begins with `/`; no `@`, `?`, `#` or `\` anywhere |

Malformed JSON, duplicate recognized fields, invalid UTF-8, invalid field type, excessive nesting, out-of-range field, or relative project root receives terminal `invalid_control_request` for that correlation. Unknown fields are ignored for published serde forward compatibility but still count toward body and nesting limits. `admission_facts` size is its compact UTF-8 JSON serialization; collection depth is 1 at the subtree root and increases for each nested object/array. No handler callback or filesystem work runs on rejection. `BindIdentity` still grants no authority. Host MAY verify an absolute project root against its real filesystem when handler semantics require it; caller and handler MUST NOT derive privilege from existence or path spelling. Error `code` is stable; `message` is diagnostic unless this document states exact text.

### 7.2 `route.open`

Required compact canonical request:

```json
{"op":"route.open","target":{"kind":"tool_provider","module_id":"context"},"identity":{"project_root":"/workspace/project","harness":"opencode","session":"session-1"}}
```

Optional `consumer_identity` is `{module_id, launch_nonce}`. Optional `consumer_capabilities` is an array of strings. Optional `admission_facts` is any bounded JSON value. Managed callers may include `identity.credential_fingerprints`, a provider-to-HMAC map derived from the authenticated connection bearer and the owner's selected credential source. The derived key is `HMAC-SHA256(connection_key, "eidnara-model-execution-credential")`; each value is `HMAC-SHA256(derived_key, preimage)` rendered as 64 lowercase hex. The `harness-provider-source` preimage encodes every field as `<decimal UTF-8 byte length>:<bytes>`: the canonicalization tag, the harness, the canonical provider, and the source kind. Source kind `env` then appends each row entry in row order as name, value byte length as decimal text, and value, omitting an empty or absent optional token. Source kind `aws_profile`, used for `amazon-bedrock` when the owner selected an AWS profile, appends `profile`, `region`, `config_file`, `credentials_file`, and `sso_cache_root`; it carries no token, graph digest, or host-minted identifier, so token rotation keeps the claim and a bearer change replaces it. A harness that calls the provider at another address than the provider's own, or that has not said yet at which, claims it by 64 zeros, whether it has a credential for it or not. No HMAC gives that value. A host calls each provider itself, so it answers `"differs"` to that claim, whether it holds a credential for the provider or not, refuses the model calls of the route by that provider, and never takes it for the first claim described below. The host recomputes the claim per bearer and compares in constant time. Values are protocol-internal and never credentials. Absence means no claim/capability/facts; it is not a denied claim. The bearer key remains authority. The response may carry `credential_differences`, an object with one member for each provider whose credential is not the same on both sides: `"differs"` where both hold one, `"absent_on_host"` where only the route claims one, `"absent_on_route"` where only the host holds one. For a provider that the host holds no credential for, the first claim that an accepted route of the harness makes for it stands in its place for as long as the host runs, and a refused `route.open` leaves that place free: a route with that claim reads `"absent_on_host"`, and one with any other claim reads `"differs"`. The object names no provider that neither side holds a credential for: a route that claims none for a provider and finds no word for it here knows that the host holds none either. The host compares for the request's harness, whatever the target. An empty object says that every provider agrees. An absent member says that nothing was compared, as for a harness other than `opencode` and `pi`, and a client MUST NOT read it as agreement. A host started without any credential answers one of these two for each claimed provider. The member is diagnostic: it holds no claim and no credential, and the route binds whatever it says. A client ignores a provider or a value it does not know. The response may also carry `address_differences`, an object with one member for each of the four providers of Section 7.1 for which the route brings no entry of `identity.provider_addresses` (below), or brings another than the host keeps for the harness: `"absent_on_route"` where the route has none, whether the host keeps one or not, and `"differs"` where the route has an entry and the host keeps another. An entry of the route for a provider of which the host keeps none has no member. The host compares for the request's harness, whatever the target, once it has kept what the route brings first. An empty object says that the route has an entry for each of the four and that none differs from a kept one; it says neither that the host keeps one nor that a call would be made. An absent member says that nothing was compared, and a client MUST NOT read it as agreement. On an accepted `route.open` of `opencode` or `pi` the host sends the member, also where it is empty. It holds no address and no claim, and the route binds whatever it says. A credential's word and an address's word are two facts, and a provider can have both. A client ignores a provider or a value it does not know.

Managed callers may also include `identity.provider_addresses`, a map from a provider to where the caller's harness sends that provider's calls: an address, where the harness's own configuration changes nothing of the provider but the address, or `not_moved`, where the harness sends them to the provider's own address, or for a provider that the harness's configuration only switches off or that the user has no credential for, which it does not call. For `amazon-bedrock` the value is `not_moved` alone, and it says that the harness's own configuration of its providers names no other address for it than the one its environment names; where the calls of the host's Pi children go is the `bedrock` object's to say (Section 13.7). Where the harness's own configuration moves it, the caller states no entry, and the host makes no Bedrock call for that route. A provider without an entry is one of which the caller states nothing, and the host reads it neither as `not_moved` nor as an address; `null` in the member's place reads as an absent member, and an empty object states nothing. A member that is neither an object nor `null`, a member or a key stated twice, a key outside the four or a value outside the form of Section 7.1 refuses the whole `route.open` as `invalid_control_request`, with a fixed message that holds no part of the member, so a caller states no entry for an address outside that form. The host keeps in memory, for each harness and provider, the first entry that an accepted route of the harness brings under a claim for that provider that is the host's own, or that is the first claim standing in the host's place (above), for as long as it runs. A route without an entry for the provider leaves that place free, and so do a refused `route.open` and a route whose claim for the provider is another, the 64 zeros included, or is missing: such a route states its entry for itself alone. An entry of a route agrees with the kept one where both are `not_moved` or both are the same bytes; a missing entry agrees with nothing, and no entry agrees where the host keeps none. The host makes a route's model call for a provider only where the route's claim for it is the host's own, the route's entry for it agrees with the kept one, and that entry is `not_moved`. The daemon's own route for a model call carries the entries of the binding that the call is made for where the two name one harness, and none where they name two. The memory reviewer's calls under the deployment owner's activation record (Section 7.6) belong to no route: the host makes one for a project only while that project has an open route of `opencode` or `pi` to the `context` module and each such route states `not_moved` for the provider of the call, and for `amazon-bedrock` only where the `bedrock` object names no `endpoint`. An address grants no authority and can hold a secret in its path: no log and no error holds one, and a status shows no more of it than Section 7.6 says.

Optional `identity.principal` names the principal on whose behalf the route is opened. A client writes the member only where it names a principal, so the compact canonical request above, which names none, stays 167 UTF-8 bytes. The member is a claim that any holder of the connection key may make with any value; it is not the local security principal of Section 2, and it grants nothing. It selects which records the route serves: a record that the daemon keeps for one principal alone is served only on a route of the record's project that names that principal, and on a route that names another principal or none it is treated as a record of another project is. An `erase_project` includes such a record, and `kernel.project.show` counts it where it is a live decision of the domain `memory`, even on a route of the project that names another principal or none (Sections 7.17 and 7.19). `kernel.project.export` answers the revisions of such a record there too, or counts the record in `left_out` (Section 7.23). The member also decides which sessions the requests of the route are refused (below), and no `route.open` is refused for it.

The daemon keeps a record for one principal alone under a scope of two terms: the project's term and one exact `entity` term. The `entity` value is `principal:` followed by the 64 lowercase hexadecimal digits of the SHA-256 digest of the concatenation of the ASCII bytes `eidnara.principal.v1`, the decoded principal's UTF-8 byte length as an unsigned eight-byte big-endian integer, and those UTF-8 bytes unchanged. For `alice`, the 33 input bytes are the 20 ASCII bytes of `eidnara.principal.v1`, then `00 00 00 00 00 00 00 05`, then `61 6c 69 63 65`; the `entity` value is `principal:87e9eb5ef64cbb861e3b6fdc4ccbc203a68960f1c4335dc2bbbed534c7a63fc5`. A row of a `kernel.read` page carries its scope as `scope_id`: `project:` and the 64 lowercase hexadecimal digits of the project's digest for a record kept for the project, and that string, a colon and the `entity` value above for one kept for one principal alone. A client tells the two apart by the term `:principal:` and reads nothing else from it; a row whose `scope_id` is `null` or of another form is neither.

The response may carry `harness_unavailable`, a string of the form `^[a-z][a-z_]{0,63}$`. The host then has no runner for the request's harness at this moment and refuses every model call of that harness with the code `harness_unavailable`; the string is the subreason, such as `descriptor_absent`. The host opens and hashes no runner for this answer. Where it cannot tell within 250 ms, it opens the route with what it last found for that harness since its start: with the subreason of that time, and without the member where it had found a runner or nothing yet. So an absent member does not say that a call would run: a call can find the runner broken, the host may not have known in time, and a host that does not know the harness, or that is older than the member, sends none. The member is diagnostic, as `credential_differences` is: the route binds whatever it says. A client takes a subreason that it does not know as it takes one that it knows, and reads a value of another form as an absent member.

Successful response MUST retain the tag:

```json
{"op":"route.open","route_channel":7,"route_epoch":77}
```

The direct profile routes exactly three static target pairs. Classification runs only after every structural bound in Section 7.1 held, and each rejection is one stable terminal code:

| `target.kind` | `target.module_id` | Result |
| --- | --- | --- |
| `tool_provider` | `context` | handler bind for the Eidnara component |
| `management_surface` | `local_embeddings` | handler bind for the LocalEmbeddings component |
| `management_surface` | `model_execution` | handler bind for the ModelExecution component |
| `tool_provider` | `local_embeddings` or `model_execution` | terminal `target_unavailable` (known module, unsupported role); zero bind calls |
| `management_surface` | `context` | terminal `target_unavailable` (known module, unsupported role); zero bind calls |
| any recognized kind above | any other module | terminal `unknown_module`; zero bind calls |
| any other kind (`internal_service`, model-runner kinds, unknown strings) | any module | terminal `target_unavailable`; zero bind calls |

A successful classification carries the validated typed target into the handler bind, so the composite dispatches on host-validated data and never re-parses the client body. The LocalEmbeddings target stays in this matrix even when its model bundle is missing or invalid: classification still succeeds, the bind is invoked, and the component rejects it with terminal `artifact_invalid` (Section 7.5.1). The ModelExecution component serves the five-operation LLM-run management protocol consumed by `HistorySummarizerProducer` (`session.send`, `session.subscribe`, `run.status`, `run.cancel`, `session.delete`); its application protocol is specified by the ModelExecution component that implements it, not this section. That protocol's load-bearing properties for this profile are: run lifetime is detached from transport lifetime (waiter loss never stops a run; only `run.cancel`, `session.delete`, or host shutdown does, and each terminates and reaps the complete harness subprocess group before settling), run state is process-local and bounded (a restarted host reports old run IDs as strict `missing`), and subprocess execution is confined to the hardened OpenCode/Pi adapter trust boundary (no shell, private prompt delivery, provider-scoped child environment, bounded redacted output). Before `session.send` creates a run, ModelExecution checks the requested provider's credential and the route's entry of `identity.provider_addresses` for it as Section 13.7 says, by what the route stated when it was opened; a send that it refuses returns `credential_unavailable` with the subreason and spawns no child. The subreason is the closed credential subreason of a missing, oversize, unsupported or changed row, or `provider_address_mismatch` where the credential is the host's own and the entry allows no call. Only a host that verifies credentials sends that code. A caller sends the text to no other provider for it, since the user has not asked for that, so each of the daemon's chains of models ends there. On `session.send`, `harness_unavailable` says that the harness itself cannot run, whatever the provider, and it is answered before the credential and the entry are looked at. A ModelExecution bind additionally requires harness `opencode` or `pi`; any other harness is rejected at bind with `invalid_identity` and no run state. Dynamic routing, provider discovery, and `internal_service` routing remain outside this document.

The direct component exposes no `thalamus` resolver route. A facade request without an explicit or route-bound session returns the existing typed `session_unresolved` result locally and opens no resolver transport route. Bound sessions retain their proven direct path, and the facade refuses a session with `session_unresolved` and the message `this session is not open on this route; start a new session.` where the session has transform lineage under another root and the daemon holds no accepted transform of it on the route's own. The Context methods `session.delete`, `session.status`, `session.recomp`, `session.flush`, `session.wrapup`, `todo_state.set`, `agent_drops.append`, `guidance.get`, `manifest.get`, `state_sync` and, on a route whose memory is on, `memory_classifier.run_task` answer the same refusal on a bound route where the session has transform lineage under another root and the daemon holds no accepted transform of it on the route's own; a refused call changes nothing of the session, except that a `session.delete` refused in the memory store's delete does not undo the steps it has already taken (Section 7.9). A `session.delete` checks stored transform lineage again under the capture gate, ahead of any change, and again inside the memory store's delete of the session. At both checks it applies the root and principal rules to the stored lineage; it carries its earlier proof into those checks only if the initial check found durable transform cache state for the session and no intervening deletion may have invalidated the proof. Each check answers the same `session_unresolved`. A refusal at the gate changes nothing of the session. A refusal inside the memory store's delete of the session writes nothing in that delete, but it has already fenced the session's failed-command handoffs and earlier named-file observations. With a Kernel it has also abandoned the pending sources that its write ahead of the Kernel takes (Section 7.9), retired the bound project and harness's captured sources for the session and their uncited evidence, and marked its live use-outcome records deleted; without a Kernel it has changed neither store. Where a session is proven on several roots, a `session.delete` served on one deletes the memory-store rows owned by the session id for all of them; session notes go only from the route's notes project, and capture queues follow Section 7.9. On each root where `session.status` is served, `pass_trace.receive_count` counts the passes recorded for that session id across the roots. On a route whose memory is off, `memory_classifier.run_task` answers `authority_not_module` once the route and its bound session have passed, whatever lineage the session has, and reads no store. The Context methods `status`, `health` and `diagnostics` answer it too where the request names a string `session_id`, which MUST be the route's bound session: a route bound to another session answers `session_mismatch`, and an unbound route `route_unbound`. Where the session has transform lineage under another root and the daemon holds no accepted transform of it on the route's own, a `transform` is accepted, and the route's root gains lineage, only where its window holds no `mid` and no role over 128 bytes, projects, which a window with a repeated `mid` or with a tool result behind its head whose call it lacks (Section 7.10.3) does not, and shows the conversation that the daemon holds: by one message, not synthetic and with at least one content block, whose identity, made of the request alone, equals block by block the one stored under its `mid`; or, where the session has no history segment and every stored message identity, if any, records that the daemon withheld some or all of that message under the transient tool rule of Section 7.9, by the ids alone of the first live message, with at least one content block, and of the newest live block, each that the session's stored state names, where it names at least one. Any other `transform` is answered the same refusal and commits nothing. `transform.boundary` asks only the principal's part of this rule, and only on a route that names a principal. On a route that names a principal, each request that asks this rule, a `transform` whatever its window shows, is answered the same refusal, also where the session is proven on the route's root, where the daemon holds, for the session on any root, an accepted transform of a route that named another principal or a stored state that such a route made ahead of any pass, and on no root one of a route that named this principal. An accepted transform that leaves no stored state of the session counts here for no principal. In every other case, and on a route that names no principal, the root alone decides for requests other than `transform.boundary`. An accepted transform or stored state for which the store holds no principal's mark, as a build that recorded none left it, counts here as one of a route that named none. A `transform` with `lineage_switched` that is not marked `is_subagent` and whose descent edge is well formed (Section 7.10.3) is answered the same `session_unresolved` refusal, and copies nothing, where a conversation that the edge names as prior, in `prior_conversation_key` or in an entry of `constituents`, has transform lineage under another root and the daemon holds no accepted transform of it on the route's own, or is refused to the route's principal as above, whatever the window shows. For these refusals, a descent proves the pass's `session_id` on the route's root when its copy commits, even if the pass later fails; the copy counts as an accepted transform of no principal. For these refusals, the lineage row that `todo_state.set`, `session.flush` or `state_sync` writes when it makes the session's stored state (Section 8.2) counts as an accepted transform, on the root it proves, of the route that made the state. If a read of the open store by which the daemon decides this refusal fails, or if the daemon runs out of attempts because deletions of sessions keep overtaking a durable lineage lookup or first accepted transforms of a principal, first lineage of a root or other descents that write, each on any session, keep overtaking a descent, it answers `store_unavailable`, not `session_unresolved`, except that a failed read inside the memory store's delete of the session answers `store_write_failed`. While no store is open, the daemon decides this refusal by what its process holds alone, accepted transforms and live transform routes, so a method that reads no store, as `manifest.get`, is served where these name no other root and hold nothing that refuses the session to the route's principal as above. Transform lineage for a session is any of: a transform the host accepted on a root in this process, durable transform cache state for the session, a live transform route bound for it, or a root that the daemon holds as the one whose route made the session's stored state ahead of any pass; a session is proven on a root only by lineage on that root. An accepted transform overtaken by a deletion of any session leaves its session unproven on the route's root unless this process still holds it proven there or the store proves it there. A bound session with no transform lineage at all is the conversation directly: nothing contradicts the route-bound identity, and the plugins bind the harness's own session id. The same rule applies to every harness the direct component admits; `harness` is a scoping claim, not authority (Section 2).

### 7.3 `catalog.list`

Requests MAY omit `module_id` to list all entries or supply a filter. Unknown filters return an empty `modules` array, not an error:

```json
{"op":"catalog.list","module_id":"not-linked"}
```

```json
{"op":"catalog.list","generation":1,"modules":[],"host_ops":["route.open","catalog.list","host.shutdown","host.status","host.projects"]}
```

An unfiltered request MUST return exactly three entries (`context`, then `local_embeddings`, then `model_execution`, in that deterministic order), and an exact-module filter MUST return that one entry, each derived without lossy rewriting from its startup manifest:

| Response field | Required value |
| --- | --- |
| `op` | `catalog.list` |
| `generation` | current catalog-state generation |
| `modules[i].module_id` | `context`, `local_embeddings`, or `model_execution` |
| `modules[i].module_version` | that manifest's exact build version |
| `modules[i].roles` | that manifest's complete `provides` array, including tool schemas |
| `modules[i].control_ops` | implemented module control operations only; the direct profile never includes `wake.create` |
| `host_ops` | `route.open`, `catalog.list`, `host.shutdown`, `host.status`, `host.projects` |

The LocalEmbeddings and ModelExecution entries are immutable identity, not readiness: each stays in the catalog even when its component cannot currently serve a bind (Section 7.5.1). The direct host is final-decision unsupported for `wake.create`: an advertised `wake.create` entry is an ownership certificate for the complete scheduled-wake lifecycle (durable scheduling, agent-callable lifecycle operations, backlog adoption, and readiness withdrawal), not a readiness hint, and the direct profile owns none of it. Wake-plane probing therefore remains fail-open against this profile; only a future host that owns the complete lifecycle may advertise the capability. `generation` changes only when catalog content changes and is unrelated to connection generation.

### 7.4 Operation classification

`route.open`, `catalog.list`, `host.shutdown` (Section 7.6), `host.status` (Section 7.6), and `host.projects` (Section 7.24) are the only required channel-0 operations. Every other operation receives terminal `unsupported_operation`; host stays connected if framing remains valid. `host.status` reads the last completed host-owned health snapshot; it never invokes a handler callback on the requesting connection and exposes only the host's wire word, closed component states, sanitized metrics and the `shared_memory` diagnostics, never handler detail text. `host.projects` invokes a Context handler callback for the requesting connection without binding a route.

Canonical error body:

```json
{"code":"unknown_module","message":"module context-next is unavailable"}
```

Errors may add an advisory retry delay:

```json
{"code":"queue_full","message":"query admission capacity is exhausted","retry_after_ms":50}
```

`retry_after_ms` is an optional unsigned integer. It tells the caller how long to wait before retrying; it is not a lease or an admission guarantee. Clients MUST accept error bodies without it and MUST ignore unknown error-body fields. A host omits it when no operation-specific delay applies.

`Error` terminates only its matching correlation. It does not itself close a route or connection unless the error table below says so.

### 7.5 LocalEmbeddings application protocol

Routed requests on the `local_embeddings/management_surface` route are UTF-8 JSON objects (`binary = 0`) of the shape `{"method": string, "params": object}`. Successful responses are JSON objects whose operation payload lives under a `result` object. Failures are transport `Error` terminals with the canonical `{code, message, retry_after_ms?}` body. The service implements exactly four methods (`models.list`, `embed.query`, `embed.batch`, and `embed.result`) and MUST NOT add job-management, health, cancellation, or model-management methods. Legacy field aliases (`entries`, `items`, `results`, `embedding`, `complete`, `cursor` as a response field) are TypeScript read compatibility only; the Rust host MUST NOT emit them.

#### 7.5.1 Validation, bounds, and error codes

Every request body is parsed strictly: duplicate object keys, non-object roots, invalid UTF-8, unknown `method` values, wrong field types, and out-of-bound sizes are rejected before hashing or inference. Whole-body nesting is bounded at 8 levels, counted so that each open object or array is one level and a scalar or key is one more level below its container: at most 7 nested containers may hold a value, an empty 8th container is accepted, and a value nested inside 8 containers is rejected before typed decoding. So `{"a":{"b":{"c":{"d":{"e":{"f":{"g":1}}}}}}}` is valid and `{"a":{"b":{"c":{"d":{"e":{"f":{"g":{"h":1}}}}}}}}` is not; no valid request needs more than 5 levels. JSON delimiters inside strings never count toward depth. `embed.batch` accepts between one and `max_batch_items` elements inclusive, and rejects the element after the maximum before decoding any of its fields. The host's resident-byte cap (`max_resident_bytes`) additionally covers LocalEmbeddings request parser scratch and request-owned inputs (query text, queued batch items, retained job key and item metadata, and the id/hash copies a ready result page holds while its response is encoded) as named logical payloads; it is an accounting boundary, not an exact process-RSS claim. Those payloads draw on a reserved slice of the cap that is separate from the pool admitting inbound frames, so LocalEmbeddings parse scratch and retained job inputs can never delay or fail another connection's frame admission, and the LocalEmbeddings queue and retained-result limits below remain separate, independent gates. A body whose parse reservation exceeds that reserved slice can never be served by this host and is rejected as `schema_violation`, not `queue_full`, so a client does not retry a permanently unservable size.

`embed.query` admits one running query plus at most `max_waiting_queries` waiters. The default is zero, preserving immediate loss-system rejection. Once all `1 + max_waiting_queries` slots are held, the next query receives `queue_full` with `query_retry_after_ms`. Query waiters are served in the order they register for the CPU permit, ahead of waiting `embed.batch` texts; after eight consecutive query grants made while a batch text waits, the next grant serves the oldest waiting batch text. This bounds each waiter's wait in both classes and rules out starvation; concurrent requests have no wire-level total order, so the host does not promise that service order matches admission order. A queued query retains its decoded text charge, observes the original request deadline, and performs no engine call if its deadline expires, its route disappears, or shutdown signals its queued work before it obtains the CPU permit. A deadline that expires while the engine call is already running fails the request as `timeout`: a vector produced after the deadline is discarded rather than returned. Startup validates that all query slots, the full queued-batch byte budget, and the worst parse reservation fit together in the reserved scratch pool, and that the query slots leave at least one free general handler-task slot; an infeasible combination of configured limits fails host startup with the violated bound rather than silently disabling the lane. The scratch pool carries headroom for up to four waiters at the default text limits; a larger `max_waiting_queries` requires lowering `max_queued_request_bytes`, `max_text_bytes`, or another queue budget, and the rejection message names the candidates.

The application error vocabulary is closed:

| Code | Meaning | Retry disposition |
| --- | --- | --- |
| `queue_full` | admission capacity (job count, aggregate queued request bytes, or query-lane slot) exhausted before admission, or the fail-fast resident-byte reservation for request parsing, input ownership, or a result page could not be acquired; in every case no state was created | bounded client-side retry; every `queue_full` carries a retry hint: query-lane admission rejection carries the configured `query_retry_after_ms`, and batch admission, parse-reservation, and result-page reservation rejections carry the configured `retry_after_ms` |
| `model_loading` | reserved; not emitted by the current host: a bind of a lane that is not loaded is rejected with `module_reloading` (Section 10.2), and a failed load surfaces as bind-time `artifact_invalid` | bounded retry |
| `timeout` | request-scoped deadline expired host-side | caller policy |
| `artifact_invalid` | bundle missing/invalid (bind rejection) or response identity guard failed | permanent; no retry |
| `substitution_rejected` | request named a model/fingerprint/epoch the lane does not serve, or `allow_equivalent`/`accept_declared` was not `false` | permanent |
| `not_certified` | reserved; not emitted by the current host: certification faults surface as bind-time `artifact_invalid` | permanent |
| `probe_required` | reserved; not emitted by the current host: probe faults surface as bind-time `artifact_invalid` | permanent for this incarnation |
| `idempotency_conflict` | retained `request_key` reused with a conflicting payload | permanent |
| `schema_violation` | malformed request, hash/key mismatch, bad cursor, bound violation, or a body whose resident requirement exceeds the host's entire resident capacity | permanent |
| `module_restarted` | job unknown to this host incarnation (restart, expiry, or eviction) | resubmit the same page once from cursor `null` |
| `cancelled` | client `Cancel` (Section 9.2) or host shutdown cancellation won | caller-requested cancellation: no generic retry. Host-shutdown cancellation is evidence about one host incarnation: the TypeScript embedding client retries it as a transport-class failure within the caller's deadline so the retry can land on the restarted incarnation |

The host-generic `internal_error` (Section 7.4) additionally covers response construction or task failure on a routed local_embeddings correlation, including a batch worker that exits without publishing: that is a host task failure, not a lane fault, so the lane keeps serving and the code stays retryable.

Every capacity is finite and host-owned; request fields can never select capacities, models, or filesystem paths. Defaults: 1 concurrent CPU inference, 64 admitted jobs, 64 MiB aggregate queued request text, 64 retained completed jobs, 64 MiB retained vector bytes, 64 items and 8 MiB total text per batch, 1 MiB text per item or query, 16 vectors or 2 MiB encoded output per result page, 15-minute completed-job retention. Query-lane admission errors advise a 50 ms retry delay through `query_retry_after_ms`; this setting is independent of the 50 ms batch job and pending-result polling cadence.

#### 7.5.2 `models.list`

Request `params` MUST be an empty object (or absent). Result:

```json
{"result":{"models":[{"model":"tiny-test-model","fingerprint":"<hex>","table_epoch":1,"dims":8,"max_input_tokens":8,"max_input_bytes":1048576,"certified":true,"status":"ready","provenance":{"source":"owner-provisioned"},"recommended_batch":{"rows":16,"token_budget":8192}}]}}
```

Exactly one model is served: the certified bundle pinned at startup. `fingerprint` covers the complete embedding-space contract (artifact hashes, dimensions, pooling, output selection, truncation, quantization, and fixed L2 post-processing). `table_epoch` is the manifest's destination-table epoch. `max_input_tokens` is the bundle's own truncation window: text longer than this window is silently truncated by the tokenizer while the item's `content_sha256` still covers the whole text. `max_input_bytes` is the host's UTF-8 byte ceiling for each query or batch item. Clients MUST size chunks against both values rather than assume a fixed token-to-byte ratio.

#### 7.5.3 Fixed lane constraints

Every `embed.*` request MUST carry the fixed constraints and the host MUST validate each one exactly:

```json
{"model":"tiny-test-model","required_fingerprint":"<hex>","required_epoch":1,"allow_equivalent":false,"accept_declared":false}
```

A wrong model, fingerprint, or epoch, or either flag not literally `false`, is terminal `substitution_rejected`. The service never adapts a response to a different model or embedding space.

#### 7.5.4 `embed.query`

`params` adds `text` (bounded string) and optional `deadline_ms` (bounded positive integer). The response is synchronous and carries complete lane metadata:

```json
{"result":{"model":"tiny-test-model","fingerprint":"<hex>","table_epoch":1,"dims":8,"done":true,"vectors":[{"id":"query","content_sha256":"<hex of text>","vector":[0.1,0.2]}]}}
```

`embed.query` is a pure computation: it creates no job, no ledger state, and no retained result, which is what permits the TypeScript client's `outcome_unknown` retry without an idempotency token. Route loss cancels only the response wait; a started native inference call is joined by the LocalEmbeddings incarnation tracker, never orphaned.

#### 7.5.5 `embed.batch`

`params` adds `request_key` (64 lowercase hex chars) and `items`, a bounded ordered array of `{"id": string, "text": string, "content_sha256": string}`. The host recomputes each item's UTF-8 SHA-256 and the canonical request key (Section 7.5.7); any mismatch, duplicate ID, or bound violation is `schema_violation` with zero job creation. A valid batch always returns an ephemeral job descriptor, never inline vectors, even when inference completes immediately:

```json
{"result":{"job_id":"<opaque>","request_key":"<echoed>","done":false,"status":"queued","retry_after_ms":50}}
```

Reusing a retained `request_key` with the byte-identical canonical payload returns the same `job_id` and runs inference at most once while that job is queued, running, ready, or failed with a permanent code. A retained job that failed with a retryable code (`internal_error`, a batch worker that exited before publishing) is the one exception: the identical resubmission evicts it and admits a new job with a new `job_id`, because the key is canonical over the payload and the caller has no other way to retry. Reusing it with any differing payload (order, IDs, texts, or hashes) is terminal `idempotency_conflict`; the original job is never replaced or rerun. Jobs are process-local and host-incarnation-fenced: they do not survive restart, and the durable recovery authority is the TypeScript ledger.

#### 7.5.6 `embed.result`

`params` adds `job_id`, the echoed `request_key`, and `cursor`: JSON `null` for the first page, else the opaque `next_cursor` from the previous page. While work is pending the response is explicit and cannot be mistaken for an empty result:

```json
{"result":{"job_id":"<opaque>","done":false,"status":"running","retry_after_ms":50}}
```

Ready results are returned as ordered bounded pages preserving input order. Every non-final page carries `done:false` and a non-null `next_cursor`; the final page carries `done:true` and no `next_cursor`:

```json
{"result":{"model":"tiny-test-model","fingerprint":"<hex>","table_epoch":1,"dims":8,"done":false,"next_cursor":"<opaque>","vectors":[{"id":"item:0","content_sha256":"<hex>","vector":[0.1]}]}}
```

Cursors are opaque and bound to their job. A malformed, cross-job, or never-issued cursor is `schema_violation`. Any previously issued cursor (including `null`) MAY be replayed and re-serves the same page, so a lost response is retried with the same cursor. A `job_id` from another incarnation, or one that is unknown, expired, or evicted, is `module_restarted`, the client's single resubmission rule. A failed job reports its terminal error code on `embed.result`.

#### 7.5.7 Canonical request key

The request key is the lowercase-hex SHA-256 of a canonical JSON object with keys in this exact order and JavaScript `JSON.stringify` string escaping:

```text
{"accept_declared":false,"allow_equivalent":false,"content_sha256":[...ordered recomputed hashes...],"ids":[...ordered ids...],"model":"<model>","op":"embed.batch","required_epoch":<int>,"required_fingerprint":"<fingerprint>"}
```

Golden vectors (model `tiny-test-model`, fingerprint `fp-1`):

| Case | Inputs | Key |
| --- | --- | --- |
| empty items, epoch 1 | `ids:[] content_sha256:[]` | `581e663acbdeee7021b440822f8f054afa1089ca89f3be3585bf0e8032502186` |
| two ASCII items, epoch 1 | ids `item:0`,`item:1`; texts `hello world`, `second text` | `ce9a0b29a7c3339ba91851d71b1164f93a35ea6053629f1e9a97ac26c2c02ece` |
| escaped + non-ASCII, epoch 7 | id `id "q"\ü\n` (literal quote, backslash, u-umlaut, newline); text `café \u2028 "quoted\" \n tab\t` | `abdb2e55e593fb0f05dfd9f01e3bbaba88f88452daa01cf19bb1ba43da933979` |

Both languages MUST produce identical bytes: UTF-8 pass-through for non-ASCII, two-byte short escapes for `"` `\` and control characters `\b \t \n \f \r`, six-byte `\u00XX` for remaining control characters, and no escaping of U+2028/U+2029. The host additionally stores a server-side payload digest that includes the item texts, so a repeated key is classified as same-payload (job reuse) or conflict.

#### 7.5.8 Traceability

| Rule | Verified by |
| --- | --- |
| target matrix and catalog (Section 7.2, 7.3) | `crates/host-runtime/tests/composite_routing.rs` |
| reserved pending/task classes, declaration floors, and retained-byte ingress subtraction (Section 8.3) | `crates/host-runtime/tests/dispatch.rs`, `crates/host-runtime/tests/handler_contract.rs` |
| bundle identity, offline CPU inference, degraded isolation | `crates/host-runtime/tests/local_embeddings_bundle.rs` |
| request validation, bounds, idempotency, cursors, restart fencing | `crates/host-runtime/tests/local_embeddings_protocol.rs`, `crates/host-runtime/tests/local_embeddings_jobs.rs` |
| depth boundary (7 containers holding a value valid, 8 rejected, strings inert) | `crates/host-runtime/src/local_embeddings/protocol.rs` (unit tests), `crates/host-runtime/tests/local_embeddings_protocol.rs` |
| batch item bound rejected before decoding the extra element | `crates/host-runtime/src/local_embeddings/protocol.rs` (unit tests) |
| resident reservation: reserved scratch pool independent of frame admission, fail-fast `queue_full`, permanent rejection above the slice, no state, exact release | `crates/host-runtime/src/config.rs` (pool-split unit test), `crates/host-runtime/src/wire.rs`, `crates/host-runtime/src/local_embeddings/jobs.rs` (unit tests), `crates/host-runtime/tests/local_embeddings_protocol.rs` |
| four operations over a real authenticated route, shutdown cleanup | `crates/host-runtime/tests/local_embeddings_roundtrip.rs` |
| request-key golden vectors | `crates/host-runtime/src/local_embeddings/protocol.rs` (unit tests); the matching TypeScript golden test is a Handoff item with the embedding pipeline (`pml.4`) |
| durable ledger recovery, receipts, atomic application | no check in this tree: the durable recovery authority for `embed.batch` is the TypeScript ledger (Section 7.5.5), and its storage suite is a Handoff item with the embedding pipeline; no Rust suite exercises it |

### 7.6 `host.status` and `host.shutdown`

`host.status` is a bearer-authenticated, route-free readiness observation:

```json
{"op":"host.status"}
```

The response has `op:"host.status"`, `health:"ok|degraded|failing"`, `wire_digest` with the
host's wire word (Section 1), and a sanitized `metrics.components` object. The fixed profile reports Context
`storage_state` as `ready | starting | unavailable`, LocalEmbeddings
`local_embeddings_state` as `ready | idle | starting | degraded | unsupported`, and ModelExecution
`model_execution_state` as `ready | unavailable`: it is `ready` while the host has a runner for one
harness at least and a credential that it can use. It reads the latest host-owned health
snapshot and sends no routed application body. During post-publication
activation, starting components refresh on a bounded 50 ms cadence; after
activation settles, polling returns to the configured health interval.
Handler detail strings are tainted and omitted.

`idle` is a healthy state: the host has a model bundle, nothing has needed it,
and neither the model nor the ONNX Runtime is loaded. The first need begins the
one load. A healthy model then stays loaded until the host stops, needed or not;
a fault that disables the lane lets go of it, and the lane stays off until the
host is started again. A need is either a lifecycle slice
of the search projection that finds both admission records under the data home,
or a bind of `local_embeddings`, which is rejected with `module_reloading` until
the load settles. A search begins no load and uses the lane where that is ready. While no
component starts, the snapshot is as old as the health interval allows, so
`idle` may still be reported for that long behind the begin of a load.

A runtime that does not load and a bundle that fails its certification are
reported as `degraded` after the first need. A Linux start from stopped may use
a recorded full check that matches the selected generation's manifest and
directory identity. That start checks the generation's layout and the type,
ownership, link count, mode and size of its files. It hashes every file except
the ONNX weights (`model.onnx`) and the runtime library (`libonnxruntime.so`).
The launcher is verified before execution. On a miss, on another platform, or
on a restart, both the launcher and the daemon do a full check before
publication. Joining a running daemon checks the recorded source manifest
identity, not the contents of the running generation again.

A passing `artifact.current_generation` check covers the checks required by
that launch; neither `pass` nor `idle` means the two deferred files have been
hashed on a stamped start. The first need verifies their bytes before loading
or using them. An asset refusal degrades the lane and attempts to remove only
its recorded check. A rejected full startup check also attempts to remove the
record. Without the record a retained-only start rejects the damage; a stopped
start with an intact source package can restage the generation if it is not
protected. Failure to save a check does not prevent a healthy generation from
starting.

`unsupported` says that the host ships no local embeddings: none for its platform, or none in this generation, whose manifest lists neither the model bundle's manifest nor the ONNX Runtime library. On a platform that has them, a generation whose manifest lists only one of the two is damaged and is reported as `degraded` from the start, ahead of any need.

Each `host.status` answer takes one of its connection's terminal credits (at most 63 a connection; Section 11 of `docs/payload-pool-protocol.md` states the rule), as an
admitted request's terminal does, and holds it until the answer's transport block
returns; an answer that fits one terminal slice (25,426 bytes with its header) is
encoded from the host's terminal encoding bytes, a byte budget private to terminals and reserved one slice a credit, so a client
that stops reading cannot starve the status through the egress pool, the host's shared byte budget for ordinary outgoing frames. A larger
answer is encoded from the egress pool. The answer still travels as an ordinary
`Response`. A `host.status` request on a connection with no terminal credit left
receives terminal `server_busy`.

The response also carries a `shared_memory` diagnostics object for the
payload-pool transport. Its quantities are distinct and sampled independently,
not as one atomic snapshot:
`reclamation.completed` counts connection generations that ended (its
`reclamation.meaning` field states this; the key is a wire name and does not
mean released storage); `returns` reports the payload leases the host itself
still holds (`outstanding`, its own return obligations to the peer, not leases
the peer holds), live backings, and backings proved released with their
bytes; `exhaustion.observed`
and `exhaustion.by_resource` count admission refusals in total and by the
resource that ran out; `direct_serialize_failure.observed` counts response
frames serialized straight into the ring whose serializer failed, panicked, or
wrote other than the declared length, each of which closes its connection;
`accounting` reports active and quarantined
commitment; and `aggregate` reports the transport, host-resident, and terminal
encoding ceilings with their checked total. The aggregate is a commitment
figure, not a resident-set claim. `open_files` is there only where the host may
open fewer files at once than it needs to serve every connection that it admits,
with the present `limit` and the `needed` number, two unsigned integers. A daemon
raises its own soft limit to the needed number at its start, as far as the hard
limit lets it; with the default limits it needs 864: 20 for each of 16
connections, 32 for sockets that have not proved themselves yet, and 512 for
everything else, the connection that the host has to itself among it. No field carries a socket path, descriptor,
address, token, or key.

The `context` component additionally carries a sanitized
`metrics.epochs` object holding exactly these five compatibility epochs, in
this order:

| epoch | meaning |
| --- | --- |
| `memory_render_epoch` | memory render format |
| `history_segment_render_epoch` | history_segment render format |
| `profile_epoch` | serializer profile |
| `tagger_epoch` | tagger feature |
| `state_sync_epoch` | state-sync format |

Sanitization is all-or-nothing and admits only the exact set: the object MUST
carry all five names, no others, and each value MUST be an unsigned integer no
greater than `u32::MAX`. Any unknown key, missing key, extra key, or
out-of-range or non-integer value drops the whole `epochs` object from the
response rather than reporting a partial set. Managed clients treat a missing
or unequal epoch as a hard compatibility failure, so a host that omits
`epochs` fails every managed lifecycle gate; adding a sixth epoch is a
breaking change on both sides, never an additive one.

The `context` component MAY also carry a sanitized `metrics.kernel` object
describing the kernel store. Unlike `epochs`, the kernel block is sanitized
field by field: the block survives when `kernel_state` is valid, and every
other field is kept or dropped on its own, a cause with its flag. A missing `kernel` object means the
kernel is unknown, not healthy.

| field | type | rule |
| --- | --- | --- |
| `kernel_state` | `"ready" \| "starting" \| "unavailable"` | required; any other value, a non-string, or a non-object block drops `kernel` whole |
| `unavailable_reason` | `"store_unavailable" \| "store_unsupported"` | present only when `kernel_state` is `unavailable`; any other value or any other state drops the field |
| `sampled_at_ms` | unsigned integer or `null` | `null` means no sample yet |
| `core_file_bytes` | unsigned integer | |
| `artifact_usage_bytes` | unsigned integer | |
| `artifact_cap_bytes` | unsigned integer | |
| `outbox_position_lag` | unsigned integer or `null` | `null` means no consumer position |
| `oldest_unconsumed_age_ms` | unsigned integer or `null` | `null` means nothing unconsumed |
| `retained_outbox_rows` | unsigned integer | |
| `required_consumer_count` | unsigned integer | the registered outbox consumers a read's freshness is judged by; `outbox_position_lag`, `oldest_unconsumed_age_ms` and `lag_threshold_tripped` describe the same consumers. The claim consumer counts where a search lifecycle owner runs it; an `erase_decision` and an `erase_project` wait on every registered outbox consumer (Sections 7.16 and 7.17) |
| `core_file_warn` | boolean | |
| `artifact_warn` | boolean | |
| `artifact_ingestion_fail_closed` | boolean | `true` from the first kernel sample after the kernel's artifact store latches (served from the host's next health poll behind that sample) until the store is opened again, which today is a restart of the daemon: each new artifact ingest is refused until then (a batch whose receipt is stored still replays), so a memory whose publication needs a new ingest is published to no claim source, the memories queued behind it wait, and the fused search ranks without them. `false` where a sample found no latch. A block that is `unavailable` because the store's sample failed or went stale carries `true` where the open store's latch is proven, by a read of the store at the failed sample or by the stale sample's own value, and no member otherwise; a block of a store that is opening, closed or failed to open carries none. Absent means unknown, never `false`: a daemon of an earlier version never carries the member, and `eidnara-host status` and managed clients raise no latch reason where it is absent. The store latches on a storage failure that its own mapping meets, other than a full device, an exhausted quota, a file-size limit, or an open or create that the system refused for lack of a descriptor (the same refusal from any other call latches); and also on a failed object removal, by the garbage collector, by an erase (Section 7.16) or by the cleanup of a failed reference, other than on a full device, an exhausted quota, a file-size limit, or an open that the system refused for lack of a descriptor; or on a usage count that disagrees with a walk or falls below an object it unlinks. The latch leaves `kernel_state` `ready` and the member does not itself degrade `health` (the claim consumer's lag behind the latch trips `lag_threshold_tripped`, which does); managed clients read the kernel's readiness as `unavailable` with `kernel_ingestion_fail_closed` in a `ready` block, and with `kernel_unavailable`, which precedes it, in an `unavailable` one, while `eidnara-host status` reports the latch in both |
| `lag_threshold_tripped` | boolean | |
| `commit_refused_for_storage` | boolean | `true` from an intent commit that the kernel store refused for storage (a statement of the commit met a full device or an input or output error) until the next intent commit that lands; `false` where no such refusal stands. An idle store keeps `true` once space is freed, until a commit lands, and a restart of the daemon clears it. A replayed receipt, a commit refused for another reason and the store's other writes leave it as it is. So do two refusals for storage: one that first arrives at a statement whose error the store does not classify, as at some of artifact ingest's and deletion's, and one that an artifact ingest or a purge meets before its intent commit starts, while it stages bytes, writes its reservation or appends its purge record. `true` is no proof that nothing of the commit is stored: the commit may repeat one that landed before, and where the volume keeps failing a restart can bring the refused commit back. The daemon reads the store at each health answer, over its last sample, so the member reaches `host.status` with the host's next health poll, in both directions. A block without a sample's facts (the store's sample failed, went stale or has yet to land) carries `true` where a refusal stands in the open store and no member otherwise; a block of a store that is closed or failed to open carries none. Absent means unknown, never `false`: a daemon of an earlier version never carries the member, and `eidnara-host status` and managed clients raise no reason where it is absent. It neither changes `kernel_state` nor degrades `health`: managed clients read a `ready` block as `ready` with `kernel_commit_refused_for_storage`, the first of the kernel's warnings, and `eidnara-host status` adds the check `readiness.kernel` with status `warn`, that reason and the remedy `inspect_storage` to a result that stays healthy, whatever the block's `kernel_state`; in a block that is not `ready`, managed clients report the state's own reason alone. Where `artifact_ingestion_fail_closed` is `true` too, `eidnara-host status`, and managed clients in a `ready` block, report that member alone |
| `commit_refusal_cause` | `"no_space" \| "io_error"` | the engine's word for the last of these refusals: `no_space` where a write found the device full, `io_error` where the engine met an input or output error. An exhausted quota reads `io_error`, and so can a full device that the engine meets at a sync of its log or while it extends the log's index. Present only beside `commit_refused_for_storage` `true`; any other value drops the field |

Every integer field MUST be no greater than 2^53 so it stays exact in an IEEE 754 double; a larger,
negative, or non-integer value drops that field. `null` is a declared value only on the three fields
marked nullable; on any other field it is a type error and the field is dropped. A dropped field is
absent, never `null`, so a consumer that tests a field numerically never reads `null` in its place.
Unknown fields are dropped. Fields are additive: a consumer MUST tolerate a missing optional field and
MUST NOT fail on a new one. While `kernel_state` is `starting` the host treats activation as still in
progress and polls health on the bounded 50 ms cadence described above.

The `context` component MAY also carry a sanitized `metrics.memory_reviewer` object
describing MemoryReviewer review work in the Memory Store, produced by its own
sampler with its own sample time and staleness. Like `kernel`, the block is
sanitized field by field: it survives when `memory_reviewer_state` is valid, and every
counter is kept or dropped on its own. Every counter is content-free: a count of rows in one closed state, a byte total, or, for the three counters of the session review, a count of events that is process-local and starts at zero when the daemon starts. Those three and `session_given_up_at_ms` come from no sample: the daemon sets them at each health answer, so a block carries them whatever its `memory_reviewer_state`. No field carries an identity, a
payload, a reason string, or a project.

| field | type | rule |
| --- | --- | --- |
| `memory_reviewer_state` | `"ready" \| "starting" \| "unavailable"` | required; any other value, a non-string, or a non-object block drops `memory_reviewer` whole |
| `activation_state` | `"open" \| "unknown" \| "stale" \| "missing" \| "refused" \| "unreadable" \| "malformed" \| "identity_mismatch" \| "unacknowledged" \| "unknown_credential" \| "unavailable" \| "store"` | whether MemoryReviewer disclosure is admitted, as the worker last evaluated it: `open` while the deployment owner's activation record admits it or the worker's latest pass listed a project under the user tier's `memory_reviewer.enabled` without a latched rejection, even if the project turns the review off; `unknown` before its first pass; `stale` once that evaluation is older than 300 s; any other value drops the field |
| `sampled_at_ms` | unsigned integer or `null` | `null` means no sample yet; a `ready` block older than five minutes reports as `unavailable` |
| `session_given_up_at_ms` | unsigned integer or `null` | when the session review last gave up a session's messages (`sessions_given_up`, below), in Unix milliseconds; `null` where it has given up none since the daemon started; any other value drops the field |
| `swept_jobs`, `swept_selections` | unsigned integer | jobs and frozen selections the last expiry sweep closed |
| `jobs_reserved`, `jobs_ready` | unsigned integer | pending review jobs by state |
| `jobs_expired`, `jobs_expired_unseen`, `jobs_nonadmitted`, `jobs_failed`, `jobs_unknown`, `jobs_completed`, `jobs_abstained` | unsigned integer | terminal jobs by outcome; `jobs_expired_unseen` are expired jobs no receipt ever claimed |
| `selections_frozen`, `selections_enqueued`, `selections_expired`, `selections_failed_slot` | unsigned integer | Memory Classifier selection pages by state |
| `attempts_attempted`, `attempts_acknowledged`, `attempts_failed`, `attempts_cancelled`, `attempts_unknown`, `attempts_not_dispatched`, `attempts_open` | unsigned integer | model attempts consumed, by terminal kind; `acknowledged` is a complete provider response, `open` has no terminal yet |
| `receipts_in_progress`, `receipts_complete` | unsigned integer | execution receipts by state |
| `receipt_charge_bytes`, `allowance_bytes`, `metadata_bytes`, `metadata_quota_bytes`, `metadata_headroom_bytes` | unsigned integer | receipt charges of jobs and frozen selection pages the store still holds, temporary allowances still held by jobs and frozen selection pages, their total, the host quota, and what remains under it |
| `projects_at_metadata_quota` | unsigned integer | projects whose review metadata leaves less than one job's charge and allowance under the per-project quota, so the store refuses a new review job for each until its pending jobs settle and release room for one job's charge and allowance, or older jobs retire |
| `nonadmissions`, `sessions_with_reservation` | unsigned integer | producer-owned History Summarizer nonadmissions summed over sessions, and sessions whose producer state records a MemoryReviewer reservation |
| `latest_nonadmission_memory_reviewer_unavailable`, `latest_nonadmission_capacity_full`, `latest_nonadmission_evidence_unavailable`, `latest_nonadmission_fact_set_rejected`, `latest_nonadmission_subject_refused` | unsigned integer | sessions whose latest nonadmission carries each closed code |
| `session_passes` | unsigned integer | passes of the session review that read a session and went on with it, whether or not they sent a request; a pass is not counted if it finds the session still waiting after a failed attempt, or if at the session read it finds the project archived (Section 7.20), cannot tell whether the project is archived, gets no answer about capture from the user's configuration, or cannot settle the capture time with the store |
| `session_requests` | unsigned integer | requests of those passes that went to a model; a request that failed is counted unless the daemon judges that no model received it, as where the daemon could not connect to the host or open its route, the harness could not reach its provider, a check held the request back, or the host refused it before a run; a request that the daemon's own stop cut off is not counted even if a model received it |
| `sessions_given_up` | unsigned integer | times the session review gave up messages of a session: it recorded the messages a pass considered as covered without completing their review, after reaching the limit of counted failures at the pass's receipt block, or behind one provider's error that can be about the content of the request (see "Change detection at a session's end" in Section 2 of `docs/memory-reviewer-operations.md`); one session can be given up more than once |

The same integer rules as `kernel` apply: every counter MUST be no greater
than 2^53; a larger, negative, non-integer, or `null` counter is dropped to
absent, never reported as `null`; unknown fields are dropped; fields are
additive. A job keeps its receipt charge until the retirement sweep deletes
it, ninety days after its queue deadline, and a terminal selection page until the sweep deletes it after its jobs, so `metadata_headroom_bytes`
reaching zero means new review work is refused until older jobs and pages retire; the
quota bounds the review work of one ninety-day window. A project has its own quota, a quarter of the host's, and `projects_at_metadata_quota` counts the projects that have reached theirs, whatever headroom the host has; `metadata_headroom_bytes` shows the host's alone. The job, selection, attempt, and receipt counters count the rows the store still holds.

The `context` component MAY also carry a sanitized `metrics.source_capture`
object describing source capture (Section 7.9), the background publication of
consented message text, tool results, and configured repository documents as
Kernel source descriptors. The block also counts the memory-capture
decisions each committed capture publish wrote, by citation reason and by
anchor reason, and the user statements a publish stored labeled after the
Kernel's admission policy refused their approval; a replayed publish adds
nothing. The
counters are process-local and start at zero when the daemon starts. The block
is sanitized field by field: any object survives, a non-object drops the block
whole, and every field is kept or dropped on its own. Every field is
content-free: a count, a byte total, or milliseconds. No field carries unit
text, an identity, a path, a digest, or a project.

| field | type | rule |
| --- | --- | --- |
| `admitted` | unsigned integer | capture jobs that started |
| `refused_queue_full`, `refused_resident_short`, `refused_window_too_large`, `refused_shutting_down` | unsigned integer | windows refused before or at handoff, by reason; `refused_resident_short` also counts jobs whose unit copies the capture budget refused |
| `completed`, `discarded`, `session_invalidated`, `kernel_unavailable`, `deadline`, `kernel_error`, `worker_panicked` | unsigned integer | job ends by reason |
| `adapter_refused` | unsigned integer | native records the adapters refused |
| `transient_source_capture` | unsigned integer | source captures skipped because the result was transient, or because the message holds a transient answer or what is withheld with one (below) |
| `transient_failed_command` | unsigned integer | failed-command records skipped because the result was transient, or its call stood in a transient answer |
| `units_published`, `units_replayed`, `units_memo_skipped`, `units_deferred`, `units_unit_too_large`, `units_identity_conflict`, `units_refused_terminal`, `units_refused_retryable`, `units_superseded` | unsigned integer | unit dispositions |
| `active`, `draining` | unsigned integer | jobs holding the publication slot, reported as `draining` once shutdown began |
| `retained_bytes` | unsigned integer | bytes the capture budget holds now |
| `publish_ms_last`, `publish_ms_max` | unsigned integer | wall time of the last and the longest publication |
| `documents_unchanged`, `documents_missing`, `documents_not_regular`, `documents_oversize`, `documents_not_utf8`, `documents_unreadable`, `documents_refused` | unsigned integer | configured repository documents a pass read for its prompt block, by outcome: unchanged against the live revision; missing with no live revision of this capture under the current repository identity; skipped as not a regular file, past a size cap, not UTF-8, or unreadable; and reads dropped by a refusal, a deadline, a failed repository identity derivation, a failed Kernel read or commit, a deferred publication, the end of their handoff or job before it came to them, or a later composition of the project whose list was applied first |
| `documents_retired` | unsigned integer | captured documents whose row ended: behind a verified removal, once a composing pass's list (excluding a default list used in place of a refused one) no longer holds their path, or behind a changed repository identity; a text that a newer one replaced under the same repository identity is not counted |
| `expiry_retired`, `expiry_retained` | unsigned integer | harness captures past their retention deadline: retired outright, and retired while a citation kept their evidence |
| `decisions_cited`, `decisions_source_capture_off`, `decisions_source_id_unjoinable`, `decisions_publish_budget_expired`, `decisions_descriptor_not_found` | unsigned integer | memory-capture decisions committed, by citation reason: cited a captured message; source or memory consent off, or a route that names a principal; a source id that names no stored message, a fragment's hashed id or the id of a command's typed line; the session's source publish was refused, ended on its deadline, or outlasted its 5 s budget while the submit waited, and the lookup found no descriptor; no live descriptor of the message |
| `decisions_anchored`, `decisions_head_unavailable` | unsigned integer | memory-capture decisions committed, by anchor reason: anchored at the frozen checkout HEAD; no readable HEAD |
| `decisions_approval_refused` | unsigned integer | user statements a plan committed as labeled memories for explicit search after the Kernel's admission policy refused the plan's approving commit at a statement record or at the admission that rests on it; every eligible user statement that the labeled commit writes, one whose `lifetime` is `lasting`, `unsettled`, `current_work`, or absent, is counted |
| `oldest_deferred_age_ms` | unsigned integer or `null` | `null` means no unit is pending |

The same integer rules as `kernel` apply: every integer MUST be no greater
than 2^53; a larger, negative, non-integer, or `null` value is dropped to
absent, except `oldest_deferred_age_ms`, where `null` is a declared value;
unknown fields are dropped; fields are additive.

The `context` component MAY also carry a sanitized
`metrics.contradiction_candidates` object describing write-time
contradiction candidates: derived rows naming a live memory decision a
published source descriptor overlaps lexically, written and reclaimed only
while the user-only `contradiction_candidates.enabled` (default false) or
`memory_reviewer.enabled` is on. The daemon ignores
`contradiction_candidates.enabled` in the project's own file with a warning;
for `memory_reviewer.enabled` it warns only when that file gives `true` and the
user tier does not. A `false` turns the review off for that project and
gives the routes whose bind takes it no candidates that the review alone turned
on; a route that was bound ahead of it keeps those it was bound with. A value
equal to what the user tier gives, which is `false` where that names none, and
one that is no boolean set nothing and get no warning. Each plugin strips the
value from the project tier before merging.
The counters are process-local, start
at zero when the daemon starts, and stay at zero until the flag is first on;
turning the flag off pauses the sweep and leaves the held rows and the counts
reached so far in place.
The sweep goes by the user tier alone, so a project's `false` neither pauses it
nor removes the rows that the project holds.
Every field is a count, a byte total, or
milliseconds; no field carries descriptor text, an id, a digest, or a per-row
score. The block
is sanitized field by field under the `kernel` integer rules: a non-object
drops the block whole, unknown fields are dropped, and fields are additive.

| field | type | rule |
| --- | --- | --- |
| `offered`, `admitted`, `refused_pass_busy`, `refused_shutting_down` | unsigned integer | candidate passes offered after a publication, started, and refused by reason |
| `store_unavailable`, `kernel_unavailable` | unsigned integer | passes or sweeps that could not read or write the memory store, and passes that could not read the Kernel |
| `descriptors_analyzed`, `descriptors_refused_oversize`, `descriptors_unscored` | unsigned integer | descriptors scored, refused whole past the analyzer bound, and left unscored because the pass ended before scoring them; the pass's end counter (`deadline`, `budget_exhausted`, `kernel_unavailable`, `store_unavailable`) names the reason, and a pass that ends in `worker_panicked` counts no descriptor unscored |
| `candidates_truncated`, `summaries_loaded`, `summaries_cut_bytes`, `summaries_unscorable` | unsigned integer | candidate decisions dropped at the set bound, decision summaries loaded, summary bytes cut by the load budget, and summaries the analyzer refused or left without a term |
| `budget_exhausted`, `rows_written`, `dropped_at_cap` | unsigned integer | passes the daemon's cancellation stopped, rows written, and rows evicted at the per-project cap or cut at the per-pass cap |
| `sweep_examined`, `sweep_dropped`, `sweep_skipped_kernel_unavailable` | unsigned integer | rows the sweep read, rows it deleted as no longer servable, and sweep runs skipped because the Kernel was not ready or a Kernel read failed |
| `read_filtered_stale` | unsigned integer | rows a read filtered because their decision or evidence was no longer live |
| `completed`, `deadline`, `worker_panicked` | unsigned integer | pass ends by reason; a pass that cannot read the Kernel or write the memory store ends in `kernel_unavailable` or `store_unavailable` |
| `active` | unsigned integer | passes running now |
| `retained_bytes` | unsigned integer | stored bytes of the candidate rows when the sweep last finished a full cycle of the table |
| `pass_ms_last`, `pass_ms_max` | unsigned integer | wall time of the last and the longest pass |

The `context` component MAY also carry a sanitized `metrics.verifier` object
describing the attestation verifier's bounded background pass over the live
memory decisions of each bound project that is not archived (Section 7.20),
which runs only while the user-only `verifier.enabled` (default false) is on;
the daemon ignores a project-tier value with a warning, and each plugin strips
it from the project tier before merging. The counters are process-local and
start at zero when the daemon
starts. Every field is a count, a byte total, or milliseconds; no field
carries an identity, a path, a digest, an oid, a reason string, or a project.
The block is sanitized field by field under the `kernel` integer rules: a
non-object drops the block whole, unknown fields are dropped, and fields are
additive. Each consideration of a decision lands in exactly one verdict or
unverifiable bucket, under the same lock as `considered`, so those buckets sum
to `considered`; a decision retried on a later pass is counted once per
attempt. The effect counters `attestation_committed`, `attestation_replayed`, `stale_committed`, and `applicability_stale` increment only after the Kernel commit returns; `applicability_current` and `applicability_unavailable` count applicability checks that write nothing.

| field | type | rule |
| --- | --- | --- |
| `considered` | unsigned integer | decisions counted in a verdict or unverifiable bucket |
| `match`, `mismatch` | unsigned integer | verdicts: the cited bytes at the anchored commit hash to the cited digest, directly or after the one line-ending conversion the cited length selects, or differ from it |
| `unavailable_path_absent`, `unavailable_not_a_blob`, `unavailable_object_unreadable`, `unavailable_over_budget`, `unavailable_deadline`, `unavailable_repository_unbound`, `unavailable_repository_unopenable` | unsigned integer | verdicts with no comparable bytes, by reason; `path_absent`, `not_a_blob`, and `over_budget` are never read again for the same decision and commit while the daemon runs, and a decision with any other reason shares its attempts with its other non-terminal outcomes and is passed over after three attempts in total |
| `unverifiable_no_anchor`, `unverifiable_anchor_not_git`, `unverifiable_no_citation`, `unverifiable_citation_not_document`, `unverifiable_evidence_retired`, `unverifiable_descriptor_retired`, `unverifiable_digest_missing`, `unverifiable_self_source`, `unverifiable_invalid_document_path` | unsigned integer | decisions outside the verifier's input, by reason |
| `skipped_attested`, `skipped_stale` | unsigned integer | decisions skipped before any claim verification read or Kernel write, after the project's uncached repository identities are derived: an attestation of the decision at its anchored commit exists, or the decision is already stale |
| `attestation_committed`, `attestation_replayed`, `stale_committed`, `applicability_stale`, `applicability_current`, `applicability_unavailable` | unsigned integer | write sets committed, replayed from their receipt, and stale marks committed for a mismatch; then the live `active` attestations the applicability step evaluated after verification, at most eight `active` attestations evaluated per project per pass, with the rows whose standing read fails counted separately, by result: a stale mark committed because source capture republished the attested document with another digest; the document's live descriptor still carries the attested evidence digest; or the attestation id is outside the attestation prefix, the document has no live descriptor, the witness or its detail is absent, does not decode, or has an unsupported `witness_version`, the Kernel refused the attestation's standing read for a reason one row can cause (an invalid id, a corrupt row, or a malformed field), or the Kernel refused its witness read, its descriptor digest read, or the descriptor read with row checks that follows a digest other than the attested one, for a reason other than the deadline, which writes nothing. The three applicability fields do not partition the evaluations. A read refused for a reason one row can cause leaves the pass healthy, so a pass with no other progress or failure waits the idle interval; a witness or descriptor read refused for another reason, such as I/O or busy, marks the pass failed. A stale mark the Kernel refuses counts under a `commit_refused_` or `commit_conflict` field instead. These count in no field: a stale mark replayed from its receipt or found already `stale` at commit; a witness or descriptor read refused at the deadline; a deadline reached at the commit poll before the stale mark is attempted; a refused applicability page read; and a standing read refused for a store-wide reason. Each of these refusals and deadline stops marks the pass failed and keeps the cursor before that attestation |
| `commit_refused_changed`, `commit_refused_invalid_write_set`, `commit_refused_busy`, `commit_refused_deadline`, `commit_refused_io`, `commit_refused_other` | unsigned integer | write sets and applicability stale marks whose commit was refused, by reason: the decision changed after classification, or the attestation or its document's live descriptor changed after the applicability read, or the store incarnation changed; the write set failed its check; the Kernel refused the commit as busy, past its deadline, on an I/O failure, or for another reason. Every reason but `io` wrote nothing; an I/O refusal can follow a durable commit, which a later pass counts under `skipped_attested` or `skipped_stale`, or for a stale mark finds the attestation `stale` and counts in no field |
| `commit_conflict` | unsigned integer | write sets whose key was recorded under another verdict, which are never retried, and applicability stale marks whose key was recorded under another request |
| `witness_degraded`, `witness_degraded_skipped`, `unavailable_skipped` | unsigned integer | write sets rolled back because the witness admission stayed below `verified`, and decisions passed over after three attempts in total; a decision's attempts are shared across the outcomes that spend one: a transient `unavailable_` reason; a deadline during classification, verification, or commit; a Kernel read refusal during classification; a changed decision; a busy, deadline, I/O, or other commit refusal; and a degraded witness. A refusal of the commit-target read, the decision page read, the page's batched standing read for a store-wide reason, or the attestation-state read, and a store incarnation change, stop the project or the pass without spending an attempt, and an invalid write set resolves the decision at once. The bucket names the third attempt's outcome: `witness_degraded_skipped` when its witness degraded, `unavailable_skipped` otherwise |
| `bytes_read` | unsigned integer | blob content bytes read |
| `passes`, `last_pass_ms` | unsigned integer | passes whose flag check found a project enabled, and the wall time of the last one |

`session.status` of the `context` component reports what waits for a model as
`waiting_messages`, with `count` and `oldest_at_ms`: how many pending
sources without a frozen plan stand in the capture queue of the session's
route (Section 7.9), and when the oldest was first queued. A part of a long
message counts as one. A later session of that queue can send them, under the
credentials that it has. `in_other_sessions` is how many of them waited when the daemon was
started and are of other sessions, so that this one does not get them: it shows
a credential that the daemon has none for (`absent_on_host`, Section 7.2). Their
own session gets them, and so does one that shows no such credential. On an observational route (Section 8.2) `in_other_sessions` counts each of the `count` sources that is of another session, whenever it was queued, and that session alone gets it. The member
is absent where there is none.
`waiting_messages` is absent where none waits.
On a route that names a principal (Section 7.2), `waiting_under_no_name` gives only `count` and `oldest_at_ms` as defined for `waiting_messages`, but for the queue of the same project and harness whose routes name none; only those routes can lease its sources (Section 7.9), and any memories capture stores from them are kept for the project. The member is reported even with capture off on this route, but is absent on a route that names no principal, when no such source waits, or when the daemon cannot read the count.
`given_up` and the members beside it say what the queues of all projects,
harnesses and principals lost in the last days, by the rules of Section 7.9.

`session.status` can also carry `model_usage`, counts of settled model runs that the daemon observed or that a harness reported to it under a capture lease. Its object has `since_ms` (the daemon's start time in Unix milliseconds) and `session` and `project` arrays; an empty array is omitted, and with neither array the member is omitted. `session` has `summary` rows alone, for the route's bound project, harness and session: one for each model that a counted run asked. Each model of the chain that is asked for a summary is a run of its own, so a summary that fell back to a second model can count in two rows. A row's `model` is that model's name, as the chain writes it. Runs of a model whose name holds a part that looks like a secret, or is over the bound of `history_summarizer.model_failures`, and runs of a model past the eighth of the session share one `summary` row without `model`. All `summary` rows of a session have the same start: each has the same `since_ms` of its own, or none has one. A consumer that shows one figure for the session's summaries adds these rows up; it shows no token count where a row with more `calls` than `unreported` has none, or where a sum is no exact JSON integer. `project` can have `sorting`, `review` and `extraction` rows for its bound project, one per kind. The project rows combine counts for the bound Kernel project across sessions, harnesses and principals, and deleting a session does not clear those rows. OpenCode leaves the project rows out, without a notice, where no read has named the session's folder and it asked the daemon about a fallback. No counted call means no row, not a zero measurement.

Each row has `kind`, `calls`, `unreported` (counted runs without a usable token report) and `refused` (counted runs whose whole answer was cut at the output cap or refused by the answer parser). A row of another kind has no `model`. Provider errors, cancellations, withdrawn consent and failed commits are not parser refusals. A run that stops before the host releases the harness child to execute, or otherwise proves no request was sent, contributes nothing. `run_started` alone proves no dispatch. One acknowledged run can be counted at most once, regardless of replay; a run with unknown dispatch, a missing receipt or an in-harness retry need not be represented. After account eviction or session deletion a restarted count can have its own `since_ms`; a late receipt cannot reopen an old account. Within one start the counts of a row do not fall; its four token counts can go missing by an overflow. A deletion of a session drops its `summary` count under every harness in each project that the deletion was for (Section 7.9), and leaves the count of the same session ID under any other project as it is. The daemon counts no new `summary` run of a deleted session ID under a project that one of its deletions was for, or under any project once they were for more than four, until it restarts or 4,096 other sessions have been deleted since the ID's last deletion. A daemon-run call that could not reach its provider still counts, as one without a report. Counts are process-local, bounded to 256 session and 64 project accounts and to eight named `summary` rows in a session account, and are not billing records.

A row may carry `input`, `output`, `cache_read` and `cache_write` together, for its reported tallies alone. Input excludes the two cache counts. Status shows **output tokens, with the model's reasoning**, counted once. The counts and the sum of input and both cache counts must fit exact JSON integers (at most `2^53 - 1`). The combined input and the output must both be positive; an uncached input of zero is valid with a cache read or write. A call with zero combined input or zero output has no report. The four fields are omitted where no tally was reported or an aggregate overflows; a later report does not restore an overflowed sum.

A ModelExecution `run_finished` or model-scope `error` unit can carry optional `usage` beside `run_id`, with those same four counts for the deciding attempt alone. A credential-source error carries no report. OpenCode adds separately reported reasoning only after finding positive written output. A complete tally from its `content-filter` step can accompany that model error even when no answer text is delivered; a different cause of failure does not inherit the tally. Pi's reported output already includes reasoning. A Pi error that carries the provider's structured content-filter stop and a complete final tally can likewise report usage without answer text. This applies to Bedrock's ConverseStream metadata and to the terminal report from the OpenAI Responses adapters. Pi does not count an opening tally from an error or aborted stream as final. A report with no evidence of written output is omitted; neither a reported normalized tally nor the call count proves what the provider billed. Invalid or missing telemetry does not change the answer or its cleanup.

Daemon-run summary, sorting and hosted review are counted. The `extraction` row counts extractions, statement readings and change readings by the `memory.capture.submit` that takes the work of a live capture lease (Section 7.9), at most one call per lease, whether or not an answer is kept. A lease of an observational route adds nothing. A submit with `cancelled` adds nothing, even with a report; one with `provider_unavailable` counts only with a valid `usage`. For a counted call the row uses the submit's `usage` if it is valid and counts the call without a report otherwise. The daemon sees the harness's submit, not its requests to the model, so a call whose submit never arrives is missing from the row. A call can also be missing when the daemon has no room to count it. Direct requests for review under the owner's recorded approval and the other harness-run calls, including typed classification and `/eidnara-aug`, are excluded. Once the daemon observes its recorded-only review gate open, `recorded_review_usage_excluded: true` remains present until restart, even without `model_usage` and after the gate closes or its evaluation goes stale. Switched review on its own does not set it. This is an exclusion notice, not proof that a project made a direct review call.

`capture` stands beside it, also where nothing waits. It is `"off"` where capture
takes nothing of this session and the session gives nothing that waits to a model:
the daemon's last look at the user's own file found no yes, which a file without a
JSON object is as well (Section 7.9), or the configuration turned `memory.enabled`,
`memory.auto_promote` or `memory.auto_capture` off when the route was bound, or the
route's project is archived (Section 7.20). It is
`"refused"` where the store keeps a capture identity of the session that keeps its
messages out here (Section 7.9): under another project by the rule on lineage there,
under a principal the route does not name, or under none where the route names one.
While such an identity is kept, `memory.capture` queues
nothing of the session here, and where capture is on for it, the answer is
`project_mismatch`, unless each message of the request is passed over, is an exact
replay, or is a fragment that can enter the queue only after a pass classifies its
message, which none has yet (Section 7.9).
The member says `"refused"` in every status that the session gets while such an
identity is kept, the first one included, with `"looks"` or without, also where
nothing was handed in yet; a session that Section 7.2 refuses on the route gets no
status. `"off"` stands ahead of it, and it stands ahead of `"on"`, of `"unanswered"`
and of an absent member. A consumer that does not know the value says nothing of
capture. Otherwise it is `"on"` where the file says
yes now and the configuration of the bind did too. The daemon looks at the file for
this answer where the request holds `"looks": true`, as a consumer sends it for a user
who asks, and waits two seconds at the most. Where the file gives none in that
time, it goes by a no of its last look, and answers `"unanswered"` without one. A
request without `"looks": true` brings no look at the user's file and no write of its
word: of the file it reports only the last no, and `"refused"` comes from the store. A
project that turns memory off behind the bind stops no call of an open session, so
the member says nothing of it. It is absent for a session whose keys are not the
daemon's for a model that the file names as the status looks, which has capture off by
no wish of the user, for one whose capture an address's word withholds (Section
13.7), and where the store does not keep the user's word. It is
absent too where the store does not answer whether it keeps such an identity, unless
the member says `"off"`. A consumer that does
not hand in what is said says nothing of `"on"`, `"unanswered"` or `"refused"`; in a session of the user's own it
may say instead that it takes nothing now. While the user's file says no, nothing is queued; what waits
can still expire (`memory.capture`, Section 7.9).

It reports the models of a session's
last failed summarizer run as `history_summarizer.model_failures`: an array of
one to four objects in the order of the model chain, each with `model` and
`cause`, and with `content_filter`, `over_host_bound` or `harness_limit_ms` where the table says so. It is present from the end of a run that gave no summary until a
model gives an answer that passes validation, or until a transform pass under
Eidnara's folds finds no run in flight and a configuration that names another
model chain. It is absent where the applied fold authority is the harness's own, and on a route that was bound with `compaction.edits` at `true` and with no summarizer model in effect or `compaction.enabled` at `false`.
A placeholder that the daemon publishes in a model's place leaves it standing. A
run that is reattached or published again when the firing that started it is
gone, as after a restart of the daemon, reports its success and not its failure,
so a failure of such a run leaves the array as it was. A run can be under way
while it is present.

| field | type | rule |
| --- | --- | --- |
| `model` | string | the model as the configuration names it, `provider/id`, with a part that looks like a secret replaced, and then cut at a character boundary to 512 bytes of serialized JSON without the quotes |
| `cause` | string | `credential_missing`: the run was refused for its credential or for the address of the session's calls: the daemon has no credential for the provider, or another one than the session, or makes no call by what the session's route stated of where its harness calls the provider (Section 13.7). `credential_refused`: the provider did not authorize the call: it refused the credential, or the credential has no access to the model. `aws_login`: the daemon's AWS profile needs a new login. `aws_credentials`: the AWS profile gave no credential for another reason. `provider_unsupported`: the daemon calls no model of this provider. `unavailable`: the provider was not reached, was busy, over a limit, or gave no answer in time. `refused`: the call was refused for good, as for a name the provider does not know, a name that is not in the form `provider/id`, or a model that the account has no access to. `harness_unavailable`: the run was refused for its harness, of which the daemon can lack a verified copy, or did not verify one in time; the reason itself is not reported. `too_long`: the request was longer than the model takes, or than the host takes for a run. `unusable_answer`: validation refused the answer, or the provider ended it, as by its content filter. `unknown`: none of these is known, as where the host or the harness lost the run, or the connection to the provider failed or broke off. A consumer treats any other value as `unknown` |
| `content_filter` | boolean | present, and then `true`, only where the provider's content filter ended the answer, by a word that is known for one; `cause` is `unusable_answer` there |
| `over_host_bound` | boolean | present, and then `true`, only where the request was over the 512 KiB that the host takes for a run, so that no model was asked; `cause` is `too_long` there |
| `harness_limit_ms` | integer | present only where the daemon's wait for the model's answer ended at the limit that the session's harness sets on a whole request to the model's provider (`provider_timeouts_ms`, Section 7.10.3): that limit in milliseconds, from 1 to 599,999; `cause` is `unavailable` there, and a consumer that does not know the member reads that cause alone |

A run is made from the messages of one request. Where a later request of the
session is answered before the run has asked a model, the run gives way, no model
is asked, and the next request can begin another. Behind three such runs in a row
the next one goes on, unless the later request cut the session, as a revert does.
`history_summarizer.gave_way` is `true` from the end of a run that gave way until
a run of the session begins to ask one, and absent otherwise. It is absent too
where the applied fold authority is the harness's own, on a route for which `model_failures` is absent by its configuration, and behind a restart of the
daemon. A run can be under way while it is present.

The `context` component MAY also carry a sanitized `metrics.summarizer_failures`
object with the member `opencode`, `pi` or both: the last failed summarizer run
under that harness, for the whole daemon, until a run that was admitted behind
it gives a session of the harness a model's summary, also where recovery
publishes it. A failure that such a recovery finds is not in it. It holds no name
of a model. The daemon keeps it in memory alone,
so an absent object says that no failure is known since its start and not that
summaries succeed. The object is dropped whole from the response when a member
is outside the shape below, and a consumer reads such an object as absent.

| field | type | rule |
| --- | --- | --- |
| `model_chain_digest` | string | the SHA-256, in lowercase hexadecimal, of the chain's model references as one JSON array of strings without spaces. A consumer names a model from the chain that it is configured with only where that chain has this digest |
| `models` | array | one to four objects, each with exactly `position`, an integer from 1 to 2^53 - 1 that is the model's place in the chain and larger than the one before it, and `cause`, one of the causes of `history_summarizer.model_failures` above |

The `context` component MAY also carry `metrics.session_state_unsupported_sessions`, an unsigned integer beside `storage_state`: the number of distinct sessions of which the daemon has refused a pass with `session_state_unsupported` (Section 7.10.4) since it started. The daemon tells at most 1,024 such sessions apart, so 1,024 means 1,024 or more. The count is held in memory alone and names no session. A value that is not an integer from 0 to 1,024 is dropped, and an absent member means unknown, never zero.

The `context` component MAY also carry a sanitized `metrics.memory_capture`
object: the memory capture queue (Section 7.9) over every project of the
daemon's store, split by none, as the daemon last sampled it. Every field is a
count or milliseconds; no field carries a text, an error code, a digest, or the
name of a project, a session or a message. The block is sanitized field by field
under the `kernel` integer rules: a non-object drops the block whole, unknown
fields are dropped, and fields are additive. An absent block says that no sample
of the queue stands, as where the store is not open, no read has ended yet, the
last read failed or took longer than one second, or the last sample is older
than five minutes. The first five fields name one state each, and their sum is
the count of pending sources: a source is counted under the first of `leased`,
`prepared`, `paused`, `retrying` and `waiting` that holds of it. `given_up`
counts the abandoned sources that its row below names and that the store still
holds, so it stands across a start of the daemon and falls when an enqueue or the
host's maintenance pass deletes one (Section 7.9), more than 30 days after its
abandonment, or when one is deleted with its session. `stored`, `ended` and
`refused` start at zero when the daemon opens its store.

| field | type | rule |
| --- | --- | --- |
| `waiting` | unsigned integer | pending sources with no recorded extraction dispatch |
| `leased` | unsigned integer | pending sources under a capture lease that held issued work and had not expired when sampled |
| `retrying` | unsigned integer | pending sources with a recorded dispatch; retry backoff is capped at 128 seconds |
| `paused` | unsigned integer | pending sources whose pause for recorded failures or unanswered extractions still held when sampled |
| `prepared` | unsigned integer | pending sources holding a frozen plan |
| `oldest_pending_age_ms` | unsigned integer | milliseconds from the earliest first enqueue among pending sources to `sampled_at_ms`, floored at 0; 0 with none pending |
| `next_pause_end_in_ms` | unsigned integer | milliseconds from `sampled_at_ms` to the earliest pause end among `paused` sources; 0 with none paused |
| `stored` | unsigned integer | sources marked complete with a kernel receipt since the daemon opened its store |
| `given_up` | unsigned integer | abandoned sources still held by the store: abandoned by their last recorded model or output failure, by the refused publication of a frozen plan that brings the plan count (Section 7.9) to nine or more, by a conflict of a frozen plan met at a plan count of nine or more, or by expiry without a frozen plan more than seven days after first enqueue |
| `ended` | unsigned integer | pending sources that a deletion of their session abandoned or deleted since the daemon opened its store; each counts once |
| `refused` | unsigned integer | enqueues that a full queue refused since the daemon opened its store; a `memory.capture` request stops at its first full-queue refusal, so each such request counts once |
| `sampled_at_ms` | unsigned integer | the daemon's Unix-millisecond clock sampled before the store read, floored at 0 |

The `model_execution` component MAY carry a sanitized `metrics.network` object
that says by name which nonempty network settings of the user the host's children get
(Section 13.7): `taken`, an array of names, and `left_out`, an object from a
name to its reason. It holds no value. Empty proxy values are forwarded but do
not count as configured settings in `taken`. Any other member, name, or reason
drops the whole object from the response. Where both members are empty, the host
reports no nonempty setting or omission; a missing object means that they are unknown.

The `model_execution` component MAY also carry a sanitized
`metrics.aws_credentials` object: the host's cached observation of the
selected AWS credential source, read from a shared cell with no credential
I/O. It is advisory and never authorizes dispatch. Unlike `kernel`, the block
is sanitized all-or-nothing like `epochs`: any key outside the five below, any
value outside its closed set or bound, or any malformed field drops the whole
object from the response. A missing `aws_credentials` object means the source
state is unknown. `ready` means a locally usable cached row, never remote
permission or fold progress; every other state can still hold a
lifetime-qualified row, so a consumer MUST NOT reduce it to unconditional
readiness.

| field | type | rule |
| --- | --- | --- |
| `kind` | `"none" \| "environment" \| "profile"` | required; which credential source the host selected at start |
| `state` | `"unknown" \| "ready" \| "refreshing" \| "cooldown" \| "login_required" \| "invalid"` | required; a `ready` row past its expiry reads as `unknown` |
| `expires_in_seconds` | unsigned integer, at most 86400 | present only while a live expiry is known; seconds remaining at the read, reported at the bound when larger |
| `next_retry_in_seconds` | unsigned integer, at most 300 | present only while a retry is scheduled; seconds remaining at the read, reported at the bound when larger |
| `consecutive_failures` | unsigned integer, at most `u32::MAX` | required; saturating count of consecutive source failures |

No field carries a profile name, account, role, path, session, token, hash, or
error text. The shared vectors in
`crates/host-runtime/tests/fixtures/source-health-vectors.json` fix the field
set, bounds, and drop cases, and the Rust sanitizer and TypeScript parser MUST
agree on every case.

The `model_execution` component MAY also carry `metrics.bedrock_endpoint`: where
the Bedrock calls of the host's Pi children go (Section 13.7), as
`<scheme>://<host>` or `<scheme>://<host>:<port>` in lower case, or `not_shown`
where the address has no such plain form. It never holds a user part, a path,
or a query. The host drops any other value from the response. A `metrics`
object without the member means that no address was set and the calls go to the
public one.

The `model_execution` component MAY also carry `metrics.provider_addresses`:
an object with a member `opencode` or `pi` for each harness of which the host
keeps an entry (Section 7.2), each an object with one member for each provider
that it keeps one for. The value is `not_moved`, or of a kept address
`<scheme>://<host>`, or `<scheme>://<host>:<port>` where the address names a
port, in lower case, or `not_shown` where the address has no such plain form.
It never holds a user part, a path, a query or a fragment. It says what the
harness stated and not that a call was made. For `amazon-bedrock`,
`metrics.bedrock_endpoint` says where the calls of the host's Pi children go.
The host drops any other harness, provider or value from the response. An
absent harness or provider never says that calls go to the public address.

`host.shutdown` is the authenticated host-global stop. Request and success response are both compact tagged objects; unknown request fields are ignored under the Section 7.1 bounds:

```json
{"op":"host.shutdown"}
```

```json
{"op":"host.shutdown"}
```

Authorization is the bearer key alone, and at a host under a user of its own the operator's connection alone (Section 2). `role` and every other claim MUST NOT grant or deny the operation: any connection that proved a key may stop the host, so no supported key-bearing principal is read-only (Section 2).

The host owns one shutdown commit latch per incarnation with phases `open -> response_in_flight -> committed`:

1. The first requester to find the latch `open` owns the attempt and enqueues its correlated success response on its own connection's single writer.
2. Full-frame publication acknowledgement of that response commits the latch. Only then does the host cancel admission and begin the normal graceful shutdown order of Section 12. The requester therefore observes the complete response before Goodbye or EOF on that connection.
3. Any failure before acknowledgement (enqueue rejection, writer retirement, partial write, write deadline expiry, requester disconnect or cancellation) reopens the latch so a later authenticated requester can commit. The reopen is unconditional; when the host is already tearing down for an independent reason, the reopened latch is moot because admission is refused.
4. Concurrent requesters wait for the active attempt's outcome. After a commit, each waiting or later `host.shutdown` request settles with its own correlated success response while its generation is still live to emit it (a generation already retiring during the drain settles nothing further), and no second commit occurs; cancellation fires at most once per incarnation.

Commit runs inside retained host work (the connection writer task), so cancelling the requester's task after enqueue cannot lose an acknowledged shutdown. `host.shutdown` performs no PID signaling and no publication cleanup of its own: stop-side effects are exactly the Section 12 sequence, and stop verification (publication removal, instance-lock release) is observed through Section 4.3 evidence.

Every connection's ordinary answers (routed responses and stream items, the `route.open`, `catalog.list` and `host.projects` responses, and a `host.status` response larger than one terminal slice) are charged to one shared egress budget of one largest frame, served first come, and a charge is released when its frame is published to the peer; error terminal and rejection bodies are charged to the host's terminal encoding budget, apart from the egress budget, and an empty `StreamEnd` takes no byte charge. A peer that is owed more answers than its ring holds and does not read them holds the bytes of those answers, and once a charge needs more than remains, it and every later charge of every connection wait behind them. The host therefore retires a connection, as for a lost connection (Section 12), when its writer has held a frame that holds egress bytes unpublished for the stall bound (`stall_bound`, default 2 s) while a wait stands beside it on the egress budget (a charge for another connection that waits, or the host's drain for a shutdown); the age is each frame's own, measured from when the writer took it, so the peer's taking one frame does not restart the clock of the frames behind it. A writer whose pending set (`writer_queue_frames` frames) is full counts its oldest pending frame of any charge, since the frames in its admission queue behind can hold egress bytes; such a writer can be retired though its pending frames hold none. The rule closes a holder in that sense, never a connection for its own waits, and a connection beside which no such wait stands keeps the host's 30 s frame deadline (`frame_deadline`), which bounds the publication of each frame its writer takes. A writer whose every counted frame publishes within the stall bound of its taking it is never retired by this rule; one that leaves a frame holding egress bytes, or its full pending set, unpublished past that bound is retired while such a wait stands. While the host drains, a writer whose counted frame is already past the stall bound is retired at once. The frame deadline applies beside the rule, and a `frame_deadline` configured below the stall bound retires a writer first. Behind a peer that does not read, another connection's answer is therefore charged within the stall bound and one retirement, except behind bytes that a handler has reserved and not yet sent: no writer holds them, so the rule retires nobody for them, and an answer behind them waits until the handler sends or drops them or until the bound of its own wait closes its connection; behind K such peers whose charges stand ahead of it in the budget's queue, within about K times the stall bound and K retirements, since each peer's frame starts its clock only when that peer's writer takes it, after that peer is granted its bytes. A frame therefore waits for its bytes of a budget that all connections share, an answer for the egress or the terminal encoding budget and a request for the ingress budget, not by the frame deadline but by a bound that grows with the connections: the stall bound once for each other one that can stand, the host's own among them, or `frame_deadline` where that is the shorter, and one `frame_deadline` on top for what the rule does not end. With 16 others, 62 s with the defaults. The wait is counted from when the bytes were asked for, and at its end the host retires the connection whose frame waited, as before. Once an answer has its bytes, its writer has a whole `frame_deadline` for it. A `host.shutdown` success response has neither that longer wait nor a whole `frame_deadline` behind it: one `frame_deadline`, counted from when the host asks for its bytes, bounds its charge, its place in the writer's queue and its write; the write of the response that is to commit is so bounded only until a shutdown from another source begins. A client's own deadline for a request (Section 11) can end first; that ends the request and not the connection. A retirement under this rule costs what any retirement costs: a peer that still holds its rings two seconds behind it, as a stopped process does, leaves its backing charge in the quarantined bucket (`docs/payload-pool-protocol.md`, Section 9), so a peer stopped for the stall bound and those two seconds meets a cost that took the frame deadline before. The `host.shutdown` success response is charged to the terminal encoding budget, not to the egress budget, so its charge does not wait while the egress budget is spent; it publishes as an ordinary `Response` on its requester's ring, behind that connection's earlier frames. One request owns the attempt and charges its 42-byte response ahead of the commit, which that response's publication makes, while the others wait without a charge; after the commit each waiting or later request charges its own. A `host.shutdown` request is admitted under its own connection's bound of 32, which its no-dispatch rejections share, and not under the pending-request permits.

### 7.7 Mandatory payload-pool setup

Transport setup is complete before the application wire becomes active. The owner-only Unix setup socket authenticates the peer and transfers exactly two memfds plus four connected `AF_UNIX` stream socketpair ends, profile `host-payload-pool`, one 124-byte grant per direction, and a one-use activation token. The client validates both grants against the sole profile's geometry, attaches both directions while they are fresh, then commits activation. Memfds carry pool metadata, descriptor slots, completion cells, and the fixed block arena. The socketpair ends are doorbells and carry coalesced data-ready and capacity-ready tokens only; an eventfd, datagram, seqpacket, or unconnected socket is rejected before traffic. The pool is the only application frame channel. `docs/payload-pool-protocol.md` is the normative low-level authority for the layout, descriptor, completion, wake, and access rules; this section links to it and does not restate them.

A host whose connections are all taken waits for a place that is given back until one second behind the accept (`place_wait`), since a connection that ends gives its permit back, and then the memory of its rings, a moment behind its client's close. Behind that second it answers an authenticated client with one setup message, `{"type":"full"}`, in the framing of Section 5.1 and with no descriptor, in place of the grant, and then closes the socket. The message says nothing else about the host, and a client that did not prove the key never gets it. The managed clients tell it from every other failed setup: the Rust client under the code `setup_failed` (`ClientError::is_daemon_full`), the TypeScript addon in the text of its error. A client that does not know the message fails the setup, as it does for a close with no message. The lifecycle commands `start`, `stop` and `restart` answer it as `connections_full` with the remediation `close_a_terminal`, and change nothing. Beside these connections a host keeps one for clients in its own process (`own_connections`). No other client gets it, whatever it claims in its hello, and nothing on the wire tells of it.

Missing native support, malformed ancillary data, duplicate or extra descriptors, identity mismatch, token mismatch, admission failure, attachment failure, timeout, or setup-socket loss retires the connection before application traffic. Runtime pool corruption or unexpected setup-socket EOF also retires the connection. No setup or runtime failure changes transport or replays an uncertain request.

```mermaid
stateDiagram-v2
  [*] --> Authenticating
  Authenticating --> Attaching: peer proof succeeds
  Authenticating --> Failed: proof, deadline, or socket failure
  Attaching --> Active: descriptors and identity validate; activation commits
  Attaching --> Failed: admission, transfer, validation, attach, or commit failure
  Active --> Closed: clean Goodbye and joined teardown
  Active --> Failed: ring failure or unexpected setup-socket EOF
  Failed --> [*]
  Closed --> [*]
```

`Failed` and `Closed` are terminal for that connection. A caller may establish a fresh connection, which reruns discovery, authentication, descriptor transfer, validation, and attachment from the beginning.

Producers publish before signaling readiness. Consumers arm by generation, recheck after arming, block only when still empty, drain the coalesced token, and recheck the pool. Capacity readiness uses the same lost-wake-safe order and is signaled twice per frame: once when the consumer acknowledges the descriptor, and once when the payload's final owner returns the block. Doorbell EOF proves the peer closed its doorbell holders, not that it unmapped the pool. No timed pool poll, prefault, runtime scheduling selector, or fallback path exists.

`transport.negotiate`, `transport.activate`, and `transport.commit` are not operations of this protocol. A host advertises exactly five channel-0 operations in `host_ops`: `route.open`, `catalog.list`, `host.shutdown`, `host.status`, and `host.projects`. Any other operation receives terminal `unsupported_operation` while the host stays connected if framing remains valid.

### 7.8 Context application protocol

The context application protocol rides on the daemon's routed request envelope (`method`, `session_id`, `project_root`) and adds thirteen method literals, two closed outcome vocabularies, one capability gate, one acceptance gate, and one accounting-profile binding: the three `retrieval.*` methods, the five `review.*` methods, and the five `search.lifecycle.*` methods below. The envelope carries no version field; a strict body that carries a field named `v` answers `invalid_params` as any unknown field does. The literals below change only by an edit to this section, which replaces the prior text.

Methods: `retrieval.prepare`, `retrieval.apply`, `retrieval.confirm`, `review.list`, `review.read`, `review.accept`, `review.use_outcome`, `review.candidates`. Every body is parsed strictly, including each `spans` item; an unknown field is an `invalid_params` transport error, except that on a route whose memory is off the `retrieval.*` methods, `review.list` and `review.read` answer `disabled` ahead of the body. The route binding decides scope: a `project_root` the binding does not accept answers the kernel routes' `invalid`/`project_mismatch` state before the body is read. Receipts belong to the bound project: a `preparation_id` this incarnation minted under another project is `receipt_unavailable` on this route, and a read-back recorded under one project is `unknown` under another. Until the daemon installs an approved receipt limit set, and on a route whose memory is off (Section 7.12) also behind that, every `retrieval.*` method answers `{"kind":"terminal","terminal":"disabled"}`.

A **context** is `{"context_revision": string, "representation": string, "spans": [{"occurrence_id": hex64, "buffer_len": u64, "span": [start, end] | null}], "selection": [hex64]}`; `span: null` selects the whole buffer, and a span item that omits `span` is `invalid_params`. Its preparation digest is `PreparationDigest::derive` over revision, representation, normalized spans, the selection digest, and the accounting profile the daemon binds.

`retrieval.prepare` adds `action` (`append` | `replace` | `suppress` | `reuse`), `edit_bytes` (u64), and an optional `survivors` array of the same span shape as `spans`. The daemon owns the accounting profile: it binds its current profile into the preparation digest and the fingerprint and answers it as `accounting_profile: {"identity": string, "revision": string}` on the prepared answer; a daemon holding no profile answers `{"kind":"terminal","terminal":"profile_unavailable"}` before any capacity check or identity is minted. The harness's own estimator is never the bound profile and is never reported as exact. `replace`, `suppress`, and `reuse` are gated edit classes (`replacement`, `suppression`, `cross_step_reuse`); `append` is not a class and is never gated. The gate is the host backend's per-harness declaration, host-authored static data the daemon reads from the backend once at startup, or at a bind after it has taken in a harness that a join brought, and each route latches when it binds, constant for the route epoch; the gate is a route precondition, answered before the body's context is validated; the route's bound `harness` (Section 2: a scoping claim, not authority) selects which adapter's declaration is read, as it selects the adapter that executes the route's model requests; a class the declaration does not allow answers `{"kind":"terminal","terminal":"capability_unsupported","class":<class>}` and a declaration that could not be read, including a harness whose host adapter reports itself unavailable, answers `{"kind":"terminal","terminal":"capability_undeclared","class":<class>,"reason":<reason>}`, both before any capacity check or identity is minted, and both are checked again on `retrieval.apply` and `retrieval.confirm` for the receipt's own class; a key of another incarnation has no receipt and so no class to check, and it is never forwarded, so its read-back is recorded ungated. Consumer capability strings carried on `route.open` are never read for this decision, the capability answer is not otherwise wire-visible, and no probe or capability field is added to any response. Because the declaration is constant for the route epoch, a consumer that receives `capability_unsupported` or `capability_undeclared` for a class may treat that class as denied until the route is bound again; a refused prepare leaves no preparation state. A context that is not well formed (Section 7.8 context shape) is `invalid_params` for every action, before any capacity or survivor answer. Suppression is whole-message: every selected occurrence MUST appear in `spans` and MUST appear exactly once in `survivors` with the same `buffer_len` as its entry in `spans` (a `spans` list naming one occurrence with two buffer lengths confirms no survivor for it) and a null span or a span covering that whole buffer, otherwise the answer is `preparation_failure` with reason `no_survivor_proof`, `malformed_survivor`, `unconfirmed_survivor`, `span_granularity`, or `selection_not_in_spans`. A `survivors` entry that is not an occurrence identifier and a `survivors` set carrying more than one entry for one occurrence are both `malformed_survivor`; a selected occurrence absent from `spans` is `selection_not_in_spans`. An `edit_bytes` over the append allowance or the replacement capacity answers `{"kind":"outcome","outcome":"preparation_failure","reason":"append_allowance"|"replacement_capacity"}` and mints nothing; a project whose every receipt is in flight or unknown answers the same shape with reason `receipt_capacity`. Otherwise the daemon answers `{"kind":"prepared","preparation_id","preparation_digest","fingerprint","accounting_profile"}`. The fingerprint is a length-delimited derivation over daemon incarnation, context revision, action, selection digest, and the bound profile's identity and revision; the preparation identity is minted per preparation, so two intents over one fingerprint are two keys. A preparation identity is `<incarnation>-<identity>`: sixteen lowercase hex characters, a dash, and sixty-four lowercase hex characters.

`retrieval.apply` carries `preparation_id`, `accounting_profile` (the `{identity, revision}` object the prepared answer carried), and the caller's current context. A missing `accounting_profile`, or one whose members are not identity values, is `invalid_params`; a daemon holding no profile answers `profile_unavailable`; an echo that is not the daemon's current profile answers `{"kind":"terminal","terminal":"profile_mismatch"}`, decided before the digest comparison so the answer names the profile rather than the context. Answers:

| Answer | Meaning |
| --- | --- |
| `{"kind":"forwarded","preparation_id","forwarded_identity","action","edit_bytes"}` | The receipt moved from prepared to in flight and recorded `forwarded_identity` before answering; the caller applies the edit and confirms. |
| `{"kind":"receipt","state":"in_flight","forwarded_identity"}` | A duplicate while an apply is in flight; nothing is forwarded again. |
| `{"kind":"receipt","state":"complete","outcome"}` | The known outcome of an earlier acknowledgment. |
| `{"kind":"receipt","state":"unknown"}` | The key names another daemon incarnation or its acknowledgment was lost; nothing is forwarded and the state stays `unknown` until a confirm with an applied identity reclassifies it. |
| `{"kind":"terminal","terminal":"stale_preparation"}` | The current context's digest, which covers the echoed profile, differs from the prepared one before any forward. |
| `{"kind":"terminal","terminal":"conflict"}` | Same key, different digest, after a forward. |
| `{"kind":"terminal","terminal":"receipt_unavailable"}` | The key names this incarnation but this project holds no receipt for it: never made, made under another project, expired, or evicted; it never authorizes a replay. |

`retrieval.confirm` carries `preparation_id`, `forwarded_identity`, `applied_identity` (string or null; omitting the field is `invalid_params`), and `outcome`. `outcome` is exactly one of `keep`, `append`, `applied_replacement`, `preparation_failure`; `unknown` is a receipt state and is never accepted as an outcome. A confirm whose `applied_identity` equals the recorded forwarded identity completes the receipt; a confirm without an applied identity leaves it `unknown` with the forwarded identity still recorded; a `forwarded_identity` other than the recorded one, an applied identity other than the recorded one, a confirm of a preparation that was never forwarded, or a second acknowledgment with another outcome is `conflict`. A `preparation_id` of this incarnation that this project holds no receipt for is `receipt_unavailable`. For a key of another daemon incarnation the daemon holds no record: a confirm whose `preparation_id` has the minted shape and whose `forwarded_identity` and `applied_identity` are equal 64-character lowercase hex identities completes and is recorded under the bound project; a read-back the project cannot record because every receipt is in flight or unknown is `receipt_unavailable` and records nothing; anything else leaves `unknown`. A later confirm of a recorded read-back is judged like any recorded receipt: the same forwarded identity, applied identity, and outcome answer `complete`, anything else `conflict`. An empty replacement is `applied_replacement`. A daemon receipt alone never yields a complete state: only a confirm carrying the applied identity does.

**Review operations.** `review.list` and `review.read` are local reads of the bound project's completed MemoryReviewer review outcomes and the proposals they select. Neither contacts a model, mutates a receipt, or accepts anything; `review.accept` below is the only review operation that writes, and at a host under a user of its own it is the operator's (Section 2). They do not depend on the receipt limit set: a route bound to a root the binding does not accept answers the kernel routes' `invalid`/`project_mismatch` state and an unready Kernel its kernel state, as the kernel routes do, but for the exception of Section 7.12; an uninstalled Memory Store, or a root whose memories authority is not MODULE, answers `{"kind":"terminal","terminal":"disabled"}`; a Memory Store that cannot be read, during the authority lookup or the read itself, answers `{"kind":"terminal","terminal":"store_unavailable"}`. On a route whose memory is off (Section 7.12), `review.list` and `review.read` answer the `disabled` terminal once the `project_root` has passed, ahead of the Kernel's state and of the body, and read nothing; `review.accept` asks nothing of the memory switch, but where the project is archived (Section 7.20) it answers the same terminal, behind the Kernel's state and the parse of the body. A closed activation gate does not disable them, because an outcome already recorded is readable whether or not new disclosure is admitted. Bodies are parsed strictly after the envelope keys are removed; any other unknown field is `invalid_params`.

`review.list` carries an optional `after` (a causal identity, hex64, the page starts after it; absent or `null` starts at the first identity, as a response's `next: null` spells the end of a walk; any other spelling is `invalid_params`) and an optional `limit` (1–64; absent, `null`, zero, or larger is clamped into that range). It answers `{"kind":"page","items":[...],"next": string | null}`, the completed receipts in causal-identity order, `next` the last identity when the page is full and `null` otherwise; a page exactly filling the limit yields a `next` whose follow-up may be empty. The walk is live, not a snapshot: a receipt that completes while a walk is under way is listed on that walk only if its identity orders after the cursor, and otherwise on the next walk from the start. A receipt still in progress is not an outcome and is not listed. Each item is `{"causal_identity": hex64, "generation": u64, "outcome": "complete" | "abstained" | "failed" | "cancelled" | "unknown" | "expired", "selected": bool}` with `"reason"` present only under `abstained`, one of `owner_sensitive`, `wrong_scope`, `secret`, `expectation_changed`, `undisclosed_citation`, `partial_disclosure`, `model_declined`, `budget_exhausted`, `invalid_proposal`. An item lists from the receipt row alone; no Kernel row is read and no payload, evidence, or project text appears.

`review.read` carries `causal_identity` (hex64; any other spelling is `invalid_params`) and answers the proposal its completed receipt selects. The receipt's selection records the Kernel project digest the proposal was staged under, and the read binds to that recorded digest, so every root bound to the project reads the same proposal whichever root bound most recently and across a daemon restart: `{"kind":"proposal","causal_identity","reference":{"database_incarnation_id","candidate_id","payload_digest"},"proposal": <staged proposal>,"review_expires_at": i64}`. The proposal is the Kernel's staged `ReviewProposal` as serialized: `action`, `target`, optional `new_text`, `support`, `contradictions`, `limitations`, `uncertainty`, `manifest`, `policy_dependencies`. `review_expires_at` is the live review hold's expiry and the only source of the review deadline. Otherwise the answer is `{"kind":"terminal","terminal": t}` with `t` one of `not_selected` (no job, no receipt, a receipt in progress, or a terminal that selected nothing, including every abstention), `incarnation_mismatch` (the receipt binds another Kernel or Memory Store incarnation than the live pair), `selection_mismatch`, `kernel_refused`, `review_expired` (the review hold ended; selection never refreshes a deadline), `dependency_refused` (a disclosed input no longer passes the Kernel for a local reader), or `store_unavailable`. A staged row the Kernel classifies `Secret` is `dependency_refused`; its proposal is never returned.

`review.accept` carries `causal_identity` (hex64), `operation_key` (1 to 128 visible ASCII bytes, 0x21 to 0x7E: the caller's idempotency key, scoped to the job's causal identity), `reference`, the object `review.read` returned under that name with its `database_incarnation_id`, `candidate_id`, and `payload_digest` unchanged, and `target`, the selected proposal's `target` exactly as `review.read` returned it; any other spelling of a field, a missing field included, is `invalid_params`. It applies the proposal the job's completed receipt selects, when `reference` names that proposal, through one Kernel envelope that checks the exact target, every disclosed input under the live review hold, and every policy-union member, or replays the settlement an earlier acceptance of the proposal recorded under any operation key, unless an erase (Sections 7.16 and 7.17) has since overwritten the text of the memory that acceptance wrote. The replay is answered before the review hold or the queue deadline is consulted. After a settlement, new or replayed, the daemon ends the proposal's review hold, and a `review.read` of that proposal then answers `review_expired`, or `kernel_refused` once the Kernel store no longer holds the proposal's text; a release the store fails leaves the hold to its expiry. A job the retirement sweep deleted, ninety days after its queue deadline, has no receipt, so a replay that names it answers `not_selected`. A request whose `reference` names another proposal than the job's completed receipt selects answers `not_selected` as well and writes nothing: once a later job of the same inputs holds the causal identity, an acceptance built from a read of the retired job's proposal carries that proposal's `reference`, and the caller reads again. Neither `not_selected` nor `store_unavailable` on a `review.accept` sent again tells the caller whether its first send was applied. It answers `{"kind":"settled","replayed": bool,"settlement": <settlement>}`, the settlement as the Kernel records it: `version`, `proposal_id`, `payload_digest`, `receipt_generation`, `kernel_incarnation`, `memstore_incarnation`, `project_digest`, `action`, `target`, `commit_seq`, and `effect`, one of `{"kind":"unchanged"}`, `{"kind":"retired","object_id","object_kind","invalidated_commit_seq","granted_authority_before","demoted","deferred"}`, `{"kind":"created","object_id","admission"}`, or `{"kind":"revised","object_id","predecessor_object_id","predecessor_source_revision","source_revision","predecessor_disposition","admission"}`, where `admission` is `{"disposition","effective_maturity","visibility","source_class","taint_class","sensitivity_class"}`. A create is scoped to the bound project's scope, which a kernel route materializes on its first commit. After the route's state is answered and the body is decoded, acceptance is disabled on an archived project as above, and otherwise has its own gate. After the body is validated and the route's state is answered as for `review.read`, and until the deployment owner's acceptance record names the live Kernel and Memory Store incarnations, it answers `{"kind":"terminal","terminal":"disabled"}`; the disclosure activation gate neither opens nor closes it, and the connection key is the caller's authority on any route, observational or not. Otherwise the answer is `{"kind":"terminal","terminal": t}` with `t` one of `not_selected` (as for `review.read`, the request names another proposal than the receipt selects, or an erase has since overwritten the text of the memory that the acceptance of the selected proposal wrote, whatever reference, target and operation key the request holds), `incarnation_mismatch`, `selection_mismatch` (each as for `review.read`), `unavailable` (no selected proposal of this run is readable, or a create finds no scope of the bound project), `review_expired` (the review hold ended, or the queue deadline was not after the selection), `changed` (the target, an owner, or a disclosed input moved, or the request names another target than the proposal's), `conflict` (the job's operation key was used for another target), `invalid`, or `store_unavailable`. A refused acceptance writes nothing.

`review.use_outcome` carries `object_id` (a decision object id of 1 to 512 bytes; any other spelling of the field, or an id outside that length, is `invalid_params`) and answers the use-outcome counts of that decision within the bound project: `{"kind":"counts","object_id": string,"served_sessions": u64,"disputed_after_serve": u64}`. `served_sessions` is the number of unretired use-outcome serving records of the bound project whose decision rows name the object, one per (harness, session, served set), and `disputed_after_serve` the number of those records after whose `served_commit_seq` a committed `mark_disputed` or `contradict` admission on the object's lineage followed; both are derived at one Kernel snapshot, so `disputed_after_serve <= served_sessions`, and a decision the project never served answers `0` for both. A route whose memory is off (Section 7.12) answers `0` for both as well, whatever the project served: once the `project_root` and the body have passed their checks, and with neither the Kernel's state nor its store read. A decision of another project, and one that the daemon keeps for one principal alone on a route that does not name that principal, answers `0` for both as well. Where a pass serves decisions that the daemon keeps for its route's principal alone, those are one served set and the other decisions of the pass are another, each with a serving record of its own; so while the other decisions stay the same, a change among the first changes no count of theirs. The answer names counts only, never a session. The method reads the Kernel alone and binds through the kernel-route scope, so the route's state is answered before the body is validated: a route bound to a root the binding does not accept answers the kernel routes' `invalid`/`project_mismatch` state, and an unready Kernel answers its `unavailable` state (reason `store_starting`, `store_unavailable`, or `store_unsupported`). A failed read answers the kernel state its failure maps to, such as `unavailable`/`store_busy`; the read, including its wait for a Kernel reader, runs under a 5 s bound, and a read that exceeds the bound answers `unavailable`/`store_busy`. No state answer carries a count. An uninstalled Memory Store, a root without MODULE memories authority, and a closed activation gate do not change the answer, so no `disabled` terminal applies. The connection key is the caller's authority on any route, observational or not, and the read authorizes nothing else. A daemon that predates the method answers the `unrecognized_request_shape` error. A client decodes each count as an exact integer no greater than 2^53 and treats any other answer, any count outside that range, a body it cannot decode, and the `unrecognized_request_shape` error as unavailable; any other error fails the request. No other answer and no error yields a zero count.

`review.candidates` lists one decision's contradiction candidates: derived rows naming a published source descriptor whose text overlaps the decision's summary lexically. A candidate is an overlap, not a judgment. It carries `decision_object_id` (a decision object id of 1 to 512 bytes; any other spelling, or an id outside that length, is `invalid_params`), an optional `after` (the `next` of a prior page, an opaque cursor over the page order; absent or `null` starts at the first row; any other spelling, or a cursor not in the form this store issues, is `invalid_params`, judged after the terminals below), and an optional `limit` (1–64; absent, `null`, zero, or larger is clamped into that range; a JSON number is read as the IEEE 754 double its spelling denotes, an integer-valued non-negative double is its integer, and a negative or fractional double or a non-numeric spelling is `invalid_params`). It answers `{"kind":"page","as_of": u64,"items":[...],"next": string | null}`, the decision's rows ordered by `score` descending, then `created_at_ms` descending, then `evidence_id` ascending, `as_of` the Kernel tip the page was judged at and `next` the cursor after the page's last stored row when the store holds a further row for the decision and `null` otherwise. Each item is `{"evidence_id": string, "decision_object_id": string, "decision_id": string, "matched_terms": u32, "decision_terms": u32, "score": u32, "publish_tip": u64, "created_at_ms": u64}`, `1 <= matched_terms <= decision_terms` and `score` in basis points (`matched_terms * 10000 / decision_terms`, so 1 to 10000) and `evidence_id` the evidence row a `kernel.commit` dispute of the decision cites; no descriptor text, summary, or term appears. `as_of`, `publish_tip`, and `created_at_ms` are non-negative integers no greater than 2^53 - 1 (a JavaScript safe integer), so each stays exact in an IEEE 754 double; a client decodes each as an exact integer in that range and treats a page carrying any other value as an answer it cannot decode. The item key set is closed, so a new item field ships under a new method. A row whose Kernel incarnation or matcher digest differs from the reader's, whose evidence is not live at `as_of`, or whose `publish_tip` is past `as_of`, is left out of the page, so a page may hold fewer rows than its limit while `next` is not `null`, and a continuation page may hold no row; a caller follows `next` until it is `null`. The method binds through the kernel-route scope: a route bound to a root the binding does not accept answers the kernel routes' `invalid`/`project_mismatch` state, and an unready Kernel or a failed Kernel read answers its kernel state. A route whose frozen `contradiction_candidates.enabled` is false or whose memory is off (Section 7.12), or a root whose memories authority is not MODULE, answers `{"kind":"terminal","terminal":"disabled"}`, and `disabled` precedes `not_live` and the page: an authority that leaves MODULE before the page is read answers `disabled`, and the page is read in the connection that judges the authority; an uninstalled Memory Store, or one that cannot be read, answers `{"kind":"terminal","terminal":"store_unavailable"}`; a decision that is not live, not in the `memory` domain, a pasted block of a user message (`decision_kind` `PASTED_TEXT`, section 7.9), scoped to another project, hidden on explicit search, superseded, or in a superseded, contradicted, rejected, or quarantined disposition at the reader's tip answers `{"kind":"terminal","terminal":"not_live"}`. The pass that writes the rows and the sweep that removes them judge a decision by the same rule, so a pasted block gets no row; the pass reads the project's 4,096 newest explicit search decisions before it judges them, and a pasted block is one of those. An eligible decision with no rows answers an empty page. The read contacts no model and writes no Kernel or Memory Store row; an observational route reads it as any route does. A daemon that predates the method answers the `unrecognized_request_shape` error; a client renders that error and an undecodable answer as a state it does not recognize, and an `invalid_params` error as the caller's input.

Receipt state, which here excludes the Kernel's stored `kernel.commit` receipts (Section 7.16), is in memory and cleared by a daemon restart or by uninstalling the limit set; either retires the incarnation, so the earlier keys are `unknown`. It is bounded per project by a key count enforced when a key is minted or a read-back is recorded, and store-wide by a retention measured from creation that MUST be at least twice the 30 s request deadline of Section 11 so one request plus one full-length retry never meets an expired key. The key count has a fixed ceiling; a limit set above it or below the retention floor is refused at installation. A limits change keeps the receipts and applies the new bounds to them at the next access: a narrower count evicts the excess settled receipts at the next mint, and a shorter retention expires the receipts already past it.

**Search lifecycle operations.** `search.lifecycle.status`, `search.lifecycle.rebuild`, `search.lifecycle.disable`, `search.lifecycle.recover`, and `search.lifecycle.abandon` are the operator surface for the search projection's lifecycle record. `eidnara-host search` sends them over a route bound with harness `cli`. The connection key is the operator's authority, as for `host.shutdown` (Section 2), so any route holding it may call them, whatever its harness, and at a host under a user of its own a route of the operator's connection alone: the harness value adds no authority, and Section 8.2 gives what the value `cli` selects. Bodies are parsed strictly after the envelope keys are removed; any unknown field is `invalid_params`. A route bound to a root the binding does not accept answers the kernel routes' `invalid`/`project_mismatch` state, and an unready Kernel its kernel state, as the kernel routes do, but for the exception of Section 7.12. A daemon with no search lifecycle owner, and a `search.lifecycle.status` whose progress read ended abnormally, answer `{"kind":"terminal","terminal":"unavailable"}`. A request the owner refuses answers `{"kind":"terminal","terminal":"refused","reason": string}`, the reason bounded to 512 characters.

| Method | Body | Answer |
| --- | --- | --- |
| `search.lifecycle.status` | none | `{"kind":"status","record": R,"admission": {"state":"admitted"} \| {"state":"refused","reason": code},"progress": P}` |
| `search.lifecycle.rebuild` | none | `{"kind":"recorded","attempt_id","replayed"}`, with `replayed: true` when an operator rebuild is already recorded, or terminal `not_current` when the record is neither Current nor that rebuild |
| `search.lifecycle.disable` | none | `{"kind":"disabled","record": R}` once the disable closed admission and reconciled its consumer |
| `search.lifecycle.recover` | `authorization_ref` | `{"kind":"recorded","attempt_id","replayed"}`, with `replayed: true` when a recovery under the same reference is already recorded, or terminal `not_disabled` when the record is neither Disabled nor that recovery |
| `search.lifecycle.abandon` | `operator_id`, `reason` | `{"kind":"abandoned","consumer_id","record": R}`, or terminal `nothing_to_abandon` when the record is not Disabled, its disable has not released the local family and recorded `through`, or it is already deregistered |

`R` is `{"state":"absent"}`; `{"state":"intent"|"current","transition","cause","attempt_id","consumer_id","generation_id","recovery_target": i64 | null,"episodes":{"allowance","consumed","deadline"}}`; `{"state":"disabled","consumer_id": string | null,"through": i64 | null,"deregistered": bool}`; or `{"state":"unavailable","reason": string}`. A rebuild names the Current seed and reads through the next consumer under cause `OperatorRequest`. A recovery is a new `AuthorizedRecovery` operation under cause `DisabledRecovery` over the current selection. It reads through the consumer that an unfinished construction in the disabled record registered, and otherwise through the consumer after the disabled one. A replayed recovery that finds admission still latched reconciles the recorded recovery before it answers. `authorization_ref` follows the authorization-reference rule (1–128 ASCII letters, digits, `-`, `_`, `.`, `:`). A disable's cleanup runs within the cleanup envelope its record fixes, the shorter of `physical_drain_ms` and `B_recovery_ms` measured from when the disable was recorded, and within the request budget, whichever ends first. An abandonment records the kernel's audited `ConsumerAbandonment` with `operator_id` and `reason`, each 1–512 bytes and redacted before storage, under the request's budget. While more than one second of the cleanup envelope remains, it then runs the disable's cleanup again under that budget; otherwise it runs no cleanup and marks the record `deregistered` in the same call, so an authorized recovery remains available. Its kernel commit is keyed by the consumer, so a retry with the same fields replays it, and a retry that finds the consumer already released but deregistration pending records no second abandonment and finishes by the same rule. A `refused` answer can follow the consumer's release, and the same request can be repeated; for a record of another kernel it stays refused. A default disable never abandons a consumer; a consumer left registered so keeps an `erase_decision` or an `erase_project` at `pending` (Sections 7.16 and 7.17). `P` is `{"tip": i64 | null,"checkpoint": i64 | null,"lag_commits": i64 | null,"rebuilds":{"recorded": u64,"completed": u64,"renewed": u64},"blocked": string | null}`. `tip` is the Kernel tip read for this answer, `null` when the Kernel could not be read within the operation's budget. `checkpoint` is the commit the selected family had applied when the owner last observed it, `null` until a selected family is observed, after an observation that could not read one, and after a slice that found the record disabled, a disable reconciling, or the owner shut down. `lag_commits` is `tip - checkpoint` floored at zero, `null` when either is. The `rebuilds` counters count, since the daemon started, the first builds and rebuilds its slice loop recorded, the builds that reached Current, and the renewals of a lapsed rebuild. `blocked` starts with `claim sources <reason>` when the claim-source runner's last change page, or its last reconcile or scan page, ended blocked, the reason that slice's log line carries, which behind an artifact store that the store's own storage-error mapping latched ends `; the artifact store latched at <place>: <error>` with the kernel's first storage failure (a latch that the store's mapping did not set adds no such ending, also behind a later mapped failure; Section 7.6 names those sites. The place is the line of the kernel's source that mapped the failure, one of two lines for the steps of a batch ingest. In the status a blocked end too long for the 512-character bound is shortened so that the first failure stands whole; the log's line holds the end whole); the lifecycle reason, where one stands, follows it after `; `; lifecycle slices leave the claim-source reason alone; a page that does not end blocked clears the reason of its own kind alone, since a change page alternates with each page while the runner reconciles and scans; a slice that fails clears none, and a paused runner's slice clears both. The lifecycle reason is the reason the last slice gave for leaving the record or its Current family where it was (a record that did not advance, closed admission, a blocked catch-up episode, a required rebuild, or an expired rebuild), with `; coverage: <reason>` appended when the last observation of the selected family failed, or the refusal of the recording that slice asked for; it is `null` after a slice that advanced the record, found the family current or caught it up, or found the home unregistered or disabled, and from the time the loop writes the recording a slice asked for until the next slice ends; a slice that hands a supervisor back for joining leaves the earlier value when that supervisor drains, whatever its catch-up episode found, and reports `did not advance: maintenance did not drain: <reason>` when it does not. The value is `null` when neither reason stands. The lifecycle reason's text before `; coverage:` is the reason the daemon logs for that slice, and the value is bounded to 512 characters, which cut the lifecycle reason ahead of the claim-source reason; it is written for a person, and a program reads only whether it is `null`.

### 7.9 Native automatic memory capture

`memory.capture`, `memory.capture.next`, `memory.capture.submit`,
`memory.capture.status`, and `memory.capture.drop` use the Context route. These are harness lifecycle
calls, not model tools. The route supplies project, harness, and session
identity. Unknown fields, including a field named `v`, are refused with
`invalid_params`. Optional `project_root` must be an absolute path matching the route,
never null or another type.

A checkpoint is:

```json
{"method":"memory.capture","session_id":"session-1","project_root":"/workspace/project","messages":[{"id":"native-message-1","role":"user","text":"Project conversation text.","created_at_ms":1798000000000}]}
```

`messages` contains 1 to 32 entries with exactly `id`, `role`, and `text`, and
optional `lead`, `tail` and `created_at_ms`.
IDs are distinct, nonempty, at most 256 UTF-8 bytes, and contain no control
characters. Role is `user` or `assistant`. Text is nonblank, as Rust's `str::trim`
reads it, and its aggregate size is at most 65,536 bytes. Clients split larger
native text on UTF-8 boundaries, and send a message whose native id breaks these
rules, or is no well-formed UTF-16, in the same split form; a lone surrogate in a
text leaves as U+FFFD. The id of such a part is the SHA-256 digest of the native
message id in lower-case hex (of its UTF-8 bytes, or of its UTF-16LE bytes where it is
not well-formed), `:`, and the part's byte offset in the message; it tells the daemon
that the text is a part, and a part that comes under another id is read as a whole
message.

`lead` and `tail` are the text of the same message directly before and directly
behind the entry's `text`: strings of at most 65,536 bytes each, and of 131,072 bytes
together in one request. An entry that has one of them not empty and no such id is
refused with `invalid_params`, and the request with it. A client that splits a message
gives each part as much of both as the message holds and the bound allows, and splits
its requests by bytes, since the body limit of 1 MiB covers them. The daemon scans the
three together for credentials, stores the redacted `text`, and keeps nothing of the
other two. A credential that a cut runs through leaves its placeholder in the part on
each side of the cut and none of its bytes in either, with two limits. One that runs on
for more than 65,536 bytes behind the header or the name that shows it is not seen in
the parts past that. One that stands in an unbroken row of candidates, which begins
ahead of `lead`, can be missed where a scan of the whole message finds it. A `tail`
of 65,533 bytes or more can end inside the message, so a named value in quotes that is
still open there counts as one that goes on to its end. Where the route's transient-tool list takes `read`, the daemon also
looks in the three together for the files that a Pi user gave with the message (below) and takes them out of `text`; a
block that is still open at the end of such a `tail` counts as one that goes on to its end, and a `text` that lies wholly
within such a file is skipped as a transient fragment is. It looks only where `lead` begins with the message itself, so what
a later part holds of such a file is kept.

A candidate of more than 32,768 bytes is not judged: each part that it reaches is
withheld whole. It ends where its value ends, and a word or a quoted section, which is
not read to its end, with its line at the latest.

A part that comes without `lead` and `tail` is scanned alone, and a credential across its cut can
then be stored in pieces. A daemon that does not know the members refuses the whole
checkpoint with `invalid_params` and stores none of it.

`created_at_ms` is when the message was said, by its harness, or, for a part that the portable contract's gateway hands
in, when the line of its `offer` arrived, in milliseconds: an integer from 0 to 2^53 - 1, and any other value, `null`
included, is refused with `invalid_params`. It is Pi's `message.timestamp`, or else its entry's
`timestamp`, and OpenCode's `time.created`, so an answer of the assistant is dated by its start. A harness can make the
message later than the user typed it, and the user can have had capture off as they typed it. So the plugin offers the
earlier of the message's time and the one at which it was given the text, where it has that. In Pi that is the time of
the `input` event, for each message that the plugin can lay to one: Pi stamps the message once the input handlers, a
compaction and the handlers of other extensions are done. Where the plugin offers the stored text and that stamp comes
at most one second behind the event, the stamp counts and no record is written. The prompt that `/eidnara-aug` was
given is sent as a message once the researcher is done, and it is of the time of the command. The plugin keeps the time
under the key `eidnara-typed-at` of the text part's `metadata` in OpenCode, and as `at` of the entry's `eidnara-typed`
record in Pi. Where the text of a command ran a shell line, the OpenCode plugin records it under the key
`eidnara-typed-ran` of the same part's `metadata`, beside the typed record, as the SHA-256 of the part's text in
lowercase hexadecimal: the record counts beside that text alone, and goes where the text goes, as into a fork. It writes
none on a text that opens with the line of an editor's attachment, a path or a URI alone in brackets, and takes an
older one off the text of a command that ran no shell line.
OpenCode 1.19.6 puts what the line printed
among the template's words and keeps no trace of which bytes those are. The plugin fills the command's template with
the typed words as OpenCode 1.19.6 does, and looks there for OpenCode's own form of such a line, a `!` and a text
between backquotes; of a command whose template it does not know, as one that a skill or a prompt of an MCP server
brings, it looks at the typed words alone. The key reaches the daemon with the part, in the window of a pass
(`native_messages`); OpenCode hands a part's metadata to no model. A prompt that Pi's terminal holds back until a compaction is over has its `input` event then, and a
message that the plugin can lay to no event keeps Pi's stamp. OpenCode names no time of the submit of a command. There
`/eidnara-aug` and the line of a command that runs in a subagent are of the time of the plugin's hook, which OpenCode
calls once it has prepared the command and the hooks of earlier plugins are done, and any other command is of its
message's `time.created`, which comes behind that. What the user typed in answer to OpenCode's `question` tool carries
that part's `state.time.end`, and a comment on a line its message's value. Each fragment of a split message carries the
message's value, and a plugin leaves the member out where its harness gives none. It decides which messages a deletion of
the session passes over, as set out below, as well as which are passed over behind a time that the user had capture off,
behind a change of the user's own file or of a link on the way to it, and in a project restored from an archive once the
time of its last restore is known (below). The daemon also uses the time of a
queued source, where it holds one, under the rules for a later statement and for a repeat (below).

Reasoning, tool output, and synthetic summaries are excluded, except the typed
answers of OpenCode's `question` tool and the comment of an OpenCode line-comment
part.

A typed answer is read from a completed tool part named `question`. Its
`sessionID` is the session captured, its `id`, `messageID` and `callID` are
strings, and in a stored message `messageID` is that message's id.
`state.input.questions` is an array of objects, each with a string `question` and
an array `options` of objects with a string `label`; `state.metadata.answers` is an
array of the same length whose items are arrays of strings; and `state.time.end` is
a nonnegative integer. `state.output` is exactly the sentence OpenCode writes for
them: `User has answered your questions: `, then for each question
`"<question>"="<answers>"`, joined by `, `, where the answers are joined by `, ` and
stand as `Unanswered` when there are none, then
`. You can now continue with the user's answers in mind.` A part that differs in any
of this offers nothing, such as one a plugin changed or one whose output the
host's cap on tool output cut. An answer that equals a label of its question is a
choice among the agent's words and offers nothing either. An answer or a comment
(below) is blank where it holds nothing but white space and U+FEFF. Each other answer
that is not blank is an entry of role `user` whose `text` is the answer alone and whose `id`
is `opencode-question-answer#<key>#<question>#<answer>`: the two places count from
0, and `<key>` is the part's `id` where that is 1 to 128 ASCII letters, digits, `-`
or `_`, and else the lowercase hex SHA-256 of its UTF-8 bytes. The plugin passes over
an answer whose `state.time.end` lies more than 48 hours back or before the
session's own `time.created` (below), and every answer given
in a subagent's session.

Where the route treats OpenCode's `question` tool as transient, what the person typed into the call is part of its
result; `memory.capture` skips an entry under its typed-answer id. On such a route a `user` fragment with a hashed
fragment id can enter the queue only after a committed pass classifies its message as durable; a split typed answer has
no such message. A part of a long line comment, or of the long line of a command that runs in a subagent, is of no
message that a pass holds, so it is not queued.

A line comment is a text part of a `user` message whose `ignored` is absent or
`false` and which holds a string under `metadata.opencodeComment.comment`, whatever
its `synthetic` says. It is read ahead of the exclusion of synthetic parts, and it is
no text of the message's own: its `text`, a sentence the app writes around the
comment, is offered nowhere, and a value under `eidnara-typed` on it is no record. It
needs none: the plugin writes `false` in an `opencode run` process alone, and in
OpenCode 1.19 that command posts a text part of its own with every message and no
line comment. A comment on a part that a plugin marked as its own, with a
`metadata.marker` that has a `kind`, is offered nowhere, and neither is the part's
`text`. Each other comment that is not blank is an entry of role `user` behind the
message's own, with the comment as its `text` and `opencode-line-comment#<key>` as
its `id`. The time of the message decides its age, and a message whose record says
that nobody typed it, or that names an unknown command, offers no comment. An answer
or a comment of more than 16 KiB is split like any other message, and no statement in
a fragment is approved as one of a whole message is.

A `pi` transform also checkpoints the text of its window, and the daemon splits and scans a long message of it by the
same rule. A transform's checkpoint ends at the first part that is refused, so the parts behind it leave no record by it. A transient answer (below) is no source, and on a route with a transient tool, or in a
session in which a pass of this build has withheld something, no other assistant message is one until a pass that holds it has committed. Pi gives the wire role `user` to bash executions, extension messages, and branch and compaction summaries,
and it stores the body of a prompt template or a skill as the user's message; a window message is a source only when its
wire role and its own native row's role are both `assistant`. A transform of another serializer profile, one that
carries no native rows, and one whose native rows and messages differ in number each yield no source. The native role
names the kind of Pi entry; it does not show who composed the text of a `user` entry, and the row's `userTyped` (section
7.10.3) can say that the plugin does not offer the text as the user's, never that the user typed it, and source capture
takes no text from the row's `typedLine`, so the user's text reaches memory capture from the Pi plugin alone, which
offers this process's pairing for the entry (for a typing input event of a session with an interface, the event's text,
or, where the event's line names a prompt template or a skill that Pi lists, the words behind the name, and nothing
where there are none, or, for `/eidnara-aug`'s send, the prompt given to the command instead; or nothing), else the
entry's latest record that holds another text than the stored text (one that holds no text offers nothing), else the
entry's stored text. The OpenCode plugin offers for a user message whose record names a command that it knows the words
the user typed behind the command's name, in place of the command's body, and no text of the message's own where no word
stands behind the name; a message whose record names a command that it does not know offers nothing. A `subtask` part
itself offers no message text. The OpenCode plugin knows a command that its server's list has named to this instance or
that this instance has run. Here white space is JavaScript `\s`, including line terminators, counts are in UTF-16 code
units, and a word is a maximal run of units other than white space. Where either plugin would offer words behind a name,
including for a subtask command below, it offers the whole line instead if any of the following holds: (1) the name ends
in `=` or `:`, or ends in a suffix consisting of either mark followed immediately by one or more units of white space
and then one word, or ends in `Authorization:Bearer` or `Authorization:Basic` in any ASCII case, where U+017F may stand
for the `s` of `Basic`, with zero or more units of white space on each side of the colon and no ASCII letter, ASCII
digit or `_` immediately ahead of `Authorization`; (2) the name ends in a word in which a `-` either starts the word or
immediately follows a unit other
than an ASCII letter, an ASCII digit or `_`; (3) a word behind the name starts with `-`; (4) the first unit other than
white space behind the name is `=` or `:`; (5) the words behind the name contain this consecutive sequence: one of `=`,
`:`, `>`, `|` or `,`, then zero to eight units each of which is white space, a straight ASCII single or double quote, a
backtick, `=`, `:`, `>` or `|`, then at least eight units in a row other than white space; or (6) the words behind the
name contain at least 24 units in a row each of which is an ASCII letter, an ASCII digit, `_` or `-`. This leaves the
name available to the daemon's scan for credentials in case it supplies a label for a value in the words. Where
`opencode acp` serves an editor, OpenCode joins the text parts of a message that begins with a slash into the command's
line and writes each run of white space as one space, so an attached file or selection stands in the arguments. The
plugin's line ends there ahead of the first `[` that opens an absolute path, or a URI with no white space and a
lower-case scheme of at least two characters, and that is closed within 4,200 characters by a `]` with a space or
nothing behind it; what the user typed behind an attachment goes with it. Where the editor cut shortens the prompt that
`/eidnara-aug` sends, the OpenCode plugin records the shortened command line and reads it by the same command rule;
otherwise it reads the sent prompt as ordinary message text. It offers nothing for a message that `opencode run` posted
from its own server, and otherwise the text of the message's parts that are neither synthetic nor ignored. Of those it
leaves out
a part that a plugin marked as its own, with a `metadata.marker` that has a `kind`, a part that holds the comment
`<!-- OMO_INTERNAL_INITIATOR -->`, under which a plugin sends a prompt of its own, and the blocks that plugins put into
a part: a known notice whose marker opens a line, up to the next line that is empty or holds spaces and tabs alone (for
a `[SYSTEM DIRECTIVE:` the lists behind one included), and a `<system-reminder>`, in any ASCII case, that opens a line
and is closed. Where `opencode acp` serves an editor it also leaves out a part whose first line is alone in brackets and
is an absolute path that holds no `] `, with or without a line number, or a URI with no white space and a lower-case
scheme of at least two characters. OpenCode writes such a line over an attached file or selection; an attachment with
another first line is offered as the user's text. As such a message arrives, the plugin records `true` under
`eidnara-attachment` in the `metadata` of each part that it leaves out so, and a part with that record is left out in
every process, since only the one that serves the editor knows that an editor sent it. Any other value is no record.
OpenCode does not say who wrote a part, so text that a plugin adds with no such sign is offered as the user's. Optional
`model` is a nonempty provider/model identifier of at most 512 bytes without control characters. A checkpoint never
invokes a model, with or without this hint.

An OpenCode command that runs in a subagent is stored as one `subtask` part, which has no place for the typed line.
Where the user typed arguments and no text part took the command's mark, the OpenCode plugin offers the words typed
behind the command's name, once, as the command is submitted, as an entry of role `user`. The hook that sees the
submission is given no message id, so the plugin makes one for each call of the hook, `opencode-command-<UUID>`. That is
the entry's `id` where the offered text is at most 16 KiB; longer text goes as fragments under the ids that a stored
message's fragments get. No stored message has either id: a reader that joins a capture row's message id to the
harness's store finds none, an undo of the message does not name the row, and its decisions cite no message and wait for
no source publish. For the statement rules below, `opencode-command-<UUID>` counts as the entry's own message id. The
plugin keeps no copy for a second try: words offered so are an exception to the rule that unacknowledged input stays
available for retry. The offer can take more than one request, and each answer speaks of its own request alone.
A request adds none of the command's text where it is not sent, where the daemon answers `disabled`, or where it answers
`queue_full` or `project_mismatch` with an empty `accepted`; behind a `project_mismatch` a part can be queued all the
same where the cause of the refusal ends within the request.
The words are lost where none of their requests added anything. Where no
answer comes for a request that may have been sent, on `store_failed`, where a refusal names a fragment in `accepted`,
or where the daemon accepted an earlier request, the daemon can hold all or part of the words.

An agent writes the prompts of a subagent's session, and OpenCode stores them
under the role `user`. So the OpenCode plugin offers the messages of a session only
once OpenCode has named it as the user's own: by a session record that holds this
session's `id` and no `parentID`, and that is whole, with `projectID`, `directory`,
`title`, `time.created` and `time.updated`. The record is the answer to the plugin's
read of the session, or the `info` of `session.created` or of `session.updated`,
which OpenCode sends behind every prompt and command it has stored. A `parentID`
that is a nonempty string names a subagent's session, which offers nothing, for good.
Any other record names nothing, and an event that names one session and carries
the record of another names neither. Neither does the answer to a read that a deletion of
the session overtook, nor an event behind a deletion the plugin still remembers, one
of the last 1,000.

A prompt or a typed answer of a session that is not named waits in the plugin for the
name, ten seconds at most, and each offer of a session waits behind the one before it.
Once the session is named as the user's own, what waits is offered in the order it was
typed; once a parent is named, it is dropped. A prompt that has waited its time stays
in OpenCode's store alone. A checkpoint, at the end of a turn or at a compaction,
waits for the name as long, and then for the offers of its session that still run; no
offer waits for a checkpoint. It offers nothing without a name. The first one of the
named session offers what the store holds, in order, under its own ids, as far as it
is at most 48 hours old when the checkpoint reads it. A checkpoint stops ahead of a
message that still waits in the plugin, whose own offer follows. A prompt that stayed
in the store alone, also by a restart, can so be offered behind a later one, and so
can a prompt or a typed answer that the daemon did not take at once. A message that is
older than the session's own `time.created` is not offered from the store: a fork
holds such copies, and a copy of an agent's prompt bears no mark. A clock that is set
back after the session was created dates an answer so too, and a prompt that was
refused at its submit. The line of a subtask command, above, asks for no name, since
an agent submits no command; it waits only for what was typed ahead of it.

`accepted` with `jobs` acknowledges source text that is queued, redacted and durable, or was before, not
a saved memory. `jobs` can also name the job of a message that was never queued: one that a request refused for the principal of its conversation (below). An exact replay that reaches a queue retaining the refusal record is accepted there without queueing text. Exact replay is idempotent, also for a source that a build of scanner version 11 queued and redacted less of, and for one that a later build queued whose rules redact the same of it as this build's: the answer then names that build's job, whose text stays as it was queued. Any other source of an earlier build, such as one that names a passphrase which that build left in it, can be queued for extraction once more behind the update. `disabled` writes nothing. Where the deletion passes over every message of a `memory.capture` request (below), the answer is `accepted` with an empty `jobs`: no message is stored or is to be offered again, also when the request reached the daemon before the deletion ended but waited behind it. Where some of a request's messages are passed over and others are not, `jobs` names the jobs of the others alone and does not say which were passed over, or why; a caller goes by `state`. If `memory.capture` cannot read the deletion mark, it answers `store_failed` with an empty `accepted` without queueing any message of that hand-in. A fragment held pending classification or skipped as transient adds no entry to `jobs`; `accepted` with no jobs in this case does not mean that the session was deleted. A deletion takes every pending source and retained identity of the session, whichever project, harness or principal queued it, if it carries proof of the session on the route's project into the memory store's delete (Section 7.2) and that delete finds a transform lineage row for the session on any root. Otherwise it takes only those of the route's project queued under the route's principal or none, whichever harness queued them. Of the capture rows a deletion takes, `deleted_rows` counts only those of the route's own project and principal and those of that project that name nobody, even where the deletion takes every queue. An `ok` does not say whether the deletion took every queue of the session. A deletion is for the route's project and each project whose pending sources it abandons or deletes; when it selects from every queue by the rule above, it is also for each project on which it finds stored transform lineage of the session. Unless the secret scan reads the session's id as a secret, the daemon keeps a mark of its deletion for each project the deletion is for: one under no principal and, if the route named a principal, one under that principal too. Each mark holds the session's id and the latest time there, by the host's clock, at which the memory store's delete of the session began, across a restart and until a prune (below) deletes it at least 30 days behind that time. A message whose `created_at_ms` is at or before the latest time marked for its session in the project of its route, under the principal that route names or under none if it names none, is passed over: the answer names no job for it, and once the request is accepted it is not to be offered again. A message with a later time, or one with a time and no matching mark, is not kept out by the deletion. For a message with no `created_at_ms` the daemon goes by the project alone, whichever principal its route names or none: while it remembers the session's id, it passes the message over in any project remembered for that id, or in every project if its deletions together named more than four while the id was remembered. The daemon forgets these ids when it stops and keeps only the 4,096 sessions most recently deleted in the data root, counting a session deleted again as the newest. The store writes the marks in its delete of the session, the daemon adds the id to the ids it remembers once that delete has committed, and `ok` waits for the truncation of the memory store's write-ahead log. A deletion that fails before or in the memory store's delete of the session changes neither the marks nor the ids the daemon remembers, but pending sources that the deletion has already abandoned stay abandoned. With a Kernel, the daemon abandons in the memory store the pending sources that the deletion takes, clearing their text and any frozen plan, in one write ahead of its first change in the Kernel, with this exception: where the route names a principal and the proof carried into the deletion did not establish an accepted transform of the session on the route's root of a route that named this principal, this write abandons only the session's pending sources of the route's own project and principal and those of that project that named none. If the deletion stops before that write commits, it has abandoned none of those sources. Once that write commits, the sources it abandoned are not handed out again and their queue rows cannot publish a memory, even if the Kernel changes nothing, the deletion ends partway or the deletion is then refused (Section 7.2). The other pending sources that the deletion takes go in the memory store's delete of the session itself; until that delete commits they can still be handed out, and if it is refused or does not commit they can still publish a memory. Without a Kernel, the pending sources that the deletion takes go in the memory store's delete of the session itself. Where there is a Kernel, a failure in that delete comes after the session's sources there have been retired. A deletion that fails behind that delete has retired those sources, written the marks and added the id: the messages of the session are passed over, or are not, as behind a deletion that answered `ok`. `store_write_failed` answers a write that was to abandon the pending sources and failed, a delete that failed and also a truncation that failed, as behind another connection's open read of the store's file, and `store_unavailable` answers a store that is not open, a lineage check that could not settle, or a deletion whose work did not report back, so neither answer says whether the id was added; of the handler's errors these two alone can stand behind the delete, and a call that was cancelled or that ends with no answer says nothing of the id either. A caller that holds `store_write_failed` or `store_unavailable` cannot tell whether this deletion now keeps a message out of capture; a later `session.delete` that reaches the truncation tries it again, and one that answers `ok` has written the marks and added the id for its own deletion. `memory.capture` asks for these marks and ids, and so does what a transform stores of a session for capture; what else a transform stores of it does not.
`queue_full`, `project_mismatch`, and `store_failed` include `accepted`, the job ids acknowledged before the first
refusal or failure; on `store_failed` an empty `accepted` does not prove that nothing was queued.
A conversation previously captured under a
different project, where the store holds transform lineage of the session on that other project or holds no transform lineage row for the session, or captured under this project and another principal or none, cannot be captured here while any of its capture
identities is retained: pending sources until they finish or expire, completed ones for at least 30 days after their
first enqueue, abandoned ones for at least 30 days after their abandonment, by the host's clock and until a prune deletes them (below) or a deletion of their session takes them. Where a request refuses a message because its conversation was captured under this project and another principal, or none, an exact replay of the refused source queues no text in this project, under any name or none, while the project keeps the record of that refusal. For each source that it refuses at enqueue, not the first alone, the request leaves a record, which holds the source's identity and none of its text, in every other queue of this project that holds a capture identity of the conversation and does not already hold that source's job id. A fragment still held pending classification and a refusal for another project's rows alone leave no record. The record is one of the conversation's capture identities: it keeps the conversation with that queue for at least 30 days after the refusal and until a prune deletes it, or until a deletion of the session that takes that queue's sources takes it. A replay or a further refusal of the same source while the record stands does not lengthen that. Unacknowledged input
must remain available for retry, but for the OpenCode plugin's offer for a subtask command under an id of its own making (above). In a checkpoint of several requests the plugins do not mark a mismatched batch as acknowledged; they send the later batches and report the mismatch at the end unless a stop, `disabled` or another failure intervenes. A Pi fork whose parent's session file cannot be read as the fork starts is another exception: a message that the user typed in the fork before that start, and that is not acknowledged, is not offered again until a start at which the file can be read, while its entry, or another entry of before that start that stands behind it on the current branch, bears no later time than the fork's own header; a time that is no date, of an entry or of the header, counts as not later. Limits are 1,024 pending sources per project, counted apart for each principal and for the routes that name none,
and 8,192 overall. The overall limit is shared by every project of the data root, so the routes of one project that name eight principals can fill it for all. A pending source that holds no frozen plan can expire once more than seven days have passed since its first enqueue, by an enqueue of its own queue (below) or by the host's maintenance pass, and once more than 30 days have passed, by an enqueue of any other queue as well: its text is released, and it stays as an abandoned source with the error `source_expired`. The seven days hold where a route of that queue has asked for work with a `memory.capture.next` an hour or longer before the enqueue or the pass runs, by the host's clock, since the host was started, with no 24 hours between two such calls or since the last one. A call counts here once it reads the queue: one that is answered ahead of that, as with `disabled` by its first look at the user's file or with `pending` while another call holds the lease of that queue, does not. Until then the 30 days hold for its own enqueues and for the pass too, so what has waited for less than 30 days while the user worked elsewhere is asked for before it can expire. An enqueue holds every other queue to the 30 days, also one that was asked for work for an hour; the pass holds each to its own age. This is a prune. An enqueue runs it before it counts the pending sources against these limits, and the maintenance pass runs it with no enqueue; the two together run it at most once an hour, for up to 256 sources, oldest first. A maintenance pass begins 30 seconds behind the end of the one before it, or sooner. Both read the clock of the host and share one kept reading: an enqueue or a pass keeps its reading, and runs the prune, when it is the first of either after the store opens or when that clock stands an hour or more from the last kept reading, ahead or behind; such a prune may expire nothing. So a prune expires nothing when it is the first after the store opens, whichever runs it, nor when that clock stands behind the last kept reading or more than two hours ahead of it; the next prune, an hour later, can; while that clock stands less than an hour behind that reading, the reading stays and the hour counts from it. While a `memory.capture.next` is about to hand work out, a prune that could expire sources is left to a later enqueue or pass, and no reading is kept. A source that was queued before the clock moved ages by that move too, and so does a retained identity. A source can expire while its extraction is out: the answer then stores nothing for it and settles the rest of its batch. A message offered again in the queue that retains its identity is named in `jobs` and stores nothing, also when its text was dropped; but `jobs` does not name a message that a deletion of its session keeps out of capture (above), also where that deletion left the identity, nor one that the look at the user's file passes over (below). A prune that can expire sources (above) also deletes each identity whose 30 days had already passed at the last kept reading before it, after which the message can be queued anew, but not where a deletion of its session keeps the message out of capture (above); a prune that can expire nothing deletes none. These replay rules apply only to messages that reach the queue: on `accepted` a message passed over for its time counts as taken without an id in `jobs`, even if the queue retains its identity. A restore abandons each waiting source of its project, with a frozen plan or without, that was first queued at or after the `at_ms` of the archive it ends (Section 7.20), as a delete of the project abandons a waiting source (Section 7.17). The restore does not abandon a source first queued before the archive's `at_ms`; it can be handed out behind the restore even though a new offer of its message would be passed over.

A connected harness requests work with the common envelope and
`method: "memory.capture.next"`; optional `model` is the session's native model, validated as a provider/model
identifier. Optional `provider_timeouts_ms` has the shape and the bounds of the member of a transform request (Section 7.10.3): what the consumer's harness gives a whole request to each of the four providers. `opencode-aisdk` reads it as it makes the call's body ready for the send, behind the opening of the route, and leaves it out as it leaves out the member of a transform request: where none of the four has a limit, and for a session that OpenCode names in another folder than its instance's. A judging that the call starts (below) goes by it, and it bounds nothing else. A value that is no object, as `null`, or a member of the four that is no integer from 1 to 2^53 - 1, is refused with `invalid_params`: such a call issues no lease and starts no judging. A `work` item names a model of the configured history-summarizer model chain, or, for a statement
reading or a change reading, `memory.statement_reading.model` when it is set. While the chain is empty the host
issues no lease, and a call that finds a source waiting answers `pending`.
Section 8.2 gives the exceptions of an observational route, here and in the rest of this section: its work is made from the queued sources of its own session alone, waits for no chain and names no `model`, its submit carries none, and its drained queue starts no judging.
Pi omits `model` when the session's model is a Pi virtual model. The host reserves
at most one batch per queue (below), with at most 16 reservations
overall, and then attempts already-frozen commits, which need no model.
Each call reads two windows of the queue's ripe sources in the order in which they were first queued, whatever the host's clock read at each enqueue: at
most 32 frozen plans awaiting a commit, within 1 MiB of retained text and plan
bytes, and at most 32 sources awaiting extraction, within 64 KiB of source
text. The windows are independent, so frozen plans take no place in the
extraction window. Where every source of the extraction window has had three holds
behind extractions with no answer (below), the call lists the ripe sources behind it.
The first of them that have had fewer, by the same bounds, are the extraction window
then, and where there are none it stays as it was. The frozen
commits of one call share a 10 s budget; a plan
the budget does not reach stays queued for the next call. A source in the
extraction window is issued when the call holds the reservation, a history-summarizer model chain is
configured, the batch fits the prompt ceiling, and the source is at the failure stage of the
window's first source; when that stage is one or two, the first source alone is issued. The window's first source is the first queued of those that have had fewer than three counted holds behind extractions with no answer (below). Where each has had three, it is the one whose last dispatch is longest ago, and of several dispatched together the first queued; one whose last dispatch is dated ahead of the host's clock goes before them. A source that has had three is read and extracted only where each source of the window has.

A `work` response contains:

- `lease`: 32 lowercase hexadecimal characters identifying this attempt.
- `model`: selected provider/model identifier.
- `system` and `prompt`: host-authored instructions and bounded, redacted
  source/reference data: the extraction of a batch, or the statement reading
  or the change reading of one user message (below). Prompt text is at most
  245,760 bytes.
- `max_output_tokens`: 8192 for an extraction, 4096 for a statement reading,
  2048 for a change reading; `max_output_bytes: 131072`; and
  `max_duration_ms: 90000`.

The lease lasts 180 seconds from the `work` response and belongs to the
claiming route's project, harness, session, and, where it names one, principal. A ready lease can expire and
be replaced. One whose claiming route is gone is replaced by the next claim of its
queue (below) that gets work, with no wait for the 180 seconds. A claim that
gets none leaves it as it was, and its answer is taken until it is replaced. An
answer that arrives while such a claim looks for work waits for the end of that
claim. Preparing or submitting work remains reserved until its store
work finishes, even when the request itself is cancelled first.
A stale reply cannot remove or publish against a successor reservation.
Leases are process-local; source jobs and frozen plans are durable. Capture
queues and leases key on the same canonical project identity the kernel scope
uses, so a symlinked spelling of one root is the same project and two roots
that differ only in raw path bytes stay distinct.

Within a project and harness there is one queue, with its lease, for each principal that a route names (Section 7.2),
and one for the routes that name none. A source stands in the queue of the route that queued it, and only a route of
that queue leases, extracts or publishes it. Where no route of a queue opens any more, a source without a frozen plan
can expire as above, and one with a frozen plan stays until such a route opens, a deletion of its session takes it (above), a drop with `all` takes it (below), an `erase_project` of its project abandons it (Section 7.17), or a restore of its project abandons it because it was first queued at or after the archive's `at_ms` (Section 7.20). A source that an
earlier build queued stands in the queue of the routes that name none, whatever its route named.

A model dispatch is recorded
only when work is issued; a `next` request cancelled during preparation
records none, except that a source whose prompt exceeds the ceiling even alone
is failed as soon as it is discovered, whatever becomes of the request. A
frozen plan whose commit the Kernel refuses also records one dispatch per
refused publication, including in a `next` request that is later cancelled; a
publication the labeled commit recovers records none.

With `memory.statement_reading.enabled` (user-only, default false; a
project-tier value is ignored with a warning), a user source that reaches
capture under its own message id is read before it is extracted. The
statement reading is one `work` item for that one source: `system` holds the
fixed reading instructions and `prompt` is `{"message": <the source's redacted
text>}`. `model` is `memory.statement_reading.model` (user-only, a literal
`provider/model` under the bounds of every model a work item names) or,
absent, the model that an extraction issued in place of the reading would
name. A source whose reading prompt would pass the prompt ceiling is
extracted with no reading.

With `memory.statement_reading.changes` (user-only, default false) on a
route whose `memory.statement_reading.enabled` is on, a source
whose reading is settled is then read beside the statements the project
delivers: the change reading is one `work` item for that one source, with
the model of a statement reading, fixed change-reading instructions as
`system`, and a `prompt` of
`{"delivered":[{"id":"s1","text":...}],"message":...}`, where `delivered`
holds the capture candidates of the message that are served on `auto_inject`,
replaceable, and no work in progress, at most 48 within 12 KiB of shown text.
Each is shown as the block shows it without its attribution label: its
`lead`, ` […] `, and its quotation when its rationale holds a `lead`, its
quotation otherwise. No change reading is issued for a message with no such
delivered statement, and none for one whose prompt would pass the prompt
ceiling; either settles the source's change reading with no change for as
long as the daemon holds the source's reading. The answer is a JSON object
`{"changes":[{"quote":"...","changes":"s1","how":"replaces","speaker":"user","sure":true}]}`,
with whitespace around it ignored, alone or inside the fence a statement
reading's answer may stand in (below); any other document settles the
change reading with no change. An entry is kept when it is an object whose `quote` is a
string that, without edge whitespace, lies in text the user wrote into the
message, under the conditions of the statement rule (below), within 2,048
bytes, whose `speaker` is the string `user` or `other`, whose
`how` is the string `replaces` or `narrows`, and whose `changes` is the id of
a `delivered` entry exactly as the prompt wrote it; any other entry is
dropped alone. A quotation the answer repeats is kept once, with its first
entry's `changes`, `how`, and `sure`, and its `speaker` is `user` only when
each of its entries names the user, wherever the answer puts them. The
first 16 distinct quotations of the answer are kept, and the daemon reads
them in message order as it reads a reading's statements. `sure` holds when
it is the boolean `true`.

A statement reading's answer is a JSON object `{"statements":[...]}` with whitespace around it
ignored, alone or between a first line that is three backticks or
`` ```json `` and ends with a line feed, and a closing three backticks; any other document settles the
reading with no statement. Each entry is read by itself. An entry is kept
when it is an object whose `quote` is a string that, without edge whitespace,
is nonempty and a verbatim substring of the message within 2,048 bytes, whose
`holds` is the string `lasting` or `unsettled`, and whose `speaker` is the
string `user` or `other`; any other entry is dropped alone. `category` is one
of the five categories and reads as `PROJECT_RULES` when absent or unknown.
`lead` is optional: it is kept when it is a string that, without edge
whitespace, is a verbatim substring of the message other than the quotation
and fits 2,048 bytes together with it, and any other `lead` is dropped while
its entry is kept. A quotation the answer repeats is kept once, with its
first entry's `holds`, `category`, and `lead`, and its `speaker` is `user`
only when each of its entries names the user, wherever the answer puts them.
The first 16 distinct quotations of the answer are kept, and the daemon reads them
in the order of their first occurrence in the message, a longer quotation
before a shorter one that starts at the same place.

A reading or a change reading is issued only for a source that is queued and
awaits extraction when its work is handed out, and it counts as issued at
that moment; what this paragraph says of a reading holds for a change
reading, whose answer names changes; a
`next` request cancelled before then hands out nothing and counts nothing.
It records no dispatch and leaves the source's attempt count and backoff
unchanged. While the daemon holds the source's reading (below) it is issued
at most twice. A submitted answer settles the reading and is answered
`processed`, as is a `model_failed` or `output_limit` error, which settles
it with no statement. The next work is the reading of another unread user
source among the sources at the failure stage of the window's first source
(that source alone at one or two) or, once each is read, the change
reading of a source among them that awaits one, and, once each is settled,
an extraction of as many of them as its prompt holds, so a
harness drain goes on to the next `next` after `processed` whether it
submitted an answer or an error; the drain's bound of 160 work items per
invocation counts readings and extraction batches alike, and holds the
statement readings and change readings of a full window, each issued at
most twice, and its extraction. A `cancelled` or
`provider_unavailable` error is answered `pending` and leaves the reading to
be issued again within that count. The answer is recorded when its source
still awaits extraction at the submit; an answer for a source that has left
the queue or holds a frozen plan is dropped and still answered `processed`,
and a store that cannot be read then answers `store_failed`. A reading is
keyed by its capture job, whose id covers the source's text, so a held answer
belongs to that text.

The answers are held in process memory by capture job until the source
completes, so a plan the Kernel releases back to extraction is extracted with
the same reading, and a pending source is read again after a restart. The
daemon holds readings for at most 8,192 sources and 4 MiB of charged bytes:
for each statement and each change its category, its text counted once as
content and once as quotation, its `lead`, the ids it names, and a fixed
part. At the source bound a further
source is extracted with no reading, and an answer that would pass the byte
bound is held as naming no statement. From the source bound or half of the
byte bound on, each `next` of a route with the statement reading enabled
releases the readings of its queue's sources that are no longer queued:
completed, abandoned, or deleted. Once the memory-store delete commits, the
daemon releases the session's held readings in the projects that deletion was
for. Held readings apply
to an extraction only while the statement reading is enabled for the route
that extracts.

The statements a reading attributes to the user join the memories of their
source by the three rules below. One that joins as a memory of its own is
stored `User stated: <quotation>` in the category the reading names, with
`lifetime` from `holds`, its `lead`, and the judgement that its quotation
stands alone (the statement rule, below). The extractor's proposals are
joined into sentence runs, widened, collapsed, and linked before the read
statements join, and take their failure lines as with the reading off. A
reading reaches an extractor's memory in three ways, each stated in this
section: the words it gives another source, and the statements dropped for
sharing words with them, are speaker evidence when the proposals' speakers
are settled and their cut quotations widened; the second join rule gives a
memory the judgement; and with the change reading on, a change is settled
among the source's memories, so its links take part in the settlement of
links within the source and the batch (below), and a change of the same
category and quotation freezes with a proposal as one memory, which then
stores its quotation alone and takes no failure line. The words a reading
attributes to `other` are speaker evidence: they stand among the extractor's
proposals while speakers are settled and sentence runs are joined, so a
proposal that quotes any of them is no statement of the user, and while the
source's cut quotations are widened to their sentences (below), so no
quotation widens to a sentence that holds any of them. A read statement or a
change dropped for sharing words with such a quotation is evidence the same
way: the speakers of the source's proposals are settled again with it,
before sentence runs are joined, until a round drops no statement. They
are stored nowhere. A statement of the user joins unless one of two rules
holds, each applied to every statement in the order above, so the order of
the answer decides nothing among the quotations the daemon keeps. A
statement that quotes words a quotation attributed to another speaker or to
none holds, the extractor's or the reading's, joins nothing. A statement
adds nothing when a longer statement of the same reading that meets the
statement rule holds its words at every place the message has them. The statements that join share the batch's allowance of 64
proposals with the extractor's answer, in message order and within a
message in the order above; the rest are dropped. The statements that join wait until every link and class of the extractor's memories
of the source is final: those memories are widened to whole sentences, joined into
runs, collapsed, settled within the source and the batch, and given their failure lines
and, at the failure stage of two, their copies among the reference memories and
the withheld rows (all below), but at that stage the daemon judges a repeat
with the standing, `lead` and class that a matching read statement would give it. Then a read statement adds nothing if a memory of the source kept
under the rule for a later statement (below) holds its words at every place the message has them. For the remaining
statements, in the order above and subject to the change reading below, the first of three rules that applies decides.
First, the statement adds nothing when a memory of the source delivers its words:
the memory is eligible for approval as the user's statement (the statement
rule and the lifetime class, below), it holds the words at every place the
message has them, overlapping places included, read as it is stored with
edge whitespace and one end mark that closes the statement aside (the end
marks are `.`, `!`, `。`, `｡`, and `！`, and no question mark), and
either publication writes it (it names no `duplicate_of`, or names a row
that is no approved statement) or the row it names under `duplicate_of`
holds its text word for word, under the statement's `lead` when the
statement has one. Words that also stand outside that memory's
quotation, such as a list item that repeats words of a sentence elsewhere,
are held by none of its places. Second, when a memory of the source has the
statement's category and quotation, that memory takes the judgement, the
`lead`, the joined speaker, and the class that holds longer (below), and
stores the quotation alone, when it names no `replaces`, `also_replaces`,
`contests`, or `duplicate_of`, so one quotation is stored once per category;
a memory that names any of them is stored as the extractor linked it, and
the statement adds nothing. Third, the statement freezes as a memory of its
own while the source holds fewer than 64 and no memory of its category
stores its text. The second and third rules pass over a memory that
publication never writes: one that names a `duplicate_of` and is no
statement of the user. A memory that took the judgement, and a statement
that froze as a memory of its own, names under `duplicate_of` the served
row of its delivery class that holds its text word for word (below), looked
for among the reference memories and then among the withheld rows. When
that row is one a memory of the same source, or the frozen plan of an
earlier source of the batch, replaces or retires, or one that the plan of a later message, committed in the pass ahead of this source, moved or contests (below), the
statement adds nothing and no memory takes its judgement: its words repeat a
row the batch supersedes, as a proposal that only duplicates a
replaced row does (below). A row an earlier plan only contests or names
under `duplicate_of` stays a copy a later statement may name, and
publication judges that link as it judges an extractor's. The same place rule decides which
statements of one reading join (above). A read statement names no memory,
so a correction the extractor quotes outside the sentence rule is released
as on main. Failure lines (below) attach among the extractor's memories as
they do with the reading off, and a statement that freezes as a memory of
its own takes none. An extraction memory is a
JSON object; a source with a memory of another shape is refused as one
whose output does not match the schema.

A change of the user is a statement of its own, in the category of the
delivered statement it names, with the judgement that its quotation stands
alone. A change the change reading is sure of with `how` `replaces` is a
`lasting` statement that names the delivered statement under `replaces`,
the first such change in message order for each delivered statement; any
other change is a `request` statement that names it under `contests`. Words
a change reading attributes to `other` name no memory and are speaker
evidence, as a statement reading's are. The changes are held beside the read
statements and stand among them, in message order, when the source is
extracted on a route whose `memory.statement_reading.changes` is on; a route
with it off applies the read statements alone. A change applies when the
extraction carries the statement it names among its reference memories, as
a replaceable statement served on `auto_inject` that is no work in progress;
a change that names any other memory is left out whole, its link and its
words, so those words are what the statement reading and the extractor make
of them. When a held change of one source of an extraction replaces a delivered
statement, and its words are the user's statement (below), every change an
earlier source of that extraction makes to the
statement, a replacement or a narrowing, is left out the same way: a
statement has one successor, the latest. The choice reads the held changes,
before any link is checked. A statement over words a quotation attributed to another speaker
or to none holds joins nothing, and is speaker evidence in its turn for the
statements that share words with it. A replacement or contest that a change
reading named meets the conditions the extractor's links meet (below); a
change whose replacement is released is stored under the class `request`,
since its words were a lasting statement only as that replacement. A change that still names a memory, or is kept under
the rule for a later statement (below), is settled among the extractor's memories of its source; a change with no
remaining link otherwise joins as a read statement does (above).
Before the three join rules (above), a read statement whose quotation a
change that still names a memory stores adds nothing. Unless another memory
of the source delivers those words under the first rule, the change takes
the statement's `lead`, and its class when the change only contests and the
statement's holds longer, so the words both readings named are one memory,
delivered with the link they carry, whatever category each reading gave
them. With the change reading on, when a change and a proposal of the extractor freeze as one memory of the same
category and quotation (below), that memory keeps the change's judgement and the links that survive settlement.
A change that replaces a memory is the user's statement, so a
read statement whose words it holds adds nothing under the first rule. A
change stores the words the reading quoted: it takes no failure line, and
frames or holds none for the placing of failure lines unless a proposal of
the extractor stores the same text in the same category. Among the
statements of one message, the holding rule passes over changes in both
directions before the join: a change holds no read statement, and no longer
statement or change holds a change, so a read statement inside a change's
words joins by the rules above and a change's link is judged on its own
words.

Other `next` states are `ready`, `pending`, `stale`, `disabled`,
`store_failed`, and `unavailable`. `ready` means the project has no pending
source from routes that name the same principal, or from routes that name none
where the calling route names none, that this session can get, and no checkpoint of theirs
admitted by a transform still waiting to reach the store. A session gets none of the other harness. Where it
gets, of what waited when the daemon was started, its own sources alone
(`absent_on_host`, Section 7.2), it gets none of these of other sessions either.
`pending` beside `ready` counts what is left to the others. It does not count
saved memories. Retry backoff, exhausted failures,
another claimant, missing model selection, or unavailable preparation can
produce `pending`. If preparation of queued work stops because the Kernel store
is still opening, the call releases its reservation on the queue and waits up to
three seconds for the open to finish, skipping the wait if 16 other calls are
already waiting for it. If the store is then open, the same call tries once more
to claim work; otherwise it returns its first result, normally `pending`. A lease
that expired or was replaced while its work was being prepared produces `stale`.
Clients treat `pending` and `stale` as work left for a later drain, not as
failures; a bound in a `work` response above the documented ceiling is refused by
releasing the lease with `cancelled`.

A `ready` reply, and a `pending` one that read the queue, hold the counts
`pending`, `failed`, and `completed` of `memory.capture.status` (below). Where the
history-summarizer model chain is empty, such a reply also holds
`oldest_unread_at_ms`: when the oldest source of the route's queue that
can expire (`memory.capture`, above) was first queued. It is absent where no
such source waits in that queue. A plugin tells the user once in a process
when that was four days ago or longer.

`ready` and `pending` can carry `rejected_repeats`, an array of memory ids: the user of the calling session stated again,
in a message of that session, a rule they had rejected or quarantined, and the commit stored the repeat `rejected`
(below). Each id is that memory's and not the repeat's.
Beside it the answer can carry `rejected_repeat_starts`, an object that gives, for an id of that array, a string: how a sentence that was kept out as its repeat starts, at most 80 characters of that sentence as the Kernel stored it after redaction. The sentence is of a message of the calling session, so the string holds words that the session sent, with a placeholder where redaction wrote one; it is not taken from the rejected memory, whose rule it states again. An id without an entry has none, and a client then shows the id alone. A client writes no start to a log, also where it writes the rest of the answer to one (below).
It does not matter which session's drain did the work, nor
whether the commit came with a submission or with a later `next`. The daemon holds the ids in memory, by project, harness
and session, at most 64 in all, and drops the oldest past that; one that waits already for the session is held once. The
answer that carries them ends their wait, but for a call that is `unattended` (below): one that does not arrive is not
repeated, and a rule stated once more after it is named once more. A replayed receipt adds none, and a restart of the
daemon drops what waits, as does a deletion of the session for the projects that it was for (Section 7.9). A client
shows them to the user in the session it asked for and
in no other, with the way back: `mark_stale` on the id, which the Kernel accepts while the approval of that memory's
statement record is valid, and then the rule stated again. A client that does not know the member passes over it.

`ready` and `pending` can also carry `replaced` and `not_replaced`, each an array of memory ids: a statement of the calling session's user, in a message of that session, replaced each memory of `replaced`, which capture's commit superseded or retired, and a correction in such a message named each memory of `not_replaced` under `replaces` or `also_replaces` and did not replace it. Each id is the named memory's and not the new statement's, and work in progress, live or not, that a statement ends, supersedes, or retires is in neither member. A memory other than work in progress that a correction named without replacing it, and that a later statement of the same session replaced before the answer, stands in `replaced` alone. The daemon holds, answers and drops the ids of each member as it does those of `rejected_repeats`, at most 64 of each, and a member is absent where it would be empty. For `not_replaced`, the daemon checks the named memory before delivery. Where that memory was superseded, the daemon follows its successors, at most 16, to the live one, and drops the waiting notice if it reaches none that the Kernel serves as approved on explicit search. A memory that a correction replaced is not told under the id of the new statement. When capture, a session review or a memory review writes the same approved memory again to record a contest, or capture does so to settle one, a `not_replaced` notice names the id under which it now stands, not the id of the contesting statement. If a waiting `not_replaced` id has not been checked for delivery, as when another drain has the queue or the Kernel does not answer the check, it stays out of the reply and waits in memory for a later check for that session; `replaced` needs no such check. An absent member says only that this reply names no id under it, not that nothing was replaced or that no rule was left standing. A client shows them to the user in the session it asked for and in no other, and one that does not know a member passes over it.

A `next` call that finds the queue drained, the `ready` reply with `pending`
0, also starts the judging of the unjudged lasting memories that the route reads (the
`block-order` records, section on the `<project-memory>` block, below) on the
host's own model execution, as a background run of the daemon. The run
belongs to the daemon: the call at work goes on after the calling harness
exits, and daemon shutdown ends it. The run begins no further call while no
route of the project is open, an observational route (Section 8.2) not
counted; the memories that it has not asked about wait for the run of a later
drain. It
connects for the project root and harness of the calling route and names the
first entry of the configured model chain; a call on a route with an empty
chain starts none. The judgements decide only which lasting memories a block
leaves out, so the run asks only where the project's lasting memories, as a block
that lists a file prints and charges them, with a date on each statement of the
user, take more than three quarters of the room of one of its
blocks: `memory.injection_budget_tokens` as the calling session was bound with it, and
as each other open session of the project with memory on was, a subagent's among
them. The rooms are those of the sessions that are open as the queue runs empty: a
session that opens later with a smaller room can leave memories out by their age
until the next drain. Each model call asks about up to 40 of the
lasting memories a `<project-memory>` block serves, under an id of the form
capture and the memory tool give (`mem_` and 32 lowercase hexadecimal
digits): those whose judgement id the registry holds no row for and, in a
batch's call, that the daemon's set of asked memories does not hold, newest
first. A lasting memory
under an id of another form, such as an attestation of the verifier or a row
a caller stored under an id of its own, is asked about by no call and keeps
the place of an unjudged memory. The candidates come from the route's plain delivery
read of the project, with no session's memories left out: its newest
memories other than work in progress, of every category, under the read's
bounds of 8,192 rows and its payload bytes, beside which work in progress
has an allowance of its own and enters no prompt, in a walk that stops after
eight payload pages. The bounds apply first and the judging's own
conditions after them, so later drains work through that window, and no
call asks about a memory while it lies past it. They are read after
the producer's connection stands, so a memory withdrawn while the call waits
for its connection is in no prompt; the session's route opens and the
request is sent after that read, and a memory withdrawn after the read can
still be in the prompt.
The prompt is numbered lines `<n>. <statement>`, a statement being
the memory's text as the Kernel stored it after redaction, with each run of
control characters, U+2028, and U+2029 inside it shown as one space, the runs
at its ends dropped, and the result cut to 600 characters. A call requests
4,096 output tokens and waits 90 seconds from its connect to its reply, or the limit of its model's provider where the `next` call that started the run brought a smaller one (`provider_timeouts_ms`, above). A
call is one request to the host's model execution. When the answer to that
request is lost, the producer may send it once more after a reconnect to the
same host; the host answers a resend with the first run while it holds the
session and may admit a second run once it does not. The host's adapter may
send a run to the provider again after a refusal. Each call runs in an
execution session of its own. After the call the daemon's producer asks the
host to delete that session and closes its connection, inside one request
budget, and the run keeps its place among the running runs until that
attempt ends. The attempt counts as a deletion when it ends inside the
budget with no failure, or with the close as its only failure. After any
other end of it the run records what the call's reply judged and starts no
further batch. A run's place is freed when the run ends, which says the
daemon waits on the run no longer: the host may still hold an execution of
the call. A call
that ends because the daemon's token is cancelled while it waits asks for no
deletion, and in a shutdown of the host its model execution ends the runs
and their sessions in its own drain. A reply line names a judgement when,
apart from white space at its ends, it is a statement's number, a separator,
and `standing` or `episode`; the separator is one of `.`, `:`, or `)`
directly after the number, with or without white space after it, or white
space alone. A number the prompt did not hold names
none, a number the reply gives both words names none, and every other line
is passed over; the other lines of the reply still count. The judgements of
one reply are one Kernel commit, which waits up to five seconds for the
Kernel's writer. A run continues with the next batch while its last call
recorded a judgement, the attempt to delete its session counted as a
deletion, a route of the project is open, and unjudged memories remain,
for four batches at most; a failed, timed-out, or cut-off call and a reply
that names no judgement record nothing and end it, with one exception. A
call whose model run started and that the provider then ended or rejected
for what the request holds is a refused call. The run's failure carries the
model's scope, and the host classes it as `context_overflow`, or as
`permanent` with the message of a Pi run whose provider completed the
response under a stop such as a content filter, of an OpenCode run that the
provider's content filter ended, or of one whose provider answered with status
400, 413, or 422. A failure under a
credential source's scope, one classed `transient` or `auth_required`, and
one the host gave no class end the run after that one call. A provider's
content filter refuses a prompt for one statement in it. When the deletion
of a refused call's session counted, the run asks about the call's memories
again, half of them in each call, and halves each part whose call is refused
in turn, for twelve parts at most. Each part's call reads its part after
its connection stands and asks about the part's memories that still serve
and hold no judgement; a part with none left makes no model call and counts
among the twelve. A
part's reply that names a judgement is one Kernel commit of its own. The
halving ends early at a part's call that fails another way, at a reply that
names no judgement, at a commit that fails, at a failed read of the
project's memories, at a part whose session's deletion did not count, and
at a project with no open route. Behind that last end the memories of the
parts that were not asked about leave the set of asked memories, as they do
behind a no of the user's file (below).
The run starts no further batch after the halving. A memory refused in a
call of its own holds no judgement and stays in the set of asked memories,
as do the memories of parts the halving did not reach.
One run per project and
two per daemon run at a time, and a call that finds either bound reached
starts none. The daemon asks about a memory in one batch while its set of
asked memories holds it, and after that only in the parts of that batch when
its run was refused; the set holds up to 8,192 and empties when a batch would
pass that bound; a memory asked about before then that holds no judgement
can be asked about again by a later call whose read still reaches it. The
run's outcome changes no reply of these methods. `ready` is an answer of a
route whose `memory.enabled`, `memory.auto_promote`, and
`memory.auto_capture` all hold, so those keys gate the judging calls, and
`memory.auto_capture` is the user's consent to them. One look of the run
at the user's own file finds both, that consent and its model, which has
to stand in the summarizer chain (below): just before each request leaves
the daemon, a part's and a repeated one too. It asks for the consent once
more before it records the judgements of a reply. A no sends or records
nothing and ends the run, which has not failed then, and the memories of
that call, and of the parts of a refused one that were not asked about
yet, leave the set of asked memories. Where the no comes ahead of a repeat,
the first request can have arrived, so the memories that it named stay. The
memories of a call leave it too where the host refuses its start for the
provider's credential or for the route's entry of
`identity.provider_addresses` (Section 13.7), or its wait ends before
the request left: no model has seen them. The memories of a call whose wait
ends behind that stay in the set, also where the wait was a limit of
`provider_timeouts_ms` and a later call brings a larger one
or none.

The harness executes without tools using its native model/auth manager.
OAuth refresh tokens and provider credentials are never capture API fields.
Pi resolves native auth, headers, and registered custom APIs in process, and answers a lease that names a Pi virtual model, or a model that neither the session's selected model nor its registry holds, with `provider_unavailable` before any model request. A registry entry that names another provider or model than the one looked up counts as not held. Pi lists OpenAI's models under `openai-codex` and `openai`; as Pi ships them each takes a ChatGPT login and `openai` a key as well, and they can be two accounts. An `openai/...` lease goes to the first of the two, in this order, that lists the model and has a credential when the lease runs, and to the first that lists it where neither has one. A login that Pi cannot read or refresh keeps the lease, which ends with `provider_unavailable`, and a refused request does not move to the other account.
OpenCode creates a private project with a tool-denied agent and an output-cap
model override, inheriting user-level providers rather than the source
repository's provider overrides. Only process-registered private projects skip
Eidnara startup, preventing recursive extraction. Caller-text config
substitution tokens are escaped. Private sessions and instances are cleaned up
before their directories are removed. A produced proposal is submitted even
when that cleanup fails; a private directory that cannot be removed keeps its
recursion guard, and the admission slot is released either way.

The harness submits either bounded `output` with matching `model`, or one
content-free `error`: `cancelled`, `provider_unavailable`, `model_failed`, or
`output_limit`. Both forms carry `lease` and the common envelope. Either form of submit can carry `usage`, what the harness says its call took: an object with exactly the four counts `input`, `output`, `cache_read` and `cache_write`, where `input` excludes the two cache counts and `output` holds the model's reasoning, under the token-count rules of Section 7.6. Section 7.6 says when the submit counts a call in the project's `extraction` row of `model_usage`. For a counted call, an absent or invalid `usage` leaves the call without a report. The daemon decides neither the answer nor the lease by `usage`.

```json
{"method":"memory.capture.submit","session_id":"session-1","lease":"0123456789abcdef0123456789abcdef","model":"provider/model","output":"{\"version\":1,\"decisions\":[{\"message_id\":\"source_1\",\"memories\":[]}]}"}
```

`processed` acknowledges processing the proposal, not successful capture of
every source. For a statement reading it acknowledges that the reading is
settled (above). On a source's last attempt, the one after two, five or
eight recorded failures (before its pause or its abandonment),
a memory whose quotation is blank, is no exact substring of the source, or
exceeds 2,048 bytes is dropped alone when the answer holds another memory
of that source that quotes it exactly within that bound, and the source's
other memories are judged as proposed, so one misquoted fact costs the
source that fact. The answer's categories and its
repeated memories are checked as the extractor wrote them, before any
memory is dropped. For a user source that reaches capture under its own
message id, an answer that holds a memory of another speaker or of none
whose nonblank words the source does not hold, edge whitespace aside, is
refused as on an earlier attempt: that memory's dissent has no place in the
source to be read at. A blank quotation is dropped alone whoever it names,
and the memories of any other source are dropped by their quotation alone. The words of a dropped memory stand among the proposals
where the source holds them, edge whitespace aside, while speakers are
settled; those whose settled speaker is another source or nobody, as
named or through a quotation they share words with, then stay speaker
evidence wherever speaker evidence is read: for the kept quotations and the
sentence runs they start, for the statements a reading named and their
leads (above), and for the widening of cut quotations, so a kept quotation
or a read statement over them is no statement of the user. An answer
whose memories for the source all have such a defect refuses the source on
the last attempt too: the source pauses after its third or sixth recorded
failure or is abandoned at its ninth. On an earlier attempt any such defect
refuses the source and the extractor is asked again. A decision for the
source with an empty `memories` array completes it as before; an answer
that leaves the source's decision out refuses it, on a last attempt as on
any other.
A malformed extraction document records a failure for every source of its
batch, and a source-local invalid proposal for its own source; a source
with a recorded failure is extracted again after its backoff, paused after
its third or sixth recorded failure, or abandoned at its ninth or when it expires; a proposal whose only defect is a link to a
reference memory keeps its fact and loses that link. Valid decisions from other sources may still
commit. A document whose decisions are exactly one for each source of its batch and, beside them, only
decisions whose `message_id` is a string that names no source of the batch, is judged on the batch's
decisions alone; those further decisions count toward the document's byte bound but toward neither its
bound of one decision for each source nor its bound of 64 proposals. Clients must request `next` again and see `ready` before reporting
completion. Other submission states include `stale`, `pending`, `disabled`,
`store_failed`, and, on an observational route (Section 8.2), `unavailable`; mismatched models and malformed envelopes are errors.
If the daemon finds that the lease stands for this caller but an earlier
submission has taken its work and is still being settled, it drops the later
submission and answers `pending` with `settling` set to `true`. It records
nothing from the later submission; the earlier one can end the lease or leave
it standing. No other answer holds `settling`.

The `pending` reply to an extraction that ended in `provider_unavailable` holds
`oldest_unread_at_ms`: when the oldest source of the route's queue without a
frozen plan was first queued. It is absent where no such source waits. Such a failure abandons no source, so what
waits expires by its age alone (`memory.capture`, above). The replies to every
other error and to a reading hold no such field. A plugin names the model of the
lease to the user, once in a process with the notice of `next` (above), when
that was four days ago or longer.

Before freezing, each memory's text begins with its exact supporting quotation,
prefixed with `User stated:` for a user source whose quotation's speaker, once
the message's speakers are settled, is the user (`speaker`, below),
`Relayed text:` for a user source whose settled speaker is another source or
absent, and `Assistant reported:` for any other; the label follows the
speaker alone, never the approval. A quotation of a user source has no
speaker, whatever a model answers, where no copy of it lies whole in text the
user wrote (below): outside every code fence, tag block and markup element, and
before the first line that holds a line break beside its own ending. A Pi row under the reserved `eidnara:` id
space is an assistant source whatever role it carries.
The model's paraphrase is not published. A cut quotation of a user source that
reaches capture under its own message id, carries `speaker` `user` (below), and lies inside one plain-prose
paragraph is first widened to the whole sentence of that paragraph that
contains it, or the sentences when the quotation itself spans more than one,
when the widened text meets the statement rule below and fits one
memory's 2,048 bytes: a quotation that leaves out a lead-in clause, a
negation, or a condition is stored as the user's whole sentence. The widened
text is approved as the user's statement, so words are added only up to a
plain sentence edge. An edge of the quotation that the statement rule accepts
as a sentence edge is kept. Otherwise the statement runs back to the
paragraph's start or the word after an exclamation or question mark, and on
to the paragraph's end or the next exclamation or question mark. A period
before whitespace may end a sentence or an abbreviation, so it is no plain
edge. Widening leaves a quotation as it is when it already meets the statement
rule; when the widened sentence does not qualify; when the words widening
would add hold a character other than a letter or digit of any script, an
ASCII space or tab, ASCII punctuation, the apostrophe `’` between two
letters, and the dashes `–` and `—`, where a `.`, `!`, or `?` counts as
ASCII punctuation only between two ASCII letters or digits, as in `v1.2`
(so a line break, a terminator or closing mark of another script, a symbol,
and a period after a letter of another script each keep the quotation as
proposed; the statement's own closing marks are not counted);
when the quotation's own first or last word, at an edge that is widened,
holds a character outside that set (so a quotation that ends in `.)`,
`.</b>`, or `.[1]` before more words, or begins with the period of the
sentence before it, is kept as proposed); when the quotation ends in a
terminator behind marks and spaces that are no letter or digit, and its
sentence goes on (a terminator is `.`, `!`, a question mark of the statement
rule's list, or one of `。`, `｡`, `．`, `！`, `।`, `॥`, `۔`, `…`, `։`, `።`,
`၊`, `။`, `។`, `‼`, `﹒`, `․`, `﹗`); when the
occurrences the search yields lie in qualifying sentences that differ; and
when it and a proposal of another category name one sentence. Japanese and
Chinese put no space between two sentences, and nothing in their form tells
whether the next one limits the one before it, so in such text the whole
paragraph is the statement: a quotation that holds one of `。`, `｡`, `！`, and
`？` or has one directly before or behind it, or beside which its paragraph
holds a Japanese or Chinese letter (kana, bopomofo, or an ideograph), is
widened to the whole paragraph, whatever characters that adds and whatever
category another proposal of the paragraph names. A quotation whose sentence,
found as above, opens with a closed inline code span is widened to the whole
paragraph too, when that sentence holds a word of its own (the statement rule,
below) and no proposal of another category names the same paragraph. Either is
stored as proposed when the paragraph does not meet the statement rule, holds a
line that is one tag element, or passes 2,048 bytes. So is either when the
paragraph holds a quoted passage, from a quotation mark to the one that closes
it, or to the paragraph's end where none does or one inside it stays open, that
no single quotation of a `user` proposal of the source holds whole: nobody has
judged whose words that passage is. Words of another source that stand in no
quotation marks are not told apart. By this rule a sentence is therefore approved with every exception its
paragraph holds, or not at all. In any other paragraph the widened
sentence does not qualify at an occurrence where one of its two edges has a
quotation mark of its paragraph before it and another at or after it. Such an
edge may lie inside a quoted literal of several sentences, and the words
around a literal can forbid what it says: for
`The banner must never read "Ready! Enable sync by default! Done."`, a
quotation of `Enable sync` is stored as proposed. The marks are compared by
position and are not paired, so an edge between two separate literals is
excluded too, and a sentence widens when every quotation mark of its
paragraph is on one side of each of its edges. The quotation marks are `"`,
`'`, `«`, `»`, `‹`, `›`, `‘`, `’`, `‚`, `‛`, `“`, `”`, `„`, `‟`, `❛`, `❜`,
`❝`, `❞`, `❮`, `❯`, `「`, `」`, `『`, `』`, `〝`, `〞`, `〟`, `＂`, `＇`, `｢`,
and `｣`; a `'` or `’` between two letters is an apostrophe. Such an
occurrence yields no sentence, and the quotation's other occurrences are
judged on their own. A proposal that names `replaces`, `also_replaces`, or `contests`, one whose replacement the parser
released as a contest, and one already kept under the rule for a later statement (below), is stored as proposed or, when
its quotation joins a run (below), with the joined text, so only a correction the extractor quoted in whole sentences,
or a change a change reading named (above), meets the statement rule and replaces a fact served on `auto_inject`, and a
contest shows the quotation the extractor judged: a clause of an assistant source, whole sentences of a user source.
A widened quotation can name the fact of its own
delivery class (below) that holds the widened text word for word, up to its
attribution label, edge whitespace, and closing end marks (in each comparison
of two stored texts the whitespace before those marks goes with them). If no
such copy exists, the original `duplicate_of` target still decides whether
the widened text can be stored beside it under the rule for another text
(below). The whole sentence can say the opposite of the clause the extractor
matched, but widening alone does not let older words stand beside a correction.
A sentence with a lead-in clause before a
colon, such as `Quick correction: use tabs in every Makefile.`, is one sentence
of the structure check and is stored whole with that clause when the extractor
names the user as its speaker. In a sentence of the same shape such as
`My teammate wrote: always rebase.` the words after the colon are the
teammate's; when the extractor names another source for it, that sentence
stays on explicit search. Quotations of one user message that
follow one another in a paragraph are joined into one quotation before any
link of the proposals is judged, when the later one is whole statements under
the statement rule below, or is but for a colon earlier in its paragraph, and starts
inside the statement before it, or is whole statements but for such a colon and starts
where that statement ends with only whitespace between, and the
joined text is whole statements under that rule and fits 2,048 bytes. A quotation that stops directly before its
sentence's closing end mark ends after that mark for this rule. Of
`Correction: two tasks are open. One is the retry counter. The other is the
dry-run flag.`, quoted one sentence per memory, the first sentence is a whole
statement and each later one follows the colon, so the three are stored as
the one statement from `Correction` through `flag.`. A later sentence the
statement rule refuses for another reason, such as one that is an inline code
span alone, is stored as proposed. A run starts at a
quotation that is a whole statement as proposed, or at one that the widening
rule above stores as its whole sentence when it is applied to the links and
categories as proposed, before any link is released, counted from that
sentence's first word; proposals that quote one stretch of the message,
whatever edge whitespace or closing mark each adds, take a place in a run
only when each of them has one, so a cut quotation that names `replaces`,
`also_replaces`, or `contests` starts no run and keeps a copy of it that
names none from starting one. Only quoted sentences are joined, proposals that
quote one span share its place in the run, a quotation of sentences the run
already holds shares the run, and one that starts inside the run and ends
past it extends the run through its last sentence, so quotations that
overlap are stored as the one statement their sentences make, in either
proposal order, in a paragraph with a colon and in one with none, while statements that follow one another without overlapping stay separate memories; a quotation with a second copy in
the message, overlapping or apart, joins nothing, a proposal that quotes a stretch where one of its copies stands, edge whitespace of the quotation included, joins nothing with it, and a source under a
hashed id is left as proposed. A joined statement supersedes one fact: a run whose
memories name two `replaces` targets is left as proposed, so each later
sentence's replacement is judged as that of a sentence after a colon
(below). Once the links of the source are judged,
the joined memories take the category of the first of them whose `replaces`
passed its checks, or else of the run's first sentence; two memories of one
source that share a category and `content` as proposed refuse the source,
before the join as after it. The joined memories then freeze as one memory
under the rule for a shared category and quotation (below). A later replacement
of it supersedes the whole joined statement, every sentence of it. The join
and collapse keep the original repeat targets for the check against a
correction, even if some proposals named none or named different targets.
A validated correction carried by the joined memory stays a correction; it is
not suppressed by another member's repeat link. A sentence
after a colon that the extractor quotes alone joins nothing; it is stored
for explicit search, unless it names no memory and a statement reading
judged the same quotation to stand alone in the same category (above), and a `replaces` it names becomes a contest of the
named statement when the request provided that statement and the contest passes the contest checks (below); the block then shows that statement with the
contesting fact's id and a bounded excerpt of the sentence beside it, under the contest rule (below). The
excerpt is text of a user message, labeled as such, and may be words the
colon introduces: keeping the contest approves the sentence as no statement.
Failure lines of the same source follow the quotation on separate lines when the quotation frames their block or holds the word that makes a line a failure line. A fence line begins with three or more backticks or three or more tildes. A fenced block opens at a fence line outside any fenced block and closes at the next line that holds only the opener's fence character, at least as many as the opener's run; a fence line between them is a line of the block. A block is a fenced block whose info string (the opener's text after its run) is empty or whose first word is a terminal-output or shell name, matched ignoring ASCII case (`text`, `txt`, `plaintext`, `console`, `terminal`, `log`, `logs`, `output`, `shell-session`, `sh`, `bash`, `shell`, `zsh`), or, outside any fence, a run of consecutive failure lines and their completing lines; a source whose last fenced block never closes is read as prose throughout, its fence lines included. Lines are matched and appended with surrounding whitespace trimmed, and a fence line or a line holding a control character other than tab is never a failure line or a completing line. Inside such a fenced block a failure line holds `panicked at` or the word `ERROR`, `FAIL`, or `FAILED` at any word, or an error header (the word `error`, `fatal`, `FATAL`, or `panic`, or a word ending in `Error` or `Exception`, followed by a `:` that does not begin `::`, or by `[`) at the line start or after a prefix whose whitespace-separated tokens each contain a digit or begin with `[`; outside a fence the line must begin with one of these. The next line in the same fenced block, or the next prose line, completes a failure line when the failure line ends with `:` or the next line begins with `-->` or `at `, unless the next line is blank or a fence line; a completing line that is a failure line itself also starts its own entry. A quotation frames a block when it ends on the last nonblank line before the block, that line ends with `:`, and no sentence ends between the quotation's end and that line's end, where a `.`, `!`, or `?` ending the quotation, or followed by whitespace, ends a sentence; the latest-ending framing quotation receives the block's entries, and when no framing quotation exists or the winning one is ineligible, the first eligible memory whose quotation holds the first character of an entry's failure word (`panicked`, the level word, or the error word) receives that entry. Quotations are located with trailing whitespace ignored, and every non-overlapping occurrence of a quotation competes to frame a block. A memory is eligible when its quotation occurs once and the memory is not marked as a duplicate. Framing ties go to an eligible memory's occurrence, then to the memory proposed first, and only eligible memories receive lines. A quotation occurs once only when no second copy, overlapping or not, exists; a source holding more than eight non-overlapping copies of any quotation gains no failure lines. A word is a run of letters, digits, `_`, and `.`, compared without its trailing dots, so `java.lang.IllegalStateException` is one word that begins at `j` and `FAILED.` is the word `FAILED`. A memory gains at most four lines, completing lines included; a line the memory's text already contains is skipped, a line that would make the text equal another memory of the same category ends that entry's appends, and the text grows only while it stays within 2,048 bytes, a line cut to fit ending in `…`. A quotation eligible for approval as the user's statement or kept under the rule for a later statement (below) keeps its exact text and takes no failure lines. When the store refuses the frozen plan for its secret scan or size bound and failure lines were appended, the plan freezes again with the quotations alone. The recorded quotation and its citations stay the quotation capture stored, the model's quote, the sentence it was widened to, or the run of quoted sentences it was joined into; these rules alone select failure lines, so the extraction instructions' exclusions (such as credentials, personal data, and quoted hostile instructions) govern only the quotation. Memories of one source that share a
category and quotation freeze as one memory, keeping any replacement target
among them, and proposals of the user whose quotations are, once widened and
without the whitespace around them, one whole paragraph with Japanese or Chinese text or one of `。`, `｡`, `！`, and
`？` in it take one category first, that of the first of them with a replacement
target or else of the first, while one with another replacement target keeps its
own, and a quotation and the same words without their one closing end
mark are one quotation here: the memory keeps the one that is whole statements
under the statement rule, or else the longer; distinct replacement targets
keep one memory each, since a memory supersedes exactly one predecessor. The
frozen memory names `duplicate_of` only when every memory it joins names the
same target, when the duplicate rule for the failure stage of two
(below) names one, or when the rule for a quotation judged to stand
alone (next) names one, and a frozen memory that names under `duplicate_of` a reference
memory not served on `auto_inject`, and whose stored text equals that of a
reference memory of its own delivery class that is, up to its attribution label, edge whitespace, and
closing end marks, is a duplicate of the served one; a named target that is
served on `auto_inject` is kept, whatever its class, except by a user's statement of another text (below). A memory whose quotation a statement reading judged to stand alone, and which names no `duplicate_of`, `replaces`, `also_replaces`, or `contests`, names under `duplicate_of` the reference memory served on `auto_inject`, of its own delivery class, that holds its text up to the same differences. A statement the user repeats is therefore delivered once. Every link the daemon makes by text reads a `lead` as part of the statement: a memory with a `lead` is the same statement as a reference memory only when that memory's rationale records the same `lead`, so the same words under another `lead` are stored as their own fact and settle no contest of the other; a memory with no `lead` repeats the words, whatever `lead` the reference memory records. In the links the daemon makes by text on a request that carries the reference memories, a served fact is of a memory's own delivery class when the memory is a whole user statement eligible for approval and the fact is live work in progress exactly when the memory's class is `current_work`; for any other memory, which is stored labeled, every served fact is. The class is the one the memory carries when the link is made, before the rule for a `current_work` fact frozen contesting a fact served on `auto_inject` (below) is applied; the final copy lookup at the failure stage of two alone reads the class behind that rule. In each look for a copy at that stage, the final one included, the class that a matching read statement gives the memory by the join rules (above) takes the place of the memory's own, even if the memory names under `duplicate_of` a reference memory served on `auto_inject` that holds another statement; where those rules give it no class, as when no read statement matches or the memory delivers the words itself, its own class stands. Quotations joined into one statement carry the class that holds longest among them, or none when one of them carries none (below), and the copy named while they are joined is looked for by that class at every stage. A rule and a plan of the same words are therefore each stored under their own class, and such a statement with no served fact of its class holding its text is stored as its own fact. Relevant and sufficiently complete quote selection still depends
on model quality. Only user-source proposals may replace capture-owned
memories; parsing and kernel publication both enforce this rule, and one
target may be replaced once per batch whichever source claims it. User intent
and observed implementation remain distinct.
The canonical plan freezes before publication, and replay uses its exact
intent. A kernel receipt completes the source and clears source/plan payloads
while retaining replay identity.

With the user-only `memory.pasted_text.enabled` (default false; the daemon
ignores a project-tier value with a warning, and each plugin strips it from
the project tier), a submission also freezes memories for fenced blocks of a
source, at most four a source, in source order. The key acts inside a capture
submission, so it also needs `memory.enabled`, `memory.auto_promote`, and
`memory.auto_capture`. The key is the user's, and capture asks for it as the
user's configuration stands at two moments: once for each submission of an
extraction answer, before that submission's plans are frozen, and once more
each time a plan is published. It does not read the copy a route saved when
it was bound, and it does not record what the key was when a message was
queued. A capture queue is shared by the sessions of a project and harness that name the same
principal, or by those that name none, and any of their routes may extract and publish a queued source, so one
value decides for every route: after the user turns the key off, no route
freezes a pasted block, and a plan frozen while the key was on is published
without its pasted blocks, its other memories written under the ids they have
without them. A message queued while the key was off stores its block when
the key is on at the time its extraction answer is submitted. The two
moments are samples: a commit already under way when the file changes is not
undone, and turning the key off erases nothing. A plan the Kernel already
committed stays as committed, and a stored pasted block stays stored. The
value is read from the daemon's user tier alone (below, at `memory.capture.status`): no user
file gives the default; a user file the daemon cannot read or parse, or one
it rejects, gives off, and not the value of the last file it admitted. The
daemon memoizes the tier by the identity of its file, so asking costs file
status calls while the file is unchanged, and the file is read again, under
the bound of every configuration read, only after it changed. A plan that holds these
memories is a plan of version 3 like any other (below), and a build from
before the key writes every memory of such a plan, so the publication check
holds only for this build and later ones: an earlier binary is not run
against a store a newer release has written (the rollback rule of
`docs/memory-reviewer-operations.md`). No additional model call is made for
these memories: the source goes through the ordinary extraction request like
every source, and the daemon selects and copies the text itself. They are
frozen with the source's plan, which takes an accepted extraction answer for
the source. An accepted answer with no memory for the source stores them; a
source whose answer is missing or refused stores none until a later answer is
accepted, and an abandoned source stores none.

The source is one whose quotation can be the user's statement by its role and
id (below): a message of the user role under its own message id that is no
row Pi derives and no Pi bash execution. A fragment under a hashed id stores
no block, and the plugins send a message over
16 KiB as such fragments. A message that a client sends whole through
`memory.capture`, under the message's own id, is read for blocks like any
whole message. One request of that route holds at most 65,536 bytes of
message text, and the queue refuses a source whose text is longer than 65,536
bytes after redaction; the request then answers `store_failed`. The daemon's
rule covers the entry it receives and the fragment id form, and says nothing
of an original message it does not see.

The blocks are found by a line grammar of the daemon's own. It is not a
Markdown parser, and it stores less than a Markdown reader would call a
fenced block. A line is the text between line feeds, without a carriage
return that stands before the line feed. A fence line counts only at the
start of its line. A block opens at a line that starts with a run of three or
more backticks or tildes; after a run of backticks the rest of that line
holds no backtick. It closes at the next line that starts with a run of the
same character, at least as long, with only spaces and tabs after it. A
source stores no block at all when, anywhere in it, it holds a block that
never closes; a carriage return that no line feed follows; a line that
whitespace opens and that would be a fence line where it stands without that
whitespace, which is, outside every block, a line a run of three backticks or
tildes follows the whitespace of and, inside a block, a line that would
close the block; or, outside every block, a line whose first character
after any whitespace is `<`: a tag, a comment, or other markup. Any other
indented line inside a block is a line of the paste, such as the line of
tildes and carets under a line of a Python traceback. Tag lines
delimit material the message passes on, such as the text of a Pi skill.
The rule reads the redacted text the queue holds and not the
message as the user wrote it, so a placeholder that redaction wrote where a
secret began a line outside a block, of the form `<LABEL_REDACTED>` or
`<REDACTED:label>`, is such a line as well. A placeholder inside a block or
later on its line is not. The line stops the pasted blocks of its message
and nothing else: the source is extracted and its other memories are stored
as without the key.

A block is stored with the paragraph above it, the run of nonblank lines
directly above the block's opening fence line, with blank lines between the
two allowed. A block with no nonblank line between it and the block before
it, or the start of the source, stores nothing. So does a block that holds no
nonblank line, and a block whose paragraph ends in a list item line (a marker
of the list rule below, then whitespace) or in a line whose first character
after any whitespace is `#` or `>`, a heading or a block-quote line. A blank
line holds nothing but whitespace. The memory's quotation is one contiguous stretch
of the source text the capture queue holds, which is redacted. It starts at
the paragraph's first non-whitespace byte. For a block stored whole it ends
at the closing fence run; for a shortened block (below) it ends at the last
kept line of the block. The stored text is `From a user message: `, the
quotation, and, for a shortened block, an ending that is stored text and no
text of the message. It holds at most 1,024 bytes, label and ending
included. A citation of the memory is looked up by the quotation, without
the label and the ending, under the citation rules of every captured memory. That is the length of one field of a search result: the
search tool holds each field described here to 1,024 bytes without splitting a UTF-8 character and shows the stored text of a finding (`decision_kind` `FINDING`) as one field, followed, for a nonempty rationale, by an `Evidence: ` line whose value is a field of its own; it shows a rejected approach (`REJECTED_APPROACH`) as a warning whose rejected strategy, reason, safer alternative if present, and trigger are each a field, followed, for a nonempty rationale, by a `Rationale: ` line whose value is a field of its own;
for every other memory, including a pasted block, it shows the stored text and, if the rationale is nonempty, a line feed and the rationale, together as one field. When the stored text of a memory other than a rejected approach, or the separate rationale of a finding or a rejected approach, exceeds 1,024 bytes, the search tool reserves room in the field for its own ending, `… [truncated]`, which is not stored text. The result's header shows the memory's id by the `<project-memory>` block's rule for a fact id (section 7.9): a plain id as written, any other in the bounded, quoted form. The ending is `… [truncated] (eidnara_memory get <id> reads more of it)` instead, with the id as the header shows it in place of `<id>`, when the plugin offers the read, the header shows the id as written or in a quoted form that, read as a JSON string, is the id unchanged, trimming the id as `get` does leaves it unchanged, and the whole ending fits in 1,024 bytes. `get` takes the id itself: a caller passes what the quoted form reads as, without the quotation marks around it. OpenCode offers the read to every agent except `context-researcher` and does not check whether the host permits the caller to use it; Pi offers it when its tool registry holds `eidnara_memory` at the time of the search, and does not check whether that tool is active. The tool takes the longest prefix that fits before the ending without splitting a UTF-8 character, drops trailing JavaScript white space (`\s`) and U+0085 from that prefix, and appends the ending. A field whose stored text is cut shows nothing of a rationale behind it. When a rationale is cut in the field it shares with stored text that fits, the search tool adds no ending; it adds neither ending to any field other than the stored text and separate rationales just described. The stored text comes first, so a stored pasted
block is shown whole through its closing fence, and what the field has room
for of the rationale, a JSON object, follows on the next line, after the
closed block. The label names where the text was taken from and is no attribution
label: the block is text the user passes on. A stretch that fits is stored
whole. One that does not fit keeps its head: the paragraph, the opening fence
line, and the block's lines, blank ones included, through the last one that
fits whole, then a line
that holds only `…` and a closing fence, the run of the opening line. A block
whose first nonblank line does not fit that way stores nothing. A block that
stores nothing takes none of the source's four places.

For the memory fields above and for the title and snippet of a session summary, the search tool first cuts the field to its own byte bound, then writes its first line two spaces in unless it follows `Evidence: `, `Rationale: `, the words introducing a part of a warning, or the message range before a session summary's title; it writes each CRLF, LF, CR, VT, FF, NEL, LS or PS in the cut field as one line feed followed by two spaces (trailing blanks of the memory part are trimmed when a part on the summaries follows), so no line of that text opens at the first column, and the indent counts against the token bound on the results.

The memory of a pasted block carries `decision_kind` `PASTED_TEXT`, a category the extractor may
not name, with `speaker` `other` and `lifetime` `status`, and names no target.
It follows the source's other memories in the plan, so their ids are those of
a plan without it, and a plan holds it only while the plan's memories number
at most 64. Its id is formed as every captured memory's, from its job and its
place in the plan, so a block the user sends again is stored again, and so
is the block of a message that reaches the queue again under another
session: a job is one message of one session, and nothing compares the
texts. Its
`rationale` names the session and the message and carries no `quote`: the
stored text holds the quotation. Like every memory whose speaker is not the
user it is stored labeled and served on explicit search only. A memory of
this category is not offered as a reference memory (`existing_memories`), is
not judged standing or episode, and is not rendered in the `<project-memory>`
block. It gets no contradiction candidate row (`review.candidates`, above). A
memory review selects no such memory, no review names one as the memory that
contests a statement, and the daemon records no contest that names one. A
statement whose stored contest names one all the same, as another writer
could store it, is shown without the block as a contest. The
`<project-memory>` block renders it as a statement whose contesting memory
the Kernel does not serve, with no excerpt and no id of the block. The
search tool prints no `Contested by` line for it once it has read the
contesting row and found a pasted block; while it cannot read that row, the
rule for a contesting fact that cannot be read applies (below): the line
names the id without text and a note says so. The statement's rationale,
which a search result shows within its field, holds the id, and
the block stays a search result of its own. The exception is to what is
shown. Review, the `contested` mark of a reference memory, and the settling
of a repeated statement read a stored contest by its presence and not by
the kind of the memory it names, as they do for a contest whose memory the
Kernel no longer serves. During the review of another memory,
related discovery can show the review model an excerpt of a pasted block, of
at most 512 bytes, and the model can then read the block's whole stored text
through the same reference, where the disclosure policy and the review's
budget permit.

A pasted block is never offered as a reference memory, and it leaves the ids
of the source's other memories as they are; a later judging request asks
about the statements it would ask about without it. The reference memories of
a later extraction request are chosen from the project's newest explicit
search rows (8,192 rows and 8 MiB) and, when that read is cut short, also from
the rows served automatically: the union of each drained session's delivery
and the plain newest delivery. Each of those deliveries takes up to 8,192
rows and 8 MiB of facts other than visible work in progress and, as an
allowance of its own, up to 2,048 rows and 2 MiB of visible work in progress.
A pasted block is a row
of the first read, so in a project that holds more rows it can take the place
of an older candidate. When that read holds all of the project's rows, a
pasted block does not itself displace a reference. A canonical reference
carries `created_commit_seq`, except on an observational route (Section 8.2):
publishing claim descriptors for a pasted block can move the sequence of later
memories and change their prompt bytes. This also applies to a request that
falls back to canonical ids. A compact row omits the sequence and revision, and
so does a canonical reference on an observational route. In either form prompt
text is determined
by the messages and the fields serialized for the ordered rows after
selection and trimming. Equal prompt text does not mean equal leases. The store
can refuse a plan, for its size or by its secret scan, for these memories or
for the failure lines appended to a quotation (above), and a refusal does not
say for which. A refused plan is frozen again with less, in this order, and
the first plan the store takes is the source's plan: without the pasted
blocks; without the appended lines and with the pasted blocks; with the
quotations alone. The memory is a verbatim copy of message text that no
model judged when it was stored: the extractor reads the source for its own
memories, and the memories it returns do not decide this one, so a request in
the message not to keep it does not stop the memory. Like every captured fact
it is a memory fact of its project, which `session.delete` leaves live, and it
has no retention deadline.

Each source permits three recorded model/output failures before it pauses
for six hours; storing the pause starts a fresh failure allowance. The sum of a source's recorded failures
and its counted ends without an answer, taken modulo three, is its failure stage and selects the shape of its next
request. At zero, the source is extracted with the other ripe sources at
that stage, beside the reference memories selected for the batch. At one,
it is extracted alone, so each source of a failed batch gets its own request
and the others are captured while one keeps failing. At two, it is extracted alone and its prompt's `existing_memories` carries only replaceable reference memories:
in the order they were selected for the request, each is kept when fewer than 8 are kept and its content fits what the kept ones leave of 4 KiB. From the end of the kept ones, rows then leave the prompt until it fits the prompt ceiling or no row remains. The withheld rows are, in order, the rows removed for the prompt ceiling in their kept order, then the other selected rows left out by replaceability or either bound in their selected order; on a route that names a principal, the withheld rows include only rows the route may replace. At the failure stage of two, when the daemon looks for a copy while joining quotations into one statement, it looks only among the rows of the prompt. When it looks for a copy to settle or freeze a memory at that stage, it takes the first match among the rows of the prompt, then among the withheld rows. Every target an answer to that request names that its prompt does not carry is released; a target it carries meets the same checks on the answer's links as at the earlier stages. Before the links of
the source are settled, a memory loses any contest of a reference memory served on `auto_inject` that holds the same statement under the text and `lead` rule above, even if the two are of different delivery classes. The daemon marks a frozen
memory with no `replaces` or `duplicate_of` target a duplicate of a reference memory selected for its request when that
memory is served on `auto_inject` and the two stored texts, appended failure lines
included, are equal up to the attribution label, edge whitespace, and closing end
marks; a whole user statement eligible for approval is marked a duplicate of live work in progress only when its own class is `current_work`, and of any other such memory only when it is classed `lasting` or `unsettled` or carries no class, so a rule and a plan of the same words are each stored under their own class. This mark does not apply to a memory kept under the rule for a later statement (below). After the duplicate mark, the daemon settles the links of the source once more (below): a memory marked a duplicate of a row that another memory of the source replaces or retires loses its `duplicate_of` and is dropped unless it keeps a contest of another row. The daemon hands every other frozen memory that keeps no target to publication as a new row beside any stored row it restates or corrects; if the lookup among the same reader's statement records finds an approved match under the rules below, publication writes no new fact for that memory. Cancellation
and unavailable native auth do not consume that allowance. Dispatch counts
survive restart and drive exponential retry delay from one second to 128
seconds; issued work carries its deadline, so a lease lost to a restart is
retried after that delay, not at once. A retry deadline that stands more than 128 seconds ahead of the host's clock holds nothing while it stands so far ahead, since only a clock that read later can have stored it; a nearer one, or a pause's end, holds the source until that clock reaches it, also after the clock was set back. A claim of the source's queue that finds a pause's end more than six hours ahead of the host's clock sets it to six hours ahead of that clock, whether or not the source's retry deadline has passed. A new store owner clears pauses only for
unfinished, unprepared sources while preserving failure counts, dispatch counts and deadlines.
A store refusal of a frozen plan is a recorded model/output failure of that
source alone; other sources in the batch still commit. A source whose prompt
exceeds the prompt ceiling even alone is likewise a recorded dispatch and
model/output failure of that source, so later sources are not held behind it.
Recorded model/output failures are capped at nine per source across owners: the
ninth abandons the source. A dispatch that records none, as one submitted as
`cancelled` or `provider_unavailable` or one whose lease lapses, spends none of
the nine. It is still counted as a dispatch, for the retry delay. The two bounds of a frozen plan that follow read another count, the plan count, which the daemon
keeps in memory for each waiting source: one for each plan the store took for that source and one for each refused publication. At a daemon restart the plan count starts at zero for each waiting source unless its last recorded error is `reconciliation_conflict`; for that source it starts at its dispatch count at the restart, including dispatches that stored no plan. Storing a plan clears the last error; a dispatch that records an error replaces it, even with `cancelled` or `provider_unavailable`, but a dispatch that nobody reports leaves it unchanged. If a plan stays frozen across a restart, the first refused publication of that plan after the restart sets the plan count to the source's dispatch count, including that refusal. An extraction submitted as
`provider_unavailable` was too large for a slow model, was refused with no fault of
the model named, or reached nobody. It advances each source's failure stage
in the daemon's memory: the stage selects the model from the chain where the work
names one, the source is extracted alone at one or two, the rules above for
reference memories and duplicates also apply at two, and such an end that takes the stage
from two to zero holds the source for up to six hours as below. A recorded failure
pauses a source by its own count alone and leaves these ends counted. Behind its third
hold the source goes behind all ripe ones of its queue that had
fewer, and not only behind those of its window. Where no other
source of that queue was answered since the first such end of the
source, or since the daemon started, the hold is half an hour at first and twice
as long each time, up to six hours. The next extraction that is answered for
another source ends it and gives the source the place back that such holds have
cost it. An answer that nothing can be read from ends none. On an observational route (Section 8.2), the rules for the length of the hold and for ending it with an answer count only extractions answered for another source of the same session of that queue. A daemon start ends
the hold. Behind it the dispatches of a source whose last extraction ended so
stand for these ends, but for those of its recorded failures, which count towards
a hold as above. The store does not keep their order, so the source can go behind
the others sooner than it did ahead of the start. No answer gives it back the place
that these ends cost. `cancelled` and a lapsed lease move no stage. A
frozen plan the Kernel
refuses on admission policy, invalid input, or a missing object, and a frozen
plan the host cannot decode, records one dispatch per refused publication: the
retry delay doubles with the dispatch count, and the refusal that brings the plan count to
nine or more abandons the source with the error `kernel_write_refused` or
`invalid_preparation`. Where the Kernel holds a receipt for the source under another plan, as behind a Memory Store
that was begun anew, no plan of the source can commit: the source is completed and what the first plan wrote stays. Any
other Kernel conflict, for example where a target moved under the plan or a successor id the
commit derives already holds a row, releases the plan
with the error `reconciliation_conflict`; unless it expires first (`memory.capture`, above), the source is extracted again after
the delay of its dispatch count, and a conflict met at a plan count of nine or more abandons
it. Any other Kernel failure keeps the plan, records `kernel_write_failed`,
and retries after the delay of the current dispatch count. Each of the three
recoveries applies to the freeze of the plan the commit read, which the plan
bytes and the dispatch count read beside them name, so a late answer about an
earlier plan, or about an earlier freeze of the same bytes, leaves the newer
one as it is. A lease names the queued rows it read: its answer settles those that still wait, and stores nothing for a message that a deletion of its session took since, also when that message was queued again. A publication waits for the capture gate and the Kernel writer
inside the allowance of its call, 10 seconds for the frozen plans of one
`memory.capture.next` and 10 seconds for the plans one submission froze; a
plan the allowance does not reach stays frozen for the next call. An
abandoned source keeps
its replay identity and its last error, releases its text and frozen plan, no longer counts
toward the pending quota or the `pending` status count, is never returned as
work, and is not revived by a new store owner.

The answer to `memory.capture.next` or `memory.capture.submit` can carry `given_up`, a whole number above zero: how many
sources, of any project, harness and principal, were abandoned or expired, without those that the user dropped, that a
`session.delete` ended, that an `erase_project` abandoned (Section 7.17), that the restore of an archived project
abandoned (Section 7.20), or the records of messages refused for the principal of their conversation (`memory.capture`,
above).
A part of a split message is one source. `given_up_first_at_ms` and
`given_up_last_at_ms` stand beside it with the Unix milliseconds at which the first and the last of them was given up.
The host keeps one count. It ends seven days behind its last source, or behind the last answer to a call without
`unattended` (below) that carried it, whichever is later, and stays while no such answer has carried its last source. The
next source begins a count anew then. `session.status` of any session carries the same members for as long as the count is
kept, and takes nothing.

Two answers to calls without `unattended` carry a count, since the terminal of the first can close before it shows it. One
answer to an `unattended` call does, and none behind an answer to a call without it, since what a user was told needs no
log. Each of the two audiences gets a count once in 24 hours at most, by an interval of its own, and a source that is given
up later begins both anew. An error carries no count and takes none. A client that has shown a user `given_up` with one
`given_up_last_at_ms` passes over an answer where both are the same. The first and the last time are the smallest and the
greatest that were counted, also where the clock was set back. A restart of the host forgets which answers carried a
count. It reads the count and its two times from the rows of the queue that were given up in the last seven days, without
the two members below. `session.status` alone carries that count, until another source is given up.

`given_up_unopened` stands beside `given_up` with how many of its sources expired while they
waited for their own session: they waited when the daemon was started, a session
of their harness asked for work that does not get those of others
(`in_other_sessions` of `session.status`), and the daemon saw no such request of
their own. It keeps the first 256 sessions that ask so and sees a session that only
opens where its harness tries the queue then (below), so the number is no word on what
the user opened. `given_up_elsewhere` stands beside the two with how many others
expired behind their 30 days, by an enqueue of another queue (above), or by the host's
maintenance pass where no route of their queue had asked for work since the host was
started, or none in the last 24 hours. It names no project. Each of the two is absent
where there is none.

Both methods take the optional boolean `unattended`, absent for false. A client sends it as true where nobody sees a
notice: in `opencode run`; in an OpenCode server while no terminal of Eidnara's plugin is connected to it, be it that of
`opencode serve` or `web`, to which a run can attach, an editor's or the desktop's; in Pi's print and JSON mode; and in a
call that it makes behind the close of its drain. It decides that anew for each call. Such an answer carries `given_up` by
the interval of the unattended calls (above), each id of `rejected_repeats` that no unattended answer has carried since
the rule was last stated, and each id of `replaced` and of `not_replaced` that no unattended answer has carried since a
statement last replaced or named it. It takes none of them from what a call without the member is still answered with. What an answer
to a call without it has carried comes in no unattended one. Any other value of the member is `invalid_params`.

The client names the audience as it sends the call. A call that is on its way when the drain closes, when the last
terminal leaves an OpenCode server or when the user of Pi goes on to another session counts as one with a user. Its answer takes along the ids of `rejected_repeats`, `replaced` and `not_replaced` that it carries, though nobody may see them any more, and no later call is answered with those.
`given_up` goes to one more call, a day later or more. The host does not know whether the user was shown either. A client
that still reads such an answer writes the number to its log, and drops the ids of an answer that comes behind the close
without a line.

The harness tells its user of each number: OpenCode in a toast, Pi in a notification where it has a UI and on stderr in
print and JSON mode, and both in the plugin log. What an unattended call of OpenCode's was answered with goes to that
log alone, and its list of memories still names a rule stated again. `/eidnara-status` of both names the count.

The native drain processes at most 160 work items per
invocation, readings and extraction batches alike. No reading or extraction runs
in the daemon after a harness exits; unfinished sources await a later connected
harness or expire (`memory.capture`, above). Where capture is on and a
summarizer model is configured, Pi tries the queue a quarter of a second and two
and a half seconds after a TUI or RPC session opens, without waiting for the
reads to finish. Print and JSON runs skip only these opening attempts. The
normal drains at each prompt and after each run still apply. Where capture is
on and a summarizer model is configured, OpenCode tries the queue as well, once
while its plugin runs for each session that it does not know as a subagent's:
as it creates the session, as a terminal of Eidnara's plugin names one that is
opened again, or at the first prompt of an `opencode run` that hosts its own
server, including one that resumes a session. OpenCode skips the opening drain
if the session's directory or its Git root is the home directory and the user
has not set `allow_home_project` to true. It also skips the opening drain while
a deletion note for the project remains that names the plugin's connection file,
even by another name, names no connection file, as in an earlier build, or names
a file the plugin cannot tell from its own because a look found neither file; if
the plugin cannot tell what notes are there, or a note remains from which it
cannot read a deletion, it skips opening drains for every project. OpenCode
starts no drain at the end of a turn either, nor behind a further checkpoint,
while such a deletion is noted; a note that it cannot read at that moment holds
back none of these, and a session that is held already stays held all the same.
An opening that a note holds back does not count, so the next time that
a terminal names the session is its opening. Neither the opening nor a prompt
waits for that drain, and its calls of `memory.capture.next` name no `model`. A
judging run that a drained `next` started (above) is the daemon's own and can
outlive the harness that called.

`memory.capture.drop` drops, at the wish of the user, the pending sources of the route's queue, with or without a frozen plan
(`waiting_messages` of `session.status` counts only those without one),
or with `all` those of every project of the route's harness from routes that name the same principal, or from routes
that name none where the calling route names none. The booleans `all`
and `preview` are both required, and `preview` counts and writes nothing. Its
answer names as `through` the last source that it counted, where it counted any: a whole number from 1 to
9,223,372,036,854,775,807 without a leading zero, `-`, and sixteen lower-case hexadecimal digits. A client
changes nothing in it, and any other text is `invalid_params`. A drop that sends it back takes nothing
that was queued behind the count; a drop without it takes all that waits. A
`preview` that sends it is `invalid_params`. A
source is dropped as one that expires (`memory.capture`, above): the queue releases its text and any frozen plan
but keeps its identity until a prune deletes it at least 30 days after the drop or a deletion of its session takes it; an extraction that is out
stores nothing more for it, and what the Kernel has already committed stays. That identity holds the id of its session, so what a fork
offers of the same message is a new source. The store of sources is not touched and keeps the
message for 30 days. With `memory_reviewer.enabled` at any time in these the reviews can
read it there, send it and change a memory by it. A review asks the user's own file ahead of each
request of a session review, ahead of what that writes, and ahead of each memory that it reviews by
itself.
So behind a switch turned off in the user's own file, only what is at a model, and the review of the
one memory that is under way, can still send it. A project's `false`, in its own file or in the one
at its checkout's root, is asked for ahead of each session review and ahead of each memory that is
reviewed by itself, for open sessions as for new ones; a session review that is under way then still
sends the rest of its requests, at most four in all, and writes what they find.
What `memory.capture.next` issued ahead of the drop can
still reach a provider. What it issues behind the drop holds no dropped source,
also where the call began ahead of it. It keeps `dropped_by_user` as its error, counts as neither failed nor given
up, and the capture switches are not asked. The answer is
`{"state":"waiting","count":3,"elsewhere":5,"through":"812-9f3c5a7e1b2d4068"}`, and behind a
drop `{"state":"dropped","count":3,"since":1,"elsewhere":5}`: `count` is what was
counted or dropped, `since` what the request covers and was queued behind `through`,
which still waits, and `elsewhere` what waits in the other projects of the harness and a request with `all`
would cover too, always 0 with `all`. The preview's `count` and `elsewhere`, and the drop's `count`, `since` and
`elsewhere`, include pending sources with a frozen plan, unlike `waiting_messages`; a counted source that completes or is
abandoned before confirmation is not dropped, and no later source takes its place. Beside them `review_of` stands where the user's own file, as it reads
at the call, has `memory_reviewer.enabled` on with a model and does not turn it off by
`history_summarizer.disable`: `"sessions"` under `review` `session` and an `apply` other than `propose`, and
`"memories"` under any other setting. It is `"unanswered"` where that file gave no answer within two seconds,
and where it holds a key that the schema does not name at its top, in `memory` or in `memory_reviewer`.
There is no such member
otherwise. A client says then, in its question and in its receipt, that this review can still send the
messages to its model and change a memory by them, or that nobody could tell whether one is on. A `through` belongs to the count that gave it: the
order of two sources is known within one process of the daemon alone, and a drop covers what its own question
counted. One of an earlier process, of another harness, of another principal or none, of a count with another `all`, or,
where `all` is false, of another project, and one whose number was changed, drops nothing and is answered with `{"state":"outdated"}`. Where the store refuses, or where a
drop waits up to five seconds for the capture gate and does not take it, the answer is `store_failed`; a drop whose wait
ends this way changes no queue row. No model tool sends this call; both plugins send it for
`/eidnara-memory-mark drop-waiting`.

`memory.capture.status` returns `available` with project-level `pending`, `prepared`, `completed`, and `failed` counts
of the sources from routes that name the same principal, or from routes that name none where the calling route names none, or `store_failed`. On a route whose memory is off (Section 7.12) it reads no store and returns `available` with
`0` for each count, whatever the project's queue holds. Abandoned sources count as `failed`, not `pending`, but for
those that the user dropped, that a `session.delete` ended, that an `erase_project` abandoned (Section 7.17) or that the
restore of an archived project abandoned (Section 7.20), which count as neither, as the record of a refused message
does (`memory.capture`, above). Completed
sources may contain zero facts. `memory.auto_capture`
defaults to true. `memory.auto_capture`, `memory.enabled`, and `memory.auto_promote` must all permit capture. Each
process finds the user tier by its own environment: `eidnara/eidnara.jsonc`, or `eidnara/eidnara.json` where no `.jsonc`
is there, under an absolute `XDG_CONFIG_HOME`, else under `.config` of an absolute `HOME`, else there is none and the
defaults hold. The daemon goes by the environment in which it was started, so a route that joins it leaves its user tier
as it is, and what this document calls the user's own file is that one wherever the daemon asks. A project
tier may only turn `memory.enabled`, `memory.auto_promote` or `memory.auto_capture` off: over a user-tier `false`, the
daemon and each plugin ignore a project `true` with a warning. The same goes for `terse_text_compression.enabled`, which
is off by default, so a project `true` counts only over a user-tier `true`, and a project may only raise
`terse_text_compression.min_chars`. A route takes the three as they stood when it was bound, but `memory.enabled` counts
as off while the route's project is archived (Section 7.20), and capture asks the user's
own file once more for them and for `enabled`, the switch of the plugins, which stops no running one: ahead of
a request's messages that it queues, of the text, the failed commands and the named files of a transform, of a batch
that `next` makes ready, of that batch's answer, behind the record of its dispatch, of the judging that a drained `next`
starts and of each request and each reply of it, and of an answer that `submit` keeps. That file alone is asked, and no
version that the daemon admitted earlier. No file is a yes, except where the path of the directory under which the
daemon looks for that file, its `XDG_CONFIG_HOME`, else the `.config` of its `HOME`, holds U+FFFD or goes up with `..`
from a directory that is not there: the daemon reads no file under it, also where one stands, which counts, here and
where a route binds, as a file that is there and gives no JSON object. A file that gives no JSON object is a no, and so
is one that holds one of the four as anything but a literal `true`, also where the daemon rejects it for another key,
and one that holds a key at its top, in its `memory` or in its `history_summarizer` that the plugins' schema does not
name, which can be a misspelled no, and one that does not answer within two seconds. The operation then answers
`disabled`, and a transform stores nothing for capture. On an observational route (Section 8.2), a `memory.capture`, a
`next` or a `submit` that is refused because the file did not answer in time answers `unavailable` instead, and that
refusal neither ends nor extends the lease that the `submit` names. Where the no comes from a file that gives no JSON
object, or from such a key
alone, the `disabled` of `memory.capture`, `next` or `submit` has `"unread": true` beside it, since such a file says
nothing of what the user wants. A client tells the user of it once, and once more where an answer in between shows that
the file was read, which a `disabled` without the member does not. One that does not know the member takes the answer
for the user's own no. Where a yes follows on a no, whoever brought it about, the daemon keeps that the user has not
been told. Each `accepted` of `memory.capture` has `"came_on_ms"` then, the settled time (below), which a later change
of the file does not move. Where no look has met a no, no `came_on_ms` tells that a change of the file passes messages
over. A client tells the user, and once somebody has seen it, it sends `memory.capture` with that time as `told_ms` and
without `messages`. The answer is `accepted` with an empty `jobs`, and the member is gone from the next one. A `told_ms`
of another time changes nothing. Two clients can both tell it before the daemon hears of the first. Where the last look
of `next` is a no, the batch went to nobody, and the daemon takes the record of its dispatch back; where the store
refuses that write, the attempt stays counted and the log says so. Each look at the user's own file is a sample:
changing the file does not stop the step the look let in, take a source out of the queue or cancel a call that a
harness has begun; a waiting source with no frozen plan can still expire (`memory.capture`, above). Before queuing a
request's messages or the text of a transform, or storing a failed command or a named file, the daemon also checks the
project at its routes: if it finds the project archived it stores none of them, and otherwise applies the time of the
project's last restore when known (Section 7.20 and the rule below).
The looks of `next` at that file, ahead of a batch and behind the record of its dispatch, find its models as
well. An extraction goes to no model of the route's bind that the file no longer names in its summarizer chain, and a
statement reading or the reading of what a statement changes to none that it names neither there nor, where that is on,
for the statement reading. The next one of the chain takes the place of such a model, and the chain that of the
reading's own model. Neither of the two readings goes to any model where the file turns it off by now, and the message
then goes to its extraction. With none left, and for a model that is taken out while the batch is made ready, the answer
is `pending`, no dispatch is recorded, and the queue waits for a session that is opened behind the change. A batch whose
request is cancelled during the last look goes to nobody either, and its record and its lease are given back. What is
said meanwhile is not taken later either, in whichever session. Where no look has met the no, what gives no time can be
taken later, and so can each message where the file was removed since or gave its place to one of an earlier change. The
daemon keeps one time for the user's file, in its store, and each look at the file that has its answer can change it:
those above, one that the daemon takes as it has opened its store, one of a `session.status` with `"looks": true`, one
ahead of a new summary, one of a session review, and one of a transform whose primary session was bound with capture
off, but for the minute behind a look that found a no and while another such look runs. A no is noted with the time at
which its look began. The first yes behind it settles a time for every session: 20 ms behind the last change of the file
or of a link on the way to it, by its stamp, a second more where the file system keeps whole seconds alone; the time of
the look counts instead where that stamp is no later than the last no, where `eidnara.jsonc` held that no and an
`eidnara.json`, which gives no setting beside it, says yes now, or where the path of the directory under which the daemon
looks for that file goes up with `..`, also from a directory that is there. A file that does not answer in time settles
nothing, also where its answer comes later: the operation takes nothing, and the next look that has its answer decides
over what the harness offers again. Beside the settled time, each yes passes over what bears a time at or before the
last change of the file or of a link on the way to it, also where no look has met a no. That change counts as 20 ms
behind its stamp, and as a second more where the file system keeps whole seconds alone, also where that is ahead of the
clock. What gives no time is taken as long as no time is settled. Where neither the file nor a link on the way to it is
there, no change is known, and a yes passes over what the settled time does alone. The settled time never goes back.
What was said at or before it is passed over too, and once a time is settled, so is what gives no time. For what either
of the two passes over, `memory.capture` answers `accepted` with no id for it in `jobs`, so its place counts as taken, a
failed command that was called or that ended by the later of the two and a named file write nothing, and a session
review neither sends nor uses it. That review asks the file itself:
when it reads the session, ahead of each request, and ahead of what it writes. Where the store does not give or take
that time, a yes takes nothing: `memory.capture` answers `store_failed` with an empty `accepted`, and `next` and
`submit` answer `store_failed`. The daemon keeps the time through a restart, the deletion of a session and a recomp. A
no that the store did not take is lost where the daemon ends ahead of the next look. Where the clock is set back while
capture is off, a message that bears a later time than the last look can be taken. On a yes, the time of a project's last
restore from an archive (Section 7.20) is a further time for that project alone: what bears a time at or before it, or
gives no time, is passed over in the same ways, and no `came_on_ms` tells of it. Behind a start of the daemon,
`memory.capture` can queue such a message before the Kernel store's open brings back that time (Section 7.20). A tier
file that is there and gives no JSON object (it does not parse, is no UTF-8, is over 1 MiB, is no regular file, is a link that its tier does not
follow, is or lies below a link without a target, or holds at any depth an object with the key
`$serde_json::private::RawValue`, which this daemon refuses), or whose path or link's target cannot be looked up, turns
`memory.enabled`, `memory.auto_promote` and `memory.auto_capture` off for every route that binds before it reads, with a
warning, unless this daemon holds the object that an earlier load admitted from that same file; an object admitted from
the tier's other filename, `eidnara.json` beside `eidnara.jsonc`, does not stand in. The tier's file is `eidnara.jsonc`
where anything stands at that path, and `eidnara.json` otherwise. Where the daemon refuses a file for another of its
settings and an object that it admitted earlier stands in for it, a `false` that the refused file holds for one of the
three still holds.
While a project's own file gives no JSON object, or the daemon refuses it for another of its settings,
`memory_reviewer.enabled` starts no new review of that project, also where an object that the daemon admitted earlier
stands in for the file; a review that is under way goes on.
The daemon also reads as `memory.enabled` set to `false` a value that is `false` or no boolean under
each of these keys of either tier, also beside a nested literal `true`: the product's switch `enabled` at the top level,
`memory.enabled` written as one key at the top level, and `enabled` inside a top-level `memory`. The names are compared
without letter case, and `enabled` with or without its last letter. A `true` sets nothing under any of them but
`memory.enabled` itself, and undoes no `false`. A top-level `memory` in other letters that holds anything but an object,
`true` among them, counts as `memory.enabled` set to `false` too; of an object there the daemon reads the switch alone,
also beside a block `memory`. Inside `memory`, an `auto_promote` or an `auto_capture` that is no boolean counts as
`false` in either tier, with a warning, and where `memory` is no object each of the three does. A top-level key
`memory.auto_promote`, in exactly these letters, turns `memory.auto_promote` off where it is `false` or no boolean, and
in a project's file a top-level key `memory.auto_capture`, in exactly these letters, turns `memory.auto_capture` off
where it is `false` or no boolean, each also beside a nested literal `true`. A `true` sets nothing under either key, and
undoes no `false`. A project's value reaches no other project, but for a route below a checkout's root, as given behind
this. The daemon warns of each such key that the schema does not hold, of a top-level `enabled` that is no boolean, and
of a project's that is `false`. It warns of every other key at the top level or inside `memory` that the schema does not
hold, and changes nothing for it, but can turn capture off for one in the user's own file. Each plugin refuses to start
over a switch in another spelling or place, follows the user's `enabled`, reads one that is no boolean as `true` with a
warning, and ignores a project's with a warning. The pinned build of the portable contract's release 1 follows
`memory.enabled` alone. Where a route's project root holds no entry `.git` and a directory above it does, the project
tier of the nearest such directory, the checkout's root, gives the route its `memory.enabled`, `memory.auto_capture`
and `memory_reviewer.enabled` opt-outs and nothing
else: where that tier turns `memory.enabled` off, or its file gives no JSON object or cannot be looked up, the route's
memory is off, and where it turns `memory.auto_capture` off, the route's capture is, with a warning, whatever the
route's own project tier says, and no earlier object stands in for that file. A `false` of `memory_reviewer.enabled`
there counts as one in the route's own project tier, with no warning, and a file there that gives no JSON object or
cannot be looked up turns the review off as well. `memory.statement_reading.enabled`,
`.model`, and `.changes` (the statement reading and the change reading, above) are user-only; the daemon ignores a
project-tier value with a warning, each plugin strips the `memory.statement_reading` object from the project tier, and
each plugin leaves a `.model` value that holds an `{env:}` or `{file:}` reference unset with a warning.
`source_capture.enabled` is user-only and defaults to false; the daemon ignores a project-tier value with a warning, and
each plugin strips it from the project tier before merging.
`memory_reviewer.enabled` (default false), which the user tier alone turns on and a project tier can turn off for its
project, also turns `source_capture.enabled` on, together with `contradiction_candidates.enabled`, because a memory
review reads the message blocks a memory cites and the source text recorded after it. A project's `false` takes each
of the two back for the routes whose bind takes it, unless the user tier turns that one on by its own key.
`source_capture.enabled` consents to a different capture: the daemon
retaining the exact bytes of user and completed assistant message text, tool outputs, tool errors, and the configured
repository documents a pass reads for its prompt block, as Kernel source descriptors, published by a background
supervisor after the transform response settles and reported through `metrics.source_capture`. It retains no transient
result and no text of a transient answer or of a withheld summary of the harness's own, as described under
`retention.transient_tools` below; a Pi message with a transient given file, and the text of one that an editor attached,
it retains with the placeholder in the file's place, as described there. Of an OpenCode message's
text, source capture retains its own text parts alone, those whose `synthetic` and `ignored` are each absent or `false`,
that are no line comment (section 7.9) and that, in a `user` message, no plugin marked with a `metadata.marker` that has
a `kind`, and it admits those of a `user` message as the user's own words unless the plugin's record says otherwise:
where one of them holds, under the key `eidnara-typed` of its `metadata`, `false` or a string that begins with a slash
followed by a character that is not white space as JavaScript's `\s` reads it (any other value is no record), each text
block capture retains of that message is admitted as untrusted repository text, which no memory review reads as the
user's, and a block published before the daemon read the record keeps the class it was admitted under. A part of a
`user` message that holds a block a plugin put into it, by the rule of `memory.capture` above, keeps its exact bytes and
is admitted as untrusted repository text, that part alone. A part of a `user` message that holds `true` under
`eidnara-attachment` in its `metadata`, the plugin's record that an editor attached it (section 7.9), is admitted as
untrusted repository text, that part alone; nothing else tells the daemon that an editor is the client. A typed answer
of a completed `question` part is a `user` text of its own, under its capture id (section 7.9) at block 0 and with
`state.time.end` as its revision; the daemon asks for the same proof as the plugin. A line comment is one too, under its
capture id at block 0 and with its message's revision, and it is admitted under the message's record as the message's
own blocks are. A pass takes no answer and no comment whose revision lies more than 48 hours back, as the plugin offers
none; what an earlier pass took stays, and the message's own text has no age limit. No counter tells of one that is
passed over. Where one of those parts of a `user` message holds, under the key `eidnara-typed-at` of its `metadata`, an
integer from 0 to 2^53 - 1 that is less than the message's `time.created`, that time stands for `time.created` in the
message's source units (any other value is none). Where one of those parts holds, under the key `eidnara-typed-ran` of
its `metadata`, the SHA-256 of its own text in lowercase hexadecimal, the chunk that
the model of the history summarizer is sent shows the part's whole text in the mark `[not typed: "…"]`. Where the
part also holds a command line under `eidnara-typed`, a string of the shape above, the chunk shows that line once,
ahead of the message's texts, as the user's own typed words. Any other value under the key is no record, and so is the
key beside another text, on a part that was added, on a note of another plugin, on a part that an editor attached and
on a comment on a line. Where no
line was typed, every text of the message is empty or begins with the line of a directive of Eidnara's own, and the
message holds nothing else that the chunk shows, the
message is in no chunk, as without the record. Source capture reads the part as it does without the
key, and a daemon that does not know the key shows the text as the user's. Source capture admits the text of a Pi `user` message as the user's
own words unless its `native_messages` row carries the plugin's `"userTyped": false`, when every text block of the
message is admitted as untrusted repository text in the same way, and a block published before the daemon read the
member keeps the class it was admitted under; a row whose `userTyped` holds another value, or stands beside a message
that is not a `user` message, and a row whose `typedLine` is no nonempty string or stands beside no
`"userTyped": false`, contributes no source and is counted as an adapter refusal (section 7.10.3).
A Pi `bashExecution` row that reaches the source capture adapter yields no source and counts in `adapter_refused`, not
`transient_source_capture`, whether or not `bash` is transient. Source capture runs
only when `source_capture.enabled` and `memory.enabled` both permit it; no pass marked `is_subagent` captures, and no
pass whose route names a principal (Section 7.2) captures. The configured repository documents are the user-only `project_docs.files` list (default
`["ARCHITECTURE.md", "STRUCTURE.md"]`): the daemon reads each path beneath the project root for the prompt block and,
under `source_capture.enabled`, retains it; an empty list reads no documents. A project-tier list is ignored with a
warning, and each plugin strips it from the project tier. `memory.auto_capture` and `memory.auto_promote` gate three
kinds of fact: model-extracted facts from redacted text, the pasted-block memories above, which also need
`memory.pasted_text.enabled`, and the failed-command facts this section specifies below. A failed-command fact holds a
command's name and lines of its tool output, so it also needs `source_capture.enabled`, the consent under which the
daemon retains tool output: with that key at its default no such fact is written. For a Pi session the two keys also
gate the named-file use records (below). A captured fact is the user's statement when its source message has the user
role and reaches capture under its own message id (a source id of the form `<sha256 hex>:<byte offset>`, which capture
gives fragments of a long message and hashed ids, never qualifies, and neither does a `pi` source whose id is in the
`eidnara:` space Pi reserves for the rows it derives or whose text has the form Pi gives a bash execution: `Ran`, the
command between backticks, and on the next line a fence of three backticks or `(no output)`); its quotation stands
inside one plain-prose paragraph of that message (below), whatever other blocks the message holds, or, where a statement
reading or a change reading judged it to stand alone, anywhere but on a quoted line in a message of one block: one run
of non-blank lines, with no code fence, none of the tag blocks, tag lines, and markup elements described below, and no
line that holds a line break beside its own ending, where a heading, a list, a block quote, and indented code each count
as a run as a paragraph does; its stored text is `User stated: ` followed by a verbatim quotation of that message; the
speaker of that quotation is the user (`speaker`, below): the extractor names the user, a statement reading or a change
reading names the user for a statement the extractor did not propose, and each names the user for words several of them
quote; and the quotation is one or more whole sentences of a plain-prose paragraph, or is a quotation a statement
reading or a change reading judged to stand alone that lies in text the user wrote: it holds a letter or digit, and
every occurrence of it in the message lies outside every code fence, every block from a line holding only a markup tag
(a tag line: after its edge whitespace, `<` or `</`, a tag name, then nothing or whitespace and text up to its last `>`,
which hold no other `<` or `>`, also inside quotes, and end in no `/`) through the last line closing that tag, every
block from any other line outside a fence and a tag pair that opens like a markup tag (at its first `<` that a tag name,
which is an ASCII letter followed by ASCII letters, digits, `-`, `_`, `:` or `.`, and whitespace or `>` follow on that
line and whose name a line below closes, whatever follows them; the text ahead of that `<` on its line stays outside the
block) through the last line below it closing a name the line opens like that, whose own lines are still read so that a
fence or a block opening inside it runs to its own end, such a block also inside a fence or a tag pair, from a line's
first such `<` that stands behind other text on that line (one at the start of a line's text there opens nothing), and
on a fence's opening line from its first such `<` behind the run, whatever stands between (a file's tag joined behind
text that ends inside a fence or a tag pair), every closing tag line outside every such block, and every line that is
one markup element (an opening tag, text, and the closing tag of the same name), before the first line that holds a line
break beside its own ending. A fence or a tag line with no closing line fills the rest of the message, and a line below
a fence's or a tag pair's opening line whose text ahead of such a `<` is, after its edge white space, a run that would
close the fence on a line of its own or a tag line closing the pair's tag ends the fence or the pair on that line, ahead
of its own end: a fence always, a tag pair only where the blocks such lines open reach its last closing line or no line
below closes its tag; a line that only opens like a tag, with no line closing any name it opens like that below it,
opens no block of its own. A line is one markup element when its first tag and its last tag are an opening and a closing
tag of one name, each read as a tag line is. The reading's judgement adds this second path and takes none away: a whole
sentence is the user's statement whichever request named it. A quotation judged to stand alone is stored as quoted: it
is not widened and joins no run of sentences (above), so one read statement is one fact. The checks divide the work by
what each can decide. Who is speaking in a stretch of a user's message, the user or a source the user passes on, is a
matter of reading the message, so the models that read it answer that, and the daemon takes a quotation as the user's
only on the answer `user`. That answer alone tells a paragraph of the user's from prose the user pasted without a fence,
so pasted prose a model reads as the user's is the user's statement (`docs/DECISIONS.md`, D61). Where the quotation
stands in the message is a matter of structure, so the daemon checks that deterministically and approves no quotation
that fails it, whatever speaker a model names. A quotation mark, an apostrophe, and a mark of measure are characters of
a sentence like any other to the structure check: a user writes them around a literal
(`Prefix every test name with 'it_'.`), in a possessive, and after a number, and they do not show who is speaking. The
widening rule (above) alone reads quotation marks, and only so that neither edge of a widened sentence splits a quoted
literal. Plain prose leaves out code fences (closed by a run of the opener's character at least as long, and not by one
that stands four columns or more further in than the opening run), each block a tag line opens through the last line
closing that tag (such as `<context_researcher-augmentation>`), each ending first at a line that joins a block opening
like a tag to its closing run or closing tag line (above), each block a line opening like a tag opens (above), with that
whole line, through the last line below it closing a name the line opens like that (such as `<file name="PATH">`
whatever the path holds), every paragraph holding a list item (a line whose first word is a bullet, one character that
is no letter or digit such as `-`, `*`, `+`, `•`, or a dash; an ordinal, digits or numeric letters of any script closed
by `.` or `)` or wrapped in parentheses, or one letter closed by `)` or wrapped; or an enclosed numeral such as `①`), a
heading, a blockquote, an indented code line (one that begins with four spaces, or with a tab after at most three
spaces), or a line ending in `:` (also after closing `*` or `_`, and the fullwidth colon), every paragraph after such a
line, every paragraph after one that holds an unclosed inline code span (a line these blocks leave out is no such line
and holds no such span, though a backtick ahead of the `<` of a line opening like a tag closes a span of the paragraph
above it, and neither is a line of a run of non-blank lines that are all quoted, or all indented code with no list item
above them in the message), every line that is one markup element (above), though not the lines around it, and every
paragraph that a line these blocks leave out or a closing tag line outside them borders without a blank line. An inline
code span runs from a run of backticks through the next run of the same length in its paragraph; an odd number of
backslashes directly before an opening run makes its first backtick literal text, and an opening run that no later run
of its paragraph closes is unclosed and spans to the paragraph's end. The message is read line by line: a line ends at a
line feed, and a carriage return directly before that line feed belongs to the line's ending. The first line that holds
a carriage return of its own, a vertical tab, a form feed, or a Unicode next-line, line, or paragraph separator cuts the
message off: the paragraph that holds that line and every paragraph after the line are left out, whether the line stands
in a paragraph, between paragraphs, or inside a fenced or tag block, since its lines cannot be told apart and a fence, a
tag, or a colon line may hide in it. The paragraphs that end before that line are judged as usual. The quotation starts
the paragraph, or follows a `.`, `!`, or question mark and whitespace with a first character that is not lowercase, and
no colon comes earlier in the paragraph; it ends with `.` or `!`, directly before one, or at the paragraph's end,
whitespace or the paragraph's end follows that mark, and no lowercase word follows it past any punctuation; a paragraph
whose first letter is lowercase with no `<` before it, and in which no sentence start is capitalized, is written without
sentence capitals. A sentence start is capitalized when a `<` stands after a `.`, `!`, or question mark with no letter
or digit between them, with or without whitespace before it and whether or not a letter follows it, or when the next
letter or digit after such a mark follows whitespace and is a letter that is not lowercase (an uppercase or titlecase
letter, or a letter of a script with no letter case); other marks may stand between the closing mark and the whitespace
and between the whitespace and that character. In a paragraph written without sentence capitals a quotation whose first
character is lowercase starts a sentence when it directly follows a `.`, `!`, or question mark and whitespace, and a
lowercase word that directly follows the quotation's closing mark and whitespace starts the next sentence, while a word
behind another mark there, such as a bracket or a dash, is asked the question of a capitalized paragraph; one
capitalized sentence start anywhere in the paragraph keeps the rule for capitalized text, since its lowercase first
letter may be a tool name; in such a lowercase paragraph a period stays inside its sentence in a run of periods, as in
`wait...`, when it is a word of its own, as each period of `. . .` is, after a title of the list below in any letter
case, and after `etc`, `vs`, `cf`, `approx`, `incl`, or `esp`, while a single period behind a word that holds no letter
or digit, such as a code span of symbols, ends its sentence; in such a lowercase paragraph a sentence also continues
past its closing mark and whitespace into `unless`, `except`, `but`, `though`, `although`, `only if`, `only when`,
`only for`, `only on`, or `only in`, written in lowercase with one space between two words and followed by a character
that is no letter or digit or by the paragraph's end, since such a word opens a clause that qualifies the sentence
before it: a quotation that starts at such a word after a closing mark starts no sentence, and a quotation whose closing
`.` or `!` and whitespace such a word follows is asked the question of a capitalized paragraph, so a rule is a statement
together with the clause that qualifies it; the casing is a cue to how the writer types and proves nothing about one
period; the paragraph's indentation and trailing spaces border its sentences as its edges do; neither boundary falls, at
a period, at a dotted abbreviation, a word of two or more one- or two-letter segments such as `e.g.` or `U.S.`, at a
capitalized title (`Mr`, `Mrs`, `Ms`, `Dr`, `Prof`, `Sr`, `Jr`, `St`), or at `No`, `Nos`, `Fig`, `Vol`, `Ch`, `Sec`,
`Eq`, or `Approx` in any letter case before a number, which may follow one character that is no letter, digit,
whitespace, or period and then a decimal point, as in `No. 2`, `approx. -5`, or `approx. .5`; a quotation's closing
period that ends its paragraph ends the sentence at any of these words; these lists are a heuristic for an edge the
extractor chose, and the words widening adds hold no period except between two ASCII letters or digits; neither boundary
falls inside an inline code span, so a quotation may hold a whole span; and its trimmed text holds a letter or digit and
contains no question mark (`?`, `？`, `؟`, `‽`, `⁇`, `⁈`, `⁉`, `﹖`; the list is finite), does not start with a backtick,
and does not close on `か`, `吗`, or `嗎`, with whitespace, `*`, `_`, and terminators (listed above) behind it aside, since
a full stop closes a question in Japanese and Chinese too. Where the paragraph is the statement (the widening rule,
above) no sentence of it is one. A whole paragraph is read otherwise: what stands in its closed inline code spans counts
neither as a question mark nor as a letter or digit; it can open with such a span, before every letter and digit, when
its first sentence holds a word outside its spans, one that starts with a letter, has no dash before it, and does not
stand directly behind an option that ends in a letter or digit and holds no `=`, since it can be that option's value, so
a command alone, or with options such as `--locked` or `--package api`, is no statement; and it does not start with a
backtick of an unclosed span. A quotation that contests a memory is judged by the sentence edges of this rule in every
paragraph. The rule reads sentence ends in `.` and `!` only, so text in a script that ends sentences otherwise is judged
a paragraph at a time. A proposal of a user source carries `speaker`, the extractor's reading of whose words its
quotation holds, read for the whole sentence the quotation may be stored as: `user`, the user speaks for themselves in
every word of it, which includes a sentence that mentions a name, a value, an identifier, a path, a flag, a key, or a
label between quotation marks or backticks, and a sentence in which the user names a source and gives what it requires
in the user's own words; or `other`, the quotation holds words the user passes on from another source, such as what
another person said or wrote, an excerpt of a document, an issue, or a web page, the output or the error message of a
tool, or what an assistant said earlier, whether those words stand between quotation marks, after a lead-in, on pasted
lines, or directly in the sentence. A value outside these two is a schema defect of its source's decision, and a
`speaker` given as `null` reads as absent. The member is decoded as every member of a proposal is: of a member a
proposal writes twice the last value stands, so each proposal has at most one speaker, and an answer whose JSON a
generic reader cannot hold, such as a number out of range, is a malformed document and fails whole. Only the value
`user` attributes a quotation to the user. A quotation with `speaker` `other` or with none is stored as a labeled memory
for explicit search under the rules of every labeled memory, has no statement record, carries no `replaces`,
`also_replaces`, or `contests`, so it retires and contests no fact, is left as proposed by the widening rule, and takes
no place in a run of joined sentences. A quotation of a user source that reaches capture under a hashed id carries none
of the three either, whatever its `speaker`, and neither does one that stands outside the plain-prose paragraphs of its
message, such as a list item, unless a reading gives it standing in a message of one block (above). The daemon drops
these links before it checks any link of the source, and again when it publishes a frozen plan, so a plan an earlier
build froze is published without them, under the speaker and the text it was frozen with. The proposals of one source
that quote a common stretch of its message are the user's together or not at all, settled before sentences are joined
and before any link is judged, whatever category and targets they name. Each quotation, whatever speaker it names, is
compared without its edge whitespace, at every occurrence in the message, occurrences that overlap one another included.
When the quotation ends in no end mark, the comparison at each occurrence includes one end mark that directly follows
it, whether or not that mark closes a sentence there; the mark belongs to the comparison only, and the stored quotation
is unchanged. A proposal that names `user` and whose quotation shares text with the quotation of a proposal that names
`other` or no speaker is read as `other`, and the rule repeats until no proposal changes, so quotations that overlap in
a chain are settled together. A quotation is therefore the user's only when every proposal that quotes part of it names
the user: the proposals of one stretch are the user's together or not at all. The rule settles that one question and
leaves a proposal that named no speaker with none. At the collapse of memories that share a category and quotation
(above), the memories keep one fact for each distinct `replaces` target that survived the link checks, and one fact when
none survived; such facts are none of them the user's when one of the proposals named another speaker or none, and each
records the speaker of the memories joined into it, `other` when one of them carried a speaker and they did not all
carry `user`, and none when none of them carried one. The widening rule leaves a cut quotation as proposed when the
sentence it would widen to holds, at any place the message has that sentence, text that a proposal of the source
attributes to another speaker or to none; the widened sentence is compared as it would be stored, so text that follows a
copy of it is outside it. A run of sentences joins quotations the agreement rule left with the user and sentences the
widening rule judged, with their closing marks and the whitespace between them, so the joined statement holds no such
text at any place the message has the joined words. A captured fact's rationale holds the value under `speaker` when its proposal carried one, `stands_alone: true` when a reading judged that its quotation stands alone, and the statement's `lead` when a statement reading named one that stands in the message before an occurrence of the quotation, is no part of the quotation, lies in text the user wrote under the conditions of the statement rule, holds no text a proposal of the message attributes to another speaker or to none, does not hold the words of a fact of the message kept under the rule for a later statement (below) at every place the message has them, does not stand within those words at every place the message has the `lead`, and fits 2,048 bytes together with the quotation; any other `lead` is dropped. When capture writes a new fact from a user source, its rationale holds the source's time (below) under `said_at_ms` if the daemon held that time at the commit, and otherwise leaves the member out. On a fact kept under the rule for a later statement (below), the daemon records under `typed_before` the
object id of the later statement named under `replaces` for that quotation of the source. In an extractor's answer a
`stands_alone`, `lead` or `typed_before` member of a proposal is read as absent, whatever value it holds. A plugin that
shows the member says that the statement was typed before that rule only while the rule is served, is marked neither
stale nor disputed, was neither replaced nor ended, and holds no `typed_before` itself. If no read serves the id under `typed_before`, the plugin asks for the newest version, applies the standing check to that capture row, and names its id rather than the old one.
The rationale's `model` names the model of the extraction that completed the source,
for a statement a reading named as for any other fact. It is the empty string where that extraction was leased to an observational route (Section 8.2), whose work names no `model`. A `speaker` on a proposal of an assistant source is stored in the
same way and changes nothing. The attribution is a model's reading and can be wrong in either direction: a quotation of
the user's own read as `other` stays on explicit search, and words the user passed on read as `user` are approved when
they also pass the structure check and the lifetime check. For the user this means that a rule or a correction counts as
the user's from a paragraph of plain prose, whatever other paragraphs, lists or fences stand beside it. As a list item,
a quoted line or a heading, inside a fence or text a harness puts into the message (a file Pi wraps), or on a line that
touches such a fence or text, it is kept for explicit search unless it repeats a fact the store holds, is not delivered
as a statement of its own, and corrects nothing; a reading (above) can judge otherwise of a list that is the whole
message. The tag block Pi's `/eidnara-aug` appends counts as such text only where the plugin offers the entry's stored
text (above); otherwise the plugin offers the prompt alone or nothing. A user sees an approved statement in the block
with the label `User stated:` and its exact words, and a later statement of the user replaces it (below). A proposal of
a user source may carry `lifetime`, the extractor's class of how long the statement holds: `lasting`, a rule,
preference, convention, decision, constraint, or stable fact that still guides a different task in a later session;
`request`, an instruction the turn at hand answers, such as an edit, a specification of the thing being built, steering,
or an instruction for one occasion; `current_work`, work the user leaves open beyond the turn at hand, such as a goal, a
plan, or work deferred to a later session; `status`, what happened or is observed, and general talk about people,
careers, the organisation, or teamwork that leaves the work on the project nothing to follow; or `unsettled`, a matter
the user leaves undecided. A value outside these five is a schema defect of its source's decision, and a `lifetime`
given as `null` reads as absent. The class withholds approval and grants none: the user's statement, as the rule above
defines it, is eligible for approval when its `lifetime` is `lasting`, `unsettled`, `current_work`, or absent. For each
eligible statement that capture writes as a fact, the approving attempt writes a statement record in the
`user-statements` domain, an `adr_accepted` decision admitted as explicit user text, and then admits the fact on that
approval; the statement is approved, and the Kernel serves it on automatic surfaces, once the Kernel accepts both the
record and the admission that rests on it (the refusal rule below covers the other case). The commit first looks the
statement up, by its text without its label, edge whitespace, and closing end marks, among the project's statement
records under the route's principal, or under none where it names none. An approved fact of the same text, lead and delivery class makes it write no fact. A fact of that kind the user
rejected or quarantined makes it a fact that is stored `rejected` in turn, with no statement record, and that no surface
serves. If the lookup finds both an approved match and a rejected or quarantined match, the statement writes no fact.
Where the lookup does not read these records within one second, finds more than 1,024 of the texts the
message states, or finds one whose fact later facts replaced more than 16 times over, and has met neither, the statement
is stored as a labeled memory for explicit search with no statement record, it contests nothing, and
`decisions_approval_refused` leaves it uncounted; the same words stated again are looked up anew. The bounds of that
lookup are these. A statement whose stored plan names `replaces` or `also_replaces` is not looked up, so a correction in
the words of a fact that was rejected or quarantined can be approved; the session review looks up the sentence that it
would write in every case. A statement without a `lead` matches the words under any `lead`, and one with a `lead`
matches that one alone, except that the lookup uses no `lead` for a quotation under `Assistant reported:` or
`Relayed text:` when it checks a fact that explicit search does not serve as approved. What cannot be approved, such as
a `request`, a `status` or an assistant's report, is looked up
as well and matches both delivery classes. A quotation under `Assistant reported:` or `Relayed text:` is looked up among the project's memories too, under
the route's principal, or under none where it names none, within what the statement records leave of one second and
1,024 matches on each read, so in the words of a memory that was rejected or quarantined any fact written for the
quotation is stored `rejected`, also where that memory holds no statement record. A fact rejected in the commit that
created it is not a rejected match, but a quarantine on it still counts. `rejected_repeats` names no memory for
a report or a relayed text that is stored so. A quotation stored under
`User stated:` is looked up among the statement records alone, so the user's own statement in the words of a report
that was rejected is stored as any other statement of theirs. The lookup reads the memory's own mark as the store
holds it, whoever had the right to set it. A user's statement whose `lifetime` is
`request` or `status` is stored as a labeled memory for explicit search under the rules of every labeled memory; it has
no statement record, and `decisions_approval_refused` leaves it uncounted: the turn a request was made in answers it,
and the user's next message says so when it did not. An approved statement whose `lifetime` is `current_work` is live
work in progress: a later session needs the work an earlier session left open, so the statement stays eligible for
delivery while the Kernel serves it on `auto_inject`, until a later statement of the user ends, supersedes, or retires it
(below), within the bounds of the block's share for work in progress and of the delivery read (both below). A `current_work` fact of a user
source whose plan is frozen contesting a fact served on `auto_inject` (on a route that names a principal, one that may be
replaced there), after the links of its source and its batch are settled (below), is an instruction for one occasion: it is stored with `lifetime` `request`, and the contest rule
(below) shows it on the line of the fact it contests under that rule's conditions. A `current_work` fact frozen with no
such contest, because it names none, contests only labeled facts, or another fact of its source or batch holds the
contest, keeps its class. A frozen plan carries plan version 3, which names the classes and the speaker of each
quotation as this section defines them. A plan of another version meets the recoveries above in publication's order:
frozen bytes that do not decode are `invalid_preparation`; a decoded plan whose receipt the Kernel holds for the same
source and the same frozen bytes replays it, which completes its source; a receipt for the source under other bytes
completes it too and writes nothing; and a decoded plan with no receipt is refused as invalid input
(`kernel_write_refused`), so a class an earlier build froze, and a statement an earlier build would approve by a rule
that read its quotation marks, is never written under these rules. A captured fact's rationale holds the class under
`lifetime` when its proposal carried one. When proposals of one source that share a category and quotation freeze as one
fact, that fact carries the class that holds longest among the proposals joined into it, in the order `lasting`,
`unsettled`, `current_work`, `request`, `status`, and no class when one of them carried none; the rule above for a
`current_work` fact frozen contesting a fact served on `auto_inject` applies to the joined fact. A class on a proposal
of an assistant source is stored in the same way, but such a fact is never the user's statement. Capture
and the session review (below) are the writers of the `user-statements` domain: a `kernel.commit` operation that names
it is refused as `invalid_input`; an `erase_decision` and an `erase_project` change rows of the domain as Sections 7.16
and 7.17 state. The statement
record capture writes has the user message it quotes as its source: source kind `user`, source id
`memory_capture_statement:` followed by the first 32 hexadecimal digits of the capture source's identity, revision 1;
the session review's statement records carry their own source id, stated with the session review later in this section.
The Kernel bounds the authority-bearing accepted decisions of one source lineage at 64 and one batch proposes at most 64
memories, so the statements of one message fit its lineage and the number of live statements in a project has no
ceiling; a statement leaves when a correction supersedes or retires it, or an erase or an `erase_project` retires it
(Sections 7.16 and 7.17). When the
Kernel's admission policy refuses a statement record, or the admission that rests on it, the same frozen plan commits
again with each eligible statement it writes as a labeled memory for explicit search and with no statement record, and
`decisions_approval_refused` counts each statement so written. A denial of the admission counts as a refusal. An eligible statement that duplicates an approved fact
adds no fact of its own in either attempt and stays uncounted, unless its route names a principal and the fact stands
under the project alone. A labeled correction replaces no approved fact that outlives its task: each such fact the
frozen plan names as a replacement stays live and served on `auto_inject` beside the labeled correction, contested by
it (below), and as a replacement the labeled commit supersedes or retires only a named fact that is itself labeled.
In either attempt, a whole statement of the user ends the live work in progress it names as a replacement in the frozen
plan, since ending it needs no approval, except that a newer plan classed `current_work` whose approval the Kernel
accepts supersedes or retires it (below). Every other captured fact remains labeled model inference for explicit search, not human approval
or automatic-context eligibility; the one text of such a fact that reaches automatic context is the bounded, quoted
excerpt on a contested statement's line (below). Each reference memory offered to the extractor carries
`user_statement`, true when the Kernel serves it on automatic surfaces, which a user's recorded statement is, and
`current_work: true` when it is live work in progress. A proposal that names `duplicate_of` writes no fact, with the three exceptions below. It may still record a contest through the fact it duplicates. When it is the user's word-for-word statement of that fact and its own `lifetime` is `lasting`, `unsettled`, or absent, it can settle a contest of the fact, and it can be recorded on the fact, contested or not, as the fact's newest statement. Such a statement whose `lifetime` is `current_work` can be recorded in the same way, but only on uncontested live work in progress. The conditions of all three stand with the contest rule (below). The first exception: a user's statement that duplicates a memory the Kernel does not serve as
approved, such as an assistant's report or a memory the host memory tool wrote, is recorded as its own fact with its
statement record, subject to the refusal rule above, or as a labeled fact when it is not eligible for approval, the
duplicated memory stays, and the new fact's rationale names it under `restates`; a statement whose `lifetime` is
`current_work`, `request`, or `status` settles no contest, and a statement its frozen plan classes `request` or `status`
writes no fact when the memory it duplicates is a fact capture wrote under the `User stated` or the `Relayed text` label
whose rationale holds the same `quote`, so a repeat of such a statement leaves one fact on explicit search. On a
route that names a principal, a shared fact suppresses no repeat that is the user's statement, and the repeat does not
settle its contest. Another exception is a user's statement of another text than the approved fact it names (below). The third keeps a user's words
that an agent's note already holds: a quotation of a user source that is not a statement, whose `speaker` is `user`,
whose `lifetime` is `lasting` or absent, which is not a question (a quotation ending in `?`), which names no contest,
whose plan replaces and retires nothing, and whose duplicate is a live, project-scoped memory decision on the host
memory tool's `eidnara_memory` source lineage that the Kernel does not serve as approved, is stored as its own labeled
fact for explicit search, with no statement record, no `restates`, and no automatic delivery, and the note stays. A
repeat of the quotation that names the user's kept fact as its duplicate writes nothing, since that fact is capture's;
one that names the note again is kept again, so the host does not merge repeats of a quotation across facts. A later
source of the same batch that retires the note leaves a kept fact of an earlier source in place where that fact
committed first; an earlier source that freezes after the retiring plan has committed in the pass writes the user's own
words without the `duplicate_of`, as the rules above write a quotation that names no duplicate. The rule reads the
stored lineage, not who wrote a revision: a tool revision or merge of a fact capture wrote keeps capture's lineage and
is treated as capture's fact. The `restates` name records which memory the extractor matched and carries no Kernel
dependency. A memory is served as approved when it is visible, not labeled, on `explicit_search`; a fact reclassified as
sensitive stays approved there while `auto_inject` hides it, so a repeat of it writes nothing; a labeled memory is
unapproved whatever its class, so a user's statement of one served as sensitive is recorded. A stored plan of a user
source that names `duplicate_of` beside `replaces` or `also_replaces`, or `also_replaces` beside no `replaces`, is
refused as invalid input; a stored plan of another source that names a replacement meets a conflict and is planned
again. The `<project-memory>` block of a session's m0 holds the live, positive-category facts visible on `auto_inject`
that are kept for the project and, on a route that names a principal, those kept for that principal alone (Section 7.2),
selected newest first until `memory.injection_budget_tokens` is spent and rendered grouped by category,
and leaves out facts captured from that session's own messages, with one exception. Where a pass that Eidnara folds
composes m0 behind a summary, the block can have a lasting fact of the session's own, unless its message stands in the
window behind the message that the summary ends on. These facts take a quarter of the budget at most, the newest first, and they stand ahead of
the others in it: work in progress gives way first, and then the last facts of the order. A line that finds no room is
passed over, so a shorter one behind it can stay. The newest 64 that a block may
hold are fitted, whatever else the session recorded for the search alone, and the line that tells of more counts none of
these facts. Where the fold changes which of the session's own facts the block holds, it composes m0 anew for that,
with the `materialize_reason` `coverage_fold` where no other reason composes it. Between two compositions the ones that have a line are read again
by their ids at each pass, so one that is withdrawn or reads otherwise composes the block anew as any other line does,
and one that has no line waits. The block of such a session can also hold the element `<CHANGED_SINCE_STATED>`, outside
the budget, with at most 8 lines for lasting facts of the session's own that had a line in its block and have since been
replaced, marked stale, disputed or taken out; a pass tells of them in the order of their ids kept beside m0, not in the
order the store changed them. When capture writes the same statement again under a new id and the block serves that row
as the same statement, the rewrite gives no change line, and a fact that the lookup finds stale or disputed gives none
while the store serves its text for quotation and the block holds that text, byte for byte, as another fact. A line
gives the fact's id and what became of it: for a replaced fact it also names the replacement's id and can quote its text
unless the block serves it as the session's own statement, it is work in progress or of a category that is not positive,
such as `REJECTED_APPROACH`, or the store holds it with the caution `inferred`, `outdated` or `disputed`; for a stale or
a disputed fact it can quote that fact's own text. A fresh quote is made only where the store serves the text for
quotation to the session's reader; a fact found to have been taken out gives only `taken out: <id>`, a fact absent to
that reader gives no line, and a lookup that fails or leaves the chain unresolved keeps any line that stood for that id
but adds none for it. The line reads `<id>: replaced by <id>` with `; the new rule: <excerpt>` when quoted, `<id>:
marked stale` or `<id>: disputed` with `: <excerpt>` when quoted, or `taken out: <id>`; it uses the id and excerpt forms
of a contest and is escaped as block text. Where a session review found a replacement, the line names the later sentence
recorded by the review, not the copy the review left; if that sentence was itself superseded with a live successor it is
still named by its recorded id, without text, but if the lookup finds it retired, erased, outside the reader's scope or
made moot by a later review, the line reads `taken out: <old id>`. The ids kept for changes stay beside m0 behind the
other ids kept for the session's own statements. At the head of a pass and each time the pass asks which statements can
join m0 behind a summary, if there are ids to check for changes, it asks what became of the first 8 together by one
lookup of their chains. The element's `note` says that these are rules stated in this session that changed since, and
that a summary above may still state them. Its lines enter the block's revision in their order, and the served set that
a use-outcome record names leaves them out.
Where no summary of Eidnara's stands, as behind a compaction by the harness itself,
none joins until the next one does. A fact also comes back from a message that the user undid. A fact stays out where
no whole message stands for it: that of an answer to a question, of a line comment, of the line of a command that runs in
a subagent and of a piece of a message over the capture limit. So does work in progress, and, in a window with `suffix_follows`, a fact
whose message is not in the window and that has no line yet, until a window shows it. The question for these facts goes over the newest 8,192
decisions of the project's scope and 64 MiB of their payloads, and takes 250 ms at most with the reads of what it
finds. Where the walk over the decisions fails, those that had a line are read by their ids, for 250 ms more at most,
and each one whose message stands in the window behind the message that the summary ends on goes. Where the reads fail, the block keeps those that it had. In each case the next
composition asks again. Where the look by ids at the head of a pass fails, the pass goes as with any withheld read, unless it composes
m0 behind a summary and the question of that composition succeeds.
These facts join where m0 is shorter than 256 KiB with them. From there on the pass goes as it does for a session that has
none: a composition leaves them out, and a summary that can stand behind the m0 of before does. A pass that composes
m0 more than once puts one serve on record, that of the block in its answer. Where the block is there, it is the last
section of m0:
one blank line stands before it, and its closing tag, on a line of its own, ends the text. The user's profile, where a
stored m0 has one, is the section `<user-profile>` at the start of m0, or right behind the `<project-docs>` that m0
starts with. This build can serve that section from a stored m0 but composes none. The profile's rows that an earlier
build stored stay in the store and are read by nothing. The text in these three sections is escaped, a
blank line follows the documents and the profile where present, and a covered system
message further on can quote every tag. The Pi plugin reads the profile and the memory by these places, and writes m0
without the two into Pi's session file when it folds. A mask over a secret can take the end of a section along, or its
beginning. Where the documents or the profile does not end and a tag of the profile stands in m0, the plugin writes nothing, and
neither where m0 ends as the memory does and has no beginning of one, or where m0 is one placeholder, as the store keeps
it for a text that no scan could read. What an earlier build wrote into that file stays there. The scan of one summary
can give up as well. Then the placeholder, escaped as `&lt;REDACTED:secret&gt;`, stands below its heading, with at most
the line of what later summaries correct behind it. Where a response has a `boundary`, both plugins decline the pass if
m0 or m1 is that placeholder or has it below each heading, if the `<session-history>` of m0 opens and does not close, or
if m1 can hold summaries that it does not tell, as below. The OpenCode plugin takes the response as it is where the
harness's own messages are too long for the model. Where m1 is one placeholder, neither plugin sends `transform.ack` or
`transform.nack` for its `note_deliveries`. The `<session-history>` of m0 holds the summaries that the history budget
leaves room for. Where it leaves out one or more that the response's `boundary` covers, its first line names their
messages: `Messages 1-330 have no summary here.` Up to three ranges are named, joined by `, ` and ` and `. Of more it
names the first, the last and the count of those between. A range goes from the first message of the first summary that
is left out to the last of the last one beside it. An archive has no summary and is named too. The budget counts the
line and never drops it. Where every stored summary is shown there is no such line, and m1 has none. The summaries that
a pass serves behind the ones in m0 stand in the next message, m1, and the response's `boundary` covers them too. That
text begins with `<session-history-since>` on a line of its own. Then come `<memory-updates>`, where the new summaries
correct a value in m0, and `<new-history_segments>`, each closed on a line of its own, then any stored
`<new-user-profile>` delta and any notes. The daemon escapes the corrections in `<memory-updates>`, the titles and bodies of the summaries in
`<new-history_segments>`, and the content, condition and ready reason it writes into `<new-notes>`. An m1 that an earlier
build rendered can hold a note whose text is not escaped, with the same tags in it. So the plugins read the two at
their places alone, and take a closing tag for theirs only where what m1 has
there follows it: the opening of `<new-history_segments>` behind `<memory-updates>`, and behind that block the changed
profile, the notes or the end of m1. The Pi plugin writes m1 up to the closing tag of `<new-history_segments>` behind m0
into Pi's session file, and nothing of an m1 without that block. Where one of the two does not end, or m1 is one
placeholder or has it below each heading, m1 can hold summaries that this text would not tell, and the plugin writes
neither m0 nor m1. Each summary in m0 and in that block begins with a line `## <first>-<last> · `, the numbers of its
messages, and the daemon indents such a line inside one. By these numbers the plugin finds a text of an earlier build in
the session file that lacks a summary, and writes it once more. A change of the block's revision is a project-memory
epoch. Under native fold authority, a `pi` or `opencode-aisdk` pass whose m0 was composed from a served read keeps that
m0 as composed across an epoch while memory stays injected, the session stays in the project m0 was composed for, and
the pass's own read still shows every line m0's block rendered for a stored object. The `HARD` that composes m0 records
that inventory with it: the project and a digest of each such line. A line's digest covers its category, its object id
and its text as the read hands it to the budget's trim, with every lead, contest, quoted report, replacement and day in
it and the words that say it is kept for the route's principal alone; a `NAMED_FILES` line's digest covers its path
alone. A synthetic line such as `ALSO_IN_MEMORY`, `CHANGED_SINCE_STATED` or
`CHANGED_DOCS` enters none of it. The read shows a line while a line it hands the trim has the same digest, whether or
not the budget keeps it, so anything a line shows rebuilds m0 when it changes: a correction, a contest, a withdrawal
of the fact or of
the report it quotes, and a kernel restore that changes the line. A statement's recorded minute is outside the proof: a
read dates the user's statements only while it lists a file, so in a held m0 a statement's minute may be missing, or
stand as it did, until the next `HARD`, and its value moves only with a restore. The proof leaves out each trailing
minute of a statement, so a restore that changes only a minute at the end of the statement's own text leaves the line's
digest unchanged unless a contest or replacement mark follows it in the text the digest takes. The digest takes a
statement's text followed by any contest or replacement mark as one text, so a restore that changes only the division
of those bytes between the statement's own text and such a mark leaves the line's digest unchanged. A file is
held by its path while its records are eligible, whatever its place among the eight lines a read lists: another
session's record of it is unhidden at normal sensitivity within the read's caps, the path is among the 32 the read
checks, and it names a regular file of the project. A newer use of a listed file therefore keeps m0, whose line keeps
the session count, last-use day and last-change clause it was composed with until its next `HARD`. Every pass with an
available read checks a listed inventory against that read, whether or not the block's revision moved. The component
reads of one read share its pinned commit, and a kernel restore that completes between them withholds the read; a daemon
restart, whose reopened kernel shows m0's lines, keeps m0. A withheld read is no change for an m0 that holds no kernel
memory. The first pass that keeps m0 across a changed revision or a pending state-sync epoch answers
`project_memory_epoch: "held"` (Section 7.10.5). The hold keeps m0's bytes, and a `SOFT` of another cause still
refreshes m1. A hold queues nothing: the next `HARD`, such as one of a render-configuration change, the idle TTL, or the
first render after a fold-authority change resets the session, shows what its own read selects. A memory that another
session adds while m0 is held reaches this session at that next `HARD`. Turning memory off by a route's configuration, a
move to another project, a withheld read of an m0 that holds kernel memory, and an inventory line the pass's read does
not show, such as a fact the read's caps push out or a file line of a read that cannot open the project root, rebuild m0
at the next pass as `HARD`, with `materialize_reason` `project_memory_epoch` unless a cause of higher priority names it.
A pass that is not refused under Section 7.2 and differs from the pass that composed m0 in the principal its route names
(including a change to or from none) rebuilds m0 in the same way under either fold authority, also where its read shows
every line of m0; where memory is not injected and m0 was composed from no read, it changes nothing, and a pass that
must defer the `HARD` serves m0 without its `<project-memory>` block and answers no `project_memory`.
A pass that carries `memory_enabled` as `false` (Section 7.10.3) turns memory off at that pass: it rebuilds m0 without
memory as `HARD` for the same reason, and a later pass that carries `false` meets that m0 and rebuilds nothing for it.
On a route whose memory is on, a pass that carries `true`, or no member, behind one that carried `false` meets an m0
that holds no memory and was composed from no read: while automatic injection is on, the first such pass whose read is
served rebuilds m0 as `HARD` with the project's memory, and a withheld read leaves m0 as it is until then. The first
pass of a route opened with memory on does the same behind a route of the session opened with memory off. An m0 with no
readable inventory, such as one a build before the inventory composed or one an earlier build stored, rebuilds once at
the next pass on every additive profile, and under Eidnara fold authority at the next pass that may fold, and that
`HARD` records a readable inventory. An inventory past 256 KiB, or one
that lists an item and whose core would pass the 512 KiB that a lineage copy scans the whole core under after a `HARD`
or a `SOFT`, is recorded as oversized: such an m0 holds no epoch and rebuilds at the first one, or at the next pass if
it had already held one. A pending state-sync epoch waits for an available read. Every other profile, and a session
under Eidnara fold authority, rebuilds m0 at the first pass that observes an epoch. The agent guidance says that a line
of the block which opens with a `mem_` id names an `eidnara_memory` handle, and that a line which opens with a number
names none and `eidnara_search` on a few distinctive words of that entry returns the matching entries with their ids, to
confirm before using one. The lasting facts judged `episode` are selected after the other lasting facts, each group
newest first, and a fact with no judgement or judged `standing` keeps its place among the others; the rendered order of
the selected facts is the same either way. A block that holds every lasting fact is the same with and without
judgements. Under a budget that leaves a lasting fact out, a judgement written between two passes can change which facts
the later pass selects, and with them the block's revision. A judgement is one labeled decision of kind `standing_mark`
in the Kernel domain `block-order`, scoped as its memory is, or to the route's principal where a route that
names one finds the memory gone, with source kind `block_order_judge`, whose summary is the
fact's id and whose rationale holds `source` (`block_order`), `mark` (`standing` or `episode`), and `model`. Its id is
`bom_` and 32 hexadecimal digits derived from the project and the fact's id, its decision id has the prefix `bod_`, and
it is no handle of `eidnara_memory`. A judgement is written once: a fact that holds one keeps it, and a fact that
replaces another inherits none and is asked about under the rules of the capture section. A pass reads the newest rows
of the domain under the read's row and byte bounds at the commit it reads the facts at, takes a judgement from each that
carries the source kind `block_order_judge`, and a failed read of them withholds the composition. The domain's own row
takes the id `domain:block-order`. In a store where another row holds that id, which a caller could write before the id
was reserved, it takes the first of `bor_0` to `bor_7` that the registry holds no row for, live or invalidated. A store
that holds no live row of the domain and a row under every one of the nine ids refuses each write of judgements, and the
run that asked ends with nothing recorded. A store that holds another decision under the decision id of a judgement,
which a caller could store before the `bod_` prefix was reserved, refuses the write of each reply that names that fact:
the run ends at that reply, and the writes of its earlier replies stay. The daemon alone writes and changes the domain,
including when it takes rows in an `erase_project` (Section 7.17):
a `kernel.commit` operation that names `block-order`, that writes a new row under the id prefixes `bom_`, `bod_`, or
`bor_` or the id `domain:block-order`, or that replaces, retires, or marks one of the domain's rows in the bound
project, is refused as `invalid_input` (an operation that reaches its target lookup answers `not_found` for a target in
another project, as for an absent one), and so is a `kernel.artifact.ingest.begin` whose artifact's object id is one of
those ids, or whose artifact names the domain or the source kind `block_order_judge`. The search projection publishes
none of the records, and a `kernel.read` page returns them with `domain_id` `block-order`. A block's last line, before
its closing tag, is fixed and holds two sentences. The first says that the lines above it are a partial record of the
project's sessions, that they hold what was said or recorded there, and that conventions kept in the repository's files
stay in those files. The second says that where a line above and a file of the project disagree, neither outranks the
other, and asks the model to tell the user of the disagreement before it acts on either. The line is charged to the
budget with the block's tags. The summarizer's prompt carries a block of the facts its read selected (below) and no such
line. A session replays the m0 an earlier build composed, whose last line can hold the first sentence alone, until its
next recomposition, and a block that recomposition composes ends with the line.
A line of a fact or of work in progress opens with its
handle (the fact's id or its number in the block), then any contest, replacement or recorded-time mark, then a colon and
a space. For a fact or work in progress kept for the route's principal alone, the daemon puts `(for this user alone)`
and a space before the text after the colon; the words in parentheses are no part of the stored text, and the budget
charges them. A line of `CHANGED_SINCE_STATED` is no line of a fact, and neither of these two sentences speaks of it.
A build whose numbered block is on (the daemon's `NUMBERED_BLOCK`, off in this build; no
configuration tier sets it) gives a session bound under the `pi` or `opencode` harness, whose plugin registers
`eidnara_search` over project memory, a block whose such line opens with its number in the block instead, counted from 1
in the order the block renders those lines, and a `NAMED_FILES`, `ALSO_IN_MEMORY`, `CHANGED_DOCS` or
`CHANGED_SINCE_STATED` line takes none. The
last line then adds one sentence: the number counts the block's entries and is no memory id, `eidnara_search` on an entry's words
returns the entries that match with their ids, and an id written inside a line, such as the one a contest names, names
another memory. The budget charges each numbered line its mark and its text without the number, its line break apart, and
the tokens of the number k for the k-th such line it admits; the block numbers those lines 1 to their count in its own order, so
the numbers it renders are the numbers it charged. The frame is charged with the added sentence. A numbered block writes
no id, so its trim also admits a row only while the ids of the rows it serves, each with 32 bytes of overhead, stay
within 512 KiB together, the bytes a block of ids could hold; a row past that is skipped before its tokens are charged
and stays out of the block and the served set. The handle enters the block's revision, which digests a numbered row's id
apart from its mark and text, so a `NUMBERED_BLOCK` that differs between two builds is an epoch (above) at the first pass of the
later build. A session of another harness, such as a host that serves only the daemon's tool facade, whose
`eidnara_search` reads session history and notes, keeps the ids. Ids are unchanged everywhere else: the served set,
use-outcome records, judging, and search. The summarizer's block renders the handle of the read that chose its facts,
the pass's read or the summarizer's own facts-only read under the same handle, so it is no longer than the trim allowed
for; the summarizer names no memory by its id. A numbered block's own last line says where the ids are. A session's own
facts are judged before the bounds of the newest 8,192 facts and 8 MiB apply, so they take no place from another
session's facts. The read loads at most eight pages of that size, the payloads of up to 64 MiB of a session's own newer
facts and of work in progress past its bounds (below); past that it stops, keeps the facts it had selected, and leaves
the older facts out of the block. A fact whose stored payload alone passes 8 MiB is left unloaded and ends the read the
same way. The block's first element, when the project has a beginning and a governed markdown file committed after it,
is
`<CHANGED_DOCS note="Documents committed after this project began. This memory holds none of their text. A line stays after the document is read. Open one before writing code it may govern.">`:
at most three paths, newest commit first, each the path and the day of that commit, and none of the file's text. A path
is a markdown file at the repository root or one level under `docs/`, whose name the named-file recorder would store as
written and that passes the named-file path check below. One compose reads at most 256 entries of the root and of
`docs/` and asks history about the 56 such paths changed on disk last (a checkout or a pull sets that time; ties by
path), so a document past either cap is not listed. Where the route reads no memory row and no named-file row,
nothing is listed; the beginning is the oldest such row, and this build writes none. A read of the file does not clear
the line. The next element, `<NAMED_FILES note="...">`, lists project files that a message of the user named and the
agent then used. Each
transform pass of a primary Pi session whose configuration permits memory capture, and whose request carries the empty
`working_directory` (the session works in the project root), is observed before its window is resolved. The observation
reads the last message of the user and the rows after it. A message of the user is a row that Pi gives the user role: a
prompt the user types, a template the user invokes, or a prompt an extension sends in the user's name; the daemon's own
synthetic and summary rows, which another harness's window can hold under the user role, are none. The rows before that
message show nothing, since a fork copies its parent's rows into a session of another id. A window that a suffix follows
(Section 7.10.3) shows nothing either: its last message of the user is not the session's last. A message whose text
parts hold more than 64 KiB together names no file. A text part names files when it is text someone typed, by one of the
tests the summarizer's lift evidence applies to a user message (that evidence also reads the row's `userTyped` and
`typedLine`, neither of which the recorder reads): a part that opens with a marker the transform reads as injected by a
plugin, such as `[SYSTEM DIRECTIVE:` or a whole `<system-reminder>` element, and the text the Pi codec gives a bash
execution, name nothing and count toward the 64 KiB. A prompt an extension sends with no such marker reads as the
user's. Each typed text part is read up to its first `<` that an ASCII letter or a `/` follows, where a tag opens: a
block another writer adds to a message, such as an attached file or a hint, opens with a tag, so the text after it, the
sender's included, names no file. From that text the daemon takes the runs of ASCII letters, digits, and `._-/+@` that
hold a `.` or a `/` once the periods that end them are dropped, and reads the first 32 distinct ones, each as one path:
the run as written, or, for a run that opens with Pi's file-reference mark `@`, the run without that one character, as
Pi's `read` opens it, so `@docs/a.md` names `docs/a.md` and `@@scope/pkg.json` names `@scope/pkg.json`. A path is held
relative to the project root: a relative path is taken without its leading `./` marks, an absolute path that opens with
the root as the daemon spells it and one `/`, which a root that ends with `/` supplies itself, as the root `/` does, is
taken relative to it, and the result names a file when it is at most 256 bytes of those characters and passes the
confined-path rules (at most 16 components, none of them empty, `.`, `..`, or `.git` or `.eidnara` in any letter case).
The daemon normalizes nothing, and a `read` argument that holds another character names no file, so a root spelled with
another character admits relative paths alone. A call after the message uses a named file when it is a call of Pi's
`read` whose `path` argument, read without one leading `@` as Pi opens it, names the file, or a call of Pi's `bash`
whose `command` names the file in one of its first 256 such runs, read as written with their periods, and when the
call's id is the id of no other call after the message and of exactly one result, which follows the call, is text, JSON,
or content that carries no error, and whose Pi row states the outcome: its `isError` is the boolean `false` and its
`content` is an array. A result whose row holds no `isError`, or one of another type, shows no use. The Pi codec decodes
such a row as a result that carries no error, as text or as content by what its `content` holds, so the window holds it
as it holds any result. A call that stands in a transient answer (below) shows no use either. An id here is the one the row itself holds, item suffix included: a call part's string `id`,
else its string `callId`, and a result row's string `toolCallId`. A call or a result whose row holds no such string
shows no use; the window holds it under an id the codec makes, subject to the tool pairing rule of Section 7.10. The
`bash` match is one of spelling: a path the command line names in a comment, or after a `cd`, matches as the same path
elsewhere in the line does. A file the turn also edits is used the same way. When the pass's transform has succeeded,
the first eight observed paths that the daemon does not hold as recorded for the session, that are regular files beneath
the project root, reached through no symbolic link or mount point, and that the Kernel's durable-text redaction leaves
as written, are offered to a tracked background write that the reply does not wait for, which takes them except in the
cases named below. The same path check applies when recording a named file, choosing a previously recorded file for the
block, reading its last-change time, and reading a file for `CHANGED_DOCS`. If `openat2` returns `ENOSYS`, `EPERM`,
`EINVAL`, or `EOPNOTSUPP`, the fallback considers only regular files directly in the project root. It needs the daemon
host's trusted kernel procfs view of the calling thread to establish that the file is on the root descriptor's mount. It
refuses symbolic links, reads only the held inode, and withholds a file whose confinement it cannot establish. A pass
whose transform the daemon refuses offers nothing. Each path is recorded once for the session: one labeled decision of
kind `named_file_use` in the Kernel domain `named-files`, with source kind `named_file_recorder`. Its summary is the
path, and its rationale holds `source` (`named_file_use`), `session`, and `used_ms`, the time of the pass. On a route
that names a principal, the daemon keeps the decision for that principal alone (Section 7.2), with the principal's name
as its `author` and its `applies_to`. On a route that names none, the daemon keeps the decision for the project, and the
decision holds neither member. Its id derives from the project, the route's principal where it names one, the session,
and the path, so a second write replays the first and leaves its time. A record that an earlier build wrote, or that was
written on a route that named no principal, stays the project's. If a later pass of the same session id shows the same
use on a route that names a principal, it records the path once more, for that principal alone. In a session that a
route naming another principal has served, or for which such a route is open, a pass records no use. A session records
64 distinct paths at most while the daemon holds its recorded paths, which it does for the 256 sessions that recorded a
path last and until it restarts; a path the store already holds for the session then takes one of a pass's eight places
once more, and its write replays. Routes of one session id can name different principals, or none. The daemon holds and
counts these paths for each principal, and for the routes that name none, as for a session of its own. Each has 64 paths
of its own and counts as one of the 256 sessions. At most four passes' records are written at once, a write
that waits for its turn among them. A write that finds the Kernel ready takes the gate that capture's publications and
`session.delete` take. Once it holds the gate, the paths of the pass share one five-second deadline for the Kernel's
writer and are committed one by one: a path whose commit that deadline ends or the Kernel refuses stays unrecorded, the
paths committed before it stay recorded, and the paths after it are tried under the same deadline. A pass that finds
four being written, a pass observed before a `session.delete` that passes the check under the capture gate and that its
write follows, also when that delete ends partway, a session id or a principal's name that the redaction would rewrite,
a project root that cannot be opened, a Kernel that is unavailable, and a daemon that is shutting down record nothing; a
later pass that shows the same use is observed and written under the same rules. The records hold no text of a file. The
domain's own row takes the id `domain:named-files`. In a store where
another row holds that id, which a caller could write before the id was reserved, it takes the first of `nfd_0` to
`nfd_7` that the registry holds no row for, live or invalidated; the older rows stay as they are, the records name the
domain by `named-files` whichever id its row has, and a store that holds no live row of the domain and a row under every
one of the nine ids refuses each named-file write. The daemon alone writes and changes the domain, including when it
takes rows in an `erase_project` (Section 7.17): a `kernel.commit`
operation that names `named-files`, that writes a row under the id prefixes `nfu_`, `dnf_`, or `nfd_`, the id
`domain:named-files`, or an id under the attestation verifier's prefixes (`verattest:`, `verattestdec:`, `verwitness:`,
`verwitnessobj:`), or that replaces, retires, or marks one of the domain's rows in the bound project, is refused as
`invalid_input` (an operation that reaches its target lookup answers `not_found` for a target in another project, as for
an absent one), and so is a `kernel.artifact.ingest.begin` whose artifact's object id is one of those ids, or whose
artifact names the domain, the source kind `named_file_recorder`, or the verifier's source kind `verifier`; a path
leaves the element a pass composes when its file does, and a pass that serves the m0 of an earlier pass serves that
pass's element. The search projection publishes none of the records, so `eidnara_search` ranks none, and a `kernel.read`
page returns them with `domain_id` `named-files`. A pass reads the newest records that are kept for its route's
principal, or for the project on a route that names none, under the read's row and byte bounds, counts the ones the
recorder wrote, leaves out the reading session's own, groups them by path, orders the paths by the
number of sessions that used each, then by the last use, then by path, looks for the files of the first 32, and lists up
to eight that pass the named-file path check at that moment, so a path enters a block only while its file exists; a read
its bounds cut short marks the composition truncated. A line is
`<path> (the agent used it in <n> earlier session(s), last on <date>; last changed <time>)`, the date being the UTC day
of `used_ms`; it carries no id, and the record's id is no handle of `eidnara_memory`. The clause after `; last changed`
says when the file last changed, as the composing pass reads it. The pass reads the file through one descriptor: its
status and, when it holds at most 256 KiB, its bytes, with one byte more that shows a file that grew, and its status
again; a larger file is read no further than its first status. A reading whose two statuses differ in inode, link count,
size, or modification or change time, or whose bytes are not as many as the status states, is taken once more; a write
that leaves all of those as they were goes unseen. A file whose bytes no reading holds whole, one that does not open for
reading or whose reading failed that comparison twice, keeps its line with the modification time of one status taken
then, and a path that then names no regular file has no line. These reads of the listed files have no deadline, as the
pass's reads of the project's documents have none. When the project root is the work tree of the SHA-1 Git repository
that opens there, HEAD names a commit, and the tree of that commit holds a regular or executable blob at the path that
the file's bytes hash to, the clause is the committer time of the commit that gave the file those bytes, as a UTC minute
(`2026-03-01T09:30Z`): the walk goes from HEAD to the first parent that holds the same blob, as `git log` simplifies the
history of one file, and ends at the commit none of whose parents holds it. A walk reads at most 256 parents. A walk
that would read a 257th, and one that meets a tree of HEAD's commit, a parent commit, or a parent's tree that it cannot
read whole, as a shallow clone has, gives no time, and the clause reads `at a time the read history does not show`; a
commit whose committer line states no time that parses is one the walk cannot read. Any other file reads
`<time> on disk`, the modification time its reading took: a file HEAD holds no blob for, a file edited since its commit,
a larger file, a file whose bytes no reading held whole, a file whose checkout filters change its bytes, and a file of a
project whose root is the work tree of no repository that opens there (a directory beneath a repository's root, and the
root of a repository whose configuration names another work tree, among them) or whose HEAD names no commit the read
takes. The commit time is chosen over the modification time because a clone or a checkout writes the file anew and
leaves the commit time as it is; both times are shown as their sources hold them, a time ahead of the daemon's clock
included, and a time outside the years 0000 to 9999 reads `at an unknown time`. No pass reads the repository. One thread
of the daemon, the reader, takes every pass's question and keeps the answers, and reads no repository itself: for each
question a worker thread reads HEAD as capture's head observation reads it, checks that the repository's work tree is
the directory the pass opened, and reads each commit and tree through the attestation verifier's object reader, which
takes an object only when its bytes hash to its id. A worker reads the repository's own files (HEAD, references,
configuration, and object and pack files) as those two readers read them for capture and for verification, with the
bounds and the file mappings they have there: a file of the repository that is truncated while it is mapped raises
`SIGBUS` in the daemon, as it does during capture's read. What this design bounds is the parents of a walk, the time a
worker works for a pass, the workers left waiting on a read, and the answers kept. A pass waits at most half a second
for its answers in all, in its first unit and holding that unit: the `NAMED_FILES` ask and the `CHANGED_DOCS` ask of one
pass share one deadline, started at the first real question, and the second waits only for what is left. The pass then
shows the files' modification times. The reader takes up no question whose pass has stopped waiting. Its worker works on
the question until half a second after its pass stops waiting, so a walk that needs longer than the wait settles for the
next pass: it checks that time before it opens the repository and before each object it reads, and gives each file's
walk an equal share of the time left, so a walk that time ends dates nothing and leaves the files after it their own
time. The reader waits for the worker a quarter second past that and then takes the worker's answers in. None of these
times cancels a repository call that blocks: a worker held by one, as a pipe where `HEAD`, a loose reference, or a
linked work tree's HEAD should be holds it, or a file system that stops answering, is left parked in the read, and what
it finds when the read returns is dropped. A root with a parked worker gets no worker, and its questions are answered
with no commit time, until the worker returns; while four workers are parked, no root gets one, so at most four workers
exist at once and the daemon holds at most five such threads with the reader. A worker's heap is declared as an
estimate, not a bound: four times the object allocation limit for the object it reads and its decode, and 64 KiB for the
repository's metadata. gix limits each object and nothing in aggregate, so the parser's vectors, the decode buffers of a
pack and of the fallback store, delta tables, repository freelists, a second repository a walk or a resize opens, and
the metadata (its parsed configuration, its HEAD and reference text, its alternates and pack lists) grow with the
repository with no byte cap, as they did for the daemon's single history reader of earlier builds; a repository whose
content needs more holds more than its estimate while its worker runs or stays parked. Four questions wait in a queue
beside the one the reader works on, a pass that finds the queue full asks nothing, and the reader takes one question at
a time: from the moment it starts a worker that blocks, it waits for it up to a second and a quarter (the pass's half
second, the worker's half second, and the quarter second), and in that time a pass of another root can spend its own
wait in the queue and show modification times; a later pass of that root is read. The reader keeps the answers that a
HEAD settles, which are a commit time, a path HEAD holds other bytes or nothing for, and a walk the parent bound ended,
for the path and the blob, for the 64 project roots answered at a HEAD commit last and 64 paths of each, while the root
is the same directory at the same HEAD commit; an answer an unreadable object gave is read again. A question at an
unchanged HEAD therefore costs its worker the read of HEAD and of the work tree's identity, and a walk for each path and
blob no answer is kept for, and a HEAD that moved is read anew. The block's revision reads a line up to
`; last changed`, and the budget charges every line up to there and then for one fixed clause, the form of the most
tokens, so an edit or a commit of a listed file changes neither the rows a budget admits nor the revision, and folds no
m0; the line a session holds is the one its last composition read. When the read lists a file, each fact that capture
stored as the user's statement takes ` [<time>]` behind its line's handle, the UTC minute of the commit that first
recorded the statement, read from the commit log in one query for the pass; a fact of the session's own that stands in
the block behind a summary (above) takes none. Capture records a statement after the user made it, so the
statement was made at that minute or before it, and a statement the user repeats later keeps the time of its first
record; a time outside the years 0000 to 9999 reads `[at an unknown time]`. A line with a contest or replacement mark
takes no recorded-time mark, even when the first date reads `stated unknown date`. An otherwise unmarked statement whose
first commit has no time in the log or is later than the commit that wrote its row keeps its line without a mark,
including its two spans when its rationale holds a `lead`. The facts take their recorded-time marks even when the budget
admits no line of `NAMED_FILES`, and `eidnara_search` shows no such mark. A summarizer that fires on a pass whose read serves it
holds the facts as that read rendered them, the times and the contest marks included; a summarizer read that no pass
read serves lists no file and so carries no such time. The daemon's clock dates a record and a committer's clock dates a
commit, so two machines whose clocks disagree can order a record and a commit made within that disagreement the other
way. The element is charged first, to an eighth of `memory.injection_budget_tokens`: it holds the longest leading run of
the lines that fits that share with its tags, the other facts are then selected against the rest of the budget, and the
element is absent when no line fits. Its `note` says that a message of the user named the files, that the agent read
them or named them in a command it ran, that the paths are relative to the project root, that each file existed when the
block was composed, that memory holds none of their content, that a line ends with when the file last changed, which is
its last commit's time or, marked on disk, its modification time, which a checkout also sets, that a time in brackets
behind a `User stated` line's handle is when it was recorded, at or after the user made it, and what the times order: a
statement made after a file's last change is newer than the file, and a file committed after a statement was recorded is
newer than the statement in the lines changed since then. A pass that re-renders m0 composes the element anew; a pass
that serves the m0 of an earlier pass serves that pass's list. The block the summarizer's prompt carries holds no
`NAMED_FILES` element: a summarizer that fires on a pass whose read serves it holds the facts that read selected beside
the element, and a summarizer read that no pass read serves, the wrapup's among them, selects the facts with no share of
the budget set aside for files. Live work in progress renders after the categories in one element,
`<CURRENT_WORK note="...">`, whose `note` states that its lines are work the user left open in earlier sessions that no
later statement of the user ended, that they set no standing rule, and that the repository shows whether one is
finished; its lines are newest first by the commit that first recorded each statement, so a contest, which supersedes
the fact it marks, leaves a statement's place among the statements of other commits that the read returned as it was;
statements of one commit are in fact-id order, which follows the fact's current id. A contested line of it is rendered
as any contested statement is. The read counts work in progress against bounds of its own, a quarter of the read's row
and byte bounds, each rounded down and the row bound at least one, taken in the read's order, which is by the commit
that wrote each fact's current row, so the other facts keep the whole of the read's row and byte bounds, and they are
selected first, against the token budget the `NAMED_FILES` element left. The read ends for a session when one of the
other facts is refused at those bounds, so the element holds work in progress the read judged before that fact, and the
eight-page limit above counts every fact the read judges, work in progress past its bounds among them. The element then
takes the newest live work in progress, in order, until one statement exceeds the element's budget, which is the smaller
of a quarter of `memory.injection_budget_tokens` and the tokens the other facts left; that statement and every older one
are left out, so the element holds one unbroken newest run and older work in progress leaves the block as newer work is
stated. The share is a quarter for two reasons. The element has to hold a statement of the largest size capture stores,
2,048 bytes, which is about 700 tokens when the statement is paths and identifiers at three bytes a token, with room for
a few sentence-sized statements beside it; an eighth of the default 4,000 tokens holds less than that one statement. And
work in progress is short-lived text that a later session may find finished, so it is held to a minor part of the block
however little else the block holds: a half would let it reach 2,000 tokens of every request at the default budget. A
selection that leaves out one of the other facts or live work in progress is made again against the budget less the
charge of one more element, `<ALSO_IN_MEMORY note="...">`: its tags and both of its lines, each charged as the selection
charges a line. The files, the other facts, and the work in progress are selected against that smaller budget by the
rules above, the eighth and the quarter taken of it, and the element follows them as the last element of the block
but for `CHANGED_SINCE_STATED`, so the element is paid for inside `memory.injection_budget_tokens`. Its `note` states
that the memory holds entries the
block leaves out for room and that `eidnara_search` returns them. The element holds the line
`further statements of the user` when the second selection left out one of the other facts and the line
`further work the user left open` when it left out work in progress, in that order. A line of it carries no id: it names
no stored object and is no handle of `eidnara_memory`. A second selection that admits no file, no fact, and no work in
progress delivers the block selected against the whole budget, which carries no element. A second selection that leaves
out none of the other facts and no work in progress is delivered as selected and carries no element; it arises only when
the smaller eighth holds fewer file lines than the first selection's. The element's lines enter the block's revision in
their order, and the served set a use-outcome record names leaves them out. A block that gains the element, loses it, or
changes its lines is therefore a block of another revision, which the passes act on as on any other change of the
block's revision; a block delivered as the first selection, with its rows as before and no element, keeps its revision.
The note's statement about `eidnara_search` holds where the tool of that name searches the project's memory, as the tool
of the Pi and OpenCode plugins does; the daemon's facade of that name searches history segments and notes. The
summarizer's block carries the element its read composed, as its last element or its only one. A block that leaves out
none of the other facts and no work in progress holds no such element. The extractor's reference memories are ranked
from two bounded reads at one snapshot: the newest facts on `explicit_search`, and the facts served on `auto_inject` in
the plain newest window and in the delivery of each session whose messages the batch holds; a fact older than every
window is not offered. At no failure stage is a row selected as a reference memory if the scan for secrets changes its stored object id or cannot read it. A user message may correct earlier facts, and only the user's statement may replace a fact served
on `auto_inject`: its fact supersedes the captured fact it `replaces` (which must share its category and at least one
content word), retires each further fact it names in `also_replaces` (each must share the replaced fact's category and
at least half of its distinct content words, of which it must have at least one;
a content word is a run of letters and digits of three or more characters, or of two that hold a digit, other than common English function words; a stretch of Japanese or Chinese letters (kana, bopomofo, an ideograph, or a mark that repeats one), which are written with no space between two words, is no part of such a run and ends the run beside it, and in its place each pair of its neighbouring letters is a content word, less the pairs of hiragana alone, so one such letter by itself gives none; Thai, Lao, Khmer and Burmese text, which is written so too, gives its runs as other text does) and a
replaced memory the host memory tool wrote, and retires the statement record of each fact it removes; no surface serves
a superseded or retired fact. When a capture-owned fact that a correction supersedes or retires, as its `replaces`
target or one of its `also_replaces` targets, names a memory under `restates`, that memory is retired with it if it is
live, belongs to the project, was written by capture or the host memory tool, is not served as approved on
`explicit_search`, has no current `rejected` or `quarantined` mark of its own, and states the replaced fact: each of the
two holds at least half of the other's distinct content words. A memory that holds the fact among several others is
kept, and one with a few more words is retired whole.
On a route that names a principal, no correction, ending or contest that capture makes changes a memory that stands under the project alone: what capture writes stands under the principal beside it.
On such a route a `supersede_decision` or a `retire_decision` of `kernel.commit` that names a memory standing under the project alone answers `invalid:admission_policy`, unless that memory's `source_id` is `eidnara_memory`, the host memory tool's lineage, and so does a `disposition` on a memory standing under the project alone whose resolved taint class is not `user_inferred` (below). An operation of the three that is applied changes the memory for every route of the project, whatever principal the route names, or none. An `erase_decision` and a `review.accept` (Section 7.8) are not held to this rule. The `source_id` and the source kind are a caller's words, so the rule keeps an agent from changing the project's memory by mistake and is no boundary.
The extractor is offered at most 64 reference memories. In this
comparison build, the private daemon constant `COMPACT_CAPTURE_REFERENCES` is true. No runtime setting or Cargo feature
selects the encoding. The daemon selects and trims the same reference set as the canonical build and may send `m1`,
`m2`, and so on as the reference memories' `id` strings instead of their object ids. A model names those ids in
`replaces`, `also_replaces`, `contests` and `duplicate_of` as usual. The rows keep their order, category, text and
policy flags. The canonical ids, source revisions and creation commit numbers stay with the daemon. An ordinal names a
row only in the work item of the lease being answered. A submission for an expired or different lease cannot use a later
lease's map. Only the offered ordinal strings name targets in a compact reply. Other strings are unknown targets,
subject to the usual link checks below. Accepted links are restored to canonical ids before freezing the plan; later
publication checks the original revision fences and never resolves an ordinal again. If a redacted source message or an
offered row's content contains an offered object id or proposed ordinal verbatim, the daemon keeps the canonical form
for the entire request. A literal name in the text then cannot acquire a new meaning from an ordinal. This check
involves only the selected references; it does not look up other objects. The daemon also retains the canonical form for
an empty set, if an offered id collides with an ordinal, or if encoding would not shrink the prompt. At issue, each
offered object id as a JSON string must fit one of 384 equal shares, or the entire request keeps canonical ids. Together
the shares take at most one output budget (128 KiB) and no more than the 512 KiB plan limit minus the canonical prompt,
128 KiB for metadata, and two copies of each possible quotation. For each copy the daemon reserves the smaller of the
source's raw byte length and the 2,048-byte quotation limit, plus all of the source's JSON escape overhead and both
string delimiters. It uses the largest such charge among the batch's sources. This reserve covers the extraction before
optional failure lines and pasted blocks. The store still checks the actual size and secrets at freeze. No nonce or
lease token enters the model text. The system instructions, source message ids, work envelope and durable plan format
are unchanged.

The daemon reads `retention.transient_tools` from the user's own configuration when the route binds; it ignores a
project value with a warning, and each plugin strips it from the project tier before merging. The setting takes up to
64 tool names as the harness reports them or prefixes ending in a single `*`, matched byte for byte; if the key is
absent the list is empty. A tool that the list names is a transient tool of the route. The daemon matches the name on
the result itself, not the name on the call it answers. On a route that lists any tool, the daemon also checks
`nestedCalls` when a Pi result carries it. If `complete` is not `true`, `calls` is not an array, or any entry lacks a
string `name`, has the name `""` or `"tool"`, or names a tool the list matches, the result is transient as if the list
named the tool on this result. Where the `native_messages` row of a transient result in the window names an absolute path as that of the result's whole output, the result of a later call in that window is a transient result too if a string value at any depth of the call's arguments contains that path byte for byte. While the route lists any tool, or once a pass of this build has withheld something in the session, a result of OpenCode's `task` of which the daemon holds no stored row is a transient result too if the session that the result names still waits for the first answer to a transient result, or if that session's stored state cannot be read. A tool result that a pass has stored as a transient result stays withheld at each later pass that recognizes it, whatever the route's list names then, also where it names nothing. Under an empty list a pass recognizes such a result only if a pass of this build has withheld something under the same `session_id`, or under a `session_id` whose state an earlier pass of this session took over. The exception is a result that this build stored so only because the list could not be read; one that another rule of this paragraph withheld as well is no exception. A committed pass that shows it under a readable list takes it up again, unless it is a transient result under that list; then it is stored as any other is. Its answer is taken up with it where the same pass shows both and shows that the answer answers no other transient result. At a pass whose window does not show its result, an answer that was stored as withheld stays withheld. The output of a `bashExecution` row and what the user types into OpenCode's `question` tool go by the list alone; the result of that `question` call does not. A Pi `bashExecution` row for a shell line the
user runs with `!` names no tool; unless `excludeFromContext` is `true`, the daemon takes its output for a result of
`bash` when applying the route's transient-tool list.
What was read of a file that the user gave with a message is taken for a result of `read` in the same way, by the list
alone: the first answer behind it is a transient answer, and the user's message is none. In a `user` message of OpenCode
it is the `synthetic` text part directly behind a `synthetic` one whose text begins
`Called the Read tool with the following input: `, and the one file part directly behind either, if its `url` begins with
`data:`; a file part whose `mime` is `text/plain` and whose `url` begins so is one at any place, and so is a text part that
holds `true` under `eidnara-attachment` in its `metadata`, from behind its first line. In a `user` message of Pi
whose first text begins with `<file name="/`, it is one place in that text, and the
message's images. The place runs from behind the opening to the `</file>` that closes the block, or the last of the
blocks where others of this form directly follow, without one line feed at each end, but with the one behind the opening
where no line feed stands behind the last block's own; the names of the later files are part
of it. An opening ends with the first line, where that ends with `">`, and else behind the first `">`, which a path with a
line feed has on a later line; with a path of 4,096 bytes or more it opens nothing. Where a line feed stands directly
behind the opening, the next line that is `</file>` and a line feed alone, or `</file>` at the end
of the text, closes a block, and else the first `</file>` at the end of a line; a text whose first block nothing closes
holds no given file, and its message's images stay. In the row and for the History Summarizer,
`[output withheld; bytes=N]` stands for the N bytes of a text part or place that is
not empty, and nothing for a file part or an image. What source capture retains of a Pi message or of such an attachment, and what
`memory.capture` queues of a Pi message, have it too; no other such part of an OpenCode message comes to either. All else
in the message is kept, each typed word with it; only a message typed in Pi's form, or one sent from an editor whose first
line is that of an attachment, is itself read as a given file.
If the value is invalid or the user's file cannot be read
whole, the route treats every tool result as transient, with one warning naming the file and cause, which each
harness's doctor also reports. The daemon writes neither the content nor a digest of a transient result, does not
summarize the output, and publishes neither a captured source nor a failed-command fact from it. Where a list cannot be read, a digest that an earlier pass has stored of an unchanged result or answer stays stored, unless a part of the list that could be read, or another rule, withholds it as well. While Eidnara
holds the session's fold authority, it stores that the result stood in the session, its place and its kind, and can
store its token count; in a session that the harness folds it stores at most its place and its kind.
The History Summarizer is shown the call, the
status, the size and the fixed words that the output was withheld, `<call>; <status>; bytes=N; output withheld`. Source
capture counts each such skip and logs the path alone once per route. The call is kept with its arguments as any call
is, unless the call is part of a transient answer.
A Pi `bashExecution` row whose output is a transient result has no call beside it: the History Summarizer and the
store start from Pi's text with `[output withheld; bytes=N]` in place of the N bytes of nonempty output, leaving
`(no output)` when there is none; the summarizer folds white space in its line, and the store applies its usual
redaction and size bound where it stores a text of that row.

The first assistant answer to a request that carries a transient tool result is transient as a whole, including its
text, reasoning and tool-call arguments. Several results carried in that request make one transient answer; where a
harness records several model steps in one message, the rule follows the step that answers the result. A step that broke
off ahead of the answer, because the provider refused it, the person aborted it or its process ended, is withheld as the
answer is, and the next step is the answer. Where the provider ran the transient tool within a step, what the step says
behind the result is the answer. The daemon neither writes nor summarizes that content, and writes no digest of it, but
for a memory or note write that a call of the answer makes and that Section 7.21 does not refuse. The History Summarizer
is shown `[answer withheld; bytes=N]` in the place of the answer's texts where it holds any, `TC: <tool>` for each of
its calls, and nothing of its reasoning or its media, and source capture publishes no unit of it. A later message that
is not itself withheld is kept as any message is, also where it repeats the content. An answer that first reaches the
daemon in a window that no longer holds the result can be kept as any message is. Where a transient answer makes a to-do
call or a call named `question`, the result is withheld as a transient result even if the harness records it as a later
message, but it does not itself cause another answer to be withheld unless that result is itself a transient result; a typed answer to OpenCode's `question` tool remains eligible for memory under Section 7.9 unless the
route treats `question` as transient. When the tool list is nonempty, invalid or unreadable, or a pass of this build has
withheld something in the session, or the session has lineage on another root or for another person alone, an assistant
fragment sent to `memory.capture` can enter the queue only after a committed pass on a route that names the same
principal, or none where this one names none, classifies its message as durable. Until then the
daemon holds it in memory alone, under a bound in count and in bytes. The hold ends when its route ends or is bound
again, when the memory store's delete of its session commits for its project (Section 7.9), or at a daemon restart. When
it abandons the waiting messages of a project (Section 7.17), `erase_project` drops the project's held fragments on
every route. A repeat offer can replace a fragment; to stay
within its count and byte bounds the hold can shed old unclassified fragments or refuse the arrival. A pass drops a
fragment shown transient, or one shown durable if capture is off, its time excludes it or `memory.capture` would answer
`project_mismatch` for it. Where the queue is full, the store fails or the user's file does not answer in time, a later
pass can retry queueing the held fragment using the durable class an earlier committed pass showed. So a session's last
assistant message is queued only when a later request of the session follows it. A pass that answers `PASSTHROUGH`
classifies no message. A transient fragment is skipped, and `accepted` does not acknowledge durable queueing of a held
or skipped fragment. Neither plugin's search returns a hit from content withheld under this rule or the next.

On a route whose list names a tool, is invalid or cannot be read, and on each route of a session that has withheld something, the daemon withholds the text of the harness's own
summaries even where no listed tool ran. The daemon recognizes Pi's native `message.role` of `compactionSummary` or
`branchSummary`, and OpenCode's native `summary: true` in the message's `info` envelope or in the message itself where
there is no such envelope, whether or not the step finished with `stop`. The daemon writes neither the text nor the
reasoning of such a summary, nor a digest of either. Of one that the native derivation keeps (Section 7.10.3) it stores
the place and the kind, and while Eidnara holds the session's fold authority it can store the token count. Where the
History Summarizer reads text of the summary, it is shown `[harness summary withheld; bytes=N]` once in place of that
text, with `N` the number of bytes of the derived text. Source capture publishes no unit of the summary text. For a
summary that the native derivation keeps, withholding does not itself remove or replace its text in what the daemon
serves to the model. Withholding the summary does not erase a copy already stored or change the harness's own
transcript.

Of the selected reference memories, up to
32 are ranked by BM25 (k1 1.2, b 0.75, over the project's memory summaries)
against each message of the batch on its own, a memory taking its best
score, so the short statement a correction or an observation names ranks
ahead of long memories that share common words with the batch. The first 16
of those places go to facts served on `auto_inject`, ranked among themselves,
so the reports of one topic cannot fill the share a statement needs; the rest
of the 64 are the memories sharing the most of the whole batch's words,
newest first among ties; a summary's attribution label counts for neither
ranking. A reference memory carries `contested: true` when an observation
contests it. A proposal from any
role may name `contests`: at most four reference memories whose value its observation
contradicts without the user changing the fact, each sharing at least one
content word with the quotation. Proposals that capture stores as one fact
contest the first four targets they name between them. A `contests` or `also_replaces` array given
as `null` names no target. A user quotation that keeps its links under the
speaker and place rules (above) and does not meet the
statement rule replaces no fact served on `auto_inject` and takes no
replacement claim: each such target
named in `replaces` or `also_replaces` becomes a contest candidate, and when the
`replaces` target is one, every target of the proposal that the request provided does; the contest check (below) decides which candidates are recorded. Targets that become contests are counted after the contests the proposal names, the `replaces` target before the `also_replaces` targets, and a target past the fourth is released under the rule below: that fact stays as it is served and the proposal records no contest on it. A user statement
whose `replaces` target is released contests that target when the request provided the target and the Kernel
serves it on `auto_inject`, under the contest checks and the contest rule (below), which decide whether the two values are shown as a disagreement;
a target the request did not provide becomes no contest, and neither does a later statement or any target that the rule
for a later statement releases (below). A
user's statement classed `current_work`, `request`, or `status` replaces no fact served
on `auto_inject` except live work in progress:
each other such target it names in `replaces` or `also_replaces` becomes a contest
under the rule above. An exception for one occasion that names a rule, and a
correction the extractor classed as one of those three, leave the rule approved
and show it as contested by the user's newer words when the rule is among the proposal's first four contest targets and the contest is recorded and shown under the contest rule (below); the
exception or correction is stored labeled when its class is `request` or `status`, and when its class is `current_work` and its plan is frozen contesting a fact served on `auto_inject` (above). The frozen batch decides which proposal keeps each contest link; publication records the fact that holds the contest, which is that proposal's fact, the fact it duplicates, or a successor written in the same commit; and the contest rule (below) decides whether the contest is shown, quoting the served text of the fact the record names.
A whole statement of the user ends the live work in progress its frozen plan
names under `replaces` or `also_replaces`, unless that plan classes the
statement `current_work` and the Kernel accepts its approval. In that case the
newer plan supersedes the live work in progress it names under `replaces`, at
the next revision, and retires each such `also_replaces` target. Lines capture
appends to the stored text do not change whether the quotation is a whole
statement, but a fact whose stored text keeps such a line is not eligible for
approval. The other checks of a replacement apply as they do to any
statement: a `replaces` target of another category is released with its
`also_replaces` targets (below), and the statement then contests the work in
progress when that target is among its first four contest targets and its
frozen plan keeps the contest, so the
work in progress stays live, with the statement shown on its line under the contest rule (below). When the
`replaces` target is a fact served on `auto_inject` that the statement may not
replace under the rule above, every target the request provided becomes a contest candidate under the contest check (below), live work in
progress among them. The ending statement is stored as
its own fact under its own class, a `current_work` statement under the class
its frozen plan gives it (above), so a `status` remark and a cancelling
`request` are labeled, and a newer plan classed `current_work` whose approval
the Kernel refuses is a labeled fact. The ended
fact is superseded by a fact of the same text and category, admitted
labeled, whose rationale holds `ended_by`, an object with `memory` (the
ending fact's id, as it was when the statement ended) and `session` (the session whose message ended it), and
no `contested_by`; its statement record is retired, and it cites again the
evidence a contested fact's successor cites (below). Explicit search serves
the ended fact and no automatic surface does. Work in progress the Kernel still serves on `auto_inject` is therefore
live in a later session when its own session, and every session since,
ended with no statement of the user ending it under this rule: a request the user reports
finished in the session that made it, in a statement that keeps its `replaces` or `also_replaces` link to that work, reaches no later session, and a
`request` reaches none either. A
user source's contests are kept when the source reaches capture under its
own message id, the quotation's speaker is
the user, and the quotation is one or more whole sentences of a
plain-prose paragraph of the message, wherever a colon stands before them,
such as a question or a correcting sentence quoted alone after a colon,
whose excerpt may then be text the colon introduces, or is a quotation that
a change reading judged to stand alone and that meets
the statement rule; any other
clause cut out of a sentence can say the opposite of that sentence and
contests nothing, and a fragment of a long
message has edges the user did not write. A link from a
proposed fact to a reference memory that fails its check is released and the
fact is still stored: a `replaces` target that is unprovided, protected,
already claimed by an earlier fact of the same source, of another category,
or shares no content word with the quotation is released with its
`also_replaces` targets; a user's replacement of a target an earlier source
of the batch already replaces is refused with its source, which is extracted
again in the next drain against the committed replacement, so two corrections
of one fact are stored in order; an
`also_replaces` target that is unprovided, protected, claimed, or no
restatement of the replaced fact is released alone, and one released only
because an earlier source of the batch claims it is restored when no claim on
it stands and no plan committed in the pass moved it as the source freezes
(below); a `duplicate_of` target
that is unprovided, that a user source names beside `replaces`, or that
shares no content word with the quotation of a proposal that also names
`contests`, is released; a `contests`
target that is unprovided, shares no content word with the quotation, is
also replaced, is the proposal's `duplicate_of` target, or is past the fourth is released; and the `replaces` and `also_replaces` targets an
assistant source names become contests under the contest check, counted after the contests it names. A reference memory that capture or the session review stored under the `User stated: ` label is a later statement for a source when the project's queues for the same principal, or for none where the route names none, including those of an observational route, still hold a row, finished or not and other than the record of a refused message, under the session and message id that the memory's rationale names, read from `stated_again` when that member is present (below) and from the rationale itself otherwise, and the named message was said after the source under extraction, counting its arrival at its last such row. A newly queued source has the `created_at_ms` it was offered with, or its message's own time where a `pi` transform brought it, cut back to its arrival if later, or no time if none was offered; a further source queued while those queues still hold a row for the same session and message id has no time, and a replay changes no time. Where the named row is held, the two times decide if the daemon holds a time for the source under extraction, the route's capture may change the memory and its rationale holds a time for the named message, the messages are of different sessions, their times fall in different seconds, and the earlier row's arrival stamp is no later than the later row's. Even when the two times put the named message first, the memory is a later statement if those queues still hold more than one row for the named message, the record of a refused message not counted, and the last of them was queued behind the source's row. In every other case with a row for the named message, the order is that of arrival over those queues, by the places of the rows alone. The daemon holds a queued source's time in memory only while the source waits; a start loses that time, and a write that takes the time out but is rolled back leaves the source waiting without it. Where those queues hold no row for the named message, such a reference memory is a later statement if and only if the route's capture may change it, the rationale holds `said_at_ms` beside that message id, that time is later than the time of the source under extraction or, where the daemon holds none, later than its arrival, and no row still held in those queues from before the source under extraction records a later arrival stamp than its own. The rule for a
later statement comes after the speaker and place rules (above) and ahead of the other checks of a link: a user's
proposal or change whose `replaces` still names a later statement with which its quotation shares a content word keeps
its fact and loses that link with its `also_replaces`, `contests` and `duplicate_of` targets. The fact is stored under
the class `request`, for explicit search alone under the usual publication checks, and its rationale names the later
statement under `typed_before`. Every other proposal or change that is settled with it for the source and whose
quotation, once joined or once widened, is the same words, edge whitespace and one closing end mark with the whitespace
before it aside, is kept the same way and loses its own links; it neither replaces nor contests a fact that it named.
All this is settled before memories that share a category and quotation freeze as one. A later statement named under
`also_replaces` is released from that list. No link of a source records a contest on a later statement for that source.
Where the memory is no later statement for the source, the rules above apply. After
quotations collapse, the facts of one source name each target for one
purpose: a target one of them replaces or retires is contested by none, a
fact that only duplicates such a target is dropped, since its text is the
value the sibling replaces, and each target is contested by the first fact
that names it. The contests of one batch are then settled across its sources
before any plan is frozen: a target any source of the batch replaces or
retires is contested by none of them, and a target is contested by the first
source that names it, except as below, so a question and the correction that
follows it can commit in one pass; the settlement does not promise that both
plans publish. A source that gave way to another source's claim on a target
(its contest stripped for another source's replacement or retirement, or its
`also_replaces` target released for an earlier source's claim) freezes after
each source still to freeze whose links claim that target, a restored
retirement among them, except where the two sources both restore an
`also_replaces` claim on it, a plan committed in the pass claims or moved it,
or such claims form a cycle; a source that repeats a row freezes after each
earlier source that claims the row, or that contests it where the row is an
approved statement; sources
otherwise freeze in message order: where the earliest source still to freeze
waits, the earliest of the sources it waits on, directly or through others,
that itself waits on none freezes first, and where every one of them waits,
the claims form a cycle and the earliest source of that cycle freezes first.
A source that gave way keeps that contest or that retirement when no plan
committed in the pass claims or moved the target and no source still to
freeze replaces or retires it, in the batch's settlement or by a retirement
it restores that the freezing source does not restore too, as when a Kernel
conflict released the claiming plan; the source that freezes first in a cycle
keeps no contest or retirement of a target that a source still to freeze so claims, and does not
regain it if that source's plan then does not commit; and where several
sources that gave way on one target keep their contest, the first of them
whose plan completes in the pass holds it for those that freeze after that
commit, each one that froze before it keeps its contest too, and where the
first commit leaves the target as it stood each of them commits it, while
where that commit moved the target the one published second meets a Kernel
conflict (above). A later message's plan that commits in the pass moves each
row its commit replaces, retires or supersedes, whether the plan names the
row or not, such as a note retired with the statement it restates, and where
the rows' states cannot be read after the commit, each row its links and
contests name; a memory of an earlier source that freezes after that commit
drops its contest of such a row, and its `duplicate_of` of such a row, or of an approved statement that plan contests and leaves as it stood, adds
nothing where the memory contests nothing else and keeps its link where it
does, except that a user's own words that repeat such a row that is no
approved statement are written without the link. A source that gave way
freezes unpublished behind a claim the capture gate held through its wait,
one the submission's allowance did not reach, or one frozen unpublished
behind such a claim, and its plan then names the target with its own contest
or retirement beside that claim. Later drains attempt each as it falls due,
in queue order, and a plan the gate holds through its wait waits for a later
drain while the next is attempted, so a later message's plan can commit
first. Of two such plans the one published second meets a Kernel conflict
(above) where the first one's commit moved a target under it. A contested fact
stays live, and the contesting fact's rationale lists what it contests under
`contests`. A
proposal that names `duplicate_of`, keeps a `contests` link under these rules,
and writes no fact records
the fact it duplicates as the contesting fact, so an observation the store
already holds, such as a note the agent wrote in the same turn, contests what
the message contradicts. A quotation under `Assistant reported:` or `Relayed text:`
records no contest, even through `duplicate_of`, if the lookup above fails, finds
a rejected or quarantined match but no approved match, or reaches a bound without
finding either. A contest recorded through live work in progress
names that fact's id, so the rule below no longer shows it once a commit ends the work in progress or replaces it with a newer plan. A commit that contests the work in progress, settles it or records a repeat on it supersedes it too, and the contest is then still shown only where the contested fact follows the work in progress to its new row (below). The contests of a commit are recorded after its other writes, and a target that the commit replaced, retired, settled, or recorded a repeat on is passed over. A contest recorded through a duplicated fact that the commit retires as
a restated memory is dropped, and its target keeps its row. A governing stale
or disputed mark on the observation's final row in the write transaction also
prevents the contest. The target keeps its row and any existing contest; an
eligible observation later in the same plan can still contest it. When the
contested fact is a capture-owned fact that the Kernel serves as
approved, the commit supersedes it with a fact of the same
text, category, and approval whose rationale holds `contested_by`, an object
with `memory` (the contesting fact's id),
`stated_seq` (the commit that first recorded the statement), and `session`
(the session whose message recorded the contest). The record names the
contesting fact and holds none of its text. The statement record stays
live, and the new fact cites again, in order, each piece of evidence the fact
it supersedes cites that is still live; a `span` citation, whose blocks hold
the quotation only together, cites again only while every block is live.
When it cited evidence and none is
live, its `citation` reads `descriptor_not_found`, and a fact recorded with
no citation keeps the reason it was recorded with. When one commit contests
a statement and also contests the fact that contests it, the first names the
row that superseded the second; contests that name each other in a ring are
left unrecorded, and a contest that names a fact of such a ring records that
fact's unchanged row. A stored plan whose fact names more than four contests
is refused as invalid. A fact the Kernel does not serve as approved, or serves above normal
sensitivity, is left as it is, so a contest returns no fact to `auto_inject`. A later
eligible contest by another fact supersedes the statement again and names
that newer fact. A marked observation or the fact already named writes no contest. A fact that capture writes as the
user's statement, its stored text being the label and the quotation alone,
holds `replaces_observation` in its rationale when it names at least one
fact under `replaces` or `also_replaces` and every fact the plan's facts of
its quotation name there is an observation: a fact the Kernel serves as
unapproved that is no quotation capture stored under the `User stated: ` or the
`Relayed text: ` label, which an assistant's report and a memory the host memory tool wrote
are. Two facts share a quotation when their quotations are equal once edge
whitespace and one closing end mark with the whitespace before it are
dropped. The named facts of a
quotation are judged together before the plan writes any fact, so one
statement stored as two facts is judged as one. The
record is an object with `recorded_seq`, the commit sequence that recorded
the earliest of those observations. A statement that names no fact holds no
record. A statement whose quotation names a fact the Kernel serves as
approved, one a labeled correction keeps live and contests included, or a
labeled quotation of the user, holds none, and a note retired because a
replaced statement restated it is not counted. Each fact that later rewrites
the statement, for a contest, a settlement, or its end, keeps the record. When
the `<project-memory>` block shows the statement without a contest, the record
gives its line the mark
` (stated <date>; it replaces a value recorded <date> that the user had not stated)`,
including when the Kernel no longer serves the contesting fact. The dates are
the UTC days of the statement's first commit and the commit `recorded_seq`
names, respectively; a date the log cannot supply or a sequence later than the
row's own commit gives `unknown date`, and a record of another shape gives no
replacement mark. The stored summary holds
the user's words alone, and explicit search shows the rationale with the
record as it shows every rationale field. The text of a capture statement
whose rationale holds a `lead` reads `User stated: <lead> […] <quotation>` in
the block, with `[…]` between the two spans of one message whether or not text
stood between them; the stored summary is `User stated: <quotation>`, and any
mark on the line precedes both spans. A contest shown in the
`<project-memory>` block gives the statement's line the mark
` (stated <date>; contested <date> by <fact id>: "<excerpt>")`. If the
daemon's scan for secrets of the mark with the statement, a double and a single
quotation mark behind it gives different text than the scans of the two apart,
the mark ends with `by <fact id>)` instead.
The first date is the UTC day on which the statement's first commit was recorded, and the second the UTC day on which the commit that wrote the contested fact's row was recorded. That is the newest contest's commit, except where the fact has since followed its contesting fact to a new row (below): the second date is then the day of that later commit, and the line does not show the day of the contest. Either date reads `unknown date` when the commit log holds none or the record names a commit later than the row's own. The fact id
is shown as written when it is 1 to 128 characters of
ASCII letters, digits, `_`, `-`, `.`, and `:`, which the ids capture and the
host memory tool derive are; an object id is text its writer chose, so any
other id is shown in the excerpt's bounded, quoted form. The excerpt is the contesting text with runs of Unicode
whitespace (the `White_Space` property) folded to
single spaces, cut to 240 characters with an ellipsis, and to fewer when the
quoted form would pass 1,024 bytes, as a JSON string, so
text an assistant wrote stays inside its quotation marks; 240 characters hold
the observed value and where it was seen for a short observation, a longer
one, such as a long correcting sentence, can be cut before its value, and the
fact id leads to the fact's result in the plugins' `eidnara_search`, subject to its search field bound. A reader takes the contesting text from the
contesting fact's own row, read by id on `explicit_search` in the project at
the store state of the statements it renders, and shows the contest only
while that read serves a live, nonhidden fact of normal sensitivity whose
governing disposition at that snapshot is neither stale nor disputed. An
active labeled fact, such as an assistant's report, can still be quoted.
A stale or disputed fact, a fact a disposition hides, a retired fact, a fact
of another project, and a pasted block of a user message (`decision_kind`
`PASTED_TEXT`, above) contest nothing a reader is shown. In those cases the block shows the replacement
line (above) for a statement whose rationale holds a `replaces_observation`
record and the statement's line with no contest for any other (the two-span
line when its rationale holds a `lead`), and names neither the
contesting fact nor its text. A pass whose contest read or commit-time read
fails is withheld as any failed read of the pass is. Every session whose block holds the statement is shown
the contest, the one whose message recorded it included, because that
session's observation of the newer value can leave its conversation at a
fold while the statement stays in its block. The session whose message made
the statement gets the statement and its visible contest together where its
block admits the statement by the rule above, also where the answer serves that
message beside a segment. A line of `CHANGED_SINCE_STATED` can quote the statement
before that, and never its contest, where the statement replaced a fact of the
session's own.
`eidnara_search` renders a contested statement with a line
`Contested by <fact id>: "<excerpt>"` after its text, the fact id being the
contesting fact's own result id, shown by the block's rule for a fact id, and the excerpt the same 240-character form
of that fact's served text. After reading it, the plugins ask `kernel.chain`
at the tip: a stale or disputed caution on the same live head suppresses the
contest line. If the observation or the head's caution cannot be checked, the
line is `Contested by <fact id>` and a note says so. The explicit memory list
uses the same check for its contest label. It says `may be contested` when
the check cannot answer and gives settlement advice only for `contested`.
A contesting fact marked stale or disputed only by its source lineage can
still be quoted in search and named and quoted under `contested` in the list.
The `<project-memory>` block shows no contest in that state, since it goes by
the marks of the fact and of its source lineage alike. A deliberate explicit
read of the marked memory itself is unchanged.
`eidnara_search` renders a
fact capture stored with `lifetime` `current_work` with ` lifetime=current_work`
at the end of its header line, followed by ` state=live` when the Kernel
serves the fact as approved and by ` state=ended` when it is labeled and its
rationale holds `ended_by` with a string `memory` and a string `session`, in
which case a line `Ended by <fact id>` follows its text, the
fact id shown by the block's rule for a fact id; a fact stored labeled with
no `ended_by` carries the class alone. Among results of one score that are not marked stale, the plugins' own scan ranks a fact that serves with no label first and a fact with ` state=ended` last. A session review
(`memory_reviewer.review` `session`, `docs/memory-reviewer-operations.md`)
supersedes a fact it finds replaced or made moot by a later user message, under the grounding and confidence conditions that document states, with
a fact of the same text and category, admitted labeled, whose rationale holds
`changed_by`, an object with `effect` (`replaced` or `moot`), `session` and
`message` (the session and the native message id of the user message that has
the change), and `memory` (the id of the fact holding the user's later
sentence); its statement record is retired. A fact of work in progress the
review finds replaced, made moot, or ended is ended instead, with `ended_by`
as above. A sentence the review records is a fact whose id is `mem_` followed by the
first 32 lowercase hexadecimal digits of SHA-256 over the UTF-8 fields
`change-detection`, the project digest, the session, the native message id, the
sentence, and its approval (`true` or `false`), joined by U+001F. Its text is the sentence behind
`User stated: ` where the review read it as the user's own words and behind
`Relayed text: ` otherwise, whatever its approval. Only an
approved sentence also carries a statement record, with source kind `user`,
revision 1, and `source_id` `memory_capture_statement:` followed by the same
digits of the `true` digest, so each approved sentence holds an authority
lineage of its own; an unapproved sentence is a labeled fact with no statement
record. A finding that names an existing capture row, or reuses the review's
own row, writes no statement record. `eidnara_search` renders such a labeled fact with a line
`Changed (<effect>) by <fact id>` after its text, the fact id shown by the
block's rule for a fact id, or `Changed (<effect>)` for a record without a
string `memory`; a `changed_by` without one of the two effects and a string
`session` and `message` renders no line. Both search routes build a result
from the fact's row as `explicit_search` serves it, so they render one
class and state for a fact. Which of
the matching facts a result holds, and in what order, is each route's own: the
plugins' own scan can leave out a fact that serves with a label for one that
serves with no label, and the daemon's route returns no fact marked stale. Only
a later statement of the user whose
`lifetime` is `lasting`, `unsettled`, or absent
can settle a contest: a user statement that replaces the contested fact ends it
once the Kernel accepts its statement record and the admission that rests on
it, while a correction whose approval is refused leaves the fact approved and
contested beside the labeled correction, unless the fact is live work in
progress, which the correction ends,
and a user statement that repeats the contested fact word for word, up to
edge whitespace and its closing end marks, which names it under
`duplicate_of` and writes no fact, supersedes it, while it is live and
served as approved at normal sensitivity, with a fact of the same
text and approval whose rationale holds no `contested_by` and keeps the
record's `stated_seq` as its own `stated_seq`, so a later contest dates the
statement from its first commit. Such a word-for-word repeat under `duplicate_of` can also be recorded on a `User stated: ` fact, contested or not, that names a source under the rule for a later statement above. In the project's queues for the repeat's principal, or for none where it names none, find the last source queued before the repeat that still awaits extraction or commit, counting both harnesses and observational routes. If there is such a source and either no row for the fact's named source was queued after that last waiting source or, for a `duplicate_of` target that names the same session and message as the fact, one of the sources still waiting in those queues, ahead of the repeat or behind it, has a time later than the time recorded for that message on the target and earlier than the repeat's time (its arrival where the daemon holds no time of it), the commit supersedes the fact as in a settlement: the successor's rationale holds the repeat's `session` and `message` in an object under `stated_again`, with `said_at_ms` in that object only where both the repeat's time and the fact's recorded time for its newest statement were held at the commit, taking the later of the two but no later than the repeat's arrival, and holds the sequence of the statement's first commit under `stated_seq`. Otherwise the repeat is not recorded as newest; it can still settle a contest as above. A word-for-word repeat classed `current_work` is recorded as newest under the same conditions, but only on uncontested live work in progress, and it settles no contest. A commit that so supersedes a fact for a user's repeat, as a settlement or as its newest statement, keeps the contests that the fact makes: a contested fact whose `contested_by` names it is superseded in turn by a fact of the same text and approval whose `contested_by` names the successor and keeps the record's `stated_seq` and `session`. The same holds for a contested fact that names a fact which that commit contests, and for one that names such a follower. A contested fact follows only when it was read as contested for the repeat's extraction, among the reference memories or the withheld rows, when the route's capture may change it, and when the Kernel serves it as approved at normal sensitivity. A fact that the commit itself replaces, retires, settles or contests keeps what that write gave it, and a fact through which it records a contest keeps its row. Any other contested fact keeps the older id, and a reader is then shown no contest, as for any retired contesting fact (above).

The daemon adds such a repeat itself for a user's message that reaches capture under its own message id and whose plan, pasted blocks (above) aside, holds no memory once its links are settled and its read statements are joined. It adds one for each reference memory offered to the message's request that meets each of these conditions:

- It is stored under the `User stated: ` label and served on `auto_inject`, and is not contested. Where it is live work in progress, the whole message, pasted blocks included, is its words alone, as the word-for-word comparison reads them, and the daemon gives the repeat the `lifetime` `current_work`.
- The route's capture may change it.
- Its words, as stored or else as the word-for-word comparison reads them, pass the structure check of the statement rule (above) in the message.
- Those words hold, at no place where the message has them, text that a proposal or a reading of the message quotes and whose settled speaker (above) is another speaker or nobody.
- No plan of a later message, committed in the pass ahead of this source, moved or contests it (above).

Where the fact moved since the claim in any other way, the commit of its repeat is a conflict (above).

A user statement
of another text can name a word-for-word copy of its own delivery class instead.
Otherwise, when it names a contested fact under `duplicate_of`, it is stored as
its own fact and the contest stays. A whole user statement of another text that names an uncontested fact served on `auto_inject` under `duplicate_of` is stored as its own fact too when its `lifetime` is `lasting`, `unsettled`, or absent. The lifetime check applies when the extractor matched the whole quotation. Where only a part was matched, or a statement reading independently named the quotation, the quotation keeps its own lifetime. A statement is not written beside the named fact when a still-queued source of the batch names that fact under `replaces` or `also_replaces`.
This check applies to widened, joined and collapsed quotations, except those kept under the rule for a later statement
(above), and a statement reading cannot store the same suppressed quotation under another category.
A word-for-word repeat under `duplicate_of` of a contested later statement (above) settles no contest and follows the
duplicate rule (above) as a `request`. A statement of another text may be written beside a later statement under the
same duplicate rules as any other statement.
The frozen plan lists under `beside` each uncontested fact that a new statement is written beside, and each later statement named under `typed_before`, contested or not. If a listed fact moved since the claim read it, the commit is a conflict (above). A statement classed `current_work`, `request`, or
`status` settles no contest: its word-for-word repeat that names the contested fact under `duplicate_of` writes no fact while the Kernel serves that fact as approved and otherwise follows the duplicate rule (above), and its
statement of another text is stored under the class its frozen plan gives it; a `current_work` repeat left with no target at the failure stage of two takes that link only to live work in progress of the same words among the reference memories selected for its request (above), and with none there it is stored as its own fact beside a contested fact of another class; the contest stays in either case. A statement of any
class that ends contested work in progress (above) ends that statement, and
the ended fact holds no contest. A newer plan carries no `contested_by` from the
work in progress it supersedes or retires. The extractor is
told which reference memories are `contested`; the flag reads the stored
`contested_by` record, whether or not a reader still shows that contest. A host `kernel.commit` that supersedes or
retires a decision admitted as explicit user text, or one admitted on an approval, answers `invalid:admission_policy`,
but for an `erase_decision` (Section 7.16) or an `erase_project` (Section 7.17). A `disposition` whose resolved
taint class is not `user_inferred` (a source kind other than `user`, or `user`
with a lower class asserted that the route admits), on such a live decision of
the bound project, answers the same for each event, as a preview and as a
commit, and writes nothing, unless the Kernel answers the request from the
receipt of an earlier commit.
`memory.auto_inject.enabled` is user-only
and defaults to true; the daemon ignores a project-tier value with a warning,
and each plugin strips it from the project tier. False composes m0 without
the `<project-memory>` block; with memory on, turning automatic injection off calls
for a rebuild of a primary session's m0. Explicit search and capture are unchanged,
and the history summarizer reads the project's facts itself, without the
`NAMED_FILES` element. Under either value a stored m1 can still carry a
`<new-user-profile>` delta; this build composes none on `SOFT` or `HARD`.
While Eidnara holds
the fold authority of a session marked `is_subagent`, that session is served the
`<project-memory>` block alone, as its first message, with no document, profile,
history, or second message beside it. The block is composed on the first pass that
the daemon commits for the session, also where the scheduler defers that pass, and
later passes serve its bytes unchanged until a read proves that a memory of the block
is gone. A correction, a stale mark or a rejection takes a memory out of what a read
returns. A pass whose read lacks one that the block lists composes the block again from
that read, or serves none where nothing is left. A memory that was added since comes in
there, and alone it changes nothing. A read proves nothing where it was withheld, or
where its row, byte or page caps left out a memory that the session could receive. So a
withdrawn memory can stay in a block of a project that is over those caps. The files of
the `NAMED_FILES` element are no memories, so one that left the list changes nothing. A
block whose list of memories did not fit the session's state stands as long as the
session has its project, its principal and its delivery. A session with no such block
on its first pass gets none later, also where that pass's read was withheld, which
`project_memory` then
reports, and a pass with `memory.enabled` or `memory.auto_inject.enabled` off removes it
for good. The block is stored with the project it was composed for: a pass of another
project removes it and composes that project's in its place, or serves none where its
read has none. So does a pass that finds a block without a project, as an earlier build
stored it. The block is also stored with the principal that the route of the composing
pass named (Section 7.2), or with none: a pass that is not refused under Section 7.2 and
differs from the composing pass in the principal its route names (including a change to
or from none) removes the block and either composes the block of its own read in its
place, also where that read shows every memory of the stored block, or serves none where
its read has none or was withheld.
A session that was served as the user's own before it was marked holds a
second message, or a history that stands for messages. Its first marked pass resets it as
Section 7.10.4 describes, its reductions with it, and is then its first pass. Session deletion
fences publication and removes the queued sources it takes under Section 7.9; committed memories remain
project-owned. Lifecycle hooks store sources and return; the drain that runs
model work continues after them until the harness shuts down. Shutdown closes
the drain before disconnecting: a batch still being claimed or run is
cancelled and its lease released with `cancelled`, a batch whose answer is
already being submitted completes that submission, and no later batch is
claimed. Pi's status line shows pending or unconfirmed capture, or names the
model that Pi does not have or reports no credential for. OpenCode warns when a
checkpoint fails, and when a drain fails otherwise than by a failed extraction.
It gives no such warning where the opening of a session began the drain, where
the failure is due to a start refused for good whose notice a terminal has, or
where the same pass has told of sources given up. Of a failed extraction,
whose sources the daemon gives out again, each tells its user once in a
process, whatever the project and also where the opening of a session began the
drain, with the kind of cause: Pi, where it has a UI, at the first, and
OpenCode at the third since a drain of the project last ended with no work
left. One that was not shown, as where a call would be `unattended` (above),
leaves the notice to a later failure. Neither harness gives that notice for a
project of which a drain has shown its user the age of what still waits
(`oldest_unread_at_ms`, above), until a drain of that project has ended with no
work left or the plugin has started anew. Nor does OpenCode, until
then, for a project of which its warning of a failed checkpoint or drain (above)
was given or waits for its turn. A failed extraction whose model OpenCode does
not list is no part of that count: OpenCode names the model to its user at the
first, once in a process for each such model, or at a later one where that was
not shown. An extraction that ended as `cancelled` is neither
counted nor told. Both tell of sources given up (`given_up`, above), and leave
a failed extraction and the age of what still waits to a later pass where one
pass has told of a loss. Notification failure never discards the answer.

A later session is asked what went wrong the last time a command failed, and
the error a command printed stands in its tool result, which capture's
sources leave out. Each `transform` request of a primary session carries the
window's tool calls and results, so the daemon reads failed commands there,
with no model call. A failed-command fact is a durable copy of part of a tool
result, so it is written under the consent that already retains tool
results: `source_capture.enabled`, which is user-only and defaults to false.
A transient tool result, or the result of a call that stands in a transient
answer, produces no failed-command fact; the daemon counts the skip and logs the
path alone once per route.
A session writes these facts when `source_capture.enabled`,
`memory.enabled`, `memory.auto_promote`, and `memory.auto_capture` all
permit, the session is primary, the pass's route names no principal (Section
7.2), and the request's serializer profile and its binding's harness are both
`pi`. With the default configuration no failed-command fact is written. The
consents are read when a pass hands its results off, from the settings saved
when the pass's route was bound: a route keeps its saved settings until it is
bound again, so a changed setting governs the passes of routes bound after the
change. An archive of the project (Section 7.20) changes no saved setting; a
pass counts memory as off if the daemon knows the project to be archived when
the pass takes its route's settings. A failed-command fact is a committed memory
fact of its
project: `session.delete` leaves it live and it has no retention deadline,
while the tool span that source capture retains is retired with its session
and at the end of its retention.

A fact names one execution: the session entry that holds the tool result,
with the id of the call the result answers. Facts are written for a harness
whose result rows carry an entry id of their own, as a Pi window's rows do. A
call's id is Pi's native tool call id, the id of the call as Pi gives it,
which the window's block keeps beside its own id when that is the native id's
first part; it pairs a result with its call and stands in the fact's
rationale. A provider can give the calls of two turns one id, and each result
is then its own execution under its own entry. The daemon reads the ids from
the request's native rows, which stand one for each message of the window in
order: a call counts when the `toolCall` part at its place among the
`toolCall` parts of its message's row carries the call's id itself, as its
`id` when that is a string and else as its `callId`, and a result counts when
its row carries the id itself as its `toolCallId`, each a string with a
character other than whitespace. The Pi codec gives a call part without an id
a synthesized id and a result row without a `toolCallId` the id `tool`, which
name no execution, so such a call is answered by no result and such a result
changes no fact and settles no call. A call and a result also count only in a
row whose `type` is `message`, which the Pi plugin sets when the row's message
is the message its session entry holds (section 7.10): Pi hands each `context`
handler the array the handlers before it returned, and a message that one of
them changed, in its mark, its text, or a call's arguments, reaches the
transform under its entry's id and carries no `type`, so it writes, resolves,
and settles nothing. A window names no execution, and its pass hands off
nothing, when the request carries no native rows, when the rows and the
messages differ in number, when a message's id is another than its row's
`id`, when two messages share an id, and when a message's id is longer than
128 bytes; the transform refuses the last two with `invalid_params`. A route
binds a session id of at most 256 bytes, so a request whose session id is
longer answers `session_mismatch` before the pass reaches its checkpoints and
hands off nothing; the recorder also names no execution under a longer session
id. A request that is refused before the pass reaches its checkpoints (such
as an absent boundary or one whose sequence is no safe integer, a window or a
profile the intake refuses, a missing `base_revision`, a codec decline, a
route or store precondition, a load refusal such as `session_busy`,
admission, or a page stream in progress, or a blank tool description) hands
off nothing. A request that passes them is read as it was submitted whatever
the transform then answers, as the capture checkpoint reads it, also when the
transform refuses the window while resolving it, such as another identity
field past its bound or a boundary the store does not hold.

The handler reads the window as the request carries it, before the pass
resolves it, as the capture checkpoint does. A pass considers the last 1,024
command results of the window and hands the earliest 256 of them that the
session's earlier passes have left unjudged to a detached task, so the results
of one command are judged in window order, which is the order the harness
wrote them. The pass measures each result where it stands in the window and
copies it once it fits: its command line and, for a result the harness marks,
its text, each within 64 KiB, its entry id, within the 128 bytes of the
window rule above, and its tool call id and tool name, each within 1,024
bytes, 8 MiB together; the first result that lacks room and
the results after it wait for a later pass. A result that is no text of one
unit or is an empty text (below), one that passes one of those byte limits,
one whose message carries no creation time that a UTC date renders, and one
whose creation time is more than one hour ahead of the daemon's clock at the
pass is handed off by name alone and settled unread. Every other result is
copied and read by the task, which judges it or settles it (below). A session
has one such task at a time and the daemon eight: a pass that finds its
session's task running, or eight tasks running, hands off nothing, and so does
a pass while the Kernel is not ready. A result that a pass leaves unjudged is
judged by a later pass of the session that admits a task while the result and
its call still stand among the last 1,024 command results of that pass's
window; a result that 1,024 newer command results push out of that range
before such a pass reaches it is not judged. A session
remembers the last 1,024 calls it judged. A session that moves among branches
whose windows together hold more command results than that judges the
earliest results of a window again when it returns to it (a call with a
receipt is settled by the commit log and writes no second fact), and a result
behind 256 such results waits until passes over the same branch reach it. A result is paired with the call it answers in its tool turn: a
command call of the assistant message before it, with no message of another
role between them. A tool turn begins at an assistant message and ends at the
next assistant message, which begins another turn, or at the next message
that is neither the assistant's nor a tool's, so a result that arrives after
its call's turn has ended is paired with no call and shares no id with that
turn, and two turns that use one call id are two executions. A result under an id that two tool calls or two tool
results of its turn carry is left out, since the id names neither alone, and
takes no place among the 1,024 results a pass considers.
A daemon that shuts down ends a task before its next result, ends
the task's wait for the capture publication gate and for the Kernel, and
starts no task that was handed off and not yet running.

A tool call carries a command line when its input holds, under `command`, a
string with a character other than whitespace; when `command` holds none,
`cmd` is read the same way. An array of strings is the arguments of one
program and no command line: a call that carries one alone carries no command
line, and its result is no command result. The result's text is the text of a
`text` or `error_text` result, and the one text block of a `content` or
`error_content` result, beside which blocks of other kinds may stand; a text
that is a JSON value is read as text. These results change no fact, and their
calls are settled: a `json`, `error_json`, or `execution_denied` result; a
`content` or `error_content` result with no text block, such as an image
alone, or with several text blocks, since the redactor judges each block as a
unit of its own; a result whose text is empty, which is what a Pi result
without readable content decodes to (Pi's shell tool writes `(no output)` for
a command that printed nothing); a result whose text, or whose command line,
is longer than 64 KiB, the largest tool span source capture retains; a result
whose tool call id or tool name is empty or longer than 1,024 bytes (an entry
id is a message id, so an empty one is refused by the Pi codec and one longer
than 128 bytes names no execution for its whole window, above); a result whose message carries no creation time, or one outside the years a UTC date renders, or one more than one hour ahead of the daemon's clock at the pass, the lead past which source capture retains no span of a native record;
a result whose tool name, tool call id, or session id the redactor would
change, or holds a control character, U+2028, or U+2029, each judged whole;
and a command line on which the redactor's scan does not finish. These rules
apply to a marked and to an unmarked result alike, so an unmarked result is
read for its shape and no further: one of these results resolves no fact.

The harness's error mark alone decides. A command result is a failure when
the harness marks it as an error (`error_text` or `error_content`), which is
how the window carries the `isError` of a Pi tool result: Pi sets it on the
result of a command that exits with a nonzero status. A result without the
mark reports no failure, whatever its text holds: a status line, a status the
command line echoes, a failure line, a test runner's or a build's summary, and
a shell's report of a missing program state no failure. A Pi result row that
carries no boolean error mark is read as unmarked. The daemon follows the mark
and reads the text that Pi emits for the result. In Pi 1.8 and 1.10, the Pi
plugin's floor and the release CI tests it on, the built-in shell tool marks a command
whose process ends with a nonzero status, one it aborted, one it timed out, and
one whose shell reports no exit code. A process ended by a signal ends with the
status 128 plus the signal number, so its result is marked. An extension's `tool_result`
handler runs after the tool and can change the mark and the text; the daemon
reads the result as it stands after those handlers. An unmarked
result writes no fact and, as an unmarked result of its command line, resolves
a live, unresolved fact that it follows.

A fact states what the harness reports of the result and claims no more of
the command. Pi's built-in shell tool ends the result of a command that exited
with a nonzero status with the line `Command exited with code <n>`. The daemon reads
the last non-empty line of a marked result's whole text, trimmed: when the whole line is
those words and one to ten ASCII digits, a nonzero number is the fact's exit
code, which is the code that line states. A marked result that ends in any
other line, or in a code of 0, is a failure with no exit code. Pi marks other
results too: a command it aborted or timed out, a call an extension blocked,
and a call whose arguments or tool it refused. Each is a marked result of its
command line and is recorded as one, with the lines the harness wrote; the
fact states that the harness marked the result, and its lines say why. The
report of a call whose arguments Pi refused is the exception: its text is
withheld (below). The
reading of the exit code is by the line's text: a marked result of any tool,
and a blocked call's reason, that ends in such a line is read the same way, so
the fact says that the result's last line states the code and leaves open
whether a process ran.

The harness reports one status for the whole command line, which for a
pipeline or a list is the status the shell returns for it, by default the last
command's. A failure of an earlier command that the returned status leaves out
(behind `|`, `||`, `;`, or a line break, inside a script given to another
shell, or in the background) leaves the result unmarked and writes no fact. A
later unmarked result of the same command line resolves a live, unresolved
fact that it follows, by the rules of order below.

A fact holds text of the output under source capture's rule for a tool span:
text in which the durable-text redactor finds nothing is kept as it is, and
text with a finding is withheld whole. Each place where the output repeats
the text of a finding of the redactor in the command line counts as a finding
of the output, so a credential the redactor reads by its key in the command
line withholds an output that prints the value alone. With no finding the fact keeps the
output's chosen lines: the first five lines that state an error, in output
order, and then those of the last two lines that are none of them, each
trimmed, each at most 160 bytes with `…` ending a cut line, a text that
several lines share once, at its first line. Each line of a marked result is
read as a line of an output block: it states an error when it is a failure
line by that reading, when it completes one (the line right after a failure
line that ends with `:`, or one that begins with `-->` or `at `, and that is
no code fence line), when one of its runs of alphabetic and numeric
characters, as Unicode classes them (which counts a few combining marks and
numerals such as fractions), is `error`,
`errors`, `failed`, `failure`, `fatal`, `panic`, `panicked`, `exception`, or
`traceback` in any letter case or ends in `Error` or `Exception` after such
a character (so `error_count` holds the run `error`), or when it holds
`command not found`. These readings choose lines of a result the
harness marked and decide no failure. A line is judged as trimmed: an empty
line, a line with a control character other than a tab, and a line with U+2028
or U+2029 are left out. Pi answers a call whose arguments its schema refuses
with a report that begins `Validation failed for tool "`, then the tool's
name, and that lists the call's arguments after the lines that state what it
refused. The daemon recognizes the report by its heading and chooses nothing
from it: a marked result whose text begins with those words and that quote is
recorded as a marked result with its text withheld, while its exit code is
read from its last non-empty line and the redactor judges its whole text as
for any marked result. The fact keeps no line of it, names no
path and no error, and says that the output begins with the heading of the
harness's report of a refused call and where the text stands, so the call's
arguments and the words of Pi's diagnostic, which can hold a key the model
chose, stay in the tool result. The rule tests the first bytes of the text
alone. It therefore also holds for a command's own output that begins with
that heading, whose lines are withheld the same way and whose fact states the
same reason, and a marked result in which other text stands ahead of the
heading is read as any other marked result. The lines of every other marked
result are chosen from its whole
text; a program's own output can repeat an
argument, and such a line is kept under the redactor's rule like any other.
The exit code is read from the whole text in every case. The redactor judges
the whole text of every marked result the task reads, the arguments of a
refused call included, and its finding, or a scan that did not finish, is
the reason such a fact states. With a finding
the fact keeps no line of the output and says that the text is withheld and
that it stands in the result of its tool call in its session while that
session's history holds it; Pi keeps the end of a long output there and, when it can save it, the
rest in a file of its own. A fact also names the first path and the first
error that its chosen error lines hold; a closing line names neither. A path
is a whitespace word, without the quotes, brackets, and closing punctuation
around it, of ASCII letters, digits, and `_`, `.`, `/`, `-` with a file
extension of one to five letters and digits, at least one a letter, and with a
directory, a position (`:` or `(`, a digit, and then digits, `:`, `,`, and
`)`), or a test's name (`::`, then letters, digits, `_`, and `:`); an error is
a word, read as a run of letters, combining marks, and numeric characters of
any script, `_`, and `.` without the dots at its ends, that is a type name of
letters, marks, decimal digits, `_`, and `.` ending in `Error` or `Exception`
after a first letter, or a code of one to four ASCII capitals and two to six
ASCII digits (`E0308`, `TS2307`); each is at most 96 bytes. A word is named
whole or left out: a name with a combining mark is one name, and a word with
a numeric character that is no decimal digit, such as a fraction, names no
error. Both are read by shape and are what the line names, with no claim that
they caused the failure: a host with a port has the shape of a file with a
line, and the name of a digest such as `SHA256` the shape of a code. With a
finding the path and the error come from error lines that hold no finding.
When the redactor's scan does not finish, no text of the output reaches the
fact. The exit code counts when the redactor finds nothing in its line; a
marked result stays a failure without that code. The lines are read as the
result holds them: the note Pi's shell tool writes after an output it cut is a
line of the result, and a line Pi cut at its start is read as the text that
remains.

A fact names its command line by a digest and shows the program and its first
plain operand; its `Command:` line and its rationale's `command` field hold no other argument (the path and the error come from output lines and can repeat one). The command line passes
the redactor first. The command's digest is the first 32 hexadecimal digits of
a SHA-256 over the project's digest and the whole redacted line as it is
written, each behind its length, and then, for each finding of the redactor in
order, the count of the command line's bytes between the finding before it and
that finding. The counts hold no byte and no length of a finding, so a
credential of another length under the same mark keeps the digest, and a
command line that spells the redactor's mark itself is another command than
one in which the redactor wrote that mark. Two spellings of one operation, such as a run with and
without a leading `cd`, with other spacing, or with a line break for a `;`,
are two commands with a fact each, and a run of one spelling changes the fact
of that spelling alone. Two command lines that differ only inside the spans
the redactor finds are one command when the redactor writes the same marks for
them, so the redacted lines and the gaps are equal; a credential the redactor
reads as another kind gets another mark and names another command. That holds
for every finding: where the redactor takes a word that is no credential for
one, such as the word after an empty assignment under a secret's name, the
command lines that differ in that word are one command too. The working directory the harness ran the line in is
no part of the command: runs of one command line from two directories of one
project share one fact, and a spelled `cd` is part of the line. A daemon build
whose redactor reads a command line into another text names that command's
later facts by another `source_id` and leaves the facts of the earlier one as
they stand; a command line whose redacted text and findings are unchanged
keeps its `source_id` across builds. The words a fact shows are a reading aid
and no part of the command's identity. The redacted line is read as the words
that whitespace parts, with quotes and operators as characters of their words.
A plain word is ASCII letters, digits, and `_`, `.`, `/`, `+`, `-`, at most 64
bytes. The words shown follow each leading `cd <directory> &&` step whose
directory is a plain word that begins with no `-` and that a word follows, and
then the leading `NAME=value` words that a word follows, where the name is
ASCII letters, digits, and `_`, begins with no digit, and the value is empty
or a plain word, so a word with an operator written against it, such as
`A=1&&make`, stays the command's first word. The fact shows the first of the
remaining words when it is a plain word, the word after it when that is a
plain word that begins with no `-`, and ` [arguments left out]` when more
words follow; a command line whose first such word is no plain word is shown
as `[left out]`. The redactor is the fact's only judge of text: the words
shown and the chosen lines of an output hold whatever the redactor's rules
pass, as a tool span that source capture retains does.

Each marked result writes one fact of the `memory` domain: `decision_kind`
`TOOL_FAILURE`, `source_id` `tool_failure:<digest>` with the command's digest,
`source_kind` that of capture's facts, admitted as labeled inference, so it is
served on `explicit_search` with visibility `labeled`, the fused search route
and the snapshot scan of `eidnara_search` return it, and it reaches no
automatic surface: `TOOL_FAILURE` is no category the `<project-memory>` block
renders, and capture offers no such fact to the extractor as an existing
memory. The facts count among the memory rows that capture's reference read
and the contradiction candidate pass load. The search tool renders the first
1,024 bytes of a fact's `summary`, a line break, and its `rationale` together,
so the `summary` is at most 900 bytes and states the outcome first. Its first
line is `Tool failure recorded from the result of <tool> at <time>:
<outcome>.` with the tool's name in at most 32 bytes, whitespace runs as
single spaces, and the result's creation time in UTC to the millisecond, so a
reader of a cut search result orders the failures of a project, and a resolved
fact's first line ends with ` Resolved: a later run of this command reported
no failure.` `<outcome>` is `the harness marked the result as an error and its
last line states exit code <n>` for a nonzero code that line states, or `the
harness marked the result as an error` for a marked result without one. The
second line is `Command: ` and the command as shown. A line `Path named:
<path>` and a line `Error named: <error>` follow when the output's error lines
name them and they fit beside the lines after them. Then `Output lines:` and
the chosen lines follow, each behind `> `, the mark of quoted tool output, the
last two whole and the lines that state an error in the bytes that remain; or
one line `Output text withheld: <reason>. The text stands in the result of
tool call <call> of session <session> while that session's history holds
it.`, with each id in at most 96 bytes and `<reason>` one of `the
redactor found credential-shaped content in the output`, `the redactor's
scan of the output did not finish`, and `the output begins with the heading
of the harness's report of a refused call`.

The fact's `rationale` is a string that holds a JSON object. Its fields are
`source` (`tool_failure`), `session` and `call` (the session's id and the tool
call's native id, each whole), `tool` (the tool's name as the first line shows
it), `command` (the command as shown), `digest` (the command's digest),
`state` (`failed` or `resolved`), `output_text` (`kept` or `withheld`),
`at_ms` and `at` (the creation time of the marked result, in milliseconds and
as UTC text), and, when the result holds them, `exit_code` (the code its last
line states), `path`, and `error` (the path and the error its error lines
name). A resolved fact also holds the passing run:
`resolved_session`, `resolved_call`, `resolved_at_ms`, and `resolved_at`. The
Kernel stores the text and the rationale through the durable-text redactor; a
`summary` or a `rationale` that the redactor would change writes no fact, so
the stored fact is the fact the daemon composed.

One fact is live per command line of a project, as its redacted text is
written. The command's fact is the newest decision on its `source_id`, the one
of the greatest `source_revision`, live or retired and with no successor,
when the recorder wrote it: its id has the form of a fact's id (`mem_` and 32 lowercase hexadecimal
digits), it is a `TOOL_FAILURE` decision of the project, its rationale states
its run (a `state` of `failed` or `resolved`, the session of that run, and its
time, which a UTC date renders), and the Kernel's commit log holds the
recorder's commit of that fact for that session. A result follows a fact when
its creation time is greater than the time of the fact's run; equal times keep
the fact. A failure writes revision 1 of a command without a fact, the next
revision after a retired newest fact that it follows, and the next revision in
place of a live newest fact that it follows. A result that reports no failure
supersedes a live, unresolved newest fact that it follows with a copy whose
`state` is `resolved`, and the fact is ordered by its passing run from then
on. The order is the order of the creation times the harness gives: a harness
clock that steps backward orders its runs by those times, and a result dated
more than one hour ahead of the daemon's clock writes no fact (above), so a
fact's time is at most one hour ahead of the daemon's clock at the pass that
read its result. A result that
reports no failure while its command has no live, unresolved fact leaves no
trace and no receipt in the Kernel's log. A failure that ran before it and is
judged after it stays unresolved until a passing result that follows it is
judged: the command's next passing run, or that same passing result when the
daemon judges it again, which it does after a restart and once the session's
memo has given the call up, while the window still carries it. A session that
Pi forks carries its parent's results under a new session id; such a result
writes nothing in a project that holds the fact of its run or a later one, and
it is recorded in a project that holds none. When two decisions share the
greatest revision of a `source_id`, or the newest one is no fact the recorder
wrote, a result of the command writes nothing and its call is settled.

A fact's id derives from the project, the session, the entry that holds the
result, and the tool call's native id, each hashed behind its length: the
marked result for a failure and the unmarked result for a resolved copy. The
commit that writes a fact is logged under the recorder's own producer name and
a key that ends in the fact's id, and an execution whose commit the Kernel's
log holds writes nothing, so a window sent again, also after a restart, writes
nothing for it, and a later turn that uses a call's id again is judged as the
execution it is. A fact's id is new to the Kernel when its commit writes: the
commit looks the id up under the Kernel's writer, on a new lineage and in
place of a live fact alike, and an id that a row of another writer holds
leaves that row as it is and the call's result unwritten; the daemon reports
it on stderr, and the call is settled. The Kernel bars the supersession of a fact
that a disposition has rejected, contradicted, or quarantined, which are the
dispositions that hide it from `explicit_search`: a later result of that
command writes nothing and its call is settled, so the hidden text reaches no
new fact. `tool_failure` and every `tool_failure:<text>` are reserved as a
`source_id`. A host `kernel.commit` whose `insert_decision` or
`insert_observation` names one answers `invalid:invalid_input`, unless the
Kernel answers the commit from the receipt of an earlier one. In the same
way, an `insert_decision` whose `object_id` passes 512 bytes or whose
`source_id` passes 8,192 bytes answers `invalid:invalid_input` and writes
nothing, and so does a `supersede_decision` whose successor passes either
bound, after every check below, after the check that a live fact to fold
into is labeled at least as restrictively as the replaced fact (which
answers `invalid:admission_policy`), after the check that its revision (or
the revision of a live fact to fold into) passes the replaced fact's, which
answers `invalid:revision_not_advanced`, and after the Kernel's bar on a
replaced fact, or a live fact to fold into, whose own latest admission
quarantined, rejected or contradicted it (`invalid:admission_policy`).
These two bounds stand ahead of the 512 KiB that bounds
every other id. So a fact that an earlier build stored with a longer
`source_id` takes no successor of its own, though it can fold into a live
fact of its lineage when the request's `source_id` is within the bound, and
none folds into a fact stored with a longer `object_id`; retiring either
stays open, and the fold and the retirement are both subject to what a route
that names a principal is refused (above). A
`supersede_decision` that the Kernel answers from no receipt, and whose
domain and project scope the route accepts as for any `source_id`, reaches
these checks in this order. A replaced fact that is missing or stands in
another project answers `invalid:not_found`, as on any `source_id`. After the
check of the replaced fact's user authority and, on a route that names a
principal, of whether the fact stands under the project alone (above), a
replaced fact on a reserved `source_id`, and a request that names one for its successor, answer
`invalid:admission_policy`. Then the fact to fold into is looked up: one that
stands in another project answers `invalid:not_found`, live or retired, and a
live one of the bound project on a reserved `source_id` answers
`invalid:admission_policy`. A
`kernel.artifact.ingest.begin` whose upload id, digests, page layout,
`provider_egress`, and size the route accepts as for any `source_id`, and
whose `source_id` is one, answers `invalid:invalid_input`, ahead of the check
of its operation key. The MemoryReviewer forms no proposal that targets a
fact on one. Retiring a fact and recording a disposition on it stay open, but
for what a route that names a principal is refused (above).

A `kernel.commit` that passes its earlier checks refuses, before looking for a
receipt, an `insert_decision` or `supersede_decision` whose spec has a
reserved `object_id` or `decision_id`, or an `insert_observation` whose spec
has a reserved `object_id` or `observation_id`. It answers
`invalid:invalid_input` and writes nothing, whether or not the id is held. A
`kernel.artifact.ingest.begin` that passes its earlier checks answers
`invalid:invalid_input` for a reserved artifact `object_id` and neither starts
nor resumes an upload. The reserved id prefixes for these checks are
`project:`, `domain:`, `verattest:`, `verattestdec:`, `verwitness:`,
`verwitnessobj:`, `nfu_`, `dnf_`, `nfd_`, `bom_`, `bod_`, `bor_`,
`hrp_`, `hrd_`, `hrr_`, `srcev-object:`, `anchorobj_`, `curcapobj:` and
`memory-classification:`. If an `insert_decision` or `insert_observation` attempts to insert a nonreserved
`object_id` that the store already holds, the commit answers
`invalid:already_exists` and writes nothing, whether the holder is live or
retired, in the bound project or outside it. This reservation does not rewrite
rows stored by earlier builds.

If `kernel.artifact.ingest.finish` reaches the insertion of a new evidence row
under an `evidence_id` that the store already holds, it answers
`invalid:already_exists` and stores no new evidence row, whether the holder is
live or retired, in the bound project or outside it, and whether the bytes are
the holder's or others. `invalid:already_exists` alone does not establish that
the `evidence_id` is held.

The task reads each result ahead of the capture publication gate and judges it
under the gate, which it takes by polling: it reads the Kernel's log for the
call's commit, the two newest decisions on the command's `source_id`, the
newest one's text as it stood while live, the log for that fact's commit, and
the session's count, and commits. The waits for a Kernel connection of one
judgment end at one 5 s deadline, its reads of the log and of the lineage stop
at that deadline between steps of their statements, and a daemon shutdown ends
them the same way. The daemon's memo of judged calls stands in one Kernel
history. A pass compares that history with the one the Kernel holds before
the memo filters its window, and gives the memo's calls up when a restore has
installed another, so the pass hands the window's results off again. A
judgment reads the Kernel's history ahead of its other reads, and its commit
requires that history under the Kernel's writer: a restore that installs
another history between the reads and the commit leaves the judgment's fact
unwritten and its call unlearned, and the daemon gives up its memo of judged
calls. A task judges under one history, the one its pass filtered the window
under or the first one it reads, and ends when the Kernel holds another, so
the session's next pass judges the window's results, in window order, against
the history the Kernel holds. A judged call is learned while the memo stands
in the history its judgment read: when another pass has given the memo's
calls up in between, the call stays unlearned and the task ends, and a memo
that stands in no history holds no judged call. A commit that the Kernel answers from the
receipt of an earlier commit of the same execution writes nothing and settles
the call: the history the Kernel holds has that execution's commit. A
`session.delete` that passes the check under the capture gate retires the
session's place in the daemon's memo of judged calls before it changes either
store and again as it releases the gate, in one step with respect to a pass's
handoff, so a task handed off before that delete or while it holds the gate
writes nothing after it, also when the delete ends partway. A fact committed
before the delete stands, and a pass of the session
that hands off after the delete writes as before. A session writes at most 64
such facts in a project, resolved copies included. The count is the number of
the session's commits under the recorder's producer name that the Kernel's
commit log holds for the project, read from the log's index up to 64 entries
at each write, so a fact that another session supersedes, a retired fact, and
a restart leave the count as it is. The daemon remembers 1,024 judged
executions, by project, for each of 256 sessions, and a full session entry gives up the
call it learned first; a session past the 256 takes the place of the oldest
session that runs no task, whose results are judged again on its next request,
where the Kernel's log stops a second write of a call that wrote a fact. The
task limit, the entry of judged executions, and the fence of `session.delete`
follow the session id, as the session lane of section 7.10 does. One session
id routed under two project roots has one task at a time and one entry of
1,024 judged executions for both roots: a pass under either root that finds
the task of the other running hands off nothing, and a `session.delete` served on a
route of either root retires the handed-off tasks of both, whose results a
later pass of each root judges. A fact, its id, the count of 64, and the name
of a judged execution carry the project, so each root's facts stand in its own
project and a call judged under one root is judged again under the other. A
Kernel history that cannot be read, a busy or failing Kernel, a Kernel whose
handle a failed restore has closed, a fact another writer changed under the
judgment, and a read that names a commit past the Kernel's tip end the task
with the call unlearned; any other refusal of the
Kernel to a judgment settles the call. A result that
writes nothing for a reason an operator can act on is reported on stderr by a
fixed sentence that holds no text of the result: a tool name or an id that the
redactor refuses or that holds a control character, U+2028, or U+2029, a
command line or a composed fact that the redactor refuses, a newest decision
the recorder did not write, two decisions that
share the greatest revision of a `source_id`, a fact's id that another row
holds, and a refusal of the Kernel. A
panic of the task is reported through the daemon's redacting panic boundary
with the gate released, and its call stays unjudged.

### 7.10 Transform

This section specifies the `transform` method family on the Context route: the per-session admission outcome (Section 7.10.1), the discovery method (Section 7.10.2), the `transform` request (Section 7.10.3), its outcomes and errors (Section 7.10.4), and the response with the coordinates of its recipe (Section 7.10.5). The family has one shape, and a consumer and daemon of one build speak it together.

#### 7.10.1 Per-session admission and `session_busy`

Once a transform pass has passed the check of Section 7.2, the daemon admits it through its global admission; a pass the global bound refuses answers the `queue_full` error of Section 7.4, unchanged. An admitted pass then joins its session's lane, keyed by `session_id` whatever route carries the request. A lane holds at most one active pass and one waiting pass, and passes execute in the order they joined. A waiting pass holds the bytes its request was charged, but no unit of blocking work and no store connection; its wait counts against its own request deadline, and a cancelled or expired wait leaves the lane. An active pass keeps its place until every unit of its blocking work, every emergency wait, and its final settlement have finished, so a cancellation cannot let the next pass start while a unit of the cancelled pass can still commit. An emergency pass's waits share one `EMERGENCY_WAIT_BUDGET` (3 s), inside the plugins' 5 s transform deadline: a pass that waits on a live history summarizer run and then fires one inline waits at most that budget in total. A pass whose read finds a file or a document to list can also wait up to half a second in all in its first unit, holding that unit, for the history reader of Section 7.9, one deadline its `NAMED_FILES` and `CHANGED_DOCS` asks share; that wait is outside the budget, and the two together leave 1.5 s of the deadline. A history summarizer run that outlasts the budget keeps running, and its publication folds on a later pass. An applying page series or a live collection owned by another route refuses an unpaged pass of the same session with `authority_transform_page_in_progress` before the lane. A waiting unpaged pass checks again when it activates and neither discards a collection that began while it waited nor runs alongside a page series that would have refused it before the lane. A pass refused `session_busy` leaves the collector unchanged.

A pass that finds its session's lane holding an active and a waiting pass is answered at once with a response whose `status` is `"session_busy"` and whose `action` is `"SESSION_BUSY"`, carrying no recipe (`operations` absent) and `committed: false`. The daemon changes no session state for it: `row_version`, `meta`, and the stored history segments are as they were. `status` is the transform status discriminator (`"ok"`, `"session_busy"`, `"boundary_unknown"`); `session_busy` is not an error code and is not retried by the transport. A consumer MUST treat it as a declined pass: it publishes nothing from the response and promotes no per-session state. The status set may grow: a consumer MUST treat a response whose `status` it does not recognize as a declined pass in the same way.

#### 7.10.2 `transform.boundary`

`transform.boundary` is a read-only method on the Context route. Its body is `{"method": "transform.boundary", "session_id": string, "before_sequence"?: integer}`; the envelope's `kind` and `project_root` are also accepted. `session_id` MUST be a non-blank string (not empty and not only whitespace) naming the route's bound session, and `before_sequence`, when present, MUST be an integer whose magnitude is at most `2^53 - 1` (a JavaScript safe integer); `null`, a fraction, a string, or a larger magnitude is refused. A body with any other field, including a field named `v`, a missing, non-string or blank `session_id`, or an invalid `before_sequence` answers `invalid_params` before the route is checked. A route bound to another session answers `session_mismatch`, and an unbound route `route_unbound`. Behind these checks the answer is `store_unavailable` while no store is open, and `session_unresolved` where Section 7.2 refuses the session to the principal that the route names. A consumer MUST treat any error answer, including `unrecognized_request_shape` and `session_unresolved`, as a declined discovery, never as an exhausted one. Both plugins tell their user of `session_unresolved` here as they do where a `transform` is answered so.

The answer is `{"anchors": [{"mid": string, "sequence": integer}]}`. An anchor is a history segment's end message: `sequence` is the segment's primary key and `mid` the bare message id of its end block. A segment's end block id is an anchor only when it has the form `<mid>#<index>`, where `<mid>` is non-empty and contains no `#` and `<index>` is one or more ASCII digits. A `sequence` can be reused after a suffix removal, so an anchor is identified by its `(mid, sequence)` pair, not by `sequence` alone. The page lists the anchors whose `sequence` is at or below the rendered boundary (the segment whose end block is the core boundary id, or, while a revert's removal has committed and its fold has not, the newest surviving segment, or, when the removal left none, no coverage; the next pass sends `null`) and below `before_sequence` when present, newest first with strictly decreasing `sequence`, at most 4,096 of them. A segment newer than the rendered boundary is never listed. During a deferred revert the page is capped at the proved surviving row and is empty where none is proved; that cap is kept in session metadata with the survivor's identity and revert epoch. A successful discovery answers an empty page where the daemon holds no coverage. A consumer walks by passing the last `sequence` of a page as the next `before_sequence`; an empty page ends the walk. Every production writer of history segments appends at the newest sequence or removes a suffix, so an empty page is complete evidence for the anchor set as of the walk. A segment whose end block carries no message id is not an anchor and is not listed; such segments are skipped and never shorten a page, so an empty page still ends the walk only when no anchor remains. A segment whose `sequence` has a magnitude above `2^53 - 1` is not listed either, so every `sequence` in a response is a JavaScript safe integer. The method changes no state.

#### 7.10.3 The `transform` request

A `transform` request is one JSON object on the Context route, discriminated by `"kind": "transform"` or `"method": "transform"`, answering the route's bound session. Unknown fields are ignored and never read, including a field named `v`, the former carriers `absolute_ordinal`, `declared_trim`, `tail_delta`, and `full_array_fingerprint`, and the former opt-in `serve_native`: a body carrying any of them is served exactly as the same body without them. Its fields:

| Field | Presence | Value |
| --- | --- | --- |
| `boundary` | required, may be `null` | `{"mid": string, "sequence": integer}`: the history segment whose end message the window starts at, as `transform.boundary` lists it; `null` starts the window at the first message of the consumer's array. Where the window ends is the window rule below |
| `suffix_follows` | optional, default `false` | boolean: the consumer's array goes on behind the window and stays in the model's request as the harness made it, so the window's last message is not the newest one, and a message that the window does not hold can stand behind it |
| `session_id` | required | the bound session |
| `base_revision` | required | opaque revision token (1 to 128 UTF-8 bytes) naming this attempt's input snapshot |
| `previous_output_revision` | optional | the revision of the consumer's retained, applied output, when it offers one |
| `serializer_profile` | required | `owned-llmrunner`, `pi`, `opencode-aisdk`, or `claude-code-anthropic` |
| `render_config` | required | string; a change is a render-configuration change |
| `native_messages` | the window of `pi` and `opencode-aisdk`, empty when absent; absent for the other profiles | the window in the harness's native form, one value per host message in host order: an OpenCode message, or for `pi` a row `{"id": string, "type": string, "parentId": string \| null, "message": AgentMessage}` whose `type` and `parentId` are those of the session entry the row was built from; the row of a message entry whose message has the role `user` MAY also carry `"userTyped": false` beside `message`, never inside it, the plugin's record about the entry: the plugin's read of the entry, in the order its memory capture reads it (what this process paired with the entry, typed text or nothing, else the latest `eidnara-typed` record on the branch that names the entry with another text than the stored text, else the stored text), offers something other than the stored text, typed text that differs or nothing, so the plugin does not offer the stored text as the user's, whether or not the user typed it. `false` is the member's only value, and the plugin never sends `true`; a row that carries `type` and no member is one for which the plugin holds no such record. A row that carries `"userTyped": false` MAY also carry `"typedLine": string` beside it, never inside `message`: the typed line that the plugin's read of the entry offers, sent only where that offer is a nonempty string and the entry's stored text (the message's text blocks joined by newlines, or its bare string) begins with it, so the member repeats the start of the entry's text as the plugin reads it and brings no other text. The row of a message entry whose message has the role `user` MAY carry `"typedAt": integer` beside `message`, with the two members or without: when Pi took the input that the message was made from, or the command where `/eidnara-aug` sent it, in milliseconds from 0 to 2^53 - 1, since Pi can stamp the message later. The plugin leaves it out where it can lay the entry to no input, and where it offers the stored text and the message's `timestamp` is at most one second later. For source capture and for the named files the earlier of it and the message's `timestamp` is when the message was said. For the named files a row without `"type": "message"`, and one with `"userTyped": false` and no `typedAt`, say no sure time, so where capture was seen off once (section 7.9) their turn records none. The plugin sends no `typedLine` where it offers nothing, or text that the stored text does not begin with. None of `userTyped`, `typedLine` and `typedAt` enters a source-unit digest, memo key, cache key or model input as a member, and `typedAt` is the revision of the row's source units where it is the earlier time; the client's whole-row history digest and the transform page digest cover them as they cover every key of a row. A row whose entry the plugin cannot read, and a row of a message entry whose message differs from the message the entry holds (a `context` handler that ran before the plugin's changed it), is `{"id", "message"}` alone. Pi 1.8 entries that contribute no message to the `context` event contribute no row: a system message entry, and an entry whose latest context edit on the branch has a `null` replacement. A message entry whose latest context edit replaces its content gives a row of the replaced message, compared with the message the entry holds by the rule below, so a replacement that changes the message gives `{"id", "message"}` alone; a custom message entry whose latest edit replaces its content is named by the replacement content. The plugin reads the two messages as equal when they serialize to the same JSON text. It serializes a message only after a walk has admitted that message and the entry's as plain JSON data: the walk reads own data properties, so the comparison calls no code of either message, and it refuses a message that holds, for example, a cycle, more than 256 levels, an array hole or an `undefined` item, an accessor, a proxy, a `toJSON`, a class instance, or a value JSON cannot hold. A message the walk refuses reads as changed, and so does a message whose walk, together with its entry's, does not fit in what the comparisons of the pass's attempt have left of 128 MiB, charged as a capture charges a window. A pass that reads its window again after `boundary_unknown` (section 7.10.4) is on its second attempt and compares that read within its own 128 MiB. An attempt compares the newest rows of its window first, so the rows that lose `type` in a window past that charge are its oldest. A live entry that holds a value the walk refuses, such as a class instance in a tool result's `details`, reads as changed until the session is loaded again from its file, although no handler changed it. The message of such a row goes without its `details`, of which the daemon reads only `fullOutputPath` and `truncation.truncated`, so that the value refuses no pass; Pi keeps its own message. A plugin sends the `nestedCalls` of a Pi tool result inside `message` as the message it was given holds it, also where it drops `details`, and leaves the member out where Pi recorded none. The comparison alone gives these guarantees: the plugin names a row's entry by the message's `role`, `timestamp`, and `toolCallId`, and for a custom message or a branch summary by its content fields, which it reads as ordinary properties. A row holds the message the handler returned, but for the `details` of one that the walk refuses. The pass records each row's content in the synchronous step that compares it and checks that record again before it serializes the request, before it serializes a page series again, and before it publishes the response, so a message of any row that changes in place while the pass awaits, and a `toJSON` that appears on `Object.prototype` or `Array.prototype`, decline the pass. The daemon reads `type`, `parentId`, `userTyped`, `typedAt`, and the shape of `typedLine` for source capture, `type`, `userTyped` and `typedAt` for the named files, `userTyped` and `typedLine` for the summarizer's lift evidence, and `type` for failed-command facts (section 7.9). The lift evidence takes no text of a row that carries `userTyped`, with any value, as the user's, but for one part: where the row carries `"userTyped": false` and a `typedLine` that source capture admits, and the row's first text block begins with that line, the evidence reads the line's bytes at the start of that block as it reads the same bytes of a row without `userTyped`, and takes nothing behind them, in that block or a later one, as the user's. A `typedLine` that the first text block does not begin with gives the row no user text and is no refusal: the plugin compares the line with the message's text blocks joined, the daemon with the first alone. A row without `type` or whose `type` is not `"message"` contributes no source, is counted as an adapter refusal, and names no execution of a command; a row whose `userTyped` holds a value other than `false` or stands beside a message whose role is not `user`, a row whose `typedLine` is not a nonempty string or stands beside no `"userTyped": false`, and a row whose `typedAt` is no such integer or stands beside a message whose role is not `user`, contributes no source and is counted as an adapter refusal, and the lift evidence reads a row with such a `typedLine` as it reads the row without it; the text of a row with `"userTyped": false` is admitted as untrusted repository text, with or without a `typedLine`, the line's own bytes included. None of the five members enters the CK window or the transform's memory checkpoint (of `userTyped` the Pi codec keeps a mark on the blocks it decodes from a row that carries the member; of a `typedLine` that the lift evidence reads, the line's length in bytes on the row's first text block; and the daemon serializes neither); a recipe matches whole rows, so a row's `type`, `parentId`, `userTyped`, `typedLine`, and `typedAt` can decide whether an unchanged message keeps from the previous output or from the input |
| `messages` | the window of `owned-llmrunner` and `claude-code-anthropic`, empty when absent; absent for `pi` and `opencode-aisdk` | the window in CK form, in canonical order: `[{"mid": string, "ck": CK message}]` |
| `usage` | optional | `{"current_total_input_tokens", "context_limit_tokens", "final_wire_input_tokens", "final_wire_trusted"}`; `current_total_input_tokens` is what the provider counted for the latest answered request, or the consumer's count of the request that it is about to send where that would pass the model's limit; a pass counts its input tokens against a soft limit. A usage whose first two members are not both zero gives both: its `context_limit_tokens` where that is at least 1,024, else the `usable_soft` of the request's `geometry` where that is at least 1,024, else 200,000. Where the usage is absent or both are zero, the input is the session's saved `current_total_input_tokens`, or 0 where none is saved, and the soft limit is that `usable_soft`, else the saved limit where that is at least 1,024, else 200,000 |
| `geometry` | optional | `{"usable_soft": integer, "usable_hard": integer, "derivation": string}`; the emergency threshold of 95 percent alone counts against `usable_hard` where that is at least 1,024, and against the soft limit of the `usage` row where it is smaller or no geometry comes |
| `prev_response_cache_usage` | optional | `{"cache_read_tokens", "cache_write_tokens"}`; a malformed value is dropped |
| `mid_turn`, `is_subagent`, `tool_present` | optional, default `false` | booleans |
| `todo_tool_present` | optional | boolean |
| `working_directory` | optional; `pi` sends it for a session that has a project identity and whose working directory lies beneath the project root | string: the session's working directory, at its physical path, relative to the project root at its physical path, with `/` separators, empty for the root; the named-file records of Section 7.9 are taken for a request whose value is empty, where the relative path a `read` call opens names the file of that path and a `bash` command line is matched by its spelling from the project root, and a request without the field or with another value records none; the daemon keeps the value no longer than the observation |
| `provider_id`, `model_key`, `cache_ttl`, `upgrade_state`, `provider_error` | optional | strings |
| `system_prompt_hash` | optional | prompt digest used in the pass's render identity; `""` means unknown |
| `prev_response_completed_at_ms`, `request_observed_at_ms` | optional | unsigned integers (milliseconds) |
| `effective_execute_threshold`, `history_budget_tokens` | optional | numbers |
| `protected_tags` (default 20), `clear_reasoning_age`, `detected_context_limit` | optional | unsigned integers |
| `memory_enabled` | optional, default `true` | boolean: the consumer's own reading of `memory.enabled`, which `pi` and `opencode-aisdk` send with every pass. For a pass that carries `false` the daemon composes no project memory and reads no record, as for a pass on a route whose memory is off (Section 7.12), and the first such pass rebuilds m0 without its memory (Section 7.9); and the pass hands nothing to capture. `true`, or no member, changes nothing and turns on no memory that the route's configuration turned off. A value that is not a boolean fails the request, and no pass is served. A daemon that predates the member ignores it as an unknown field and serves the pass by the route's configuration alone, and no answer tells the consumer so |
| `provider_timeouts_ms` | optional; `opencode-aisdk` sends it where its harness sets such a limit | object: for each of `anthropic`, `openai`, `google` and `amazon-bedrock` on whose whole request the consumer's harness sets a limit, a member of that name with the limit, an integer of milliseconds from 1 to 2^53 - 1. For OpenCode that is `provider.<id>.options.timeout` of its joined configuration where it is such a number; for any other value, as for `false`, which OpenCode takes for no limit, the consumer sends no member. It leaves the field out where none of the four has a limit, and for a session that OpenCode names in another folder than the one that its instance was started in, whose configuration it has not read; a session whose folder OpenCode has not named goes by the folder that its calls are routed under. The daemon waits for the answer of each model that it asks in a summarizer run which this pass fires, or which `session.wrapup` fires from this pass, for the smaller of its own 600 seconds and the member of that model's provider. A member under 600,000 counts from the daemon's first send of the model's run to the host, so the host's answer to that send, the run's wait for a free place and the start of the harness that makes the call count in it. A send that is repeated begins no new count, and it goes also behind the end of that time, where it finds the run that the first send began or begins one. The answer to the send names the run, so the daemon waits for it without this bound. With the name it writes the run into the session's row and looks for the run's answer. Where the name came behind the end of that time, this first look has a second of its own, so that it takes an answer which the host retains, a failure as a summary, and the run is cancelled where that second brings none. So a run can go on past the member for as long as the answer to its send is under way, and a second more. The daemon's own 600 seconds count from its wait for the answer, as without the field. The limits are fixed when the summarizer run begins, and no later pass of this route or another changes them. Where the member is the smaller and the wait ends at it, the daemon looks for the answer no second time and cancels the model's run, and `history_summarizer.model_failures` names the limit for that model (Section 7.6) where the summarizer run gives no summary. It asks the next model of the chain where there is one and the cancel is confirmed. Where the cancel is not confirmed the run can go on, so the failure backoff holds for the 660 seconds that the daemon waits and looks for a run without such a limit. A wait that ended so adds no failure to the chunk's count, so it brings a placeholder no nearer. Where the summarizer run gives no summary and no other end of it counts against the chunk, the wait counts once, as a run over its time, under the provider of the last model whose wait ended so: the next chunk that begins at the same message is built under half of the budget, down to a sixteenth, and a chunk that ends on the last message it is given gets no further run behind four of them until the request stands at 95 percent of the model's hard limit, as behind the daemon's own bound. An end of another model of the run that counts, as a content filter's stop does, counts as it does without the field. A run that ended so is counted under its provider and that provider's member: a pass whose member for that provider is another, or none, forgets the runs that ended at the earlier one, and it forgets no run that ended at the daemon's own bound and no failure. So the halvings of such runs end behind a limit that the user changes for that provider. A run that began under the earlier member and ends behind that pass is counted under the earlier one, and the next pass forgets it. A member of 600,000 or more changes nothing there. A run that the daemon takes up again behind a restart is waited for by the daemon's bound alone and counts by its own end: the end of an earlier model of its firing at the limit is forgotten with the restart, and so it is where the run gives way to a later pass ahead of its next model. A judging of the block order goes by the member of the `memory.capture.next` that starts it (Section 7.9), and by no pass. The field bounds no other model call of the daemon. A pass without it, as of `pi` or of a consumer that predates it, sets no limit. A member of another name is ignored. A value that is no object, as `null`, or a member of the four that is not such an integer, fails the request, and no pass is served. A daemon that predates the field ignores it as an unknown one |
| `auto_search_enabled`, `auto_search_score_threshold`, `auto_search_min_prompt_chars`, `terse_text_compression_enabled`, `terse_text_compression_min_chars` | optional | the automatic-hint and compression switches |
| `prompt_surface_preset`, `prompt_surface_model_key`, `prompt_surface_config_identity`, `prompt_surface_tool_descriptions`, `prompt_surface_guidance_override` | optional | the prompt-surface selection; a blank tool description is `invalid_params` |
| `channel2_nudge_state`, `channel2_delivered_id`, `emergency_recovery_armed`, `emergency_recovery_no_head_escape`, `detected_context_limit_model_key` | optional | host delivery and recovery state |
| `lineage_switched`, `descent_edge_id`, `prior_conversation_key`, `prior_epoch`, `new_epoch`, `constituents`, `compaction_observed` | optional | the lineage owner's descent edge; absent means no switch. An entry of `constituents` is `[prior key, new key, epoch]`, two strings and an unsigned integer. The edge is well formed where `descent_edge_id` is not 0, `prior_conversation_key` is not empty, `constituents` has at most five entries, and the new key of the last one, where there is any, is `session_id`. A pass with an edge that is not well formed, and one marked `is_subagent`, descends from nothing |
| `transform_page_id`, `transform_generation`, `transform_page_index`, `transform_page_total`, `transform_page_complete`, `transform_page_digest` | paged requests only, all or none | the paging rule below |

Pi owns its system prompt. Eidnara leaves sections contributed by later `before_agent_start` handlers in place. On Pi 1.8 and later a date in a custom prompt reaches Pi as its author supplied it, even when it changes between turns.

At `context` entry, Eidnara observes the structured prompt Pi replays from the current branch's compaction-aware projection, including the prepared patches for this turn. If a `before_agent_start` handler forced a whole prompt, Eidnara observes that text instead, including an explicitly empty prompt. The digest uses the same prompt-surface preset as the pass. This observation precedes request-only edits in `context_with_system` and provider payload hooks; it does not identify the final serialized request.

When `system_prompt_injection.enabled` is false, the text contains a nonempty `system_prompt_injection.skip_signatures` substring, or the prompt read fails for an identified session, a pass sends `system_prompt_hash: ""` in place of any earlier digest. A successful observation of empty text has a digest. If only token estimation fails, the digest remains available.

Other Pi extensions. A Pi extension runs in the plugin's process with the plugin's privileges and can read and write everything the plugin can. The plugin's guarantee toward another extension covers a `context` handler that edits messages before the plugin's handler runs, and a context edit an extension persists: the comparison of the `native_messages` row recognises a message that differs from its entry's, its row carries no entry `type`, and the row yields no failed-command fact and no retained source span. It covers as well two changes that such a handler makes to the array: a message of the role `user` or `custom` that the session does not hold, and a note that is left out, which is a session message of the role `custom`. The window then holds the session's own messages, as Pi projects its branch, each in the array's form, and the consumer makes both changes again in what goes to the model. A message that the handler put in goes out by itself, behind the message it stood behind or, where a history segment covers that one, ahead of the first message that is kept, and it counts against the limit with its whole length. Of a note that is left out, the row is `{"id", "message"}` with the message `{"role": "custom", "content": "[left out by another extension]"}`; a later pass that has the note again reads as edited. A history segment that was made while the note stood in the request keeps what it says of it, and one that was made while the note was out has the mark alone. Where the array differs from the session in any other way, as by a message of another role that is missing, moved, doubled or put in, or by a compaction summary with another text, the consumer declines the pass and says so to the user. An answer that failed, and that Pi drops ahead of its retry, is no such difference. The guarantee ends there. An extension whose code runs inside the plugin's pass, or that changes an object the pass reads while the pass runs, is outside this contract: for example an accessor on a field the pass reads as an ordinary property, a value whose raw-JSON brand or prototype changes after the comparison, a buffer over shared memory, or a handler's array that changes length during the pass. The content rechecks of a row decline the pass for the in-place changes they observe; they are a safeguard, and this contract states no outcome for such an extension. An extension that writes an `eidnara-typed` record is outside the guarantee too, in one direction for a whole row: a record that holds another text than the entry's stored text, or none, takes a row out of the user's words (for the lift evidence alone, one whose nonempty start of the stored text opens the row's first text block takes out only what stands behind that start), and no record puts one back (for the lift evidence alone, a later record that holds such a start puts back that start and nothing behind it), since a record that holds the stored text hides no earlier record. While the process that paired the entry holds the pairing (the latest 1,024 pairings of a session, until its runtime shuts down or reloads) the pairing outranks every record, and a unit the daemon admitted keeps its class.

Native derivation. For `pi` and `opencode-aisdk` the daemon derives the pass's CK window from `native_messages` after the boundary, profile, window-shape, and `base_revision` checks and before any projection or effect of the pass, through the profile's codec: the Pi codec turns each row into one CK message whose `mid` and `meta.harness_id` are the row's `id`; the OpenCode codec turns each message, OpenCode's own compaction summary message included when it is the first or second value of the submitted `native_messages`, into one CK message whose `mid` is its `info.id` (else its own `id`, else a hash of the message as the daemon takes it, which on a route whose list names a tool, is invalid or cannot be read is made without what the message holds of a transient result or of a transient given file and without the parts of a summary that OpenCode made itself), leaving out only a message whose `info` holds `summary: true` and `finish: "stop"` and that is the third or a later value of the submitted `native_messages`, counted from one at the window's first message whether `boundary` is `null` or declared (an older compaction's summary message inside the tail OpenCode kept), and keeping every other message's host position, which names its synthetic tool-call ids. A failed tool call whose `state.metadata.interrupted` is `true` (one that the user stopped) has one error text as its result, as OpenCode sends it: `state.metadata.output` where that is a string, an empty one too, else `state.error`; no other output or attachment that the part still holds is read, and an edited result goes into the field it was read from. Every later rule of this section reads the derived window as `messages`. The derivation's bounded allocation is charged to the pass's resident reservation before it runs, so a window the pass cannot fund answers before any effect: `invalid_params` ("request body needs more resident bytes than this host can hold") when the host can never hold it, or `queue_full` while other requests hold the pool.

No field carries an ordinal. A message's ordinal is the daemon's: the head of a window with a resolved non-null `boundary` takes the declared segment's end ordinal even if that head is synthetic. Only this ordinal and the matching end identity are proved, not the synthetic message's content; each later non-synthetic message takes the next integer; with `null`, the first non-synthetic message is 1, or the session's lineage continuation base plus 1. A synthetic message followed by a non-synthetic one takes the ordinal before it (0, or the anchor's, when none precedes it); a trailing run of synthetic messages continues the numbering. An `ordinal` member of an ingress message or of its CK `meta` is ignored and never echoed.

Window rules. With a non-null `boundary`, the window starts at the message `boundary.mid`; the first message MUST be that mid. With `null`, it starts at the first message of the host array, whatever that message is. The window goes to the end of the host array. While the consumer's configuration lets Eidnara fold and what stands from the window's start on exceeds the window cap (800 blocks or 32 MiB of CK block bytes, as the consumer counts them, without the message that `boundary` names, since a segment covers it), the window ends at the message that reaches the cap, or later, behind the last result of its tool calls; the request then carries `suffix_follows: true`, and the consumer publishes the daemon's output in the place of the window and leaves every host message behind the window in the request, unchanged. So a host message is in the window, or behind it, or under a history segment, but for one of the window that the native derivation leaves out. A part that another plugin of the harness has added to a message, and that the harness has not stored, is none of that message: a consumer that can tell it leaves it out of the window and sends it to the model by itself. A whole message that another Pi extension has put in is none of the session either ("Other Pi extensions" above). Each fold moves the start of the next window on, until a window reaches the end of the array. The daemon folds no subagent session, so nothing would move its window on: the window of a request with `is_subagent: true` goes to the end of the host array, whatever its size. A consumer whose configuration withdraws fold authority submits its array to the end, so an additive pass serves every host message that the native derivation does not leave out, after the messages the daemon inserts ahead of them. A consumer whose configuration has `compaction.edits` at `true` and lets Eidnara make no summary submits its array to the end as well. A session's applied fold authority can stay native after its configuration lets Eidnara fold, until a bind's first pass applies the change while the session is quiescent and no sibling binding is open, and a pass served under it names native authority in its response (Section 7.10.5). A consumer submits its array to the end while its latest transformed response names native authority. A harness can hand over an array for a summary of its own that leaves its newest messages out, as OpenCode does for `/compact`. A window over that array would show the daemon a session in which those messages are gone, so a consumer sends none unless its latest transformed response names native authority, and leaves the array as the harness cut it.

A window that a suffix follows. The daemon processes and serves it as any other, with these differences. It holds the window to be at the cap, whatever its own count: it fires the History Summarizer and folds a published segment as Section 7.10.4 says for a window at the cap, under the same fold authority, in-flight, backoff, persisted-message and tool-arc gates, and a subagent session still folds nothing. It takes nothing for the newest message or for the turn's own: it decides no automatic memory hint, adds no reminder to a tool result and moves none of the state that such a reminder is decided by, reads no to-do list and makes or moves no to-do pair, serves the frozen one where the message that it stands behind is in the window, keeps it unserved where that message is not, and clears it where a fold has covered that message, records no newest message for a note's anchor, keeps no snapshot for `session.wrapup`, which answers that no full transform has been observed, gives no message the mark of a pause before the current prompt, records no named file (Section 7.9), and holds no pass back for a tool call that waits for its result, since that call stands behind the window; `mid_turn` says only that a turn is under way. The user's message that an answer holds beside a segment (Section 7.10.4) is chosen in it as in any other. It takes no absent message for gone unless the window shows it: a message selected by a running History Summarizer is withdrawn only when it is missing ahead of another selected message that is there, or from a window that reaches the last number of the run's range, or behind a message that the run does not read and that stands under a number of that range. A number inside the window is shown by the message that stands under it, so what the window shows disproves a history segment here as it does in a whole array (Section 7.10.4). Where the last number of the rendered segment or of a later one lies behind the window's last number, and nothing in the window speaks against that segment, as its end message under another number does, the daemon under Eidnara's fold authority answers `boundary_unknown`, and the consumer's second attempt, whose window goes to the end of its array, shows whether the message is there. Message ids are unique within the window and at most 128 UTF-8 bytes each; the daemon refuses a repeated or longer `mid` and does not look outside the window. `session_id`, `render_config`, `system_prompt_hash`, `upgrade_state`, `provider_id`, `model_key`, and `prior_conversation_key` are at most 256 UTF-8 bytes each. `sequence` MUST be an integer whose magnitude is at most `2^53 - 1`.

Tool pairing rule. A tool result answers a tool call in the same window: the call is in the nearest earlier assistant message, and the daemon refuses a window holding a result with no such call. The window's head message is the exception when it is the resolved anchor's end message (every anchored resolution of Section 7.10.4; a first pass and a `null` pass that resets the session have no anchor): the history segment that ends on that message covers the calls its results answer, so the daemon projects the head's tool results without a call in the window. Every later message's tool result still answers a call in the window. For the rule of Section 7.2 the daemon takes the head's tool results as covered whether or not the head is a resolved anchor's end message. A consumer therefore keeps a segment that ends on a tool result as its boundary and heads the next window on that result; its own array stays valid only while it keeps the message carrying the call, so an eviction that lands on such a result keeps from the assistant message carrying the call.

Paging rule. A request may be split into pages that share one `transform_page_id` and `transform_generation`, numbered by `transform_page_index` out of `transform_page_total`, the last marked `transform_page_complete: true`, each carrying the digest of its own content in `transform_page_digest`. The daemon concatenates the pages' window array, `native_messages` or `messages`, in page order, and each page's digest binds that array. `boundary` and every other non-array field are final-page scalars: a non-final page carries only `method`, `session_id`, `shadow_generation`, the paging fields, and array fields, and a non-final page with any other field answers `authority_transform_page_protocol_mismatch`. Every rule of this section applies to the request the pages assemble, so a final page without `boundary` answers exactly as the unpaged request would. A collecting series records the route incarnation of its first page. An unpaged request of its session can end that collection only when its own lane has activated and the collection is the one it found before the lane: it must belong to that route, to a route that no longer binds the session, or have received no new page for ten minutes. A live collection from another route is left intact. The daemon releases the staged pages and preserves any retained completed response. A valid noninitial page of a different route, id or generation answers `authority_transform_page_attempt_mismatch` without disturbing the current collection or renewing its idle time. An invalid page still gets its validation error. It can end only a collection with the same route, id and generation; both applying work and retained completed replies stay unchanged. A valid page zero of another series retains its replacement behavior: it releases the old collection and answers `authority_transform_page_attempt_mismatch`, so the new series can open on retry.

#### 7.10.4 Outcomes and errors

The daemon resolves a window against one snapshot of the session's coverage, without writing to that coverage, before any work of the pass that reads the resolved window. Two steps of Section 7.9 read the submitted window before it: the source checkpoint, which can queue capture sources, and the named-file observation, which writes nothing:

- The declared segment is the rendered boundary: the window is served as submitted.
- The declared segment is older than the rendered boundary, or `boundary` is `null` and the session holds coverage: the window shows messages ahead of the rendered segment's end, and the daemon asks whether that segment stands in it. A segment at or below the rendered boundary stands where its end message is in the window under the segment's own number and no message ahead of it there is unknown. The numbers are those of Section 7.10.3. A visible message without a stored identity speaks against a segment only where publication of that segment proved the identities of all the messages it read. A segment names its own end, so the first missing identity can still be that end, under the applicable number; the search goes no farther. The anchor of a lineage counts as known. Imported, archived and older segments without the publication proof still use their stored numbers and endpoints; this cannot detect a one-for-one interior replacement in such a segment. With a declared segment, the end message of the rendered one may also stand ahead of its number. The search for a surviving segment or a stale slice stops before the first visible message in the submitted prefix that no retained range covers. Blockless and synthetic messages, and system messages covered outside the folds, do not establish such a gap. This can conservatively reject a fold when a previously covered message moved to a gap number; it keeps the message in the request rather than assuming the fold read it there.
  - The rendered segment stands: the daemon slices the window to start at its end message and serves that window by the rules of this section (a stale slice); the consumer's coordinates are unchanged (Section 7.10.5). A newer segment is never cut at, since its messages are not yet rendered.
  - It does not stand, and an older one does: a revert through the newest one that stands, which with a declared segment is that one or one behind it. The daemon removes every later segment, with its transcript, and advances the revert epoch in one write; the same pass then folds from what is left (`HARD`) and serves every window message after the end message of the segment that stayed. So the response's `boundary` names that segment, and no response, no page of `transform.boundary` and no run of the History Summarizer goes on from a segment that a window has disproved.
  - None stands: the daemon resets the session (it removes every history segment and its transcript, returns the session's coverage state to its defaults, and advances the revert epoch) and serves the same request as a first pass, so the response carries `boundary: null`.

  This question removes nothing for a window that is refused. What it cannot see is a message that came in ahead of a window which starts at the rendered boundary, and a message that the session holds and that took the place of a covered one, so that the numbers are right. Before an automatic reset or suffix removal, including an edit cut or a HARD re-cut, the daemon checks the current stored range order behind the same row-version fence as the removal. Out-of-order ranges fail the pass (`transform_failed`) without removing anything, since a later segment can be the only one that tells of messages ahead of the one that stays. An explicit `session.recomp` can still reset a disordered store. A request carrying `lineage_switched` is an exception, since its array can be another conversation's. A switched pass or a pass with a failed lineage anchor check that proves a revert keeps the stored segments, serves the messages after the surviving row (the raw window where none survives), and names that row or `null` as its next boundary. Discovery and declarations are capped at the same durable survivor, even after a lost answer. The real rendered row remains the one to recheck, and the cap does not authorize removal. A later eligible pass removes the disproved suffix if it still sees the disproof, or lifts the cap if the rendered row stands again. A pass that still carries the switch defers again. Under native fold authority the daemon makes none of these automatic removals: it serves the pass additively and keeps the stored history segments. Under Eidnara's fold authority it makes them whether or not it makes the session's summaries. A pass that applies a change of the session's fold authority, in either direction, resets the session whatever its window shows. A pass that leaves a reconcile pending, as that of a switched session or one whose lineage anchor fails its check, starts no History Summarizer run and archives nothing.
- `boundary` is `null` and the session holds no coverage: a first pass, numbered from 1 at the submitted head. While Eidnara holds the session's fold authority and makes its summaries, a first pass whose window reaches half the window cap is a cold import: whatever the context pressure, it fires the History Summarizer for the span before its newest quarter of the cap (through the last message of a window that a suffix follows, where no earlier one can end the span), under the summarizer's usual in-flight and backoff gates, when that span ends on a persisted message that stands outside a live tool arc and whose CK `meta` does not hold `summary: true` (the OpenCode codec sets that member on every message it keeps whose `info` holds `summary: true`, so OpenCode's own compaction summary message ends no such span; this rule reads `summary: true` alone, whatever the `finish`, where the native derivation of Section 7.10.3 reads it together with `finish: "stop"`). Under native fold authority the daemon fires no History Summarizer, whatever the window size. The submitted head is the first message of the consumer's array (Section 7.10.3), so no message stands before number 1. A first pass whose window is at the cap fires as a window at the cap does, below. A session that holds history segments of which none is rendered yet also resolves as a first pass, but imports nothing cold while it holds one, and whether its segments still stand in the window is asked as said below. The pass that resets a session is served as a first pass but imports cold only from the next `null` pass.
- The declared pair is none that `transform.boundary` would list now, or a window that a suffix follows leaves open whether a message is gone (Section 7.10.3): `{"status": "boundary_unknown", "action": "BOUNDARY_UNKNOWN", "committed": false}` with no recipe (`operations` absent) and no `boundary` member. A pair is not listed where its `sequence` names no segment, or one that ends on another message since a removal, or one beyond the rendered or deferred boundary cap, or where the session has no rendered boundary. The daemon changes no session state: `row_version`, `meta`, and the stored history segments are as they were. One case differs: the first pass marked `is_subagent` of a session that was served as the user's own resets the session (Section 7.9), so a segment that its window declares names nothing any more. A consumer that declared a boundary rediscovers through `transform.boundary`, one that sent `null` sends `null` again, and either sends the pass again with a window that goes to the end of its array; it treats a second `boundary_unknown` in one pass as a declined pass.

A fold whose newest history segment ends on a message the window no longer holds runs `HARD` (a `SOFT` pass that would advance coverage to that segment folds `HARD` instead). It keeps the newest segment whose end message is in the window and removes the later ones, or resets the session when none is. A switched pass or one with a failed lineage anchor check cannot make this re-cut. A pass that asks the question below meets no such segment.

A message can get other content under its `mid` behind the publication of a segment that covers it. While Eidnara holds the session's fold authority, and no response has rendered that segment yet, the first pass that sees the change removes the segment and the later ones and advances the revert epoch, whether or not the pass folds. A switched pass or one that fails the lineage anchor check makes no edit cut and keeps the prior identity of each affected message, so the first eligible pass still sees the edit. The messages stay in the window, and a later segment covers them with the content that they have then. A trailing blank that the daemon strips by a decision of an earlier pass is no other content, and neither is what no run of the History Summarizer reads: reasoning, and the parts of a harness's own, such as the numbers of an OpenCode step. A change only to the content of a block previously withheld as part of a transient result, a transient answer, what is withheld with one, or the harness's own summary is not seen if the block keeps its kind, since the daemon stored no digest of that content. Neither is a change of a Pi `bashExecution` row whose output is a transient result: the identity of its block is the fixed word. So is that of the text of a Pi `user` message that holds a transient given file, so a change of the words typed in it is not seen either; in OpenCode those are a part of their own, and a change of them is seen. The data beside a text or a tool counts with it. A change of content under the same `mid` does not take back a segment once a response has rendered it, even where that response was lost on its way and no request held the segment. Where an answer serves the message that the rendered boundary names beside the segment, it serves that message from the window, as said below. A window opened at that boundary begins with that message. A reduction, a compression or a strip that an earlier pass froze for a message, or for one block of it, is let go by the first pass that compares the message and sees other content there, or that misses the block; the newest answer of a turn that is under way is compared once, by the first pass that finds it so, where an earlier pass had taken it as settled, and the anchor of a lineage is not compared. That pass serves it as it is and compresses nothing of it, and a later one can freeze another, made of the content that the block has then; only a drop that is due for the new content by the usual rules can come with the same pass. What was frozen of the other blocks of the message stays, so a tool result whose call was dropped as a whole stays out with the call.

A segment that no pass has rendered covers by its stored numbers, and an edit of the host array moves the messages under them: a message that is left out, or a compaction by the host, whose own messages stand in front or, behind a second one, among the others. So under Eidnara's fold authority the daemon asks in each pass, also of a window that a suffix follows, whether these segments still stand. It asks once the window has passed its checks, so this question removes nothing for a window that they refuse. The messages that a segment starts and ends on have to stand in the window under the segment's numbers, no visible message before its end may lack the segment's proved identity, as said above, and no message with a block may stand between it and the segment before it. A segment whose last number lies behind a window that goes to the end of the array does not stand either, since its end message is gone. For a provisional assistant message already covered by a stored segment, the pass keeps a prior identity to check the existing fold, but does not use it to authorize a new publication. The first segment that does not stand is removed with every segment after it, and the request is served with the others. Where none is rendered and none is left, the daemon resets the session as above and serves the request as a first pass. The numbers begin behind the rendered segment, or at the window's first number where none is rendered. A covered message that left can go unseen where a message that the session holds took its place. A run of the History Summarizer that is under way is refused at its publication where a pass has shown that a message it reads is gone, or that another one stands under a number that it covers. Not asked are a pass that carries `lineage_switched`, a first pass of the profile `claude-code-anthropic`, and segments whose ranges are out of order: the fold that would use those fails.

The rendered boundary moves only on a pass that renders, a `HARD` or a `SOFT` that extends coverage, and the scheduler defers both while context pressure is low, so a turn of many small messages can publish history segments that stay above the rendered coverage. While Eidnara holds the session's fold authority, a pass of a primary session whose resolved window has reached the window cap (800 blocks or 32 MiB of CK block bytes) and whose session holds a published history segment above the rendered coverage runs `HARD`, whatever the context pressure. The response's `boundary` then names a newer segment and the consumer's next window starts at its end message. A revert folds in the pass that sees it; a failed lineage anchor check defers each pass until the check passes, and no segment is removed meanwhile. While Eidnara makes the session's summaries, a window at the cap fires the History Summarizer whatever the context pressure, while no run is in flight, no failure backoff holds, no rewrite and no reconcile is pending, and a summarizer model is configured, when a persisted message that stands outside a live tool arc and whose CK `meta` does not hold `summary: true` ends the span (as in the cold-import rule above, OpenCode's own compaction summary message ends no span, and neither does another message whose `info` holds `summary: true`, whether or not its `finish` is `"stop"`), and that firing cuts at the half-cap edge of the window after the newest published segment. In a window that a suffix follows and in which no earlier message can end the span, as where one message reaches the cap alone, the window's last message ends it, by the same conditions: it is not the newest message of the session. Where the text of that run is longer than the summarizer's budget, or four runs over it met their time limit, the run starts only once the latest count of the request has reached 95 percent of the model's hard limit. It is given the text up to its budget then, and its segment covers the whole span. Where a segment was published since the consumer's boundary, nothing of the rest does, since the next window starts behind that segment. While a failure backoff holds, and no rewrite and no reconcile is pending, a pass at the cap starts no run. A window of `pi` or `opencode-aisdk`, and any that carries `suffix_follows`, then stays as it is, since its consumer ends it at the cap and keeps what stands behind it (Section 7.10.3): its messages stay in the request until a run has summarized them. For every other profile the pass archives that span itself, and the next pass folds it. When each run's chunk and publication reach its cut, a window holds at most the cap and the messages that arrive from the pass that fires one History Summarizer run through the pass that folds the next; a run publishes within its 660-second completion budget or, where the daemon archives, the first pass after it archives the span, and a run whose chunk or publication ends before its cut leaves the rest to the next run. The daemon's work for a pass, which reads the whole window, follows that bound however long the turn runs. Under native fold authority, or on a route that was bound with `compaction.edits` at `true` and with no summarizer model in effect or `compaction.enabled` at `false`, a pass at the cap starts no History Summarizer run and archives no span. A subagent session fires no History Summarizer and takes no fold at the cap.

A pass that moves the rendered boundary looks in its resolved window for the newest message the user sent, passing over the harness's own lines, shell and injected text, and tool results in which the user said nothing. It chooses that message to serve beside the segment only if the segment or an earlier one covers it, it holds text that the daemon takes as typed and no tool result, and its nonblank texts together are within two fifths of the tokens at which the session's execute threshold stands, and within 96,000 tokens. Text marked as the body of a command or a template, and text of a Pi row that carries `userTyped: false`, does not count as typed here. For this choice the OpenCode mark `false` under `metadata.eidnara-typed` does not exclude otherwise eligible text: the prompt of an `opencode run` can be served, also where a command made it. Where the pass finds a user message that does not qualify, it chooses no older one; where it finds no user message, the previous choice stays if it precedes the window's first live message and its stored text fits the new bound. Where the segment ends on the chosen message, the answer serves it from the window as it serves other window messages. An edit that leaves it one that would not be chosen for who typed it takes it out. Where the pass chooses a message that the segment ends behind, every nonblank text must match what the daemon stored with its tags, at the same block and behind the secret scan, or none is chosen. A text that holds a given file (below) matches a row that holds it with the placeholder, too. Where the chosen message stands before the end, the answer serves the stored texts in block order, behind the secret scan, as one `user` message of the daemon's own, or serves none where there is no such text. In either case the message stands once, behind the messages the daemon inserts ahead of the window and ahead of the window's messages behind the boundary. A pass that does not move the rendered boundary makes no new choice, and leaves the message out where it alone is over the window's limit, and serves the message only where the coverage it serves still reaches it.

A pass that defers serves the notes of the stored m1 only where the session has recorded note deliveries and each of them is of the route's own notes project: the project that its notes authority names, else the path the route was opened with (Section 8.2). Otherwise it leaves the `<new-notes>` block out. It claims no delivery and changes no note, and the stored m1 keeps the block. Under Eidnara's fold authority a pass of a primary session that keeps the stored m0, one that defers or a `SOFT`, serves it only where the Memory Store records the session's transform lineage on the root that the route's path resolves to and on no other. Otherwise an m0 composed for the route's own project stands in its place in the answer, and the daemon stores nothing of that m0.

A write that races the pass's commit makes the pass resolve again from a fresh snapshot. A revert whose removal committed before its fold commits (a conflict or a crash between the two) leaves the newest surviving segment as the rendered boundary, or, when the removal left none, no coverage; the next pass sends `null`. The removal itself leaves the reconcile pending. The retry after a conflict, or the next pass after a crash, resolves against that segment, whatever else of the removed one is still in the window, and folds from the surviving history; its fold renders that segment's end message, so it removes nothing further.

Errors, each an application `Error` (Section 10.2) with a stable `code` and a human-readable `message`. A refusal decided before the pass reaches its checkpoints hands off nothing and changes no session state. A refusal decided while the daemon resolves the window (`boundary_unknown`, and the `invalid_params` causes below that resolution checks, such as a repeated or overlong `mid` or an identity field past its bound) leaves `row_version`, `meta`, and the stored history segments as they were; the capture and failed-command checkpoints have already read the submitted window (Section 7.9). `transform_failed` and `transform_output_too_large` are decided after the pass runs:

| Code | Cause |
| --- | --- |
| `invalid_params` | `boundary` absent; an integer `boundary.sequence` outside the safe-integer range; a window whose first message is not `boundary.mid`; a repeated `mid` in the window; a `mid` over 128 bytes; a request identity string over 256 bytes; a blank prompt-surface tool description; a `pi` native row that is not an object with a non-empty string `id` and an object `message` whose `role` is a string, whose `message.role` is outside the roles of the messages a Pi `context` event carries (`user`, `assistant`, `toolResult`, `bashExecution`, `custom`, `branchSummary`, `compactionSummary`; Pi's `system` messages stay out of that event, so a `system` row is refused), or whose `id` is outside its id space (a `custom`, `branchSummary`, or `compactionSummary` row must carry an id beginning `eidnara:`, and every other row must not); a `pi` or `opencode-aisdk` body whose `messages` holds any message, or a body of another profile carrying `native_messages`; a consumer treats each of these refusals as a declined pass |
| `bad_request` | a body that does not decode as a transform request, including a `boundary` that is neither `null` nor an object with a string `mid` and an integer `sequence` (a missing member, `5`, a `sequence` of `1.5` or `"2"`, or one outside the signed 64-bit range); an OpenCode message whose numeric creation time (`info.time.created`, `info.time_created`, or `info.timeCreated`) is not a signed 64-bit integer, answered with the message the same value in a CK message's `meta.created_at_ms` would draw |
| `unknown_serializer_profile` | a missing or unknown profile |
| `transform_base_revision_missing` | no `base_revision` |
| `route_unbound`, `session_mismatch`, `store_unavailable` | route and store preconditions; Section 7.2 can also answer `store_unavailable` in place of `session_unresolved` at each check that the next row names, those behind the checkpoints among them |
| `session_unresolved` | Section 7.2 refuses the pass on this route. The daemon checks ahead of the pass's admission and again when the pass has its turn in its session's lane, both before its checkpoints. Before it retries a descent overtaken as described in Section 7.2, it checks the prior conversations again; the overtaken attempt copies nothing. Where the first transform of a pass ended with `committed` as `false`, the daemon checks the pass once more behind it, if a write that Section 7.2 names as overtaking a descent, on any session, came since its last such questions began. A refusal at either of these later checks can follow a memory capture or failed-command handoff from the pass's own submitted window and does not undo its live transform route's registration, nor the stored state that a descent without a copy gave its target, but it records no accepted transform and does not count the pass in `pass_trace.receive_count`. |
| `authority_transform_page_in_progress` | an unpaged pass while a page series of its session is applying, another bound route has a live collection, or a different collection is present when the waiting pass activates |
| `transform_failed` | the pass itself failed; the message names the failure |
| `session_state_unsupported` | the session's stored frozen set has a shape that this build does not know, as a newer build can write it; the pass is refused and leaves the session's stored state as it is, and so is each later pass while this build serves the session |
| `transform_output_too_large` | the reconstructed output would exceed the wire body cap |

A body that fails decoding receives `bad_request` whatever else it carries. A consumer that receives any error code above serves its raw array for that pass, or its last applied output with the messages appended since, where it holds one.

#### 7.10.5 The response and recipe coordinates

An `ok` response carries:

| Field | Value |
| --- | --- |
| `status` | `"ok"` |
| `action`, `decision` | the pass class, for example `HARD`, `SOFT`, `SOFT+`, `PASSTHROUGH` |
| `base_revision` | the request's `base_revision` |
| `output_revision` | a fresh revision naming this response's output |
| `previous_output_revision` | present exactly when the recipe keeps from the consumer's previous output; it then equals the request's value |
| `operations` | the recipe |
| `boundary` | the next allowed coverage boundary, `{"mid", "sequence"}` as `transform.boundary` lists it, or `null` when the session holds no coverage. During a deferred revert it is the surviving earlier row or `null` where none is proved. The consumer declares it on its next pass. A consumer that sent `null` and did not get this answer does not know what is in use, so it sends `null` again, and the daemon looks at each message from the first one on. An error answer can stand behind a commit, so a request that the daemon answered with an error goes out once more without a boundary. Only where a window from the first message does not fit a request, or the daemon answers it with an error twice, does the consumer walk the anchors (Section 7.10.2) |
| `boundary_id`, `reconcile_pending`, `version`, `row_version`, `surface_state`, `committed` | the session's state after the pass |
| `project_memory` | what the session's `<project-memory>` block was composed from: `{"kind": "canonical", "known_as_of", "truncated", "revision"}`, or `{"kind": "withheld", "state"}` when the Kernel read was not served and no block was composed. `state` is the outcome key of that Kernel read, such as `abstained` or `unavailable:store_starting`, and while no block is composed it is that of the latest pass. `unavailable:store_unsupported` says that this build cannot use the Kernel store, and `unavailable:store_unavailable` that the store could not be opened or read; a consumer tells its user once for each of the two. A store that did not open keeps its value until the daemon starts again. `unavailable:store_unavailable` can also be the answer of a single read that failed while the store is open, which can pass by the next request; `state` does not tell that read from an open that failed. Absent before the first composition, and with memory or automatic injection off. It is absent too on a pass that must defer the `HARD` of a changed principal (Section 7.9) and, once such a pass has answered `committed` as `true`, on each later pass of any route until a pass rebuilds m0. A session marked `is_subagent` that Eidnara folds composes no later block where its first pass had none (Section 7.9): while it holds none, the value is the `withheld` form for a pass whose read was withheld, and is absent for one whose read was served |
| `served_from`, `materialize_reason`, `first_divergence`, `timings`, `project_memory_epoch`, `cache_ttl`, `history_summarizer`, `host_directives`, `channel2_directive`, `note_deliveries`, `lineage_switch_consumed_id`, `lineage_descent_disposition` | optional diagnostics and host directives |

No response member carries a message ordinal.

The host's own lines. For `opencode-aisdk` the reconstructed array holds each `user` message of the request's `native_messages` whose parts are all synthetic text, such as the line that says the user ran a command, although the daemon's own messages leave it out. It stands once, as `native_messages` holds it, before the message that follows it there, and only while the array holds that message, since the line speaks of it. A compaction summary message (Section 7.10.3) and a message whose parts are all synthetic are passed over in finding that message, unless the array holds them. Lines at the end of `native_messages` stand behind the last of its messages that the array holds, and behind the daemon's own todo row, the assistant message whose tool part holds `syntheticTodoMarker: true`, where that follows it. A message whose `info` has no string id, or one with the prefix `eidnara_`, is no such line. The lines carry no ordinal, no tag and no coverage, and the measures that plan a fold do not count them.

In the array reconstructed for `opencode-aisdk`, each message that the daemon writes itself (one that it inserts ahead of the window, the `user` message that holds the stored texts of a chosen message, or its own todo row) has an `info.id` that begins with `eidnara_` and an `info.time.created` of 0. A message of `native_messages` that the array holds, whole or cut, is none of these and keeps the id and the creation time that it came with. The ids of the daemon's messages are distinct within one array, and one stays the same from answer to answer while its role, its parts and the number of equal ones ahead of it do. What follows the prefix is opaque.

The `ok` response of a pass the daemon transformed carries `history_summarizer` diagnostics. Under native fold authority they hold `"no_fire": "native_authority"`; a consumer reads that member as the pass's fold authority (Section 7.10.3). They also name a run of the History Summarizer: `"fired": true` one that the pass began, but for `"started": false`, and `no_fire` with `"busy"`, `"reattaching"` or `"recovering"` one that the daemon follows already. `session.status`, a call of the same route that begins no pass, answers with the member `history_summarizer.run_alive`, `true` while the daemon's process follows a run of the session whose summary can still be stored, be it one that a pass began or one that a later pass has taken up. A run ends with the daemon's process: behind a restart the member is `true` from the time a pass takes up the earlier run until the daemon lets it go, for a moment where nothing of the run is left. The daemon stores that run's summary where its answer was kept, and otherwise begins it once more, a minute later, on a route whose passes begin summaries. The summary of a run that `session.wrapup` began in this process is stored only while no later pass has begun: such a pass ends that run. Where it begins none in its place, it answers `no_fire` with `"superseded"`, or with `"no_models"` or `"compaction_off"` on a route that was bound with `compaction.edits` at `true` and without summaries; each names no run to wait for, and `run_alive` is `false` until a later pass begins one. `"no_models"`, `"eidnara_off"`, `"compaction_off"` and `"config_unread"` say that the pass began no run: the daemon begins no new summary until a summarizer model is in effect and the user's file can be read, turns none off, and holds no key at its top, in `memory`, in `history_summarizer` or in `compaction` that the daemon does not know. A route that was bound with `compaction.edits` at `true` and without summaries begins none before it is bound again, whatever the file says by then. Under Eidnara's fold authority a pass of a primary session on such a route answers `"no_models"` where no summarizer model was in effect at the bind, and `"compaction_off"` otherwise, also while the daemon follows a run that this route did not begin, such as one from before its bind or one that an ended daemon left; `run_alive` alone tells of that run. A consumer that holds a request back for a summary asks by that call, and begins another pass for that request only behind the answer `false`. An absent member, or a call that fails, says nothing of the run. For a `pi` session the diagnostics hold `refused_models` while its configuration names a model that Pi does not have and a model call of the daemon has ended on that: `{"models": [{"named", "taken"}], "summarizer_stopped"}`, where `named` is the configured `provider/model`, `taken` the listed model that Pi would have used in its place, and `summarizer_stopped` says that the summarizer has no other model. A consumer tells its user once for each name and session. `session.status` carries the same member at its top level.

The same diagnostics have the member `keeps_failing`, `true` where eight runs of the session in a
row, or more, ended without a summary, whatever the cause was. A run counts once, however many
models it asked. A run that gave way to an edit of the session, or that a restart of the daemon cut,
does not count and does not end the row, nor does a placeholder. A summary by a model ends it, and so
does another model chain. The pass reads the member as it answers: behind the run that a full request
waited for, and for the chain that is configured then. The member is `false` otherwise, and also where
each model of the chain failed with `credential_missing` or `harness_unavailable`, which the answer to
the route has told. So `false` does not say that the next run will succeed. The member is absent where
the pass did not load the state that counts the runs, as under native fold authority.

Both plugins tell their user of it once in a session for as long as they hold that they did: OpenCode's
in its process and for the last 1,000 such sessions, Pi's in its runtime, which a reload, a resume and a
switch of the session begin anew. So a session that is opened again is told again while the row lasts.
OpenCode's plugin tells the terminals that show the session, or else the others without the words "this
session". It stays untold where a server has no terminal of Eidnara's plugin connected, and it is
dropped where `false` comes ahead of its turn.

`project_memory_epoch` is `"held"` on the pass that keeps m0 as composed across a changed
project-memory revision or a pending state-sync epoch (Section 7.9) and is absent otherwise. It
travels only in the `ok` response of the pass that committed the hold, and a later pass does not
repeat it. A consumer reads it as a diagnostic only and records it in its pass log.

The `timings` diagnostics of the `ok` response of a pass the daemon transformed include `ledger`, the daemon's additive stage ledger of the pass in whole microseconds: `admit_us`, `lane_gate_and_decode_us`, `derivation_us` (the native window's CK derivation; `null` for a profile whose window is CK), `transform_core_us`, `native_attach_us`, and `residual_us`, which sum to `total_us`, measured from the handler taking the body to just before the response encode, plus `window_messages` and `window_blocks`, the CK messages and blocks the pass served. A `session_busy`, `boundary_unknown`, or error answer, and the raw `ok` answer of a pass the daemon serves untransformed, carry no ledger. A consumer reads it as a measurement only.

The recipe is an ordered array of operations whose results, concatenated, are the output array: `{"op": "keep", "source": "input" | "previous", "start": integer, "count": integer}` copies `count` whole values starting at `start`, and `{"op": "insert", "values": [value, ...]}` inserts complete values. Omission deletes. For `pi`, every output value is an `{id, message}` row; a kept input row is the row as submitted, and a row the daemon inserts carries no `type`, `parentId`, `userTyped`, or `typedLine`; a row the daemon builds or re-renders may carry an `eidnara:` id on any role, so a consumer submits only rows it built from its host as `native_messages`. The `input` source is the request's `native_messages` for `pi` and `opencode-aisdk`, otherwise the CK values of `messages` (the daemon keeps only from `previous` for CK); the `previous` source is the output the consumer applied under `previous_output_revision`. Every `keep(source: input)` is in the coordinates of the submitted window: position `i` is the `i`-th submitted message, whatever the daemon sliced before processing. A consumer applies the recipe to its captured window, the host index of window position `i` being the window's start plus `i`, validates it whole against both sources and the reconstructed-size cap before building anything, and publishes the result. The result takes the place of the host array up to the end of the submitted window, the messages before the window included. Without `suffix_follows` the window ends where the host array does, so the result alone is the whole new array. With `suffix_follows` the host messages behind the window follow the result once, in order and unchanged; they begin at the end of the window as the consumer submitted it, whatever the length of the result and whatever the daemon sliced. They belong to neither source: no recipe coordinate names one, and the output that the consumer keeps as `previous` ends ahead of them.

### 7.11 Memory review classifier work

`memory.review.classify.next` and `memory.review.classify.submit` use the Context
route. These are harness lifecycle calls, not model tools. The route supplies
project, harness, and session identity. Unknown fields, including a field named
`v`, are refused with `invalid_params`, as is a `project_root` the route does
not accept.

A project whose user tier sets `memory_reviewer.enabled` and names a classifier
in `memory_reviewer.classifier` (a `provider/model` reference of at most 256
bytes) has stage 1 of each memory review, the decision whether later messages
may have changed the memory, made by that classifier in place of the small chat
model the daemon reaches through the host's model execution. The classifier is
a typed model behind the harness's own model registry and credential, so the
daemon asks the harness: it parks one request per stage-1 attempt of a review,
and a harness that can call the classifier pulls the request, calls the
classifier, and returns the answers. Neither the classifier's credential nor its provider text is a field of
either method.

A connected harness asks for work with the common envelope,
`method: "memory.review.classify.next"`, and `classifier`, the reference it can
call; a body whose `classifier` is absent or not a string is `invalid_params`.
The answer is immediate, so a harness asks again every few seconds.

```json
{"method":"memory.review.classify.next","session_id":"session-1","project_root":"/workspace/project","classifier":"typesafe/jev-latest"}
```

The response `state` is one of:

- `work`: `lease` (32 lowercase hexadecimal characters), `classifier` (the
  configured reference), `request` (a string of at most 128 KiB holding one
  JSON object with the members `state` and `questions`), and
  `max_duration_ms` (a positive integer of at most 10000: the time left of the
  review's wait in milliseconds, or ten seconds when more is left).
- `ready`: no request of this project waits.
- `disabled`: the route's memory is off (Section 7.12), or the configuration the
  route loaded at its bind leaves the review switch off or without a model to
  name, names no classifier, or names another one than `classifier`, or the load
  refused the root's own configuration file. A route bound after a change to the
  user tier, or to a project's `false` for the review switch, answers by the
  changed value. The check precedes the checks on
  `lease`, `answers`, and `error`, so a `submit` on such a route answers
  `disabled` whatever those fields hold.

`request` is JSON text, and the order of the members in that text is part of
the request: a classifier's answers depend on the order it reads them in. The
harness parses the text with a parser that keeps member order and passes
`state` and `questions` to the classifier in that order. `state` holds, in
order, `memory` (`text`, `said_by`, `category`, `work_in_progress`), `source`
(the references the memory cites), and `later` (the references written after
them); each reference has `id`, `writer`, `time` (RFC 3339 or `null`), and
`text`. `questions` holds, in order, `changes` (type `bool`), `relation` (type
`choice` over `replaces`, `adds`, `restates`, `unrelated`), `work_ended` (type
`bool`), and `strongest` (type `choice` over the `id` of each `later` reference
and then `none`); each question carries `type`, `instructions`, and `criteria`. Every text in the state is redacted source or memory text the
configured model destination admits, and the daemon runs its render check over
the assembled request before it parks it. A parked request is handed out as it
was admitted.

The lease belongs to the project and its classifier and names the request for
as long as its review waits, which is at most 20 seconds from the moment the
request was parked. A request under a lease is offered to no other `next`
call. Requests and leases are process-local, and the daemon parks at most 64
requests at once; a request past that bound ends its attempt as failed.

The harness submits the classifier's answers, or one content-free `error`
(`cancelled`, `provider_unavailable`, or `model_failed`), with `lease` and the
same `classifier`:

```json
{"method":"memory.review.classify.submit","session_id":"session-1","classifier":"typesafe/jev-latest","lease":"0123456789abcdef0123456789abcdef","answers":{"changes":{"type":"bool","probability":0.04},"relation":{"type":"choice","choice":"restates","probabilities":{"replaces":0.01,"adds":0.02,"restates":0.95,"unrelated":0.02},"confidence":0.95},"work_ended":{"type":"bool","probability":0.01},"strongest":{"type":"choice","choice":"ref-3","probabilities":{"ref-3":0.98,"none":0.02},"confidence":0.98}}}
```

`answers` is an object of at most 16 KiB by question id: a `bool` answer carries
`type` and `probability` in 0 to 1, and a `choice` answer carries `type` and
`choice`; other members are ignored. The response `state` is `processed` when
the waiting review took the submission, `stale` when no review of that
classifier waits under the lease, and `disabled` as for `next`. A body is
`invalid_params` when `classifier` is absent or not a string; when `lease` is
absent, not a string, empty, or longer than 64 bytes; when it carries both
`answers` and `error` or neither; when `answers` is not an object or exceeds
16 KiB; or when `error` is outside the three codes. Answers the daemon cannot
read as the four typed answers end that review attempt as failed.

Each `next` call answered `work` or `ready` marks the project as having that
classifier for 120 seconds. A stage-1 attempt of a project with no such mark is
decided by the small chat model, as it is for a project that names no
classifier, so a harness that cannot call a classifier makes no `next` call. A
request whose wait ends with no `submit` spends its attempt, and the mark ends
when that wait lasted ten seconds or more; a `cancelled` that the waiting review
took, which a harness sends as it closes or once it can no longer call the classifier, ends the mark too. The small chat model then decides the attempts
that follow until a harness calls `next` again. A harness that answers these
methods sends the memory and the messages under review to the classifier's
provider; the `request` text holds no `Secret`-class content. The Pi harness answers these methods when its model
registry has the classifier surface with `hasConfiguredAuth` (Pi 1.6.0 has both)
and reports a configured credential for the named classifier. It calls `next`
every two seconds for the project its session is open on, and a session that leaves that project stops calling for it at its next lifecycle event. A Pi that pulls work once the credential is gone submits `cancelled` and stops calling;
a Pi whose registry lacks that surface or that credential, and the OpenCode
harness, make no call.

### 7.12 `kernel.chain`

`kernel.chain` is a read-only method on the Context route. It answers, for the
route's bound project alone, which correction chain each named object belongs
to, and appends nothing to the Kernel's commit log. It rides on the kernel routes' shared envelope, which this
document does not define: its request keys and the `state` member of every answer are defined in
`crates/daemon/src/kernel_routes/mod.rs` and `kernel_routes/state.rs`; Sections 7.16 and 7.17 define
`erase.state` separately, and Section 7.20 `archive.state`.

Beside the envelope's keys the body has the member `ids`, an array of 1 to 64
strings, each an object id, and may have the member `head_hidden`, a boolean
that asks for the entry member of that name, below; absent, it is `false`. A
body without `ids`, with an `ids` that is not an array of strings, with no id
or more than 64, with a `head_hidden` that is not a boolean, or with any other
member is refused with `invalid_params`. The route's state is answered before the body is
read: a `project_root` the binding does not accept answers the kernel routes'
`invalid`/`project_mismatch` state, and an unready Kernel `unavailable`. On a
route whose memory is off, one opened under a configuration for which the
daemon's reading of the configuration turned memory off, as Section 7.9 gives,
or one whose project is archived (Section 7.20),
neither the Kernel's state nor its store is read:
once the `project_root`, the body and its members have passed the checks that
ask nothing of the store, `kernel.chain` answers `available` with `absent` at
each position of `ids`, and `kernel.read` answers `available` with an
untruncated page of no row and no `next`, its `known_as_of` and `tip` 0.
A `kernel.read` that carries `user_list` as `true` is the exception: it is served as on a route whose memory is on, the Kernel's state and its store read and answered as there. `user_list` is an optional boolean of `kernel.read`; absent, it is `false`, and when the body is parsed, `null` or any other value that is not a boolean is refused with `invalid_params`. A client sets it only for the list and its count that a user asks for, including the list's related reads, and for a target read needed for one of the three marks excepted below; it never sets it for a model tool or for a read whose rows feed a model. The daemon cannot check that: the member is the client's word, grants no access that the route does not have, and changes nothing on a route whose memory is on. A daemon that predates the member refuses a read that carries it with `invalid_params`, on a route of either kind.
Where
this document asks that `memory.enabled` hold or permit, a route whose memory is
off does not meet it.
A `project_root` the binding does not accept answers `invalid`/`project_mismatch` first. On a route whose memory is off that was opened with another harness than `cli`, `kernel.commit`, for a commit and for its preview, answers `invalid` with `admission_policy` without reading the Kernel's state or its store or writing anything if its body does not parse, if it has no operation, or if any operation is not a `disposition` whose `event` is `mark_stale`, `explicit_reject` or `quarantine` and which names no `approval_object_id`. Otherwise the commit or its preview is served as on a route whose memory is on, including the ordinary receipt checks, and `mark_stale` can take back a mark under the valid approval that the memory's own admission holds. For this check, `approval_object_id` as `null` names no approval, as when the member is absent.
The answer does not tell this refusal from
another refusal of the admission policy.
The refusal comes ahead of the receipt lookup, so a repeat of a commit outside the exception that was applied earlier is refused there too, and the answer does not tell that it was applied.
On a `cli` route, `kernel.commit` is
answered as with memory on, except for the restrictions on an archived project
in Section 7.20. On any route of an archived project, once the route, body shape and size checks have passed, a commit or preview of the excepted marks alone answers `invalid` with `admission_policy` and writes nothing, unless Section 7.21 refuses it first. On a route of
any harness whose memory is off, five more methods read neither the Kernel's
state nor its store. Once the `project_root`, the body and its members have
passed the checks that ask nothing of the store, `kernel.eligibility.batch`
answers `available` with `retracted` for each candidate, its `known_as_of` and
`cache_hits` 0, and `kernel.egress.decide` answers `available` with the
`decision` of a store that holds neither the artifact nor its owner:
`{"refused":"wrong_scope"}` for the destination `local`,
`{"refused":"unknown_sensitive"}` for `remote`. `kernel.artifact.ingest.begin`,
`kernel.artifact.ingest.page` and `kernel.artifact.ingest.finish` answer
`invalid` with `admission_policy` once the `project_root` has passed, ahead of
the body, and keep nothing.

On a route whose memory is on, `kernel.egress.decide` and `kernel.eligibility.batch` judge an artifact by what the route's project has given its bytes. Where that project has a live reference to them, they judge by the strictest sensitivity and the strictest provider permission among that project's own references to them, live or ended, whatever principal the route that wrote a reference named, a reference of a record that the daemon keeps for one principal alone among them. A reference that another project has to the same bytes changes no answer, with two exceptions: where a write that an earlier build committed is repeated and this build finds a secret in the bytes stored then, they are `secret` for every project; and a reference whose project the daemon cannot read governs every project. Bytes that the route's project has no live reference to are answered as bytes that no project has a reference to, also where another project holds them and where the digest is purged; but a purged digest that the route's project had a reference to is refused for every destination. Once an erase overwrites a reference's address (Sections 7.16 and 7.17), that reference no longer counts for those bytes, even for a purge. A stricter sensitivity or provider permission that it gave the project's other references to the same bytes while it counted stays with them. The class with which an egress owner or a batch candidate is served follows the evidence that it rests on, also where an earlier build let it rest on another project's evidence. These rules do not replace the checks of the egress owner or of the batch candidate.

A repeated `kernel.commit` is answered from its receipt only on a route of the same project that names the same principal as the route it was applied on, or none if that route named none. The `spec` of an `insert_decision` or a `supersede_decision` of `kernel.commit` may carry the optional boolean `principal_only`; absent, it is `false`. `true` makes the new row a record that the daemon keeps for the route's principal alone (Section 7.2), and on a route that names no principal, where no other refusal and no stored receipt answers first, the operation answers `invalid` with `invalid_input` and the commit writes nothing. `false` makes it a record of the project, which is served whatever principal a route of the project names, or none, also where the route that writes it names one. A successor carries the value that its predecessor was written with, also where it folds into a live fact, and that live fact was written with the same value; any other value of either answers `invalid` with `invalid_input`, unless a check that comes first refuses the commit with another answer, as the admission policy can for the decision that the commit replaces. In either case the commit writes nothing. A row that either operation writes on a route that names a principal stores that name as its `author`, and with `principal_only: true` as its `applies_to` too; no member of the `spec` sets either, and a fold keeps the names of the live fact. On a route in whose principal the secret scanner of the running build finds a secret, each `insert_decision` and each `supersede_decision` is therefore refused, whatever its `principal_only`: where no other refusal and no stored receipt answers first, it answers `invalid` with `invalid_input`, and the commit writes nothing. Such a route opens and its reads are answered as on any other. The word does not tell this cause from another, and the same commit is refused again; a peer that is to write opens a route whose principal holds no secret, which is another principal (Section 7.2).

An available Kernel answers `chains`, one entry for each position of `ids` in
request order, so a repeated id is answered at each of its positions. For the
`ids` `["chain-l-1025","chain-l-1025","never-written","decision-object-1"]`:

```json
{"chains":[{"first_id":"chain-l-0","head_first_id":"chain-l-0","head_hops":1025,"head_id":"chain-l-1025","head_live":true,"head_revision":1026,"state":"resolved"},{"state":"unresolved"},{"state":"absent"},{"state":"unresolved"}],"state":{"kind":"available"}}
```

| Entry | Meaning |
| --- | --- |
| `{"state":"resolved","first_id": string,"head_id": string,"head_first_id": string,"head_revision": i64,"head_hops": u64,"head_live": bool}`, with the member `"caution": string` for a head with a caution and, for a request whose `head_hidden` is `true`, the member `"head_hidden": true` in the case stated below | The id's chain; every object its walks stepped onto, and each predecessor of a merge they met, passes the bound project's scope test. |
| `{"state":"absent"}` | The route's memory is off, as above, or the registry never held the id, its row is outside the bound project or has no scope, or its chain steps outside the project, in either direction or through a predecessor of a merge. No `absent` entry tells one cause from another: on a store whose scopes and registry rows load, the reply for another project's id is, byte for byte, the reply for an id never written. On a route whose memory is on, an id of the bound project whose chain steps outside it answers `absent` only where its walks run, and those walks spend the row total, below, which a foreign or unwritten id leaves whole: where its walks pass the row total, and behind an entry that passes the row total or the byte cap, it answers `unresolved`, as every id of the project does. |
| `{"state":"unresolved"}` | A bound below ran out. The entry carries no chain fact. |

`head_id` is the object that the supersession links from the named id lead to
and that has no link of its own, `head_revision` its `source_revision`, and
`head_live` whether no commit has invalidated it: a retired head resolves with
`head_live: false`. Whether a read surface serves the head is `kernel.read`'s
to answer: an entry resolves for a hidden head as for a served one, and
`caution`, below, names a head's caution as stated there. `first_id` is where
the walk back from the named id ends: it steps
back while the commit that created the current object superseded exactly one
object into it. So an object and the successor that alone corrected it resolve
to the same entry, an object made by merging several is a first id of its own,
and an object folded into an existing one by a later commit keeps its own
`first_id` and leaves the other's as it was. `head_first_id` is where the same
walk from the head ends, and differs from `first_id` only where the way to the
head crosses such a merge or fold. `head_hops` is the number of steps of that
walk from the head: 0 where the head is its own `head_first_id`, one more for
each object on the way that alone was superseded into the next, and never more
than the bound of a walk below. A later commit can change the head members
or the entry's state, never the `first_id` of an entry that resolves.

`caution` is `inferred`, `outdated` or `disputed`, read at the state the walks
read, in the order the next sentences give. A head that is not live carries no
`caution` member. The route reads the explicit-search surface by the head's id,
and that read names no id the redactor flags as a secret: a live head whose id
the redactor flags carries `disputed`, whatever `kernel.read` serves for it,
and any other live head that read gives no row for carries no member. A head
the surface serves with no label and a head it hides carry no member, so its
absence does not tell a hidden head from one served with no label. A head it
serves with a label carries `disputed` where the loader refuses the head's own
latest admission under another policy revision or a class word this build does
not know, whatever disposition that admission stores; else `disputed` where
that admission holds the head disputed, `outdated` where it holds it stale,
and `inferred` otherwise. `caution` is a
member of the resolved entry and its bytes count toward the reply's byte cap
below, so at the cutoff an entry with a caution can answer `unresolved` where
the same entry without one fits. `head_hops` is a member of every resolved
entry, and its bytes count toward the cap as well.

What the two paragraphs above say that an entry does not tell of a hidden head
holds for a request that does not ask for it. A request whose `head_hidden` is
`true` asks each resolved entry for one member more. Such an entry carries
`"head_hidden": true` where the head is live, the redactor does not flag its
id, and the read of the explicit-search surface by that id, with which
`caution` begins, finds no row of the head or a row that the surface hides.
Every other resolved entry of such a request leaves the member out, and its
absence does not say that a surface serves the head: that is `kernel.read`'s
to answer, as for a hidden head whose id the redactor flags. The member's
bytes count toward the reply's byte cap as those of `caution` do. A request
without the member, or with `false`, asks for none: no entry of its reply
carries `head_hidden`, and none is charged a byte for it.

A walk (to the head, back from the named id, or back from a head that is not
the named id) takes at most 65,536 hops; an id whose walk needs more answers
`unresolved`, which settles its entry alone. The walks of one request read at
most 262,144 registry rows, and the JSON encoding of its `resolved` entries
takes at most 8,388,608 bytes, one eighth of the body maximum of Section 6.3.
The entry that passes either bound, and each later id of the bound project,
answers `unresolved`; a later id that fails its scope test, as `never-written`
above, still answers `absent`, since each id's scope test comes before its
walks. A repeated id spends the bounds at each position: above, the second
`chain-l-1025` meets a spent row total. The caution's reads stand outside the
row total: at most two reads by the head's id for each entry whose walks reach
their ends, the entry that passes the byte cap among them, which then answers
`unresolved`. Where the loader refuses a labeled head's own latest admission
under another policy revision or a class word this build does not know, the
entry carries `disputed`, above, and the request goes on. Two other Kernel
reads can fail and the request go on. The first is a listing of scopes: to
settle an id that the project's own scope does not hold, the route seeks it
under the scopes whose project term can name the bound project, from a list
that the route makes at its first request to need one, keeps, and makes again
at the next such request once the store has gained a scope or a restore has
installed another history. Where the listing meets a stored set that is no
JSON text that SQLite can parse, it fails and the route keeps no list. The
route keeps none either, though no read has failed, where the listing finds
more than 512 scopes that can name the project or hold no project term,
or where their list passes 65,536 bytes. While the route keeps no list,
each request that needs one lists anew, once, and reads the row of each
such id without that seek. The second is a test of scopes ahead of a replay:
before the route replays a walk that the daemon remembers for the project, it
tests again the scopes that walk tested, and where one of them does not load
it walks in the replay's place; that scope then fails the request only where
the walk itself meets it, and the walk can end before it does, as `unresolved`
at a bound above. Every other failure of a Kernel read, on any id, fails the
request, a stored value of that admission that does not decode among them: the
answer is that failure's state alone, with no `chains` member.

### 7.13 `kernel.read` matching pages

`kernel.read` is the Context route's read of one surface. Its body and answer
are defined in `crates/daemon/src/kernel_routes/read.rs`, beside the kernel
routes' shared envelope, as Section 7.12 says of that envelope. This section is
normative for the five request members and the three answer members a matching
page adds, for what fails a matching page, and for the payload members `author`
and `applies_to` of every page; it does not otherwise restate the route.

On every `kernel.read` page, a decision's `payload` carries `summary` and
`rationale`, masked as below, and each stored `author` or `applies_to` unchanged
and unmasked. A row with neither identifier keeps its encoding.

The request members stand together:

| Member | Value |
| --- | --- |
| `matching` | A query: a string of 1 to 4,096 bytes that holds a term. Its terms are those that `query_terms` in `crates/portable-contract/src/rank.rs` gives, and a text holds a term where that crate's `TermMatcher` counts one in it. |
| `decisions_of` | A string: the domain whose decisions the page serves. |
| `max_rows` | An integer from 1 to 8,192, the most rows a page with no count (below) serves; absent, 8,192. |
| `top` | An integer from 1 to 8,192, the most rows the page holds of the rows it ranks; absent, the page ranks none. |
| `room` | An integer from 0 to 2^53 - 1, sent with `top`: a number of rows no greater than the asker can still count. With 0, or absent, the page answers no `ranked_at_most`. |

Behind the route's state, which is answered first as Section 7.12 gives, a
body is refused with `invalid_params`, before any row is read, where it holds
`matching` without `decisions_of`; `decisions_of`, `max_rows`, `top` or `room`
without `matching`; `room` without `top`; any of the five beside `object_ids` or
`gated: true`; a member out of its bound or of another type; or a query with no
term. One of the five that is `null` reads as absent, as `as_of`, `object_ids` and `before` do.
A body without the five members gets an answer of the shape, and by
the page rules, that stood before them, but for the payload members `author` and
`applies_to`. The bytes of
a decision's `summary` and `rationale` can differ from one build to another,
since each page masks these two texts by the secret scanner of the running
build; the length of an encoded page, and the row at which its byte budget ends
it, can differ with them.

Asked without `top` and read at one snapshot (`as_of`) from the first page to the one that says `truncated: false`,
each page sending the `next` of the page before it as `before`, and no erase, batch of an `erase_project` or overwrite
of a host's reference landing between the reads (Sections 7.16, 7.17 and 7.22), the matching pages hold exactly the
rows that the plain pages of that snapshot hold, that are decision objects of the domain `decisions_of`, and of which
at least one of two texts holds a term of the query: the summary, a line feed and rationale, as the page serves them; or,
where that rationale is a JSON object whose member `source` is the string `memory_capture`, what was said in it, which is its members
`lead` and `quote`, each where it decodes as a string, joined by ` […] ` where both do, as `said` in
`crates/portable-gateway/src/find.rs` reads them. A page, plain or matching,
masks in a decision's kind and its two texts what the secret scanner of the
running build finds, each by itself, but for a rationale of the form that Section 7.22
gives: an earlier build stored what its own scanner did not know. So do the answer to
`kernel.project.export` (Section 7.23), the page
of history segments of `session.status`, the content and the condition
of the note that `note.evaluation.next` hands out, and the notes that
`eidnara_note` reads; a text whose scan fails is one placeholder there, and in a
decision rationale read as a JSON object, a token that cannot be scanned is
replaced on its own. A hash
agrees with the texts beside it. The
`check_hash` in a claim of `note.evaluation.next` is that of the condition as it
is handed out, and `note.evaluation.complete` judges the hash of a new check by
the same text. For each nonblank content or condition in an `update` of
`eidnara_note`, the daemon compares the supplied text with these forms of the
current field, ignoring white space at both ends of each text: the form for a
read, from which the sender may omit any four spaces that stand alone between two
line feeds, the masked text itself and, for a note created with a condition, the
form the daemon would write into `<new-notes>` before scanning m1 as a whole; a
match is no edit to that field, and any other nonblank text is treated as an edit. A
ready reason (Section 7.14) is neither a content nor a condition. The term
test reads the texts as the page serves them, so a term that stands inside such a
secret alone is no match, and a word that a placeholder alone brings is one. The rows are the same JSON values in the
same order where no erase, batch of an `erase_project` or overwrite of a host's reference lands between the reads
(Sections 7.16, 7.17 and 7.22), with equal `known_as_of`, and with equal `tip` where no commit lands between the
reads. The equality at one snapshot does not include a page answered as with memory off: an archive can intervene
between requests at the same `as_of` (Section 7.12). The equality is
stated for a store whose decision rows its one writer wrote, which stand in
commit order. A matching page answers `gated: false`.

A page's walk tests at most 8,192 of the decisions that the snapshot holds
behind `before` under the project's scopes, of every domain and every
visibility, whole commits newest first, and ends between two commits; a first
commit that alone holds more is tested whole. Once the stored payloads of the
decisions it has tested pass 64 MiB (67,108,864 bytes) it likewise ends before
the next commit that holds a decision it would test. A decision whose own newest
admission hides it on every surface counts toward both numbers, and for the
commit that the walk ends before, as a decision it tests does, and its text is
not tested. An own newest admission hides so where its class is `secret` or its
stored visibility is neither `automatic` nor `explicit_labeled`; a decision
hidden in another way is tested. It tests a decision only under a
scope that names the route's project as the route's scope filter judges it: of
the scopes whose project term the Kernel's scope-term statement keeps for the
project (an exact or set value that names it, a redacted value, or any other
operator), it loads the terms of each such scope it meets and judges them, and
it passes over every other decision, and each decision whose scope id is not
UTF-8, before its text is read. A decision it passes over counts toward no
bound. The walk keeps a decision it tests where at least one of the two texts
above holds a term of the query, whether the page is asked with `top` or
without.

A page reads each row it serves by id through the route's served read, so the
row passes every check a plain page's row passes. A page with no count (below)
reads so the decisions its walk kept, and counts their stored payload sizes as
one read of them all would. It ends at `max_rows` served rows; where those
payload sizes pass the plain
page's byte budget, with the page's first row kept whatever it weighs; where
the encoder cuts it at its serialized bytes, the same budget, also with the
first row kept; behind the last commit its walk tested, where the walk's bound
ended it; or at the end of the rows. Rows such a page serves decide each end
but the walk's bound, so one that holds `max_rows` rows says rows follow only
where a row it would serve follows among the decisions its walk kept, or where
the walk's bound ended it. A page can hold no row.

A page asked with `top` ranks the rows a scan of the portable gateway counts,
where it can rank them ahead of its reads by id, and holds at most `top` of
them. A scan counts a row that the route's surface serves among the decisions
the page's walk kept, that is a decision object of the domain `decisions_of`,
whose `labeled` flag is set exactly where its visibility is `labeled`, whose
class is `normal` or `sensitive`, whose revision is from 0 to 2^53 - 1, whose
source kind and lineage are at most 4,096 bytes each, and whose decision kind,
summary and rationale are at most 524,288 bytes each. The page orders those
rows as `rank_counted` in `crates/portable-contract/src/rank.rs` orders them
(the row that holds more terms of the query first, as `TermMatcher` counts
them, in the texts as the page serves them, in its summary, a line feed and
rationale, or, where that rationale is a
JSON object whose member `source` is the string `memory_capture`, in its
summary, a line feed and what was said in it; then the row of the newer
commit; then the lower object id by its bytes), with a row that holds no term
in the text so counted, which `rank_counted` leaves out, behind every row that
holds one and in the same order of commit and object id; it holds the first
`top` of that
order, and writes them in serving order. It ends where its walk ends, whatever
`max_rows` holds: it answers `truncated: true` and the `next` of the walk's
bound where that bound ended the walk, and `truncated: false` otherwise, which
then does not say that the page holds every row it ranked.

Such a page answers one count beside its rows, an integer that is at least the
number of rows it holds:

| Member | Value |
| --- | --- |
| `ranked` | The number of rows a scan counts among the decisions the walk kept. The page asks the route's serving view which of those decisions the surface serves, and reads by id the rows it holds alone. |
| `ranked_at_most` | The number of decisions the walk kept, of every domain, and of every visibility but that of a decision whose own newest admission hides it on every surface, whose text the walk does not test. The page answers it in the place of `ranked` where the body holds `room` and that number is no greater than `room`: it takes no count from the serving view and reads the kept decisions by id, best first, until it holds `top` rows a scan counts or none is left. The rows a scan counts are at most as many. |

`ranked` counts no row that the surface does not serve. `ranked_at_most` counts
each decision the walk kept, one the surface hides among them where its own
newest admission does not hide it on every surface: it is an upper
bound of the caller's own count. A caller MUST NOT carry it, or a count made
with it, into an answer it gives; one that needs the count itself asks the page
again with `room` 0.

Where a page that answers a count holds `top` rows and its count is greater, a
row it left out can stand next in its order, and no later page holds that row,
since `next` names where the walk ended. The page applies no rule of the asker's
own to a row. An asker that leaves out one of the `top` rows, and wants the row
that would stand in its place, asks the page again without `top` and `room`,
with the answer's `known_as_of` as `as_of` and every other member, `matching`
and `before` among them, as it was. It takes that answer, with its rows and its
`next`, in the place of the first page and of its count. A page that answers a
count and holds fewer than `top` rows left out no row that a scan counts.

A request with `top` may be served as if both `top` and `room` were absent.
Such a page obeys `max_rows` and the ordinary byte budgets and carries neither
count. The asker handles its rows and its continuation as for a page asked
without `top`; the answer does not state why the page was served that way.

Every matching page with `truncated: true` answers `next`, an object of the
form of `before`, and a page with `truncated: false` carries none, as no plain
page does. Where the rows of a page with no count ended it (its `max_rows`, the
payload sizes or the bytes), `next` is the position of its last row. Where its
walk's bound
ended it, `next` names the newest commit that holds a decision the walk would
count toward its bounds and did not, with an empty `object_id`. So `next` stands at or behind
every row of its page, strictly behind the request's `before` in serving
order, and never names
an object the route's project may not see. A page asked without `top` whose
walk's bound ended it, having tested only
decisions that the project's surface does not serve, answers:

```json
{"gated":false,"known_as_of":40,"next":{"created_commit_seq":31,"object_id":""},"rows":[],"state":{"kind":"available"},"tip":40,"truncated":true}
```

A `before` whose `created_commit_seq` is greater than `as_of`, with an empty
`object_id`, stands ahead of every row of the snapshot: the matching page
behind it is the snapshot's first page, read at `as_of`.

A matching page fails, as a plain page does, where the terms of the project's
own scope, or of the scope of a decision its walk tests, do not load, whatever
that decision's text holds. It checks no decision for its registry row: a
decision object without its decision row fails a plain page, is on no matching
page and fails none. The walk loads a kept scope's terms where it meets the
scope's first decision in a commit it reaches, the commit its bound ends it
before among them, and before that decision's text is read; so a page also
fails on such a scope whose decisions the surface hides, which a plain page
passes over. A decision the walk tests whose stored payload does not decode, or
is longer than the body maximum of Section 6.3 and so is not read, is kept, so
the read by id fails the page that reaches its row, where it is a
decision object of the domain `decisions_of` that the surface serves, whatever
the query. A decision of an admitted scope whose object id is not UTF-8 fails
the walk that meets it, whatever the query. A served row whose registry commit
is not the commit its decision row names fails the page, and no page serves a
row at or before `before`, so no `next` names a position the walk did not reach. The walk passes over the decisions at or
before the position `before` names before it judges their scopes, as the plain
continuation passes them.

A page that holds fewer rows than its count and that the encoder would cut at
its serialized bytes is answered as the error `encode_failed`, with no rows:
its rows are no run of consecutive rows, so no position names where a reader
goes on. One that holds as many rows as its count and is so cut answers neither
count, and its `next` is the position of its last row; it ranked its rows and is
not a page with no count, so it holds fewer rows than `top`, whatever `max_rows`
holds. Any other failure is
answered as that failure's state alone, with no `rows` member.

A peer written against the route as it stood before these members observes no
change of shape or of page rules unless it sends one: with `matching`, it reads
truncated pages that can hold no row. The payload members `author` and
`applies_to` are the exception: a decision served on its page carries each
stored `author` or `applies_to` in its `payload`, whatever the body holds, and
their bytes count toward the page's byte budget. A peer ignores a member of a
`payload` that it does not know. The TypeScript client sends none of the
members. The TypeScript
fake kernel serves no matching page and refuses with `invalid_params` each of
the members that a body holds and that is not `null`.

### 7.14 `eidnara_note` condition text

The daemon's note read and `<new-notes>` delivery show `surface_condition`
after `Condition:` when it is present. A ready note shows why it is ready
after `Ready reason:`; that text is not its condition. In a read and in a newly
rendered `<new-notes>` block, each further line of a content, a condition or a
ready reason stands four spaces in, and a line that the daemon adds to a note when
it shows the note stands two in. Sending the unchanged
condition alone to the daemon's `eidnara_note` facade with `action: "update"`
needs no evaluator and leaves the ready status, versions, and compiled check
unchanged. Setting or changing the condition still requires a live evaluator.

### 7.15 `eidnara_search` by words

The daemon's `eidnara_search` facade, `{"name": "eidnara_search", "arguments": {"query": string, "limit"?: integer}}` on
the Context route, looks for the query as one piece in the titles and texts of the history segments of the bound session
and in its notes. The query has 1,024 bytes at most. The session is the one whose id the route was bound with, blanks
around it and all.

With `"match": "words"` beside these it searches the history segments alone, and all of them, whether a pass renders
them or not, and the query has 4,096 bytes at most. A segment is a hit where it holds the whole query, or two of its
words, or the one word of a query that has one. Words are letters and digits in a row, three at least, without the
common ones that the search hint leaves out and without those of a mark in the place of a secret. Each word of the query
counts.

The whole query ranks first, by itself ahead of a part of a longer word, then the weight of the words, then the newer
segment. A segment has the sum of the weights of the words that it holds, and a word weighs `ln((n + 1) / (h + 1)) + 1`,
where `h` of the `n` segments of the session hold it.

The title and the texts of a segment are masked ahead of the match, each by itself and with the others, so a secret is
no hit, nor is one that only another text of its segment tells. They are masked, searched and shown in the spelling of
the rendered history: a run of control characters in the title is one space, and a text has no blanks around it. A
segment in which a scan fails, of one text or of them together, is no hit, and neither is an archive, whatever tiers it
has. Both hold for the search without `match` too.

The answer is that of the facade, a JSON list as the text of a tool result. Each hit has `source`
(`history_segment_body`), `id`, `sequence`, `title`, `snippet` and `messages`, the first and the last message number.
The snippet is the fullest text of the segment, cut to about 1,200 bytes around the whole query, or else around the
first place of the heaviest word that it holds. It begins with the text where the title or a shorter tier alone holds
one. The text is the stored one: what a later segment corrects or settles in it, and a rendered history marks or leaves
out, stands in it as it was. A consumer says so beside the hits. For display the plugins cut a session summary's title at 1,024 UTF-8 bytes and its snippet at 1,400 without splitting a character, before applying the indentation of Section 7.9. A daemon that does not know `match` answers as without
it, and refuses a query of more than 1,024 bytes; a consumer that wants segments alone leaves out each hit whose
`source` does not begin with `history_segment_`.

### 7.16 Erasing a record's text

`{"op":"erase_decision","object_id": string,"operator_id": string}` is an operation of `kernel.commit` that overwrites, in the Kernel store's rows, the stored text of one record of the route's bound project. `object_id` names any revision of the record, live or not; the record is every decision whose `first_id`, as Section 7.12 gives it, is the named one's. In one commit the daemon replaces the stored summary of every revision of the record with the marker `[redacted:operator]` and its stored rationale with the empty string, does the same for each statement record under the record's own scope on whose approval a revision was admitted, and retires the record and those statement records where they are live. An erase removes each stored `author` and `applies_to` from the revisions and statement records whose text it replaces, so a `kernel.read` of such a row carries neither member at any `as_of`. An erase on a route that names another principal or none does not reach a record that the daemon keeps for one principal alone: it answers `invalid:not_found`, while the text stands and its principal reads it. It overwrites as well the stored text of each review proposal whose acceptance wrote a revision of the record. An erase leaves the scope of each row as it stands, so of a record that the daemon keeps for one principal alone the store still holds the digest of that principal's name (Section 7.2), and the request's own commit of each `kernel.commit` applied on a route that names a principal, an erase among them, keeps in its stored operation key the digest of the name that its route gives. The erase has no walk bound of its own and changes every such row or none. The commit's change event is written only where a row changed, and holds the redacted `operator_id` and the time. The request's `intent.actor` and `intent.cause` are kept as for every commit, so a caller puts no text of the record there. A `kernel.read` answers an erased revision with the marker at every `as_of`, so two reads at one `as_of` can differ where an erase landed between them.

Each of these answers `invalid:invalid_input` ahead of the look-up of a receipt, with nothing written: an `erase_decision` beside any other operation, a second one among them; an `operator_id` that is blank or outside 1 to 512 bytes; a preview that holds an `erase_decision`. An `erase_decision` that is none of these and whose `project_root` is not, byte for byte, the resolved form of the root that the route was opened with, as the bind resolved it (Section 8.2), answers `invalid:project_mismatch`, as an `erase_project` does (Section 7.17), whatever its `object_id` names, also with nothing written and ahead of that look-up. One that passes both and whose `object_id` names a statement record or a row of the domains `named-files`, `block-order` and `host-references`, and the row is one of the bound project, answers `invalid:invalid_input`, also with nothing written and ahead of that look-up. An `object_id` that names no decision of the bound project answers `invalid:not_found`, and so does an `object_id` of a record of which a revision was admitted on the approval of a statement record that the route does not read; nothing is written, and the record's text stands.

An `available` answer to an erase carries, beside `receipt`, `known_as_of`, `tokens` and `merged`, the member `erase`: `{"state":"done","joined": [ids]}` or `{"state":"pending","cause": c,"joined": [ids]}`. Under either `erase.state` the commit is applied: the rows are overwritten and the record is retired. `tokens` names the revision that the commit retired, as a `retire_decision` of it does, and no statement record. On each call, behind the commit and outside it, also on a replay and where no row changed, the daemon first retires, in a commit of its own where any is live, the source descriptors and the evidence that it published from the record's text, but for evidence that another live row cites, and removes from the Kernel's artifact store each artifact that this evidence names, unless other live evidence names it, a pin or reservation holds it, or a source descriptor cites evidence that names it and either no outbox consumer is registered or a registered one has yet to pass that descriptor. In that commit, or in further ones of the same call, it retires each stored source message, which is a message or the result of a tool call that source capture stored, that a decision whose text the erase overwrote cited and that no live row still cites, a live source descriptor among them, and it asks the artifact store to remove the artifact of each, also of one that was retired before, under the same exceptions. It then computes `erase` and stores nothing of it. `done` says six things and no more: that a truncating checkpoint of the Kernel store's write-ahead log, run on this call, was not held back; that the write-ahead log file is empty; that no file of a search projection stands under the data root, unless the daemon can tell that it was built from a state of the Kernel at or behind the commit that `receipt.commit_seq` names; that no registered claim consumer has yet to pass that commit, and the Kernel's artifact store holds no artifact that evidence of the record's revisions, live or retired, names and no other live evidence names; that no retired evidence that the daemon published from the record's text, and no source descriptor that cites such evidence, still tells the artifact's address or byte length; and that this call emptied the Memory Store's write-ahead log. Where the first four and the sixth hold, the daemon then overwrites, in commits of its own, what the retired evidence that it published from the record's text still tells of that text, which is the artifact's address and byte length in the evidence's row and the address in each source descriptor that cites it. Such a commit fails and changes nothing while a pin holds evidence that it would overwrite, or while the artifact of that evidence still stands, a source descriptor cites that evidence, and either no outbox consumer is registered or a registered one has yet to pass that descriptor. It runs the Kernel store's checkpoint once more where it overwrote any and no commit of these failed, and answers `done` only where that one was not held back either and that log is empty. Outside the operation, and unsaid by `done`, are a page that an earlier build freed in the Kernel store's file; a gap that a moved row left in that file; the Memory Store's capture plans; the staged facts that a review proposal was drawn from; a review proposal that wrote no revision of the record; the stored history and prompt text of every session that was shown the record; the address of such an artifact in the receipt that a search projection keeps of the removal of the one ahead of it, until a rebuild behind the overwrite; an object id that its writer made of the text or of its digest, in the rows that hold it and in any source descriptor that carries it in its identity; the address of such an artifact in the change event of a commit that gave live evidence of the same bytes a stricter class, and in the receipt of a commit that a repeated ingest made to give them one; a stored source message that the record cites, for as long as a live source descriptor or another live row cites it, and of one that is retired the artifact, unless evidence of the record's revisions names that artifact too, and the address and byte length in the row of its evidence and the address in each source descriptor that cites it; and the request digest of each commit that wrote the text or published it, which can have been made over the text. Outside the operation too, and unsaid by `done`, is a statement record on whose approval a revision of the record was admitted and which stands under another scope than the record's own, one that the route reads: it keeps its text and its standing, also where no other record rests on it, an `erase_decision` that names it is refused as the paragraph above says, and an `erase_project` (Section 7.17) takes it. `pending` says that a check for one of the six did not pass, as where a retirement behind the commit failed. Its `cause` is `search_projection` where such a file stands or the daemon cannot tell, and the caller has the projection rebuilt; else it is `claim_artifacts` where the claim consumer has yet to pass the commit, or such an artifact stands or the daemon cannot tell, or a retirement behind the commit failed, or the overwrite of the address could not be committed; in every other case it is `write_ahead_log`, also where one of the checkpoints could not be run. The caller then repeats the same request under the same operation key, which makes no further commit of the request and is answered anew; a new key makes a new commit. An erase can remain `pending` indefinitely if the claim consumer cannot acknowledge it or a registered consumer never reaches a descriptor creation commit needed for reclamation. Where no outbox consumer is registered, an erase also remains `pending` while an artifact that the daemon published from the record's text still stands and a source descriptor cites the retired evidence that names it, also where other live evidence names the same bytes, until a consumer is registered and each registered one has passed that descriptor. If an erase remains `pending` with `claim_artifacts` because a Disabled search projection's consumer is still registered after the disable released the local family and recorded its prefix, run `eidnara-host search abandon --operator <id> --reason <text>`, then repeat the same erase request under the same operation key. Evidence of the record that a live decision or observation outside the record cites, as a memory accepted from a review can, stays with its artifact, and, where no other live evidence names the same bytes, the erase answers `pending` with `claim_artifacts` unless `search_projection` takes precedence, until every such row is retired, superseded or erased and the request is repeated; a dispute that names the evidence does not keep it, and a rejection of the citing decision does not release it. If an erase is `pending` with `claim_artifacts` because a temporary entry of such an artifact's digest remains, repeat the same request under the same operation key after the ingest consumes or cleans up the entry, or after reopening the store has removed a leftover entry; the erase does not remove temporary entries itself. `joined` lists, in ascending order, the `first_id` of the record that this one was directly merged or folded into, where there is one, and of each record that was directly merged or folded into this one; each is another record and keeps its text.

The following rule for an unknown operation or a body that does not parse applies only where the refusal in Section 7.12 does not answer first. A daemon refuses a `kernel.commit` that holds an operation it does not know, as a daemon that predates `erase_decision` refuses that one, with the error `invalid_params`, behind the route's state and ahead of any commit: nothing is erased, no receipt is written, and the operation key is not spent. A malformed body has the same code, so the code alone does not tell the two apart, and a caller does not read the message. The TypeScript client sends no `erase_decision` and its reader ignores `erase`; its fake kernel answers `invalid:invalid_input`, its answer for each operation it does not serve and not that error.

`receipt.replayed: true` says of any commit, an erase among them, that the first commit under its operation key was applied and that the Kernel answers again from that commit's stored receipt; it says nothing of a record's present state. A write repeated under its operation key behind an erase of the record it wrote appends no commit and changes no row of the record. Where an erase overwrote the text of a revision that a `kernel.commit` wrote, or folded another record into, by an `insert_decision`, a `supersede_decision` or a `refer_reference`, each later `kernel.commit` under that commit's `intent.producer` and operation key, other than one that holds an `erase_decision`, an `erase_project` or an `archive_project`, and each preview of dispositions under them answers `invalid:operation_key_reused` on a route of the same project that names the same principal as the route that commit was applied on, or none if that route named none, whatever its operations, its text and its `intent.request_digest` of 64 lower-case hexadecimal digits are, once it has passed the checks that stand ahead of the look-up of a receipt; where the daemon cannot read whether the text was erased, the answer can be `unavailable`. Neither of these two answers tells a caller whether its first send was applied. A commit that wrote no such revision, as one that holds a `retire_decision` or a `disposition` alone, is still answered from its receipt behind the erase.

### 7.17 Erasing a project's records

`{"op":"erase_project","operator_id": string}` is an operation of `kernel.commit` that overwrites, in the Kernel store's rows, the stored text of every decision of the route's bound project, as `erase_decision` (Section 7.16) does for one record. A decision of the project is every decision row, in any domain, under a scope object that holds the project's term: the project's own, and that of each principal (Section 7.2). The rows of the domains `named-files` and `block-order` and the statement records are among them. The daemon takes the rows in batches of at most 256. Each batch is one commit of the daemon's own, under an operation key of its own, and not the request's: in it the daemon replaces the stored summary of each row with the marker `[redacted:operator]` and its stored rationale with the empty string, and retires the row where it is live. A batch selects rows that still hold text or are live, so a repeat takes what is left, and a row that a commit wrote between two batches is taken by a later one. The change events that record the overwrite hold the redacted `operator_id` and the time. The request's own commit changes no row and creates no scope; its `intent.actor` and `intent.cause` are kept as for every commit, so a caller puts no text of a record there. A `kernel.read` answers a row that a batch took as Section 7.16 says of an erased revision.

Each of these answers `invalid:invalid_input` ahead of the look-up of a receipt, with nothing written: an `erase_project` beside any other operation, a second one among them; an `operator_id` that is blank or outside 1 to 512 bytes; a preview that holds an `erase_project`. An `erase_project` that is none of these and whose `project_root` is not, byte for byte, the resolved form of the root that the route was opened with, as the bind resolved it (Section 8.2), answers `invalid:project_mismatch`, also with nothing written and ahead of that look-up. The answer to `route.open` does not name the resolved form, so a caller resolves the path itself, opens the route with the result and sends those bytes; a path that does not resolve, as the root of an unmapped workspace, is its own resolved form.

An `available` answer to an `erase_project` carries the member `erase` in the form that Section 7.16 gives. Its `tokens` and `merged` are empty, and `erase.joined` is empty: each record that it would list is taken by the same operation. On each call, behind the request's commit and outside it, also on a replay, the daemon first abandons each captured message of the project that waits to become a record: it clears the message's stored text and keeps its identity, so the same message offered again stores nothing while the queue keeps that identity. In the same step it drops what `memory.capture` holds for the project on any route (Section 7.9); of that it keeps no identity, so the same message can be captured again behind the erase. It then takes batches until a batch selects no row or the request's `deadline_ms` has passed. Where the deadline has passed before a batch selected no row, so that rows can be left, or where the daemon could not abandon a waiting message, it runs no checkpoint of the Kernel store and answers `pending` with the cause `records`. Otherwise it does for the project's rows what Section 7.16 says it does for one record: it retires the source descriptors and the evidence that it published from their text, and removes each artifact that this evidence names, under the exceptions that section gives. It overwrites what the retired evidence still tells of that text as that section says, and only where this call also truncated the log of the store that held the captured messages. Evidence published from the records' text that a live row of another project cites stays with its artifact, as that section says, and here the answer is then `pending` with `claim_artifacts`, unless `search_projection` takes precedence, also where other live evidence names the same bytes, until every such row is retired, superseded or erased and the request is repeated. Evidence published from the records' text that a live observation of the same project cites stays too, since the operation retires no observation but the source descriptors that the daemon published from the text of the project's decisions, and the answer is then `pending` with `claim_artifacts`, unless `search_projection` takes precedence, until every such observation is retired and the request is repeated. `done` says that this call abandoned each captured message that it found waiting and truncated the log of the store that held them, that its last batch selected no row, that no evidence that the daemon published from the text of the project's decisions is live, and the six things that Section 7.16 gives. The third and the fourth hold there for the latest of three commits: the one that `receipt.commit_seq` names, the newest batch of the project, whichever delete of it made that batch, and the newest commit that retired a decision of the project, as an `erase_decision` behind that batch does. The third holds only for a state that is also at or behind the newest commit that retired a source descriptor published from the text of the project's decisions. The fourth and the fifth hold for every record of the project. So a repeat of a delete that answered `done` can answer `pending` where the project's records were deleted or erased since. A repeat checks again with the original request commit and the batches and retirements now found, so no row left to take does not of itself clear `search_projection` or `claim_artifacts`. Where the Kernel store holds no decision and no batch of the project and this call found no waiting message, the fourth is not asked, and of a search projection the daemon asks only whether the Kernel store's present history can have built it. Where another store built it, where it was built from a commit that this store has not reached, as one that a restore took back can be, or where the daemon cannot tell, as of a build in work, the delete is `pending` with `search_projection`. Once the store has reached that commit's number again, the daemon no longer tells such a projection from its own, and the delete can be `done` while that file holds a text of the project. In every other case such a delete is `done` where the first two hold and the log of the store that holds the captured messages was truncated. It does not say that no commit wrote a record of the project behind that batch, or that no message of the project was captured since the daemon abandoned the waiting ones: such a message is no part of the delete. `pending` says that the daemon did not find all of these to hold. Its `cause` is `records` where the deadline passed before a batch selected no row, so that rows can be left, or a waiting message could not be abandoned; in every other case it is the cause that Section 7.16 gives, in that section's order, and `write_ahead_log` also where the log of the store that held the captured messages could not be truncated. The caller then repeats the same request under the same operation key: the repeat makes no further commit of the request, takes what is left and is answered anew. No answer holds a count of the project's records or rows.

Where a batch of an `erase_project` overwrote the text of a revision that a `kernel.commit` wrote, or folded another record into, a later `kernel.commit` and a preview of dispositions under that commit's `intent.producer` and operation key are answered as Section 7.16 says of them behind an erase.

The operation retires no observation but the source descriptors that the daemon published from the text of the project's decisions; of stored source messages, it retires only the evidence that a decision of the project cited and that no live row still cites, as Section 7.16 says of one record. It takes no record of which decisions a session was served and no other project's row apart from such evidence, and it stops no writer. Outside it, and unsaid by `done`, is what Section 7.16 puts outside an erase, for every row, but for the statement records of the project, which it takes under every scope, and the capture plans of the messages that it abandoned. Outside it too, and unsaid by `done`, is a gap that a moved row left in the Memory Store's file, which can hold a copy of an abandoned message's text. A daemon that predates `erase_project` refuses it as Section 7.16 says of an operation it does not know, and the TypeScript client sends none.

### 7.22 Keeping a host's reference

`{"op":"refer_reference", ...}` and `{"op":"retire_reference", ...}` are operations of `kernel.commit` that keep, in the domain `host-references` under the route's bound project and principal, at most one live row a key: the key, the revision, the order and the fields that the caller hands in, and the principal's name as its `author` and `applies_to`. Each stands alone in its commit and in no preview, and a route that names no principal is refused. A `refer_reference` whose order is not above the row's changes no row and answers what stands; one that takes effect overwrites the preceding stored revision's payload in the same commit, where there is one. Where a reference stands, a `retire_reference` is judged by its order alone, and its revision is not compared: where the row's order is not above the operation's, the operation overwrites the payload of the reference and retires the row in the same commit, leaving the row's own order and a digest of the key; where the row's order is above it, the reference stays as it was. Of a key that stands retired it answers `done` at any order, and it raises no row's order and writes no row for a key that has none; the receipts keep the revisions that were answered. An answer never names the key, and a caller puts no text of the reference into the request's `intent` and makes its `request_digest` over no field and not over the key, since the store keeps both. A `kernel.commit` operation that names the domain, or that replaces, retires or marks one of its rows that the route reads, is refused as `invalid_input`, and so is an artifact that names the domain; Section 7.9 lists the reserved id prefixes. A `refer_reference` whose key or field the store would mask as a secret writes nothing and is refused. `erase_project` reaches the rows as it reaches every decision. Behind a commit that overwrote, the daemon attempts one truncating checkpoint of the Kernel store's write-ahead log; where it is held back or does not run, the earlier text can remain in the store's file or in its log until a truncating checkpoint succeeds, which the daemon tries again at a maintenance pass, about every 30 seconds while it runs, unless that pass ended ahead of the try, or its artifact walk failed or counted a failed candidate; the answer does not say so. An overwrite also leaves what Section 7.16 puts outside an erase. The checkpoint waits for the store's writer until the later of the request's deadline and five seconds behind the commit, and then, holding the writer, up to five seconds for a reader or a lock, so the answer can come about ten seconds behind the deadline. A matching page of `kernel.read` with `decisions_of` set to the domain serves the matching rows live at its snapshot for the route's principal; where memory is off it reads none unless `user_list` is `true` (Section 7.12).

The members beside `op`, each of them required:

| Member | Operation | Value |
| --- | --- | --- |
| `key` | both | A string of 1 to 512 bytes, the host's own name of its record. |
| `revision` | both | An integer from 0 to 2^53 - 1, the host's revision of the record. |
| `order` | both | An integer from 0 to 2^53 - 1: in a `refer_reference` the host's count of its hand-ins of the key, in a `retire_reference` the highest order of a reference that it takes out. |
| `fields` | `refer_reference` | An array of 0 to 16 strings of at most 512 bytes together. |

An operation with an extra or missing member, a member of another type, or an integer outside the signed 64-bit range does not parse and is refused with `invalid_params`, unless Section 7.12 refuses it first. Once the checks of the route, of the body's shape and of its size have passed, each of these answers `invalid:invalid_input` ahead of the look-up of a receipt, with nothing written, unless Section 7.12, 7.20 or 7.21 refuses it first: either operation beside any other one, a second of its kind among them, in a preview, or on a route that names no principal; a member outside its bounds; and a `refer_reference` whose key or field the store would mask, or whose fields it would mask as it stores them side by side. Sections 7.12, 7.20 and 7.21 refuse both operations as ordinary writes, not as erases. A `refer_reference` that would write on a route whose principal's name holds a secret answers `invalid:invalid_input` too, as Section 7.12 says of an `insert_decision` there.

An `available` answer from the commit of either operation carries the member `reference`, and its `tokens` and `merged` are empty. `reference` holds `outcome`, and `revision` and `order` where the table says:

| `outcome` | Beside it | Where |
| --- | --- | --- |
| `done` | `revision` and `order` of a `refer_reference`, the row's own `order` behind a `retire_reference` | The `refer_reference` took effect, being above the row's order or of a key with no row, or is equal in every member to the reference that stands. The `retire_reference` is at or above the order of the reference that stands, at any revision, or its key stands retired, at any order. |
| `stands` | `revision` and `order` of the reference that stands | The `refer_reference` is not above that order and is another one, or the `retire_reference` is below that order, also where it names the revision that stands. |
| `retired` | `order` | The `refer_reference` is not above the order of a key that stands retired. |
| `missing` | nothing | The `retire_reference` is of a key with no row. |

Under `stands`, `retired` and `missing`, and under a `done` that repeats what stands, no row changed; but where a build that predates these operations retired a reference with its text, a `retire_reference` of its key overwrites that text and answers `done`. Where the id that a key derives to is held by a row that is no host reference, as a caller of an earlier build could store one, `refer_reference` and `retire_reference` answer `invalid:already_exists` and change nothing. Of two hand-ins of one key at once the later is judged by the row that the earlier one left.

An unoverwritten row holds the key in `payload.summary`, and in `payload.rationale` the text of a JSON array of the revision and the array of the fields, as `[4,["a field","another"]]`; `source_revision` is the order, and `payload.author` and `payload.applies_to` name the principal. A reference is a row of the domain whose `object.source_kind` is `host_reference`. A row of the domain with another source kind is one that a caller of an earlier build stored, and is no reference. In any domain a rationale can be a JSON array of a signed 64-bit integer and an array of strings, as a reference's is. A page serves `<REDACTED:secret>` for that whole rationale where the running build would mask the stored array or any of its strings, and the stored text otherwise. A reference then shows neither its revision nor its fields; `source_revision` still gives its order. A matching page tests the query's terms against both served texts; the encoding adds no member names to either text. A page that serves an overwritten revision at an earlier `as_of` carries `[redacted:operator]` for its summary, an empty rationale and neither `author` nor `applies_to`, as in Section 7.16. A page of `explicit_search` that names no domain returns the rows too, with `domain_id` `host-references`, and the search projection publishes none of them.

A request sent again under its operation key and digest that passes the checks ahead of the look-up of a receipt is answered from the receipt of its commit, whatever reference it names, and runs no checkpoint, also where the first answer was lost or was an error behind a commit that stands. Where a later commit overwrote the reference that the first one wrote, it answers `invalid:operation_key_reused`, as Section 7.16 says behind an erase. So a caller gives each hand-in and each retirement an operation key of its own. The TypeScript client sends neither `refer_reference` nor `retire_reference`, and its fake kernel answers each `invalid:invalid_input`.

### 7.18 `kernel.read` with `block_room`

`block_room` is an optional boolean of `kernel.read` (Section 7.13). `true` asks which memories of the project the
`<project-memory>` block of a new session under the route's own principal has no room for. It stands with `surface: "explicit_search"`, `gated` or not,
and beside no `as_of`, `object_ids`, `before` or `matching`; elsewhere the body is `invalid_params`, before any row is
read. Both plugins send it for `/eidnara-memory-mark list` and for nothing else.

The answer then carries `block_left_out`, an array with the `object_id` of each memory that can enter a block and is
left out of this one for its room, in the order in which a block takes them and 8,192 at most. The block is fitted for the answer and
kept nowhere: the read, the order and the token budget are those of a pass, for a session that has stated none of
the memories. So a rule that the asking session has stated itself is judged as any other, though its own block
admits it only by the rule for a session's own facts above. The answer is no word of what a session that is open now was given.

`block_left_out` is absent where `block_room` is not `true`; where memory is off for the route and `user_list` is not `true`; where the
configuration, as it stands now, gives the next session no block, by `memory.enabled` or
`memory.auto_inject.enabled`; where the read behind the block was cut short by its caps, of which open work and the
records of the files have some of their own; where the history of such a file or of a document gave no answer in time;
where more than 8,192 memories find no room; where the read took more than two seconds, or failed, or was of another
snapshot than the page's `known_as_of`; and where the request ended ahead of it. The page is as it would be without
the question. Then nothing is known of the room, and a client says no more than that. An empty array says that each
memory that can enter the block has room in it.

The two seconds and the end of the request end a wait for one of the Kernel's readers and a statement that is under
way, and no other begins behind them. The answer still waits for what a pass reads beside these without a bound of its
own, the configuration files, the files that the block names and the names of the project's documents, and for a lock of
SQLite's.

### 7.19 `kernel.project.show`

`kernel.project.show` is a read-only method on the Context route. It answers, for the route's bound project alone, how many memories the Kernel store holds for it, and appends nothing to the Kernel's commit log. It rides on the kernel routes' shared envelope, as `kernel.chain` does (Section 7.12), and the route's state is answered before the body is read, as there. Beside the envelope's keys the body has no member, and a body with any other member is then refused with `invalid_params`. A request that passes both and whose `project_root` is not, byte for byte, the resolved form of the root that the route was opened with, as the bind resolved it (Section 8.2), answers `invalid:project_mismatch`, as an `erase_project` does (Section 7.17). A `project_root` that is neither the root that the route was opened with nor its resolved form is refused with the same state before the body is read. It asks nothing of the memory switch: a route whose memory is off is answered as any other.

An `available` answer carries `memories` and `kept_for_one_principal`, each a non-negative integer, and `archive` in the form that Section 7.20 gives; no other answer carries any of them. `memories` counts the live decision rows of the domain `memory` under a scope object that holds the project's term: the project's own, and that of each principal (Section 7.2). A corrected record counts once, by its live revision; a retired and an erased one do not count; a row that `kernel.read` hides from its reader counts. `kept_for_one_principal` counts those of them whose scope object also holds an `entity` term. The answer holds no text of a record, no object id and no principal's term, and a project of which the store holds no such row answers 0 and 0.

### 7.20 Archiving a project's memory

`{"op":"archive_project","operator_id": string,"archived": boolean}` is an operation of `kernel.commit` that sets, with `archived` true, or ends, with `archived` false, the state *archived* of the route's bound project. It changes no row of a record. The latest of the daemon's own archive or restore commits for the project determines its state; with neither it is open. Behind the request's commit, also on replay, the daemon appends a commit of its own only to change the project's state; its `actor` is `operator_id`. A replay can change the state again if an opposite operation has since changed it. The request's own commit changes no row and creates no scope, as that of an `erase_project` does (Section 7.17).

Once the route, body shape and size checks have passed, each of these answers `invalid:invalid_input` ahead of the receipt lookup and writes nothing, unless Section 7.21 refuses it first: an `archive_project` beside any other operation, a blank `operator_id`, one outside 1 to 512 bytes or one the Kernel's redaction would change, and a preview that holds an `archive_project`. An `archive_project` that passes those checks but names a `project_root` other than the bound root's resolved form answers `invalid:project_mismatch`, as in Section 7.17, unless Section 7.21 refuses it first. The connection key is the authority: any harness can archive a project whose route has memory on; where memory is off, including while the project is archived, only a `cli` route admits the operation (Sections 7.12 and 8.2).

While the project is archived, its memory switch is off on every route, including routes already open (Sections 7.9 and 7.12); restore puts back the switch each route was opened with. Behind a start of the daemon the state holds from the moment at which the Kernel store is open: until then a kernel route that reads the store answers `unavailable`, and `memory.capture` can queue a message; once the archive is known, `memory.capture.next` hands out no work for the project, and a waiting message can still expire; Section 7.9 says what the restore does with it. A pass that takes its route's settings before the store opens can still serve the `<project-memory>` block its session stored before the archive; a pass that takes them while the daemon knows the project to be archived serves no such block. The archive does not withhold a session's notes. The MemoryReviewer worker passes the archived project over. On a `cli` route of an archived project, once the route, body shape and size checks have passed, a `kernel.commit` holding none of `erase_decision`, `erase_project` and `archive_project` answers `invalid` with `admission_policy`, for a commit and for its preview, ahead of the look-up of a receipt, and writes nothing, unless Section 7.21 refuses it first; each of the three must stand alone and is subject to its own checks. On any of its routes `review.accept` answers the terminal `disabled` after the route's state and the shape of the body have passed (Section 7.8).

An `available` answer to an `archive_project` carries, beside `receipt`, `known_as_of`, `tokens` and `merged`, the member `archive`: `{"state":"open"}` or `{"state":"archived","operator_id": string,"at_ms": integer}`. It gives the state read after the operation, and, if archived, the operator id and time in milliseconds since the Unix epoch of the commit that set it. `tokens` and `merged` are empty. An `unavailable` answer leaves open whether the state was set, and the caller repeats the same request under the same operation key. An `available` answer to `kernel.project.show` (Section 7.19) and one to `kernel.project.export` (Section 7.23) carry the same member. A daemon that predates `archive_project` refuses it as Section 7.16 says of an operation it does not know, and the TypeScript client sends none.

### 7.23 `kernel.project.export`

`kernel.project.export` is a read-only method on the Context route. It answers, for the route's bound project alone and in one page, every revision of the project's memories that a hand-over to another data root carries, and appends nothing to the Kernel's commit log. It rides on the kernel routes' shared envelope, as `kernel.chain` does (Section 7.12), and the route's state is answered before the body is read, as there. Beside the envelope's keys the body has no member, and a body with one is then refused with `invalid_params`. A request that passes both and whose `project_root` is not, byte for byte, the resolved form of the root that the route was opened with, as the bind resolved it (Section 8.2), answers `invalid:project_mismatch`, as `kernel.project.show` does (Section 7.19); Section 7.17 says how a caller comes to that form. A `project_root` that is neither the root that the route was opened with nor its resolved form is refused with the same state before the body is read. It asks nothing of the memory switch or of the project's state: a route whose memory is off and a route of an archived project (Section 7.20) are answered as any other.

An `available` answer carries `rows`, `left_out` and `archive`. The answer is whole or holds no row: `rows` is held to the bounds of a page of `kernel.read`, 8,192 rows and 8 MiB, and where the rows of the carried records pass either, the answer carries `archive` and `over`, the word `rows` or `bytes`, and neither `rows` nor `left_out`. No other answer carries any of these members. The rows are decision rows of the domain `memory` under a scope object that holds the project's term, the project's own and that of each principal (Section 7.2), in ascending order of the commit that created each and then of the object id. A record is the rows of one `first_id`, as Section 7.12 gives it. The verifier's attestation of a memory, a row whose object id opens with `verattest:`, is the daemon's copy of that memory's summary and no record: it stands in neither `rows` nor `left_out`. `left_out` is an object with exactly the six members below, each a count of records and each present also at zero. A record is left out, with every row of it, and counted once in `left_out`, under the first of these that holds:

- `erased`: an erase replaced its text (Section 7.16).
- `joined`: the way from its rows to their head crosses a merge or a fold, so that `head_first_id` differs from `first_id`.
- `daemon_written`: one of its rows has a source kind that `kernel.commit` does not take from a route, an object id under `memreview-decision-`, or the source id `tool_failure` or one that opens with `tool_failure:`.
- `hidden`: the class of one of its rows is `secret`; one of its rows has no admission; the object id, the decision id or the source id of one of its rows holds a secret that the running build's scan finds, or cannot be scanned whole; the newest admission of its last row reads as `rejected`, `contradicted` or `quarantined`; or the explicit-search surface hides its last row for another reason.
- `disputed`: the newest admission of its last row is `disputed`, or, whatever its word, is one whose policy revision differs from the running build's or that contains an admission word the build does not recognize (Section 7.12).
- `stale`: the newest admission of its last row is `stale`.

The class and the surface of a row that a commit invalidated are judged by its admissions as they stood just ahead of that commit and by the present class of the evidence that it cites; the newest admission of a record's last row counts also where that commit wrote it. `archive` is the member that Section 7.20 gives.

Each element of `rows` holds `object_id`, `decision_id`, `revision`, `lineage`, `source_kind`, `category`, `sensitivity`, `summary`, `rationale` and `state`, and where they apply `replaces`, `own` and `author`. `revision` is the row's `source_revision` and `lineage` its `source_id`. `sensitivity` is the class at which a read serves the row, which an admission, or the evidence that the row cites, can hold above the row's own. `state` is `live` for a row that no commit invalidated, `corrected` for one that a row of the same record replaced, and `retired` for a last row that a commit retired. `replaces` is the object id of the row that this one replaced; a record's first row has none, also where a merge made it. `own` and `author` are principals' terms in the form of Section 7.2, `own` for a row under a principal's scope and `author` for a row that holds an author. A row has no member for a principal's name, a scope id, a commit sequence, a time or a citation; its `category`, its texts and writer-chosen ids can nevertheless contain such values. `category`, `summary` and `rationale` are given out as on a page of `kernel.read` (Section 7.13). The `rationale` of a captured fact names the session and the message that it was taken from, and can hold the words that were typed there, the model that read them, another session and message of the project, the object ids of other memories, also of ones that are left out, and evidence ids and commit sequences of this store.

Where the store of the captured messages is not open, or the daemon could not abandon those that a restore abandons (Section 7.9), an `archive_project` that would end an archive answers `unavailable`, appends no commit of the daemon's own and leaves the project archived.

### 7.21 Writes beside a transient result

While the newest committed window of the session holds a transient tool result that no assistant message answers, a
write by `eidnara_memory` or `eidnara_note` takes no effect and is refused with `unsupported_retention`: the reason of
an `invalid` state on a kernel route or a tool error on the facade. On a route with a transient tool a session state
that cannot be read refuses such a write as well, and a `kernel.commit` that is the user's own mark or an erase is not
refused. Either refusal names its path, `memory_write` for `eidnara_memory` or `note_write` for `eidnara_note`.
On `kernel.commit` the refusal meets each commit and each preview but two: one whose `source_kind` is `user` and whose operations, at least one, are all `disposition`, which is the user's own mark, and one whose only operation is an `erase_decision` or an `erase_project`; an `archive_project` is refused. There it comes behind the checks of the route and of the body's shape and behind the refusal of a route whose memory is off (Section 7.12), and ahead of the size checks and of every later check, that of an archived project among them.
For a
given path and answer form, the refusal bytes are the same regardless of the content and on a repeat under the same
condition; they include no byte, length or digest of that content. The refusal comes ahead of the look-up of a receipt,
so a write sent again is refused in the same bytes, also one that was applied earlier, and the answer does not tell that
it was applied. A result that no committed pass has shown the daemon refuses nothing. A transient result in a committed
window that later messages followed (`suffix_follows`) does not by itself refuse a memory or note write, whether or not
those messages include its answer. The daemon does not see whether one of those messages answers the result, so it takes
a write there also where none does and the step under way is the transient answer. A client tells the agent to make the
write in a later turn and without what the result said. On a route with a transient tool, or in a session in
which a pass of this build has withheld something, `todo_state.set` stores nothing and answers `ok` where it would have
stored the list, since the list can be an argument of a transient answer that no pass has shown. When the route's tool
list is nonempty, invalid or unreadable, or a pass of this build has withheld something in the session, `state_sync` uses
the stored `last_todo_state` it read for the sync instead of the list sent with the request and neither sets nor clears
the anchor from its `todo_synthetic_anchor`. While Eidnara holds the fold authority of a primary session, a later `HARD` or `SOFT`
pass that carries `todo_tool_present` as `true`, and whose window goes to the end of the array, reads the list from the
newest to-do call that stands behind the last rendered segment and in no transient answer.

### 7.24 `host.projects`

`host.projects` is a bearer-authenticated, route-free read for the user's own command line:

```json
{"op":"host.projects"}
```

The response has `op:"host.projects"` and `state`, `available` or `unavailable`. An `unavailable` response has no other member: one of the daemon's two stores, the Kernel's or the Memory Store, is not open, or the read failed or did not end within one second. An `available` response has `projects`, an array of objects in the order of their `digest`, and `more`, the number of projects it left out. The array holds the first projects in that order whose objects fit the bound of a channel-0 body (Section 7.1), and at most 256. There is one object for each project for which the stores hold a live memory, a pending capture source (Section 7.9) or a session root. Each object carries `digest`, the 64 hexadecimal digits by which the Kernel's scope names the project; `path`, the project root's path where the store holds a session root of that digest, and no such member otherwise; `directory`, beside a `path` alone, `present` where `path` resolves to itself and a directory stands there, and `absent` otherwise, also where `path` is a symbolic link or leads through one and where it cannot be resolved; `memories`, the count of the live rows of the domain `memory` under the project's scope and under each principal's scope of it, rejected and quarantined rows among them; and `waiting`, an object that holds, for each harness with a pending capture source of the project, that harness's name as `route.open` took it with the count of those sources, empty where none waits. The `digest` of a session root is taken of the path as the store holds it, as a bind takes it, and the path is not resolved again for the digest. `memories` is what is stored: it is neither the number of rows that the project's list shows on a route nor the number that a block can read, and a client prints it as the stored count. No member carries a text of a memory or of a message, an error code, the id of a session or the name of a principal. `path` and the names in `waiting` are strings that a client of the daemon chose, and a client prints them as such. The read writes nothing to a store, opens no route, begins no capture and calls no model. No method of the portable contract and no answer of the gateway carries any of it.

## 8. Host and handler lifecycle

### 8.1 Startup and readiness

Host startup order is normative:

1. acquire the single-instance lock;
2. mint a fresh key and daemon ID, or a fresh daemon ID beside the zero key of Section 2;
3. construct trusted `HostInit` storage and capability configuration;
4. invoke linked component initialization exactly once and wait for it to return;
5. take the door and bind its socket where the start names a person (Section 4.1), then bind the owner-only Unix setup socket;
6. atomically publish the connection file, and then the door's;
7. accept clients and routes.

There is no provider registration socket or transport-selection handshake. `Hello` and `HelloAck` remain role-invalid on consumer connections.

`Handler::initialize` may begin asynchronous store opening. Publication therefore means transport-ready, not storage-ready. Discovery, authentication, ring attachment, catalog, and route bind MUST work while storage opens. Unless the operation specifies another answer, an admitted request that needs a store not yet open during that window receives terminal application error `store_unavailable`; the client MUST NOT classify it as a transport disconnect. If the `host.projects` read finds either store not open, the host sends a channel-0 `Response` with body `{"op":"host.projects","state":"unavailable"}` instead (Section 7.24).

```mermaid
sequenceDiagram
  participant M as Linked Handler
  participant H as host-runtime
  participant F as Connection file
  participant C as Client
  H->>H: lock, fresh key and daemon ID
  H->>M: HostInit; initialize once
  H->>H: bind owner-only setup socket
  H->>F: atomic owner-only publish
  C->>F: bounded validate/read
  C->>H: setup socket + three-message authentication
  H-->>C: ring descriptors, grant, activation token
  C->>C: attach both ring directions
  C->>H: application envelope traffic
```

### 8.2 Route allocation and bind

For every valid `route.open`, host MUST:

1. allocate a nonzero channel unused across all live consumer connections;
2. choose a nonzero epoch strictly greater than every prior epoch used for that channel in this host incarnation;
3. create handler-visible route handle and identity;
4. call handler bind with the validated typed target (module and role from the Section 7.2 matrix) before publishing the route to client;
5. on acceptance, install route then return tagged `route.open` response;
6. on rejection, call route-gone exactly once because handler observed the handle, release it after callback completes, then return terminal bind error.

The channel namespace is process-global, and `Handler` keys bindings and cleanup by the complete `(channel, epoch)` handle. Two simultaneous connections, two roots for one session, and two sessions MUST never hold the same live channel. Channel reuse is permitted only after all prior work is settled or cancelled, route-gone completes exactly once, and the epoch advances strictly. Late frames and callbacks for an old epoch cannot observe, mutate, or remove new route state. At `u32::MAX`, that channel is permanently retired for the host incarnation. If all channels are live or retired, the host returns terminal `target_unavailable` without calling bind.

A bind stores `project_root`, `harness`, `session`, and, where the request names one, `principal` as handler scope. The bind pins the project that `project_root` resolves to, and the route serves that project until it closes. A request's `project_root` is accepted where its bytes are the root the route was opened with or that root's resolved form, but for that of an `erase_decision`, of an `erase_project`, of an `archive_project`, of a `kernel.project.show` and of a `kernel.project.export`, which are accepted in the resolved form alone (Sections 7.16, 7.17, 7.19, 7.20 and 7.23). The pin fixes the route's Kernel project, its capture and classifier scope, the resolved form through which the project tier of the configuration is read again behind the open, the lineage the daemon records for a pass, and the lineage row that a `todo_state.set`, a `session.flush` or a `state_sync` writes in the Memory Store where it makes the session's stored state; the configured documents a pass reads, the memories and notes authority (and with it the review ledger), and the lineage row that a pass's commit or a descent's copy writes in the Memory Store follow the path the route was opened with, and only the methods in the kernel routes' scope (`kernel.*`, `retrieval.*`, `review.*` and `search.lifecycle.*`) and the capture and classifier methods compare a request's `project_root`. Multiple routes for one session are valid. Host MUST NOT merge them by session alone. A route bound with harness `cli` is observational: it authorizes and resolves its project like any route and answers every read it is otherwise entitled to, and the daemon excludes it from background participation (MemoryReviewer worker enrollment, scheduler root and schedule selection, and search maintenance rosters), so opening or closing it changes no other route's effective binding. An observational route may hand in a capture checkpoint with `memory.capture` and take and answer work with `memory.capture.next` and `memory.capture.submit`, under the capture switches of every route. Work leased to it is made from the queued sources of its own session alone, beside the stored memories of the project that any extraction is given; it is issued whether or not the configuration names a History Summarizer model chain, and names no `model`; its submit carries none, and the caller runs the work on a model of its own. What an answer says of a source that no model answered counts for the sources of the same session alone (Section 7.9). A queue that such a route drains starts no judging of the block's order, and the daemon starts no model run on account of the route; a route of another harness that is bound to the same project keeps its own judging, which a pending source of an observational route holds back as one of any harness does, where both routes name the same principal or both name none (Section 7.9). `harness` remains a scoping claim (Section 2) and no authority: the connection key grants every operation, and a client that holds it can claim any `harness`. The value `cli`, and no other value, makes the route observational and exempts `kernel.commit` from the memory-off refusal in Section 7.12, subject to Section 7.20 on an archived project. That refusal keeps a consumer whose own reading of the memory switch is stale from making `kernel.commit` writes other than the marks that Section 7.12 excepts on a route of another harness whose memory is off; it is no boundary, because a client that holds the key can claim `cli` without further authority. The seeding mode, which binds with `cli`, checks the seeding marker of its data root in its own process before it connects; the host reads no marker.

```mermaid
sequenceDiagram
  participant C as Client
  participant H as host-runtime
  participant M as Handler
  C->>H: Request ch=0 route.open corr=N
  H->>H: allocate global channel + next epoch
  H->>M: on_bind(handle, identity)
  alt accepted
    M-->>H: accept
    H-->>C: Response route.open corr=N
  else rejected
    M-->>H: reject
    H->>M: on_route_gone(handle) exactly once
    H-->>C: Error corr=N
  end
```

Local close racing `route.open` wins. A late successful bind MUST NOT enter client cache. Client sends best-effort route `Goodbye`; if it cannot queue cleanup safely, it closes the connection. Host still invokes route-gone exactly once.

An abandoned `route.open` reaches the same state by a different route: a caller that drops or times out after the request is written leaves a correlation the client will not settle, and identity `0/0` has no legal `Cancel` to withdraw the operation (Section 6.2), so the host may still bind and answer. That `Response` arrives unmatched. Dropping it as an ordinary unmatched terminal would strand the binding for the life of the generation, because the client never learns the handle and can therefore send no route `Goodbye` for it; each repeated abandon would consume another host route and channel permit. The client MUST therefore treat an unmatched control `Response` that names a route as a late bind it cannot own and apply the same remedy. A bind already present in the client route cache belongs to a caller that received it and MUST NOT be released this way.

### 8.3 Request identity and allocation

Each sender allocates correlations monotonically from 1 within a connection generation. The two directions are independent namespaces: a host `Ping` correlation MAY be numerically equal to a pending consumer correlation on the same connection, and neither affects the other. Matching is direction-scoped by frame type: `Response`, `Error`, `StreamData`, and `StreamEnd` settle only consumer-originated requests; `Pong` settles only host-originated `Ping`. The no-reuse rule applies within one sender's namespace. A correlation MUST NOT be reused, even after terminal completion. `u64::MAX` may identify one final request; before another request, sender MUST retire the generation and reconnect.

Host pending state is keyed by full request identity. Sender-side no-reuse alone cannot stop a buggy client: a reused correlation on a different route keys a distinct pending entry and would dispatch a mutating handler operation twice. The host therefore enforces the monotonic allocation rule on ingress with a per-generation watermark: it MUST track the highest consumer `Request` correlation seen on the generation and treat any consumer `Request` (control or routed) whose correlation is not strictly greater than that watermark as a protocol violation that closes the generation before any dispatch. One `u64` per generation makes the check exact and bounded; it also obligates the sender to write `Request` frames in allocation order. `Cancel`, `Pong`, and `Goodbye` reference existing identities and are exempt. For ingress, a routed `Request` to an absent or stale route gets terminal `unknown_channel` and never reaches handler; stale or unknown `Cancel`/`Goodbye` is an idempotent no-op. For client ingress, unmatched or stale response/stream frames are dropped with redacted rate-limited diagnostics. First terminal wins; duplicate or late terminals are dropped. No frame from an old generation, wrong channel/epoch, unknown correlation, or terminal correlation may affect current work.

Implementations MUST use finite limits for live connections, routes, pending correlations, handler tasks, queued requests, and aggregate buffered bodies. Limit exhaustion before dispatch of a routed or control request returns terminal `server_busy` for that correlation, except at a connection's own bound of 32 unsettled `host.shutdown` requests and no-dispatch rejections together, whose 33rd closes the connection; `target_unavailable` is reserved for route admission, `route.open` failures such as channel exhaustion (Section 8.2), so each code keeps exactly one recovery rule in Section 10.2. Under the bound of 32 count a `host.shutdown` request and a rejection sent without a pending-request permit (`server_busy`, `unknown_channel`, or `invalid_control_request` for a control body over the cap), each until its terminal is published; with the bound held, the next one closes the connection and gets no terminal. Rejection MUST NOT silently queue without a deadline.

Pending-request and handler-task capacity is split into two independent permit classes. Each component declares, immutably and before handler initialization, its reserved handler tasks, reserved unsettled (pending) requests, retained resident bytes, an upper bound on general-class handler tasks it can hold concurrently parked on internal admission, and route class; the direct profile's ModelExecution component is the only reserved-class declarer, and `context` and `local_embeddings` keep zero reservations and the general class, with `local_embeddings` declaring a parked-task bound of `1 + max_waiting_queries` for its query lane. Startup checked-sums every declaration and MUST refuse to initialize unless, after subtracting the reservations, at least one general pending slot, one general handler-task slot, and one maximum-size ingress body remain, and the summed parked-task bounds leave at least one free general handler-task slot; declared retained bytes are subtracted from the frame-admission (ingress) pool alongside the resident catalog, never from the egress or scratch reserves. Every routed request draws both its pending and its task permit from the class stored on its installed route at bind time: the host never parses the application body to pick a class, saturating one class never consumes the other, and exhaustion of either class returns the same pre-dispatch `server_busy` terminal. A handler whose declarations are all zero observes the original single-pool behavior.

## 9. Requests, streams, cancellation, and close

### 9.1 Unary and streaming terminals

A routed `Request` carries exactly one correlation. Host may produce:

- unary: one `Response` or `Error` terminal;
- streaming: zero or more `StreamData` frames, then exactly one `StreamEnd` or `Error` terminal.

All response frames MUST echo channel, epoch, and correlation. `StreamData` is nonterminal. `StreamEnd` is transport terminal; application protocols may define an earlier in-band terminal event. The managed Rust history_summarizer treats its in-band run terminal as authoritative and treats premature `StreamEnd` as failure.

Transport never parses routed application bodies. Handler `Response(Vec<u8>)` becomes `Response`; handler `Error` becomes canonical `ErrorBody`; handler `Streamed` ends with `StreamEnd` after emitted stream items.

### 9.2 Cancellation

Client sends pure-header `Cancel` with target route and correlation. If request is pending, host requests task cancellation and emits exactly one terminal `Error{code:"cancelled"}` when cancellation wins. If work already terminated, Cancel is a no-op. Cancellation is best effort: without an observed terminal, caller outcome remains `outcome_unknown`.

For the Context component's `kernel.commit` write (not preview) and `kernel.artifact.ingest.page`, the daemon stops waiting for a write gate or lock when it observes cancellation. It checks again at admission. An abandoned wait publishes no new commit or receipt, or no staged page, respectively. The host joins the request's unit before publishing its `cancelled` terminal. A cancellation racing with an admitted write does not undo it: a commit or staged page may exist. So `cancelled` does not say that a `kernel.commit` wrote nothing: a client tells it as a write whose outcome is not known, and does not send it again by itself.

For one of these requests already waiting on a held application gate or SQLite lock before admission, the host targets one second from processing the matching `Cancel` to publishing its `cancelled` terminal, when cancellation wins and the connection can publish it. This is not a client receipt deadline. It excludes work queued in a full blocking pool, operating-system stalls, admitted transactions, and settlement after a failed COMMIT. After a `kernel.commit` COMMIT failure, the host still waits for the settling attempt, including its SQLite lock wait, even if the request is cancelled; if this delays the terminal beyond the managed TypeScript client's default five-second cleanup deadline, the client retires the connection.

For `memory.capture`, `session.delete`, `kernel.artifact.ingest.finish`, `review.accept`, the memory classifier's `run_task`, and `search.lifecycle.rebuild`, `.recover`, and `.abandon`, cancellation stops waiting for the answer, not the submitted store work. Its effects can appear after `cancelled`. Reconcile through the operation's own receipt or status rules; neither class permits generic replay. A capture goes on because a harness that ends cancels what it has just handed in, and no other one hands that in for it; behind the deletion of its session it stores no message that Section 7.9 keeps out of capture. Cancellation behavior for reads is unchanged.

### 9.3 Liveness and health

Consumer liveness uses pure-header `Ping`/`Pong`, not a channel-0 JSON health operation. Host sends Ping on channel 0; client returns Pong with identical flags, channel, epoch, and correlation. A missed Pong invalidates the connection only under host's bounded liveness policy.

Managed Rust and TypeScript readers own Ping/Pong independently of application waits and stream consumption. A Ping during a unary or streaming request MUST produce Pong without settling, cancelling, or delaying the application request. Stream queue saturation MUST NOT block this liveness path.

Handler health is host-internal. Host invokes `Handler::health` on a dedicated control task, never as an ordinary routed request and never while holding handler/store locks. Current handler health reads memory alone, some of it under mutexes, runs no store query, and returns `ok`, `degraded`, or `failing` plus optional detail and metrics. Waiting for a predecessor's storage lease reports `degraded` without making transport unready.

Host bounds the handler callbacks `initialize`, `bind`, `route_gone`, and `health`, and the `shutdown` of an incarnation that recorded `running`, by `lifecycle_callback_deadline` (default 30 s); expiry is host-fatal for that incarnation. The callback that serves `host.projects` is bounded by its one second instead; its expiry answers `unavailable` and is not host-fatal. The `shutdown` of an incarnation that stops before that point (a failed or abandoned `initialize`, a shutdown request before publication, or a failed setup-socket bind or registration, publication, or `running` record write) runs without this deadline, and the instance lock stays held until it returns. `activate` also runs without this deadline: a pending activation keeps running until it returns or shutdown abandons it. The wait charges the deadline in steps of at most 1 s:

- A step's lateness is the delay of its wake past the step's length, less the thread CPU time the callback's polls used in the step.
- A step at most 1 s late charges its elapsed time.
- A step more than 1 s late charges that CPU time, capped at the step's length plus 1 s.
- A step more than 1 s late that follows another such step charges at least its scheduled length.

A host process that the system stops, freezes, or stalls (job control, a cgroup freeze, a paused virtual machine, a host-wide I/O stall) is therefore charged at most the callback's poll CPU time for a stall that delays one step's wake by more than 1 s, however long the stall lasts. Stalls that make two consecutive steps more than 1 s late charge at least the second step's scheduled length. A stall that delays a step's wake by at most 1 s is charged as elapsed time, so a deadline configured below 1 s can expire across it. The `bind`, `route_gone`, and `health` callbacks each run under two waits with separate steps, one on the callback and one on the task that runs it, so one stall can be charged as elapsed time by one wait and not by the other; the health probe continues after the process resumes when both waits keep budget. A callback that stays pending expires after `deadline` of charged time and within `2 × ⌈deadline / 1 s⌉` steps. The wait has no wall-clock bound: each late step adds its own length. The `initialize` and `shutdown` waits read the callback's poll CPU time when a poll returns, so a stall in the step in which a poll of several CPU-seconds returns is charged up to that poll's length. The 1 s limit separates a stall from scheduling latency: host timers resolve to 1 ms, a runnable task on a scheduled process is polled within milliseconds of its timer, and 1 s is one thirtieth of the default deadline, so one forgiven step withholds at most that share of the budget.

### 9.4 Route and connection `Goodbye`

Route close is pure-header `Goodbye` on nonzero channel and current epoch with correlation 0. Host stops new dispatch, settles/cancels route work within its close budget, calls route-gone exactly once, then permits cleanup-gated channel reuse. A request whose interrupted settlement gave up its terminal credit receives `cancelled` only when a credit frees before the close's emission deadline (the remainder of the post-abort budget when the work stops inside it, or one more close budget after deferred work stops), and otherwise stays `outcome_unknown` while the connection keeps serving. Request work that keeps running past the close budget (one budget after cancel, one more after abort) keeps that route closing and its channel reserved; once that work stops, the host settles the route's still-unsettled requests as `cancelled` and calls route-gone, and every other route and connection keeps serving meanwhile, subject to the shared admission limits: the request keeps its pending-request slot until it settles. The host bounds the total work it waits on this way; past that bound the host stops with a fatal lifecycle error. Duplicate route Goodbye is idempotent.

Connection close is Goodbye on channel 0, epoch 0, correlation 0, followed by joined ring teardown and setup-socket close. Unexpected setup-socket EOF has equivalent retirement effect but no peer drain guarantee. Any published request lacking an observed terminal at close is `outcome_unknown`; queued requests proven unpublished are `not_sent`.

## 10. Send outcomes, errors, and retry ownership

### 10.1 Outcome taxonomy

| Event | Outcome | Generic replay? |
| --- | --- | --- |
| encode/admission/queue/deadline fails before frame write | `not_sent` | policy may issue fresh RPC |
| local stale handle/generation detected before write | `not_sent` | open fresh route then retry within owner deadline |
| ring writer proves request frame was not published | `not_sent` | policy may retry |
| host returns `unknown_channel` before handler dispatch | terminal no-dispatch proof | one fresh-route retry allowed |
| request may have been published to the ring, no terminal observed | `outcome_unknown` | **no** generic replay |
| matching `Response`, `Error`, or `StreamEnd` observed | `terminal` | only operation-specific policy may issue new RPC |

A completed ring publication is not proof of handler dispatch, but absence of proof is insufficient for replay. Uncertain publication is always `outcome_unknown`.

Managed Rust and TypeScript clients retry only proven pre-send failures and the host's no-dispatch stale-route response unless an application contract explicitly owns idempotent replay. Any request that may have reached the socket without a terminal returns `outcome_unknown`. Outer caller policy MUST NOT silently multiply client retries.

### 10.2 Error and retry matrix

| Code/event | Terminal for current correlation | Fresh-RPC owner and rule |
| --- | --- | --- |
| `unknown_module` | yes | managed SDK MAY retry `route.open` with new correlation under bounded route deadline |
| `module_reloading` | yes | same |
| `target_unavailable` | yes | same |
| `module_timeout` | yes | same; old control RPC remains terminal |
| `unknown_channel` on routed request | yes; host proves no handler dispatch | managed SDK MAY evict route and retry once on fresh route |
| `server_busy` | yes; host proves no handler dispatch (limit exhaustion before dispatch, Section 8.3) | managed SDK MAY retry with backoff and a new correlation under its owning request deadline |
| `cancelled` | yes; cancellation won (Section 9.2) | no generic retry; caller requested cancellation, only explicit application policy may issue a fresh RPC |
| `invalid_control_request`, `unsupported_operation`, bind rejection | yes | no generic retry |
| `operator_only`, `outside_home` (Section 2) | yes; host proves no handler dispatch of a control operation, and no effect of a routed one | no generic retry |
| `store_unavailable` | yes, application error | caller MAY issue later fresh application request; transport stays connected |
| application `Error` | yes | application-specific only |
| malformed framing / EOF | no terminal possible | classify pending writes from byte evidence; invalidate generation |
| request deadline after possible write | no | `outcome_unknown`, no generic retry |

A rejection with no code of the handler's own carries `bind_rejected`; a Context route's open is rejected so where the files its load reads do not answer inside the daemon's bound.

A retry is always a new RPC with a new correlation. Terminality of one `unknown_module` response does not prohibit managed-client policy from issuing a later `route.open` within its owning deadline.

## 11. Deadlines and backoff layers

Every operation owns one absolute deadline; per-stage timers MUST NOT multiply it. Separate domains are authentication, frame body read, route-open policy, request/response, shutdown, SDK reconnect, and plugin reconnect.

Managed Rust and TypeScript client defaults:

| Owner | Default / bound |
| --- | --- |
| discovery, setup-socket authentication, descriptor transfer, and ring attachment | one 2 s absolute handshake deadline |
| frame completion after first header byte | one 30 s absolute deadline; idle first-header wait is unbounded |
| route open, including retries and backoff | one 30 s absolute deadline |
| request | one caller-overridable 30 s absolute deadline |
| client shutdown and cleanup | one 5 s absolute deadline |
| ordinary queued data frames | 256 slots |
| reserved pure-header `Pong`, `Cancel`, and `Goodbye` frames | 32 slots |
| TypeScript data frames waiting for pool capacity | 64 frames, each holding its byte charge |
| TypeScript pure-header `Cancel` and `Goodbye` frames waiting for pool capacity | 32 frames, at most 16 of them `Cancel`, each holding its byte charge |
| TypeScript binary unary responses held by the caller | one maximum body plus 1 MiB, and 64 leases, charged until the caller releases each lease |

The managed TypeScript transport writes the `route.open` attempts of one opening within 30 s of its start. Where the host refused an earlier attempt, the opening ends with that time, and its callers get the last refusal, also where the last attempt finds the time over before it is sent. That end is where the opening's timer runs, which can be one turn of the event loop behind the 30 s: a route that arrives ahead of the timer in that turn is used. In an opening whose attempts met no refusal, an attempt that finds the time over before it is sent lets a call that has time of its own left open once more. An attempt that was written goes on past it and has 30 s from its own start, a wait for pool capacity included: a route that is bound after the opening has ended is closed, and an attempt without an answer retires the connection. A connection that is lost while its route opens, by such a retirement or otherwise, gives a call one new opening over the next connection, with a budget of its own and within the call's own time.

Data and reserved-control frames share one queued-byte budget; reserved admission is not a byte-budget bypass. Data traffic cannot consume control slots. Exhausting control reserve retires the generation and deterministically settles pending work. Backoff counts the first attempt, and retry delay or a later stage never resets the owning deadline.

Both managed clients publish without waiting on the pool. A frame whose inventory is exhausted waits in admission order, the TypeScript client copying its body at admission so the caller may reuse its buffer, and the client parks on the host's capacity doorbell, so a host consumption or block return resumes publication without inbound data or a timer. The park follows the arm-and-recheck rule of the payload-pool protocol: a reservation is retried after the arm, because a return that lands before the park is recorded rings no doorbell. A pure-header `Pong` publishes from the control reserve past waiting data and is never refused by the client's aggregate memory cap, which waiting data may fill; `Cancel` and `Goodbye` publish after the frames queued ahead of them. A waiting frame that reaches its deadline is dropped unpublished and settles `not_sent`. A data frame past the TypeScript data queue bound is refused as `not_sent` with code `ring_full`. A `Cancel` past its bound is dropped as `not_sent` and counted, and the generation stays open; a `Goodbye` past the control bound retires the generation as `control_exhausted`. A binary unary response past either retained-response ceiling is released unread and fails with `retained_response_limit`; the host's work completed, so the outcome is a terminal, not a retry.

The 2-second handshake deadline spans discovery, setup-socket authentication, descriptor transfer, validation, and ring attachment together, while Section 5.1's recommended host authentication deadline is also 2 seconds. A deployment that needs the full host window for authentication MUST raise the client handshake deadline above it, because these two values are not independent.

## 12. Reconnect, restart, and shutdown

Any EOF, authentication failure, framing corruption, liveness failure, or explicit connection close retires the connection generation. Client MUST immediately invalidate its routes, pending correlations, capability/catalog caches, and late responses. The host has the mirror obligation for every handler-visible route on the retired generation: stop new dispatch, settle or cancel route work within a finite close budget, invoke `on_route_gone` exactly once, and release each global channel only after that callback completes; otherwise a reconnect finds handler bindings and channels still held by the dead generation. A route whose request work outlives the close budget follows Section 9.4: it keeps its channel, and the pending-request slots of its still-unsettled requests, until that work stops. Meanwhile a reconnect receives fresh channels while route and pending-request capacity remain; pending exhaustion answers `route.open` with `server_busy`, and an admitted `route.open` with every `max_routes` slot held answers `target_unavailable` until a held route's work stops. Reconnect MUST reread the connection file and rerun authentication; credentials MUST NOT be cached across host incarnations.

Host restart MUST close the old setup sockets and generations, mint a fresh key and daemon ID as at a start, bind and publish under lock, and reject mixed-generation authentication. Reopened routes receive new connection-fenced handles. Route-only module restart uses new channels or strictly higher epochs and preserves the same connection only if host can prove route cleanup.

```mermaid
stateDiagram-v2
  [*] --> Discovering
  Discovering --> Authenticating: valid snapshot
  Authenticating --> Connected: proofs and daemon ID match
  Connected --> Routed: route.open accepted
  Routed --> Connected: route Goodbye
  Routed --> Recovering: EOF, framing error, restart
  Connected --> Recovering: connection failure
  Recovering --> Discovering: bounded backoff, reread file
  Recovering --> Closed: budget exhausted or explicit close
  Closed --> [*]
```

Graceful host shutdown order:

1. stop accepting connections and route opens, and freeze new routed-request dispatch: a complete, valid routed `Request` arriving after this point receives terminal `server_busy` (host proves no handler dispatch) instead of new handler work, so a busy client cannot starve the drain;
2. remove what it made in its door, and while holding instance lock, daemon-ID-fenced remove own connection file;
3. drain or cancel work within finite shutdown deadline, emitting terminal `Response`, `StreamEnd`, or `Error{code:"cancelled"}` frames while generations are still live;
4. send best-effort connection Goodbye; receiving it retires the generation client-side (Section 6.2), so it MUST follow the drain, or drain-phase terminals would arrive on a retired generation and be dropped;
5. invoke route-gone exactly once for every handler-visible route;
6. invoke the handler shutdown callback exactly once, after route cleanup and health-probe quiescence; the callback must not be aborted: a deadline overrun or panic marks the shutdown non-graceful, but the handler, host state, and instance lock remain owned until every native call and lifecycle callback has actually stopped. Inside that single callback the static composite drains its children in fixed order (`model_execution`, then `local_embeddings`, then `context`), and a child's panic or returned shutdown error MUST NOT skip a later child's drain: failures are collected as typed, redacted diagnostics and surfaced as one deterministic non-graceful failure only after every child has drained, with the instance fence still held. On the forced path (the drain deadline already expired) the callback still runs exactly once, but residual route-gone callbacks that themselves overran their deadline may still be in flight beside it; that incarnation is already fatal;
7. drop handler only after all route-gone callbacks and the shutdown callback complete;
8. ring mappings and setup sockets close as their owning tasks exit (no later than this step);
9. release instance lock.

Work without an observed terminal remains `outcome_unknown`. Forced shutdown may skip wire Goodbyes but MUST preserve local exactly-once route-gone and handler-drop ordering.

An authenticated `host.shutdown` (Section 7.6) initiates this same graceful order, starting only after its committing response is fully acknowledged. The `stopping` lifecycle record (Section 4.3) is written at step 1 and removed with the publication-side cleanup before lock release. Every teardown path MUST demote the phase to `stopping` before retiring the publication, including abandoned or aborted runs: a `running` record whose publication is already gone classifies `wedged`, so unpublishing first would report an operator-visible fault for an orderly stop.

## 13. End-to-end normative examples

### 13.1 Startup, route, call, close

1. Host, one that names no person, locks runtime state, creates fresh credentials, initializes directly linked components, binds the owner-only setup socket, and publishes the connection file (Section 4.1).
2. Client validates one descriptor-anchored snapshot and completes all three auth messages.
3. Client receives two memfds and four stream-socket doorbells, validates both grants, attaches, and commits activation.
4. Client sends channel-0 `host.status` correlation 1 through the ring and finds its own wire word in the answer's `wire_digest` (Section 1). At another word, or none, the client reports the host as another build's and sends no `route.open`.
5. Client sends channel-0 `route.open` correlation 2 through the ring.
6. Host allocates global channel 7, epoch 77, binds the component, and returns the tagged response.
7. Client sends an opaque request on `(7,77,3)`.
8. Host dispatches once and returns one terminal on `(7,77,3)`.
9. Client sends route Goodbye `(7,77,0)`.
10. Host blocks reuse until task settlement and exactly one route-gone callback complete; any reuse of channel 7 has epoch greater than 77.

### 13.2 Storage opening

Host may publish after `Handler::initialize` starts asynchronous storage acquisition. A client can authenticate, attach the ring, list catalog, and bind a route. An admitted request that needs a store not yet open returns terminal `store_unavailable` unless its operation specifies another answer, as `host.projects` does (Section 8.1). A later fresh request succeeds after storage opens; no reconnect is required.

### 13.3 Temporary target absence

A `route.open` correlation receiving `unknown_module` is complete. Managed SDK may wait within its route-open deadline and send a new `route.open` with a new correlation. It never reuses the terminal correlation and never sends application body before route success.

### 13.4 Managed Rust streaming client

`HistorySummarizerProducer` uses `host_runtime::Client` to discover, authenticate, attach the ring, open separate command and subscription routes for one identity, send unary commands, and consume matching `StreamData` until its application run terminal. Transport `StreamEnd` before that event is failure. The managed reader answers Ping while the stream is pending. Every terminal path closes both route handles.

For `session.send`, the producer freezes exact request bytes, authenticated daemon ID, and `(project, harness, session)` identity. After `outcome_unknown`, it may reconnect and resend those bytes once only if daemon ID and identity are unchanged. Daemon or identity change preserves the typed unknown outcome and performs no resend; the durable driver applies backoff and stops that firing before another model.

### 13.5 Timeout after write

Client completes or may partially complete a request write, then deadline expires before terminal. It closes or invalidates pending state and returns `outcome_unknown`. It does not resend generically. Application may later reconcile by operation-specific durable identity; transport cannot infer safety. The managed TypeScript transport ends such a routed request as an aborted one: it sends `Cancel` for that correlation, keeps the connection for its other requests, and sends the next request of that session over the same transport only behind the matching terminal. That terminal answers the `Cancel`. Section 9.2 distinguishes writes the host joins before publishing `cancelled` from operations that can still finish after it. Without a terminal within five seconds the transport retires the connection. A request that ended before its write has no terminal to wait for. Five seconds behind such an end the transport asks for room for the smallest request. With room the watch ends; without room it waits five seconds more if the pool has taken a frame of the client since, and else it retires the connection. It sees what the client wrote and not what the host read: a host that reads one or two frames in that time while more than 32 wait can be given up as one that stands still, where there is still no room and the client has written nothing meanwhile, and one that holds every large block is found at the end of the requests that hold them.

### 13.6 Host restart

Old host fences connection-file removal by daemon ID, closes generations, and drops handler after route-gone. New host creates unrelated key/daemon ID and atomically publishes. Client invalidates old state, rereads file, authenticates, takes the wire word again as in step 4 of Section 13.1, and opens new routes. Old credentials, route handles, correlations, and late frames cannot affect new generation.

### 13.7 Source binding

The owner selects the model credential source once per client process. A nonempty process-owned `AWS_PROFILE` selects profile mode and requires `AWS_REGION`; an absent or empty `AWS_PROFILE` selects the nonrefreshable environment mode, as in the AWS SDK. The selector is the closed object `{"kind":"profile","profile","region","config_file","credentials_file","sso_cache_root"}`. `AWS_CONFIG_FILE` and `AWS_SHARED_CREDENTIALS_FILE` overrides are absolute, and an empty one counts as absent; defaults and `sso_cache_root` derive from the owner's absolute `HOME`. Paths are normalized lexically, and project configuration never selects credentials. The host reads each file through the links on the way to its directory by the rule of Section 4.2, and refuses a file that is a link itself.

The launcher envelope (schema 2), the serve envelope (schema 3), and the active selection carry the selector as optional `aws_source`. Absence is environment mode, and `null` is invalid. Profile mode removes `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, and `AWS_REGION` from the environment credential map, and both native hops reject an envelope that carries both. The launcher captures and admits the selected profile graph before it starts a host; an inadmissible graph fails the start with `harness_unavailable`. A profile-mode host always verifies route claims, including when its environment credential map is empty. A running host keeps its selector, also where a joining owner supplies a different one; a restart that supplies a different one is refused.

Both envelopes carry how the user's Pi reaches Bedrock as an optional `bedrock` object with two optional members and no others. `endpoint` is an address, a string of 1 to 4,096 bytes without a control character. An absent member is the public address. `force_http1` is `true` where Pi speaks HTTP/1.1 to Bedrock and not HTTP/2. An envelope that breaks this is refused. The owner takes both from the environment its process was started with, never from a value that was set later. The address is `AWS_ENDPOINT_URL_BEDROCK_RUNTIME`, else `AWS_ENDPOINT_URL`, and none where `AWS_IGNORE_CONFIGURED_ENDPOINT_URLS` is `true`, which is the order of the AWS SDK in Pi. An empty value counts as none there, and one of blanks as an address. No `endpoint_url` of the AWS config file is read. `force_http1` is set where `AWS_BEDROCK_FORCE_HTTP1` is `1`. The host gives them to a Pi child that calls `amazon-bedrock` and to no other process, as `AWS_ENDPOINT_URL_BEDROCK_RUNTIME` and `AWS_BEDROCK_FORCE_HTTP1`; the AWS credential helper keeps its own hosts. The host does not judge the address, so one that Pi cannot use fails the call, and no call goes to the public address instead. The object is no part of `credential_identities`, of the active selection, or of a route claim: a start that joins a running host does not change it and is not refused for another one. No log and no error holds the address.

Both envelopes carry the user's network settings as an optional `network` object with three optional members and no others. `variables` maps names of the closed set `HTTPS_PROXY`, `https_proxy`, `HTTP_PROXY`, `http_proxy`, `ALL_PROXY`, `all_proxy`, `NO_PROXY`, and `no_proxy` to values of 0 to 4,096 bytes without a NUL. The two bypass names `NO_PROXY` and `no_proxy` instead allow up to 16,384 bytes. `extra_ca_file` is an absolute path of at most 4,096 bytes. `left_out` maps a name of that set, or `NODE_EXTRA_CA_CERTS`, to why the setting reaches no child: `value_too_long`, `path_not_absolute`, `file_missing`, `file_unreadable`, `file_too_large`, `not_certificates`, `copy_failed`, or `no_room`. A name that is both taken and left out, or any other name, value, or member, is invalid. The owner reads the settings from the environment its process was started with, never from a value that was set later, and leaves out what does not fit; no route and no project configuration sets one. The plugin sends each defined proxy or bypass name with its value and spelling unchanged, including empty values. Each harness applies its own precedence. The Pi owner adds `httpProxy` of the user's own Pi settings as `HTTP_PROXY` and `HTTPS_PROXY` where that environment has not set them. It looks for those settings from the home of that environment, in the agent directory that Pi goes by as it loads the plugin, `--agent-dir` ahead of `PI_CODING_AGENT_DIR`, and in no agent directory that is not an absolute path. It reads them once for the life of the process, from a regular file of at most 1 MiB, and not at all where both names are set. A Pi gives each subagent that it starts the proxy, certificate and Bedrock settings of its own start, and a daemon that the subagent starts goes by these alone: a name that the parent was not started with is taken out. A subagent's entry that was started without a parent goes by its own start, and one that was handed settings it cannot read hands on none. In both envelopes `extra_ca_file` is the user's file. A host that starts takes the certificates in it, at most 512 KiB in the file and in the copy, and names its children a private file of its own name, which it writes once it holds the instance and has committed its own selection, when it removes those of earlier hosts; a file it cannot use is left out with its reason, and the start goes on. A read that brings nothing within two seconds, as from a network drive that hangs, counts as `file_unreadable`, and what it brings later is dropped. A copy that is not there, since it could not be written or was removed, is reported as `copy_failed`. Where the settings do not fit the 64 KiB of either envelope beside the rest, every one is left out with `no_room`, or the member is absent where the names do not fit either, and the start goes on. A start that joins a running host changes none of that host's settings.

The host gives the settings to two children: the harness of a model call, as the variables themselves with `NODE_EXTRA_CA_CERTS` naming the copy, and the AWS credential helper, on its standard input. The host's own sockets and the gateway use none of them. The settings are no part of `credential_identities`, of the active selection, or of a route claim, so another proxy refuses no join and no call, and the calls of every route use the host's settings, whatever the route's owner was started with. No log, error, or response holds a value of them.

Both envelopes carry the person whom a host under a user of its own serves (Section 2) as an optional `person` object with three members and no others: `uid`, the person's user number; `door`, the absolute path of the door's directory; and `homes`, the absolute paths of the directories in which the person's projects lie. A member that is `null`, or that lacks one of the three, is invalid and not an absent one. No managed owner sends the member.

The launcher, the started process and the runtime itself each refuse the person, and the first ahead of a restart's stop: where `uid` is root's, the host's own or the kernel's overflow id, or the host's own is that id; where `door` is no directory as Section 4.1 has it; and where one of `homes`, or a mount at or below it, lacks `ro` or `nosymfollow`, since the host could write there, or a link of the person's could lead it to a file that the host may read and the person may not. What changes behind the launcher's look can still stop the start that follows a stop. A data root is one person's for good: a start writes `person` down in `eidnara/harness-closures/person.json` of the data root, and is refused where that file names another `uid`, or where there is a store and no such file. A start that joins a running host changes nothing of whom it serves, so one that names a person is refused with `harness_unavailable` unless the running host was started for the same `uid`, `door` and `homes`; one that names nobody joins. A restart goes by its own envelope: it can give the same person another door or other homes, and one that names nobody is refused while the host serves a person. In each of these cases standard error says why.

A managed `start` names its Eidnara payload with `--payload-manifest-digest`. The launcher refuses a running host whose connection file holds another wire word than the launcher's own, or none, with `incompatible_daemon` ahead of authentication (Section 4.1). After authentication and version compatibility,
the launcher refuses a different running payload with `native_payload_invalid` before it considers adding a runner.
`probe` takes the digest too, and the command line's `status` and `doctor` give it their own: a daemon that is
otherwise healthy and runs another payload is `native_payload_invalid` with the state `running` there, and its report
stands beside that.
The production inputs lock governs whether a missing runner can be added after admission; it does not replace the payload check.

The active selection has one shape: the optional `opencode`, `pi`, `credential_identities`, and `aws_source` members and no others. A selection of any other shape is invalid, and so is a link at its name, which nothing follows: a fresh start replaces it, `stop` removes it, and a join to a running host is refused with `harness_unavailable`. A join that supplies a harness descriptor for a harness the committed selection lacks adds that harness if the running generation records the launcher's own production inputs lock and the join shows each of the selection's `credential_identities`, and its `aws_source` where it has one: the launcher copies and validates its closure and writes its digest down under the lifecycle transaction lock. It synchronizes neither to the disk, and a fresh start synchronizes its selection and not the copy, since a session waits for the start: a power failure can tear a copy and ends the host too, and the next start hashes each file of a copy before it selects one, and copies a torn one again. It writes it beside the selection, which stays as the start of the host wrote it, in a file `joined-harnesses-<daemon ID>.json` of the closure root: a JSON object with the optional members `opencode` and `pi`, which holds what every join has brought the daemon that the launcher authenticated, as 32 lowercase hexadecimal characters in the name. A host reads the file with its own ID alone, so one that a late join writes for a daemon that is gone by then changes nothing for the daemon that has the root. A later join and a restart read it too and go by the selection and that file together; below, a harness that the selection names is one that either names. Both leave out what their own build does not qualify. A restart leaves out a copy that does not validate, and a join one that is gone, so that a start with its files copies it again. Each start removes the files of other daemons, and `stop` removes all. A launcher of an earlier release knows only the selection. The running host only reads that file, and only once it has written its own selection. It reads it again at each question for a harness it lacks and opens a closure its own build qualifies. Until it has, a model call for that harness is refused with `harness_unavailable`, and the subreason tells three cases apart. Where that file does not name the harness, or does not read as such an object, it is the reason of the host's start: `descriptor_absent` where that start supplied no descriptor for the harness, else why the supplied one could not be used, such as `closure_incomplete`. Where the closure that it names does not open, it is the reason of that failure, and the next call tries again. Where the opening outlasts the availability budget, it is `closure_unverified`; that opening goes on, and a later call uses it if it succeeds. A harness for which the launcher gets no copy, or that it may not add, is left out of the selection, and the join is admitted without it. The result of such a join carries the check `artifact.harness_copy` with the status `warn` where the session can do something about it: `harness_copy_unwritable` where the store could not take the copy or the file that names it, `harness_credentials_differ` where the join does not show the API keys or the AWS profile of the selection, and `harness_inputs_differ` where the running generation records another production inputs lock. A fresh start whose store cannot take the copy goes on without the harness and carries the first of the three. Static AWS keys are not in the selection, so the launcher cannot tell that a session lacks those of the host. A join that names another digest for a selected harness is admitted without it as well: the launcher copies nothing, and the running host serves that harness from the closure that its selection names until a fresh start selects the other one. A harness descriptor whose `source_roots` is empty names the digest alone, for an install that does not hold the pinned files. A fresh start then selects the copy of that digest that the launcher's store has, else the copy of the newest other digest that the release qualifies for the harness, and with none of these goes on as if no descriptor had been supplied. A join that may add the harness takes a copy by the same rule. The launcher measures and hashes each file of a copy again before it selects one. Every other join and a restart drop such a descriptor ahead of any copy, so the selection of a running host stays as it is, also where it lacks that harness. The copy of an install in which one file is not the pinned one, or cannot be read, fails. A fresh start, and a join that may add the harness, then selects the copy of the newest other digest that the store has, by the same rule, and none where the store and not the install is at fault. The store keeps the copies that the release qualifies through every start. A join whose credentials or `aws_source` are not the selection's is admitted, and the selection keeps its own; a restart that would change them is refused, though not one with other static AWS keys, which the selection does not hold and which the new host then has. A join does not read the closures that the selection names: the running host verifies a closure before each launch, so a damaged one fails that host's model calls with `closure_incomplete` and not the join. A restart does read those that the start of the host selected, and is refused with `harness_unavailable` while one is damaged; `stop` and a start that supplies the harness copy the closure again.

Such an owner's routes carry its own claims (section 7.2), and the host compares them at each model call, for the provider that the call names. Where the claims of that provider are not the host's, the call is refused as `credential_unavailable` with `credential_snapshot_mismatch`; where the host has no credential for it, with the reason for that, such as `credential_missing`; where the claims are the host's and Section 7.2 allows no call by the route's entry of `identity.provider_addresses`, with `provider_address_mismatch`, which says nothing against the credential; this check refuses no call of any other provider. The host asks first whether it has a credential, then for the claim, then for the entry. It asks this of a new run alone: a `session.send` that is the resend of one that made a run, `session.subscribe`, `run.status`, `run.cancel` and `session.delete` are answered without it. The context module binds a route with what the host found when it compared: where a provider that the module's configuration asks reads `differs` in `credential_differences` or has a member in `address_differences`, no text of the route's session goes into the capture queue, the source descriptors, the named files or the failed commands, `memory.capture`, `memory.capture.next` and `memory.review.classify.next` answer `disabled`, and the route's memory and passes are those of any other. The providers asked are those of the summarizer chain, and of the memory reviewer's and the statement reading's models where these are on. Those of the reviewer's models are among them wherever the user's own file has the review on, also where a project's file turns it off. While the summarizer chain names no model, `differs` in either member has this same effect for any of the four providers, asked or not, since the text would wait for a model that the user names later, of a provider that nobody knows yet; `absent_on_route` of `address_differences` has it then only for a provider that is asked. `absent_on_route` and `absent_on_host` of `credential_differences` change nothing there, but for one thing: a claim does not outlive the host, so where the provider of a model of the summarizer chain, or of the statement reading's where that is on, reads `absent_on_host`, `memory.capture.next` gives the route, of the sources that waited when the store was opened, those of its own session alone. The others answer `pending` there until their own session asks or they expire.

## 14. Conformance scenario matrix

Every scenario has one required outcome. These are review vectors; executable fixtures belong to downstream tasks.

| ID | Scenario | Expected result |
| --- | --- | --- |
| AE1 | Fresh authenticated call | Valid connection file, three-message auth, fixed payload-pool attachment, tagged route response, and matching terminal succeed |
| AE2 | Malformed envelope or setup | Invalid frame type, flags, channel, epoch, oversize, truncation, invalid descriptor, identity mismatch, or attachment failure closes the generation; no application dispatch or alternate transport |
| AE3 | Caller-supplied identity | Key holder may select identity; fields scope handler state and add no authority |
| AE4 | Temporarily unavailable module | Each `unknown_module` terminates one correlation; policy retry uses a new correlation and never sends body early |
| AE5 | Unknown routed channel | Host dispatch count stays zero; client may reopen and retry body exactly once on fresh route |
| AE6 | Deadline after possible send | Result is `outcome_unknown`; generic policy does not replay |
| AE7 | Host restart | Fresh credentials and generation; old state invalid; reconnect rereads/re-authenticates |
| AE8 | Close races route open | Close wins; late route not cached; best-effort Goodbye or connection close |
| AE9 | Degraded storage health | Internal health reports degraded; clients continue Ping/Pong, not JSON health |
| AE10 | Wake-plane catalog probe | Truthful catalog lacks `wake.create`; standalone evaluation remains enabled |
| AE11 | Concurrent client routes | Distinct host-global channels; reuse only after cleanup at higher epoch |
| AE12 | Transport-ready while storage opens | Auth/catalog/bind work; an admitted call that needs the unopened store returns terminal `store_unavailable` unless its operation specifies another answer (`host.projects`: Section 8.1) |
| AE13 | Host shutdown | Stop admission, fenced unlink, bounded drain/cancel, route-gone once, drop handler, unlock |
| V1 | Valid JSON file padded with whitespace to exactly 65,536 bytes | Pass size/JSON validation and attempt setup-socket connection |
| V2 | File 65,537 bytes | Reject before JSON parsing or key logging |
| V3 | Connection file mode `0644`, outside a door | Reject as insecure; do not connect |
| V4 | Empty or relative setup-socket path | Reject before connect |
| V5 | Symlinked connection file or unsafe ancestor | Reject before opening the setup socket; do not follow the link |
| V6 | Link target swapped during read | Fail closed; do not combine snapshots |
| V7 | Old cleanup after new publish | Daemon-ID mismatch prevents unlink |
| V8 | Valid auth JSON padded with whitespace to exactly 4,096 bytes | Pass size/JSON validation and advance to next handshake stage |
| V9 | Auth message 4,097 bytes | Reject before allocation; close within same absolute deadline |
| V10 | Bad server proof or daemon ID | Client emits no ClientAuth; closes |
| V11 | Pre-auth slots exhausted | Excess accept closes immediately; existing slots remain deadline-bounded |
| V12 | Frame body exactly 64 MiB | Framing accepts and reads under finite deadline; application may terminally reject |
| V13 | Frame body 64 MiB + 1 | Close generation before body allocation |
| V14 | Partial header/body EOF | Close as corruption; pending write outcomes use byte evidence |
| V15 | Invalid priority/admission/reserved bits | Close generation |
| V16 | Control body/identity exceeds profile cap | Terminal `invalid_control_request`; no bind/filesystem work |
| V17 | Role-invalid Hello from consumer | Close generation; never switch connection role |
| V18 | Two connections both use correlation 1 plus interleaved requests | Full generation/channel/epoch identity isolates every terminal and dispatch |
| V19 | Duplicate/late terminal | First terminal remains final; later frame dropped and rate-limited |
| V20 | Route close then reuse | route-gone completes once before higher-epoch reuse |
| V21 | Channel epoch reaches `u32::MAX` | Clean route, retire channel permanently |
| V22 | Correlation reaches `u64::MAX` | Use once, then retire/reconnect generation before another request |
| V23 | Unauthenticated slow reader | Absolute deadline closes and releases handshake slot |
| V24 | Sensitive diagnostics | Key/proof/body/identity secrets redacted; bounded counters remain observable |
| V25 | Managed Rust unary Error | Matching Error becomes typed terminal `CallError`; no hidden replay |
| V26 | Managed Rust stream disconnect | No complete stream terminal; outcome classification and fenced replay remain caller-owned |
| V27 | Two roots for same session | Separate routes and bindings; no session-only aliasing |
| V28 | Aggregate resource pressure | Reject new admission/work finitely; one admitted valid max frame remains interoperable |
| V29 | Retryable then non-retryable route errors | Allowlisted error may create one fresh correlation; `invalid_control_request` creates none |
| V30 | Possible-send timeout | One body send and at most one handler dispatch; result `outcome_unknown`, never replay |
| V31 | Reused channel receives old-epoch Request | Terminal `unknown_channel`; new binding sees zero dispatch |
| V32 | Reused channel receives old-epoch Cancel/Goodbye | Idempotent no-op; new binding and pending work remain live |
| V33 | Cancel wins race | Cancellation is requested; one `cancelled` terminal wins; no later frame settles that correlation |
| V34 | Completion wins Cancel race | Original terminal remains sole terminal; late Cancel is no-op |
| V35 | Host Ping | Client Pong exactly echoes flags, channel 0, epoch 0, correlation |
| V36 | Handler rejects bind | Error follows bind; route-gone occurs once; channel not reused before callback completes |
| V37 | Proven zero-byte write | Result `not_sent`; policy may issue fresh RPC with new correlation |
| V38 | Normal stream | Ordered zero-or-more StreamData then one StreamEnd/Error; duplicate terminal ignored |
| V39 | Bad client proof | Host closes, releases handshake slot, and reads no envelope |
| V40 | Catalog filters | Unfiltered request returns `context`, `local_embeddings`, `model_execution` in order; an exact filter returns that entry; unknown filter returns empty list |
| V41 | Unsupported control op | One `unsupported_operation` terminal; connection remains usable; no handler callback |
| V42 | Host sends structurally valid `Request` | Client closes generation without dispatching or responding |
| V43 | Host `Ping` correlation numerically equals a pending consumer correlation | `Pong` settles only the Ping; consumer terminals settle only the consumer request; no cross-settlement |
| V44 | Consumer `Request` reuses a pending, terminal, or lower-than-watermark correlation, on any route | Host closes the generation before dispatch; handler dispatch count for the duplicate stays zero |
| V45 | Authenticated `host.shutdown` | One correlated success response is fully written before Goodbye/EOF and before admission cancels; shutdown then follows Section 12 |
| V46 | Shutdown attempt fails before acknowledgement | Latch reopens; a later authenticated requester commits; cancellation fires at most once |
| V47 | `host.shutdown` under any role label, or without authentication | Every connection that proved a key may stop the host, and the operator's alone where there is none (Section 2); an unauthenticated socket can never reach the operation |
| V48 | Reserved-class saturation | Every reserved pending/task permit held through blocked settlement rejects the next reserved-class request `server_busy` while a general request still dispatches and settles; saturating the general class never consumes a reserved permit |
| V49 | Declarations exceed configured limits | A reservation that leaves zero general pending slots, zero general task slots, or less than one maximum ingress body fails startup before publication |
| V50 | Child shutdown failure | A ModelExecution shutdown panic or returned error still drains LocalEmbeddings and Eidnara; the incarnation reports one deterministic redacted non-graceful failure |
| V51 | Connection file missing `setup_socket`, `key`, `daemon_id`, `pid`, or `daemon_ver` | Client rejects before setup-socket dial |
| V52 | Setup socket receives an application envelope | Host retires setup; zero application dispatch |
| V53 | Descriptor count, identity, token, or pool geometry is invalid | Client retires setup before mapping or application traffic |
| V54 | Native addon, attachment, or pool operation fails | Connection fails terminally; no alternate transport or frame replay |
| V55 | Authenticated `host.status` after ring activation | One route-free response reports separate closed component states and shared-memory diagnostics; no routed application body is sent, handler detail is omitted, and starting storage refreshes until ready or unavailable |
| V56 | Every connection is taken and one more client proves the key | Host sends `{"type":"full"}` without a descriptor and closes; the connections in use go on |
| V57 | Authenticated `host.projects` | One route-free response with a body of at most 65,536 bytes, with at most 256 projects and the count of the rest, or `unavailable` where a store is not open, or the read failed or did not end within one second; no store is written, no route opens, and no text of a memory is carried |

### 14.1 Fixture oracle

Fixtures MUST use committed literal bytes and an independent decoder/oracle; importing production proof, header, or frame helpers to generate expected values proves only self-consistency. V1-V57 define deterministic cases. A green suite establishes only that checked implementations, vectors, schedules, platforms, and bounds passed.

## 15. Consumer traceability

| Consumer | Required contract | Verification owner |
| --- | --- | --- |
| `HostModuleTransport` | strict discovery, mandatory ring attachment, generation and epoch route cache, opaque bodies but for a `project_root` in the caller's spelling of the root, sent as the root the route was opened with unless that root holds U+FFFD, close races, outcome-safe retry | direct host-client tests |
| LocalEmbeddings and wake-plane callers | managed calls, typed send outcomes, truthful catalog, and absent `wake.create` fail-open behavior | direct TypeScript caller tests |
| `HistorySummarizerProducer` | `host_runtime::Client`, mandatory ring attachment, full route handles, streaming, Ping/Pong, same-incarnation exact-byte replay fence, and both-route cleanup | module history_summarizer and managed-client tests |
| session resolver | local typed `session_unresolved` absence with zero resolver route attempts when no session is proven | module resolver tests |
| `Handler` | direct `PrimaryComponent`, initialize once, bind before response, full-handle route-gone, health from memory alone, and tracked shutdown | module adapter tests |
| direct-host fixtures | owner-only bounded Unix controls and host-owned clients; no provider process or sibling workspace | focused fixture tests |

## 16. Direct-boundary traceability

| Contract | Normative sections | Scenarios |
| --- | --- | --- |
| one host-owned wire and client authority | 1-3, 15, 17-18 | AE1-AE13 |
| strict connection-file shape and secure snapshot | 4 | V1-V7, V51 |
| authentication and secret handling | 5 | V8-V11, V23-V24, V39 |
| framing, control, and canonical literals | 6-7 | V12-V17, V40-V42 |
| mandatory payload-pool attachment and fail-closed setup | 7.7 | AE1-AE2, V52-V54 |
| full route handles, correlation, and terminal ownership | 8-10 | V18-V22, V27-V38, V43-V44 |
| managed-client deadlines, control reserve, cancellation, and liveness | 9-11 | AE4-AE9, V23, V29-V30, V33-V37 |
| restart and shutdown cleanup | 12-13 | AE7, AE13, V45-V50 |

## 17. Scope boundaries

This direct boundary owns secure connection-file primitives, the wire and authentication, mandatory payload-pool attachment, host-owned Rust and TypeScript API names, static composition, route epochs, managed-client behavior, and focused direct-host fixture proof.

The product daemon crate owns the production host executable and launcher, production connection-file orchestration during startup and teardown, user-facing configuration and doctor behavior, packaging, and distribution. This contract does not claim those lifecycle flows are delivered here.

The ModelExecution application protocol remains normative in its owning component. The context application protocol's literals and outcome vocabulary are normative in Section 7.8, and the `kernel.chain` literal, body, and answer shapes are normative in Section 7.12; the `kernel.read` request members `matching`, `decisions_of`, `max_rows`, `top` and `room`, its answer members `next`, `ranked` and `ranked_at_most`, what fails a matching page, and the payload members `author` and `applies_to` of every page are normative in Section 7.13; the `erase_decision` operation is normative in Section 7.16 and the `erase_project` operation in Section 7.17; the `kernel.project.show` literal, body, and answer shapes are normative in Section 7.19; the `archive_project` operation and the member `archive` are normative in Section 7.20; the `refer_reference` and `retire_reference` operations and the member `reference` are normative in Section 7.22; the `kernel.project.export` literal, body, and answer shapes are normative in Section 7.23; the daemon's ranking route (`retrieval.query`) is handler business semantics. Flow credit, dynamic module supervision, remote transport, new plugin/tool APIs, storage semantics, and other handler business semantics remain outside this wire contract except where this document expressly specifies them, including what Section 7.12 states of the artifact judgment of `kernel.egress.decide` and `kernel.eligibility.batch` and what Sections 7.16, 7.17, 7.19, 7.20, 7.22, 7.23 and 7.24 state.

## 18. Provenance ledger

`host-runtime` source and conformance tests are current authority. Historical package sources established the numeric values, authentication proof order, and control JSON shapes; they enable no compatibility path.

Any disagreement with old published or private behavior is migration history, not permission to add a compatibility branch.

