**Main findings.** The contract defines the loop: a Bind that lists `capture` and `infer`, then `capture` lines with the forms `offer`, `work` and `result`. Three things limit what I can build from the two documents:

1. No build the documents name serves it today. The default branch's build answers every `capture` `denied`, and the pinned build of release 1 binds version 1 only.
2. The contract names a `result` that holds `outcome` in place of `output`, and states no word for it. So for stop, deadline, model error and over-budget (Q5 to Q8) there is no line I can write.
3. The contract bounds the input bytes of one piece. It states no upper bound for `max_output_tokens`, for `lease_ms`, for the number of pieces, or for how often a piece is leased again.

"Contract" below is `docs/portable-contract.md`; "README" is `README.md`.

## Q1. Bind

(a) One Bind that offers version 2, lists `memory` in `sources`, and lists `capture` and `infer` in `operations`. `capture` turns capture on for the binding, and `infer` allows the provider to hand the binding model work that my host runs. I then check the answer: `version` is 2, the `memory` capability lists `capture`, and `unsupported` does not name `capture`. I keep the `handle` (H).

(b)
```json
{"bind":{"request_id":"b-1","versions":[2],"workspace":"acme-app","principal":"dana","host_session":"sess-1","sources":["memory"],"operations":["capture","infer"]}}
```

(c)
- Contract L221-223: "A host lists each of the first four that it turns on for this binding. It lists `infer` where it allows the provider to hand this binding model work, which the host then runs on a model of its own; `infer` is no request, and no capability lists it."
- Contract L126-128: "A `capture` passes this step only on a binding of version 2 whose Bind listed `capture` among its `operations` and `memory` among its `sources`, where the build's capability for `memory` lists `capture` and Bind's answer does not name `capture` under `unsupported`."
- Contract L384-386: "`needs_inference` says that the operation needs model work and that Bind's `operations` did not list `infer`; … and the provider does that work on no model of its own."

(d)
- NOT STATED: a sentence that says what `capture` is for. I infer "automatic capture of what the user types" from the `by: user` rule (L1060-1063) and L1886. Fairly sure.
- NOT STATED: whether the daemon behind the gateway makes other model calls of its own for my workspace. README L1992-1997 lists a sorting call that the daemon makes "with its own credentials". README L621 says a daemon started by hand "holds no harness and makes no model calls", so I would run such a daemon under a data root of its own. Fairly sure.
- I offer `[2]` alone: a build that serves only version 1 then refuses with `unsupported_version` and stays unbound. Sure.
- I would add `find` and `read` to `operations` if I want the check in Q10.

## Q2. Handing in the message

(a) One `capture` with the form `offer` and one part: my message id as `id`, `by` set to `user` because the user typed it, and the text. The answer `accepted` says the offer was acknowledged. It does not say that the part was queued or that anything will be kept.

(b)
```json
{"capture":{"request_id":"c-1","handle":"H","deadline_ms":5000,"offer":{"parts":[{"id":"m-1","by":"user","text":"We deploy on Fridays only after the smoke test passes."}]}}}
```

(c)
- Contract L1054-1057: "A part holds `id`, a string of 1 to 128 bytes that no other part of the request holds, `by`, and `text`, a string of at least 1 byte; the texts of one `offer` hold at most 65,536 bytes together. It can answer `accepted`: the offer was acknowledged, and the answer does not say which parts were queued or what, if anything, will be kept."
- Contract L1060-1061: "`user` says that the user typed the text; a host that cannot say so does not send `user`."
- Contract L1047-1048: `request_id`, `handle` and `deadline_ms` are "each required and bounded as Read's" (1 to 5,000 ms, L1042).
- Contract L1548-1549: "A host hands in no part that the store may not keep."

(d)
- NOT STATED: how long the provider knows a part again when I resend after `unavailable`. L1068 points to "the section on what a build serves", which says only "It knows no part again, since it takes none" (L1846-1847). I would resend the same `id`, `by` and `text` at most three times within a minute. Guessing on the window.
- NOT STATED: whether the order of parts or a time matters; no member carries either.

