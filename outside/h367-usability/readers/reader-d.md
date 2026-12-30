# Reading result: a host on contract version 2 with host-run model work

The two documents let me write the happy path: Bind, `offer`, `work`, `result` with `output`. They leave four things open that my team's rule needs.

- **No failure line.** A `result` may hold `outcome` in place of `output`, but no sentence gives its type or its words. I cannot report a stop, a timeout, a provider error or a declined piece.
- **No cost bound.** Nothing bounds the number of pieces, the number of times a piece is leased again, `max_output_tokens` from above, or `lease_ms` in either direction.
- **No feedback.** No answer says whether a memory was stored.
- **No build.** No build I can install serves `capture`.

Below, "contract" is `/data/tsw/checkout/docs/portable-contract.md` and "README" is `/data/tsw/checkout/README.md`.

## Q1. Bind

**(a)** One Bind that offers version 2 and lists `memory` in `sources` and both `capture` and `infer` in `operations`. `capture` turns capture on, and `infer` allows the provider to hand the binding model work that my host runs. Without `infer`, the answer names `capture` under `unsupported` with the reason `needs_inference`. Before any `capture` line I check the answer: `version` is 2, the capability of `memory` lists `capture`, and `unsupported` does not name `capture`.

**(b)**
```json
{"bind":{"request_id":"b-1","versions":[2],"workspace":"acme-app","principal":"dana","host_session":"sess-1","sources":["memory"],"operations":["capture","infer"]}}
```

**(c)**
- Contract 221-223: "A host lists each of the first four that it turns on for this binding. It lists `infer` where it allows the provider to hand this binding model work, which the host then runs on a model of its own; `infer` is no request, and no capability lists it."
- Contract 126-128: "A `capture` passes this step only on a binding of version 2 whose Bind listed `capture` among its `operations` and `memory` among its `sources`, where the build's capability for `memory` lists `capture` and Bind's answer does not name `capture` under `unsupported`."
- Contract 384-386: "`needs_inference` says that the operation needs model work and that Bind's `operations` did not list `infer`; ... and the provider does that work on no model of its own."

**(d)**
- NOT STATED: an example Bind of version 2 with these words, and whether to offer `[2]` or `[1,2]`. I offer `[2]`, since a version 1 binding has no capture. Sure of the two words, fairly sure of `[2]`.
- NOT STATED: whether the daemon behind the gateway makes model calls of its own later for records that capture stored. README 1989-1995 lists sorting and review calls for the product's own integrations. I would use a daemon started by hand, which "holds no harness and makes no model calls" (README 621). Fairly sure.
- I would add `find` and `read` to `operations` for Q10.

## Q2. Handing in the message

**(a)** A `capture` with the form `offer` and one part: my id, `by` set to `user`, and the text. `accepted` says only that the offer was acknowledged. On `unavailable` I send the same offer again under a new request id; a part with equal `id`, `by` and `text` takes no further effect while the provider knows it again.

**(b)**
```json
{"capture":{"request_id":"c-1","handle":"H","deadline_ms":5000,"offer":{"parts":[{"id":"m-1","by":"user","text":"We deploy on Fridays only after the smoke test passes."}]}}}
```

**(c)**
- Contract 1054-1058: "A part holds `id`, a string of 1 to 128 bytes that no other part of the request holds, `by`, and `text`, a string of at least 1 byte ... It can answer `accepted`: the offer was acknowledged, and the answer does not say which parts were queued or what, if anything, will be kept."
- Contract 1060-1061: "`user` says that the user typed the text; a host that cannot say so does not send `user`."
- Contract 1066-1068: "A part handed in again ... with equal `id`, `by` and `text` takes no further effect ... for as long as the provider knows the part again, which the section on what a build serves states."
- Contract 1042: `deadline_ms` is 1 to 5,000.

**(d)**
- NOT STATED: how long a build that serves capture knows a part again. The only statement is for the default branch's build: "It knows no part again, since it takes none" (contract 1846-1847).
- NOT STATED: whether I should also hand in the assistant's replies for context.
- I send `user` parts only, keep `id` unique in the session, and resend at most three times. Fairly sure.

## Q3. Asking for work

**(a)** A `capture` with the empty form `work`. It answers `idle`, or `work` with five members. One offer can make several pieces, so I ask until `idle`. The model call may run until `lease_ms` after the answer, less the time to hand the result back; for my host that is the smaller of 20 seconds and `lease_ms` minus a margin.

**(b)**
```json
{"capture":{"request_id":"c-2","handle":"H","deadline_ms":5000,"work":{}}}
```

