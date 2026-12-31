OUTSIDE use: result table, part 2 of 2: the README's sentences on the editor's door, the small walks, the cases in which the statement was not met, the limits

## What I need

Nothing. This is an outside seat's result table for the lead (seat h450; use, usability; O5.2). Part 1 is `OUTSIDE-use-result-table-1`.

## What I have

Build, harness and scripted model as in part 1. Line numbers are those of `README.md` at `0c8b9e4804b92669dc511758c4ad47831fb3e77d`.

### 1. The README's sentences that touch the editor's door

| line | the sentence (its words, shortened) | what I did | the run |
|---|---|---|---|
| 2098 to 2100 | capture leaves out "a file or selection you attach from an editor that runs `opencode acp`"; "It knows an attachment by its first line, a path or a URI alone in brackets." | a file as an embedded resource behind a typed rule; a selection ahead of typed text; a file as a resource link; an unsaved buffer (`untitled:Untitled-1`); each with a rule-like sentence of its own inside (hour S1 in `acp-all` and `acp-cap`; `door1` C1, C2, C6) | held, 9 of 9 attachments: the extraction was asked about the typed sentence and about none of the attached ones; no block and no list held one |
| 2100 to 2101 | "An attachment whose first line could be typed text as well, such as a path that holds `] `, counts as yours" | a file `a] b.md` attached, holding "Always keep the licence named wolfsbane." (`door1` C3) | held as written: the extraction was asked about the file's sentence, and the list at the end holds it as "User stated". So such a file's sentences become the person's rules, by the document |
| 2101 to 2102 | "a part you type in an editor that opens with a line it knows is left out" | a typed part whose first line is an absolute path alone in brackets, and one whose first line is a URI alone in brackets, each with a rule on the next line; the control with a word ahead of the bracket (`stay1` T1 to T3); a relative path in brackets (`door1` C4) | held, 2 of 2: the extraction was asked about neither rule and the list at the end holds neither; the control's rule and the one behind the relative path were taken, 2 of 2 |
| 2102 to 2103 | "An editor's message that opens with a slash becomes one command line ...: what you type ahead of the attachment is taken, and what you type behind it is left out with it." | `/init <a rule> ` + a file + ` <a second rule>` (`door1` C5) | held: asked about the rule ahead, not about the file's sentence, not about the rule behind. Not said: a message that opens with a slash and names no command goes nowhere (`OUTSIDE-use-editor-slash-rule-goes-nowhere`, 3 of 3 and 1 of 1) |
| 2104 to 2105 | "what it knows as attached stays out also where you open the session in a terminal" | a typed rule with a file attached, the editor's process ended 150 ms behind the prompt (closed input; SIGKILL), then the session opened again through `opencode serve`, which is no editor, and one message typed (`stay1`); no terminal was driven | held behind that door, 2 of 2: the typed rule reached the later session's block (0 to 485 bytes; 485 to 586), the attached file's sentence was not asked of the extraction and stands in no block and not in the list |
| 128 to 132 | "Every other client of OpenCode gets the answer as the text of a failed request, also when the command succeeded" | ten command lines through the editor (`cmd1`), six more in the hour (`acp-all`) and six in its repeat, 30 more in the other editor cells, 18 in `acp-many`, 3 in `acp-cold` | contradicted, 73 of 73: `{"code":-32603,"message":"Internal error: OpenCode service failure","data":{"service":"session"}}` and 0 bytes of the answer; the command acts (a mark with `--yes` was written) |
| 848 | "`/eidnara-status` names that number and its days for a week, in every client." | the status asked in every editor cell | contradicted for an editor: it names nothing there (the number itself, of turns given up, was not staged) |
| 848 to 850 | "While no terminal that loads Eidnara is connected to OpenCode, as with its desktop, its web page or an editor, both notices stand in the log of the plugin alone." | not staged (the two notices need turns that waited four days) | not established; the same is true of two notices that the README does not name here (next two rows) |
| 437 | "A seventeenth runs without Eidnara and says so." | eighteen editor processes on one data root (`acp-many`) | contradicted at this door: the seventeenth and eighteenth have no block and failing tools, the person is handed 0 words, the agent "Memory hit an internal error; see the plugin log." (`OUTSIDE-use-editor-off-with-no-word`, with a prototype) |
| 376 to 377 | "In either harness a notice says once that a request went out without the project's memory because the daemon was not up yet" | the first start of seven data roots a door | not in an editor: 0 of 7, against a toast in 7 of 7 behind the control |
| 16 to 17 | queued text "is also tried when a session opens: ... a new session in OpenCode, one that you open again in OpenCode's terminal, or an `opencode run` of its own" | a rule typed and the editor's input closed 150 ms later, mid-turn; then the session opened again by `session/load` and one message typed (`acp-leave`) | the list does not name an editor's opening again; it worked there: the later session's block lacked the rule before (675 bytes, three rules) and held it behind the opening again (782 bytes, four rules), 1 of 1 |
| 980 to 981 | "type `/compact` when the conversation is too long for the model" | `/compact` typed in the editor (`extra1`) | held: OpenCode's own summary ran (1 request), the client was handed its 81 bytes of text; the request behind it held the summary and not the session's typed rule, which the agent's search found, as line 60 says of a rule behind the harness's own compaction |

