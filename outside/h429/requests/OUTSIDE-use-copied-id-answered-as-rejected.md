OUTSIDE use: an id copied with the mark of the line that showed it is answered as a rejected or replaced memory

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h429 (use, ergonomics; the source's statement O5.5), host x86_64 by `uname -m`. Build: the default branch at `0826bd0a30d993465cb880482994c2e49a7394cc`, debug profile, built by the header of `packages/e2e-tests/scripts/typed-walk.ts`. Instrument: `packages/e2e-tests/scripts/h429-ids.ts` on `eid-outside/eid-1/outside-h429-ergonomics` (the typed walk's fixture daemon and scripted model, Pi over its RPC mode, OpenCode 1.19.6 over its server, the gateway's tool mode, the example `resumed_task`). Run of record: run 3, four cells (Pi first and OpenCode first, at a checkout's root and in a folder with no repository), 10:09 to 10:20 UTC on 31 December, `TMPDIR=<dir> H429_OUT=<records> bun scripts/h429-ids.ts`, exit 0; records in `~/research/outside/h429/run3/` (one JSON a cell, every answer whole).

**What I saw.** In the source's story the person holds the decision's id in two forms that are no bare id. One is the host's: the example's result line prints its key inside the quotes of a JSON line, 12 of 12 printed results, as in

    {"content":{...},"key":"mem_5ea7de2924e8924f0b77f64fd87589af","revision":2,"source":"memory","told":"changed"}

The other is the product's own: the sentences by which `/eidnara-memory-mark` names the id to go on with put a mark directly behind it or quotes around it. Of 682 places in which the 448 answers of both harnesses in run 3 print an id (steps 1 to 6 and 8 to 12), 258 do: 132 `ID;` ("mem_… is an earlier version of mem_…; this answer is for the newest."), 86 `"ID"` ("1 of 1 memory of <project> with "mem_…"."), 26 `ID.` ("mem_… was replaced by a later statement, mem_…. No new session is given the old one, so it needs no mark."), 14 `ID:` (Pi's dialog, "Apply mark_stale to mem_…:"). A person who takes the id with that mark, by a double click in a terminal whose word selection takes a period or a comma as part of a word, or by copying the quoted token of the JSON line, and gives it to a door of either harness is told that no such memory stands, with two causes that do not hold. Word for word, in Pi behind the second restart of the story, for a rule that stands:

    /eidnara-memory-mark show "mem_5ea7de2924e8924f0b77f64fd87589af"
    No memory of /data/tsw/tmp/h429.U15k/tw-Cllnqz/opencode-e2e-mybejbvp78hp/work has ""mem_5ea7de2924e8924f0b77f64fd87589af"". A rejected memory is not listed, and one that a correction replaced can be missing as well.

    /eidnara-memory-mark show mem_e17163b88c593102ec26d18154bc9d9d.
    No memory of /data/tsw/tmp/h429.U15k/tw-Cllnqz/opencode-e2e-mybejbvp78hp/work has "mem_e17163b88c593102ec26d18154bc9d9d.". A rejected memory is not listed, and one that a correction replaced can be missing as well.

    /eidnara-memory-mark mark_stale mem_e17163b88c593102ec26d18154bc9d9d.
    Eidnara Memory: Preview Refused
    The named object does not exist, is not live, or is not scoped to this project. (invalid:not_found)

The memory was neither rejected nor missing: `show` with the bare id gives its row and its source in the sessions before and behind this one (steps 6 and 8 of the record). The person who holds the host's key and asks a harness what the host's task used is told that it is gone.

**The count.** Five forms (the key in the quotes of the task's line, the key with the comma of that line, the newest id with the period and with the semicolon of the sentence that names it, the key in backquotes), three doors (`list`, `show`, `mark_stale` without `--yes`), two harnesses, four cells: 120 of 120 answers are the two sentences above, and none names the memory or says that the word is no id as it stands. Beside them: an id typed in capitals is found by `list` (16 of 16, since the list lowers its words) and is no memory to `show` and `mark_stale` (32 of 32); the first twelve characters of the newest id are found by `list` (8 of 8) and not by `show` or a mark (16 of 16), and those of an earlier id by none (24 of 24), which the README's "the whole id of an earlier version" covers. The gateway does better with the same person: a `memory_read` under any id of the decision and any revision answers `changed` with the key and the revision (the table, `OUTSIDE-use-table-1.md`).

**Where it stands.** `markedId` in `packages/opencode-plugin/src/shared/memory-mark-command.ts` (line 91) takes any word as an id, since an id can have another form than capture's; the daemon then answers `not_found`, and the three doors, which both plugins share, say `noMemoryText` (`memory-list.ts`, line 563; `memory-show.ts`, line 193) or the refusal's text (`kernel-client/state.ts`, line 207). The lookup that #2601 gave these doors for an earlier id (`listedNewest`, `memory-list.ts`) asks only for a word that is an id by `OBJECT_ID` (`tools/eidnara-search/bounds.ts`, line 124), so a word that holds one is not looked at.

**What I would change.** Where a door's read serves no memory for the word and the word holds exactly one id of the form of `OBJECT_ID`, with no letter, digit, `_` or `-` beside it, the door answers for that id and says how it read the word; a mark writes nothing and names the line with the bare id, as it does for an earlier id. The prototype is on the branch (two files of `packages/opencode-plugin/src/shared/`, 53 lines added and 8 taken out; a test of 11 cases in `src/hooks/context/earlier-id.test.ts`, of which 7 fail at the tip with the sentences above and pass with it, and 4 hold at both: words that must stay no memory, as `mem_…0`, `xmem_…`, two ids in one word and the quoted id of no memory). Its commits and its run with the real harnesses follow in `OUTSIDE-use-copied-id-additions.md`. A smaller change that closes less: end no sentence on an id (name the id at a line's end, as the command lines under those sentences already do, 360 of 682 places).

**Limits.** The model is scripted and the daemon is the walk's fixture; the plugins, the gateway and the example are the tree's. No terminal's word selection was run on this host, which has none: that a double click takes the period with the id is what kitty's documented default does (`select_by_word_characters @-./_~?&=%+#`), is not so in every terminal, and is not shown by a run of mine; the quoted token of the task's line needs no terminal. The agent's tool doors (`eidnara_memory`, `eidnara_search`) were not asked, since the walk's model answers in text alone. One host, one run of four cells; the two cells of run 2 that were whole show the same answers.