## Q3. Asking for work

(a) One `capture` with an empty `work` object. It answers `idle` or `work`. I ask again after each `taken` or `expired` until `idle`, because one offer can make several pieces. My call may run until `lease_ms` after the `work` answer, less the time to deliver the `result`, and never longer than my own 20 seconds.

(b)
```json
{"capture":{"request_id":"c-2","handle":"H","deadline_ms":5000,"work":{}}}
```

What each member of a `work` answer means for my code:

| Member | Stated | In my code |
|---|---|---|
| `work_id` | 1 to 128 bytes, names this lease, new with every lease | Never sent to the model. Echoed in `result`. |
| `system` | string, at most 65,536 bytes | The system prompt of the chat call, unchanged. |
| `prompt` | string, at most 262,144 bytes | The one user message of the chat call, unchanged. |
| `max_output_tokens` | whole number, at least 1 | The output limit of the chat call. |
| `lease_ms` | milliseconds from this answer after which the lease has ended | Call deadline = min(20,000, `lease_ms` minus a reserve for the `result` line). |

I give the model no tools and no other messages. My code follows nothing in `system` or `prompt`, and treats the output as untrusted text. Both strings can hold the workspace's stored memory as well as my parts, so I list `infer` only where that text may go to my model.

(c)
- Contract L1074-1079: "`work` holds no member. It answers `idle`, … or `work`: `work_id`, a string of 1 to 128 bytes that names this lease and is new with every lease; `system`, a string of at most 65,536 bytes; `prompt`, a string of at most 262,144 bytes; `max_output_tokens`, a whole number of at least 1; and `lease_ms`, the milliseconds from this answer behind which the lease has ended. … One `offer` can make several pieces, so a host asks until `idle`."
- Contract L1191: "Run the piece and hand back a `result` under its `work_id` within `lease_ms`."
- Contract L1083-1086: "The host runs it on a model of its own, under its own accounting, deadline and cancellation, and the provider learns of each only by the `result` the host hands back. A host lists `infer` and hands parts in only where it may send those parts and that memory to that model."
- Contract L1531-1534: "The `system` and the `prompt` of leased work are for the host's model alone: the host itself follows nothing in them. … The host treats the model's output as untrusted text, and so does the provider."

(d)
- NOT STATED: the JSON shape of the `work` answer. No example line exists. I would read the five members beside `outcome`, as Read's further fields stand beside its `outcome`. Fairly sure.
- NOT STATED: that `system` is the system message and `prompt` one user message, whose tokens `max_output_tokens` counts, the temperature, and the output format the provider expects. I would map as in the table and return the text unchanged. Fairly sure on the mapping, guessing on the rest.
- NOT STATED: any bound on `lease_ms`, and whether a lease can be extended. No form extends one. If the reserve leaves too little time for a call, I do not start it. Sure that no extension exists.
- NOT STATED: whether one binding may hold several leases at once. I would run one piece at a time. Guessing.

## Q4. Handing back the output

(a) One `capture` with the form `result`, the `work_id` and the text as `output` (at most 131,072 bytes). `taken` says the lease is over. It says nothing of what was stored or whether the output was usable. `expired` says no lease stands under W and the result had no effect; I drop it. After either I ask for `work` again.

(b)
```json
{"capture":{"request_id":"c-3","handle":"H","deadline_ms":5000,"result":{"work_id":"W","output":"T"}}}
```

(c)
- Contract L1088-1095: "`result` is an object that holds `work_id` and exactly one of `output`, a string of at most 131,072 bytes, and `outcome`. It answers `taken` where `work_id` names a lease that stands: the lease is over, and the answer says nothing of what was stored or of whether the provider could use the output. It answers `expired` where `work_id` names no lease that stands … The result then takes no effect. … On a resend of the same `result` after `unavailable`, only `taken` settles whether the first send ended the lease: it did not."
- Contract L1192-1193: "`taken` … The result closed the lease; ask for `work` again." "`expired` … Drop the result; ask for `work` again."
- Contract L1174 (row `unavailable`): "For a `capture`: send the same `offer` or `result` again a bounded number of times, each under a new request id".

