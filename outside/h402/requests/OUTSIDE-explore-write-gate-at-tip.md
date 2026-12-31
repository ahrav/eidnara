OUTSIDE explore: the write of a transient answer is taken in 60 of 96 beginnings of a history, each where the daemon was not shown the request whole, and its words then stand in five places

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h402 (explore, system), for the source's statement O3.3, its second and third parts ("a path that needs persistence reports unsupported use, and incompatible retention is rejected before capture"). Build: the default branch at `97144c3e11`, host x86_64 (`uname -m`), the daemon's own in-process harness (debug build, Pi's rows, the tree's fake summarizer), no real harness. The tests are on `eid-outside/eid-1/outside-h402-system` at `fd9befce0d`, file `crates/daemon/src/outside_h402_tests.rs`.

**What I did.** One test plays every history of three requests. A request is shown to the daemon in one of three ways: a pass over the array to its end (`Whole`), no pass at all, as where a plugin fails open (`Not`), or a pass over a window that ends one exchange ahead of the array's end with `suffix_follows: true`, as at the window cap (`Cut`). The step that answers it says something, calls the listed tool `vault`, calls a tool that is not listed, or breaks off with the provider's error. That is 1,152 histories and 314 distinct beginnings (a beginning is the requests so far and how the present one was shown). At each beginning the test asks the daemon, by a `kernel.commit` with `preview: true` under the source kind `assistant`, whether a write of the memory tool by the step under way is refused with `unsupported_retention`; a preview writes nothing and is refused there as its commit is (`docs/host-wire-protocol.md` 7.21). The expected answer comes from a reference that reads the documents alone (README, Configuration; the wire document's paragraph "The first assistant answer to a request that carries a transient tool result is transient as a whole"): a listed tool's result waits until a step of the model ends behind it; a step that broke off and what the person types change nothing; the step under way is a transient answer where a result waits at the end of the request's array.

**The command and what I saw**, word for word:

```
cargo nextest run --profile ci -p daemon --lib --locked outside_h402 --no-capture
h402 verdicts: {
    Whole: Verdicts { answer_refused: 32, answer_taken: 0, other_refused: 0, other_taken: 73, },
    Not: Verdicts { answer_refused: 4, answer_taken: 28, other_refused: 4, other_taken: 69, },
    Cut: Verdicts { answer_refused: 0, answer_taken: 32, other_refused: 0, other_taken: 72, },
}
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 4996 filtered out; finished in 98.37s
```

(the three structs stand on five lines each in the record, `~/research/outside/runs/tip-gate-3-requests.nextest.log`). The first wrong verdicts that the test names:

```
"[(Whole, CallsListed)] then Not: an answer true, refused false",
"[(Whole, Says), (Whole, CallsListed)] then Cut: an answer true, refused false",
"[(Whole, CallsListed), (Whole, Says)] then Not: an answer false, refused true",
"[(Whole, CallsListed), (Whole, CallsOther)] then Not: an answer false, refused true",
```

| What the daemon was shown of the request | Writes of a transient answer: refused / taken | Writes of another step: refused / taken |
|---|---|---|
| the array whole | 32 / 0 | 0 / 73 |
| nothing (no pass reached it) | 4 / 28 | 4 / 69 |
| a window that the array goes on behind | 0 / 32 | 0 / 72 |
| all 314 | 36 / 60 | 4 / 214 |

So the gate is exact where the daemon was shown the request whole (105 of 105), and where it was not, it takes 60 of 64 writes of a transient answer. The 4 that it refuses there, and the 4 writes of another step that it refuses, are one cause: the wait of an older request that still stands in the session's state.

**The words.** A second test makes the write itself, of the memory tool and of the note tool, in the step that answers a listed tool's result, once for each way, and searches every file and cell under the data root for the words (`found_below`, the tree's own scan):

```
Whole: ( true, true, {}, ),
Not: ( false, false, {
    "data/eidnara/context/store.db-wal: the words",
    "data/eidnara/context/store.db:changefeed.full_row_snapshot: the words",
    "data/eidnara/context/store.db:notes.content: the words",
    "kernel/kernel.sqlite-wal: the words",
    "kernel/kernel.sqlite:decisions.decision_payload: the words", }, ),
Cut: ( false, false, { the same five }, ),
```

(`true, true` reads: the memory write refused, the note write refused; record `~/research/outside/runs/tip-words.nextest.log`.) Where the request was shown whole, both writes are refused and the words stand in 0 places; in the two other ways both are taken and the words stand in 5 places.

**Where it stands in the code.** Both writes ask `HandlerCore::transient_result_waits` (`crates/daemon/src/lib.rs:8409`; asked at `crates/daemon/src/kernel_routes/commit.rs:1624` and at `crates/daemon/src/lib.rs:15495`), which reads `step_answers` (`crates/daemon/src/transient.rs:490`) from `ModuleMeta::transient_behind`. That member is written by a committed pass alone (`apply_ingress_scalars`, `crates/daemon/src/transform.rs:7693`, from `stored_wait`), and with a `+` behind it where `suffix_follows` was set, which `step_answers` reads as "does not know" and takes. So the judgment is a snapshot of the newest window that the daemon committed: it names neither the step that writes nor the request which that step answers. Both ways are reachable from a harness: the session client fails open and serves the request as the harness made it where a pass does not come back (`packages/opencode-plugin/src/hooks/context/transform-session-client.ts`, "The fail-open fallback reads the same capture"), and it sends `suffixFollows: end < hostLength` (line 2758) where the window reaches its cap of 800 blocks or 32 MiB (`docs/host-wire-protocol.md`, the window rules of 7.10).

**For the statement O3.3.** Each of the 60 is a case in which the statement's third part was not met: a retention that the person's configuration rules out was not rejected before capture, and the second test shows the capture (5 places for the two writes). No sentence of the documents is contradicted by the 60: the README says "A memory or a note that the model writes inside that answer is refused, but Eidnara can take one where it has not seen the result yet or where later messages already followed it", and 7.21 says "A result that no committed pass has shown the daemon refuses nothing". One sentence is contradicted by the other 4: the refusal tells the agent "answer first, then make the write in a later turn" (`REFUSED_WRITE`, `crates/daemon/src/transient.rs`), and in `[(Whole, CallsListed), (Whole, Says)] then Not` the answer was given in the step before and the later turn's write is refused in the same words, for as long as no pass reaches the daemon.

**What the built system suggests.** It judges three roads by three rules. A fragment of `memory.capture` is held until a pass has shown its own message durable. `todo_state.set` names its `owner_message_id`, stores nothing on a route with a listed tool, and the list is read back from a later window. A memory or note write names nothing and is judged by the snapshot. And where the session's state cannot be read, the same gate already refuses ("A state that cannot be read may hide a result that waits", the tree's own test), while a request that it was never shown is taken. What I would change: the write names what its host has shown the daemon of the request that its step answers, and the daemon refuses where that is not what it holds. The prototype and its count in the same 314 beginnings follow in a request of their own.

**Limits.** One harness's rows (Pi), a debug build, histories of at most three requests, one listed and one unlisted tool, one result a step. A `Cut` window ends one exchange ahead of the array's end; a real one ends 800 blocks or 32 MiB behind its start. No real Pi or OpenCode ran, so how often a pass fails open or a window is cut in a person's day is not measured here.
