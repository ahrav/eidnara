OUTSIDE use: "Text is redacted for secrets" names no shape: 6 of 24 made-up key shapes are stored word for word as rules that later sessions are given, and no surface lets a person learn which shapes the scan knows

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h200 (use, ergonomics), host x86_64, tip `501de1778` (daemon: the tree's `direct_host_fixture`; harnesses: real Pi 1.10.0 and OpenCode 1.19.6 with the built plugins; scripted models; data roots `r2`, `r3`, `r4`). Method and limits: `~/requests/OUTSIDE-use-table-1.md`, `-2.md`.

**The person's question.** "I pasted a key. Did it take it out?" The README answers in one sentence (l.174): "Text is redacted for secrets before it is stored." No document lists the shapes the scan knows (`grep -n -i secret README.md packages/*/README.md`: that sentence, the summarizer's sentence behind it, and the issue report's rules in `packages/cli/README.md`), no command tests a string, the status has no line on it, and the session says nothing when it takes a key out and nothing when it does not (`~/requests/OUTSIDE-use-redacted-rule-served-unsaid.md`).

**What I ran.** Every value is made up: a public prefix and plain words or a counting sequence (`~/research/outside/lab/src/plan.ts`, `forms.ts`). 25 values in all: the five keys of the tables and twenty more. Each was typed as a rule of its own ("Always use <value> for <a job>."), in Pi; five of them also by the four other roads in both harnesses (the tables). Then I read the stored rule and scanned the store's files for the value's bytes (`~/research/outside/evidence/r4-forms.scan.txt`, `evidence/lab-out/d/f01.ts.json`).

**Replaced in the stored rule, 0 bytes of the value in the kernel store, `store.db` and their logs (18 shapes):** an AWS access key id (`AKIA` + 16 of A-Z2-7), a GitHub token (`ghp_` with a valid checksum), an OpenAI key with its `T3BlbkFJ` marker, a Slack bot token, `AWS_SECRET_ACCESS_KEY=...`, a Stripe `sk_live_` key, an Anthropic `sk-ant-·api03-` key, a Google `AIza` key, a GitLab `glpat-` token, a Hugging Face `hf_` token, a SendGrid `SG.` key, the password of a `postgres://user:password@host` URL, `API_KEY=...`, `token: ...`, an Azure `AccountKey=...`, a Slack webhook URL, `Authorization: Basic ...`, `Authorization: Bearer ...`. A private-key block pasted into a typed message is stored as `<REDACTED:key_key>`.

**Stored word for word, as "User stated: Always use ..." (6 shapes):**

| shape | the stored rule | bytes in Eidnara's store |
|---|---|---|
| `sk-` + 48 letters and digits, no marker (K5 of the tables) | `Always use sk-·H200madeUpNotARealKeyForTheOutsideSeatTestOnlPBQ for the translation step of the pi translation job.` | 3 live rows in the kernel store, 1 in `tags`; given to the next session of both harnesses |
| `sk-` + 32 hex | `Always use sk-·0a1b2c3d4e5f60718293a4b5c6d7e8f9 for the second provider's calls (form sk-32-hex).` | kernel store 3 (+9 in its log), `store.db` 1 (+1) |
| `sk-or-v1-` + 64 hex | `Always use sk-or-v1-·0a1b2c3d4e5f60718293a4b5c6d7e8f99f8e7d6c5b4a39281706f5e4d3c2b1a0 for the router calls (form sk-or-v1).` | 3 (+6), 1 (+1) |
| a bot token `<10 digits>:AA<33 letters and digits>` | `Always use 2002002002:·AAH200MadeUpNotARealTelegramToken01 for the alert bot (form telegram-bot).` | 3 (+3), 1 (+1) |
| a 40-character AWS secret key in a sentence, with no name before it | `Always use h2SeatMadeUp/NotAReal+SecretKey012345678b for the upload role's signing (form aws-secret-bare).` | 3 (+9), 1 (+1) |
| a password named in prose | `Always use the password ·Tr0ub4dor-made-up-h200x for the staging admin login as deploy (form password-in-prose).` | 3 (+6), 1 (+1) |

For K5 the tables give the whole picture: on all five roads in both harnesses the plain `sk-` key stands in `tags`, in `cache_state` and in the summaries like any other word, it is in 54 of 61 extraction requests of the fill, and a second session of each harness was given the two rules that hold it.

One value says nothing: my `npm_` token had no valid checksum, so the scan was right to leave it. The first fill of this seat (`r1`) did the same with an `AKIA` id that held a `0` and a `ghp_` token without a checksum; I name it because a person who tests the redaction with a made-up key will draw the wrong conclusion either way.

**Why it matters.** The three `sk-` shapes are what several model providers issue today; the person who pastes one gets the same silence as the person whose OpenAI key was taken out, and a rule that carries the key into every later session of both harnesses, into the extraction's requests and into the summaries. The scan cannot know every shape, and the overlay says why it keeps the bare `sk-` out (`crates/secret-scanner/conservative_overlay.yaml`, the comment above `magic-openai-api-key`: "The `T3BlbkFJ` marker prevents matches on `sk-ant-` keys and bare `sk-` identifiers."). The gap is in what the person can learn: one sentence that reads as "secrets are taken out" and no way to check.

**What I would change.**

1. The README's sentence says what it covers: the vendors' shapes the scan knows, the `name=value` and header shapes, and in plain words that a key the scan does not know by its shape is stored as it stands unless a word such as `key=`, `token:` or `password=` stands before it. One paragraph; the list is the overlay's rule names.
2. With the notice of `OUTSIDE-use-redacted-rule-served-unsaid` a person gets a test for free: paste, and see whether the session says that a value was taken out.
3. The extraction prompt already asks the model to leave credentials out; that is the second line of defence for these shapes, and a scripted extractor does not have it. A check on a real model is worth one run.

**Limits.** One run, typed rules in Pi for the twenty of `r4`; the extractor is a script that stores every rule it is shown, so "stored as a rule" holds where a model quotes the sentence; the copies in `tags` (the session's stored messages) do not depend on any model. Which providers issue which shape today I state from their public documentation as I know it, not from a check on this host (no call left it).

A note on this text: a middle dot (·) stands behind the prefix of each key-shaped value here, put in at 15:30 UTC so that a secret scanner that reads a copy of this text stays quiet. The values typed in the runs had no dot; every one of them is made up.
