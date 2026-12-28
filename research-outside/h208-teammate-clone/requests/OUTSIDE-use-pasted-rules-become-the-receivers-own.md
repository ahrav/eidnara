OUTSIDE use: rules pasted from a colleague are stored as the receiver's own statements, or kept from the block with no reason given, and can replace the receiver's own rule without a word

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h208 (use, ergonomics), build of the default branch at `61d414d03`, packed by the README's Install steps, Pi 1.10.0, x86_64; three people with a home and a data root each, one repository all cloned. The model is my script: for capture it quotes each sentence of my rule list that a user message holds, with `"speaker":"user"`, as an extractor would that cannot know whose words a pasted line is. What is stored and served is then the product's own doing.

A list in a message is what a person tries first: Ada copies her rules out of her terminal (see `OUTSIDE-use-no-way-to-get-a-projects-rules-out`), sends them, and Ben pastes them into his session.

**Run 1, five chosen rules as a list (Ben, 18:30 UTC).** Pasted as one message: a line "Ada sent me five rules of this project:" and five lines "- <rule>". The session showed the message and the answer and no notice. `/eidnara-memory-mark list` then showed five new rows of this form (`runs/07-ben-pasted-five-as-list-list.txt`):

```
- mem_869b3ad4456fd2f11b68ec1c11999960
  not in block: User stated: Print every timestamp in UTC.
```

Each is labelled as Ben's statement ("User stated:") though the message says they are Ada's. Each is "not in block", and the list gives no reason and no cure for these rows: its closing lines explain "block" and, for a row "written with the memory tool", how to get the rule into the block; for a plain "not in block" row there is no line. The README knows the cause (line 30: a rule in a list or after a line ending in a colon "reaches `eidnara_search` at most"); the terminal does not say it.

**Run 2, all thirty as plain lines (Ben, 18:31 UTC).** Pasted as one message, 30 lines, one sentence a line. 30 new rows "block: User stated: ..." (`runs/08-ben-pasted-thirty-lines-list.txt`: 37 memories, 32 "block", 5 "not in block"). His next session's request held 32 rules, all "User stated:" (`runs/09-ben-block-after-paste.txt`). The five of run 1 now stand twice in his list, once "block" and once "not in block". Ben's own earlier rule `User stated: Write each commit message in the past tense.` and Ada's `User stated: Write each commit message in the imperative mood.` both stand in the block, alike in form; nothing marks that they disagree.

**Run 3, a pasted rule that disagrees with the receiver's own (Cyd, 18:39 UTC).** Cyd had stated "Deploy the service only from the branch named release." and the list showed it ("block: User stated: ..."). He pasted five of Ada's rules as plain lines, the first "Deploy the service only from the branch named main.", and here my script answered as an extractor that reads the line as Cyd correcting himself (`"replaces"` naming his rule; the README, line 548, says a model can do so: pasted prose "is then delivered as yours and can replace a rule of yours"). The session showed "Understood." and no notice. Then:

```
/eidnara-memory-mark list release
  No memory of .../home/cyd/work/harborlight has "release". A rejected memory is not listed, and one that a correction
  replaced can be missing as well.
/eidnara-memory-mark list mem_05c7e9b2402250014ce3ef0c19e402f9
  mem_05c7e9b2402250014ce3ef0c19e402f9 is an earlier version of mem_2da75d07e6b8b124ebe93d15959a93a4; this answer is for the newest.
  - mem_2da75d07e6b8b124ebe93d15959a93a4
    block: User stated: Deploy the service only from the branch named main.
```

Cyd's own rule is in no list; only its old id, which he had no cause to keep, leads to the fact that Ada's rule took its place, and no surface shows his wording again.

**Run 4, five rules inside a code fence (Cyd, 19:01 UTC).** This is the form the README gives for other people's words (line 548: "Paste other people's prose inside a code fence"). One message: a sentence, an empty line, a fence with five rules, one a line. `/eidnara-memory-mark list` then showed five new rows of this form (`runs/17-cyd-pasted-five-in-a-fence-list.txt`):

```
- mem_...
  not in block: Relayed text: Tag every release with its build number.
```

Here the label is right ("Relayed text:", not "User stated:"), though my script had answered `"speaker":"user"` for these lines as for the others, and the rows are again "not in block" with no line that says why. So of the three forms a paste can take, the one that is served labels a colleague's rules as the receiver's own, and the two that are not served differ in a label that the list does not explain. No form is both marked as someone else's words and given to the agent.

**Counts.** Run 1: 5 of 5 stored as the receiver's statements, 0 of 5 in the block, 0 notices, 0 lines of the list that say why. Run 2: 30 of 30 stored as the receiver's statements and served; 5 rules stored twice; 1 pair that disagrees served with nothing to tell them apart. Run 3: 1 rule of the receiver's replaced, 0 notices. Run 4: 5 of 5 stored as "Relayed text:", 0 of 5 in the block.

**Where it stands.** The rule behind runs 1, 2 and 4 is a recorded decision, D61 of `docs/DECISIONS.md` ("Each plain paragraph of a user's message is judged by itself": a plain paragraph is the user's statement; a list item and what a fence holds "change and contest nothing"; words the user did not write are stored as `Relayed text:`). The runs follow it. The finding is what that rule leaves a person who wants to take a colleague's rules in, and that the terminal says none of it. The reading of a message's parts and the label: `crates/daemon/src/memory_capture.rs` (`CAPTURE_SYSTEM_PROMPT` near line 733; the `User stated: ` label near line 5946). The list's row labels: `packages/opencode-plugin/src/shared/memory-list.ts` lines 160 to 170 and its closing lines near 358.

**What I would change.** (1) Give a plain "not in block" row a reason in the list, as the tool-written rows have one ("stated in a list; state it as a plain sentence to have it in the block"). (2) When a capture replaces a stored rule of the user's, say so once in the session, with both wordings and the command that takes it back; today a correction and an overwrite by pasted text look the same, which is nothing. (3) Name in the README, beside "Paste other people's prose inside a code fence", what to do when the point is to take a colleague's rules in: there is no form for it today, and each form a person tries ends in one of the four outcomes above. A form that is served and still says "Relayed text:" (or names the colleague) would be the honest one.

Limits: one run each; the extractor is a script, so run 3 shows what the product does when a model answers so, not how often a model does.

Evidence on this host: `~/research/outside/runs/07-*`, `08-*`, `09-*`, `12-*`, `17-*`; `~/research/outside/proxy-ben/model-requests.jsonl`, `proxy-cyd/model-requests.jsonl`.
