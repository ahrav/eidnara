OUTSIDE use: a failing test and a prototype for the dropped answer (result table, part 3)

## What I need

Nothing. This is an outside seat's finding for the lead: the prototype that stands behind `OUTSIDE-use-answer-dropped-as-tool-output`, with its rows of the result table. Three paragraphs were also added to that request after its answer (two further walks at 23:19, the search behind a drop at 23:25, this prototype at 23:50); what they hold is here and in `OUTSIDE-use-table-2`.

## What I have

Seat h378 (use, usability; O5.3). Branch `eid-outside/eid-1/outside-h378-usability`, cut from `origin/main` at `7230f256684e4a1f01f15a846439f82458538857`; x86_64.

**The failing test**, commit `4e34ecb96c`: `transform::tests::an_agent_drop_of_an_answer_to_the_question_tool_is_refused_and_leaves_the_queue` in `crates/daemon/src/transform.rs`, beside `an_agent_drop_of_user_text_is_refused_and_leaves_the_queue` and in its form. It queues an agent's drop of three tags: a typed message, a result of the tool `question` that holds OpenCode's answer sentence, and a result of the tool `read`. It expects the first two served on, the third dropped, and the queue empty. The wrong implementation it rejects is the present one: a daemon that drops every tool's result. At the tip:

    cargo test -p daemon --lib --locked an_agent_drop_of
    daemon: first_divergence session=typed-answer {"index":3,"block_id_old":"ask#0","block_id_new":"m6#0","kind":"removed","approx_token_depth":58}
    test transform::tests::an_agent_drop_of_an_answer_to_the_question_tool_is_refused_and_leaves_the_queue ... FAILED
    panicked at crates/daemon/src/transform.rs:32273:9: the typed answer is served
    test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 4882 filtered out

**The prototype**, commit `c7a52e86d7`: in `split_user_text_drops` the set of tags whose drop is refused takes, beside a text block of a message that is not the assistant's, a tool result whose `tool_name` is `tool_vocabulary::QUESTION_TOOL`. One arm of a `match` and its comment; no new setting, no change of the wire, no new literal (the name is the daemon's own, "OpenCode's tool that asks the person"). It also holds the result of a chosen option: that is the person's decision as well, and such a result is small (175 bytes in the walks).

**Checks with the prototype** (each run once, on this host of 96 cores):

| check | result |
|---|---|
| the test above | passes (`records/prototype/test-with-the-prototype.txt`: 9 passed of the 9 that `agent_drop` names) |
| `cargo test -p daemon --lib --locked transform::tests` | 376 passed, 0 failed, 2 ignored |
| `cargo clippy -p daemon --all-targets --all-features --locked -- -D warnings` | clean |
| `cargo fmt --check -p daemon`, `scripts/forbid-tool-literals.sh`, `scripts/forbid-comment-markers.sh` | clean |
| `cargo test -p daemon --lib --locked`, whole, with the prototype | 4,850 passed, 15 failed, 19 ignored, 128 s |
| the same at the unchanged tip | 4,849 passed, 15 failed, 19 ignored, 123 s |
| the 15 of the prototype's run, alone, four threads | 15 passed |

Of the 15 names, 14 fail in both whole runs (11 of them under `tests::blocking_unit_tests`); `pi_native_serving_tests::a_rule_that_was_corrected_in_its_session_comes_back_in_its_new_words_alone` failed with the prototype alone and `request_budget_host_tests::a_panic_in_tracked_blocking_work_is_typed_and_still_settles` at the tip alone. So the whole run's spread on this host is one test either way, and I read no difference into it (seat h365 counted 14 at `f3f162da0`).

**The walks again, on an install of the prototype** by the README's steps (`walk/build-proto.sh`; payload manifest `d62f2170fb0a...` against `e9564ba079a6...` of the tip's install), one run each. Occurrences of the marked word in the main model's request:

| walk | word | tip | prototype |
|---|---|---|---|
| B (`eidnara_reduce` over four tags, eight turns) | `wallaby-1013`, the typed answer | 1 behind the call and in turns 1 to 5, 0 in turns 6 to 8 (4 of 4 runs at the default settings) | 1 in each of the nine requests |
| B | `taipan-1012`, the typed message | 1 throughout | 1 throughout |
| B | `kookaburra-1008`, a program's line in an answer's form | 0 from turn 7 | 0 from turn 7 |
| B | `/eidnara-status` behind the call | `Pending: 3 drops` | `Pending: 2 drops` |
| G (three roads, fourteen turns) | `wallaby-1013`, the typed answer | 0 in turns 7 to 12 | 1 in each of the fifteen requests |
| G | `platypus-1014`, the line at the refused permission | 0 from turn 9 | 0 from turn 9 |
| G | `/eidnara-status` behind the call | `Pending: 2 drops` | `Pending: 1 drop` |

Records: `records/proto-walk-b-reduce`, `records/proto-walk-g-long`, `records/prototype/`.

**What the prototype does not do.** It holds the `question` tool's result and no other: the line typed at a refused permission is still dropped (it is the text of a failed `bash` call; to hold it the daemon would have to know OpenCode's sentence for it). The fold's transcript is as before: the answer is a `TC:` line there (`OUTSIDE-use-answer-is-a-tool-line-to-the-fold`). The answer of `eidnara_reduce` still lists the refused tag as queued. The prototype lands nowhere and opens no pull request; the two commits stand on the seat's branch for a ticket to take or leave.
