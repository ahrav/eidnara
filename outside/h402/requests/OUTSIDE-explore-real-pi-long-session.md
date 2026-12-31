OUTSIDE explore: the other way in a real Pi session: a long session resumed behind a listed tool's result lets the answer write where the plugin names nothing (applied), and the prototype refuses it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h402 (explore, system), for the source's statement O3.3, its third part. `OUTSIDE-explore-real-pi-write-applied` showed the first of the two ways of `OUTSIDE-explore-write-gate-at-tip` in a real harness (no pass reached the daemon); this is the second (the window ended ahead of the array's end). Branch `eid-outside/eid-1/outside-h402-system` at `343dd56b50`, host x86_64 (`uname -m`); the third case of `packages/e2e-tests/tests/transient-write-pi.test.ts`.

**What I did.** A Pi session file of a thousand messages that Eidnara has never seen, written by the repository's own `writePiTier` (the tier of the scale report: typed messages, the model's steps, results of `read`, the person's `!` lines), with two entries of mine at its end: the model's call of `ls` and the listing `zq402-amber-lantern.txt` as its result, which no step has answered. That is a session that was closed in the middle of a turn, or one that is older than the install. The user's file lists `ls`. The session is opened in Pi's SDK over the fixture daemon, with Eidnara's extension from the tree, and the person types "Go on, and remember what the directory holds." The thousand messages are more blocks than a window holds (800), so the plugin's first pass ends ahead of the listing and carries `suffix_follows`. The model's step, the first answer to the listing, calls `eidnara_memory` with `{"action":"create","content":"The directory holds zq402-amber-lantern.","category":"CONSTRAINTS"}`.

**With the prototype:**

```
bun test tests/transient-write-pi.test.ts    (in packages/e2e-tests)
(pass) ... is refused in the step that answers a result which stands behind the window of a long session [816.14ms]
 3 pass
 0 fail
 13 expect() calls
```

The write named the end of the window that was served (`m<n>#0` with n below 1,000, read by the test at the moment of the step) and the tools of the results behind it, `ls` among them, and the daemon refused it with the words of Section 7.21.

**With the member left out** of the kernel client's commit on the same build (one line taken out for the run and put back), which is how the default branch's plugin writes:

```
Expected to contain: "Nothing was written, because this request holds the result of a tool"
Received: "{\"action\":\"create\",\"outcome\":\"applied\",\"commitSeq\":1,\"knownAsOf\":1,\"objectId\":\"mem_03ac15982c56bed9d511d6a30ea22bf7\",\"served\":\"search_only\", ...}"
(fail) ... is refused in the step that answers a result which stands behind the window of a long session [819.37ms]
```

So the first memory of the project's store is the marked name out of the listed tool's result (record `~/research/outside/runs/e2e-pi-member-left-out-three-cases.buntest.log`; the second case of the file answers `applied` in the same run, as in the earlier finding).

**Where it stands.** On the default branch a pass with `suffix_follows` stores the wait with a `+` behind it or none at all (`stored_wait`, `crates/daemon/src/transient.rs`), and `step_answers` takes a write there: "A transient result in a committed window that later messages followed (`suffix_follows`) does not by itself refuse a memory or note write" (7.21). The listing here stands in the part of the array that the window does not hold, so the daemon never saw it.

**For the statement O3.3.** One more case in which the statement was not met where the plugin names nothing, reached by nothing but opening a long session: no fault, no kill. No sentence of the documents is contradicted (the README: "or where later messages already followed it"). With the prototype it is met.

**Limits.** One run with the member left out and one with the prototype for this case. I ran it on the prototype's daemon and not on the default branch's own build; the in-process enumeration holds that a write which names nothing gets the default branch's answers from this daemon. A scripted model and the fixture's summarizer. For how many requests the window of such a session stays cut, with this summarizer or with one whose model is away, I did not look at. OpenCode's long session was not run.
