OUTSIDE use: `history_summarizer.disable` in the user's file stops a contract host's capture with "accepted" and "idle", and the contract does not name it

Seat outside-h501 (use, usability), for O1.6. Build: default branch at afc17cd30a, built by the README's Install block on x86_64 Linux (locked inputs from the release eidnara-2026.12.29, 8 of 8 sums equal). Client: my own step driver (Perl) at the gateway's pipes.

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

What I did. The daemon's user file (`$XDG_CONFIG_HOME/eidnara/eidnara.jsonc`) held `{ "history_summarizer": { "disable": true } }` and nothing else; I waited 3 s, then sent on one gateway:

    >> {"bind":{"request_id":"b-1","versions":[2],"workspace":"sum-ws","principal":"ada","host_session":"chat-1","sources":["memory"],"operations":["find","read","capture","infer"]}}
    << {"request_id":"b-1","version":2,"handle":"<handle>","capabilities":[{"source":"memory","operations":["find","read","capture","write"],"retention":"durable"},{"source":"host_records","operations":["find"],"candidates":true,"retention":"transient"}],"scope":{"workspace":"sum-ws","principal":"ada"}}
    >> {"capture":{"request_id":"c-1","handle":"<handle>","deadline_ms":5000,"offer":{"parts":[{"id":"p-1","by":"user","text":"The harbor office closes at 1745 every weekday."}]}}}
    << {"request_id":"c-1","outcome":"accepted"}
    >> {"capture":{"request_id":"c-2","handle":"<handle>","deadline_ms":5000,"work":{}}}
    << {"request_id":"c-2","outcome":"idle"}
    (2 s)
    >> {"capture":{"request_id":"c-2b","handle":"<handle>","deadline_ms":5000,"work":{}}}
    << {"request_id":"c-2b","outcome":"idle"}

Then I wrote `{ }` into the file, waited 3 s, and a new gateway of the same workspace, principal and host session asked for work: it was leased the waiting part at once (`"outcome":"work"`, the prompt held `"text":"The harbor office closes at 1745 every weekday."`), my output was `taken`, and a Find for `harbor` answered 1 result. The first time I met this I had added the setting beside `"memory":{"auto_capture":true}` as what I took for an unrelated edit of the file, and read the `idle` as a lost part. Runs: `sum1`, `sum2`, `on1`, `on2`.

Why it misleads a host's developer. The model that does this work is the host's own: Bind listed `infer`, the contract says "the provider does that work on no model of its own", and the README's row for `history_summarizer.model` ends "a host on the portable contract takes memory with a model of its own". The setting's own row reads "`true` turns the summarizer off, whatever models are named: no history is folded and no memory is taken from new messages, which wait in the store", which a reader takes for the product's summarizer. `docs/portable-contract.md` names the user's file for capture three times (on and off, the date of a part, "the user's file can ask for further readings") and this setting not once (`grep -n -i summarizer docs/portable-contract.md`: 0 lines). The host sees `accepted` and then `idle` for as long as the setting stands, and the action table's row for `idle` says "No work now; ask again after the next `offer`, or later." Neither the gateway's log (`"outcome":"idle"`) nor the daemon's log (no line) gives a cause. The other switch, `memory.auto_capture`, answers `denied`; this one answers as a provider that is only busy.

A second effect, which a host cannot keep the contract's rule against: the contract says "A host hands in no part it knows was said while capture was turned off". Under this switch the offers are accepted and the parts wait, and they were read into memory once the setting was gone (the run above). A host cannot know that the user had the summarizer turned off, so what was said meanwhile is handed in and later stored.

It is deliberate in the code: `crates/daemon/src/contract_host_capture_tests.rs`, `a_summarizer_that_the_user_turned_off_leaves_a_host_no_extraction` ("The checkpoint is taken and its text waits, with no attempt counted").

What I would change: one sentence in the item "A `capture` of `memory`" of "What the default branch's build serves": that `history_summarizer.disable` in the user's file leaves a host no work, that offers are still `accepted` and their parts wait, and that they are read once the setting is gone; and a word for it in the README's row of that setting, beside the sentence on a host's own model in the row above it. Whether text said under that switch should be read later at all is the lead's to rule; the product's own harnesses behave the same by the README.

Limits. One build, one host, the setting in the user's file alone; a hand-made output stood in for a model. Record: `~/research/outside/runs/sum1.log`, `sum2.log`, `on1.log`, `on2.log`.