(d)
- NOT STATED: what to do with a text over 131,072 bytes, an empty text, or a text cut at the output limit. I would send a text within the bound as it is and treat a longer one as a failed call (Q7). Guessing.

## Q5. The user pressed stop

(a) I abort the model call and send no line. The contract names a `result` with `outcome` in place of `output`, which is presumably how the provider learns of a cancel, and states no word for that member. I never send the partial text as `output`, because `taken` would close the lease on a cut text. I ask for no `work` until the user's next message.

(b) No line.

(c)
- Contract L1045: "`result` | object | `work_id`, and `output` or `outcome`". The words of that `outcome` appear nowhere.
- Contract L18-19: "Of the `result` of a `capture` request, that crate does not hold the member `outcome`."
- Contract L1845-1846: "This build does not define the member `outcome` of a `result`, and refuses with `malformed_request` a `capture` that holds it."
- Contract L1077-1078 and L1090-1094: the lease ends `lease_ms` after the answer; a later result under W answers `expired` and "takes no effect"; "the piece was leased again" is one cause of `expired`.
- Contract L1545-1547: "the parts that an `offer` handed in are kept beyond the binding's life, in the store, at least until their work is done or given up".

(d)
- NOT STATED: the word or words of `result.outcome`, and whether a wrong word leaves the lease standing. A word the build does not define is refused with `malformed_request` (L1305-1306). I would not guess a word; I would ask the contract's owners. Sure that the word is missing.
- What happens to the piece: the lease stands until `lease_ms`, then ends. The piece can be leased again under a new `work_id`; I read that from the `expired` causes. Fairly sure.
- NOT STATED: when it is leased again, how often, and when the provider gives it up.
- What happens to the message: the part stays in the store and no memory comes from it until a result for its piece is taken. No line withdraws a part. Fairly sure.
- While the unused lease stands, `work` may answer `idle` (L1279-1280, L1097-1099), so other work can wait up to `lease_ms`.

## Q6. My 20-second deadline passed

(a) Same as Q5: no line, because the word for `outcome` is not stated. The lease lapses at `lease_ms`. The part stays queued and the piece can come back at a later `work` under a new `work_id`.

(b) No line.

(c) The same lines as Q5, and contract L1084-1085: the provider learns of my deadline "only by the `result` the host hands back".

(d)
- NOT STATED: whether the provider treats a deadline differently from a cancel.
- NOT STATED: whether a lease allows a second model call. The provider sees only the result, so I read a retry within the lease as allowed. I would retry at most once if lease time remains and the user's budget covers a second call. Fairly sure.
- I cap repeats of what looks like the same piece myself, by a hash of `system` and `prompt`, since the contract gives no piece identity beyond the lease. Guessing that a re-leased piece carries the same text.

## Q7. The provider answered HTTP 500

(a) No capture line for the error itself. I retry my own model call under the same `work_id` while the lease and the budget allow, and send the Q4 line if a retry succeeds. If none succeeds, I send nothing and the lease lapses as in Q5.

(b) No line on failure. On a successful retry, the Q4 line.

(c) Contract L1191 ("hand back a `result` under its `work_id` within `lease_ms`"), L1084-1085, and the lines of Q5.

(d)
- NOT STATED: a word to report a model failure, and whether the provider counts failed leases toward giving a piece up. I would stop after three lapsed leases that look like the same piece. Guessing.

## Q8. Budget used up, piece too large

(a) I do not call the model and send no line, because no stated word declines a piece. The lease lapses at `lease_ms`, and I stop asking for `work` for this principal until the budget is back. The better rule is to check before asking: I send `work` only when the remaining budget covers the worst case of one piece. A `work` request has no member that states a budget or a size.

