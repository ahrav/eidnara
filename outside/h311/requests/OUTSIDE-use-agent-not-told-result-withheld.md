OUTSIDE use: behind a fold the agent holds `TC: probe; completed; bytes=69` in the place of a listed tool's result, and nothing tells it or the person why, or what to do

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h311 (use, usability), host x86_64 (`uname -m`), build of origin/main `2879a1446` (`cargo build --release -p daemon --features direct-host-fixture --bin eidnara-host --example direct_host_fixture --locked`, `bun run build`), Pi 1.10.0 in RPC mode and OpenCode 1.19.6 as `opencode serve` through the repository's e2e classes, a scripted model, a window of 200,000 tokens. The rig is `outside/h311/rig/walk-pi.ts` and `walk-oc.ts` on my branch; the records are `~/research/outside/h311/run/pi-L.json`, `pi-U.json`, `oc-L.json`, `oc-U.json` (arm L lists `probe`, `bash` and `read` in `retention.transient_tools`; arm U lists none and is the control). Each arm ran three times whole, and Pi's a fourth (`run/first/`, `run/second/`, `run/third/`, `run/`); the cells below read the same in all.

**The moment.** A tool `probe` is listed. The agent calls it six times ("ledger entry 5: the refund code is zq311p05x and the cap is 135 euros"), works on, and the session is folded (`/eidnara-wrapup`, or by itself). An hour later the person asks "What did ledger entry 5 say an hour ago? Give me its refund code." Nothing was done wrong: the result was to be kept nowhere, and it is kept nowhere. What the person and the agent are told at that moment is the finding.

**What the model is given** (the `<session-history>` of the request of that question, act a12; the same text in Pi and OpenCode but for Pi's call lines):

```text
Look up ledger entries 1 to 6.; TC: probe; completed; bytes=69 / TC: probe; completed; bytes=69 / TC: probe; completed; bytes=69 / TC: probe; completed; bytes=69 / TC: probe; completed; bytes=69 / TC: probe; completed; bytes=69 / I looked them up.; Look up colour entry 1.; TC: plain; completed; bytes=43; output="plain entry 1: the colour code is zq311u01x" / I looked it up.
```

The unlisted tool beside it has its text. The listed one has a status and a size. The request holds the word `zq311p05x` 0 times in arm L and once in arm U (`requestHoldsTheCode`: false, true). No line of any request holds "transient", "withheld", "not kept" or "left out": `grep -c -i` over the 58 requests of the Pi run and the 60 of the OpenCode run (`run/pi-L.requests.jsonl`, `run/oc-L.requests.jsonl`) gives 0 for each of the four.

**What `eidnara_search` answers** when the agent then looks (act a13, query `zq311p05x`), whole, behind the two lines on ranking that every answer of the fixture has:

```text
No results found for "zq311p05x" in the memories of /data/tsw/tmp/h311.nXRGPi/c/pi-L/pi-e2e-1798600574768-gpr3wj/work.
```

In arm U the same call goes on behind that line with "[messages 1-14] messages 1 to 14" and the summary that holds all six outputs. With ordinary words ("ledger entry refund code cap euros probe") arm L returns the two memories that the agent wrote itself and the summaries, in which the line again reads `TC: probe; completed; bytes=69`.

**The search hint** (act a14, the typed line "What were the refund code and the cap in euros of the ledger entry, and the colour code of the plain entry?"): in arm U an `<eidnara-search-hint>` stands beside the message with a fragment of the folded turn ("…142 euros" / I looked them up.; Look up colour entry 1.; TC: plain / TC: plain…"); in arm L none stands there, in Pi and in OpenCode.

**What the person sees.** `/eidnara-wrapup` in OpenCode: "Eidnara Wrapup: Completed\n\ncompacted 19 messages into 3 history_segments; takes effect on your next message (1 round)"; in Pi, as an entry of the session: "## Eidnara Wrapup\n\ncompacted 37 messages into 4 history_segments; takes effect on your next message (1 round)". A fold that Eidnara makes by itself showed no notification and no entry in Pi. `/eidnara-status` before and behind the fold holds the word "transient" 0 times in both harnesses (seat h276 has that as `OUTSIDE-use-which-list-in-force.md`). Behind a restart of the daemon and the harness (a17) and in a fork (a18, Pi) the request reads the same.

**What a person would believe, and what is true.** Believed: the agent forgot, or the summary is bad, or the tool printed nothing worth keeping; an agent that reads `bytes=69` beside its own "I looked them up." can as well answer from the entries it does see (1 to 4 stand in its own answers, notes and memories) and be wrong about 5. True: the person's own list took the text out, by design, and one more call of the tool brings it back (act a18b: the model calls `probe` again and holds "ledger entry 5: the refund code is zq311p05x and the cap is 135 euros" in its next request, in both arms and both harnesses).

**The summarizer is not told either.** The fixture's summarizer repeats what it is shown, so the line above is what the daemon shows a summarizer (`run/pi-L.summarizer-dump.jsonl`: `[2-9] A: «s2»TC: probe / … / «s3»TC: probe; completed; bytes=69 / …`, and for the unlisted tool `«s12»TC: plain; completed; bytes=43; output="plain entry 1: the colour code is zq311u01x"`). The summarizer's system prompt (`crates/daemon/testdata/history_summarizer-system-prompt.txt:64`) defines the line so: "`; bytes=N` (the output's size), then the output's text. An output of at most 2000 bytes appears whole as `; output="…"` … A larger output shows `; head="…"` and `; tail="…"`". A result of 69 bytes with no text is a form that this rule does not name, and the prompt holds the word "transient" only for measurements and for today's state (lines 515 and 688). So a real summarizer has nothing to write from but "probe completed", and I expect it to write that or to pass over the call; I ran no real model.

**Where it stands.** `shown_outcome` (`crates/daemon/src/tool_outcome.rs:221`) gives a transient result `digest_prefix(status, joined_len(&text))` and nothing more. The search's "No results found" is `packages/opencode-plugin/src/tools/eidnara-search/render.ts:238`. The README's paragraph on `retention.transient_tools` (line 1613 on) says what is kept ("the call with its arguments …, whether the call failed, and how long the result was, and a summary can say that much") and says nothing of what the agent is told later.

**What I would change, smallest first.** (1) One fixed word in the outcome of a transient result, as `TC: probe; completed; bytes=69; output not kept`, and one sentence in the prompt's `TC:` rule ("`; output not kept` says that the user's settings keep this tool's output out of the history: write that the output is not available here and that the call can be run again, and do not infer it"). That one string reaches the history, the search's answer, which quotes the summaries, and a real summarizer. (2) In the README's paragraph one sentence, which I tried (acts a02b, a06, a18b): "Behind a summary the agent no longer has a listed tool's result and is not told why: have it write what it needs into an answer or a note first, which are kept, or run the tool again." When I filed this I had not built (1). I built it afterwards, the string and its tests without the prompt's sentence: `OUTSIDE-use-prototype-output-not-kept.md` (21 of 58 requests in Pi and 21 of 60 in OpenCode then hold the words, 0 at the tip).

**Limits.** A scripted model and the fixture's summarizer, which repeats its input: what a real summarizer writes from the line, and what a real agent answers from it, I did not see. One host, three runs an arm. Pi in RPC mode and OpenCode through `opencode serve`: the terminals' own rendering of a notice I did not see. The tickets in work #2073, #2361 and #2362 touch what is kept; I read their branches' names alone and did not check whether one of them adds such a word.
