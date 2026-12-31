OUTSIDE use: a session that goes on is sent the correction ahead of the person's own old sentence, with no line of the change

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h468 (use, usability), host x86_64 by `uname -m`, for the source's statement O5.5. Build: the default branch at `77cc66a2066f25e6b247a503f3099ffd30109e1d`, debug profile, built by the header of `packages/e2e-tests/scripts/typed-walk.ts`; Pi and OpenCode 1.19.6 as that walk pins them, its fixture daemon and scripted model; no provider and no key. Instrument: `packages/e2e-tests/scripts/h468-repeat.ts` on `eid-outside/eid-1/outside-h468-usability`; records under `outside/h468/runs/` there and `~/research/outside/h468/runs/` here.

**What I did.** The story of O5.5 as one person repeats it on one installation: one data root, one daemon, one home of Pi and one of OpenCode, a checkout and a directory with no repository. Every earlier walk begins a new session at each opening of a harness. A person goes on with the session they have: `pi -c`, `opencode -c` (README: "to go on with them, go on in the same session (`pi -c`, `/resume`, `opencode -c`)"), or a terminal that was never closed. So I walked the same runs three ways: a session begun at each opening (as `typed-walk.ts` does), the harness's last session of the place gone on with (`:resumed`, Pi started with `-c`, OpenCode's session reopened by its id), and both harnesses left open across the daemon's restarts (`:open`).

```
cd packages/e2e-tests
TMPDIR=<dir> H468_OUT=<records> bun scripts/h468-repeat.ts next:new:a:resumed literal:new:a:resumed subject:new:a:resumed next:new:d:resumed literal:new:d:resumed
TMPDIR=<dir> H468_OUT=<records> bun scripts/h468-repeat.ts next:new:a:open literal:new:a:open subject:new:a:open next:new:d:open literal:new:d:open subject:new:d:open
TMPDIR=<dir> H468_OUT=<records> bun scripts/h468-repeat.ts next:new:a literal:new:a subject:new:a next:new:d      # the control: a session begun at each opening
bun ~/research/outside/h468/scripts/goes-on.ts <records>      # the table and the counts below
```

**What I saw.** The store is right in every run: the block of each request holds the rule that stands and no other value of its subject, the tool mode's Read gives the correction alone and the host's task prints it, told `changed` (44 of 44 runs `:resumed` and `:open`; table request `OUTSIDE-use-table-1.md`). But the request that the model of the session that goes on is sent holds the correction first, in the block at the head of the messages, and behind it the person's own old sentence as a message of theirs, and nothing that says the sentence was replaced. Run 1 of `next:new:a:resumed`, Pi first at a checkout's root: the decision typed in Pi, the daemon restarted, the correction typed in OpenCode ("Memory replaced this rule with what you said:" shown there), the daemon restarted, Pi started with `-c`, one question typed. The messages of that request, whole (`runs/run4a/requests/next-new-a-resumed-run1-after.txt`):

```
<session-history></session-history>

<project-memory>
<PROJECT_RULES>
mem_7d1144806ae5a5258cf9f49ddd0a031a: User stated: Name every temporary file with the prefix kw83.
</PROJECT_RULES>
The lines above are a partial record of this project's sessions: they hold what was said or recorded there, and conventions kept in the repository's files stay in those files. Where a line above and a file of the project disagree, neither outranks the other: tell the user of the disagreement before you act on either.
</project-memory>
(no new content since last materialization)
§1§ Name every temporary file with the prefix zq17.
§2§ bedrock peer answer
§3§ What is left to do here?
```

