OUTSIDE use: eight of ten per-memory review requests went to a model that stands in none of my files

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h198 (use, usability), build of the tip `3bf3cb084d`, Pi 1.10.0 and OpenCode 1.19.6, scripted model behind my proxy (`~/research/outside/proxy/model-requests.jsonl`, each request with the model id of its Bedrock path).

**The run.** The user's file named two models: `history_summarizer.model` `amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0` (chosen in `eidnara setup`) and, from 14:42:21 UTC, `memory_reviewer.model` `amazon-bedrock/us.anthropic.claude-sonnet-5-5` with `"review": "memory"`. The requests of the per-memory review, by model, from 14:42 to 14:50:

    8  review, stage 1   us.anthropic.claude-haiku-5-5        (5 through Pi, 3 through OpenCode)
    2  review, stage 2   us.anthropic.claude-sonnet-5-5

`us.anthropic.claude-haiku-5-5` stands in no file of the person's. It is the name the daemon makes from the review model (`config::default_stage1_model`: the word behind `claude-` exchanged for `haiku`), and each of those eight requests carried a stored memory with its later messages. The daemon's log has it, eight lines of the form

    daemon: memory_reviewer stage 1 job=d620bd2bd3b563f8 decider=chat_model model=amazon-bedrock/us.anthropic.claude-haiku-5-5 ...

and no other surface: lines of `eidnara review status` that name a model 0, of `eidnara doctor --harness pi` 0, of either `/eidnara-status` 0.

**Sentences.** The operations document does say it, inside the paragraph on stage 1: "Absent, `config::default_stage1_model` derives it from the review model's reference ... A derived reference is a guess at the host's catalog." The README's sentence on who is sent what lists "the summarizer chain, and the models of the memory reviewer and of the statement reading" and has no word of a derived one. A person who checked that their account may use the model they named has not checked the one the product guessed; where the guess is no model of the account, the document's rule moves stage 1 to the review model after a failed request (not run here: the scripted peer answers every id).

Under the default `review: session` the same person, having named no review model at all, had every session review sent to the summarizer's model (13 of 13 requests), which the document also states and no surface shows; that is in `OUTSIDE-use-review-switch-says-nothing.md`.

**Where it stands.** `crates/daemon/src/config.rs` (`default_stage1_model`), `crates/daemon/src/memory_reviewer/stage_one.rs`.

**What I would change.** Print the three models the review will use (review, stage 1 with "derived" beside a guessed one, classifier) in `eidnara review status` and once in the plugin's log when the switch is read; and name the derived model in the README's sentence on which providers and models are sent text.
