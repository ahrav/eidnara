OUTSIDE use: a rule that says where a key comes from is taken by the queue, refused by the store, tried again at every turn, and the person is told "1 message waits"

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h200 (use, ergonomics), host x86_64, tip `501de1778` (daemon: the tree's `direct_host_fixture`; harness: real Pi 1.10.0 in RPC mode with the built plugin; scripted models; data root `r2`, 15:01 to 15:08 UTC). Steps: `~/research/outside/lab/steps/p01-probes.ts`, `p02-marks.ts`, `p03-refused.ts`; answers under `~/research/outside/evidence/lab-out/b/`.

**What I saw.** Among twelve typed rules (`~/requests/OUTSIDE-use-redaction-takes-non-secret-from-rule.md`) one was a rule that keeps a key out of the repository:

```
Always set api_key = "${DEPLOY_API_KEY}" in settings.toml so the value comes from the environment.
```

The capture queue took it as it stands: the row of `memory_capture_jobs` holds the sentence whole, with no placeholder (the queue's scan sees a template, not a secret). The extractor quoted the sentence. The store then refused the plan, and the job stays in the queue:

- the daemon's log, three times by 15:08 UTC: `daemon: native memory capture plan refused by the store` (`grep -a -c` over `r2/d/eidnara/direct-host.log`: 3);
- the queue's row (a copy of `store.db`, read-only): `{"role":"user","attempts":3,"last_error":"extraction_failed","abandoned_at_ms":null,"commit_seq":null,"t":"Always set api_key = \"${DEPLOY_API_KEY}\" in settings.toml so the value comes from the environment."}`;
- `memory.capture.status` for the session: `{"completed":93,"failed":1,"pending":1,...}` behind the twelve rules, and `failed 1, pending 1` still behind each of three more typed turns (`completed` 95, 97, 99): three tries in all by then, each refused;
- 11 of the 12 rules are stored; this one is not (`kernel.read`: no row with `DEPLOY_API_KEY}`).

**What the person is told.** While typing: nothing (0 notices, 0 entries). When asked, `/eidnara-status` in that session:

```
**Memory:** Capture is on: Eidnara takes in what you say in this session for memory. 1 message waits to be read for memory, the oldest since Dec 28, 2026, 3:01 PM. It can be a part of a longer one.
```

"Waits to be read" is not what happens: the message was read three times, and the store will refuse it every time. Nothing names the message, and nothing names the cause. By the README (l.555-558) the next word comes when "nine tries failed", as a count of messages given up, "once a day at most"; the README's causes for a waiting turn are a missing model, a refused key, a slow model and a provider's refusal, and a refusal by the store's own scan is not among them. I did not run on to the ninth try.

**Where it stands.** `crates/daemon/src/memory_capture/native.rs:2521-2527`: a plan that the store returns as `MemoryStoreError::Serde(_) | MemoryStoreError::Redaction(_)` is logged with that one line and failed as `extraction_failed`, the same word a model's bad answer gets, and is then tried again. The queue's redaction and the store's check judge the same sentence differently: in the queue it is plain text, in the plan it stands inside a JSON string, where the quotes around `${DEPLOY_API_KEY}` are escaped. I did not single-step the scan; the code path and the log line are what I rest on.

**Why it matters here.** This is the rule a careful person types right after pasting a key by mistake ("from now on the key comes from the environment"). It is the one rule of the twelve that never reaches memory, it costs extraction requests until the ninth try (1 of the 13 extraction requests of the twelve rules and 2 of the 7 of the three later turns were for it), and the person's only sign is a count that says "waits".

**What I would change.**

1. A plan the store refuses for its scan is settled at once, as a refusal of this message, and is not tried nine times: the answer cannot change.
2. The status and the given-up notice use another word for it than "waits to be read": "1 message was read and not stored: it holds what the store takes for a secret", with the message's first words, which the queue already holds.
3. Or the cheaper cure: the queue and the store judge one text by one rule, so that what the queue lets through whole is not refused later.

It must not store the sentence unscanned, and must not print a value that the scan took for a secret.

**Limits.** One sentence, one session, three tries in seven minutes; the ninth try and its notice were not reached. The extractor is a script that quotes the whole sentence; a real model might quote less of it or nothing, and a shorter quotation might pass. Which rule of the scan fires inside the plan I did not establish.

**Added 15:43 UTC: the same sentence alone, as the first message of a new project** (data root `r7`, `~/research/outside/lab/steps/q01-ninth.ts`, answer `evidence/lab-out/g/q01.ts.json`). One Pi session: the sentence, then sixteen plain turns ("Thanks, go on (1)." to "(16)."), 58 seconds in all.

- The daemon's log: `daemon: native memory capture plan refused by the store` at 15:41:38, 15:41:41 and 15:41:44 UTC, and not again.
- `memory.capture.status` behind each of the sixteen turns: `"failed":1,"pending":1` (`completed` rises by 2 a turn, 1 to 33).
- The queue's row behind the sixteenth turn (a read-only copy of `store.db`): `"attempts":3,"failures":3,"last_error":"extraction_failed","abandoned_at_ms":null`, `created_at_ms` 1798472498331 (15:41:38 UTC) and `paused_until_ms` 1798494104583, which is 21,606 seconds later: 21:41:44 UTC. So behind three refusals inside six seconds the message rests for six hours before its fourth try; the ninth try, where the README has it given up, is more than a day away, and I did not wait for it.
- Pi said nothing unasked in the 17 turns (`"said": []`). `/eidnara-status` behind them: "**Memory:** Capture is on: Eidnara takes in what you say in this session for memory. 1 message waits to be read for memory, the oldest since Dec 28, 2026, 3:41 PM. It can be a part of a longer one." `/eidnara-memory-mark list DEPLOY_API_KEY`: "/data/tsw/tmp/h200.zrbA2t/p-r7 has no memory to list."

So the sentence is reproduced with nothing else in the store (2 of 2 runs), and the person's view is the one line "1 message waits" for six hours at a stretch.

**Added 15:45 UTC: which sentences it takes** (`r7`, `~/research/outside/lab/steps/q02-variants.ts`, answer `evidence/lab-out/g/q02.ts.json`). Ten more rules in one new Pi session, each a message of its own, each naming a key's variable or a placeholder where a value would stand. Stored whole, as typed (7): `api_key = ${DEPLOY_API_KEY}` without quotes; `"$DEPLOY_API_KEY"`; `password: "{{ vault_password }}"`; `token = "your-token-here"`; `API_KEY="changeme"`; `"api_key": "${DEPLOY_API_KEY}"`; `DEPLOY_API_KEY=$(pass show deploy/api-key)`. Refused by the store and left waiting (3), each with `"attempts":1,"failures":1,"last_error":"extraction_failed"` eight seconds behind the last turn, and the log's line three more times:

```
Always set secret_key = os.environ["DEPLOY_SECRET_KEY"] in settings.py (variant 8).
Always set password = "" in the test fixtures (variant 9).
Always set api_key = "${DEPLOY_API_KEY}" in settings.toml (variant 10).
```

`memory.capture.status` behind them: `{"completed":50,"failed":4,"pending":4,...}`; Pi said nothing unasked. So 4 of the 11 sentences I tried are never stored, and what they share is a name such as `api_key`, `secret_key` or `password`, then ` = ` with a blank on each side, then double quotes: the way a value is set in TOML, Python and many configuration files, and so the way a person writes down where a secret must come from. The same names with `=` and no blanks, with a colon, or as a JSON member pass.
