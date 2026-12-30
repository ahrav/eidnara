OUTSIDE use: with source capture on, the SHA-256 of an erased sentence's message stays in the kernel store behind the erase and the README's cure

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h303 (use, ergonomics), build `a611e993f0d347baeceb130422e80298c72ca9e1`, README install, x86_64, scripted model. Persons `p4` (Pi 1.10.0) and `o4` (OpenCode 1.19.6), with `"source_capture": {"enabled": true}` in the user file from the first session on.

**What I saw.** Sentence 5 was typed as a message of its own in session 2 (`In this project we always run the release tag with the qvx05zed profile before a merge.`), stored as a memory that cites it, erased (`eidnara-host workspace erase-record … --key <id> --operator me`: `pending` with `claim_artifacts`, then `{"joined":[],"state":"done"}`), and session 2 was then deleted as the README's erase section says (Pi: `/resume`, Ctrl+D, confirm, `/eidnara-forget`, `yes`, answer "Deleted"; OpenCode: its delete, 200).

```
$ printf '%s' 'In this project we always run the release tag with the qvx05zed profile before a merge.' | sha256sum
9d15c4cf711dae4850b02389e7208d666ce52d5bcd191f72dc63914ac488f9f0
$ bun rig/tables.ts p4 kernel 9d15c4cf711dae4850b02389e7208d666ce52d5bcd191f72dc63914ac488f9f0
evidence_meta.artifact_digest: 1 rows
observations.observation_payload: 1 rows
total rows that hold 9d15c4cf…: 2; tables: 42
$ grep -a -o 9d15c4cf711dae4850b02389e7208d666ce52d5bcd191f72dc63914ac488f9f0 kernel.sqlite | wc -l
4
$ ls …/kernel/artifacts/objects/9d/15c4cf711dae…        # the message's own file
No such file or directory
```

The same in OpenCode (`o4`, sentence 25, digest `7b4d2b59…794ed9`: the same two rows, the file gone). The text is gone from the kernel store and the message's file is gone; the digest of the exact typed message stays in two live rows. Whoever reads the store and guesses the sentence can show that it was said. Without source capture (pairs 1 to 3) no digest of a sentence stood anywhere at any scan.

A sentence that waited and was dropped with `/eidnara-memory-mark drop-waiting` (sentence 19, `p4`) kept both its file (`objects/96/812a79e0…`, the sentence as text) and the same two rows; the README says of that only, in the memory reviewer's sentence, that a drop leaves the store of sources as it is.

**What the README says.** Of an erase: "A memory that an earlier release erased needs the command once more, and until then the store keeps a fingerprint and the length of its text", which reads as: at this build none is kept. It says that an erase does not reach "a source message that the memory cites", and of `/eidnara-forget` that such a text's file "can lie on the disk for some 30 days more". It says nothing of a digest that stays behind the file, and not for how long.

**Where it stands.** The kernel store's `evidence_meta` and `observations` tables (`crates/kernel`), which the erase (`crates/daemon/src/kernel_routes/erase.rs`) and the session's delete leave.

**What I would change.** Either the erase and the session's delete take the descriptor rows of a source that nothing cites any more, or the README owes, in "Erasing one memory": "Where source capture was on, the store keeps the SHA-256 of each message that it stored, also behind an erase and behind the delete of its session; for a message that was one sentence, that is the sentence's fingerprint."

**Limits.** One sentence a harness, one run. Behind a clock moved by 32 days for this person's processes alone, and 65 minutes of a running daemon (`OUTSIDE-use-waits-behind-a-moved-clock.md`), the two rows of the erased sentence 5 and of the dropped sentence 19 stood as before, and so did sentence 19's file; a reclaim that runs less often than hourly was not seen.
