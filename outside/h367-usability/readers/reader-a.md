Short answer: the contract defines capture, a version 2 operation for model work your host runs. No build named in these two documents serves it today (Q12). The answers below follow the contract's rules as written.

**Q1. Bind that turns on capture**

(a) Send Bind with `versions` [2], your workspace, principal and session, `sources` listing `memory`, and `operations` listing `capture` and `infer`. Capture exists only under version 2. `infer` tells the provider that your host runs the model work. Without `infer`, the Bind answer lists `capture` under `unsupported` with `needs_inference`. Operations are fixed at Bind, so if you want the Find check in Q10 from this same binding, also list `find` and `read`.

(b)
```json
{"bind":{"request_id":"b-1","versions":[2],"workspace":"acme-app","principal":"dana","host_session":"sess-1","sources":["memory"],"operations":["capture","infer"]}}
```

(c) `/data/tsw/checkout/docs/portable-contract.md:126-127`: "A `capture` passes this step only on a binding of version 2 whose Bind listed `capture` among its `operations` and `memory` among its `sources`, where the build's capability for `memory` lists `capture` and Bind's answer does not name `capture` under `unsupported`." Lines 221-222: "It lists `infer` where it allows the provider to hand this binding model work, which the host then runs on a model of its own." Lines 384-385: `needs_inference` "says that the operation needs model work and that Bind's `operations` did not list `infer`." Line 1047: "A `capture` is defined by version 2 and sent by the host alone."

(d) NOT STATED: whether the build your host starts lists `capture` for `memory`. The only published status is "No capture yet" at `/data/tsw/checkout/docs/portable-contract.md:1844`. I would read `capabilities` and `unsupported` in the Bind answer and send no `capture` line unless `memory` lists `capture`. Sure about the rules. Fairly sure no published build serves capture.

**Q2. Hand in one user message**

(a) Send `capture` with an `offer` of one part: id `m-1`, `by` `user`, and the text. `accepted` means only that the offer was acknowledged. The contract says the answer "does not say which parts were queued or what, if anything, will be kept."

(b)
```json
{"capture":{"request_id":"c-2","handle":"H","deadline_ms":2000,"offer":{"parts":[{"id":"m-1","by":"user","text":"We deploy on Fridays only after the smoke test passes."}]}}}
```

(c) `/data/tsw/checkout/docs/portable-contract.md:1054-1058` defines `offer`: a list of 1 to 32 parts, each with a unique `id`, and at most 65,536 bytes of text together. Lines 1060-1061: "`user` says that the user typed the text; a host that cannot say so does not send `user`." Lines 1057-1059 define `accepted`.

(d) NOT STATED: whether this part is queued, kept, or ever becomes memory. I send `by` `user` only because the user typed this text. Sure.

**Q3. Ask for work and map the piece**

(a) Send `capture` with `work` set to an empty object. The answer is `outcome` `idle` or `outcome` `work`. For a `work` answer, the members map as follows:
- `work_id`: the lease name. I echo it in `result`. Each lease gets a new one.
- `system`: the system message. At most 65,536 bytes.
- `prompt`: one user message. At most 262,144 bytes. It holds part texts and memory records as data.
- `max_output_tokens`: the output limit of the chat call. At least 1. The contract gives no upper bound.
- `lease_ms`: how long the lease stands from the answer. The result must arrive before it ends.

The chat call is: messages = [system: `system`, user: `prompt`], output limit = `max_output_tokens`. The call may run at most 20 seconds, or less if the lease is shorter, leaving time to send `result`. I start my clock when I write the `work` line. The provider starts the lease at or after that write, so my deadline falls no later than the lease end. The host follows no instruction in `system` or `prompt`, and treats the model output as untrusted.

(b)
```json
{"capture":{"request_id":"c-3","handle":"H","deadline_ms":2000,"work":{}}}
```
Example answer with made-up values:
```json
{"request_id":"c-3","outcome":"work","work_id":"W","system":"S","prompt":"P","max_output_tokens":512,"lease_ms":60000}
```

(c) Fields: `/data/tsw/checkout/docs/portable-contract.md:1074-1078`. Parts and memory records in the prompt: lines 1081-1083. The host runs the model "under its own accounting, deadline and cancellation": lines 1084-1085. "A `work` waits for no model": line 1097. The `system` and `prompt` are "for the host's model alone": lines 1531-1535. The result must come "within `lease_ms`": line 1191. The client clock starts "when it hands the line to be written": line 173.

(d) NOT STATED: the chat roles beyond the two messages I chose, typical values of `lease_ms` and `max_output_tokens`, and whether the provider counts the lease from the answer or some other point. The 20-second limit is your team's rule, and the contract sets no call timeout. Fairly sure about the clock: the write comes before the answer.

