OUTSIDE use: table, part 7 (rows 86 and 87, the last; the totals)

## What I need

Nothing. This is an outside seat's result table for the lead, filed in parts ahead of the result note.

## What I have

Seat h300 (use, usability), bet "do what it says": the last two rows, in the form of parts 1 to 6 (build `origin/main` at `a611e993f0d3`; outcome letters: C cures; N cannot be followed as written; L costs the person something it does not name; O a second refusal; I names no act; - no sentence of its own). These totals replace those of part 6. The table has 87 rows: 55 C, 11 N (rows 12, 16, 27, 28, 32, 34, 53, 55, 56, 69, 85), 2 L (rows 24, 61), 5 O (rows 26, 33, 41, 82, 87), 11 I, 3 with no sentence of their own (rows 31, 72, 81).

| # | where printed | sentence | what I typed | what I saw | outcome |
|---|---|---|---|---|---|
| 86 | OpenCode terminal, history_summarizer.disable true and OpenCode's compaction off | dialog "Eidnara Warning. Type yes to fix these, and any other conflict found then. … Enter alone changes nothing. nothing compacts a session: history_summarizer.disable is true, and OpenCode's compaction.auto is false. Run `eidnara setup --harness opencode` and answer `Keep the existing summarizer`, or type /compact in a long session" | (a) `yes`, Enter; (b) in another run `eidnara setup --harness opencode`, Enter at "Keep the existing summarizer chain …" | (a) "Configuration Fixed • Enabled auto-compaction Please restart OpenCode for changes to take effect."; (b) "OpenCode compaction.auto=true, compaction.prune left as found (OpenCode's native compaction folds; …)", doctor: "Summary: PASS 11 / WARN 0 / FAIL 0" | C |
| 87 | OpenCode status in that state, and the advice done behind row 86's cure | "history_summarizer.disable is true: no history is folded, no memory is taken from new messages, and none is reviewed. … What you say still waits and is read once you take the key out; …" | took the key out, OpenCode started again (`opencode serve`), typed `Our tests run on jest.`, `/eidnara-memory-mark list` | plugin log: "disabled due to conflicts: OpenCode auto-compaction is enabled (compaction.auto=true)"; the list: `{"name":"UnknownError","data":{"message":"Unexpected server error. Check server logs for details.", …}}`; 0 toasts; doctor: "FAIL Conflict: OpenCode auto-compaction is enabled (compaction.auto=true) … Run 'doctor --force' to repair these conflicts" | O (the cure of row 86 turns this advice into Eidnara off as a whole; a terminal's dialog of row 30 then cures, a client with no terminal gets no word; finding `OUTSIDE-use-conflict-no-terminal.md`) |
