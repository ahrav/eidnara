OUTSIDE use: the property catalog of the edit client names a file that is gone and witnesses that stand nowhere, and the citation check says "no citation fails"

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h442 (use, ergonomics; O5.3). Build: `origin/main` at `a90cd67be2d2ec8029f524eb1fc65c46e6cacf3f`, x86_64 Linux, Bun 1.3.14, 31 December 2026. I sat where an engineer sits who has to change the code behind "an applied edit is confirmed before history advances" and who has the contributor documents alone: the README's "Repository layout" sends such a person to `docs/properties/` ("property catalogs with their evidence"), and `docs/properties/README.md` names `opencode-plugin/transform-edit-responses` as the part for "the client execution records" of an edit response.

### What I saw

1. The catalog's code citations lead to a file that left the tree on 4 October.

```
$ ls packages/opencode-plugin/src/hooks/context/rust-mode-transform.ts
ls: cannot access '...rust-mode-transform.ts': No such file or directory
$ git log --format='%h %ad %s' --date=short -1 --diff-filter=D -- packages/opencode-plugin/src/hooks/context/rust-mode-transform.ts
9cd3885beb 2026-10-04 Extract the revision 3 pass core into one transform session client
$ rg -o 'rust-mode-transform\.ts' docs README.md | wc -l
183
$ rg -o 'rust-mode-transform\.ts' docs/properties/opencode-plugin/transform-edit-responses/catalog.md | wc -l
27
$ rg -c 'transform-session-client' docs/properties/opencode-plugin/transform-edit-responses/catalog.md
(no match: 0)
```

The code lives in `packages/opencode-plugin/src/hooks/context/transform-session-client.ts` (3,528 lines) since that commit. The catalog of the edit client names that file 0 times and the removed one 27 times; under `docs/` the removed file is named 183 times (12 in `hot-path-optimization/latency-audit/_lenses/plugin-pre-send.md`, 7 in `daemon/rendering/catalog.md`, 6 in `window-protocol/catalog.md`, in the active records wp-p10, wp-p11, wp-p12 and wp-p14 among them).

2. The `Check` lines of the two records that state the first half of O5.3 name functions that no file defines.

`publication-is-current-and-atomic`: "`buildNativeCandidate` (`rust-mode-transform.ts:1472-1481`), `assertNativeBoundary` (`:1482-1485`), the continuation shift (`:1486-1505`), `recheckCapture("publish")` (`:1507`), and `hostArrayReplacementRejection(target)` (`:1508-1511`) all run before `replaceHostArrayContents` (`:1515`)". `previous-base-is-applied-and-live` (Status: active): "`buildNativeCandidate` checks `delta.after` against `previous.fingerprint` and the `replace_from` range (`rust-mode-transform.ts:625-637`)".

```
name                            files under packages/   times in the catalog   times under docs/
buildNativeCandidate            0                       3                      12
hostArrayReplacementRejection   0                       5                      15
replaceHostArrayContents        0                       3                      7
```
(`rg -l "\b<name>\b" packages --glob '!node_modules' --glob '!dist' --glob '!*tui-compiled*' | wc -l`)

