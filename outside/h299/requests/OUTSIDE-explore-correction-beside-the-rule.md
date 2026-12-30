OUTSIDE explore: a rule stated before the name cannot be corrected by a statement under the name, and the block then holds the rule and its correction side by side

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h299 (explore, fields), the bet "the name that came later". Build `origin/main` at `a611e993f0d347baeceb130422e80298c72ca9e1`, installed by the README's Install block on this host (x86_64), Pi 1.12.0, OpenCode 1.19.6. The scripted model proposes a replacement of a stored rule on the same subject wherever the daemon allows one (`can_replace: true`), as the capture instructions ask of a model. Rig and records: `outside/h299/` on `eid-outside/eid-1/outside-h299-fields`.

**What I saw.** This is the migration case in its plainest form: a row written under the old rule (no name) and corrected under the new one. A person states a rule, sets a `principal` later, and corrects the rule by saying the new one. On a route with a name the daemon offers the extractor the earlier rule with `"can_replace": false` (it is the project's now, and Section 7.9 says that on such a route "no correction, ending or contest that capture makes changes a memory that stands under the project alone: what capture writes stands under the principal beside it"). So the correction is stored as the person's own, the old rule stays live, and every later session of that person is given both, with nothing that says which one holds. A session with no name is given the old rule alone. The person is told nothing at the correction.

**The run** (stories 21 to 25, 01:30 to 01:37 UTC on 30 December, each in Pi and OpenCode; `bun story.ts s21 pi <port>`; records `outside/h299/out/s21-pi.json` and the like):

```
s21  e1  no name   typed "We always deploy from the release branch in the zqwalk project zq21d1."   -> memory of the project
     e2  alice     the extractor is asked with
                   {"existing_memories":[{"id":"m1","category":"PROJECT_RULES","content":"User stated: We always deploy
                    from the release branch in the zqwalk project zq21d1.","can_replace":false,"user_statement":true}],
                    "messages":[{"id":"source_1","role":"user","text":"We always deploy from the main branch in the
                    zqwalk project zq21d2."}, ...]}
                   -> a second memory, owner alice; the first stays live; no notice
     e3  alice     the block of a new session, word for word:
                   <PROJECT_RULES>
                   mem_ae65f222...: (for this user alone) User stated: We always deploy from the main branch in the zqwalk project zq21d2.
                   mem_d7635d4a...: User stated: We always deploy from the release branch in the zqwalk project zq21d1.
                   </PROJECT_RULES>
     e4  no name   the block holds the release rule alone
```

| Story (Pi and OpenCode alike) | Old rule on disk | Block of the person's next session | Block of a session with no name |
|---|---|---|---|
| s22, the control: both under no name | ended, replaced | `main` | `main` |
| s24, the control: both under `alice` | ended, replaced | `main (for this user alone)` | not run |
| s21: rule under no name, corrected under `alice` | **live** (the project's) | **`main (for this user alone)` and `release`** | `release` |
| s23: rule under `alice`, the name taken out, corrected under no name | **live** (alice's) | once `alice` is back: **`main` and `release (for this user alone)`** | `main` |
| s25: as s21, then `/eidnara-memory-mark mark_stale <old id> --yes` typed under `alice` | live, marked stale for everyone | `main (for this user alone)` | **no rule on the subject at all** |

The count: 4 of 4 runs of s21 and s23 (2 stories, 2 harnesses) end with the rule and its correction in one block; 4 of 4 runs of the controls end with the correction alone. A second pass at 01:51 to 02:00 UTC gave the same, 8 of 8 and 8 of 8 in all (`out/s2*-r.json`); the order of the two lines in the block differs from run to run. In s23 the mark `(for this user alone)` stands on the older of the two, so a model that takes the marked line for the person's own latest word takes the wrong one. The first run of s21 in OpenCode lost its first capture to the load of the round and showed the other finding instead (the rule waited unread under the name); it was run again alone and is the one counted (`out-batch3-loaded/s21-oc.loaded.json` keeps the first).

The README names the cure for the first half: a mark by hand. Story 25 shows what it costs: the mark takes the old rule out for everyone, and the correction is the person's alone, so every session with no name (a harness whose shell has no value for the name, a run that a timer starts, a colleague) is left with no rule on the subject.

**Where it stands.** `crates/daemon/src/memory_capture.rs`: the previous memories offered to the extractor (`.filter(|previous| previous.automatic && (previous.can_replace || !named))`, `can_replace` of each) and the refusal of a named replacement (`if !previous.can_replace || ...`); `docs/host-wire-protocol.md` Section 7.9 (the sentence quoted above) and the README's paragraph "In a session with a name, the agent can revise or retire a memory that the whole project shares only where the memory tool made it in the first place".

**What I would change.** The rule that one named person's capture does not rewrite what everybody shares is right between two people. For one person whose name came later it turns every earlier rule into one they can no longer correct by saying so. Three ways, none of them built here:

1. The idea from another field: a union file system does not delete a lower layer's file when the upper layer replaces it, it writes a whiteout, and the lower file is hidden in that mount alone. Here: a statement under a name that replaces a project's statement leaves the project's row live and records which row it replaces; the block, the list and the search of that name leave the replaced row out (the list can say "replaced for you by ..."), and every other name and no name are served as before. The extractor can then be offered the project's statements as replaceable under a name, since a replacement no longer changes what others get.
2. Smaller: where the extractor's answer for a named route names a project's rule as the one the new statement changes, tell the person once, with the id and the mark's line: the rule is kept for you alone, the project's rule still stands and is still given to you.
3. Smallest: one sentence in the README's paragraph on `principal`: a rule stated before you set the name stays the project's, a later statement of yours does not replace it, and both are given to your sessions until you mark the old one.

**Limits.** A scripted model: it proposes a replacement only where `can_replace` is true and otherwise states the new rule, which is what the capture instructions allow; what a real model writes for the pair, and what a model does with a block that holds both, was not run. One host, two runs a story and harness. The second model call of capture ("beside statements the project already keeps from that user") was not made by the daemon in these runs.
