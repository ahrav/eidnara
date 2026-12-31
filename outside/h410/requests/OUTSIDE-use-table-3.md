OUTSIDE use: the result table, part 3 of 3: the edit alone, and the sorting, on pinned and unpinned harnesses

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h410 (use, usability; for the source's statement O5.2). Build and rig as in part 1 (`OUTSIDE-use-table-1`): the default branch at `3e3647d13c315b07269661fe9cf0387a148b221d`, records under `outside/h410/out/` on `eid-outside/eid-1/outside-h410-usability`. This part is `bun rig/table.ts 3` over the records of `rig/edit.ts` (`bash rig/lane-edit.sh <lane> <port> <cell>`) and `rig/sort.ts` (`bash rig/lane-sort.sh <lane> <port> <cell>`).

### A. The edit alone (`ed-*`)

One session: a shell command prints 30,762 bytes, the agent marks them with `eidnara_reduce` ("Queued: drop §5§. User text is not eligible for a drop." in every cell), then turns at once, a pause of 320 s (longer than the default `cache_ttl` of five minutes), and two more turns. Hosts: Pi 1.12.0 and OpenCode 1.19.6 (pinned), Pi 1.9.1 (fetch answered no) and OpenCode 1.19.5 (setup continued), as set up; `-off`: with `compaction.enabled: false` and `compaction.edits: true` in the person's file. Three forms by the turns before the pause: 2 of 8 KB; 4 of 40 KB (`-r2`); 10 of 40 KB (`-r3`). A fourth (`-r4`): 10 of 40 KB and then, in the pause's place, six turns of 8 KB 30 s apart.

| cell | host | turns behind the mark before the pause; the last request before it, bytes | first request behind the pause: bytes; tool output in it | requests that hold the marked output | status at the end |
|---|---|---|---|---|---|
| `ed-pi12` | Pi 1.12.0 | 2; 60,172 | 68,563; 30,762 | 4 of 4 | Usage: 17,141 / 150,000 tokens; Reclaimable / eligible: 0.0% · 0 / 11,616 tok |
| `ed-pi91-no` | Pi 1.9.1 | 2; 60,175 | 68,566; 30,762 | 4 of 4 | Usage: 17,142; Reclaimable / eligible: 0.0% · 0 / 11,616 tok |
| `ed-pi91-off` | Pi 1.9.1, edits alone | 2; 60,303 | 68,694; 30,762 | 4 of 4 | "Eidnara makes no summary here; the agent can drop tool output, and Pi compacts."; Usage: 17,174; Reclaimable / eligible: 0.0% · 0 / 11,616 tok |
| `ed-pi12-off` | Pi 1.12.0, edits alone | 2; 60,303 | 68,694; 30,762 | 4 of 4 | the same sentence; Usage: 17,174; Reclaimable / eligible: 0.0% · 0 / 11,616 tok |
| `ed-oc196` | OpenCode 1.19.6 | 2; 93,756 | 102,147; 30,762 | 4 of 4 | Usage: 25,537; Pending: 1 drop, 16 tags; Reclaimable / eligible: 0.0% · 0 / 11,628 tok |
| `ed-oc195` | OpenCode 1.19.5 | 2; 93,756 | 102,147; 30,762 | 4 of 4 | Usage: 25,537; Pending: 1 drop, 16 tags; Reclaimable / eligible: 0.0% · 0 / 11,628 tok |
| `ed-pi12-r2` | Pi 1.12.0 | 4; 175,348 | 216,544; 30,762 | 6 of 6 | Usage: 54,136; Reclaimable / eligible: 0.0% · 0 / 44,464 tok |
| `ed-pi91-no-r2` | Pi 1.9.1 | 4; 175,351 | 216,547; 30,762 | 6 of 6 | Usage: 54,137; Reclaimable / eligible: 0.0% · 0 / 44,464 tok |
| `ed-pi91-off-r2` | Pi 1.9.1, edits alone | 4; 175,479 | 216,675; 30,762 | 6 of 6 | Usage: 54,169; Reclaimable / eligible: 0.0% · 0 / 44,464 tok |
| `ed-pi12-off-r2` | Pi 1.12.0, edits alone | 4; 175,479 | 216,675; 30,762 | 6 of 6 | Usage: 54,169; Reclaimable / eligible: 0.0% · 0 / 44,464 tok |
| `ed-oc196-r2` | OpenCode 1.19.6 | 4; 208,938 | 250,134; 30,762 | 6 of 6 | Usage: 62,534; Pending: 1 drop, 20 tags; Pass reasons: HARD first_render ×1, HARD ttl_expiry ×1, SOFT+ - ×8; Reclaimable / eligible: 0.0% · 0 / 44,476 tok |
| `ed-oc195-r2` | OpenCode 1.19.5 | 4; 208,938 | 250,134; 30,762 | 6 of 6 | Usage: 62,534; Pending: 1 drop, 20 tags; Reclaimable / eligible: 0.0% · 0 / 44,476 tok |
| `ed-pi12-off-r3` | Pi 1.12.0, edits alone | 10; 422,579 | 432,291; 63 | 10 of 12: none behind the pause | Usage: 108,073; Reclaimable / eligible: 0.3% · 282 / 91,472 tok |
| `ed-pi91-off-r3` | Pi 1.9.1, edits alone | 10; 422,579 | 432,291; 63 | 10 of 12: none behind the pause | Usage: 108,073; Reclaimable / eligible: 0.3% · 282 / 91,472 tok |
| `ed-pi91-no-r3` | Pi 1.9.1 | 10; 422,451 | 432,163; 63 | 10 of 12: none behind the pause | Usage: 108,041; Reclaimable / eligible: 0.3% · 282 / 91,472 tok |
| `ed-oc195-r3` | OpenCode 1.19.5 | 10; 456,038 | 465,705; 63 | 10 of 12: none behind the pause | Usage: 116,427; Pending: 0 drops, 32 tags; Pass reasons: HARD epoch_change ×1, HARD first_render ×1, HARD ttl_expiry ×1, SOFT+ - ×14; Reclaimable / eligible: 0.3% · 288 / 91,478 tok |
| `ed-pi12-off-r4` | Pi 1.12.0, edits alone | 10; 422,579; then no pause: 6 turns of 8 KB 30 s apart | 463,686; 30,762 | 16 of 16 | Usage: 124,345; Reclaimable / eligible: 0.0% · 0 / 53 tok |
| `ed-pi91-no-r4` | Pi 1.9.1 | 10; 422,451; then 6 turns 30 s apart | 463,558; 30,762 | 16 of 16 | Usage: 124,313; Reclaimable / eligible: 0.0% · 0 / 2 tok |
| `ed-oc195-r4` | OpenCode 1.19.5 | 10; 456,038; then 6 turns 30 s apart | 497,145; 30,762 | 16 of 16 | Usage: 132,710; Pending: 1 drop, 40 tags; Pass reasons: HARD epoch_change ×1, HARD first_render ×1, SOFT+ - ×19; Reclaimable / eligible: 0.0% · 0 / 59 tok |

What it says. For the statement: the agent's edit takes effect with no summary of Eidnara's and on a harness with no copy (`ed-pi91-no-r3`, `ed-pi91-off-r3`, `ed-oc195-r3`: the request behind the pause holds 63 bytes of tool output, the mark's own answer, where the one before held 30,762). My bet expected the edit to go with the fold on such a host: wrong. The condition is the same on every host: a pause of the person's longer than the cache's five minutes, and a session past the threshold (not at 17,141 to 62,534 tokens of 150,000; at 108,041 to 116,427). Past the threshold and with no such pause the output stays: 16 of 16 requests in each cell of the fourth form, at a turn every 30 s. In the hours of part 1, whose turns are a second or two apart, the output stood until a summary took it. The finding is `OUTSIDE-use-marked-output-leaves-only-behind-a-pause`. The pinned harnesses as set up were not run in the third form, since Eidnara's first summary comes at long turn 7 there.

### B. The sorting (`so-*`)

S1 states thirty rules that hold for every task (s001 to s030, 479 characters each); S2, a later session, thirty remarks on one piece of work (e001 to e030, 479 characters each, each says "in this change"), stays open up to 100 s for the sorting; S3 and S4 are new sessions whose first request is read. The scripted extraction stores all sixty as lasting statements; the scripted sorter answers `episode` for "in this change" and `standing` for the rest.

| cell | harness | sorting requests | extraction requests | block of S3 and of S4, bytes | of the 30 rules in it | of the 30 remarks in it | ids in the block's order |
|---|---|---|---|---|---|---|---|
| `so-pi12` | Pi 1.12.0 | 9 | 69 | 14,358; 14,358 | 26; 26 | 0; 0 | s012 s028 s011 s019 s027 s006 s021 s016 s007 s029 s025 s010 s005 s022 s013 s008 s023 s020 s017 s014 s009 s015 s030 s018 s026 s024 |
| `so-pi12-r2` | Pi 1.12.0 | 9 | 70 | 14,358; 14,358 | 26; 26 | 0; 0 | (26 of s001 to s030) |
| `so-pi91-no` | Pi 1.9.1 | 0 | 68 | 14,358; 14,358 | 0; 0 | 26; 26 | e013 e015 e019 e022 e010 e018 e017 e029 e011 e016 e014 e024 e009 e021 e028 e023 e008 e025 e007 e027 e006 e030 e005 e012 e026 e020 |
| `so-pi91-no-r2` | Pi 1.9.1 | 0 | 69 | 14,358; 14,358 | 0; 0 | 26; 26 | (26 of e001 to e030) |
| `so-oc196` | OpenCode 1.19.6 | 2 | 62 | 14,358; 14,358 | 26; 26 | 0; 0 | s030 s024 s016 s025 s019 s013 s018 s028 s012 s026 s009 s007 s020 s005 s022 s010 s011 s014 s023 s029 s027 s021 s008 s006 s017 s015 |
| `so-oc196-r2` | OpenCode 1.19.6 | 2 | 61 | 14,358; 14,358 | 26; 26 | 0; 0 | (26 of s001 to s030) |
| `so-oc195` | OpenCode 1.19.5 | 0 | 59 | 14,358; 14,358 | 0; 0 | 26; 26 | e021 e029 e024 e015 e026 e023 e016 e009 e017 e030 e010 e012 e025 e020 e006 e022 e007 e018 e005 e027 e008 e014 e011 e013 e028 e019 |
| `so-oc195-r2` | OpenCode 1.19.5 | 0 | 62 | 14,358; 14,358 | 0; 0 | 26; 26 | (26 of e001 to e030) |

What it says. On a harness with no copy the block of a new session holds the newest statements and no model has said which of them hold for every task: 0 of 30 rules and 26 of 30 remarks, where a pinned harness holds 26 and 0. The same build against itself: each of the four cells was run twice with the same 26 and 0 or 0 and 26, and the same 9, 2, 0 and 0 sorting requests (69 and 70, 68 and 69, 62 and 61, 59 and 62 extraction requests). The finding is `OUTSIDE-use-no-copy-block-goes-by-recency`.

**Limits.** One run a cell in A, two in B; a scripted model, extraction and sorter; one kind of tool output and one length of pause in A; statements of one length and a block of 4,000 tokens as shipped in B.
