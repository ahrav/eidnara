# p2-capture-job-and-decision-identity-derive-from-the-source-tuple

## Discovery trigger

Specification [#1130](https://github.com/ahrav/eidnara/issues/1130), existing-behavior record for S3, touchpoints C6 and D6. The U3 anchor id derives from the job id, so its stability matters.

## Evidence trail

`job_id` (`crates/memory-store/src/memory_capture.rs:138`) hashes a domain tag and the length-prefixed project, harness, session id, message id, role, and redacted text.

## Failure scenario

A job id that hashed raw text would let a stored digest confirm a guessed secret; an id that hashed a timestamp would duplicate memories on retry.

## Timing windows and dependencies

None.

## What a test must construct

The same source enqueued twice; a secret-bearing source; an out-of-grammar id; a retried publish asserting the same object ids; a statement that ends work in progress, asserting the ended revision's id.

## Investigation log

### Q: Do the cited checks exist at the branch tip under the cited names?

- Sources examined (current locations): `crates/memory-store/src/memory_capture.rs:957`; `crates/daemon/src/memory_capture.rs:12293`, `:12342`, `:14075`, `:14053`, `:14347`; `crates/daemon/src/lib.rs:25160`, `:27704`, first read on the branch based on `3a3b916b7`; `crates/daemon/src/memory_capture.rs:13385`, the test of an ended revision's id.
- Findings: Each cited line is the first line of the named test or function.
- Missing evidence: none.
- Conclusion: resolved with answer.