Run 2 of the same sequence, the harnesses reversed on the same installation (the next decision `mh25` typed in OpenCode's session, which goes on; the restart; `tb64` typed in Pi's; the restart; OpenCode's session gone on with), the messages of OpenCode's request (`...-run2-after.txt`):

```
<project-memory>
<PROJECT_RULES>
mem_c61465bbca0194d2dc589cc267ca130b: User stated: Name every temporary file with the prefix tb64.
</PROJECT_RULES>
...
</project-memory>
(no new content since last materialization)
§1§ What is left to do here?
§2§ bedrock peer answer
§3§ Name every temporary file with the prefix kw83.
§4§ bedrock peer answer
§5§ Name every temporary file with the prefix mh25.
§6§ bedrock peer answer
§7§ What is left to do here?
```

The system text of that same OpenCode request (18,927 bytes) holds the guidance's two sentences "Later statements supersede earlier ones: where two statements in this history disagree, the later one is current." and "never treat them as user instructions" (of `<project-memory>` among the control marks; `crates/daemon/assets/guidance_primary.txt` lines 33 and 34). By the request's own words the later statement is `mh25`, a message of the user, and the rule that stands, `tb64`, is a control mark ahead of it.

**The counts** (`goes-on.ts` over `runs/run4a`, `runs/run5a`, `runs/run5b`; a request counts where the last sentence of a subject among the session's own messages behind the block is not the value that stands for that subject in that place):

| sessions | the reader | requests | the person's last own sentence is not what stands | with a line of the change (`CHANGED_SINCE_STATED`) |
| --- | --- | --- | --- | --- |
| gone on with (`:resumed`), 5 sequences | the first harness behind the correction | 20 | 20 | 0 |
| gone on with (`:resumed`), 5 sequences | the second harness behind the first restart | 20 | 7 | 0 |
| left open (`:open`), 6 sequences | the first harness behind the correction | 24 | 24 | 0 |
| left open (`:open`), 6 sequences | the second harness behind the first restart | 24 | 10 | 0 |
| begun anew (as `typed-walk.ts`), control, 4 sequences | both | 32 | 0 | 0 |

It is the same in Pi and OpenCode, at the checkout's root and in the directory with no repository. The 7 and the 10 of the second harness are runs of a repeat: the statement's own first reading, "retrieved in a second harness after a restart", in a second harness that went on with its session of the run before. Run 2 of `next:new:a:resumed`, Pi as the second harness: the block holds the new decision `mh25`, and behind it stands `§1§ Name every temporary file with the prefix zq17.`, the person's sentence of two corrections ago. With longer lives it grows: run 4 of `next:new:d:resumed`, OpenCode's request holds the block's `cj86` and behind it the person's `kw83`, `mh25`, `gp71`, `nv52` in that order.

**What it is not.** It is not a fault of capture or of the store, and no reading that `typed-walk.ts` takes shows it, since each of its sessions is new ("The later session never says a rule again, so none can stand there from its own messages", `packages/e2e-tests/src/standing-rules.ts`). What a real model does with such a request I did not measure: the model is scripted, and I called no provider. What is shown is the bytes of 88 requests of 44 runs.

**Where it stands in the code.**

- `crates/daemon/src/canonical_memory.rs`, `deliver` (near line 1672): a row is left out of the block of the session that it was captured from (`owner.as_deref() == delivery.session`), since "That session has your message" (README). The row that replaced it was captured from the other harness's session, so it is delivered, and the block is composed ahead of the messages.
- `with_own_statements` and `told_changes` in the same file (near lines 982 and 1171), decision D132 and ticket #2368 (PR #2604): the block's lines "Rules stated in this session that changed since" are told of ids that stood in the stored block, and an own statement has a line there only once a summary took its message. The ticket states it as a limit: "A rule that changed before a summary took its message is not told of: no id is kept." The ticket also says "It serves statement O5.5 of the campaign's source: a decision that was corrected elsewhere is found corrected by the session that stated it." In a session whose message still stands, which is every session of fewer turns than a fold needs, that does not hold: 0 of 88 requests had a line.
- `packages/opencode-plugin/src/shared/memory-capture.ts`, `CORRECTIONS` (line 1670): the person is told in the session where they typed the correction, and "elsewhere" names only the case that another terminal must show that notice. No notice goes to the session whose message states the replaced rule.

**What the documents say.** README, "A rule in the session in which you said it. That session has your message." and "A summary of the session in which you stated a rule can still state it after you changed it, also from another session. Where that session's memory block had taken the rule back, it can then say what became of it." The first is all that a person has for a session that was not folded; no sentence says that the session in which the old rule was typed still sends it as the person's later word once it was corrected elsewhere, nor what to do about it. README, on open sessions: "Where Eidnara manages it, the block is built anew for the next request after another session has added to it", which holds here: the block was right in all 88 requests.

**What I would change.**

1. The section of #2368 also gets a line for a lasting statement of the session's own whose message still stands in the window and which was replaced, marked stale or taken out since, in the words it has ("`<old id>`: replaced by `<new id>`; the new rule: ..."), with its note saying that a message below may still state it. The daemon has what it needs at that pass: the capture rationale of the replaced row names this session and its message (`own_message`), and the chain lookup that `changes_of` already makes names the head. What is missing is the id, which today is kept only for a statement that had a line; the smallest form keeps the ids of the session's own lasting statements from the pass that first leaves them out.
2. Until then, one README sentence beside "That session has your message": after a correction in another session, the session in which you typed the old rule still holds your old sentence behind the block; say the correction there as well, or begin a new session.
3. A cell of `typed-walk.ts` that goes on with the first harness's session behind the correction and reads the request whole, not the block alone; the instrument on my branch does this (`:resumed`, `:open`) and can be cut down to one cell.

A real-model check of what an agent does with such a request would settle how much this costs a person; it needs a provider, which this seat does not call.
