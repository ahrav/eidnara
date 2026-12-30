OUTSIDE use: at twenty-nine take-backs in three walks no person was told anything: the one who lost access meets a bare `denied` at the next call, the one who stays and the one who takes back meet nothing

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h317 (use, usability), the three chairs at the moment itself. Release `eidnara-2026.12.29` (`64398ec5b`), installed by the README's Install block, Pi 1.10.0 and OpenCode 1.19.6 with Eidnara's plugin, behind a scripted model, x86_64, 30 December 2026. Three walks: ben loses and cyd stays (05:12 to 05:30 UTC, typed step by step), fay loses and gus stays (05:51 to 05:59 UTC, `rig/walk.sh`), and on a build of `origin/main` `3a878c455` hal loses and ivy stays (06:17 to 06:21 UTC, `rig/walk.sh`); four sessions open in each.

**The count.** Twenty-nine acts that take something back: twelve of a grant (`end` with a `source`: ben's at idle, twice in a turn in flight and at two folds at work; cyd's by mistake; fay's and hal's at idle and at two folds at work each), six of a membership by a host (`end` of the binding: ben's at idle, in a turn and at two folds; fay's and hal's at idle), four removals of a tool-mode registration (ben's, fay's, hal's, and eve's in Pi's terminal), four ends of tool-mode servers by `kill -TERM`, and three stops of the team's daemon. The eighteen of a host are the lines `roster now` of `out/console.log` that hold less than the line before; the others are its lines with `mcp remove`, `kill -TERM` and `daemon stop`, and those of `shots/typed.log`. At none of them did any session show a line: not in Pi's RPC stream (`extension_ui_request`), not in OpenCode's events (`tui.toast.show`), and not on the screen in the one check in Pi's terminal ("the screen did not change"). The lines `told:` of the three walks in `out/console.log` (to 05:30, 05:51 to 05:59 and from 06:17), less the context meter, are thirteen: eleven answers to commands that were typed (`/eidnara-memory-mark`, `/mcp`, `/eidnara-status`) and two notices of a fold. Seven further acts outside the walks brought no line either: a removal and an end of a server in OpenCode's terminal (gus, 06:08), a removal by mistake (ivy, 06:24), and a removal and an end of a server at a fold at work in each harness (ivy, 06:26 and 06:27).

**What each person does meet, word for word.**

- The one who lost access, where a host held the grant or the membership: the tool's answer at the next call, as JSON, with no sentence. Pi and OpenCode alike:

  ```text
  {"request_id":"f-7","results":[],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"tide","outcome":"denied"}]}
  {"request_id":"r-8","outcome":"denied"}
  {"request_id":"f-27","results":[],"sources":[{"source":"memory","outcome":"denied"}]}
  ```

  The same word answers a source that was never granted, a handle that no gateway issued and a binding that never listed the operation; the contract wants it so ("the answer does not say which case it was"). An agent that reads `denied` has the contract's row "Do not resend; the binding does not allow the request", which the product's tool mode adds as a sentence and a host's raw line does not carry. Nothing tells the agent or the person that the access stood this morning and was ended, by whom, or whom to ask.
- The one who lost access, where the tool mode held the membership: nothing, since nothing ended. In OpenCode, behind the end of the server: the two words `Not connected`, and then two tools fewer.
- The one who stays: nothing at any take-back of the other, and no word that the other left. Where the daemon was stopped to take the other out: `{"request_id":"call-3","outcome":"unavailable"}` and 77 words that begin "Resend a bounded number of times" and name a provider "that is down or no longer serves the binding's project" among other causes; in OpenCode then two tools fewer until it is started anew.
- The one who takes back: `{"request_id":"e-6","outcome":"ended"}` in the log of a host she wrote; `Removed global MCP server "tidetool" from …/mcp.json.` from Pi while the server ran on; `Daemon stop: stopped (stopped)`. None names a person.

**Which of this is any product's.** That a session is not interrupted by a notice in the middle of a turn is a fair choice. That the first call behind a take-back cannot be told from a fault, that the one who stays cannot tell a stop on purpose from an outage, and that the one who takes back gets no name back, are the product's to tell: each is one clause.

**Where it stands.** `crates/portable-gateway/src/tools.rs:476` (`next_step`: the tool mode's sentences, by the answer's word alone); `docs/portable-contract.md`, End ("`denied`: … Nothing is ended, and the answer does not say which case it was") and "The caller's action for each word"; the plugin has no knowledge of a gateway beside it.

**What I would change.** With a take-back that the daemon holds (finding `OUTSIDE-use-take-back-has-no-place`), three clauses become possible and cheap: the tool mode's `denied` for a principal whose access was ended could say "this workspace's access was ended for this principal; ask the operator of the data root"; its launch could be refused with a word of its own; and the command that takes back could print the workspace, the principal and the number of gateways it reached. Without it, one sentence in the README's section on the tool mode: "Nobody is told when a person is taken out: tell the person, and tell those who stay before you stop the daemon."

**Limits.** Three walks on one host, two on the release and one on the default branch's tip; the model is a script, so no agent's reaction to `denied` was observed. OpenCode's toasts were read from its event stream; its terminal was driven for one removal and end of a server, and showed no notice there either.