3. Witnesses that the records of Status `active` name stand in no test file. I took each quoted test name that follows a line anchor in `transform-edit-responses/catalog.md` (111 names) and looked for it, and for the literal parts of a templated one, in every `*.test.ts` under `packages/` (`outside/h442/cites.ts` on the seat's branch; the 38 it reported I then checked by hand with shorter fragments, and 14 of those stand under a templated or reworded name). 24 stand nowhere, 11 of them in five records whose Status is `active`:

| record (Status: active) | witness the record names | `rg -F` over `packages/**/*.test.ts` |
|---|---|---|
| previous-base-is-applied-and-live | `rust-mode-transform.test.ts:1242` "applies a native_messages_delta in place and acks its note deliveries" | 0 files (`native_messages_delta`: 0 files) |
| previous-base-is-applied-and-live | `:1606` "rejects a delta whose prefix fingerprint is not acknowledged" | 0 files (`prefix fingerprint`: 0) |
| previous-base-is-applied-and-live | `:1562` "retries with full arrays when a delta response omits native content" | 0 files (`omits native content`: 0) |
| delivery-disposition-follows-publication | `:1242` "applies a native_messages_delta in place and acks its note deliveries" | 0 files |
| delivery-disposition-follows-publication | `:1505` "nacks initial and retry delivery IDs when the full retry still cannot be applied" | 0 files (`initial and retry`: 0) |
| delivery-disposition-follows-publication | `:2594` "does not dispatch a need_full_sync retry after mutation\|supersession\|clear\|invalidation of the valid first send" | 0 files (`need_full_sync`: 0) |
| captured-input-stays-coherent | the same `need_full_sync` family | 0 files |
| uncertain-send-never-replays-blindly | "retains full-sync recovery after a failed retry until a full request publishes" | 0 files (`full-sync`: 0) |
| bounded-recovery-after-pressure-clears | "charges every existing ordinal entry and ID before copying a warm memo" | 0 files (`warm memo`: 0) |
| bounded-recovery-after-pressure-clears | "forces a full send after a dispatched delta pass is source-declined" | 0 files (`source-declined`: 0) |
| bounded-recovery-after-pressure-clears | "recovers with a full request when byte pressure rejects a full-sync retry" | 0 files |

So of the four witnesses that `previous-base-is-applied-and-live` names, one stands ("preserves the payload identity of kept and returned messages on publication", `rust-mode-transform.test.ts`), and it is a test of identity on publication, not of the record's guarantee. The dated notes at the head of the catalog say in prose that #829 retired the delta channel; the records below them still carry the names, the lines and `Status: active`.

4. The check that the documents name for citations passes over all of it.

```
$ bun scripts/check-doc-anchors.ts HEAD^1 ; echo exit=$?
...
doc anchors: no citation fails (2674 notices)
exit=0
$ grep -c 'rust-mode-transform.ts' <that output>      -> 0
$ grep -c 'transform-edit-responses' <that output>    -> 0
```
11.9 s. Of its 2,674 notices none names the removed file and none names a file of this part.

### Sentences of the documents that these runs contradict

- `docs/properties/AGENTS.md`: "Treat every documented guarantee as a claim under test and verify every `file:line` reference against HEAD." The catalog is not a pinned document (it has no `<!-- line anchors: pinned -->` line), and 27 of its references name a file that HEAD does not hold, so they cannot be verified against it.
- `docs/properties/METHOD.md`, Citations: "`scripts/check-doc-anchors.ts` fails once it finds no definition of the name in the file, also in a document that the change does not touch." It did not fail for a file that is gone with every definition in it, because these citations have the `file:line` form and not the `file#name` form.
- `transform-edit-responses/catalog.md`, `previous-base-is-applied-and-live`, "Existing check": three of its four witnesses.

### What it costs the engineer

The record that states the rule ("Only retained, successfully applied output ... may be advertised or reused as a previous base") gives no path that opens and three test names that match nothing. The engineer finds the code by `rg previous_output_revision packages` (4 files) and not by the catalog, and cannot tell from the record which test would refuse a wrong change. What the tests do refuse is in the seat's table (`OUTSIDE-use-table-1.md`).

### What I would change

- Re-verify `opencode-plugin/transform-edit-responses/catalog.md` at the tip: cite `packages/opencode-plugin/src/hooks/context/transform-session-client.ts#<name>` in the `file#name` form that the anchor check follows, take out the witnesses that stand nowhere, and name the ones that hold each guarantee today (the seat's table gives, for each planted defect, the tests that failed).
- Let `scripts/check-doc-anchors.ts` report a bare `file:line` citation whose file stands nowhere in the tree, at least as a notice with a count in its last line; today its last line reads "no citation fails" beside 183 mentions of a removed file.

### Limits

One host, one commit. A witness counts as standing where its literal words, or the literal parts of a templated name, stand in a test file; a test that was renamed past recognition counts as gone though its body may live on. I checked the names of one part (`transform-edit-responses`) by hand; the counts for `window-protocol` and `fold-authority` (6 and 5 file citations that do not resolve) are the script's and unchecked.

### Added 13:53 UTC: two sentences of the same record that a run contradicts

Record `previous-base-is-applied-and-live` says under "Exercised": "validation of a kept entry's live values against its approved base before advertisement or reuse is not implemented", and under "Existing check": "No test mutates a kept entry's data values or installs a hook on one before reuse." Both are out of date at the tip. I took the validation out (the seat's defect `d04-previous-named-without-live-check`: in `transform-session-client.ts` the block that reads `capturedMessagesUnchanged(previousApplied.values, previousApplied.capture)` ahead of the request and then sets `previousApplied = undefined`, 20 changed lines) and ran `bun run test` in `packages/opencode-plugin` (221.2 s, exit 1, 2 tests failed of 7,808):

```
(fail) recipe application > rejects mutated retained output before request
  rust-mode-transform.test.ts:2724  expect(bodies[1].previous_output_revision).toBeUndefined()   Received: "retained-0"
(fail) bounded transform ownership > keeps checking a previous-output value after passes that keep it
  rust-mode-transform.test.ts:4511  expect(bodies[3]?.previous_output_revision).toBeUndefined()  Received: "out-kept-2"
```

So the tip does validate a kept entry's live values ahead of the request, and two tests mutate a kept value before reuse and refuse a client that skips the check. The record names neither test, and its "Confidence: low" and its open question ("#538 must add guarded previous-output advertisement and reuse, with before-request and during-await value-mutation tests") describe work that the tree already holds.

### Added 14:03 UTC: the same count for the whole tree, by the repository's own reader

`outside/h442/gone-anchors.ts` on the seat's branch takes `findAnchors` from `scripts/check-doc-anchors.ts` (the reader the check itself uses) over every tracked Markdown file at `a90cd67be2` and asks, for each bare `file:line` citation, whether any tracked path is, or ends with, the cited file (1.97 s):

```
bare citations: 40657; of them naming a file that no tracked path ends with: 3071, in 339 documents, of 220 file names
by cited file:
  309  claim_mirror.rs
  238  docs/shm-transport.md
  202  rust-mode-transform.ts
  172  tcp_frame_channel.rs
  150  CONFIGURATION.md
   96  frame_read.rs
by document:
  152  docs/properties/memory-store/_lenses/lens-b-claim-mirror-ledger.md
  130  docs/properties/daemon/interpretation-layer/catalog.md
  123  docs/properties/memory-store/catalog.md
  103  docs/properties/host-runtime/catalog.md
   83  docs/properties/opencode-plugin/transform-edit-responses/catalog.md
```

So 3,071 of 40,657 bare citations (7.6 percent) lead to no file, and the check's last line is "doc anchors: no citation fails (2674 notices)". The reader counts a backticked range that follows a path (`` `:1482-1485` ``) as a citation of that path, which is why it finds 202 for `rust-mode-transform.ts` where a plain search for the name finds 183 under `docs/`. The check reports a deleted file only in the change that deletes it ("cites a file this change deletes", a notice where the document is unchanged), and says nothing in any run after it. A count in the check's last line ("..., 3071 citations name a file that the tree does not hold") would cost one pass over what it already reads.

### Added 15:49 UTC: what the project's records say of it already

`docs/ROADMAP.md` (line 363) holds one entry on these citations: "Line citations in `docs/properties/` conflict on every merge of two branches that touch the same source file. A citation by symbol name would remove that cost." It names the cost at a merge. It does not say that citations lead to files that are gone or that records of Status `active` name witnesses that stand nowhere, and `docs/DECISIONS.md` holds no decision on either (`rg -n -i 'docs/properties|check-doc-anchors' docs/DECISIONS.md docs/ROADMAP.md`: that entry and one line of D24). The prototype commit `14edc676dc` on the seat's branch adds the count to the check's last line: "doc anchors: no citation fails (2674 notices, 3071 citations name a file that the tree does not hold)", 14.0 s against 11.9 s, `bun test ./scripts` 308 passed.
