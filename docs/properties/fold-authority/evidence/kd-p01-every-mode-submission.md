# kd-p01-every-mode-submission

## Discovery trigger

Proposed obligation KD-P01 of #1060's Property Catalog section B (KTD1).
Ticket #1062; PR #1069 (head `6d527babf`). Surface: Pi.

## Evidence trail

The original references below describe `07ea883b5`, the head of #1071,
which holds #1068 to #1071. The current rule and its tests follow them.

- The transform is built and the handler registered unconditionally
  ([Pi context registration](https://github.com/ahrav/eidnara/blob/07ea883b5078e0e5cb23cef5d2938a38b019fce3/packages/pi-plugin/src/index.ts#L565-L566)). One return precedes
  [the historical transform call](https://github.com/ahrav/eidnara/blob/07ea883b5078e0e5cb23cef5d2938a38b019fce3/packages/pi-plugin/src/index.ts#L578): a compaction-off event for a session with no
  admitted project identity (`!eidnaraFolds && !deps.projectIdentity`,
  [the identity guard](https://github.com/ahrav/eidnara/blob/07ea883b5078e0e5cb23cef5d2938a38b019fce3/packages/pi-plugin/src/index.ts#L572)), added by #1069 for the home directory without
  `allow_home_project`; every other event with a session id reaches the
  pipeline.
- Witnesses: `packages/pi-plugin/src/transform/pi-delivery.test.ts:184` (three
  passes for three events under an empty chain and under
  `compaction.enabled: false`), `:217` (zero transforms for a home-directory
  session without `allow_home_project` under both compaction-off modes),
  `:422` (an unresolved boot project),
  `packages/pi-plugin/src/transform/pi-context-handler.test.ts:247` (an
  unresolved routed project), and
  `packages/pi-plugin/src/index-env-guard.test.ts:54` (the entry registers
  `context` with no chain).

The current Pi route preparation lives in `packages/pi-plugin/src/index.ts`.
Only the first eligible context event can take a pending route wait. A timeout
records a declined pass before any transform. Release or replacement clears the
wait's ownership, and an aborted turn keeps the session's preparation available
while skipping its own transform. The subsequent context event can enter the
pipeline without claiming a second wait. The pending, timely, late, released,
replaced, and cancelled cases are in
`packages/pi-plugin/src/index-first-pass-route.test.ts`.

## Failure scenario

An off-mode event for a session with an admitted project identity that
returned before the pipeline delivered none of m0's blocks.

## Timing windows and dependencies

A route wait can decline before admission (KD-P01). A later admission refusal
is a decline inside the pipeline (KD-P07). Release and replacement can occur
after bind settlement and before the waiting event checks ownership.

## What a test must construct

The full runtime in each mode, an admission refusal, and a held preparation
across two context events. Independently exercise a deadline and release or
replacement before the waiting event resumes.

## Investigation log

### Q: Does the subagent entry still register no handler?

- Sources examined: `index-env-guard.test.ts:38`.
- Findings: Yes; the environment guard returns before any registration.
- Missing evidence: None.
- Conclusion: resolved with answer.