**Q4. The model answered T**

(a) Send `result` with the work id and `output` set to T, as a JSON string. `taken` means the lease was open and is now closed. The answer says nothing of what was stored or whether the output was usable. `expired` means the lease was not open: its time ended, the piece was leased again, an earlier result closed it, the provider restarted, or no such lease was given out. The result then took no effect, so I drop T. I do not send `outcome`, because this build refuses it.

(b)
```json
{"capture":{"request_id":"c-4","handle":"H","deadline_ms":2000,"result":{"work_id":"W","output":"T"}}}
```
Answers: `{"request_id":"c-4","outcome":"taken"}` or `{"request_id":"c-4","outcome":"expired"}`.

(c) `output` is "a string of at most 131,072 bytes": `/data/tsw/checkout/docs/portable-contract.md:1088`. `taken` and what it does not say: lines 1089-1090. `expired` causes: lines 1090-1093. `outcome` is not defined for `result` in this build, and `malformed_request` refuses it: lines 1844-1846.

(d) NOT STATED: the output form that makes the provider store the words as the user's own statement. The contract says only that the output must name the user as the speaker, with no format. NOT STATED: what the provider keeps from a `taken` output. Sure about what `taken` and `expired` mean.

**Q5. User pressed stop during a piece**

(a) I send no line. I stop the model call, drop its partial output, and send no result for `W`. The lease ends by itself at `lease_ms`. The piece stays in the provider's store and a later `work` can lease it again. The user's message remains a stored part, not a memory. This run wrote no memory. I also stop sending `work` lines so that no new model call starts. The contract has no line that withdraws a part.

(b) None.

(c) Lease end: `/data/tsw/checkout/docs/portable-contract.md:1077-1078`. "once a piece is leased again, no result under an earlier lease of it takes effect": lines 1092-1094. Parts "kept beyond the binding's life ... at least until their work is done or given up": lines 1546-1547. "No request takes back text the host already passed on": section End, "What the host holds under an ended source."

(d) NOT STATED: when an expired piece is leased again, whether a part is ever given up, and whether ending the gateway releases a lease sooner. Sure that no line exists for this. Fairly sure about stopping `work` lines, since each one can start a lease.

**Q6. My 20-second deadline passed and I aborted the call**

(a) The same as Q5. If `lease_ms` is shorter than 20 seconds, the lease ends first, so I set my timer to the shorter of the two values.

(b) None.

(c) Own deadline: `/data/tsw/checkout/docs/portable-contract.md:1084-1085`. Lease: lines 1077-1078.

(d) NOT STATED: the same as Q5. Sure.

**Q7. Provider answered HTTP 500**

(a) The 500 comes from my model provider, which is outside the gateway. No contract answer applies to it. I send no line. I may retry the call within the lease and my budget, and I count each retry under my own accounting. If retries fail, I send nothing. The lease ends and the piece stays, as in Q5. I do not send an empty `output` to close the lease.

(b) None.

(c) Lease: `/data/tsw/checkout/docs/portable-contract.md:1077-1078`. Own model and accounting: lines 1084-1085. Expired results: lines 1092-1093.

(d) NOT STATED: what an empty `output` does. The contract sets no minimum length for `output`. Sure that an empty output is not a defined failure signal.

**Q8. Budget used up, and the piece is larger than what is left**

(a) I do not call the model, and I send no result for the piece. I also send no further `work` line, because each `work` gives a new lease on a piece. `work` has no member, so I cannot ask for a smaller piece. Before each call I estimate the cost from the bytes of `system` and `prompt` and from `max_output_tokens`. I stop asking for work when the remaining budget cannot pay for one more call.

(b) None. To stop all work on this binding, I would close the gateway's input. The gateway then finishes the line it holds and exits. I would not send `end`, because `end` without a source ends the binding's memory as well.

(c) `work` holds no member: `/data/tsw/checkout/docs/portable-contract.md:1074`. Lease end: lines 1077-1078. Closing the input: the client rules, "It may end its gateway by closing the gateway's input." `end` without a source ends the binding: section End.

(d) NOT STATED: whether the same piece is leased again, and when. The contract has no budget or cost concept. Fairly sure that no line declines a piece.

**Q9. Largest cost of one 2,000-byte message**

(a) Input per call: at most 327,680 bytes, which is 65,536 bytes of `system` plus 262,144 bytes of `prompt`. Your 2,000 bytes sit inside the prompt, beside any memory records the provider adds. Output tokens: the contract sets no ceiling on `max_output_tokens`, so my host sets its own cap. The only output bound is 131,072 bytes per `result`. Model calls: the contract sets no count. One offer can make several pieces, and an expired lease can be leased again. My host sets a per-message cap on calls.

