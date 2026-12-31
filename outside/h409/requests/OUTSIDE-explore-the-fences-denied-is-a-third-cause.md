OUTSIDE explore: the fence's `denied` is a cause that one sentence of the contract and the suite's loader exclude today

## What I need

Nothing. This is an outside seat's finding for the lead. It adds one cost to `OUTSIDE-explore-the-gateway-bound-last-as-the-one-writer.md`, which said that the fence changes no request and no answer: that holds, and two places still have to change with it.

## What I have

Seat h409 (explore, fields; O3.2). Build: the default branch's tip `3e3647d13c`, host x86_64; branch `eid-outside/eid-1/outside-h409-fields`.

**What I did.** I wrote the two shortest wrong schedules of my findings as case files of the suite's own form, each with the answers that the fence gives, so that a ticket would have its first check ready: `outside/h409/cases/a-held-hand-in-is-denied.json` (a gateway `h` bound behind `g` retires `doc-1` and is answered `missing`; the hand-in that `g` held is then `denied`, and a Find names nothing) and `outside/h409/cases/a-held-retire-is-denied.json` (`g` hands in; `h`, bound behind it, retires and hands in again; the `retire` that `g` held is then `denied`, and a Find names the pair). The test `h409_case_files` loads each and runs it on the scripted provider as landed and behind each form of the fence.

**What I saw.** The suite's loader refuses both files before any step runs, on every provider. `cargo test --release --locked -p portable-conformance --test outside_h409 -- --ignored --nocapture h409_case_files`, word for word:

```
H409 case file a-held-hand-in-is-denied: the loader's check Err("step 4: no answer to this `write`, which the binding allows, is Denied")
H409 case file a-held-hand-in-is-denied: landed Fail { step: None, reason: "step 4: no answer to this `write`, which the binding allows, is Denied" }
H409 case file a-held-hand-in-is-denied: fence (from the Bind on false, count anew false) Fail { step: None, reason: "step 4: no answer to this `write`, which the binding allows, is Denied" }
H409 case file a-held-retire-is-denied: the loader's check Err("step 6: no answer to this `write`, which the binding allows, is Denied")
```

(12 lines in all; the four forms of the fence print the same refusal for each file.)

**Where it stands.** Two places hold the rule that a `write` which its binding allows is never `denied`:

- `docs/portable-contract.md`, lines 147 to 152: "A `write` answers `denied` for an unknown handle, for a `write` before Bind and where step 4 fails. That answer is decided from the binding, the operation, the source's name and the form alone, before any record is read ... The section on Write gives one further `denied`, for a binding made while memory is turned off."
- `crates/portable-conformance/src/case.rs`, line 3176, the loader's check of a `write` step: "no answer to this `write`, which the binding {allows}, is {:?}".

The fence's `denied` is a third cause. It keeps what the contract's sentence protects: it is decided before any record is read, and it is the same answer for a key that was written, one that was retired and one that never was. What it reads beside the binding is the binding's own place among the Binds of its memory and principal.

**What it means for a ticket of the fence.** Three files and not one: the provider's rule (in the prototype, `scripted.rs`, +93 -3 lines for all four forms), one clause in the contract's sentence above ("The section on references gives one further `denied`, for a gateway behind which a later one writes"), and the loader's check for a `write` of `host_references` (the loader would take `denied` there as an answer that a binding which allows the `write` can give). I did not change the loader, since it stands in a tree that tickets land, so the two files were not run as case files.

**The same lines without the loader.** `h409_case_lines` sends the lines of the two files by the test's own calls, which no loader weighs. Word for word:

```
H409 case lines (Landed), a held hand-in: gateway 1: retire(revision 1) -> missing(); gateway 0: refer(revision 1, order 1001, fields 1) -> written | Find Some(1)
H409 case lines (Landed), a held retire: gateway 0: refer(revision 1, order 1, fields 1) -> written; gateway 1: retire(revision 1) -> written; gateway 1: refer(revision 1, order 2, fields 1) -> written; gateway 0: retire(revision 1) -> written | Find None
H409 case lines (Fence { at_bind: false, anew: false }), a held hand-in: gateway 1: retire(revision 1) -> missing(); gateway 0: refer(revision 1, order 1001, fields 1) -> denied | Find None
H409 case lines (Fence { at_bind: false, anew: false }), a held retire: gateway 0: refer(revision 1, order 1, fields 1) -> written; gateway 1: retire(revision 1) -> written; gateway 1: refer(revision 1, order 2, fields 1) -> written; gateway 0: retire(revision 1) -> denied | Find Some(1)
```

The fence from the Bind on printed the same two answers. So with the loader's check changed, each file fails on the provider as it landed (at the step that expects `denied`: the landed provider answers `written`, and the Find behind it names the closed record, or nothing of the open one) and passes behind the fence.

**Limits.** I read the loader at the one line that printed the refusal and did not read its other 4,400 lines for a second place that holds the same rule (`suite.rs` may hold it for the run as well).