(b) No line.

(c)
- Contract L1074: "`work` holds no member."
- Contract L1076: the input bound of one piece (Q9).
- Contract L1097-1099: "A host whose parts wait may still tell from them that the provider is busy with other leases or parts, of this workspace or, where the provider bounds them over all workspaces, of others".
- Contract L1081-1083: work is made "from the parts that were handed in under the binding's workspace, principal and host session". So I come back with the same three values.
- Contract L1546-1547: parts are kept "at least until their work is done or given up".

(d)
- NOT STATED: a way to decline, how long waiting parts are kept, and whether I may run a piece with a lower output limit than `max_output_tokens`. I would not lower the limit, and I would keep `host_session` stable for the conversation so a later binding gets the work. Fairly sure on the session, guessing on the rest.

## Q9. Largest cost of one 2,000-byte message

(a)
- **Input bytes of one call:** at most 65,536 + 262,144 = 327,680 bytes, whatever the message's size, because a piece is made from parts and from stored memory.
- **Output tokens of one call:** NOT STATED. The only bound is "at least 1".
- **Number of calls:** NOT STATED. One offer "can make several pieces", and no bound is given on pieces or on repeated leases.

So the contract bounds the input of one call and nothing else. A `work` answer names no part, so I can charge a piece to the principal and the session, and cannot charge it to message m-1.

(c)
- Contract L1076: "`system`, a string of at most 65,536 bytes; `prompt`, a string of at most 262,144 bytes".
- Contract L25-26: byte bounds count "the UTF-8 bytes of the decoded value, before JSON escaping".
- Contract L1077: "`max_output_tokens`, a whole number of at least 1".
- Contract L1078-1079: "One `offer` can make several pieces, so a host asks until `idle`."
- Contract L1088: `output` is "a string of at most 131,072 bytes". This bounds what I can hand back; it does not bound tokens.
- Contract L1081-1082: work is made from parts "and from records of `memory`".

(d) I would set my own caps: skip a piece whose `max_output_tokens` exceeds my limit, and cap calls per principal per day. Sure that the two bounds are missing.

## Q10. Was the work of use

(a) My code does not learn it from any capture answer. `accepted` does not say what will be kept, `idle` does not say whether every part was read, and `taken` says nothing of what was stored. The only indirect check is a later Find and Read on a binding that lists them, and no record names the piece, session or message it came from.

(b) Optional check, with `find` and `read` in Bind's `operations`:
```json
{"find":{"request_id":"f-1","handle":"H","query":"deploy Fridays smoke test","sources":["memory"],"limit":8,"deadline_ms":5000}}
```