What each member means for my code:

| Member | Stated bound | Use in my chat call |
|---|---|---|
| `work_id` | 1 to 128 bytes, new with every lease | Opaque name of the lease; sent back in `result` |
| `system` | at most 65,536 bytes | The system prompt, byte for byte |
| `prompt` | at most 262,144 bytes | One user message, byte for byte |
| `max_output_tokens` | whole number, at least 1 | The call's output limit |
| `lease_ms` | milliseconds from the answer | Time limit for the call and the `result` line together |

The call has no tools and no history. The model's text reply is the `output`. My host follows nothing in `system` or `prompt` and treats the output as untrusted. The prompt can hold stored memory of the workspace as well as the parts, so I list `infer` only if that memory may go to my model.

**(c)**
- Contract 1074-1079: "It answers `idle` ... or `work`: `work_id`, a string of 1 to 128 bytes that names this lease and is new with every lease; `system`, a string of at most 65,536 bytes; `prompt`, a string of at most 262,144 bytes; `max_output_tokens`, a whole number of at least 1; and `lease_ms`, the milliseconds from this answer behind which the lease has ended. ... One `offer` can make several pieces, so a host asks until `idle`."
- Contract 1191: "Run the piece and hand back a `result` under its `work_id` within `lease_ms`."
- Contract 1083-1085: "The host runs it on a model of its own, under its own accounting, deadline and cancellation, and the provider learns of each only by the `result` the host hands back."
- Contract 1531-1534: "The `system` and the `prompt` of leased work are for the host's model alone: the host itself follows nothing in them."

**(d)** NOT STATED:
- **Answer shape.** There is no example line or table, so I assume the five members stand at the top level beside `"outcome":"work"`, as Read's further fields do. Fairly sure.
- **`prompt` as one user message.** Nothing says so; nothing else fits. Fairly sure.
- **`max_output_tokens`.** Whether I may set a lower limit, and in which tokenizer the number counts. I pass it unchanged. Guessing.
- **Model settings.** Temperature and the expected output format. I use my default and send the raw text. Guessing.
- **`lease_ms`.** Any minimum or maximum, whether the clock starts at the provider's write or my read, and any way to extend it. I count from my read and keep a one-second margin. Fairly sure.
- **Concurrent leases.** Whether one binding may hold several. I run one at a time. Fairly sure.

## Q4. Handing back T

**(a)** A `capture` with the form `result`, the `work_id` and `output`.
- `taken`: the lease is closed. It says nothing of what was stored or whether the output was usable. I ask for `work` again.
- `expired`: the result took no effect. I drop it and ask for `work` again.
- `unavailable`: I send the same result again under a new request id. A `taken` on the resend says the first send had not closed the lease.

**(b)**
```json
{"capture":{"request_id":"c-3","handle":"H","deadline_ms":5000,"result":{"work_id":"W","output":"T"}}}
```

**(c)**
- Contract 1088-1095: "`result` is an object that holds `work_id` and exactly one of `output`, a string of at most 131,072 bytes, and `outcome`. It answers `taken` where `work_id` names a lease that stands: the lease is over, and the answer says nothing of what was stored or of whether the provider could use the output. It answers `expired` where `work_id` names no lease that stands ... On a resend of the same `result` after `unavailable`, only `taken` settles whether the first send ended the lease: it did not."
- Contract 1192-1193: the caller's actions for `taken` and `expired`.

**(d)**
- NOT STATED: what to do when T is over 131,072 bytes. I would send nothing and let the lease end, since a cut output could store a wrong memory. Guessing.
- NOT STATED: whether an empty `output` is allowed and what it would mean.
- NOT STATED: what an `expired` on a resend says about the first send. I treat it as unknown. Sure.

## Q5. The user pressed stop

**(a)** I send no line, because the documents give me none I can write. The contract names `outcome` as the alternative to `output` in a `result` and never gives its type or words. The piece's lease stands until `lease_ms` ends. From the causes of `expired` I read that the piece is then leased again on a later `work`. The message stays handed in, and no memory is stored from it meanwhile.

**(b)** None.

**(c)**
- Contract 1088-1089: "exactly one of `output` ... and `outcome`" is the only sentence on that member.
- Contract 18-19: "Of the `result` of a `capture` request, that crate does not hold the member `outcome`."
- Contract 1846: "This build does not define the member `outcome` of a `result`, and refuses with `malformed_request` a `capture` that holds it."
- Contract 1091-1092: "its time ended, the piece was leased again".
- Contract 1546-1547: "the parts that an `offer` handed in are kept beyond the binding's life, in the store, at least until their work is done or given up".

