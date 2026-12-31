OUTSIDE use: the way back from a rejection takes one id that no door shows again, and every other id of the rule is not_found

## What I need

Nothing. This is an outside seat's finding for the lead. It is the smallest of this seat's, and a part of it may be known from the seats that walked a rejection (h192, h303); I read none of their records.

## What I have

Seat h429 (use, ergonomics; the source's statement O5.5), host x86_64. Build: the default branch at `0826bd0a30d993465cb880482994c2e49a7394cc`, debug profile. Run 3 of `packages/e2e-tests/scripts/h429-ids.ts` (branch `eid-outside/eid-1/outside-h429-ergonomics`), four cells, steps 11 and 12; records in `~/research/outside/h429/run3/`; rows 11 and 12 of `OUTSIDE-use-table-1.md`.

**What I saw.** Behind the story (a decision, two corrections, a stale mark and the decision typed again, one record with one key through four revisions) the person rejects the rule that stands, in OpenCode, with the command that the README gives for a value that must not be sent again. The answer, word for word (cell Pi first, checkout's root):

    Eidnara Memory: Applied

    explicit_reject: you do not want it. No list and no search shows it, and the same words of a rule that was approved for the block are normally kept out when you state them again.
    Disposition active -> rejected, by explicit_reject on mem_4b815f3d95630e7a3da75b611930469b
    The memory's text stays in the store and is hidden from every read while the memory is rejected.
    To take it back, run:
    /eidnara-memory-mark mark_stale mem_4b815f3d95630e7a3da75b611930469b
    Once that is applied, state the rule again. A rule stored again has a new id.
    The command is refused when this memory has no valid approval.
    Another copy of the same words that you took out can still hold them back.
    Receipt #20.

That line is the one place in which the id of the rejected version stands. In OpenCode it is the answer to a command, which ends its request (D41) and is no message of the session. Behind a restart of the daemon, in both harnesses: the bare list and the list under each of the rule's four ids say "<project> has no memory to list. A rejected memory is not listed, ..." (40 of 40), and `show` under each of the four ids, the rejected version's own among them, says

    No memory of <project> has "mem_4b815f3d95630e7a3da75b611930469b". A rejected memory is not listed, and one that a correction replaced can be missing as well.

(32 of 32). The tool mode's Find names no result and its Read answers `missing` under every id and revision (80 of 80), and the host's task ends with status 1 and `resumed_task: the Find named no result` (4 of 4), which is right. Then the way back, typed in Pi, the other harness than the one that rejected (step 12):

    /eidnara-memory-mark mark_stale mem_5ea7de2924e8924f0b77f64fd87589af      (the first id, which is the host's key)
    Eidnara Memory: Preview Refused
    The named object does not exist, is not live, or is not scoped to this project. (invalid:not_found)

    /eidnara-memory-mark mark_stale mem_4b815f3d95630e7a3da75b611930469b      (the rejected version's id)
    Eidnara Memory: Applied
    mark_stale: no list showed this memory, and the mark brings it back to the list, but not into the block. ...
    Disposition rejected -> stale, by mark_stale on mem_4b815f3d95630e7a3da75b611930469b

4 of 4 each. So the way back works from either harness and across a restart, for the one id; under the first id, which is the name that the host and the first harness's person hold and that every door took until the rejection (list, show and a mark under it, 48 of 48 in steps 3 to 6), it is refused as an object that does not exist.

**Where this contradicts a sentence.** The README's bullet on ids says "a mark under the first id writes nothing and names the command for the newest id, unless the correction came while the mark was being confirmed". Behind a rejection of the newest version the mark under the first id names no command (4 of 4), and the sentence has no word for that case. Its sentence "A rejected memory is no longer listed, and its id still erases it" asks for the same id: an erase of a rejected rule needs the id that only the rejecting answer showed.

**Where it stands.** The lookup of an earlier id names the newest version "only where that read serves it" (`packages/opencode-plugin/src/shared/earlier-version.ts`, the file's first comment; `listedNewest` in `memory-list.ts` returns nothing where `readListedMemory` serves no row), and a rejected row is served to no read. That the lookup stays silent is the tree's decision for a hidden memory; what it leaves is that a person's own rejection can be taken back, or its text erased, only by an id that the product shows once.

**What I would change.** One of two, for the tree to rule on. Either the answer of a mark that is refused with `not_found` under an id whose chain ends in a version that this project's own user rejected says that, with the line that takes the rejection back, and shows no text of it. Or the list gets one more request, as `list rejected`, that prints the ids of the project's rejected memories and nothing of their text, which serves the way back and the README's erase alike. The sentence of the README on the mark under the first id needs the case either way.

**Limits.** The model is scripted and the daemon is the walk's fixture. The rule that was rejected was captured from a typed statement, so it had the approval that the way back needs; a rule without one was not run. I did not look into OpenCode's own files for the answer of the rejecting command, so that it is kept nowhere a person finds is D41's reading and not a search of mine. One run of four cells.
