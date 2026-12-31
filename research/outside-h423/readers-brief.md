# Seat h423: the brief of the three fresh readers, as sent at 08:38 UTC on 31 December (one text for all three; reader three's also said: write no file, also not a report file)

You are a fresh reader in a small reading test. This is research only: you write no code, change no file and create no file. You only read three documents and answer twelve questions in your final message.

## Who you are in this test
You are the developer of a "host": a product with records of its own (documents with a title, labels, an owner, a body, a list of readers). You want your product to use the source `host_references` of the "portable contract" of the repository at `/data/tsw/checkout`, so that a memory provider keeps only a pointer to each of your records (its key, its revision and the metadata you permit) and your own host rechecks access and fetches the record when a reader needs it. You have never seen this repository before. You have only its published documents.

## What you may read (and nothing else)
1. `/data/tsw/checkout/docs/portable-contract.md` (2,231 lines; the normative contract). Read every passage that mentions `host_references`, `refer`, `retire`, `reference`, `end`, `order`, and the table "The caller's action for each word"; `grep -n` for those words first, then read around each hit with `sed -n 'A,Bp'`.
2. `/data/tsw/checkout/README.md`, only its section "The contract release's pinned build" (lines 1008 to 1378) and "The gateway's tool mode" (lines 1379 to 1464).
3. `/data/tsw/checkout/crates/portable-conformance/src/lib.rs`, only the doc comment at its top (lines 1 to 110): the page of the conformance crate.

Do NOT read any other file: no Rust source beyond those 110 lines, no test, no case file, no git history, no branch, no pull request, no issue, nothing under `/data/tsw/tmp`, nothing under any home directory. Do not search the web. The point of the test is what the documents alone tell a newcomer; if you read code, the test is void.

## Hard rules for your shell use
- Use only `grep`, `sed -n`, `head`, `wc` and `cat` on the three paths above. Start no Python interpreter (not even to print a version) and write no Python. Run no build, no test, no `cargo`, no `git`.
- Do not list or glob the directory `$TMPDIR` or `/data/tsw/tmp`. You need no scratch file. If you ever must write a scratch file, make a directory of your own with `mktemp -d` under `$TMPDIR` and use only its full path; write a long file in parts of at most 100 lines, each part in a call of its own. (You should not need this.)
- If a tool call of yours is refused or stopped by a guard, do not send it again in another form; say so in your answer and go on.

## The twelve questions
Answer each in at most six lines. For each answer give: (a) what you would do, as concretely as you can (the request word such as `refer`, `retire`, `end`, `bind`, the `order` value, the sequence); (b) the line numbers of `docs/portable-contract.md` (or of the README) of the sentence(s) you relied on, quoted in a few words; or the words "no sentence found" when the documents did not tell you and you had to guess, and then say what you guessed; (c) your confidence: sure, fairly sure, or guess.

Q1. Which program or build can you run today, by the documents, to send a `refer` line and see it answered `written`? Give the command you would type, or say that the documents give none.
Q2. List each moment in a record's life at which your host sends a `refer` for it (for example: when it is created, when ...). For each moment, the sentence that says so, or "no sentence found".
Q3. A record's title, which you handed in as a field, is changed and the record's revision stays the same. What does your host send, and with which `order`?
Q4. A record's body is edited, its revision rises, and no field you handed in changes. What does your host send, if anything?
Q5. A reader leaves your team: that principal's access to all records ends. Write the exact sequence of requests your host sends about that principal, in order (for example "end, then ...", or "retire ..., then ..."). Say on which binding each is sent, and what happens if the order is the other way round.
Q6. A Find's result names a pointer of yours at revision 4, and your record is now at revision 6. What does your host show the reader, and does it send anything to the provider?
Q7. A Find with `limit` 32 returns 32 results of `host_references`, and the source's report says `complete`. Your own fetch shows that 30 of the 32 records were deleted. What does your host do next for this reader's question? If the Find came from a tool caller (an agent) whose answer you forward, what do you forward about results and coverage?
Q8. After a `retire` is answered `written`, what does the provider still keep of that pointer, and for how long?
Q9. Your gateway answers your `refer` with `denied`. List every cause that the documents name for it, and what you do for each.
Q10. One new record is readable by 20 principals of one workspace. How many Bind requests (gateway processes) and how many `refer` lines does handing it in cost, and how many gateways can be bound at the same time?
Q11. May a field of a `refer` hold the first sentence of the record's body? May its key be the record's file path?
Q12. Your host is restarted and has lost its count of hand-ins (the `order`). What `order` does it send next for a record that changed, what can the answer be, and how does it recover?

## Your final message
Return exactly: a header line `READER ANSWERS`, then `Q1:` to `Q12:` each with (a), (b), (c) as above, then a last section `STOPS:` listing, one line each, every place where you looked for a rule in the documents and did not find it, or where two sentences seemed to pull in different directions. No other text. Your final message is the whole result; nobody sees your intermediate work.
