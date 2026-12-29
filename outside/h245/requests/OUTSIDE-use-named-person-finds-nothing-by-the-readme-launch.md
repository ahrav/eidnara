OUTSIDE use: a person who named themself in the configuration finds none of their rules through either launch the README prints; the launch that finds them stands in no document

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h245 (use, usability), host x86_64, the default branch at `012d425fa` installed by the README's Install block, Pi 1.12.0 as the native host, the tool mode's server by the README's launches. This is the one case of "a rule that one house stores and the other cannot find" that I met inside Eidnara itself. The calls below went through a plain client of the protocol on the installed `eidnara-host` (`rig/plain2.sh`), not through Claude Code: the answers are the server's, and Claude Code hands them on as they are (`OUTSIDE-use-claude-code-drops-the-answers-sentences`).

**What I did.** As the README's Configuration section offers (L1430: "To keep the statements captured from your sessions apart, name yourself in the user configuration before you start a session: `"principal": "alice"`"), I put `"principal": "mira"` into the user file and opened Pi in the project `/…/p/gullwing` (run `pi-20-named`, 08:45 UTC):

```text
typed:    Never write the kelp ledger by hand.
/eidnara-memory-mark list
          1 memory of /…/p/gullwing, page 1 of 1.
          - mem_319498f6a7f9322411dc042e6bc56bf7
            block: User stated: Never write the kelp ledger by hand.
eidnara_search {"query":"kelp"}
          Found 1 result for "kelp": [1] [memory] score=1.00 id=mem_319498f6a7f9322411dc042e6bc56bf7 … User stated: Never write the kelp ledger by hand.
```

Then the tool mode on that project, `memory_find {"query":"kelp","sources":["memory"],"limit":8}` and `memory_read` of that key, under five launches that differ in two members:

| `versions` | `principal` | Find | Read |
|---|---|---|---|
| `[1]` | `me` (the README's two launches, L1114 and L1120, and so the Claude Code registration) | `{"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}` | `{"outcome":"missing","request_id":"call-2"}` |
| `[1]` | `mira` | the same | the same |
| `[2]` | `me` | the same | the same |
| `[2]` | `mira` | `"results":[{"key":"mem_3194…","provenance":{"applies_to":"mira","author":"mira","scope":"principal"},"revision":1,"source":"memory"}]` | `"summary":"User stated: Never write the kelp ledger by hand."`, `"provenance":{"applies_to":"mira","author":"mira","lineage":"memory_capture","scope":"principal","source_kind":"assistant"}` |
| `[1,2]` | `mira` | found, as the row above; the launch's log says `"version":2` | not asked |

In the first project, whose rules were captured with no name set, the launch with `[2]` and `mira` found them as well (`"provenance":{"scope":"workspace"}`). So one launch, `"versions":[1,2]` with the configuration's name as `principal`, reaches both kinds; the README's reaches one.

**What the README says.** L1173, the last sentence of "What this release gives": "Under version 1, as in the launches above, no Find reaches a rule that was captured under a `principal` of your configuration." That is true and it is where the document stops: it names the launches that do not reach the rule and gives none that does. The Claude Code paragraph tells the person to take "the object of the second launch above" (L1181). `"versions":[2]` stands in no command of the README (the only `versions` printed are `[1]`, twice), and no sentence says that the launch's `principal` has to be the configuration's name: the example value is `me`.

**What the person sees.** The answer of the README's launch is the answer of an empty project, of memory turned off and of a search with no match (`OUTSIDE-use-four-states-same-bytes`): `complete`, `current`, no result; the registration says `✔ Connected`. Nothing says "your rules are kept under a name". A person who set the name for the reason the README gives, and then follows the README's Claude Code steps, has a tool-only house that answers that the project remembers nothing, for every rule they state from then on.

**Beside it, a gain the README does not show.** Under version 2 and the right name the answer says who wrote the rule and whom it applies to (`author`, `applies_to`). So the question "where did this rule come from" (thing 7 of the walk) gets a person's name in the tool-only house exactly where the person has named themself, and the writer's kind `assistant` alone otherwise.

**The counts.** Launches tried: 5. Launches that found the named rule: 2, neither printed in a document. Launches the README prints: 2; of them that found it: 0. Sentences that say what to write instead: 0.

**Where it stands.** README L1114, L1120 (the launches), L1173 (the sentence), L1181 (which launch Claude Code gets), L1430-1435 (the name). The rule itself is the contract's (`docs/portable-contract.md`, the scope `principal` under version 2).

**What I would change, in the documents.** (1) Behind L1173's sentence, the launch that does reach it: "where your configuration names a `principal`, write `"versions":[1,2]` and that name as `principal` in the launch". (2) In the Claude Code paragraph, the same in half a sentence where it says which launch to take. (3) Consider printing the two launches with `"versions":[1,2]` at once: on this build that bound version 2 and found the unnamed rules as before (one run, the first project); whether release 1's readers need `[1]` there is the lead's.

**Limits.** One host, one run of each launch, a plain client; one rule, captured by a scripted extractor. I did not try a name that differs in case, nor a project's own file, nor OpenCode. With the name taken out of the user file again, Pi itself no longer lists or finds the rule in that project (`pi-21-unnamed`: "has no memory to list"), as L1431-1432 say.

**A second walk.** On a fresh data root and another project (`w2pi-20-named`, 09:00 UTC, the same five launches) the outcome was the same: `[1]`/`me`, `[1]`/`mira` and `[2]`/`me` found nothing, `[2]`/`mira` and `[1,2]`/`mira` found the rule with `"author":"mira"`.
