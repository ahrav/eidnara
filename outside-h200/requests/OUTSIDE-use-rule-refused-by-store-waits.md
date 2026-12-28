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
