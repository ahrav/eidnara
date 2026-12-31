# Seat h423: the brief of the three hurried readers (09:41 UTC), one text for all three

You are a reader in a small navigation test of one document. This is research only: you write no code, change no file and create no file. Your final message is the only output.

## Who you are
You are the developer of a "host": a product with records of its own (documents with a title, a body, readers). You have decided to use the source `host_references` of a "portable contract": a memory provider is to keep only a pointer (a "reference") to each of your records, and you will hand such pointers in with a request called `write` in its form `refer`. You are in a hurry. You have never seen the document before.

## The document
`/data/tsw/checkout/docs/portable-contract.md` (2,231 lines).

## The rules of the test (they are the point of the test; keep them exactly)
1. First, print the document's headings and nothing else: `grep -n -E '^#{1,4} ' /data/tsw/checkout/docs/portable-contract.md`. That is the only `grep` you may run.
2. Then choose what to read BY THE HEADINGS ALONE, as a person in a hurry would who wants to know: "What must my host do, and when, for a pointer that it hands in with `refer`?" You have a budget of 230 lines of the document in all. Read them only with `sed -n 'A,Bp' /data/tsw/checkout/docs/portable-contract.md`, in at most six ranges. Before each `sed`, decide from the headings (and from what you have read so far, including any link or section name that a passage you read points to) which range to read next.
3. Do not search the body for words (no `grep` for `refer`, `reference`, `host_references` or anything else), do not read any other file, do not read more than 230 lines in all, and do not use any other command. Start no Python interpreter and write no Python. Do not list or glob `$TMPDIR` or `/data/tsw/tmp`; you need no scratch file (if you ever needed one: `mktemp -d` under `$TMPDIR`, its full path only, and long files in parts of at most 100 lines).
4. If a tool call is refused or stopped by a guard, do not send it again in another form; say so and go on.

## Your final message
Return exactly these parts, in this order, and no other text:
- `RANGES READ:` each range in the order you read it, with the heading it stands under and one line on why you chose it from the headings.
- `DUTIES FOUND:` a numbered list of every thing that the lines you read tell a HOST to do for a reference (what, when), each with the line number of its sentence. List only what a sentence you read says; do not infer.
- `NOT FOUND:` for each of these five, say "found at line N" or "not in what I read": (a) that the host shows a reader no result before its own fetch of the record; (b) that the host retires the reference when the record is deleted or a reader's access ends; (c) that a reference is found only under the principal it was handed in for; (d) what the provider keeps of a reference and behind a `retire`; (e) what `order` is.
- `WHERE NEXT:` the headings you would read next if you had more lines, in order, one line each on why.