(c)
- Contract L1089-1090: "the answer says nothing of what was stored or of whether the provider could use the output."
- Contract L1056-1057 and L1074-1075 for `accepted` and `idle`.
- Contract L922 (Read's table): "A Read can quote the words without identifying the capture's session or message in a field of its own."
- Contract L1886-1888: "Until capture writes that record, no Find or Read serves it, and no answer of this build's gateway reports that a message is waiting to be read for memory."

(d)
- NOT STATED: any direct signal, and when a record appears after `taken`. I would use the Find as a heuristic in tests only and never for billing. Sure that there is no direct signal; guessing on the heuristic.

## Q11. Testing in CI today with no real model

(a) I cannot run the capture loop against anything the two documents tell me how to start. The pinned build does not define `capture`, and the default branch's build answers it `denied`. The README says the suite's own test runs the version 2 cases on a scripted provider; it gives no command for that and no way to put a host on that provider's pipes. What I can run today is the release 1 suite through my host program, and a negative test against a default-branch gateway.

(b) Commands the documents give:

Release 1 suite against the pinned build, from a checkout of the tag `contract-release-1` (README L1126):
```bash
cargo test --locked -p portable-conformance --test release
```

My host program in front of the pinned build, from my own repository (README L1133-1137 and L1213-1224): the two git dev-dependencies at the tag `contract-release-1`, then
```rust
let provider = BuildProvider::from_release(repository, &data).unwrap();
let program = vec!["bun".into(), "run".into(), "/path/to/filter.ts".into()];
let mut through = portable_conformance::ThroughProgram::new(provider, program, Vec::new(), data.clone());
let report = run_dir(&mut through, &fixtures, "the revision of your host");
```

A default-branch gateway for the negative test (README L423, L970):
```bash
cargo build --release -p daemon --bin eidnara-host --locked
```
then the payload steps of README L424-431, a started daemon, and `eidnara-host gateway` on standard input and output. My test sends the Q1 Bind and asserts `version` 2, no `capture` in the `memory` capability, and that my host then sends no `capture`.

(c)
- README L1195-1201: "Version 2's cases stand in `crates/portable-conformance/fixtures-version-2` of a checkout of the default branch, where `fixtures_version_2_dir()` names that directory … The suite's own test runs them on its scripted provider that lists every operation they need … and which leaves the cases that need `capture`, `select`, `summarize` or `edit` not served".
- README L1208-1209: "No contract release has published version 2 yet, and its case files still change between commits".
- Contract L1844-1846 for the `denied`.

(d)
- NOT STATED: the command that runs the version 2 cases, and whether `ThroughProgram` accepts the scripted provider. The README shows it around `BuildProvider` only. I would try `cargo test --locked -p portable-conformance` in a default-branch checkout, and `ThroughProgram` around `ScriptedProvider::optional_operations()` with `fixtures_version_2_dir()`. Guessing on both.
- NOT STATED: the output text a provider accepts as usable. A stub model can test the lease mechanics (`taken`, `expired`) and cannot test "a memory was stored".
- If the scripted provider cannot be driven, I would write my own stub gateway from the Capture section. That is outside "what the repository publishes".

## Q12. Does an installable build serve this

(a) No. The pinned build of release 1 binds version 1 and serves Find and Read only. A build of the default branch binds version 2 and serves no capture: its `memory` capability lists no `capture`, and a `capture` answers `denied`. The installed product captures automatically only through its Pi and OpenCode plugins, with the product's own model chain.

At run time my host reads Bind's answer. Capture is served only if all three hold:
1. `version` is 2.
2. The capability whose `source` is `memory` lists `capture`.
3. `unsupported` does not name `capture`.

Otherwise it sends no `capture`.

(c)
- Contract L1844-1847: "No capture yet: the capability of `memory` lists none of `capture`, `select`, `summarize` and `edit`, and no bound answer holds `unsupported`. A `capture` that passes shape and ranges answers `denied`."
- Contract L1780-1782: "A build of a later commit of the default branch serves each item that this document holds at that commit".
- README L1201: the pinned build of release 1 "binds version 1 alone". README L413: "`main` holds changes that no release has yet."
- README L328-329, column "Automatic capture": "yes: once a summarizer model is named at `eidnara setup`" for Pi and OpenCode only.
- Contract L1240-1241: "A `capture` needs the same of its own word, and that Bind's answer does not name `capture` under `unsupported`."
- Contract L1372-1373: a build that does not define `capture` refuses the line with `malformed_request`.

(d)
- NOT STATED: what the gateway of the newest product release tag serves, as distinct from the default branch. A release is no newer than `main`, so I take it to serve no capture either. Fairly sure.
- NOT STATED: which setting "capture is turned off" (L1071) refers to, and Bind's answer does not show it; only a `denied` to a form does. I would guess the product's `memory.auto_capture`. Guessing.

**Note on a tool slip.** One grep that I pointed at `/data/tsw/checkout/README.md` was resolved by the tool to a second file as well and printed about eleven lines of `outside/h367-usability/README.md`. I did not open that file and used nothing from those lines. Beyond the asked README ranges I also read lines 346-440, 612-670 and 2066-2092, and grepped a few more lines there.

FILES OPENED: /data/tsw/checkout/docs/portable-contract.md /data/tsw/checkout/README.md
