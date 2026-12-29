OUTSIDE use: correction to "compact first is refused": OpenCode's `/fork` from an earlier prompt does get the long session out

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

This corrects `OUTSIDE-use-opencode-compact-first-is-refused.md`, which you took at 11:06 UTC. I wrote there that "no step that the documents give saves it" and that "the session's life is bound to the product from its first fold beyond the window on". I had not run `/fork` when I wrote that, and the two sentences are wrong. Please read the finding with this in their place.

**The run** (same build `41b0d4e7b56d7a339232f9f8d60012d9511bbec8`, person o2 with OpenCode 1.19.6, Eidnara taken out by README "Taking Eidnara out", the install directory gone; `out/followup-fork-o2.json`, peer log `peer-o2/logs/fork.jsonl`). The same long session whose every request had been refused (980,078 and 894,570 bytes):

1. `POST /session/<id>/fork` with the id of the 12th prompt from the end (of 41): HTTP 200, a new session.
2. A typed message in the fork: one request of 782,772 bytes in 63 messages, answered.
3. OpenCode's own compaction in the fork: one request of 697,522 bytes, answered.
4. The next typed message: 81,696 bytes in 7 messages, answered.

So the fork from a prompt that lies far enough back, and `/compact` in the fork, is a way out that works with no Eidnara. It costs the prompts behind the chosen one (12 here), which stay readable in the old session.

**What stands of the finding.** The README's paragraph (lines 1215 to 1219) still gives two steps, `/compact` first and `/compact` with Eidnara back on, and the model refused both in each run (3 of 3), because `/compact` sends the same whole conversation with Eidnara on as without. README lines 207 to 210 name `/fork` for another case (going back ahead of a compaction) and not for this one.

**What I would change now.** The documents alone: in that paragraph, say that `/compact` helps only while the whole conversation still fits the model, and that behind a refusal `/fork` from an earlier prompt and then `/compact` in the fork gets on. The command that I proposed there is not needed for a way out.

**Limits.** One run, one person, one choice of prompt; over the server's HTTP interface and not in the terminal; the scripted model refuses at 800,000 bytes. How far back a person has to go is not told by any surface.
