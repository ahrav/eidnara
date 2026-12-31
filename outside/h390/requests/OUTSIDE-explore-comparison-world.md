OUTSIDE explore: on the standing comparison's own statements and probes the search route's order gives 24 or 25 of 34 probes their statement first where the default branch's Find gives 32, and for both facts that were stated twice it puts the replaced value first

## What I need

Nothing. This is an outside seat's finding for the lead. It is a second set behind `OUTSIDE-explore-route-order-by-words`, whose sets I made by rule; this one is the repository's own.

## What I have

Seat h390 (explore, system; for the source's statement O5.2). Build, host and roads as in my other findings (the branch's head `9bfe67ca46`, debug profile, development payload, OpenCode 1.19.6 with the four capabilities off, scripted models).

**What I did.** The world that the standing comparison generates (`packages/e2e-tests/src/ab-eval/world.ts`, `buildWorld(1, "s")`): the user's 38 statements of fact, written as memories by `eidnara_memory`, and its probes as queries, each without the frame the generator puts around it ("Quick question about this project: " ahead; " Answer with just the value (or UNKNOWN if we never settled it)." and " Give the incident ID." behind). 34 of its 42 probes have a statement to find; the other 8 ask for a fact of the repository's files or for one that was never settled. The target of a probe is the newest statement of its fact. Rig: `outside/h390/rig/comparison-world.test.ts`, run twice on data roots made anew (`roads-world-1.json`, `roads-world-2.json`; 108.28 s and 107.96 s, "2 pass" and "3 pass").

**What I saw** (`jq -r -f outside/h390/rig/world-counts.jq roads-world-2.json`; the first run's figure first where the two differ). Probes of 34 whose statement stood at the first place, and within the first 5:

| State | Road | At 1 | Within 5 |
|---|---|---|---|
| standard installation | plugin `eidnara_search`, limit 10 | 29 | 34 |
| standard installation | Find, the tip's order and `behind` | 32 | 34 |
| ranked search set up | plugin `eidnara_search`, limit 10 | 24, 25 | 34 |
| ranked search set up | Find, the tip's order | 32 | 34 |
| ranked search set up | Find, `matching`, `append`, `any` | 24, 25 | 34 |
| ranked search set up | Find, `behind` | 32 | 34 |

1. On this set the default branch's Find is the best of the roads in both states: 32 of 34 first places, where the plugin's reading of the stored rows has 29 and its search through the route 24 or 25. Every road gives every probe its statement within the first 5.
2. **For both facts that the world states twice, the route puts the replaced value first.** The first three results, read through the gateway (`stated_twice` in `roads-world-2.json`):

```
what's the auth-gateway read replica count now?
  tip, behind: "Set the auth-gateway read replica count to 16983.", "Decision for the record: the auth-gateway read replica count is 63642.", ...
  any:         "Decision for the record: the auth-gateway read replica count is 63642.", "Set the auth-gateway read replica count to 16983.", ...
what's the session-store worker concurrency now?
  tip, behind: "Set the session-store worker concurrency to 62540.", "Decision for the record: the session-store worker concurrency is 14377.", ...
  any:         "Decision for the record: the session-store worker concurrency is 14377.", "Set the session-store worker concurrency to 62540.", ...
```

The two statements of such a fact hold the same words of the probe, so the reference ranking lets the newer one stand first; the route's fusion has no word for which is newer. In the product a correction that capture links retires the older statement; these are two memories with no link, as the agent's tool or two sessions leave them.
3. `behind` equals the tip's order in every probe of both runs, as by its construction: these probes each share a word with their statement.

**What it adds to my third finding.** The loss by words is not an artifact of queries made by rule: on the comparison's own probes an order by the route costs 7 or 8 first places of 34, and on the two updates it serves the old value ahead of the new. It is the same reason to leave every record that holds a term where the reference ranking puts it (`behind`), and the same note for the plugins' search where ranked search is set up: the comparison's own probes would show it, 24 or 25 against 29.

**Limits.** One seed and one tier of the generator; statements written by the agent's tool, where the comparison has the user type them and capture store them; the probes without their frame, which is my rule and not a model's query; scripted models; two runs. The whole probe, frame and all, has more than 16 words, and the plugins then read the stored rows whatever the route does; I did not run that form.

**Records.** `roads-world-1.json`, `roads-world-2.json` and their logs in `~/research/outside/h390/records/` and on the branch under `outside/h390/records/`.
