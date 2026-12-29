OUTSIDE use: the crossing of two captures is between two harnesses; two windows of one harness did not cross in 36 pairs

## What I need

Nothing. This is an outside seat's finding for the lead; it closes a limit that `OUTSIDE-use-held-back-correction-lands-over-newer` and `OUTSIDE-use-two-opposite-rules-both-stand` left open ("OpenCode beside OpenCode was not tried"; "no standing rule was not tried with two Pi windows").

## What I have

Seat h277 (use, ergonomics). Build `origin/main` at `ad82686441a682788aedb43cf2cfabff772b0bde`, Pi 1.12.0, OpenCode 1.19.6, host x86_64, scripted model; `rig/probe-same.ts` on the second data root.

**What I ran.** Two windows of one harness in one project (Pi beside Pi, then OpenCode beside OpenCode). For each gap between the two typed sentences, once with a rule "For T we use amber." standing (window 1 types birch, window 2 types cedar) and once with no rule (window 1 types amber, window 2 types cedar). Gaps 0, 5, 15, 40, 100, 250 ms with the scripted model's millisecond extraction (12 pairs a harness), and 300, 1,000, 2,000 ms with an extraction that takes 3 seconds (`H277_DELAY_MS=3000`, 6 pairs a harness). The list was read once both captures had answered and again after each window had typed one more unrelated line.

**What I saw.** 36 pairs, no crossing: one rule stood each time, the later-typed one in 35 (at a gap of 0 ms with no rule, the first window's). No pair left two rules, and no sentence waited for a later message.

```
18:25:20 pi beside pi, a rule stood, window 2 0 ms behind: then cedar; after both typed again cedar
18:26:09 pi beside pi, no rule, window 2 0 ms behind: then amber; after both typed again amber
18:26:15 pi beside pi, no rule, window 2 5 ms behind: then cedar; after both typed again cedar
18:23:40 oc beside oc, a rule stood, window 2 0 ms behind: then cedar; after both typed again cedar
18:24:29 oc beside oc, no rule, window 2 0 ms behind: then cedar; after both typed again cedar
```

Why: one harness's captures go to the model one at a time. With the 3-second extraction the second window's capture request left only when the first had been answered, and was offered the first window's rule (the scripted model's log, `peer-b/logs/probe-same-pi-d.jsonl` and `probe-same-oc-d.jsonl`):

```
18:27:13.412 messages: ["For dpis01 we use birch.","Noted."]  offered about dpis01: ["User stated: For dpis01 we use amber."]
18:27:16.468 messages: ["For dpis01 we use cedar.","Noted."]  offered about dpis01: ["User stated: For dpis01 we use birch."]
18:29:33.337 messages: ["For docs01 we use birch.","Noted."]  offered about docs01: ["User stated: For docs01 we use amber."]
18:29:36.442 messages: ["For docs01 we use cedar.","Noted."]  offered about docs01: ["User stated: For docs01 we use birch."]
18:30:23.825 messages: ["For docs04 we use amber.","Noted.","For docs04 we use cedar."]  offered about docs04: []   (both windows' sentences in one request)
```

Where the list was read 5.5 s after the second sentence and the gap was 300 ms, it still showed the first window's value (the second extraction had not yet answered) and the second's after the next read; that is the model's time and no hold-back.

**What it means for the two findings.** Pi beside OpenCode crossed whenever the second sentence was typed within the first one's extraction (8 of 8 gaps up to 2.7 s with a 3 s extraction; 6 of 15 pairs left two rules where none stood). The difference is that each harness sends its own captures one behind the other and the two harnesses send at the same time. So the order that one harness already gives its own windows is the order the two findings ask for across harnesses: a person with Pi and OpenCode open, or two people with one harness each, is the case that crosses.

**Limits.** One build, one host, a scripted model, 18 pairs a harness, one project. Not tried: two sessions of one harness in two projects, and the tool-only host, which captures nothing.

Records: branch `eid-outside/eid-1/outside-h277-ergonomics`, `outside/h277/rig/probe-same.ts`, `out/probes/probe-same-pi-s.json`, `probe-same-oc-s.json`, `probe-same-pi-d.json`, `probe-same-oc-d.json`, `out/probe-same-*.log`; the same under `~/research/outside/h277/`.
