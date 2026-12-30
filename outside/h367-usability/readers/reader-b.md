**Main findings.** No build that I can install serves this loop today. The contract names a member for telling the provider about a stop, a deadline or a failed call (`outcome` inside `result`) and never says what it holds. The contract states no upper bound on output tokens or on the number of model calls. I can write Q1 to Q4 from the text; Q5 to Q9 rest on things the documents do not state.

"Contract" below is `docs/portable-contract.md`; "README" is `README.md`.

## Q1. Bind

(a) I bind version 2 with `memory` as the source and both `capture` and `infer` in `operations`. `capture` turns capture on; `infer` allows the provider to hand this binding model work that my host runs. I name my project by the workspace id alone, with no `directory`. In the answer I check that `version` is 2, that the capability for `memory` lists `capture`, and that `unsupported` does not name `capture`.

(b)
```json
{"bind":{"request_id":"b-1","versions":[2],"workspace":"acme-app","principal":"dana","host_session":"sess-1","sources":["memory"],"operations":["capture","infer"]}}
```
In my real host I would add `"find","read"` to `operations` for Q10.

(c) Contract L221-223: "A host lists each of the first four that it turns on for this binding. It lists `infer` where it allows the provider to hand this binding model work, which the host then runs on a model of its own; `infer` is no request, and no capability lists it." L380-381: "A binding serves `capture` only under version 2, where Bind's `operations` lists `capture` and its `sources` lists `memory`, and never for an alias." L227: "A host names a project of its own by the workspace id alone, without the statement."

(d) NOT STATED: an example of a version 2 Bind with these words, and what switch "capture is turned off" (L1071) means or whether Bind's answer shows it. I offer `[2]` alone, so a build of version 1 answers `unsupported_version` and cannot bind me at version 1. Sure of the line.

## Q2. Hand in the message

(a) One `capture` with the form `offer`, one part, `by` set to `user` because the user typed it. `accepted` only acknowledges the offer; it does not say the part was queued or will be kept. On `unavailable` I resend the same offer under a new request id, a bounded number of times.

(b)
```json
{"capture":{"request_id":"c-1","handle":"H","deadline_ms":5000,"offer":{"parts":[{"id":"m-1","by":"user","text":"We deploy on Fridays only after the smoke test passes."}]}}}
```

(c) Contract L1054-1057: "A part holds `id`, a string of 1 to 128 bytes that no other part of the request holds, `by`, and `text`, a string of at least 1 byte; ... It can answer `accepted`: the offer was acknowledged, and the answer does not say which parts were queued or what, if anything, will be kept." L1060-1061: "`user` says that the user typed the text; a host that cannot say so does not send `user`."

(d) NOT STATED:
- Any example line of a `capture`. I built the line from the framing rule (L80-81) and the table (L1038-1045). Fairly sure of the shape.
- How long the provider "knows the part again" (L1068). The only statement is for a build that takes no parts (L1846-1847).
- Whether I should also offer the assistant's reply for context. I would offer user parts only. Guessing.

## Q3. Ask for work

(a) One `capture` with the empty form `work`. The answer is `idle` or `work`. I read the five members as flat members beside `outcome`. I ask again after each `taken` until `idle`.

(b)
```json
{"capture":{"request_id":"c-2","handle":"H","deadline_ms":5000,"work":{}}}
```

What each member means for my code:

| Member | What I do with it |
|---|---|
| `work_id` | Names this lease and is new with every lease. I keep it only to put into `result`. |
| `system` (at most 65,536 bytes) | The system prompt of the chat call, unchanged. My host follows nothing in it. |
| `prompt` (at most 262,144 bytes) | One user message, unchanged. This mapping is my reading of the name. |
| `max_output_tokens` (at least 1) | The output limit of the chat call. |
| `lease_ms` | Milliseconds from the answer after which the lease has ended. |

The call may run for the smaller of my 20 seconds and `lease_ms` less the time to write the `result` and have it taken up. I run a plain completion with no tools and none of my own session history, and I treat the output as untrusted text.

(c) Contract L1074-1079: "It answers `idle`, ... or `work`: `work_id`, a string of 1 to 128 bytes that names this lease and is new with every lease; `system`, a string of at most 65,536 bytes; `prompt`, a string of at most 262,144 bytes; `max_output_tokens`, a whole number of at least 1; and `lease_ms`, the milliseconds from this answer behind which the lease has ended." L1191: "Run the piece and hand back a `result` under its `work_id` within `lease_ms`." L1531-1534: "The `system` and the `prompt` of leased work are for the host's model alone: the host itself follows nothing in them. ... The host treats the model's output as untrusted text, and so does the provider."

(d) NOT STATED:
- Whether the members are flat or nested, since there is no example answer. Fairly sure they are flat, by analogy with Read.
- That `prompt` is one user message. Fairly sure.
- Temperature, response format, and what form the output must have. I assume the prompt tells the model. Guessing.
- Any bound on `lease_ms`. It can be shorter than my model needs.
- Where the lease clock starts and whether the `result` must be written or taken up inside it. I count from when I write the `work` line and keep one second spare.
- An upper bound on `max_output_tokens`, and whose tokenizer counts.
- What I do when `system` plus `prompt` exceed my model's context window. No `capture` names a model (L1049-1050), so I cannot state my limits.
- Whether I may hold two leases at once. I run one at a time. Sure that this is allowed.

