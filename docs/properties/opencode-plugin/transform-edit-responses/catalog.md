# Transform Edit Responses: client execution (U3)

> Dated note, 2026-10-12, #989 (spec #988 amendment A1): the host wire has one
> unversioned contract, so every clause here that names a protocol version,
> numbered revision, version-skew refusal, or retired-field refusal is
> invalidated. At the #989 head, routed envelope, context, memory-capture,
> note-evaluation, discovery, and transform bodies carry no `v`; transform
> ignores a field named `v` and the former carriers, strict bodies refuse them
> as unknown fields, `transform_revision_unsupported` and
> `transform_tail_delta_retired` no longer exist, `transform/revision_3.rs` is
> `transform/window_admission.rs`, `transform/revision_goldens.rs` is
> `transform/recorded_goldens.rs`, and the golden fixture `transform-revision-2-goldens.json` is now
> `transform-recorded-goldens.json`; `serve_native` remains until #993. Line
> anchors into files #989 changed are as of their earlier recorded head.

> Dispositions for [#829](https://github.com/ahrav/eidnara/issues/829), which
> retires the delta channel. Every transform request now carries `messages`
> and `native_messages` for the whole captured array; `tail_delta`,
> `full_array_fingerprint`, the `need_full_sync` status and its retry,
> `forceFullWire`, `wireInvalidations`, and the wire fingerprints are deleted,
> and `message.removed` resets only the ordinal memo. `wireCaches` and the
> applied-output budget merge into one retained-output record per session
> (`RetainedOutputs`, `rust-mode-transform.ts:201`) under the 64-session and
> 64 MiB (`:150`, `:152`) limits. Publication shrinks first (`publishInPlace`,
> `transform-capture.ts:755`), and the all-slot preflight
> (`hostArrayReplacementRejection`) and `replaceHostArrayContents` are deleted.
> TE30 is invalidated as a delta and fingerprint contract. TE20 is invalidated
> as an all-or-none failure contract; in-place identity and prepublication
> validation are preserved. TE26 and TE27 are preserved; their `need_full_sync`
> witnesses are invalidated. TE23 to TE25 inventories drop the delta
> allocations. Line references in the records below stay bound to the #533
> revision unless a record names the #829 tree.
>
> Owner decisions recorded for #829. Whole-array sends charge the wire
> projection for the whole history, so a session above about 16 MiB of wire
> declines on capture bytes and serves the last applied output until
> revision 3 sends windows; this is accepted as interim because M1 lands as
> one coordinated release. The per-slot descriptor check covers output slots
> `[0, S)` as the ticket's Scope says; "no per-slot preflight" in its Outcome
> means no all-slot preflight. A daemon that receives `tail_delta` from a
> pre-#829 plugin answers the terminal error `transform_tail_delta_retired`
> instead of treating the suffix as the whole history; its tail-delta passes
> are refused until its wire state is invalidated, so M1 requires the daemon
> and plugin to be upgraded and restarted together (#824 C11: they ship from
> one commit). The multi-frame e2e
> scenario stays quarantined: its 160k-token tail exceeds the memory store's
> 512 KiB `MAX_DURABLE_TEXT_BYTES`, so the pass fails with `InputLimit`,
> unrelated to the delta channel.

> Dispositions for [#832](https://github.com/ahrav/eidnara/issues/832), which
> sends transform revision 3 windows. The plugin locates the window with one
> backward id scan (`scanMessageIds`, `transform-capture.ts:101`), discovers an
> unknown boundary through `transform.boundary` (`discover`,
> `rust-mode-transform.ts:1176`), copies `host[boundaryIndex..length)` through
> own descriptors (`copyWindow`, `transform-capture.ts:148`) before the walk,
> sends `v: 3` with `boundary` and no ordinal, and publishes shrink-first with
> the window as the captured slots (`publishInPlace`, `:840`). The ordinal
> memo, its primers and annotators, the stored-message count, the continuation
> shift, and the `message.removed` invalidation are deleted. TE17 is preserved
> and scoped to the window; TE18 is invalidated; TE19 is extended by the id
> scan; TE21 and TE22 are preserved. WP-E11 in #824 is the WP-P11 baseline: a
> failed pass publishes no failed candidate, and the first #832 change served
> the input unchanged. The second #832 change adds WP-P11: a real failure, or
> a decline in `LAST_APPLIED_DECLINES` (capture bytes, `session_busy`, or an
> unrecognized status, which main serves from the last applied output), of a
> pass declared at the retained basis anchor serves exactly the applied output
> followed by the window after the acknowledged prefix, and only when the
> prefix digest and terminal tape match, the applied values are live, the
> owner, root, and window recheck hold, the slots can be charged, and, under a
> trusted context limit, the fallback passes the same invocation gate as a
> published candidate (`serveLastApplied`, `rust-mode-transform.ts:1101`; the
> source is recorded only for a prefix verified at an equal anchor, `:1406`,
> and never from a record a `boundary_unknown` disowned, `:1661`, until a
> publication retains a new record, so neither the rerun nor a later call
> fails open against a basis the daemon may have dropped); it promotes no
> basis and never rebases tapes. Each pass reads its retained
> record with `RetainedOutputs.get`, so a session that keeps failing open
> counts as used for eviction; the fail-open identity recheck uses `peek`.
> WP-P14: tool availability comes from the session database's earliest user
> row (`:1429`), never the window's first user. The todowrite permission
> verdict reads its agent from the window's newest user message, or, for a
> window past that message, from the newest assistant's `agent` or `mode`
> (`activeAgentFromMessages`, `:103`); a window that names no agent sends
> `todo_tool_present: false`. Witnesses named in these notes
> are in `rust-mode-window.test.ts` unless another file is named: "appends
> exactly the unacknowledged window suffix and promotes no basis", "serves raw
> against a mismatched basis anchor or a changed terminal message", "serves
> raw when a rerun fails|declines session_busy after rediscovering the basis
> the daemon disowned" (a later failing call also serves raw), "serves raw
> when the last applied output plus the appended suffix exceeds|serves the
> last applied output when it and the appended suffix fit the context limit",
> "appends the unacknowledged window suffix on a
> session_busy|status_added_later decline", "takes the verdict from the
> earliest user row in both signal directions", "keeps the agent's todowrite
> deny for a window that starts after the newest user message", and "freezes
> fail-open without a database and stays fail-closed for an unpersisted
> session";
> `rust-mode-transform.test.ts` "serves the last applied output plus the
> appended messages on a session_busy|status_added_later decline" and "keeps a
> session that serves its last applied output ahead of idle sessions in the
> eviction order".

This directory is a client implementation supplement for
[#533](https://github.com/ahrav/eidnara/issues/533), not the reusable 30-record
companion named by the parent specification
[#525](https://github.com/ahrav/eidnara/issues/525). That companion is unavailable
here. These 11 records retain the parent's index slugs but do not replace its
predicates, evidence, or evaluation. The missing records are not recreated here.

Revision-bound run. These records describe the #533 change on
`fix/client-transform-owner` at `d5a525e8` (after merging `origin/main` at
`5def3c71`), executed on 2026-09-13 from `packages/opencode-plugin` with Node 24.18.0 first
on PATH: `bun test src/hooks/context/ src/plugin/messages-transform.test.ts
src/shared/host-client/client.test.ts` reports 1122 pass, 0 fail, 34 files
(Bun 1.3.14). Every `Existing check` below names the individual `it(` title,
its file and line in that tree, and the marker assertion that proves the
enabling state was reached before the check fired. Source references carry
line numbers from the same tree. `Guarantee` and `Check` state the obligation;
`Exercised: yes` means named tests construct the required faults and assert
the check in that run. Test adequacy is not independently reviewed here; that
verdict belongs to `/testing:invariant-test-review`.

The source guard scans the built-in prototypes for accessors, rejects boxed
primitives, records a null prototype on the tape, and reads descriptors with
`Object.hasOwn`; a polluted prototype logs at warn. The owner rechecks the
captured source after each ordinal prime, before the wire is built, before a
series restart, before a full-sync retry rebuilds or re-serializes its body,
and at publication; the directory await, the permission await, and each
transport page are ownership fences (`assertCurrentPass()`). The daemon's candidate is not inspected before
`assertNativeBoundary`; kept-prefix validation belongs to #538 (TE21).
`hostArrayReplacementRejection` has no candidate-length cap; the slot charge in
`buildNativeCandidate` bounds the candidate. `state.forceFullWire` is set
before the first daemon send, so a dispatched pass that declines afterwards
sends the full history next time.
`client.ts` is unchanged from `origin/main`.

TE21 remains partial: kept-prefix reuse preserves identity and a delta whose
fingerprint or range does not match the acknowledged output is rejected, but
validation of a kept entry's live values before advertisement or reuse is
[#538](https://github.com/ahrav/eidnara/issues/538) work (its TE21). TE25 is
outside these records: the 64-session `wireCaches` count cap and the 64 MiB
capture budget are not the separate 64 MiB optional-output byte budget with
byte-triggered LRU eviction. TE30 remains partial: no delta-versus-full
control comparison exists; that comparison is assigned to #538.

The recipe wire switch that follows these records replaces the native
candidate builder and its suffix-delta handling with recipe application,
adds the optional-output budget, and renames several witnesses named below.
[`recipe-wire-switch.md`](recipe-wire-switch.md) records that change against
its own tree and names the replacement witnesses for TE20, TE21, TE22, TE25,
and TE30; the references in this file and in `evidence/` stay bound to the
revision named above.

## Scope

- Source guard: referenceable JSON domain over the host message array,
  including a scan of `Array`, `Object`, `String`, `Number`, and `Boolean`
  prototypes for accessors.
- Capture: membership and recursive content snapshots, with rechecks after
  each ordinal prime, before the wire is built, before a series restart,
  before a full-sync retry rebuilds or re-serializes its body, and at
  publication; ownership fences at the directory await, the permission await,
  and each transport page.
- Admission: one lease per session, 64 passes per process, and a 64 MiB
  aggregate pending charge reserved before the first await, not a
  whole-process RSS bound.
- Ordinals: pass-local staging, promoted only on accepted publication.
- Publication: candidate slot charge, boundary assertion, current ownership,
  source recheck, container check, in-place replacement, state promotion, and
  lease release precede delivery awaits.
- Reachability: each evidence file traces its record through the Rust-mode
  hook and the configuration consent gate. Rust activation is explicit; a
  direct test call does not establish default-production reachability.

## Index

| Record | Type | Exercised | Check or gap |
| --- | --- | --- | --- |
| TE17 `captured-input-stays-coherent` | safety | yes (window, #832) | Rechecks at wire build, series restart, and publish compare the root, captured length, fixed boundary index, window slots, and tapes; ownership fences at directory, discovery, permission, and each page |
| TE18 `ordinal-memo-promotion-is-owned` | safety | invalidated (#832) | The plugin ordinal memo is removed; the daemon derives ordinals |
| TE19 `referenceable-json-rejects-hooks-before-reading` | safety | yes | Zero trap and getter counts at the guard, the built-in prototype scan, the hook, the wrapper, the rechecks, and the id scan (#832) |
| TE20 `publication-is-current-and-atomic` | safety | invalidated (#829) | All-or-none failure replaced by shrink-first (WP-P09); in-place identity and prepublication validation preserved |
| TE21 `previous-base-is-applied-and-live` | safety | partial | Kept-prefix identity and fingerprint match; kept-prefix value validation awaits #538 |
| TE22 `delivery-disposition-follows-publication` | safety | yes | Per-identity ACK and NACK tuples, including every delivery of a series refused at publication; ACK failure leaves published output |
| TE23 `owner-admission-covers-live-captures` | safety | yes | Exact held charge, 1,000-message fixture, model-based lease sequences, release before ACK |
| TE24 `capture-charge-outlives-cancellation` | safety | yes | Charge and slot held after abort until the owner settles; release exactly once |
| TE26 `uncertain-send-never-replays-blindly` | safety | yes | One `transform` call after a thrown first send; bounded restart controls |
| TE27 `bounded-recovery-after-pressure-clears` | liveness | yes | Settlement observed at zero counters, then one `run` dispatches |
| TE30 `inbound-baseline-independent-of-output-base` | safety | invalidated (#829) | No delta baseline remains; input versus applied-output provenance stays separate in the retained-output record |

## Records

### captured-input-stays-coherent

Type: safety
Reachability: explicit-config-only
Status: active
Exercised: yes - Paused directory resolution, ordinal scan yield, single and paged transport, the need_full_sync retry, a mid-series reconnect, the window between two pages, and the pre-apply microtask are each held while the host edits, replaces, appends, rebinds, or installs an accessor, `toJSON`, or proxy on captured input; the tests assert no publication, a NACK for every reported delivery, and a forced full send on the pass after a source-declined dispatch.
Guarantee: CK projection, native fingerprints, page bodies, and the published candidate all derive from one synchronously validated capture; any membership or content change observed at a recheck declines the pass before publication.
Check: `always` - The directory await (`rust-mode-transform.ts:1271`) and any discovery walk (`:1284`) precede the capture; the window is then copied synchronously (`copyWindow`, `:1293`) and every later source-dependent read uses `captured.members` (`:1344`). `recheckCapture` (`:1360`) compares the live window against that capture before the wire is built (`:1489`, `wire-build`), before a series restart (`:1648`, `series-restart`), at publication (`:1733`, `publish`), and before a fail-open republish (`:1106`, `fail-open`). The permission await (`:1440`) is fenced by `assertCurrentPass()` only (`:1437`, `:1446`) because it reads no source; each transport page is preceded by `assertCurrentPass()` only (`:1571`) because page bodies are frozen text (`:1570`). A failed recheck permits no publication and NACKs every reported delivery (`:1600`, `:858`), without claiming to undo an earlier dispatch.
Fault/timing angle: host mutates a message or the array between the capture and any later await boundary, including between two transport pages.
Required faults and enabling state: a controlled pause during directory resolution, an ordinal page read, a transport page, or the post-response microtask; an in-place edit, membership change, rebind, or accessor installation on a captured message.
Confidence: medium - [evidence](evidence/captured-input-stays-coherent.md). Every named witness was read and ran green on the revision-bound run; each pauses a named await and asserts a marker before the fault. A content change between pages is refused at publication, not at the next page; the invalidation, clear, and supersession fences at directory, permission, and each page have witnesses at the page fence only.
Existing check: `rust-mode-transform.test.ts:2720` "permits no further dispatch or publication when an accessor is installed during preflight" (marker: `started.promise` races the pass on the directory read, then `expect(getter).not.toHaveBeenCalled()` and `expect(calls).toHaveLength(0)`; the accessor is installed during the directory await and refused by the window inspection before any dispatch); `:2761` "rejects publication when a message is edited in place while the transform response is pending" (marker: `expect(calls).toHaveLength(1)` before the edit; `["transform", "transform.nack"]` after); `:2476` "preserves a host member|append|rebind|metadata during transport with shared|distinct source" (8 cases; marker: `expect(calls).toHaveLength(1)` before the change; `output.messages` is the current array after and `["transform", "transform.nack"]`); `:2532` "rejects nested accessor|toJSON|proxy installed at source-await|pre-apply without invoking it" (6 cases; markers: `directoryReached` and `expect(methods).toHaveLength(0)`, or `transportProcessedBeforeInstall`); `:2639` "declines before publication and NACKs known deliveries when the source changes between pages" (marker: `bodies.length > 1`, the last body has `transform_page_complete` true, `expect(hook).not.toHaveBeenCalled()`, `output.messages[0]` is `member`, no ACK, and the NACK list equals `delivered`); `:2228` "stops a series restart after reconnect|attempt-mismatch when mutation|accessor|invalidation lands first" (6 cases; marker: one page-zero body and `transform_page_index` 1 pending; the `series-restart` recheck refuses the restart for every fault, so one page-zero body remains, `getterCalls` 0, NACK `["page-zero"]`); `hook.test.ts:1513` "rejects source mutation during hook directory lookup before direct transform" (marker: `client.session.get` called once before the getter install; `fake.calls` 0 after).
Impact: a stale or partially edited array reaches the model or the daemon's inbound baseline diverges from what the host sent.
Open questions:

- The directory and permission awaits (`rust-mode-transform.ts:1271`, `:1440`) are ownership fences only. Clear and supersession are exercised at the page fence (`:1571`) and the discovery walk; no witness lands one of those faults during the directory or permission await specifically. The ordinal yield is deleted with the memo (#832).
- Preserved by #829. The `need_full_sync` retry and its `retry-wire-build` recheck are deleted with the delta channel, and with them the witness `:2594` "does not dispatch a need_full_sync retry after mutation|supersession|clear|invalidation of the valid first send". The wire-build, series-restart, and page rechecks and their witnesses remain; #832 deletes the ordinal recheck with the ordinal memo.
- Preserved by #832 and scoped to the captured window. The capture is the private copy of `host[boundaryIndex..length)`, taken synchronously once `boundaryIndex` is fixed (`rust-mode-transform.ts:1293`), and declined as `source_changed` when its head is no longer the declared mid because discovery awaited after fixing it; `recheckCapture` (`:1360`) verifies the same root, its own `then` and the built-in prototypes, the captured length, and every window slot reference and tape at wire build (`:1489`), series restart (`:1648`), and publication (`:1730`). The full-history retry and ordinal-prime clauses are invalidated. The directory await now precedes the capture because discovery routes through it, so a cold pass reads the directory before it can refuse a hostile window. A root property outside the window is not captured state. Witnesses: "declines prefix deletion|same-length reorder|root rebinding|interior window omission during the await with no candidate write and no promotion" (4 cases; marker: the pending body declared `m-6` with a four-message window before the mutation; `output.messages` equals the mutated array, holds no candidate, and `boundary` stays `m-6`); "declines when the host moves the discovered anchor before the window is copied" (marker: the splice runs in a microtask after discovery's scan and before the capture resumes; no body is sent); `rust-mode-transform.test.ts` "preserves a host member|append|rebind|metadata during transport with shared|distinct source" (metadata now publishes and keeps the property).
- Discovery's time budget (D19) runs from the pass start, but for a walk that only asks for a first start (below): `DISCOVERY_BUDGET_MS`, the 5 s transform deadline less a 4 s reserve, bounds every discovery walk in a pass, including the rediscovery after a `boundary_unknown`, which gets only what the first attempt left. The first pass of a session in a process has `FIRST_DISCOVERY_BUDGET_MS`, two seconds more, because it has no earlier window to serve and can wait for the process's start check of the daemon; witness: "gives the first walk of a session three seconds and a later one a single second". A walk whose call could only wait for the daemon's first start under its data root (`packages/opencode-plugin/src/shared/host-lifecycle/paths.ts#holdsFinishedCopy` answers no, no client is connected, and the process can ask the managed daemon to start) has `FIRST_START_BUDGET_MS`, a tenth of a second from the walk's own start: it asks for that start, and the pass declines unless the daemon answers within it. A refusal of that start behind the pass goes to the standing start notice, which tells a lasting one once, and begins the pause between two tries; witness: "that is refused %s is told once and begins the pause" in `module-transport.test.ts`. A rerun that waits for an absent daemon keeps the whole send time; witness: "waits for a daemon that does not answer where OpenCode's own array is longer than the model takes, but not in a subagent's session". Witnesses of the tenth: "is asked for once by a pass that does not wait for it, over %s" and its control "is not what a pass waits for where %s" in `module-transport.test.ts`, and "gives each walk a tenth of a second while the daemon's first start under its data root copies". The transform sends are bounded by their own per-call timeout. Witness: "declines a rediscovery once a slow first send spent the pass's discovery budget" (marker: the first send sleeps 1.1 s before `boundary_unknown`; the decline log reads `discovery_declined (time budget)`, no second walk and no second transform body, and the host array is unchanged).
- The first `boundary_unknown` in a pass reruns it with a fresh discovery walk, whether the attempt declared a remembered anchor or one it had just discovered; the rerun's `boundary_unknown` declines (`rust-mode-transform.ts:1617-1622`, Section 7.10.4 of the wire protocol). Witnesses: "rediscovers once after boundary_unknown and declines the second in one pass" (marker: a cold pass sends two bodies and walks twice before declining), "rediscovers and publishes when an anchor it just discovered draws boundary_unknown" (marker: three walks, the third body declares `m-1`, and the window from `m-1` is published).

### ordinal-memo-promotion-is-owned

Type: safety
Reachability: explicit-config-only
Status: invalidated
Exercised: yes - Scan-yield faults, retry faults, a memo-copy byte decline, a throwing continuation shift, a continuation overflow, a source change between pages, and mid-flight invalidation each compare the shared memo with an independent pre-pass copy or assert it stayed empty; the module-level staging tests spy on `Map.prototype.set` and `clear`; successful publication is observed promoting entries.
Guarantee: ordinal resolution mutates only a charged pass-local memo copy; the session memo, anchor, stored count, and canonical count change only in the synchronous publication block of an accepted pass.
Check: `always` - `stagedMemo` is a charged copy (`rust-mode-transform.ts:1006-1009`, `:1028-1031`); `state.ordinals = stagedMemo` (`:1491`) runs only after `replaceHostArrayContents` (`:1489`); a declined, superseded, cleared, invalidated, or failed pass leaves `state.ordinals` equal to its value at pass start, except that clear and invalidation reset it by their own contract (`:823-829`, `:1551`).
Fault/timing angle: a pass that resolves ordinals and then fails or is rejected before publication.
Required faults and enabling state: a resolved or partly resolved pass whose response is rejected by invalidation, supersession, clear, source change, byte decline, or a throw between resolution and replacement.
Confidence: medium - [evidence](evidence/ordinal-memo-promotion-is-owned.md). Every named witness was read and ran green; the rejection oracles compare full memo objects with `toEqual(priorMemo)` or assert untouched spied maps, not sizes alone, except the between-pages witness, which starts from an empty memo and asserts it stays empty.
Existing check: `rust-mode-transform.test.ts:2367` "rejects mutation|supersession|clear|invalidation at the persisted ordinal yield with shared|distinct arrays" (8 cases; marker: `expect(pageSizes).toEqual([MODULE_ORDINAL_PAGE_SIZE])` with `ordinals.entries.size` 0 and `heldBytes` above the page's entry charge; after settlement `ordinals.entries.size` stays 0); `:2594` "does not dispatch a need_full_sync retry after ..." (4 cases; `expect(state.ordinals).toEqual(priorMemo)` for mutation and supersession, `entries.size` 0 for clear and invalidation); `:2280` "charges every existing ordinal entry and ID before copying a warm memo" (marker: decline log `ordinal memo copy`; `expect(transform.getState(sessionId).ordinals).toEqual(priorMemo)`); `:1084` "discards a partly shifted ordinal memo before host publication when shifting throws" (marker: `shiftFailed` true; `toEqual(priorMemo)`); `:1144` "rejects ordinal continuation overflow before publication and recovers on a valid response"; `:2807` "rejects publication and promotes no memo when the wire state is invalidated mid-flight" (marker: `expect(calls).toHaveLength(1)` before `invalidateWireState`); `:2660` "declines before publication and NACKs known deliveries when the source changes between pages" (`ordinals.entries.size` 0 after the decline); `module-wire.test.ts:892` "keeps the supplied map untouched on <fault> during <mode>" (27 cases; marker: `expect(set).not.toHaveBeenCalled()` and `expect(clear).not.toHaveBeenCalled()`); `:990` "charges row and memo storage plus short|long IDs at exact byte boundaries" (2 cases; refused budgets leave `entries` equal to `original`); `:1085` "preserves the memo through a full restart ending in <outcome>" (5 cases); promotion controls: `rust-mode-transform.test.ts:3025` (`ordinals.entries.get("m-1")` is 1 after publication) and `:3224` (`entries.size` 2).
Impact: a rejected pass leaves ordinals in the shared memo that the next pass trusts, producing mismatched ordinals or a spurious `need_full_sync`.
Open questions:

- Invalidated by #832: the ordinal memo, `primeOrdinalMemo`, `annotateOrdinals`, the stored-message count, the continuation shift, and the `message.removed` invalidation are deleted, and no request carries an ordinal ("sends the declared window in both representations and publishes the recipe at boundaryIndex + i" asserts the body text holds no `ordinal`). The per-session state that promotes only on accepted publication is now the declared `boundary` (`rust-mode-transform.ts:1776`). Earlier, #829 deleted the `need_full_sync` retry with the delta channel, and with it the witness "does not dispatch a need_full_sync retry after mutation|supersession|clear|invalidation of the valid first send"; there is no `need_full_sync` to answer spuriously.

### referenceable-json-rejects-hooks-before-reading

Type: safety
Reachability: explicit-config-only
Status: active
Exercised: yes - Accessors, proxies (including revoked), `toJSON` hooks (own, hidden, inherited), class instances, boxed primitives, symbols, bigints, non-finite numbers, cycles, sparse arrays, undefined elements, excessive depth, an inherited `then`, and accessors installed on `Object.prototype`, `Array.prototype`, or `String.prototype` are rejected with trap counters at zero at the guard, through the actual hook and wrapper entries, and in rechecks after installation; a null prototype on a nested object is recorded on the tape.
Guarantee: accessors, proxies, `toJSON` hooks, cycles, unsupported prototypes, boxed primitives, sparse arrays, unsupported primitive values, and accessors on the built-in prototypes that absent-field reads resolve through are rejected by descriptor inspection and `util.types` predicates before any property read or serialization can invoke user code.
Check: `always` - Instrumented getter, proxy-trap, and serialization-hook invocation counts remain zero during validation (`rootArrayRejection` at `transform-capture.ts:94-117`, whose built-in prototype scan is `:105-115`; `entries` at `:256-353`; `data` at `:247-253`), capture, and rechecks; this asserts a forbidden effect rather than an instrumented unreachable code point. The wrapper checks only the root array with `rootArrayRejection` at entry and return (`messages-transform.ts:59`, `:77`).
Fault/timing angle: none for the initial guard; the recheck path covers hooks installed after capture, including on a built-in prototype.
Required faults and enabling state: a message tree carrying an accessor, proxy, cycle, class instance, boxed primitive, or non-JSON primitive, at the root, a member, a nested value, or a built-in prototype.
Confidence: medium - [evidence](evidence/referenceable-json-rejects-hooks-before-reading.md). Every named witness was read and ran green; each installs an instrumented hook and asserts a zero count. The non-trapping guarantee of `util.types.isProxy` and `util.types.isBoxedPrimitive` is a Node runtime property, verified by these tests on Node 24.18.0 only.
Existing check: `transform-capture.test.ts:76` "rejects symbol-keyed accessors and coercion callbacks without invocation"; `:108` "rejects proxy roots, including revoked arrays, before reflective traps"; `:213` "rejects hidden accessors without depending on consumer field names"; `:283` "rejects an accessor without invoking it"; `:292` "rejects a proxy without running its traps"; `:306` "rejects toJSON hooks, class instances, functions, symbols, bigints, and non-finite numbers"; `:339` "rejects cycles, sparse arrays, undefined elements, and excessive depth"; `:365` "reads own data properties without touching accessors or proxies"; `:760` "fails the recheck without running an accessor installed after capture"; `:1113` "revalidates hooks installed between inspection and reserved capture" (all with marker `expect(counter.count).toBe(0)`); `it.each` families at `:133`, `:147`, `:166`, `:183`, `:241` cover own and inherited `toJSON`, hidden array operation overrides, membership accessors, and hidden accessors on production-read fields; the "built-in prototype scan" describe at `:381`: `:384` "rejects an accessor inherited from Object.prototype without calling it" (marker: `rejection` equals `{ reason: "prototype_accessor", path: "Object.prototype/agent" }`, `capturedMessagesUnchanged` false, `counter.count` 0), `:409` "rejects an Array.prototype iterator accessor without calling it", `:428` "rejects an Object.prototype value accessor alongside a source accessor without calling either", `:453` "rejects prototype-reset boxed primitives whose tapes cannot distinguish their values" (`boxed_primitive` at `/0/flag`), `:463` "rejects a String.prototype accessor without calling it", `:481` "records whether a nested object has a null prototype", `:491` "rejects an inherited then on the root array without calling it" (`extra_property` at `/then`), `:518` "accepts a metadata-heavy history of short messages within the walk budget" (12,000 messages; positive control); `:843` "rejects inherited membership and does not consult its getter" (getter on `Array.prototype["0"]`); `:783` "refuses a numeric accessor on a built-in prototype and defines slots without invoking it" (2 cases; `inspectReferenceableMessages` reports `prototype_accessor` at `<Array|Object>.prototype/0`, `counter.count` 0); `rust-mode-transform.test.ts:2699` "declines an unsupported source before any dispatch and leaves the host array intact" (marker: `expect(getter).not.toHaveBeenCalled()`, `calls` 0); `:2499` "rejects nested accessor|toJSON|proxy installed at source-await|pre-apply without invoking it" (6 cases; `expect(hook).not.toHaveBeenCalled()`); `:2660` "declines before publication and NACKs known deliveries when the source changes between pages" (`expect(hook).not.toHaveBeenCalled()`); `hook.test.ts:222` "rejects output-proxy|root-proxy|message-proxy|index-getter|nested-getter|then at the actual hook|wrapper entry without triggering reads" (12 cases; markers: `expect(trap).not.toHaveBeenCalled()`, `client.session.get` not called, `fake.calls` 0); `messages-transform.test.ts:61` and `:110` `it.each` wrapper families (marker: `getterCalls` or `trapCalls` 0); `:175` "logs a polluted built-in prototype at warn and skips the inner hook" (marker: `warn` called with `transform declined: prototype_accessor at Object.prototype/agent (entry)`, `hookCalls` 0, `getterCalls` 0); `:232` "leaves array-slot inspection at entry|await to the inner owner" (2 cases; `getterCalls` 0).
Impact: harness-installed hooks run inside the transform, observe or alter the pass, or throw after a partial publication.
Open questions:

- Extended by #832 (WP-P13): the id scan reads each hop (slot, `info`, `id`, then the top-level `id` the daemon's decoder also falls back to) with `readOwnDataProperty` (`transform-capture.ts:86`; `messageId`, `:93`; `scanMessageIds`, `:101`), so a planted proxy, revoked proxy, or accessor reads as no id; the membership filter uses the same reads. A matched boundary whose message fails the walk declines the pass rather than selecting another anchor. Witnesses: "crosses planted proxies, accessors, and revoked proxies without invoking any hook" (marker: the one readable match sits below every hostile hop; `traps` 0); "declines a matched boundary that fails the hostile walk instead of picking another" (`getterCalls` 0, no transform body and no second discovery). Falsifier: read `messages[i].info.id` before checking for a proxy.

### publication-is-current-and-atomic

Type: safety
Reachability: explicit-config-only
Status: invalidated
Exercised: yes - Frozen, proxied, subclassed, non-writable, and length-sealed containers are declined before dispatch; a candidate one byte over its slot charge is declined after the response with the host array unchanged; a source change between pages is refused at publication; clear, supersession, and invalidation before application preserve identity; the wrapper returns the current array after a throwing hook.
Guarantee: the host array is replaced in place, all or none, only after candidate slot charge, boundary, ownership, invalidation, source, and container checks pass synchronously; the wrapper never rebinds `output.messages` to captured contents.
Check: `always` - `buildNativeCandidate` (`rust-mode-transform.ts:1472-1481`), `assertNativeBoundary` (`:1482-1485`), the continuation shift (`:1486-1505`), `recheckCapture("publish")` (`:1507`), and `hostArrayReplacementRejection(target)` (`:1508-1511`) all run before `replaceHostArrayContents` (`:1515`); the replacement is a define loop over own slots plus one length define (`transform-capture.ts:480-485`) whose only precondition is that `hostArrayReplacementRejection` returned `null` (`:458-474`, `:476-479`); rejection preserves the current host array's identity and contents; the wrapper (`messages-transform.ts:57-83`) returns `output.messages` as it currently is and never assigns it.
Fault/timing angle: a host container that could throw mid-assignment; a candidate whose slot charge fails after a valid prefix; a throw inside the hook after partial replacement.
Required faults and enabling state: a frozen, proxied, subclassed, or non-writable host array; a candidate whose slot charge fails; a hook error after a host edit.
Confidence: medium - [evidence](evidence/publication-is-current-and-atomic.md). Every named witness was read and ran green. The all-or-none claim rests on the define loop having no user-code path once the container precondition holds; the loop reads only own slots of the plain candidate array. The candidate itself is not inspected before `assertNativeBoundary` reads its head entries plainly (`:377-383`), so a kept previous-output entry that gained an accessor is not refused here; that validation is #538's TE21. The tests exercise each precondition's rejection and the identity outcome, not an injected mid-loop throw.
Existing check: `transform-capture.test.ts:817` "reports a destination slot that stopped accepting writes and reads no candidate getter" (marker: `counter.count` 0); `:783` "refuses a numeric accessor on a built-in prototype and defines slots without invoking it" (2 cases; markers: `inspectReferenceableMessages` and `hostArrayReplacementRejection` both report `prototype_accessor`, the define loop still fills the destination, `counter.count` 0); `:832` "replaces every slot and the length of an accepted destination in place"; `:843` "rejects inherited membership and does not consult its getter"; `:864` "accepts a plain extensible array and replaces its contents in place"; `:873` "rejects containers whose element or length assignment could throw" (`not_array`, `proxy`, `not_extensible`, `length_not_writable`, `element_not_writable`, `prototype`); `rust-mode-transform.test.ts:2085` "publishes at the exact candidate charge and leaves the host array intact" and "declines one byte short of the candidate charge and leaves the host array intact" (marker: `started.promise` race, then a blocker lease reserves `remainingBytes - candidateLength * 8 + offset`; the decline log names `native candidate array` and `output.messages[0]` is still `member`); `:2718` "declines a proxied or non-replaceable host container without dispatch" (marker: `calls` 0); `:2843` "stops an in-flight pass when the session is cleared and keeps the host array intact"; `:2770` "rejects publication when a message is edited in place while the transform response is pending"; `:2660` "declines before publication and NACKs known deliveries when the source changes between pages" (marker: the series completes with `transform_page_complete` true; `output.messages` is `messages`, length 1, `[0]` is `member`); `hook.test.ts:285` "preserves host array and returned payload identity through the actual hook|wrapper" (2 cases); `messages-transform.test.ts:293` "keeps the current host contents when the inner hook mutates then throws"; `:321` "does not roll back a concurrent replace-member|rebind-array when the pending hook throws" (2 cases; marker: `started.promise` race before the host edit); `:210` "checks only the return container after the hook publishes".
Impact: a partial array reaches the model, or OpenCode's array identity is replaced by stale contents.
Open questions:

- #538's recipe operations must add a malformed-final-operation candidate case; the current candidate builder is exercised through `native_messages` and `native_messages_delta` only.
- Invalidated by #829 as an all-or-none contract. Publication now checks the container and the output slots `[0, S)` (`publicationRejection`, `transform-capture.ts:723`), shrinks the length to S, then writes the candidate (`publishInPlace`, `:755`). A non-configurable slot k with S <= k stops the shrink after `ArraySetLength` deleted every slot above k; the captured references above k are restored, no candidate slot is written, nothing is promoted, and one `publication_failed` decline is logged (`rust-mode-transform.ts:1630`). In-place identity, the recipe charge, the boundary assertion, the ownership and source rechecks, and the container check still precede the first write. Witnesses: `transform-capture.test.ts:1067` "shrinks first and leaves exactly the candidate in the original array object" (records the define order `length`, `0`, `1`), `:1098` "restores the captured references after a shrink stopped by a planted non-configurable slot" (the `TypeError`, length k + 1 before restoration), `:1085` "reports a throw while restoring the captured references as the same failed publication"; `rust-mode-transform.test.ts:3641` "leaves exactly a shorter candidate in the original array object" and `:3657` "restores the captured references and promotes nothing when a planted slot stops the shrink". WP-P09 and WP-P20 in #824 own the replacement contract.

### previous-base-is-applied-and-live

Type: safety
Reachability: explicit-config-only
Status: active
Exercised: partial - Reuse of an applied kept prefix preserves identity, and a delta whose `after` fingerprint or `replace_from` range does not match the acknowledged output is rejected before any write; the candidate is not inspected before `assertNativeBoundary` reads it, and validation of a kept entry's live values against its approved base before advertisement or reuse is not implemented. Kept-prefix validation is #538's TE21.
Guarantee: Only retained, successfully applied output whose membership and values still match its guarded revision may be advertised or reused as a previous base.
Check: `always` - Validate the previous output before request construction and again before using its keeps; mutation removes eligibility without repairing host objects, and matching a fingerprint alone is insufficient.
Fault/timing angle: Applied output is mutated before the next request or while that request is pending.
Required faults and enabling state: A retained applied output, a nested value or membership mutation, and a subsequent attempt that could reference it.
Confidence: low - [evidence](evidence/previous-base-is-applied-and-live.md). `buildNativeCandidate` checks `delta.after` against `previous.fingerprint` and the `replace_from` range (`rust-mode-transform.ts:625-637`) and copies kept references by slice (`:641`); the call at `:1472-1481` is followed directly by `assertNativeBoundary` (`:1482-1485`), which reads the candidate's head entries plainly (`:393-399`). No inspection or value comparison of kept entries exists in this tree.
Existing check: `rust-mode-transform.test.ts:3224` "preserves the payload identity of kept and returned messages on publication" (marker: `secondOutput.messages[0]` is `returned[0]`, `entries.size` 2); `:1242` "applies a native_messages_delta in place and acks its note deliveries"; `:1606` "rejects a delta whose prefix fingerprint is not acknowledged" (marker: `lease.chargedBytes` 0 after the throw); `:1562` "retries with full arrays when a delta response omits native content". No test mutates a kept entry's data values or installs a hook on one before reuse.
Impact: a delta is spliced onto output the model never saw.
Open questions:

- #538 must add guarded previous-output advertisement and reuse, with before-request and during-await value-mutation tests, and restore a refusal for a kept entry that gained an accessor.

### delivery-disposition-follows-publication

Type: safety
Reachability: explicit-config-only
Status: active
Exercised: yes - Supersession, invalidation, clear, source change (including between two pages and across a series restart), byte decline, retry rejection, and apply errors each NACK the attempt's known IDs; applied attempts ACK only their own IDs; a paused NACK and a following pass yield per-identity `[method, transform_pass_id]` tuples; a throwing ACK leaves the published array in place.
Guarantee: Only an applied attempt's delivery IDs receive ACK attempts, discarded attempts' known IDs receive NACK attempts, and ACK failure never undoes published output.
Check: `always` - `deliveries.attempted` collects IDs per page response (`rust-mode-transform.ts:1375`), `deliveries.applied` is set only in the synchronous publication block (`:1566`), and `deliverTransformNotes` (`:765-793`) sends NACK for attempted-not-applied and ACK for applied, after the lease release (`:1568-1569`); an ACK error is logged and leaves the published candidate unchanged.
Fault/timing angle: rejection after the response carried delivery IDs, including a series whose every page succeeded but whose source changed between pages; ACK transport failure; a newer pass during a paused ACK or NACK.
Required faults and enabling state: a response with `note_deliveries` rejected before publication; a throwing or paused `transform.ack`; a paused `transform.nack` followed by an accepted pass.
Confidence: medium - [evidence](evidence/delivery-disposition-follows-publication.md). Every named witness was read and ran green. Calls to the fake client are attempted dispositions; daemon-side receipt is not observed by these tests.
Existing check: `rust-mode-transform.test.ts:3086` "releases rejected capture state before a paused NACK and keeps delivery IDs separate" (marker: `nackStarted.promise` race, then `[["transform.nack", "discarded"], ["transform.ack", "accepted"]]`); `:3025` "releases capture admission before the ACK so a paused ACK does not block the next pass" (marker: `ackStarted.promise` race; after the ACK throws, `firstOutput.messages[0]` is still `applied[0]`); `:1463` "nacks discarded delivery IDs and acks only IDs from the applied retry response"; `:1505` "nacks initial and retry delivery IDs when the full retry still cannot be applied"; `:1393` "disposes each duplicate delivery pass ID only once"; `:1290` "attempts every ack sequentially before reporting aggregate failures" (marker: `maxActiveCalls` 1); `:1417` "attempts every nack without replacing the original apply error"; `:1535` "nacks note deliveries and serves the input unchanged when the boundary lacks a synthetic m0"; `:1242` "applies a native_messages_delta in place and acks its note deliveries"; `:941` "nacks note deliveries when a pass is superseded while its transform response is pending" (marker: `calls` 1 before the newer call); `:2660` "declines before publication and NACKs known deliveries when the source changes between pages" (marker: no `transform.ack`; the NACK IDs equal the `delivered` list the fake recorded); `:2010` (6 cases; NACK `["page-zero"]` for every fault, no ACK); `:2594` "does not dispatch a need_full_sync retry after ..." (4 cases; NACK of `retry-discarded`); `:2085` (2 cases; ACK of `candidate` on publish, NACK on decline); `:2149` "recovers with a full request when byte pressure rejects a full-sync retry" (NACK `discarded`, later ACK `applied`).
Impact: the daemon marks a note delivered that the model never received.
Open questions:

- Preserved by #829. The witness `:2594` "does not dispatch a need_full_sync retry after mutation|supersession|clear|invalidation of the valid first send" is deleted with the retry; an `ok` response without a recipe now NACKs every delivery and does not retry (`rust-mode-transform.test.ts:1903` in the #829 tree).

### owner-admission-covers-live-captures

Type: safety
Reachability: explicit-config-only
Status: active
Exercised: yes - A 1,000-message fixture holds a peak charge above its JSON size and below half the default budget; byte-only pressure declines at an exactly computed held charge; count pressure declines the third pass without queueing; a model-based test compares counts and charges to a reference across seeded lease sequences; a paused ACK and a paused NACK show zero counters after publication or rejection; a byte-budget decline through the real hook logs at warn before any directory read.
Guarantee: at most one live lease per session and 64 per process; the aggregate charge never exceeds 64 MiB; admission ends only after protected state is dropped or transferred and before delivery awaits.
Check: `always` - `admit` runs in `run` before any await (`rust-mode-transform.ts:1818`); the window-slot charge (`CANDIDATE_SLOT_BYTES` per slot, `:1292`), the capture charge (`:1316-1319`), and the wire-projection charge (`WIRE_PROJECTION_FACTOR` 4 at `:801`, `:1414-1418`) are reserved through the pass's `charge` helper (`:1082-1084`) in the synchronous section after discovery and before the next await at `:1440`; the walk charges `TAPE_SLOT_BYTES` per retained slot, two bytes per UTF-16 unit of strings and symbol descriptions, the declared array length, and one slot per descriptor read (`transform-capture.ts:9`, `:151-182`, `:247-253`, `:296-297`); candidate slots are charged at `CANDIDATE_SLOT_BYTES` (8, `rust-mode-transform.ts:794`) plus `LENGTH_SLOT_BYTES` through the reservation callback `applyTransformRecipe` receives (`:1697-1701`), and that slot charge is the only bound on candidate length because `publicationRejection` (`transform-capture.ts:807-823`) checks only the container and the slots it writes and applies no length cap; the lease releases in `.finally` before `deliverTransformNotes` (`rust-mode-transform.ts:1830-1831`); counts and charges stay within limits and equal a reference model.
Fault/timing angle: many concurrent passes; large captures; a paused ACK or NACK.
Required faults and enabling state: a paused transport holding leases; injected small limits; a blocker lease that leaves an exact remainder.
Confidence: medium - [evidence](evidence/owner-admission-covers-live-captures.md). Every named witness was read and ran green; the byte-pressure test asserts the exact held charge composition, and the model-based test fixes its seed in the failure message. `TransformCaptureAdmission` (`transform-capture.ts:498-571`) and `ReferenceableWalk` (`:141`) no longer validate injected limits; callers pass safe integers. Before #829, successful publication transferred `captured.snapshots` (as `rawContentSnapshots`) and the candidate array to the 64-session `wireCaches` owner, and the promoted memo to `state.ordinals` in `states`; `wireCaches` is count-bounded, not byte-bounded, while `states` is a plain `Map` (`:788`) that only `clearSession` deletes from (`:1541`), so ordinal memos of undeleted sessions outlive wire-cache eviction. The optional-output byte budget is TE25 in #538; the `states` bound is a recorded gap, not part of that budget.
Existing check: `rust-mode-transform.test.ts:1953` "admits a full pass over 1,000 realistic messages under the default budget with room for a second session" (marker: `jsonBytes > 2 MiB`; `peakCharge > jsonBytes`, `peakCharge < admission.remainingBytes / 2`, `chargedBytes` 0 after); `:2923` "declines on byte pressure alone while the aggregate charge stays within the budget" (marker: `expect(admission.chargedBytes).toBe(heldCharge)` where `heldCharge` sums capture, 4x wire bytes, annotation, and memo charges; `smallInspection.estimatedBytes > remainingBytes`); `:2874` "keeps every pass within the global count limit and declines without queueing" (marker: `activePasses` 2, `calls` 2, decline log `pass_count`); `:3025` "releases capture admission before the ACK so a paused ACK does not block the next pass" (marker: `ackStarted.promise` race, then `activePasses` 0 and `remainingBytes` 64 MiB); `:3086` "releases rejected capture state before a paused NACK and keeps delivery IDs separate"; `:3170` "shares default admission across factories and cancels the earlier session owner" (marker: `defaultTransformCaptureAdmission.chargedBytes` equals `heldBytes` after the decline); `:2367` (8 cases; `heldBytes > MODULE_ORDINAL_PAGE_SIZE * ORDINAL_ENTRY_RETAINED_BYTES` at the scan yield); `transform-capture.test.ts:889` "keeps counts and charges equal to a reference model across generated lease sequences" (200 seeded sequences of 40 steps; marker: `[activePasses, chargedBytes, detail]` equals the model each step); `:971` "shares the default 64-pass and 64 MiB owner across independent borrowers"; `:998` "rejects invalid charges, isolates accounting, and cannot release a replacement lease"; `:1020` "holds one lease per session, declines a newer call, and cancels the holder"; `:1036` "declines beyond the global pass count without queueing"; `:1046` "charges bytes against one aggregate budget and releases them exactly once"; `:1089` "requires reservation before capture and refuses released or cancelled leases"; `:1166` "accepts the exact byte charge and rejects one byte less"; `hook.test.ts:313` "logs a byte-budget decline at warn before preflight" (marker: `sessionLog.warn` receives `pass declined: capture_bytes`; `client.session.get` not called; `fake.calls` 0); `:408` "admits before the actual hook directory await and never restores a rebound output" (marker: `get` called once, second call declines `session_busy`).
Impact: unbounded concurrent captures exhaust memory or starve the event loop.
Open questions:

- The retained `wireCaches` entries after transfer are bounded by the 64-session count, not by bytes; the byte budget for that optional-output state is TE25 in #538.
- `states` (`rust-mode-transform.ts:892`) has no count or byte bound: `BoundedSessionMap` eviction has no callback into it, and only `clearSession` (`:1839`) deletes an entry, so every undeleted session's entry is retained for the process lifetime. After #832 an entry is a `RustSessionState` (`:326`): the declared `boundary`, pass counters, and `routeRoot`, a few fields rather than the promoted ordinal memo the entry used to hold. No record or witness bounds the count.
- Inventory after #829: publication transfers the submitted input's digest, terminal digest, wire bounds, and input lengths plus the applied values and their capture to one retained-output record per session (`RetainedOutputs`, `rust-mode-transform.ts:201`), charged once under the 64-session and 64 MiB limits. The raw content snapshots, wire fingerprints, and delta frontier are no longer retained. The wire-projection charge now covers every captured message, since every request sends the whole captured window (`host[boundaryIndex..length)`, the whole array only when `boundary` is `null`). Eviction drops the record only; `rust-mode-transform.test.ts:1491` "never releases an active capture lease when the session count|byte budget evicts its session's output" holds a lease across the eviction and asserts `activePasses` 1 and an unchanged charge.
- Inventory after #832: the ordinal memo copy, the annotation charge, and the promoted `state.ordinals` memo are deleted with the ordinal memo. The lease charges the window copy at `CANDIDATE_SLOT_BYTES` per slot (`rust-mode-transform.ts:1292`), the wire projection over the captured window (`rust-mode-transform.ts:1414-1418`), and, on a discovery miss, the membership filter at 4 bytes per host slot (`messageIdFilter`, `transform-capture.ts:121`, called at `rust-mode-transform.ts:1236`). A first `boundary_unknown` refunds the lease before the rerun (`CaptureLease.refund()`, `rust-mode-transform.ts:1667`), so the rerun pays only for its own capture.

### capture-charge-outlives-cancellation

Type: safety
Reachability: explicit-config-only
Status: active
Exercised: yes - A newer same-session call, `clearSession`, and `invalidateWireState` each abort the lease signal while `activePasses` stays 1 and `chargedBytes` stays above zero; the counters reach zero only after the cancelled owner's promise settles; a stale lease's second release cannot release a replacement lease; `requestCancel` never changes the charge.
Guarantee: Cancellation, supersession, clear, and invalidation cannot release a charge while protected state remains live; the owner releases it exactly once after cleanup or accounted transfer.
Check: `always` - `requestCancel` only aborts the controller (`transform-capture.ts:553-555`, `:568-570`); `release` is idempotent and is the only path that subtracts the charge and frees the session slot (`:556-562`); the transform calls it in `.finally` after `execute` settles (`rust-mode-transform.ts:1609`); cancellation alone leaves the charge held.
Fault/timing angle: a newer call, clear, or invalidation arrives while the owner awaits transport or an ordinal page.
Required faults and enabling state: a paused transport or page read; a second same-session call, `clearSession`, or `invalidateWireState`; a client that rejects on abort so settlement is observable.
Confidence: medium - [evidence](evidence/capture-charge-outlives-cancellation.md). Every named witness was read and ran green. The transport in `:2110` honors the abort signal; a fake that ignores cancellation (`:2871`) also holds the charge until its response settles. Real daemon transport abort is outside these tests.
Existing check: `rust-mode-transform.test.ts:2231` "propagates supersede|clear|invalidate to the transport signal and waits for rejection before release" (3 cases; marker: `started.promise` yields the signal with `aborted` false and `chargedBytes > 0`; after the fault `signal.aborted` true, `activePasses` 1, `chargedBytes > 0`; after `await pass` both 0); `:2992` "holds the charge through a slow cancellation until the cancelled owner settles" (marker: `chargedWhileHeld > 0`; after the declined newer call `activePasses` 1 and `chargedBytes` equals `chargedWhileHeld`); `:2367` (8 cases; `expect(admission.chargedBytes).toBe(heldBytes)` after the fault at the scan yield); `:3170` "shares default admission across factories and cancels the earlier session owner"; `transform-capture.test.ts:1046` "charges bytes against one aggregate budget and releases them exactly once" (marker: `a.lease.requestCancel("test")` leaves `chargedBytes` 100; double release subtracts once); `:998` "rejects invalid charges, isolates accounting, and cannot release a replacement lease"; `:1020` "holds one lease per session, declines a newer call, and cancels the holder"; `:889` model-based sequences including `cancel` and `stale` operations.
Impact: a slow cancelled pass's memory is double-counted as free and the budget over-admits.
Open questions:

- Real daemon transport abort through the lease signal is not exercised; the tests use in-process clients that honor or ignore the signal.
- After #832 there is no invalidation path: `invalidateOrdinals` is deleted with the ordinal memo. The live lease is cancelled only by `clearSession` (`captureAdmission.requestCancel`, `rust-mode-transform.ts:1844`) and by same-session supersession in admission; a `boundary_unknown` reply clears `state.boundary` and refunds the lease inside the pass (`:1658-1667`) instead of invalidating it. The retained-output record adds no lease accounting.

### uncertain-send-never-replays-blindly

Type: safety
Reachability: explicit-config-only
Status: active
Exercised: yes - A first `transform` call that throws records exactly one call and no resend; a thrown full retry after `need_full_sync` records no further send; a reconnect or attempt mismatch after an invalidation stops the bounded series restart at the fence, and after a mutation or accessor the `series-restart` recheck refuses the restart before it is sent; positive controls show one restart on attempt mismatch or reconnect alone.
Guarantee: An outcome-unknown transport failure does not trigger blind replay; application-specific bounded recovery remains distinct from a generic transport retry.
Check: `always` - exactly one `transform` call is recorded for a pass whose first call throws a transport error; `sendTransformSeries` rethrows generic errors (`rust-mode-transform.ts:1347-1351`) and only classified attempt-mismatch or reconnect results restart, once (`:1373-1397`).
Fault/timing angle: connection loss after the request was written.
Required faults and enabling state: a module client that throws on the first call; a client that throws on the full retry; a reconnect result after a source or wire fault.
Confidence: medium - [evidence](evidence/uncertain-send-never-replays-blindly.md). Every named witness was read and ran green. The thrown error is the fake's stand-in for post-write loss; whether the daemon applied the lost request is not observable in these tests.
Existing check: `rust-mode-transform.test.ts:3255` "does not resend after an outcome-unknown transport failure and recovers on the next attempt" (marker: `expect(calls).toHaveLength(1)` and `failureCount` 1 after the throw); `:2335` "retains full-sync recovery after a failed retry until a full request publishes" (marker: `bodies` 3 after the thrown full retry; `forceFullWire` true); `:2010` "stops a series restart after reconnect|attempt-mismatch when mutation|accessor|invalidation lands first" (6 cases; marker: one page-zero body before the restart result and still one after it, `getterCalls` 0, no ACK, `failureCount` 0); positive controls `:594` "restarts a paged transform series after a thrown-code|returned-code|message attempt mismatch" (3 cases; two series starts) and `:640` "restarts a paged transform series after a mid-series reconnect".
Impact: a duplicate transform mutates daemon state twice for one host turn.
Open questions:

- A real transport that writes the request and loses the response is not constructed; the fake throws before returning.
- Preserved by #829. The `need_full_sync` witness (`:2335` "retains full-sync recovery after a failed retry until a full request publishes") is invalidated and deleted with the retry; `rust-mode-transform.test.ts:3708` "does not resend after an outcome-unknown transport failure and recovers on the next attempt" remains the witness.

### bounded-recovery-after-pressure-clears

Type: liveness
Reachability: explicit-config-only
Status: active
Exercised: yes - After count pressure, byte pressure, a memo-copy decline, a wire-projection decline, a scan-yield rejection, supersession, a source-declined dispatched pass, and an outcome-unknown throw, each test observes settlement (`activePasses` 0 or `chargedBytes` 0, the blocker lease released, or the declined pass awaited) and then a single `run` records one new `transform` dispatch.
Guarantee: once the fault stops and owned work settles, the next valid attempt is admitted and dispatched through the existing paths within one attempt.
Check: `sometimes` - a declined or failed session's next `run` records a `transform` call after `activePasses` returns to zero or the blocking charge is released; the bound is one attempt after settlement, not an unbounded eventually. Declines do not call `markFailure` (`rust-mode-transform.ts:1537-1546`), so no failure count accrues against the recovering session.
Fault/timing angle: the window between the decline and settlement.
Required faults and enabling state: a prior decline (count, byte, source change, or session busy) or transport failure whose cause is removed before the next call; settlement observed before the single recovery call.
Confidence: medium - [evidence](evidence/bounded-recovery-after-pressure-clears.md). Every named witness was read and ran green; each asserts zero counters or the blocker's release before the one recovery call, then a `calls` length increase of one.
Existing check: `rust-mode-transform.test.ts:2874` "keeps every pass within the global count limit and declines without queueing" (marker: `activePasses` 0 and `chargedBytes` 0 after `Promise.all(passes)`, `failureCount` 0, then one `run` gives `calls` 3); `:2923` "declines on byte pressure alone while the aggregate charge stays within the budget" (marker: `chargedBytes` 0 after `await first`, then one `run` gives `calls` 2 and `initialized` true); `:2149` "recovers with a full request when byte pressure rejects a full-sync retry" (marker: `blocker.lease.release()`, then one `run` sends a full body and ACKs `applied`); `:2280` "charges every existing ordinal entry and ID before copying a warm memo" (marker: `chargedBytes` 0 after the blocker releases, then one `run` gives `bodies` 2 with `tail_delta`); `:2367` (8 cases; marker: `activePasses` 0 and `chargedBytes` 0, then one `run` gives `calls` 1 and `entries.size` equal to `rows.length`); `:3170` "shares default admission across factories and cancels the earlier session owner" (marker: default owner at 0, then the second factory dispatches once); `:3255` "does not resend after an outcome-unknown transport failure and recovers on the next attempt" (marker: `calls` 2, `consecutiveFailures` 0); `:3086` (next pass after a paused NACK dispatches once); `:803` "forces a full send after a dispatched delta pass is source-declined" (marker: `consecutiveFailures` 0 and `forceFullWire` true after the decline; one `run` sends `bodies[3]` without `tail_delta` and clears the flag).
Impact: a session stays declined after the pressure that declined it is gone.
Open questions:

- Preserved by #829. The `need_full_sync` witness `:2149` "recovers with a full request when byte pressure rejects a full-sync retry" and the forced-full witness `:803` are invalidated and deleted; `rust-mode-transform.test.ts:3240` "keeps every pass within the global count limit and declines without queueing" and `:3289` "declines on byte pressure alone while the aggregate charge stays within the budget" remain.

### inbound-baseline-independent-of-output-base

Type: safety
Reachability: explicit-config-only
Status: invalidated
Exercised: partial - The ACK-release test and the ack-supersession test publish output different from the input and then run later passes that dispatch; the prefix-mutation guard shows a full resend after an older input edit; a source-declined dispatched delta pass forces the next pass to resend the full history because the daemon committed its snapshot on response. No test compares a tail-delta result with a full-request control after changed output, and no optional-output-only eviction case exists.
Guarantee: the accepted submitted input (wire cache snapshots and fingerprints) remains the inbound baseline for the next delta regardless of what output was applied.
Check: `always` - After changed output and a raw-input append, the tail-delta and full-request control produce equal approved output; inbound fingerprints, frontiers, and guards still describe accepted submitted input, including after optional-output-only eviction.
Fault/timing angle: applied output differs from input, then the host appends; a dispatched delta is declined after the daemon committed it.
Required faults and enabling state: a response that rewrites output, followed by an append, with a full-request control under equivalent daemon state.
Confidence: low - [evidence](evidence/inbound-baseline-independent-of-output-base.md). `buildWireCache` derives `rawContentSnapshots` and fingerprints from `captured.snapshots` and the submitted messages (`rust-mode-transform.ts:277-302`, `:1258-1267`) and `nativeOutput` is attached separately at `:1516`; `state.forceFullWire = true` at `:1399` precedes the first send; that is source evidence, not an equality oracle.
Existing check: `rust-mode-transform.test.ts:3025` "releases capture admission before the ACK so a paused ACK does not block the next pass" (two passes; no delta/full comparison); `:1344` "keeps applied note output when a newer pass starts during the ack" (marker: third body's `tail_delta.native_replace_from` 1); `:1622` "in-place mutation of an older message forces a full send instead of a delta" (input-side guard, not an output-base comparison); `:803` "forces a full send after a dispatched delta pass is source-declined" (marker: `bodies[2].tail_delta` defined, `forceFullWire` true after the decline, `bodies[3]` has no `tail_delta` and carries `native_messages` equal to the new input); `:2594` (4 cases; `forceFullWire` equals `fault !== "clear"`).
Impact: the daemon's inbound baseline drifts toward applied output and deltas mis-splice.
Open questions:

- #538 must supply the delta/full control comparison and the optional-output-only eviction case; two transform calls do not establish equality.
- Invalidated by #829: no delta baseline, fingerprint, or forced full resend remains, because every request sends the whole captured array (`rust-mode-transform.test.ts:373` "sends the whole captured array on every pass with no delta or fingerprint"). Input versus applied-output provenance stays necessary for WP-P11: the retained-output record keeps the submitted input's digest, terminal, wire bounds, and lengths apart from the applied values and their capture.

## Relationship map

- TE19 gates TE17: the snapshot walk requires a hook-free source domain,
  including hook-free built-in prototypes.
- TE17 and TE18 feed TE20: publication requires a coherent capture and a
  staged memo to promote.
- TE20 precedes TE22: ACK eligibility depends on publication, while discarded
  attempts retain separate NACK obligations, including every page of a series
  refused at publication.
- TE23 and TE24 bound the memory that TE17's capture retains until the
  publication block transfers it to `wireCaches` and `states`.
- TE26 and TE27 describe the failure and recovery edges of the same owner.
- TE17 and TE30 share the forced full resend: a source-declined dispatched
  pass leaves the daemon's committed snapshot ahead of the client cache, and
  the next pass sends the full history.

## Dated note (2026-10-12, #993)

Dated note, 2026-10-12, #993 (spec #988 milestone U3): the transform request
carries no `serve_native`. The `pi` and `opencode-aisdk` profiles send
`native_messages` as their only window, the daemon derives the pass's CK from
it through the profile's codec before any projection and always serves native
recipes, and the `owned-llmrunner` and `claude-code-anthropic` profiles send
`messages`. Every clause here that names `serve_native`, a CK window sent
beside the native window, or the Pi check that aligned rows with `messages` is
invalidated; line anchors into files #993 changed are as of their earlier
recorded head.