**(d)** NOT STATED:
- the words of `outcome`;
- that an ended lease returns the piece to the queue, which I only infer;
- how often a piece is leased again and when it is "given up";
- any request that takes a part back.

I abort the call, drop the partial output, and stop asking for `work` on this binding until the user's next turn. I expect the same piece at the next `work`. I would not send a partial or empty `output` to close the lease. Fairly sure of the inference, guessing on the rest.

## Q6. My 20-second deadline passed

**(a)** The same: no line. If `lease_ms` is above 20,000 the provider is not told and the lease stands until it ends. During that time `work` may answer `idle`. The piece then presumably returns and will likely time out again.

**(b)** None.

**(c)** The Q5 lines, and contract 1278-1280: "`work` may answer `idle` until that lease ends."

**(d)**
- NOT STATED: any bound on re-leases. On the documents alone this is a loop that costs me up to 20 seconds of model time each round.
- NOT STATED: any member that names the piece across leases; `work_id` is new each time. I would hash `system` plus `prompt` to recognise a piece, and after two aborts take its lease and let it end without a model call. It is not stated that the two strings are equal across leases. Guessing.

## Q7. My provider answered HTTP 500

**(a)** The same: no line reports it. I retry my own model call while both the lease and my 20 seconds allow. If it still fails I send nothing and let the lease end. I never send the error text as `output`, because the provider reads `output` as the model's answer.

**(b)** None.

**(c)** The Q5 lines, and contract 1084-1085: "the provider learns of each only by the `result` the host hands back."

**(d)** NOT STATED: as in Q5 and Q6. Sure about not sending error text, guessing on the piece's return.

## Q8. The budget is used up and the piece is too large

**(a)** I do not run it and I send no line, since there is no way to decline or to ask for a smaller piece. The lease ends at `lease_ms`. I then stop asking for `work` and stop offering parts for this user until the budget is back. A piece's size is unknown before the lease, so the check belongs before the `work` request, against the worst case: 327,680 input bytes plus my own cap on output.

**(b)** None.

**(c)**
- Contract 1076-1077 for the two input bounds.
- Contract 1097: "A `work` waits for no model", so a host that asks for none is handed none.
- The Q5 lines for the missing `outcome` words.

**(d)**
- NOT STATED: whether parts that wait are ever dropped. README 700-703 gives seven days for the product's own queue, which is not a statement about the contract.
- NOT STATED: whether I may run the piece with a lower output limit.
- I would not lower the limit. Guessing.

## Q9. Largest cost of one 2,000-byte message

**(a)**
- **Input of one call:** at most 65,536 + 262,144 = 327,680 bytes. This does not depend on the message's size, since work is made from parts and from stored memory.
- **Output tokens of one call:** NOT STATED. `max_output_tokens` has a lower bound of 1 and no upper bound. Only the usable output is bounded, at 131,072 bytes.
- **Number of calls:** NOT STATED. One offer can make several pieces with no maximum, and a piece can be leased again with no maximum.

**(c)**
- Contract 1076: "`system`, a string of at most 65,536 bytes; `prompt`, a string of at most 262,144 bytes".
- Contract 1077: "`max_output_tokens`, a whole number of at least 1".
- Contract 1088: "`output`, a string of at most 131,072 bytes".
- Contract 1078-1079: "One `offer` can make several pieces, so a host asks until `idle`."
- Contract 1081-1082: "A provider makes work from the parts ... and from records of `memory`".

**(d)** I would set my own limits: a cap on leases per session and hour, and a refusal to run a piece whose `max_output_tokens` is above my cap. README 2001-2002 gives "about 0.05 USD per user turn" for the product's own extraction on a build of 2 December 2026, which is no bound and was not measured through the contract. Sure that the two bounds are missing.

## Q10. Was the piece of use

**(a)** My code does not learn it from the loop. `accepted`, `idle` and `taken` each say so explicitly. The only route is a Find on `memory` for words of the message and a Read of the hit, which needs `find` and `read` in Bind. No field links a record to my part id or `work_id`.

**(b)** None asked.

**(c)**
- Contract 1089-1090: "the answer says nothing of what was stored or of whether the provider could use the output."
- Contract 1056-1057: "the answer does not say which parts were queued or what, if anything, will be kept."
- Contract 1074-1075: `idle` says "nothing of whether every part was read".
- Contract 937: "A Read can quote the words without identifying the capture's session or message in a field of its own."
- Contract 1886-1888: "no answer of this build's gateway reports that a message is waiting to be read for memory."

