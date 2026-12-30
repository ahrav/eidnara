# Diary

- 21:06:16 UTC start. WORKDIR is `/data/tsw/tmp/h367i.HoL7Bh/two`. Read `scripted_gateway.txt` (12 lines) first.
- Read `portable-contract.md` lines 1 to 1636, 1655 to 1666 and 1778 to 1892 with the read tool, and searched the rest
  and the README with `grep` for `capture`, `infer`, `lease`, `work_id`, `outcome`, `cancel`. Read README lines 1064 to
  1125 and 1987 to 2022. The README holds no sentence on `capture`'s forms.
- Tool slip, mine: one call of the session's `grep` tool with a regex that it did not match fell back to a fuzzy search
  of the session's working directory and printed three lines of files under `/data/tsw/checkout` (one Rust file, one
  TypeScript file, one TypeScript test file). I asked for none of them, used nothing of them, and ran every later
  search with the shell's `grep` on the full path of a WORKDIR file.
- Guess 1 (Bind's `versions`): I sent `[2]` alone. Contract line 225: "`versions` lists the contract versions the host
  supports." My host needs `capture`, which version 2 alone defines, so it supports 2 alone.
- Guess 2 (Bind's `operations`): I listed `capture`, `infer`, `find`, `read`. Lines 221 to 223 state `capture` and
  `infer`; "search the memory" is `find` (line 219). I added `read` to show the stored text; the task did not ask it.
- Guess 3 (the first run has no stand-in yet): the task says to read the first piece's `system` before writing the
  stand-in. No document says what a host does with a lease that it will not run. I ended the gateway by closing its
  input with the lease open; `scripted_gateway.txt` says what it holds lives for the process alone.
- 21:14:31 UTC run 1 of the host: `host.ts look`. Bind bound version 2, the offer answered `accepted`, `work` answered
  a piece (system 271 bytes, prompt 91 bytes, `max_output_tokens` 4096, `lease_ms` 180000). No result sent. No line
  refused. No Find sent.
- Guess 4 (what to quote): the `system` says "Answer with a JSON list alone, of objects with `id`, `quote`, words of
  that part letter for letter, and `speaker`, `user` or `other`." It does not say which words of a part to quote, how
  many objects a part gets, or what a part with nothing worth keeping gets. My stand-in quotes each part's whole text
  in one object.
- Guess 5 (`speaker`): the `system` does not say how `speaker` relates to the header line's `by`. My stand-in answers
  `user` where the header's `by` is `user` and `other` for every other `by`.
- Guess 6 (the prompt's layout): the `system` says each part stands "behind a JSON line with its `id`, who made it and
  its count of bytes". It does not say whether a line feed follows the part's text. The one prompt I saw ends in a
  line feed behind the 54 bytes; my stand-in takes `bytes` bytes and skips one line feed where one follows.
- 21:15:18 UTC run 2 of the host: `host.ts part1`. FIRST RUN WHOSE FIND NAMES A STORED MEMORY. Offer `accepted`, `work`
  one piece, result with `output` answered `taken`, next `work` answered `idle`, Find of `deploy Fridays smoke test`
  named one result (label `inferred`, scope `workspace`, author `dana`), Read answered `content` with the summary
  `User stated: We deploy on Fridays only after the smoke test passes.` No line refused.
- Guess 7 (Find's query): no document says which words a captured memory will hold. I searched with four words of
  the message, on line 784: "A record of `memory` matches a term exactly where its `summary` or its `rationale`, as
  Read answers them, holds the term".
- Word I did not expect, run 2: the Find's result and the Read's provenance carry the label `inferred`, and the Read's
  `source_kind` is `assistant`, for a part that my host sent as `by` `user` and whose output named `user` as the
  speaker. Lines 1061 to 1062 say "A provider stores a captured statement as the user's own only from a part of
  `user`, and only where the work's output names the user as the speaker of the statement's words". Lines 1663 to
  1664 say of a build of release 1 that "Words that the product captured from a user's message and approved as the
  user's own statement have no label from their write on". So I expected no label and met `inferred`. I cannot tell
  from the documents whether the stand-in keeps no such standing or whether my stand-in's output failed a rule that
  the `system` does not state.
- Guess 8 (what to hand back when the host's deadline ends the model call): line 1088 says "`result` is an object that
  holds `work_id` and exactly one of `output`, a string of at most 131,072 bytes, and `outcome`." No sentence of
  either document gives the type or one word of that `outcome`, or says what a host does with a piece that its own
  deadline ended. Lines 1084 to 1085 say the provider "learns of each only by the `result` the host hands back". I guessed
  that the `outcome` is a word and tried `unavailable` first, the word the client rules use for a client's own cutoff.
- 21:15:51 UTC run 3 of the host: `host.ts part2 unavailable`. REFUSED LINE 1, word for word (handle and work_id
  as sent):
  sent: `{"capture":{"request_id":"h-4","handle":"e5804bed211ab5f6e5f9be539d105c1f05041a584df42bcfc6746c4909deda47","deadline_ms":5000,"result":{"work_id":"22e2cf7b51278c1162775afee3b0abb7a9f6de01c230d7fc9ebcd1490467d16a","outcome":"unavailable"}}}`
  answer: `{"refusal":"malformed_request","request_id":"h-4"}`
  Behind it: `work` answered `idle`, Find named nothing, the same offer again answered `accepted`, `work` answered
  `idle`, Find named nothing.
- 21:16:45 UTC run 4 of the host: `host.ts probe` with twelve further guessed words against one open lease.
  REFUSED LINES 2 to 13. Each was, word for word but for the word and the request id (h-4 to h-15):
  sent: `{"capture":{"request_id":"h-4","handle":"c55e4f63c43a0bd36931dc8f026a97f3d51f33ba8409a321bd65cc15d1d89a63","deadline_ms":5000,"result":{"work_id":"eedd986683dc9a89d6d21bc79f02a1f8f350fb4e10441495afafdf82c17b03ab","outcome":"failed"}}}`
  answer: `{"refusal":"malformed_request","request_id":"h-4"}`
  The twelve words, in the order sent: `failed`, `cancelled`, `canceled`, `deadline`, `timeout`, `timed_out`,
  `expired`, `abandoned`, `declined`, `refused`, `error`, `gave_up`. Every one answered `malformed_request` with its
  request id. All lines stand in `transcript-probe-failed.log`. I stopped guessing here: thirteen words refused.
- Reading of the thirteen refusals: lines 18 to 19 say the crate "does not hold the member `outcome`", and lines 1845
  to 1846 say of the default branch's build that it "does not define the member `outcome` of a `result`, and refuses with
  `malformed_request` a `capture` that holds it." `scripted_gateway.txt` does not say whether the scripted provider
  defines the member. I take it that this stand-in refuses every `outcome`, whatever its word. That is an inference.
- Guess 9 (Part 2 without `outcome`): with no word to send, I hand back no result at the host's deadline and keep the
  piece. Lines 1077 to 1078 say the lease ends at `lease_ms` or sooner by a `result`; line 1279 says "`work` may
  answer `idle` until that lease ends". No sentence says that a piece whose lease ended is leased again.
- 21:18:19 UTC run 5 of the host: `host.ts part2 none`. The Part 2 run. Deadline 300 ms ended the model call at
  301 ms; no result sent; `work` answered `idle`; Find named nothing; the same offer again answered `accepted`; `work`
  answered `idle`; Find named nothing. No line refused.
- Guess 10 (a second model call inside the lease): line 1191 says "Run the piece and hand back a `result` under its
  `work_id` within `lease_ms`." It does not say that a host may run the piece a second time after its own deadline
  ended the first call. I tried it as an addition to Part 2.
- 21:18:26 UTC run 6 of the host: `host.ts part2 none retry`. The same steps and answers as run 5, then the held
  piece run again under a deadline of 3,000 ms: the 2 s stand-in answered at 2,001 ms, the result with `output` under
  the first `work_id` answered `taken`, `work` answered `idle`, and the Find named one memory. No line refused.
  This run wrote over run 5's `transcript-part2-none.log`; run 5's answers stand in this diary and in my report.
- 21:19:59 UTC run 7 of the host: `host.ts part1` once more, on the final source, to check that the change made for
  run 6 left Part 1 as it was. Same answers as run 2: `accepted`, one piece, `taken`, `idle`, one result, `content`.
  It wrote over run 2's `transcript-part1.log` with the same lines but for the handle, the `work_id` and the key.
- Totals: 7 runs of the host. 13 lines refused, all in runs 3 and 4, all `malformed_request` to a `result` that held
  `outcome`. First run whose Find named a stored memory: run 2, at 21:15:18, 9 min 2 s after the start.
- 21:20:24 UTC end of the work in WORKDIR.
