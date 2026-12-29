# apply-adapter-validates-entire-assembled-invocation

## Discovery trigger

The RP2.7 adapter capability gate requires a host adapter to validate the
whole invocation, not only the packed payload. The Rust-core cleanup deleted
the dormant Pi adapter, so its former test cannot remain evidence.

Repository: `eidnara`; inspected 2026-09-19 at
`d34ff88300ec947c5d3ed0ed5162422993a98d34` before this documentation change, and
again 2026-12-23 for the shared session client and Pi's transform.

## Evidence trail

- `packages/opencode-plugin/src/hooks/context/invocation-budget.ts#chargeInvocation`
  defines the host byte-budget projection. `chargeInvocation` sums UTF-8 byte
  lengths, divides by 3.5 with upward rounding, adds permille headroom with
  upward rounding, and labels the charge `heuristic` with fixed revision
  `utf8-bytes-div-3.5-v1`. Its comment states that this projection never
  substitutes for native token counting.
- `packages/opencode-plugin/src/hooks/context/transform-session-client.ts#judge`
  validates the candidate's lengths against all `inputLengths`. It compares the
  limit with the provider's count of the latest answered request and the text
  added since, and with the charge where there is no such count or a hold on
  additions stands. A pass calls it
  before `source.publish` publishes the candidate, and declines on a refusal. The
  OpenCode and Pi transforms both run it, under their own profiles.
- `packages/opencode-plugin/src/hooks/context/invocation-budget.test.ts:25-156`
  checks admission at the limit, refusal one below it, shrinking, small-growth,
  and unknown-limit admission.
- `packages/opencode-plugin/src/hooks/context/rust-mode-transform.test.ts` drives
  fitting, over-limit, shrinking, small-growth, and untrusted-limit outcomes
  through the OpenCode publication path, from "publishes when the whole invocation
  fits the context limit with headroom" to "gates nothing for a model models.dev
  cannot name, although its usage sample inverts to the 128k default".
- `packages/opencode-plugin/src/hooks/context/transform-session-client.test.ts`, in the
  group "under a gate that has the provider's count", judges candidates whose
  count and charge stand on different sides of the limit, with and without a
  count.
- `packages/pi-plugin/src/transform/pi-delivery.test.ts` drives a refusal through a
  real Pi session, in "leaves Pi's array unchanged when an invocation budget refusal
  declines the pass".
- `crates/daemon/tests/edit_receipts.rs:842-858` checks append allowance and
  replacement capacity before preparation. This is daemon boundary evidence,
  not proof that a host adapter validates its assembled invocation.
- Retired witness: `packages/pi-plugin/src/context-application-pi.ts` and
  `packages/pi-plugin/src/context-application-pi.test.ts` charged a system
  prompt slot under `pi-heuristic`. Both files are deleted on current HEAD.
  Pi's transform validates its message array. Its charge does not see the system
  prompt or the tool schemas.

## Failure scenario

An edit that fits its payload bound overflows the complete invocation. A host
adapter that invokes native token counting as fallback for this admission
projection also changes the separate byte-budget contract and can fail closed
for the wrong reason when the addon is unavailable.

## Timing windows and dependencies

The check runs synchronously on one assembled candidate before publication, on
OpenCode and on Pi. Its verdict depends on earlier requests of the session: the
count of the latest answered one, the record of what that one carried, which a
restart loses, and a hold behind a request over the limit by its charge that got no
complete answer.

## What a test must construct

- An OpenCode candidate larger than the incoming surface with a trusted limit
  one below its charged total, and no count.
- A count of the latest answered request on the other side of the limit from the
  charge, with and without a record of that request, with text since and with text
  beside the window.
- A request that only its count let in and that got no complete answer, and the
  next one.
- A candidate no larger than the incoming surface under a one-token limit.
- A model with no trusted reported limit.
- For Pi, a check that sees messages, tool schemas, and system prompt as one
  assembled invocation, plus a limit-minus-one case.

## Investigation log

### Q: Does current OpenCode source validate the whole candidate before edit?

- Sources examined: `invocation-budget.ts`, `transform-session-client.ts`, and
  their focused tests at the lines above.
- Findings: yes. Every candidate entry contributes its UTF-8 byte length to the charge, and
  the validation precedes in-place replacement.
- Missing evidence: none for the OpenCode byte-budget path.
- Conclusion: resolved with answer - OpenCode remains default-production and
  exercised.

### Q: Does Rust or current Pi source prove the Pi host-adapter clause?

- Sources examined: deleted-path checks for `context-application-pi.ts` and
  `context-application-pi.test.ts`, current Pi build entries, and
  `crates/daemon/tests/edit_receipts.rs:842-858`, and `pi-transform.ts`.
- Findings: in part. Rust checks daemon capacity. Pi's transform runs the shared
  check over the message array it returns, and real Pi sessions exercise it. The
  system prompt and the tool schemas stay outside its charge. The provider's
  count, where it decides, holds them as the latest answered request had them.
- Missing evidence: a check of the whole assembled Pi invocation.
- Conclusion: resolved for the message array, unresolved for the rest.
