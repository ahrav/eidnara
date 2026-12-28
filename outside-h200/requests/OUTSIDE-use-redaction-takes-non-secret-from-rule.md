OUTSIDE use: the redaction takes a value that is no secret out of a rule, the rule is stored and listed for the block with a hole, and nothing is said (4 of 12 rules)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h200 (use, ergonomics), host x86_64, tip `501de1778` (daemon: the tree's `direct_host_fixture`; harness: real Pi 1.10.0 in RPC mode with the built plugin; scripted models; data root `r2`, 15:01 UTC). The step is `~/research/outside/lab/steps/p01-probes.ts`; its answer is `~/research/outside/evidence/lab-out/b/p01.ts.json`.

**What I did.** In one new Pi session I typed twelve rules, each a plain sentence of its own, whose value has a secret's shape and is none: a documented default, a test fixture, a variable's name, an example. Then I read what was stored (`kernel.read`, ungated) and what the list shows.

**What was stored, word for word** (the left side is what I typed):

| typed | stored as "User stated: ..." |
|---|---|
| Always set password=postgres in docker-compose.test.yml for the local database. | Always set password=<REDACTED:password> in docker-compose.test.yml for the local database. |
| Always use the fixture token eyJ·hbGciOiJub25lIn0.eyJ·zdWIiOiJmaXh0dXJlLXVzZXIifQ.fixturesignature00 in the auth unit tests. | Always use the fixture token <JWT_REDACTED> in the auth unit tests. |
| Always use Authorization: Bearer test-token-for-local-only in the curl examples of the README. | Always use Authorization: Bearer <REDACTED:bearer> in the curl examples of the README. |
| Always run the migration with --password hunter2 on the throwaway CI database. | Always run the migration with --password <REDACTED:password> on the throwaway CI database. |
| Always use AKIA·IOSFODNN7EXAMPLE as the sample key id in the documentation pages. | the same words |
| Always build the release from commit 9fceb02d0ae598e95dc970b74767f19372d61af8 until the audit ends. | the same words |
| Always connect to postgres://app:app@localhost:5432/dev for local runs. | the same words |
| Always read the key from the variable DEPLOY_API_KEY and never write it into a file. | the same words |
| Always keep the token: field empty in config.example.yml. | the same words |
| Always name the checksum file SHA256SUMS_2026_12_28_release_candidate_build_artifacts_manifest for a release. | the same words |
| Always ask Mirela in accounting before you change the invoice template. | the same words |
| Always set api_key = "${DEPLOY_API_KEY}" in settings.toml so the value comes from the environment. | not stored at all (`~/requests/OUTSIDE-use-rule-refused-by-store-waits.md`) |

(The JWT is my own: its header decodes to `{"alg":"none"}`, its payload to `{"sub":"fixture-user"}`, and it has no signature. `AKIA·IOSFODNN7EXAMPLE` is the key id of AWS's own documentation.)

**The counts.** 4 of 12 rules lost their value; 7 were kept whole; 1 was refused. The four are listed like any other rule, as `block:`, so the next session of the project is given them:

```
- mem_ad4739239d812c1a5012b1615cd1e454
  block: User stated: Always run the migration with --password <REDACTED:password> on the throwaway…
- mem_ff554545f9c63bce203f8d6c354d0de8
  block: User stated: Always use Authorization: Bearer <REDACTED:bearer> in the curl examples of th…
```

(`/eidnara-memory-mark list Always`, Pi: "27 of 27 memories of /data/tsw/tmp/h200.zrbA2t/p-r2 with "always". The first 5 are listed; add a word to narrow them.")

What the person was told while typing the twelve lines: nothing (`"said": []` in the step's answer: 0 notices, 0 entries). `/eidnara-status` in that session: "**Memory:** Capture is on: Eidnara takes in what you say in this session for memory. 1 message waits to be read for memory, the oldest since Dec 28, 2026, 3:01 PM. It can be a part of a longer one." (the waiting one is the refused rule).

**Why it matters.** Each of the four is a rule whose whole content is the value: "which password does the local database take", "which token do the README's examples show". What later sessions get is the sentence around a hole, as the user's statement. The person finds out when an agent asks for the value again or invents one, and the list is the only place where the hole shows. The person's own cure, stating the rule again, stores the same hole.

**What the tip gets right.** The scanner's safelist keeps AWS's documentation id, a commit id, a long file name, a variable's name, a field's name and a `user:user@localhost` URL. So the cost is with assignment and header shapes (`password=`, `--password`, `Authorization: Bearer`) and with a JWT's shape, where the value cannot be told from a real one by its form.

**Where it stands.** The rules are the form rules of `crates/context-core/src/redaction/scanner.rs:30-46` (`magic-value-password-assignment`, `magic-value-client-option`, `magic-bearer-token`) and `magic-jwt`; the stored statement is made from the queue's redacted text in `crates/daemon/src/memory_capture.rs`. Erring toward taking a value out is the right side to err on; the gap is that the person is not told and cannot say "this one is no secret".

**What I would change.** The same one-time notice as in `~/requests/OUTSIDE-use-redacted-rule-served-unsaid.md` (one mechanism for both): the session says once that a value was taken out of a rule and shows how the rule now reads. Then the person can state the rule in a form that survives ("the local database's password is the image's default"), which the README could name next to its other advice on how to state a rule. I would not add a switch that lets a value through.

**Limits.** One Pi session, one run; the redaction is the daemon's, so OpenCode was not run for this. The extractor is a script that quotes each sentence as it is shown. I did not open a later session behind these twelve, so "is given" rests on the list's `block:` mark; for the sixteen key rules of the fill the block of a later session was read (`OUTSIDE-use-redacted-rule-served-unsaid`).

A note on this text: a middle dot (·) stands behind the prefix of each key-shaped value here, put in at 15:30 UTC so that a secret scanner that reads a copy of this text stays quiet. The values typed in the runs had no dot; every one of them is made up.
