OUTSIDE explore: the hook's selection on the repository's own paraphrase set: 16 of 24 questions are given the memory that answers them, 8 are not at any limit, and with no hook none is given unasked

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h374 (explore, system; O5.2), host x86_64. Build: the head of `eid/eid-1/2167-gateway-serves-capture`
(`cd8a1ac191`). Branch `eid-outside/eid-1/outside-h374-system`, `outside/h374/` (`rig/paraphrase.ts`,
`records/paraphrase-3.txt`, `-8.txt`, `-32.txt`). This is the measured comparison behind the finding
`OUTSIDE-explore-hook-select`, whose selection is one Find with the typed message as its query.

**What was measured.** The set is the product's own: the 60 memories and the 24 questions "which a developer asks
later in other words" of `packages/e2e-tests/tests/fixture-production-search.test.ts` (`MEMORIES`, `QUESTIONS`), read
out of that file as they stand. `bun rig/paraphrase.ts seed` handed the 60 memories in as typed parts through the
contract's `capture` into a project of their own and worked each piece with an output that quotes every source whole
(`SEEDED memories=60 questions=24 pieces=4 sources_worked=60`; `eidnara-host workspace show`: `{"memories":60,
"kept_for_one_person":60,…}`). `bun rig/paraphrase.ts ask <limit>` then sent, for each question, the one Find that the
hook's selection sends (the question as `query`, `sources` `["memory"]`, the limit) and read each result; a question
counts where a result's text is the memory that the test file names as its answer. No harness and no model took part.

```text
ASKED limit=3 questions=24 answered_by_the_selection=13 mean_results=2.9
ASKED limit=8 questions=24 answered_by_the_selection=16 mean_results=6.4
ASKED limit=32 questions=24 answered_by_the_selection=16 mean_results=12.5
```

| Arm | Questions of 24 whose memory reaches the model in the request of the question itself |
| --- | --- |
| the default branch's tool mode, no hook, the model not asking | 0 (nothing is sent unasked: `tip-sel-3-nohook`) |
| the hook's selection, limit 3 | 13 |
| the hook's selection, limit 8 (its default) | 16 |
| the hook's selection, limit 32 (the contract's most) | 16 |

At limit 8 the memory stood first for 8 questions, second or third for 5 and fourth to eighth for 3. The 8 questions
that no limit reaches share no term with their memory under the build's term rule, as "how many calls can a client
make before it gets throttled" against "The API rate limiter allows 100 requests per minute per token […]":

```text
absent  of 8 results | how many calls can a client make before it gets throttled
absent  of 4 results | where are schema changes kept and how are they applied
absent  of 8 results | how does the app get its credentials and API keys
absent  of 3 results | what happens when an async task fails
absent  of 8 results | how long until an idle user gets logged out
absent  of 4 results | what endpoint does the liveness probe call
absent  of 8 results | how does code reach the live environment
absent  of 8 results | how are user credentials stored securely
```

(the counts of results are those at limit 8; at limit 32 the same eight are absent among 3 to 32 results). A check of the seat's own, apart from the build (`rig/shared-terms.ts`: each question lowered, cut into runs of letters and digits, the build's listed common words taken out, each left term looked for in the answering memory's lowered text), finds no shared term for any of the eight.

**What it says for the idea.** Two thirds of this set's questions get their memory with no call of the model's and no
change of the product; one third cannot, whatever the limit, because the selection is the Find of release 1. That third
is the measured case for a `select` request of the contract that does not go by shared terms (the daemon's ranked
search or its block), and the two thirds are what a harness with a prompt hook can have before that request exists.
The same Find is what the README tells a model with tool access alone to ask by itself, so the eight absent questions
are absent on that road too.

**Limits.** One set, 24 questions, one build, one run of each limit; the result is exact for this set and build (the
Find is deterministic over a fixed store) and says nothing of another corpus. The memories were stored as whole quoted
sources by a scripted output, so their text is the test file's text behind `User stated: `. The test file's own arms
(the plugins' ranked search and its legacy scan) were not run here, so this table has no row for them.