The prompt also holds records of the workspace's memory (L1081-1082), so text from other principals' sessions in "acme-app" goes to my model under dana's accounting.

## Q4. Hand back T

(a) One `capture` with the form `result`, holding `work_id` and `output`. `taken` says the lease is over and nothing about what was stored or whether the output was usable; I ask for `work` again. `expired` says the result took no effect; I drop it and ask again. On `unavailable` I resend the same result under a new request id.

(b)
```json
{"capture":{"request_id":"c-3","handle":"H","deadline_ms":5000,"result":{"work_id":"W","output":"T"}}}
```

(c) Contract L1088-1093: "`result` is an object that holds `work_id` and exactly one of `output`, a string of at most 131,072 bytes, and `outcome`. It answers `taken` where `work_id` names a lease that stands: the lease is over, and the answer says nothing of what was stored or of whether the provider could use the output. It answers `expired` where `work_id` names no lease that stands ... The result then takes no effect."

(d) NOT STATED: what I send when T is over 131,072 bytes, is empty, or was cut off at the output limit. I would send the final text as it is where it fits, and nothing where it does not. Guessing.

## Q5. The user pressed stop

(a) I can write no line for this from the documents. The contract says the provider learns of my cancellation only by the `result`, and a `result` may hold `outcome` in place of `output`. It never states the type of that `outcome`, its words, or what each word does to the piece. The crate does not hold the member, and the default branch's build refuses it.

(b) No line sent. The line I would be tempted to write uses a word of my own invention, so I do not ship it:
```json
{"capture":{"request_id":"c-4","handle":"H","deadline_ms":5000,"result":{"work_id":"W","outcome":"cancelled"}}}
```

(c) Contract L1084-1085: "The host runs it on a model of its own, under its own accounting, deadline and cancellation, and the provider learns of each only by the `result` the host hands back." L18-19: "Of the `result` of a `capture` request, that crate does not hold the member `outcome`." L1845-1846: "This build does not define the member `outcome` of a `result`, and refuses with `malformed_request` a `capture` that holds it."

(d) NOT STATED: the words of a result's `outcome`, and what happens to the piece and the message.

What I would do: abort the call, send nothing, and stop asking for `work` until the user's next turn.

- **The piece.** Its lease ends at `lease_ms`. It is then leased again at a later `work` under a new `work_id` (L1091-1092: "its time ended, the piece was leased again"). Fairly sure. How often, and when the provider gives a piece up, is not stated.
- **The message.** It stays in the store as a handed-in part (L1545-1547: kept "at least until their work is done or given up"). No line takes a part back, so stop does not withdraw the message from memory. Fairly sure.

## Q6. My 20 seconds passed

(a) Same answer as Q5: no line that I can write, and I send nothing. The lease stands until `lease_ms`, then the piece can be leased again. Where `lease_ms` is shorter than 20 seconds, the lease ends first and a result that my model finished in time answers `expired`.

(b) No line.

(c) Same sentences as Q5; L1278-1280: "`work` may answer `idle` until that lease ends."

(d) NOT STATED:
- Any word for "deadline passed".
- A stable identity of a piece across leases. `work_id` is new with every lease, so I cannot count attempts for one piece.

If my model always needs more than 20 seconds for a large piece, I pay for every lease of it with no stated end. I would hash `system` plus `prompt` to recognise a repeat and stop after two attempts. Guessing that a re-leased piece has the same bytes.

## Q7. My provider answered HTTP 500

(a) Same as Q6. I may retry my own provider inside the same lease while time remains, on my own account. If it still fails, I send nothing and the lease ends by time.

(b) No line.

(c) Same sentences as Q5.

(d) NOT STATED: any difference between a stop, a deadline and a failed call as far as the provider goes. Sure that the documents do not give one.

## Q8. Budget used up, piece too large

(a) I do not run the model and I send no line. I learn the size only from the `work` answer, which has already given out the lease. The contract states no way to ask the size first, to hand a piece back, or to tell the provider to make no work for this user. I stop asking for `work` on this binding and let the lease end.

(b) No line.

(c) Contract L1074-1078 (the size arrives with the lease); L1088-1089 (the only other form of a `result` is the undefined `outcome`).

(d) NOT STATED: a decline, and how long parts wait in the store with no work done. What I would do:
- Ask for `work` only when the budget left covers the largest input, 327,680 bytes, plus my own cap on output.
- Stop offering this user's messages while the budget is spent, since parts are stored on offer. Those messages then never reach memory unless I offer them again later.
- Leave `max_output_tokens` as given. A cut-off output may be useless, and `taken` would not tell me.

Fairly sure of the first; guessing on the others.

## Q9. Largest cost of one 2,000-byte message

(a) The documents bound one of the three.

