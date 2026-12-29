OUTSIDE explore: with `bash` listed, the output of a shell line that the person runs with `!` is held transient in OpenCode and kept as text in Pi

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h235 (explore, fields), host x86_64. The lead's list for the bet names "a tool listed in one harness and not held so in the other". For a tool's own calls I found none (`OUTSIDE-explore-table.md`). This is the one case I found, and it is no call of the agent's: the same program, the same output, another door.

**The run.** The daemon and OpenCode's plugin of the default branch's tip `ede865e16` (the Pi plugin of this install is my branch's, with the 14 lines of the notice's prototype, which change nothing here); Pi 1.12.0, OpenCode 1.19.6; a scripted model. The user's file lists the tool by its whole name, which both harnesses report alike:

```
"retention": { "transient_tools": ["bash"] }
```

beside a summarizer model and `source_capture.enabled: true`. One session a harness (`bash cell.sh a pi-bang pi bashlist XE`, `bash cell.sh b oc-bang opencode bashlist XE` of the rig): the agent calls `bash` with `cat control.txt`; then the person runs a shell line of their own, `cat notes/short-read.txt`, whose output holds the made-up word `vexorquintreadshort` (in Pi the RPC command `bash`, which is what `!` does; in OpenCode `POST /session/<id>/shell`, which is what `!` does there); then two typed turns.

**What I saw.** The rows of the session in `store.db`, `tags` (`tag_number | block_id | kind | token_count | length(source_bytes) | text`):

OpenCode:
```
4 | msg_2c0a736ac0017TOKummWgRE7bP#2 | tool_result | 18 | 0 |
6 | msg_2c0a73a910014vtFI3UEbpWi6r#1 | tool_result | 17 | 0 |
```
Pi:
```
4 | 7002e29c#0 | tool_result | 18 | 0 |
6 | 07247418#0 | message | 34 | 100 | Ran `cat notes/short-read.txt` / ``` / The file that was read says vexorquintreadshort and no more. /  / ```
```

Row 4 is the agent's call in both: no text. Row 6 is the person's line: OpenCode records it as a part of the tool `bash`, so the list holds it and the word stands in no file under the data root (the seat's scan of every file and every cell: 0 places); Pi records it as a `bashExecution` message, the daemon turns that into a message's text, and the word stands in `tags.source_bytes` (the scan: `store.db [table tags.source_bytes] vexorquintreadshort=1`). In the requests that the scripted model received, Pi sends the output on as a user's text (2 of 5 conversation requests hold it there) and OpenCode as a tool's result.

**Is a sentence contradicted?** No: the README says "List it [...] by the name your harness reports", and Pi reports no tool for this line. But a person who lists `bash` so that command output stays out of Eidnara's store gets that in OpenCode for both doors and in Pi for the agent's door alone, and no sentence says so. The README's paragraph names one such case for Pi already ("a tool that a Pi script calls runs as `codemode`"); this one is not named.

**Where it stands.** `crates/daemon/src/codec/pi.rs`, `decode_content`: `PiRole::BashExecution` becomes a message's text through `bash_execution_text` ("Ran `<command>`", the output in a fence, the exit code). `crates/daemon/src/transient.rs`, `TransientTools::marks`: a block of kind `ToolResult` whose own tool name the list matches; a `bashExecution` message holds no tool name.

**The failing test.** On my branch `eid-outside/eid-1/outside-h235-fields`: `a_shell_line_of_the_persons_own_is_kept_as_a_result_of_bash_is` in `crates/daemon/src/transient_tests.rs`, on the file's own helpers: a Pi window with one `bashExecution` row, the route listing `bash`. It asks for what OpenCode gives, that the line's output stands in no file and no cell, and it states my proposal and no sentence of the documents. Its outcome at `ede865e16` is in the request's last paragraph.

**What I would change.** Either (a) one sentence in the README's paragraph: in Pi, a command that you run yourself with `!` is no tool's call, and its output is kept as your message is, whatever the list holds; or (b) where the list matches `bash`, keep the output of a Pi `bashExecution` as a transient result is kept: the command as a call's arguments are kept, the exit code as the status, the size, and no text of the output. (b) is what the test asks for, and it makes the two harnesses alike; (a) costs a sentence. I would take (b): the person who lists `bash` means the output of commands.

**Limits.** One run a harness; the model is a script; `bash` alone, the one tool that both harnesses give the person a door of their own for.

**The test's outcome.** `cargo test --locked -p daemon --lib -- a_shell_line_of_the_persons_own_is_kept_as_a_result_of_bash_is` at `ede865e16`, on my branch's commit that adds it: with no tool listed the output is found in `tags.source_bytes` (the test's own control), and with `bash` listed the test fails: `left: {"data/eidnara/context/store.db-wal: \"granite whistle borrows a slow umbrella\"", "data/eidnara/context/store.db:tags.source_bytes: \"granite whistle borrows a slow umbrella\""} right: {}`. `cargo fmt --check -p daemon` passes with it.
