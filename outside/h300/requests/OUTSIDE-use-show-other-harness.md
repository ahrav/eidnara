OUTSIDE use: show sends a person to the harness for the time and does not say which harness: `opencode export` refuses a Pi session's id

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h300 (use, usability), bet "do what it says", for the source's statement O5.5 (one person with both harnesses). Build: `origin/main` at `a611e993f0d3`, installed by the README's Install block on this x86_64 host, Pi 1.10.0 and OpenCode 1.19.6 on one project and one data root, a scripted Bedrock peer. One run of each line.

**The sentence**, the last line of every `/eidnara-memory-mark show <id>`: "This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`."

**In OpenCode, for a rule that was stated in Pi:**

```
> /eidnara-memory-mark show mem_c6656e6e7dc4cd1b1cc4b0325439ed02
- mem_c6656e6e7dc4cd1b1cc4b0325439ed02
  block: User stated: The billing service owns payouts, and never refunds.
Source, as the stored line names it:
  who spoke: the user
  session: 01a2c481-c930-73c0-94d2-819ecf7492eb
  message: 3552b9c8
  quoted sentence: "The billing service owns payouts, and never refunds."
It can enter the block.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.

$ opencode export 01a2c481-c930-73c0-94d2-819ecf7492eb
Error: Unexpected error
Expected a string starting with "ses", got "01a2c481-c930-73c0-94d2-819ecf7492eb"
```

The person sits in OpenCode, reads "OpenCode in `opencode export`", and the id that show printed is in a form that command does not take. Nothing in the answer says that the session is Pi's. (`opencode export` with no argument opens a picker of OpenCode's sessions, which does not hold it.)

**Where the sentence does hold.** For a rule stated in OpenCode, show prints "session: ses_d3b7b1c3fffey9q5w96RP4vHx8" and "message: msg_2c484e5c9001fhYoRCoaJWMZJ1", and `opencode export ses_d3b7b1c3fffey9q5w96RP4vHx8` holds that message with `"time": {"created": 1798593373641}`. For a rule stated in Pi, read in Pi: `grep -rl 5d8b2079 ~/.pi/agent/sessions` finds the file `…/sessions/--<path>--/2026-12-30T00-26-35-469Z_01a2c457-744c-7523-97a0-43ceac4d18d6.jsonl`, whose line for the message has `"timestamp":"2026-12-30T00:26:35.856Z"`; the sentence names neither the directory nor that the file's name begins with the session's start.

**Where.** `packages/opencode-plugin/src/shared/memory-show.ts` near line 158.

**What I would change.** The sentence that would have been true, chosen by the form of the stored session id: for a Pi session "This answer says no time. The session is Pi's: its file is ~/.pi/agent/sessions/…/<start time>_01a2c481-….jsonl, and the line with \"id\":\"3552b9c8\" has the time."; for an OpenCode session "… run `opencode export ses_…` and look for \"id\":\"msg_…\"."

Records: `~/research/outside/out/c12-03-oc-show.txt`, `c12-04-export.err`, `c12-06-oc-show2.txt`, `c12-08-export.json`, `c12-07-export-noarg.txt`, `c3-01-told.txt`.