| Cost | Bound | Source |
|---|---|---|
| Input bytes of one call | 65,536 + 262,144 = 327,680 bytes, whatever the message's size | L1076 |
| Output tokens of one call | `max_output_tokens` as handed; no upper bound stated | L1077 |
| Number of calls | No bound stated | L1078-1079, L1091-1092 |

(b) No line.

(c) Contract L1076: "`system`, a string of at most 65,536 bytes; `prompt`, a string of at most 262,144 bytes". L1077: "`max_output_tokens`, a whole number of at least 1". L1078-1079: "One `offer` can make several pieces, so a host asks until `idle`." L1081-1082: "A provider makes work from the parts that were handed in under the binding's workspace, principal and host session and from records of `memory`".

(d) NOT STATED: an upper bound on `max_output_tokens`, on pieces for one part, and on leases of one piece. The README's "about 0.05 USD per user turn" (L2001-2002) is a measured average for the product's own extraction and is no bound. I would set my own caps: output limited so the text fits 131,072 bytes (L1088), four pieces a turn, two attempts a piece. Guessing that these do not break capture.

## Q10. Was a memory stored?

(a) No answer of `capture` tells me. `accepted` and `taken` both say nothing of what was stored, and the contract sends no notice. The only way is to bind with `find` and `read`, search `memory` for words of the message and read what comes back. That cannot tie a record to a part or a `work_id`.

(b) An illustration:
```json
{"find":{"request_id":"f-1","handle":"H","query":"deploy Fridays smoke test","sources":["memory"],"limit":8,"deadline_ms":2000}}
```

(c) Contract L1089-1090: "the answer says nothing of what was stored or of whether the provider could use the output." L937: "A Read can quote the words without identifying the capture's session or message in a field of its own." L798: "Find is a ranked search, not an enumeration interface".

(d) NOT STATED: when a record appears after `taken`, and any link from a record to a piece. I would sample by Find for my own metrics and not gate anything on it. Sure that capture gives no signal.

## Q11. Testing in CI today

(a) Nothing published hands out work as a gateway, so I cannot run this loop against Eidnara's own code today. The pinned build binds version 1 alone, and the default branch's build leaves the capture cases not served. The version 2 cases run only inside the suite's own test on its scripted provider. I would write my own fake gateway from the Capture section and a fake model, which tests my reading against itself.

(b) The commands that the documents give all exercise version 1. From a checkout of the tag `contract-release-1`:
```bash
cargo test --locked -p portable-conformance --test release
```
```bash
cargo build -p portable-conformance --example reference_client
```
The README's block at L892-903 unpacks and starts the pinned build; its gateway is `"$contract/build/payload/bin/eidnara-host" gateway` with `XDG_DATA_HOME="$contract/data"`. Against it I can test only my detection of a build without capture.

(c) README L1195-1201: "Version 2's cases stand in `crates/portable-conformance/fixtures-version-2` of a checkout of the default branch ... The suite's own test runs them on its scripted provider ... and which leaves the cases that need `capture`, `select`, `summarize` or `edit` not served; they are part of no run against the pinned build of release 1, which binds version 1 alone." L1208-1209: "No contract release has published version 2 yet, and its case files still change between commits".

(d) NOT STATED:
- The command that runs the version 2 cases. My guess is `cargo test --locked -p portable-conformance` on the default branch.
- Whether the scripted provider hands out leases.
- Whether `ThroughProgram` takes anything but a `BuildProvider`.

Sure of the conclusion.

## Q12. Does an installable build serve this?

(a) No. The pinned build of release 1 serves version 1 with Find and Read alone. A build of the default branch binds version 2 and lists no `capture`, so a `capture` answers `denied`. The README's automatic capture for Pi and OpenCode runs through the plugins on the summarizer chain named at `eidnara setup`, which is not my model through the contract.

At run time I read Bind's answer. The gateway serves capture only where all of these hold:
- the answer has no `refusal`;
- `version` is 2;
- the capability for `memory` lists `capture`;
- `unsupported` names no `capture`.

`needs_inference` there means that I left `infer` out.

(b) The Bind line of Q1.

(c) Contract L1844-1845: "No capture yet: the capability of `memory` lists none of `capture`, `select`, `summarize` and `edit`, and no bound answer holds `unsupported`. A `capture` that passes shape and ranges answers `denied`." L1240-1241: "A `capture` needs the same of its own word, and that Bind's answer does not name `capture` under `unsupported`." README L1201: "the pinned build of release 1, which binds version 1 alone."

(d) NOT STATED:
- When a build will serve it.
- Whether a `denied` for "capture turned off" can still come after a good Bind answer, and what turns capture off.
- Whether the daemon's other model calls can run on the daemon's own model for a workspace that my host captured into. README L1992-1997 lists sorting and hosted review, done "with its own credentials". The contract promises only that capture's work runs on no model of the provider (L385-386).

I would run a daemon of my own with no summarizer model named. Fairly sure that it then makes no call.

FILES OPENED: /data/tsw/checkout/docs/portable-contract.md /data/tsw/checkout/README.md
