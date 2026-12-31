OUTSIDE use: the store is a fourth identity that no answer names, so a host with the same workspace, principal and session is told `content` or `changed` for another store's record

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h454 (use, usability; statement O2.1). Build: `eidnara-host` made with `cargo build --release -p daemon --bin eidnara-host --locked` from the default branch at `0c8b9e4804b92669dc511758c4ad47831fb3e77d` (program file sha256 `a67ec4d5a74f34aca0e780ccb21b3632fc870f4839703812b2eec2f6ea1991fd`), started with a payload directory of its own under a data root of its own (`$S/k`, with `XDG_CONFIG_HOME` and `HOME` of its own); host x86_64. The client is the repository's own example `resumed_task` (`cargo build --locked -p portable-conformance --example resumed_task`), which saves a record's source, key and revision and reads the saved pair when the task goes on. The records were written by the README's seeding statement with `"directory":"$S/p/alpha","existing_project":true` (a Git checkout); no Pi or OpenCode session wrote them. The whole run stands in `~/research/outside/walk.log`, cases B0 to B5 and K1.

**What the documents say.** `docs/portable-contract.md`, "Keys and revisions": "a key and revision pair outlives a restart of the host, the gateway and the daemon within one store. Within one store, a key and a revision of one source name one content, source kind and lineage" and "A store restored from a backup is outside version 1." The section on a write sent again says "For as long as the store stands" and "In a store that never held a write under that identity, the write is a first write"; Capture says "in the same store and under the same workspace, principal and host session". So every promise that a host's stable workspace, principal and session buy holds for one store. The README gives two acts of a person that change the store under a host and keep the data root's path: "To be rid of a build and its memories, run `host stop`, see `host status` read `stopped`, and only then remove the directory ...; the block under another directory's name starts on an empty root", and the way back, "move its `context` away, put a copy of yours in its place, and start".

**What I saw.** Nothing that a host can read names the store. Bind's answer holds `scope` with the workspace and the principal as sent. The gateway's line of a bound Bind holds `data_root`, a path. `eidnara-host status` holds `data_root`, a path. The store does have an identity of its own (`memory_reviewer_store_identity` in `eidnara/context/store.db`: `ccc30673d781206cf9dae2b17c92612a` before case B4, `f7656b75d1943099f8982d4aca9a459a` behind it), and no documented command prints it.

Case B3, the README's way back, the same build before and behind. Commands, with `host` the build's `eidnara-host` under `XDG_DATA_HOME=$S/k`:

```
host gateway --seed '{"workspace":"alpha","directory":"$S/p/alpha","existing_project":true,"write":{"put":{"name":"probe","memory":{"category":"RULE","summary":"the quay crane lifts forty tonnes","rationale":"","source_kind":"user","lineage":"eidnara_memory"}}}}'
  {"object_id":"mem_d686d9561b79347606080f9fc89b1a84","revision":1}
host stop; cp -a $S/k/eidnara/context $S/k-context-copy; host start
host gateway --seed '{"workspace":"alpha","directory":"$S/p/alpha","existing_project":true,"write":{"correct":{"predecessor":{"object_id":"mem_d686d9561b79347606080f9fc89b1a84","revision":1},"memory":{... "summary":"the quay crane lifts ninety tonnes" ...}}}}'
  {"object_id":"mem_1a452d64dd5b3ea567dc54c1363f2e75","revision":2}
resumed_task $S/tk.state $S/p/alpha "quay crane" $S/tip/build/payload/bin/eidnara-host gateway
  resumed_task: half way; the state is in `$S/tk.state`
cat $S/tk.state
  {"key":"mem_d686d9561b79347606080f9fc89b1a84","query":"quay crane","revision":2,"source":"memory"}
host stop; mv $S/k/eidnara/context $S/k-context-later; cp -a $S/k-context-copy $S/k/eidnara/context; host start
resumed_task $S/tk.state $S/p/alpha "quay crane" $S/tip/build/payload/bin/eidnara-host gateway
  resumed_task: the record changed; reading its current revision
  {"content":{"category":"RULE","rationale":"","summary":"the quay crane lifts forty tonnes"},"key":"mem_d686d9561b79347606080f9fc89b1a84","label":"inferred","revision":1,"source":"memory","told":"changed"}
```

The task had used "ninety tonnes" at revision 2. With the same workspace, principal, session, directory and data root path it is told `changed` and handed "forty tonnes", the text that the correction replaced, as the record's current revision. By hand under the same Bind: Read of `(mem_d686…, 2)` answers `{"outcome":"changed","key":"mem_d686…","revision":1}`, Read of `(mem_d686…, 1)` answers `content` "the quay crane lifts forty tonnes", Find "crane" names `mem_d686…` at revision 1.

Case B4, a root removed and started anew at the same path. The first half of a second task saved `{"key":"mem_d686d9561b79347606080f9fc89b1a84","query":"quay crane","revision":1,"source":"memory"}` while the store held "the quay crane lifts forty tonnes". Then `host stop`, `host status` (`"state":"stopped"`), `rm -rf $S/k`, `mkdir -m 700 $S/k`, `host start --payload-dir … --payload-manifest-digest …`, and the same seeding `put` under the name `probe` with the summary "the quay crane lifts sixty tonnes", which printed the same pair, `{"object_id":"mem_d686d9561b79347606080f9fc89b1a84","revision":1}`. The second half:

```
resumed_task $S/tk2.state $S/p/alpha "quay crane" $S/tip/build/payload/bin/eidnara-host gateway
  {"content":{"category":"RULE","rationale":"","summary":"the quay crane lifts sixty tonnes"},"key":"mem_d686d9561b79347606080f9fc89b1a84","label":"inferred","revision":1,"source":"memory","told":"content"}
```

