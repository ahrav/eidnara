OUTSIDE use: one store, no name, a Pi directory each: the second person's opening of an equal session id removes the first person's folded history, and her next request carries all of it again; no surface says a word

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h393 (use, ergonomics; O2.3). A further run of the case in `OUTSIDE-use-equal-session-id-no-name-second-person-reads-the-first-ones-note`, now with a fold. Seat h239 filed the same effect on 29 December (`OUTSIDE-use-equal-session-id-resets-the-other-persons-folded-session`, at `823552134`, with a folder each); this run shows that it stands on a build of 31 December, in one folder, and gives its size.

**Build.** The seat's branch at `80d8ac18a3`, built and installed by the README's steps. Its daemon differs from the tip's (`74b2e19ffc`) by the scope of a named file's record alone, which this run does not use. It was the installed build when the run was made; the tip's build was not installed again for it.

**What I did (run N0f).** One login, one data home (`$S/sf`), no `principal`, a Pi directory each, the same folder. The scripted model reported 120,000 input tokens an answer, so that Eidnara folds. Mira: `pi --session-id standup-fold --name daily`, ten lines `FILL 24 <word>` (the model answers each with 24 kB of prose that holds the word: ashgrove, bellwether, corrieglen, dunmere, eskdale, fernhollow, glenturret, hollowmere, inchmarlo, jedburgh). Her fold stood: 6 rows in `history_segments` under the id. The reported tokens were taken back to the script's usual 3,000. Otto: `pi --session-id standup-fold --name daily` in the same folder, with his own Pi directory, and one message. Then mira typed one more message in her session, which she had never left.

**What I saw.**

- Otto's first request (`~/research/outside/proxy-otto/model-requests.jsonl`, seq 90): 3,511 bytes, `<session-history></session-history>`, 0 of mira's ten words. Nothing of her conversation was sent for him.
- The daemon's log at his first pass: `daemon: revert before the first anchor reset standup-fold: removed history_segment sequences 1..=6; epoch 1`. Rows of `history_segments` under the id: 6 before, 0 behind.
- Mira's next request (seq 135 of her proxy): 127,832 bytes, all ten of her words in it: her whole history, which the fold had taken out of the request, went to the model again. The daemon's log then: `first_divergence session=standup-fold {"index":2,"block_id_old":"a666fdef#0","block_id_new":"eidnara:compactionSummary:88a61610#0","kind":"reordered",...}` and a further run of the summarizer (`history_summarizer firing finished for standup-fold: Completed(...)`); 1 row in `history_segments` afterwards.
- Her screen and his: no notice. Her footer went from `eidnara: -- (--) · on` to `eidnara: 3K (2%) · on`.

**Counts.** Summaries of the first person removed by the second person's first message: 6 of 6. Bytes of her next request: 127,832, against 3,511 for a request of the same build with an empty history. Model calls that the removal cost her: 1 further fold. Content of hers given to him: 0 words. Notices: 0.

**What it means for O2.3.** No content crosses on this road. The statement's second half is what fails ("without interference"): a second person who happens to choose the same session id in the same folder undoes the first person's fold, at the first person's cost in request size and in a further summarizer call, and neither is told.

**Where it stands.** The reset is the daemon's answer to a history that does not hold the fold's anchor (`revert before the first anchor`, described at crates/daemon/src/transform/window_admission.rs:464); the two histories are two Pi session files of one id, which the plugin's `opened-pi` notes already tell apart.

**What I would change.** As in the first request on this case: say once, at the open, that the id is in use in this folder by another Pi session file and that another id is to be chosen; and until then, hold the reset where the diverging history comes from a session file other than the one whose turns were folded.

**Limits.** One run, Pi alone, the first person's session open. The prototype build, as named above. With a `principal` each the second person's session of the id is refused (run N1), and a fold under names was not run.

Screens: `~/research/outside/shots/n0f-*.txt`; typed lines with their seconds in `shots/typed.log`.
