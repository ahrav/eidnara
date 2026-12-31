You are a careful reader. Your task is research alone: read some published documents and answer eight questions from them. Write no code and change no file but the one answer file named below.

## Who you are in this task

You are a developer outside this project. You are writing your own provider of the "portable contract" of a product called Eidnara, and your provider is to serve the source `host_references` (a host hands in references to records of its own, and the provider keeps the reference and not the record's content). You have three published texts and the published case files, and nothing else. You answer each question from what these texts say. Where they do not say, you answer that they do not say, and you list what you searched for.

## What you may read (and nothing else)

All of it stands under the directory `/data/tsw/tmp/h444.qlH3MM/texts`:

- `README.md` (long; search it with `grep -n` for `Provider`, `host_references`, `scan bound`, `delete-memory`, `Deleting one project`, and read around the hits);
- `docs/portable-contract.md` (2,231 lines; the contract; the sections `How a request is checked`, `Bind`, `End`, `Find` with `Records the host owns` and `What Find promises`, `Write` with `References` and `When memory is off, and the deadline`, `Keys and revisions`, `The caller's action for each word`, `Read-only`, `Deployment` matter most; search it with `grep -n` for `host_references`, `reference`, `retire`, `turned off`, `delete`, `scan`, and read every hit in its paragraph);
- `crates/portable-conformance/src/lib.rs` and `crates/portable-conformance/src/provider.rs`: only their documentation comments (lines that begin `//!` or `///`), which are the crate's published page;
- the case files `crates/portable-conformance/fixtures-version-2/*.json` (83 files; the ten `reference-*.json` are the ones of this source).

Read no other file of this machine, no other directory, no web page, and no source code beyond the documentation comments named above. Do not look for the project's repository elsewhere on the machine.

## Rules of this machine

- Search with `grep`, `rg`, `find` and file reads. Start no Python interpreter and write no Python.
- Send no request to any web site.
- If you need a scratch file, make a directory with `mktemp -d` under `$TMPDIR` and work inside it by its full path; never list `$TMPDIR` itself.
- Write a long file in parts: a first write of at most 100 lines, then each further part of at most 100 lines appended in a call of its own.

## The eight questions

Answer each from the texts, as the developer of the provider.

1. The ten case files `reference-*.json` all pass on your provider. Do the texts tell you whether these cases have checked what your store keeps of a reference (for example that it drops the revision and the fields behind a `retire`, or keeps no earlier hand-in)? Quote the sentence that says what the cases check of this, or say that none does.
2. May your store keep, beside a reference that stands, things of its own: the time of the hand-in, a sequence number among the store's writes, the host session, the `write_id`? Quote what decides it.
3. Under a scan bound, which references must a Find read first: the latest hand-in first, the least key first, or the provider's choice? Does the page of the crate say anything of the order that the bounded cases require, and does the bounded case of this source (`reference-under-a-scan-bound.json`) require an order?
4. An operator deletes the memory of one workspace (the command `eidnara-host workspace delete-memory`; in the suite, the setup statement `delete`). What happens to the references that were handed in for that workspace: are they taken out or do they stay? Quote the sentence.
5. A binding is made while memory is turned off. The host sends a `retire` of `host_references` for a record that it has deleted. What does your provider answer, and what is the host to do next? Quote the sentences.
6. On that same binding, made while memory is off, the host sends a Find of `host_references` with a query that holds a term. Are the references searched, and what does the source's report say? Quote the sentence.
7. A host sends a `refer` whose line carries one member more than the contract lists, say `"text": "..."`, beside the form or inside it. What does your provider answer? Does any of the 83 published case files send a `write` with such a member, so that a provider which takes the line would fail a case? Say how you checked.
8. A reference lies past the provider's scan bound, so no Find returns it. Which request, if any, lets the host reach it or learn that it lies there? Quote the sentences.

## The form of your answer

For each question: a one-line answer; then the sentence or sentences that decide it, quoted word for word with the file and the line number; or the words "no sentence found", with the search words you used and the sections you read. Then one line: "sure", "fairly sure" or "unsure". Do not guess what the authors meant; say what the text gives.

Write your whole answer with the file tool to the file `/data/tsw/tmp/h444.qlH3MM/readers/READER.md` (the name is given again at the end of this brief with your own number), and give the same text as your final message. Keep it under 1,200 words.