One pair, two contents, and the answer is `content`, the word for "the record is as you used it". Case K1 shows why the pair is equal: a seeding `put` of the name `probe` into the workspace `ws-k` printed `{"object_id":"mem_af0e391632a544f25aa4b8cd581dd88a","revision":1}` under two data roots with two summaries ("forty tonnes" under `$S/d`, "ninety tonnes" under `$S/r2`): the key follows the workspace's identity and the name, not the text and not the store.

Counts: 2 of 2 cases in which the store under the path was another one gave the host an answer that reads as an ordinary one (1 `changed` to an earlier text, 1 `content` with another text). Case B5 holds the comparison of what a host can read: I replaced the root at `$S/k` once more and took, before and behind, Bind's answer (the handle aside), the gateway's line of the bound Bind (the two times aside) and the whole of `eidnara-host status` (keys sorted). `cmp` reads all three equal; the store's own id differs (`f7656b75d1943099f8982d4aca9a459a` before, `64fdecf26bd1990a5cf74a17744bbdc7` behind). The bound line both times: `{"event":"answered","request_id":"b-1","outcome":"bound","duration_us":N,"wait_us":N,"data_root":"$S/k"}`.

**What this means for O2.1.** For: the three ids did select the same project under the same identity each time. Against: "stable workspace, principal and session" does not suffice for a host that keeps anything across starts (a saved pair, a `write_id` it may send again, parts it handed in): which store it speaks to is a fourth part of the identity, the documents make every promise depend on it, and a host cannot learn it. The contract's sentence "A store restored from a backup is outside version 1" tells a host what is not promised and leaves it no means to notice that it is in that case; the README's two paragraphs (the way back, being rid of a build's memories) list what a person sees again and do not say that a host's saved keys can now name an earlier or another text.

**The same with a record that a Pi session wrote (case PI10, added 16:40 UTC).** A real Pi process with the built extension, joined to the daemon by `host.connection_file` (user tier `"principal":"alice"`, scripted model, as `OUTSIDE-use-projects-here-yet-unreached` describes it), created a memory for the project `$S2/proj/pia` ("The pia lighthouse lamp is swapped in june.", `mem_89bea301…`). I made the README's copy (`stop`, `cp -a context`, `start`). Pi then revised it (`{"action":"revise", … "content":"The pia lighthouse lamp is swapped in september.", "forProject":true}` answered `"outcome":"applied","commitSeq":15 … "objectId":"mem_ce8b5f7a…"`), the host's Find named `mem_89bea301…` at revision 2, and `resumed_task --principal alice` saved `{"key":"mem_89bea3014b9501e74708ce06e9ecc4b1","query":"lamp swapped","revision":2,"source":"memory"}`. Behind the way back (`stop`, `context` moved away, the copy put in its place, `start`):

```
resumed_task: the record changed; reading its current revision
{"content":{"category":"PROJECT_RULES","rationale":"","summary":"The pia lighthouse lamp is swapped in june."},"key":"mem_89bea3014b9501e74708ce06e9ecc4b1","label":"inferred","revision":1,"source":"memory","told":"changed"}
Pi, eidnara_memory get of both ids -> … "content":"The pia lighthouse lamp is swapped in june." … "missingObjectIds":["mem_ce8b5f7ab5c1a3205a10c4557397d554"]
```

So the first case does not rest on the seeding mode: 3 of 3 cases now (B3, B4, PI10).

**Limits.** Each case needs the same key to stand in both stores. In B3 and PI10 that is given by the copy. In B4 it rests on the seeding mode's rule that a `name` gives the key, and the seeding mode "is test support and is to be removed"; whether a `write` of the open branch `eid/eid-1/2079-gateway-serves-write` gives equal keys for equal `write_id`s in two stores I did not read or run. One run each, one host, one build of the tip for B3 to B5 and a second build of the same commit for PI10.

**Where it stands.** `crates/portable-gateway/src/serve.rs:173-174` puts `data_root` on the bound line and nothing else of the store; Bind's `scope` (`docs/portable-contract.md`, "Bind's answer") holds `workspace` and `principal`; `crates/memory-store/src/memory_reviewer_jobs.rs:1465-1497` keeps the store's `database_incarnation_id`.

**What I would change.** For a store that was made anew (B4, B5) the smallest change is that the gateway's line of a bound Bind names the store beside `data_root` (its incarnation id), and that the README's two paragraphs say that a host drops its saved keys behind each of the two acts; a host then keeps the id beside what it saves and treats another id as another store. That id would be a new member on the internal wire between gateway and daemon, which lands with its document; the log line needs no change of the contract, and whether Bind's answer itself should carry it is the contract's question. For a store that was put back (B3, PI10) the id is the same, since the copy holds it, and a position in the store does not tell it either: the Kernel's commit sequence, which a gateway is given with each page of a Find (`known_as_of`, `crates/portable-gateway/src/find.rs:165`) and which Pi's tool prints as `knownAsOf`, stood at 15 at the revise, at 14 in the first Pi session behind the way back and at 15 again in the second (PI10d, PI10g, PI10h), so a host that compares positions sees an equal one over another history. A sign for that case has to come from the daemon noticing the step back itself, by a mark it keeps outside the directory that the README has a person copy; that is a design question for a ticket and I have no small change for it. The example `resumed_task` could show the check for the first kind, since its own text already says "Both starts of one task have to name the same store ... The task does not check that".