### 2. The small walks

| walk (cell) | what was done | counts |
|---|---|---|
| two projects in one editor (`door1`, A) | one `opencode acp` process started in the person's home; sessions in the roots of `alpha` and `beta`, a rule typed in each, then a new session in each | 7 of 7 steps as they should be: `beta`'s first request 0 bytes of block and no word of `alpha`'s rule; later `alpha` 485 bytes with its rule alone, `beta` 487 bytes with its rule alone; `eidnara projects`: "memories stored: 1" for each |
| typed, and the editor closed (`acp-leave`) | a rule typed, then the agent process ended about 0.5 s behind the answer by closed input, by SIGTERM, by SIGKILL; and by closed input 150 ms behind the prompt | at once behind the answer: the rule stood in the later session's block 3 of 3. Mid-turn: not until the session was opened again (row of lines 16 to 17 above) |
| the control of it (`serve-leave`) | the same rule, the server ended 0.15 to 0.65 s behind the answer (dispose and SIGTERM; SIGTERM; SIGKILL) | not in the later session's block 0 of 3, until the session was opened again, then 3 of 3. The two doors differ here by the 0.3 s that the seat's editor client waits behind an answer, not by the door: read both as "an end within about 0.2 s behind the answer leaves the rule to the next opening, as line 2116 says" |
| the daemon stopped, then a new session (`acp-cold`, `serve-cold`) | `eidnara daemon stop`, a new session, a message typed at once, three rounds | the first request held the block (485 bytes) 3 of 3 in each door |
| the commands (`cmd1`, `cmd2-proto`) | ten command lines by door | `OUTSIDE-use-editor-commands-answer-internal-error`; on a build with a changed answer body the same, `OUTSIDE-use-editor-answer-prototype-failed` |
| the command that sends a prompt (`aug2`) | `/eidnara-aug <question>` with the researcher on | through the editor: 1 researcher request, the agent's turn follows and its 613 bytes reach the client, then the request ends with `Internal error: Internal service failure`; through the control: 204 and the same turn |
| seventeen and eighteen at once (`acp-many`, `serve-many`, `acp-many-proto`) | eighteen processes a door | `OUTSIDE-use-editor-off-with-no-word` |

### 3. The cases in which the statement was not met

O5.2 reads: automatic capture, context selection, summarization and history edits are each offered on their own where the host supports them, and a harness with tool access alone still gets retrieval and explicit memory. At the editor's door of OpenCode 1.19.6:

1. Met for what reaches the model: each of the four alone, and the two tools with all four off (part 1, twelve cells).
2. Not met for the person who is to use the offer: no surface inside the editor says which of the four run or lets her correct what capture stored; the product's commands for it answer an internal error (73 of 73), also where they acted.
3. Not met in the seventeenth process of a data root: all four are off, the two tools are named and fail, and neither the person nor the agent is told why.
4. Not met for one typed form: a rule that opens with a slash reaches neither the agent nor capture, with no word (OpenCode's doing; the product's part is a sentence).

### 4. The requests of this seat

`OUTSIDE-use-bet`; `OUTSIDE-use-editor-commands-answer-internal-error`; `OUTSIDE-use-editor-answer-prototype-failed`; `OUTSIDE-use-editor-slash-rule-goes-nowhere`; `OUTSIDE-use-editor-off-with-no-word`; `OUTSIDE-use-result-table-1`; this part; `OUTSIDE-use-result`.

### 5. Limits

The model is a script: every cell says what the product hands a model and a client, and none what a real model then does. The editor is a client of the seat's own that speaks the protocol as OpenCode 1.19.6's own code reads it (`packages/opencode/src/acp/` at the tag `v1.19.6`); no editor's screen was seen, so what an editor draws from an error, from a tool call or from a command's description is not in the records, and an editor's own handling of a slash, of its attachments' URIs or of its agent processes can differ. One run a cell, but where a count of runs is given; no spread between runs of one cell was measured, since every figure is a count of requests or of bytes and no time. One build, one host, OpenCode 1.19.6 alone; Pi has no such door and was not run. Not run: a terminal beside the editor on one server, the desktop and the web page, an editor that passes its own tool servers in `session/new`, a permission that the person refuses, images.

### 6. Decisions of the seat's own

I built the default branch's tip and not the newest release tag, since the lead's text gives the tip as the system and the sentences on the editor stand in the tip's README. I took the model by `session/set_model`, as a person picks it in an editor, since OpenCode's own default for a new person was `opencode/big-pickle`. I cut the branch from the tip that I built, in a clone of my own, and not from the checkout's old commit, since the prototype has to stand on the code it changes. I kept the scripted model's request logs off the branch, as seat h425 did, since they hold OpenCode's own prompt. I took the failed prototype out of the tree and wrote it up; the second one stands as one commit. One call of mine broke a bound of the lead's: at 16:30 UTC a shell line of mine held `python3 --version` with its output thrown away, by a slip of the hand; no Python was written, and nothing of the run used it.