**(d)**
- NOT STATED: when the record becomes visible relative to `taken`.
- NOT STATED: how to recognise a captured record. Contract 1526 mentions a summary that opens with "User stated:" as the capture's reading.
- I would Find a few seconds after `taken`, as a best-effort metric only. Guessing.

## Q11. Testing in CI today

**(a)** I cannot run this loop against any real gateway today. The pinned build binds version 1 and refuses a `capture` line. A build of the default branch binds version 2 and answers `capture` with `denied`. The only thing the README says lists every operation the version 2 cases need is the conformance crate's scripted provider on the default branch, and the README gives no command for it.

**(b)** Commands the documents give:

Version 1 suite against the pinned build, from a checkout of the tag `contract-release-1` (README 1126):
```bash
cargo test --locked -p portable-conformance --test release
```

The default branch's gateway binary (README 423), which serves the negative path only:
```bash
cargo build --release -p daemon --bin eidnara-host --locked
```

For version 2 the README gives names and no command:
- the directory `crates/portable-conformance/fixtures-version-2`;
- the function `fixtures_version_2_dir()`;
- the constructor `ScriptedProvider::optional_operations().with_write()`;
- `run_dir` and `ThroughProgram` for a client that is a program.

**(c)**
- README 1195-1201: "Version 2's cases stand in `crates/portable-conformance/fixtures-version-2` of a checkout of the default branch ... No release names these cases yet. The suite's own test runs them on its scripted provider that lists every operation they need ... and which leaves the cases that need `capture`, `select`, `summarize` or `edit` not served; they are part of no run against the pinned build of release 1, which binds version 1 alone."
- README 1208-1209: "No contract release has published version 2 yet, and its case files still change between commits".
- README 1211: "A client that is a program, in any language, runs through `ThroughProgram`".

**(d)** NOT STATED:
- the command that runs the version 2 cases;
- whether `ThroughProgram` takes the scripted provider;
- whether the scripted provider hands out `work`, and what `output` it accepts.

I would depend on both crates at a pinned commit of the default branch. I would call `run_dir` with the scripted provider and `fixtures_version_2_dir()`, with my host behind `ThroughProgram` and a fake model. I would note the commit beside each result. Guessing.

## Q12. Does an installable build serve this

**(a)** No.
- **The pinned build of release 1** (`release/contract-build-linux-x64-gnu.tar.xz.b32`) serves version 1 alone. My Bind with `[2]` is refused with `unsupported_version`, and a `capture` line with `malformed_request`.
- **A build of the default branch** binds version 2, lists no `capture`, answers `capture` with `denied`, and refuses a `result` that holds `outcome`.
- **The product's own automatic capture** in Pi and OpenCode runs through its plugins and a summarizer model, not through the contract.

At run time my host reads Bind's answer. It is served only where `version` is 2, the capability of `memory` lists `capture`, and `unsupported` does not name `capture`. Otherwise it sends no `capture`.

**(c)**
- Contract 1844-1846: "No capture yet: the capability of `memory` lists none of `capture`, `select`, `summarize` and `edit`, and no bound answer holds `unsupported`. A `capture` that passes shape and ranges answers `denied`."
- Contract 1372-1373: "where a build that does not define `capture` refuses the line in that way."
- Contract 1240-1241: "A `capture` needs the same of its own word, and that Bind's answer does not name `capture` under `unsupported`."
- README 1201: "the pinned build of release 1, which binds version 1 alone."
- README 413: "`main` holds changes that no release has yet."
- README 328-329: automatic capture is "yes: once a summarizer model is named at `eidnara setup`".

**(d)**
- NOT STATED: which release, if any, will serve `capture`.
- NOT STATED: whether the newest tagged release binds version 2 at all.
- `infer` is in no capability, so its support shows only by `capture` being absent from `unsupported`.
- I would ship the host with capture gated on the three checks. Sure.

## Disclosure

One grep call that I pointed at `/data/tsw/checkout/README.md` was widened by the tool to other README files in the checkout. It printed single matching lines from these:
- `outside/h367-usability/README.md`
- `packages/cli/README.md`
- `packages/e2e-tests/README.md`
- `packages/e2e-tests/release-checks/README.md`
- `docs/properties/contradiction-candidates/README.md`
- `docs/properties/typed-wire-decode/README.md`
- `crates/daemon/testdata/corpus/README.md`

I opened none of those files and used none of those lines in any answer. Later searches of the README used the exact path.

FILES OPENED: /data/tsw/checkout/docs/portable-contract.md, /data/tsw/checkout/README.md
