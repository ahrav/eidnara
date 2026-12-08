# p2-capture-publish-and-session-delete-are-serialized

## Discovery trigger

Specification [#1130](https://github.com/ahrav/eidnara/issues/1130), existing-behavior record for S3, touchpoint C7. Refinement R5 added the gate-hold observation method.

## Evidence trail

`capture_commit_gate` is one `Mutex<()>` per daemon handler.

## Failure scenario

A publish that committed after the delete sweep would leave a deleted session's memory live. A failed-command task that committed after the delete of its session, having been handed off before it or while it held the gate, would write a fact after the delete's fence retired the session's place in the memo. A fact committed before the delete stands, and a pass handed off after the delete writes as before.

## Timing windows and dependencies

A checkpoint, a publish, or a failed-command task admitted before a delete that runs after it; a failed-command task handed off while the delete holds the gate; a delete that stops between its Kernel step and its memory-store delete, and its retry.

## What a test must construct

Hold the gate from a test thread, issue the competing operation, assert it has not committed, and release. The outcome follows the order of the gate's holders: a capture publish handed off before a completed delete commits nothing for the deleted session once it takes the gate, and a pass handed off after the delete publishes as before; a source publish commits only while the delete epoch its pass sampled equals the daemon's when it compares them under the gate, and the epoch is one counter for the daemon, so a pass publishes nothing when a completed delete of any session advanced the epoch between the sample and that comparison, also when it hands off after the delete, and a pass that samples after it publishes as before; a failed-command judgment that holds the gate first commits its fact ahead of the delete, and a failed-command task handed off before the delete, or while it holds the gate, commits nothing once it takes the gate. A delete that ends between its two stores fences the failed-command task and the named-file record of a pass observed before it: a source publish handed off before it may still commit, and the retry of the delete retires the deleted session's descriptors among what it published.

## Investigation log

### Q: Do the cited checks exist at the branch tip under the cited names?

- Sources examined: `crates/daemon/src/lib.rs:26818`, `:27156`, `:27368`, `:28027`, `:26543`;
- Findings: Each cited line is the first line of the named test or function.
- Missing evidence: none.
- Conclusion: resolved with answer.

### Q: Which checks cover the failed-command recorder as a holder of the gate?

- Sources examined: `crates/daemon/src/memory_capture/failures.rs:1829`, `crates/daemon/src/memory_capture/failures.rs:328`, `crates/daemon/src/memory_capture/failures.rs:1839`, `crates/daemon/src/memory_capture/failures.rs:4677`; `crates/daemon/src/memory_auto_delivery_tests.rs:8569`, `crates/daemon/src/memory_auto_delivery_tests.rs:7099`.
- Findings: The gate test pauses a judgment at a hook under the gate and observes the gate held and a `session.delete` of the session unfinished, there and again at a second hook between the judgment's reads and its commit. The delete test hands a task off, stops a delete between its two stores, and observes that the task writes nothing and that a fresh pass writes after the retry. The fence test observes both retirements of the session's memo entry over a memo and a gate of its own.
- Missing evidence: a test of a task that starts its gate wait while the delete holds the gate, a test that observes the fence's last retirement and its gate release as one step, and a test that observes the gate held through the commit itself and the memo update after it.
- Conclusion: resolved with answer.

### Q: Which spec lines moved?

- Sources examined: `crates/daemon/src/lib.rs` at `a0e3f2993` and at the branch tip.
- Findings: The specification cited 24820, 25158, 25363, 25911, and 24569; at the #1133 branch the same tests started at 24851, 25189, 25394, 25942, and 24600; the record cites their current lines.
- Missing evidence: none.
- Conclusion: resolved with answer.
