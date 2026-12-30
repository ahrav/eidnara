OUTSIDE use: for three ways of breaking the file the doctor names line 1, column 1, and the fault stands on line 3

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h348 (use, usability), 30 December, for the source's statement O3.3 (the repair of a file that cannot be read, by the words shown). **The run:** origin/main `3f3e86067` installed by the README's Install block, host x86_64; `eidnara doctor --harness pi` and `--harness opencode` in the person's environment, over the 14 ways of `OUTSIDE-use-table-1-ways.md` in which the person's file does not parse. A file that does not parse lists every tool, and both sessions send the person to the doctor ("Run `eidnara doctor` for details.").

**What I saw.** The file, lines 1 to 4 (the way e29, underscores escaped as a rendered Markdown page shows them):

```jsonc
{
  "$schema": "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json",
  "retention": { "transient_tools": ["mcp\_\_github\_\_*", "bash"] },
  "history_summarizer": { "model": "…" }
```

The doctor: "FAIL user eidnara.jsonc is invalid JSONC: Refusing to overwrite unparseable config …/eidnara.jsonc at line 1, column 1: Bad escaped character in JSON at position 5 (line 1 column 6)". The fault stands at line 3, column 42 (the first backslash); the sentence holds two places and neither is it. The daemon has the place: its log reads "config file …/eidnara.jsonc is not valid JSONC (invalid escape at line 3 column 43); it turns memory off for every session that starts before it reads, …", and for the single quotes "(key must be a string at line 3 column 3)".

| Way | The doctor's place | Where the fault stands |
|---|---|---|
| single quotes, `'retention': { 'transient_tools': ['bash'] }` (e04) | "at line 1, column 1: Unexpected token ''', \"'retention'\" is not valid JSON" | line 3, column 3 (line 4 in OpenCode's file, which has one more line above) |
| half an emoji as an escape, `"\ud83d"` (e28) | "at line 1, column 1: Invalid JSONC" | line 3 |
| Markdown underscores, `"mcp\_\_github\_\_*"` (e29) | "at line 1, column 1: Bad escaped character in JSON at position 5 (line 1 column 6)" | line 3, column 42 |
| the other 11 (a missing comma, two commas, a semicolon, keys without quotes, a `#` comment, a second object, a missing brace, a comma missing inside the list, an empty file, the list alone, a comment alone) | the line and column of the fault or of the first character behind it ("at line 3, column 45: Unexpected token ';'", "at line 4, column 3: Unexpected token '\"'") | as named |

Pi's session says "failed to load config: Invalid JSONC" for 13 of the 14 (for the list alone: "config root must be a JSON object, got array, 1 item") and names no place. The daemon's log holds the right line and column in each of the three, and the person is not sent to it.

Each of the 14 FAIL lines begins "Refusing to overwrite unparseable config", in a doctor that was run without `--force` and was asked to write nothing.

**Where it stands in the code.** The doctor's parse of the user file in `packages/cli/src/commands/` (the message "Refusing to overwrite unparseable config" with its "at line …, column …"): where the tolerant parser gives no offset of its own, the place falls back to the start of the file, and for a bad escape the number is the offset inside the string. I read the outputs and did not trace the function.

**What I would change.** Where no place is known, say none ("the file does not parse: <message>") in place of "line 1, column 1"; for a fault inside a string give the string's own line and column; and keep "Refusing to overwrite" for the run that was asked to write.

**Limits.** A wording finding of the repair's path: all 14 files keep nothing of any tool (0 files hold a word) and each is repaired with one start once the fault is found. One run a way and harness. Records: `~/research/outside/h348/run/p-e04.doctor`, `p-e28.doctor`, `p-e29.doctor`, the `o-` files of the same names, and the other 11 beside them.
