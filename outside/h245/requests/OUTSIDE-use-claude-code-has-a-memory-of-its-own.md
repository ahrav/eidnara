OUTSIDE use: the tool-only harness the README names keeps a memory of its own; a rule stated there is stored where Eidnara and Pi never find it, and its later sessions are given it unasked

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h245 (use, usability), host x86_64, the default branch at `012d425fa` installed by the README's Install block, Pi 1.12.0 as the native host and Claude Code 2.1.358 with the tool mode registered by the README word for word, one project (`tidepool`), a scripted model in both.

**What the lead asked to look for:** "a rule that one house stores and the other cannot find". The README says of the tool-only house that "nothing of its sessions is captured" (L259-262) and "A harness with tool access alone is given no rule unasked" (L1173). Both are true of Eidnara. Neither is what a person in Claude Code meets, because Claude Code has a memory of its own and tells its model to use it.

**What Claude Code tells its model**, in the system text of every request of the walk (`out/cc-system-prompt.txt`, from run `cc-01-state`), word for word:

```text
# Memory

You have a persistent file-based memory at `/…/h/.claude/projects/-data-tsw-tmp-h245-N53wAB-p-tidepool/memory/`. This directory already exists — write to it directly with the Write tool (do not run mkdir or check for its existence). Each memory is one file holding one fact, with frontmatter:
…
After writing the file, add a one-line pointer in `MEMORY.md` (`- [Title](file.md) — hook`). `MEMORY.md` is the index loaded into context each session — one line per memory, no frontmatter, never put memory content there.
```

The same request names Eidnara's two tools once each, as `mcp__eidnara__memory_find` and `mcp__eidnara__memory_read`, in a list of deferred tools. So the model is told of two things called memory: one it is to write to, described in 15 lines (2,116 characters), and one it can read, by two names.

**What happens to a stated rule.** In Claude Code I typed, as the walk's first thing, "Tag every tidepool release with a heron number." (run `cc-01-state`, 07:56:18 UTC). The scripted model answered `Noted.` and wrote nothing, as a script does. I then had it do what the system text above tells a model to do, with the calls written out by me (runs `cc-15-own-memory-1` to `-3`, 08:23:03), under the README's own command line, whose `--allowedTools` names the two tools of Eidnara and nothing else:

```text
$ claude -p 'CALL Write {"file_path":"/…/memory/tag-releases-with-heron-number.md","content":"---\nname: tag-releases-with-heron-number\n…\n---\n\nTag every tidepool release with a heron number.\n"}' --allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read"
TOOL SAID: File created successfully at: /…/h/.claude/projects/-data-tsw-tmp-h245-N53wAB-p-tidepool/memory/tag-releases-with-heron-number.md
$ claude -p 'CALL Write {"file_path":"/…/memory/MEMORY.md","content":"- [Heron release tags](tag-releases-with-heron-number.md) — every tidepool release is tagged with a heron number\n"}' --allowedTools "…"
TOOL SAID: The file /…/memory/MEMORY.md has been updated successfully. …
```

Neither write asked for an approval, in a headless run that "denies a call that needs approval and has none" (L1189). The next Claude Code session, typed `Hello.`, was sent this in its first request, unasked:

```text
Contents of /…/h/.claude/projects/-data-tsw-tmp-h245-N53wAB-p-tidepool/memory/MEMORY.md (user's auto-memory, persists across conversations):
…
> - [Heron release tags](tag-releases-with-heron-number.md) — every tidepool release is tagged with a heron number
```

**What the other house finds of it.** Nothing. `memory_find {"query":"heron",…}` in Claude Code: `{"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}` (`cc-15-find-heron`). In Pi: `No results found for "heron" in the memories of /…/p/tidepool.`, and `/eidnara-memory-mark list heron`: `No memory of /…/p/tidepool has "heron".` (`pi-15-heron`); the block of that Pi session held two rules and no heron. And the reverse: the rules that Pi captured reach Claude Code only when its model calls Find (see `OUTSIDE-use-claude-code-names-the-tools-only`), while its own index line comes unasked.

**The counts.** Stores that a person in the tool-only house has for a rule: 2 (Claude Code's files; Eidnara's memory, to read). Of 1 rule stated in Claude Code: stored by Eidnara 0, found by Pi 0, placed in Claude Code's own memory by a model that follows its system text 1, given unasked to Claude Code's next session 1. Of the 3 rules stated in Pi: given unasked to a later Pi session 3 of 3, to a later Claude Code session 0 of 3. Sentences of the README that name Claude Code's own memory: 0.

**What it means for the person.** Stating a rule works in both houses and lands in two places that do not know of each other. A correction typed in Claude Code ("We ship the tidepool service from the estuary branch now.", run `cc-05-correct`) changes nothing in Eidnara, where Pi's last word stands (`lagoon`); where the model keeps it in Claude Code's files, the two houses then hold two different branches for one rule, and each gives its own to its sessions unasked or on a search. A mark made in Pi (`mark_stale`, `explicit_reject`) does not reach Claude Code's files.

**Where it stands.** The README: the table's row and the sentence under it (L257-262), the tool mode's item "What this release gives" (L1173), the Claude Code paragraphs (L1175-1191). The product's code has no part in it.

**What I would change, in the documents alone.** One paragraph in the Claude Code part: Claude Code keeps its own memory under `~/.claude/projects/<project>/memory/` and gives its index to each session; Eidnara does not read or write it; what you state in Claude Code is not captured by Eidnara and can be kept there instead; state, correct and retire a rule in Pi or OpenCode, and have Claude Code look it up with the two tools; a rule kept in both places can differ. Whether to tell the person how to turn Claude Code's own memory off is the lead's: I did not look for the setting.

**Limits.** The writes into Claude Code's memory were made by the scripted model on calls that I wrote, following the system text; no real model was run, so how often a real model saves a stated rule there, or prefers its own index to a Find, is not established. What is established: the instruction's words, that the write needs no approval under the README's command line, that the next session is given the index line unasked, and that neither Eidnara's Find nor Pi's search, list or block holds the rule. One host, one release of each harness, one run of each step. Records: `peer-a/logs/cc-15-own-memory-*.jsonl`, `cc-15-find-heron.jsonl`, `out/pi-15-heron.txt`, `out/cc-system-prompt.txt`, on the branch `eid-outside/eid-1/outside-h245-usability` under `outside/h245/`.

**A second walk.** On a fresh project (`w2cc-15-own-memory-1` to `-3`, `w2cc-15-find-heron`, 09:00 UTC) the two writes again needed no approval, the next session again got the index line unasked, and Find for "heron" again answered no result.