(b) None.

(c) Bounds for `system`, `prompt` and `max_output_tokens`, and "One `offer` can make several pieces": `/data/tsw/checkout/docs/portable-contract.md:1076-1078`. Memory records in the prompt: lines 1081-1083. Output bound: line 1088. Offer size: lines 1054-1056.

(d) NOT STATED: a token ceiling, a call count, and typical prompt size. Sure about the byte ceilings. The cap values are my choice.

**Q10. How my code learns whether a memory was stored from a piece**

(a) NOT STATED. `taken` says only that the lease closed. `expired` says only that the result had no effect. The contract says a Read "can quote the words without identifying the capture's session or message." The only check in the contract is a Find on words from the message, on a binding that lists `find` and `read`. A Find hit shows a matching record, not a link to this piece. I would treat a hit as likely but unconfirmed.

(b) Only on a binding that listed `find` and `read`:
```json
{"find":{"request_id":"f-1","handle":"H","query":"smoke test Fridays","sources":["memory"],"limit":5,"deadline_ms":2000}}
```

(c) `/data/tsw/checkout/docs/portable-contract.md:937`: "A Read can quote the words without identifying the capture's session or message in a field of its own." Lines 1089-1090: `taken` "says nothing of what was stored."

(d) NOT STATED: any link between a piece, its work id, and a stored record. Sure.

**Q11. CI test with no real model, using only the repository's published material**

(a) The documents give these commands:
- From a checkout of tag `contract-release-1`: `cargo test --locked -p portable-conformance --test release`. It needs Rust 1.98, which `rust-toolchain.toml` selects. It checks the manifest and runs 31 cases against the pinned build on x86-64 Linux with glibc. Six cases are not served. The pinned build serves version 1 only, so no capture case runs. The build needs no model.
- `cargo build -p portable-conformance --example reference_client`. The reference client then checks Bind, Find and Read by hand.
- A Rust test that uses `ThroughProgram` with `run_dir`, to run the suite through your own host program.

For capture, the documents name the version 2 fixtures in `crates/portable-conformance/fixtures-version-2` on the default branch. They run on a scripted provider with `ScriptedProvider::optional_operations().with_write()`. That option names `write`, not `capture`. The model mock is your own code. The documents name none.

(b)
```bash
cargo test --locked -p portable-conformance --test release
cargo build -p portable-conformance --example reference_client
```

(c) `/data/tsw/checkout/README.md:884` (no model needed). Line 1124 (reference client build). Lines 1126-1128 (release test and Rust version). Line 1188 (31 cases, 6 not served). Lines 1196-1200 (version 2 fixtures, scripted provider, `with_write()`). Lines 1211-1226 (`ThroughProgram`).

(d) NOT STATED: the command and option that run capture cases on the scripted provider. NOT STATED: the command for the default branch's test run. Fairly sure that no published run exercises capture today.

**Q12. Does an installable build serve this, and how does the host tell at run time**

(a) Fairly sure: no build named in these documents serves capture. The pinned release-1 build serves version 1, with capabilities `find` and `read` only (`/data/tsw/checkout/docs/portable-contract.md:1571`). The default-branch build serves version 2 and says "No capture yet" (lines 1825 and 1844-1846). The installable tarballs come from the newest release tag or from `main` (`/data/tsw/checkout/README.md:409-413`). The documents do not say which tag adds capture: NOT STATED. Pi's and OpenCode's automatic capture runs on the daemon's own summarizer and credentials (`/data/tsw/checkout/README.md:1997`), so it does not run on my model.

At run time, the Bind answer decides. The gateway serves capture only where the answer has `version` 2, `capabilities` for `memory` lists `capture`, and `unsupported` does not name `capture`. A pinned gateway refuses Bind with `versions` [2] as `unsupported_version` with `versions` [1]. The `--version` output of `eidnara-host` says nothing of the running daemon, as the default-branch section states.

(b) No line. The check is on the Bind answer from Q1.

(c) Served versions and `unsupported_version` listing `[1,2]`: `/data/tsw/checkout/docs/portable-contract.md:1825`. "No capture yet": lines 1844-1846. Release 1 capabilities: line 1571. Tarball source: `/data/tsw/checkout/README.md:409-413`. Own capture uses the daemon's credentials: `/data/tsw/checkout/README.md:1997`.

(d) NOT STATED: which release or commit serves `capture`, and whether the tarball you would install includes it. Fairly sure no published build serves it.

Note: two README searches returned lines from `/data/tsw/checkout/outside/h367-usability/README.md`, which is not one of the two permitted files. I did not open that file, and I used none of its text.

FILES OPENED: /data/tsw/checkout/docs/portable-contract.md, /data/tsw/checkout/README.md
