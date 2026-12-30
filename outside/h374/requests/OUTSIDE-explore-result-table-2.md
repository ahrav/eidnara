OUTSIDE explore: result table, part 2 of 3: every run of selection, of the fold, of a terminal session and of Pi

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h374; the builds, the rig and the place of the records are as part 1 names them (Build A `cd8a1ac191`, the head of
#2167; Build T the default branch's tip, `225fe36e0c`).

| # | Cell | Build | What I did | What I saw | For O5.2 |
| --- | --- | --- | --- | --- | --- |
| 33 | `noinfer-1` (plain gateway) | A | Bind with `capture` and without `infer`, then an `offer` | `"unsupported":[{"operation":"capture","reason":"needs_inference"}]`; `offer` `denied` | Bind's answer names what the binding lacks, as the contract says |
| 34 | `cap-21-subdir` | A | a session two levels below the project's root | the hook's Bind maps the event's `cwd`; the rule is found by a binding of the root (`{"found_from_the_root":1}`) | |
| 35 | `cap-22-home` | A | a session in the home directory | the hook's Bind: `"refusal":"directory_unresolved"`; nothing handed in | a hook host needs the unmapped Bind there, which this one does not make |
| 36 | `sel-1` | A | selection alone: the typed message as one Find's query, a Read of each result, the records on standard output | 1 result; 367 bytes; the rule's line in the model's first request under `UserPromptSubmit hook success:`; 15 ms of the hook | for: context selection on its own |
| 37 | `tip-sel-1` | T | the same on the default branch's build, three seeded rules, no tool of Eidnara's registered | 1 result, 379 bytes, 16 ms; the request holds `- Never push to the branch h374main without the release checklist. [inferred] (mem_1d709f24899d5acd5f4e88e16ee65fe0@1, written by user)`; its tools hold none of Eidnara's | for: it needs nothing of an open branch |
| 38 | `tip-sel-2-nomatch` | T | a message that shares no word with a record | `"results":0`, 0 bytes, 12 ms | |
| 39 | `tip-sel-3-nohook` | T | the first message with no hook registered | no hook line; no request holds the rule | not met at the tip: nothing reaches the model unasked |
| 40 | `sel-2-32` | A | 53 records, limit 32 | 32 results, 6,035 bytes, 32 of 32 lines in the request, 50 ms | |
| 41 | `sel-3-pad100`, `-pad101`, `-pad102` | A | numbered lines behind the selection | 9,899 and 9,998 bytes reach the model whole; 10,097 do not: `Output too large (9.9KB). Full output saved to: …` and the first 20 lines | the harness's bound: 10,000 bytes a message |
| 42 | `sel-4-big` (3 runs) | A | about 360 records, limit 32 | 32 results, 6,131 bytes; 47, 48, 46 ms | |
| 43 | `sel-5-default` (3 runs), `sel-6-nomatch` | A | limit 8; a message with no shared word | 2 results, 491 bytes, 16, 16, 17 ms; 0 results, 0 bytes, 14 ms | |
| 44 | `paraphrase` at limits 3, 8, 32 | A | the 60 memories and 24 questions of `fixture-production-search.test.ts`; one Find a question | 13, 16 and 16 of 24 questions get the memory that answers them; 8 share no term with it and are absent at every limit; with no hook 0 | the measured comparison for the selection, and its limit |
| 45 | `fold-1` | A | `claude -p --continue "/compact keep the rules"` | `PreCompact` with `"trigger":"manual","custom_instructions":"keep the rules"`, two `SubagentStop`, `SessionStart` with `"source":"compact"`; no `UserPromptSubmit` | the events of a fold carry no history |
| 46 | `fold-2` | A | selection, then a fold, then a turn | at `SessionStart` with `compact`: `"again":{"given":2,"lines":2}`, 494 bytes; the request behind the fold holds the two rules under "given before its history was folded", and the first message's block is gone | the selection outlives the harness's own summary |
| 47 | `fold-3-erased` | A | one of the two erased (`workspace erase-record`: `"state":"done"`), a second fold | `"again":{"given":2,"lines":1}`; the next request holds the other rule once and the erased one nowhere | |
| 48 | `fold-4-precompact` | A | one line on the hook's standard output at `PreCompact` | both summary requests hold it behind `Additional Instructions:` and the user's own | a host can ask the harness's summarizer; it cannot make the summary |
| 49 | `tty-2` | A | a terminal session: a typed line; a pasted block with a typed tail; a line typed during a turn of 6 s; Esc during a turn; text behind it; `/clear`; a line; `/exit` | 7 submits; the paste is `prompt` inline with the tail (108 bytes), stored `User stated: Always deploy through the gate h374tty2.`; the line typed during a turn is a submit behind that turn's `Stop`; Esc raises no `Stop` and puts the prompt back into the input; `/clear`: `SessionEnd` `clear`, `SessionStart` `clear` with another `session_id`; `/exit`: `SessionEnd` `prompt_input_exit` | capture holds in a terminal session; a paste is handed in as the user's |
| 50 | `tty-3` | A | `! echo h374bang` in an empty input | no `UserPromptSubmit`; the command ran, the model answered, `Stop` | a shell line is no submit |
| 51 | `tty-4`, `tty-5-fixed` | A | a typed rule, Esc, the input emptied, `/clear`, a line, `/exit`; then the same under one host session name | `{"h374tty9":0}`; `{"h374tty10":1}` | against, for a host that binds the harness's session id |
| 52 | `tty-11-work-wait`, `tty-12-detached` | A | a second line typed while the first turn's `Stop` hook runs the work (5 s a piece); then the work in a process of its own | from the second submit to its turn's end 8,399 ms with a `Stop` hook of 10,346 ms; 78 ms with a `Stop` hook of 4 ms; all four sentences stored | the work must not run in the hook's own process |
| 53 | `tty-13-origin` | A | the session file's entry of a typed line, read by the hook | at the submit `"no entry yet"`; at `Stop` `{"promptSource":"typed","kind":"human"}` | |
| 54 | `tty-1`; `records/broken/driver/` | A | a paste and its Enter in one burst; four runs that typed a line and its Enter in one burst, the control with no work among them; one that typed behind the hook and not during it | the harness did not take the Enter of a burst, with or without any work | nothing: the driver's doing |
| 55 | `pi-noname` | A | Pi 1.12.0 with `@eidnara/pi` in the project, the user's file with no name | one request of 17,615 bytes: `<session-history></session-history>`, no `<project-memory>` block | what the hook captured does not reach a session with no name |
| 56 | `pi-named` | A | the same with `"principal": "me"` | one request of 30,072 bytes; a `<project-memory>` block of 74 lines, each `(for this user alone) User stated: …`, line 46 the pasted block's sentence; none `Relayed text` or `Assistant reported` | for: capture by the hook feeds the plugin's selection; against: a paste rides along as the user's rule |
| 57 | `final-1` | A | the hook's last form, headless: a submit is only noted; at `Stop` a process of the hook's own settles each noted prompt by the session file's word, hands in and asks the work | the typed sentence: `"settled":{"handed_to_the_spool":1,…}`, `"from_spool":{"parts":1,"accepted":true}`, `taken`, `User stated: … h374final1.`; the harness's notice: `"dropped_as_the_harness_own":1`, `{"word":"h374final2","n":0}` | the notice is never handed in |
| 58 | `final-2` | A | the same with the selection off | the submit takes the hook 1 ms, the `Stop` hook 4 ms; the process of its own hands in and works in 190 ms; `{"h374final5":1}` | nothing of capture stands between a submit and the model's request |
| 59 | `tty-14-final` | A | the last form in a terminal session: a typed rule; a rule whose turn is interrupted with Esc; the input emptied; `/clear`; a line; `/exit` | at `SessionEnd` with `"reason":"clear"`: `"settled":{"handed_to_the_spool":1,…}`, `taken`; `{"word":"h374final4","n":1}` | the rule that row 51 lost is kept |

The findings behind these rows: `OUTSIDE-explore-hook-select` (36 to 43), `OUTSIDE-explore-hook-select-paraphrase`
(44), `OUTSIDE-explore-hook-fold` (45 to 48), `OUTSIDE-explore-hook-terminal-session` (49 to 51),
`OUTSIDE-explore-hook-work-holds-next-turn` (52), `OUTSIDE-explore-hook-origin-in-session-file` (53),
`OUTSIDE-explore-hook-capture-reaches-pi` (55, 56), `OUTSIDE-explore-hook-last-form` (57 to 59). Rows 33 to 35 are new
in this table.
