OUTSIDE explore: work that the user left open reads as an ordinary rule through the tool mode, at the tip in a Read and in the prototype's selection as the first line

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h352 (explore, system), for the source's statement O5.2 (what the retrieval of a harness with tool access alone says, and what a selection on its own must not do). Host x86_64, default branch at `e5bbd3833`, prototype `ee9dbb005` on `eid-outside/eid-1/outside-h352-system`. A second project of the seat's on its own data root; Pi 1.12.0 with the product's capture, the extraction model a script that classes one typed sentence as `"lifetime":"current_work"` and two as `lasting` (`rig/peer-bedrock.ts`; its answer stands in `peer-a/logs/pi-11-proj2.jsonl`). One run.

**What I did.** Typed into a Pi session of the project: "Rule h352m01 says that the marsh service logs in UTC alone. Rule h352m02 says that marsh releases are cut on Thursdays." and "I am halfway through h352wip2, the move of the marsh importer to the new queue, and will go on with it tomorrow." Then a new Pi session, and a plain client of the tool mode on the same project.

**What Pi's next session is given** (`out/pi-block-proj2.txt`, word for word):

```
<project-memory>
<PROJECT_RULES>
mem_340a39ca725126a05162c9f02e50e5de: User stated: Rule h352m01 says that the marsh service logs in UTC alone.
mem_f195037f5b494092028e98af843f57d4: User stated: Rule h352m02 says that marsh releases are cut on Thursdays.
</PROJECT_RULES>
<CURRENT_WORK note="Work the user left open in earlier sessions, newest first, which no later statement of the user ended. It sets no standing rule and may be finished already: check the repository before resuming it.">
mem_fe81865ba179e06668a7fbe7ea1cbffb: User stated: I am halfway through h352wip2, the move of the marsh importer to the new queue, and will go on with it tomorrow.
</CURRENT_WORK>
…
</project-memory>
```

**What the tool mode answers at the tip.** A Find for `h352wip` names the record with no label, and a Read of it answers (the first project's twin of the same sentence, `rig/plain.sh`):

```
{"content":{"category":"PROJECT_RULES","rationale":"I am halfway through h352wip, the renaming of the plover cache keys, and will go on with it tomorrow.","summary":"User stated: I am halfway through h352wip, the renaming of the plover cache keys, and will go on with it tomorrow."},"outcome":"content","provenance":{"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"},"request_id":"call-1","revision":1}
```

The category is `PROJECT_RULES`, no caution label stands, and no member says that the record is work in progress, that it "sets no standing rule" or that it "may be finished already". The capture's own record of the sentence, which holds its `lifetime`, is what Read's `rationale` is made from, and Read hands on what was said alone (`said` in `crates/portable-gateway/src/find.rs`). So a harness with tool access alone gets, by retrieval, a statement of the user's that the product's own harnesses are told not to take for a rule, with nothing that tells the two apart but the sentence's own words.

**What the prototype's selection does with it** (`out/plain-proj2.txt`): it stands first, as the newest row of `auto_inject`, under the note "Each line below is a standing rule of that memory…":

```
mem_fe81865ba179e06668a7fbe7ea1cbffb@1: User stated: I am halfway through h352wip2, the move of the marsh importer to the new queue, and will go on with it tomorrow.
mem_340a39ca725126a05162c9f02e50e5de@1: User stated: Rule h352m01 says that the marsh service logs in UTC alone.
mem_f195037f5b494092028e98af843f57d4@1: User stated: Rule h352m02 says that marsh releases are cut on Thursdays.
```

On the first project's store of about 1,000 rules the same holds for its twin: line 3 of the handshake, the first line of a rule, is the work in progress, while Pi's block for that store leaves it out for room ahead of every rule (`out/pi-block-wip.txt`: 82 lines under `<PROJECT_RULES>`, and under `<ALSO_IN_MEMORY>` the lines "further statements of the user" and "further work the user left open").

**What it says.** Two things, one about the tip and one about the idea. At the tip the contract's Read drops the one fact by which the product itself decides how a statement is shown. And a selection that the gateway builds from the surface's rows, as the prototype does, gets the block's rule wrong in the first case that goes beyond plain rules: it would have to read the capture's record again, rule by rule, as the daemon already does. This is the concrete case behind the third point of `OUTSIDE-explore-opening-selection` (one owner for the selection, in the daemon).

**What I would change.** For the tip: let Read, and Find's result where it carries provenance, say that a record is work the user left open (a member of `provenance`, or a caution of its own), so that a host can tell it from a rule. For the selection: take the lines from the daemon's own composition, with its `CURRENT_WORK` note and its order of giving way.

**Which sentence of the documents this meets.** None is contradicted: the contract's section on Read names `category`, `summary`, `rationale` and `provenance` and promises no class. The README's tool-mode section says "A standing rule of yours reaches it only through a Find…"; it does not say that work in progress reaches it the same way and reads the same.

**Limits.** A scripted extractor chose the class; the daemon stored and served what a real extractor's answer of that form would give. One sentence a project, version 1 bindings. I did not read what the plugins' own `eidnara_search` says of such a record, nor whether a later statement that ends the work takes the record out of a Find.

**Two runs behind the limits above** (19:05 UTC, the tip's own build and daemon).

1. Under a binding of version 2 the same: Find's result carries `"provenance":{"scope":"workspace"}` and no more, Read answers as above, and the tool mode's own sentence beside the answer reads "Use the content; it is current at the revision asked for." (`out/plain-wip-v2.txt`).
2. The plugins' own search does say it. In a Pi session of the second project, `eidnara_search` for `h352wip2` answered (`out/pi-14-search-wip.txt`):

   ```
   [1] [memory] score=1.00 id=mem_fe81865ba179e06668a7fbe7ea1cbffb category=PROJECT_RULES match=lexical lifetime=current_work state=live
     User stated: I am halfway through h352wip2, the move of the marsh importer to the new queue, and will go on with it tomorrow.
     {"anchor":"anchored","citation":"source_capture_off","lifetime":"current_work","message":"ca07f8ba",…,"source":"memory_capture","speaker":"user"}
   ```

So both of the product's own surfaces tell open work from a rule, the block by its section and the search by `lifetime=current_work state=live`, and the contract's Find and Read alone do not. The fact is in the record that Read already opens to make `rationale`.
