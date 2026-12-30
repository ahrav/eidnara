OUTSIDE explore: automatic capture through the harness's hooks, second part: the sentences a run contradicts, what I would change, and the limits

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

This is the second part of `OUTSIDE-explore-hook-capture.md` (seat h374; the run, the table of cells and the times
stand there). Branch `eid-outside/eid-1/outside-h374-system`, directory `outside/h374/`.

**Each sentence of the documents that a run contradicts, read as a sentence about the harness.** Each stays true of the
tool mode, which is what it names.

1. README, "Supported harnesses and platform", the row of Claude Code, column "Automatic capture": "no: the tool mode
   serves tool access alone". On the head of #2167 a Claude Code session's typed rule was captured (`cap-1`) with the
   tool mode registered beside the hook and unchanged.
2. README, the paragraph under that table: "With tool access alone the agent searches and reads the memory of the one
   workspace that the server's launch names, […] and that is all: nothing of its sessions is captured, […] A memory for
   such a harness is added in Pi or OpenCode on the same project, and its Find and Read then serve it". In `cap-1`,
   `cap-4-piped`, `cap-10-continue`, `cap-14-batch` and the 340 runs of the two fills, the memory was added in Claude
   Code itself and its `memory_find` then served it (`read-v2`).
3. The M7 specification (#2126), "What waits": "A capture tool for a tool-only harness: nothing brings it forward; a
   tool caller that states who typed a text would select its own authority." For a harness with hooks no capture tool
   is needed: the statement of who typed comes from the harness's own event, on a line that no tool caller writes.

What #2167's own document says held in every cell: "A binding of version 2 whose Bind listed `capture` and `infer`
among its `operations` and `memory` among its `sources` is served it", "The tool mode has no tool for a `capture`,
whatever its launch lists", and the README's new sentence "a host on the portable contract takes memory with a model of
its own" (no model was named in the user's file, and the capture worked).

**For O5.2.** The statement asks that automatic capture be "offered on [its] own where the host supports [it]". For the
one harness of another maker that the README's table names, the host supports it through hooks, and the run shows the
capture alone, with context selection, summaries and history edits off (there is no plugin). What is offered today is
the contract's request on an open branch and no hook program, no sentence of the README and no example: a user of
Claude Code who reads the table is told "no".

**What I would change.**

- T5 of the M7 specification (#2196, "A reference host captures by one command"): let that one command read a hook's
  event on standard input, so that the reference host is a harness that exists. The whole host here is 252 lines of
  TypeScript and ten lines of settings. The command needs four members of the event (`prompt`, `prompt_id`,
  `session_id`, `cwd`) and, for the work, a way to run one prompt on the harness's model with no tool and no hook
  (`claude -p --bare --system-prompt … --tools ""`).
- The README's table: say in the row of Claude Code that the cell is the tool mode's, and name the hook road beside it
  once a build serves `capture`, with its conditions (the next point).
- State the hook's must-nots where the road is documented, since each showed in a run: the inner run that does the
  leased work is no user (`cap-8b-inner-noguard`); a `UserPromptSubmit` event is not always typed, and a piped prompt
  cannot be told from a typed one (finding `OUTSIDE-explore-hook-not-typed`); one host session name for the project, or
  a part can wait unread (finding `OUTSIDE-explore-capture-left-part`); the reader's launch lists version 2 and the same
  principal, or it finds nothing and its report reads `complete` (finding `OUTSIDE-explore-capture-reader-version`);
  the work is asked for behind several messages and not behind each (finding `OUTSIDE-explore-capture-cost-curve`).

**Limits of the run.** One host (x86_64), one version of Claude Code (2.1.358), headless runs alone (`claude -p`): no
session in a terminal was run, so a pasted block, a line typed while the model works and the harness's own commands in
a terminal are not shown. The model is a script: the run shows nothing of what a real extractor decides, of real
tokens or of a real model's time. The build is a branch in review; on a build of the default branch's tip (`225fe36e0c`)
the document says that the same `capture` answers `denied`, and I did not build it for this finding. The daemon's zero
of model runs is not shown with a model named in the user's file. Pi and OpenCode were not run: whether the memory block
of a Pi session of the same project carries a statement that the hook captured is not shown; the daemon's own leased
prompt lists such statements with `"user_statement":true`, which its system prompt reads as "approved for automatic
delivery". Every cell ran once, but for the timing arms (20 runs each) and the fills (40 and 300 runs).
