OUTSIDE use: on Pi 1.8.0, 1.9.0 and 1.9.1 the warning at the terminal is one word over its bound and leaves out the one road that works without a fetch

## What I need

Nothing. This is an outside seat's finding for the lead. It belongs beside h603's page (Pi without the daemon's copy); a failing test stands on my branch.

## What I have

Seat h686 (use, usability), for the source's statement O6.5. Build of the tip `3bd90f28e8`, installed by the README's Install block; Pi from the npm registry; Node.js 24.24.0 and 26.15.1; a scripted model on this host.

**What a person on a release of the row reads at the start.** Pi 1.9.1 under Node.js 24.24.0, a summarizer named, setup's fetch answered no, at Pi's own terminal (`rig/term.sh`, `logs/term-pi-1.9.1-term.raw.txt`; the same in `logs/tui-pi-1.9.1-tui.txt`):

> Warning: For its model calls, Eidnara's daemon runs Pi 1.10.0, 1.11.0 or 1.12.0 under Node.js 24.24.0 alone and has no copy, so it cannot fold history or sort memories for this session. This installation brings none (the installed release is not 1.10.0, 1.11.0 or 1.12.0). Run `eidnara setup --harness pi`, which can fetch both. Then start again. Run `eidnara doctor` for details. Eidnara's log has the rest.

The plugin's log of the same second holds one sentence more, between "Then start again." and "Run `eidnara doctor`":

> Or let Pi compact by itself: set `compaction.enabled` to `false` in eidnara.jsonc, and start again.

**What a person under another Node.js reads.** Pi 1.12.0 under Node.js 26.15.1, the same state, at Pi's terminal (`logs/tui-pi-1.12.0-node26-tui.txt`):

> Warning: For its model calls, Eidnara's daemon runs Pi 1.10.0, 1.11.0 or 1.12.0 under Node.js 24.24.0 alone and has no copy, so it cannot fold history or sort memories for this session. This installation brings none (Node 26.15.1 is not the pinned Node 24.24.0). Run `eidnara setup --harness pi`, which can fetch both. Then start again. Or let Pi compact by itself: set `compaction.enabled` to `false` in eidnara.jsonc, and start again. Run `eidnara doctor` for details.

**Why.** A notice that comes by itself is held to 75 words (`packages/opencode-plugin/src/shared/notice-limit.ts`, `MAX_NOTICE_WORDS`: "OpenCode shows one for twenty seconds, at some four words a second"). Counted by the file's own rule (split at white space): the whole text for a release outside the lock is 76 words (31, 13, 9, 3, 15, 5), for another Node.js 75 (31, 12, 9, 3, 15, 5). `fitNotice` then keeps the parts by rank with "Eidnara's log has the rest." (5 words) in the room: the sentence "Or let Pi compact by itself …" (15 words, rank 4 in `noticeParts` of `credential-notice.ts`) finds 14 words of room and goes; the 5 words on the doctor stay. So on the three releases that the table's row names and the lock does not pin, the sentence goes by one word; the two words more are the list of releases in the parenthesis, which repeats the list of the sentence before it (`runner-offer.ts`, line 244).

**The road that the sentence names works, and it is the one that needs no fetch.** Pi 1.9.1, the user file as setup wrote it with `"compaction": { "enabled": false }` added, the long session of fourteen turns (`H686_MODE=limit H686_CONFIG_CELL=pi-1.9.1-compoff rig/day.sh pi-1.9.1-compoff-limit …`, record `out/pi-1.9.1-compoff-limit.json`):

| Pi 1.9.1, no copy, a summarizer named | Pi's compaction at its threshold: done / cancelled | Requests the provider refused | `memory_capture` calls | Tools of Eidnara in each request |
|---|---|---|---|---|
| as setup leaves the file | 0 / 4 | 1 (840,399 bytes) | 34 | `eidnara_search`, `eidnara_memory`, `eidnara_note`, `eidnara_reduce`, `todowrite` |
| with `compaction.enabled: false` | 1 / 0 | 0 | 32 | the same without `eidnara_reduce` |

The plugin's log there: "session_before_compact: native Pi compaction proceeds (compaction-off mode)", once; the warning of the start then reads "… so it cannot sort memories for this session. …" and is whole. So a person on 1.8.0, 1.9.0 or 1.9.1 who says no to the fetch has one setting that gives a session which compacts and still reads what is said for memory, and the terminal is the one place where its sentence is cut; the log has it, and no notice or status of the session points at the log's path (the doctor prints it).

**A second road, seen by the way.** One data root on which a session of Pi 1.12.0 under Node.js 24.24.0 ran once keeps the daemon's copy (`eidnara/harness-closures/216eca5d…`): a later long session there on Pi 1.9.1, and one on Pi 1.12.0 under Node.js 26.15.1, folded (11 `history_summarizer` calls each through `pi/1.12.0`, 14 of 14 turns answered, largest request 431,364 bytes; `rig/mix.sh`, `out/mix-pi191.json`, `out/mix-node26.json`). That is the README's "The copy stays when you upgrade your Pi or your Node.js", held for the upgrade of Node.js, and it shows the first column's sentence to be about the daemon's copy and not about the session's release.

**The failing test.** Branch `eid-outside/eid-1/outside-h686-usability`, `packages/opencode-plugin/src/shared/credential-notice.test.ts`, the test "a Pi of a release outside the lock is shown how to let Pi compact by itself": it gives `createRouteNotices` the reason that `runnerOffer` gives such a Pi (`the installed release is not ${anyRelease(PI_RELEASES)}`), delivers the notice, and expects the sentence in what is shown. At the tip: `bun test src/shared/credential-notice.test.ts -t "a Pi of a release outside the lock"` prints "Expected to contain: \"Or let Pi compact by itself: …\"", "Received: \"For its model calls, … Run `eidnara doctor` for details. Eidnara's log has the rest.\"", 1 fail. The tests of the tree pass beside it because they give a shorter reason: `credential-notice.test.ts` line 843 and `notice-limit.test.ts` line 112 both use "the installed release is not 1.11.0", one release where the lock has three.

**What I would change, small** (one of these; I made none):

1. The parenthesis names the release in hand, as the doctor does ("this is Pi 1.9.1"), in place of the list that the sentence before it already has: four words for ten, 70 words in all, and the person is told the one fact the notice lacks.
2. Or the bound of 75 words is OpenCode's alone, since its reason is OpenCode's twenty seconds: Pi draws a warning into the session's own lines, where it stays.
3. And the tests take the reason from the lock's releases, so that a fourth pinned release cannot cut the sentence again unseen.

**Limits.** One look at each terminal; the counts of words are by the rule of `wordsIn` (`rig/words.ts` prints them: 31 + 13 + 9 + 3 + 15 + 5 = 76 and 31 + 12 + 9 + 3 + 15 + 5 = 75). The road of `compaction.enabled: false` was walked once, in Pi's RPC mode, with a scripted model. With h603's page landed (a threshold compaction is Pi's while the daemon can make no call), the cut sentence matters less for the compaction and as much for what a person is told. Records: `~/research/outside/h686/`; branch as above, `outside/h686/`.
