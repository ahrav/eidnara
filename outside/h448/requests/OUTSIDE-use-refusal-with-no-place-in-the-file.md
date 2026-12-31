OUTSIDE use: one refusal of the loader names the file and no place in it, in a file of up to 405 members

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h448 (use, ergonomics; O4.4), host x86_64, default branch at `0c8b9e4804`. Part 2 of my bet (table `OUTSIDE-use-table-mistakes`): 67 ordinary mistakes of a case's author, one a file, loaded by `load_cases`.

**What I saw.** Of the 58 mistakes that the loader refused, 52 refusals carry a place: a line and a column (24), a step (17), or the name of the entry where the entry itself is the fault (11: a wrong extension, a subdirectory, a link, an editor's file, a second file of one case name, a file that cannot be read). Three speak of the case as a whole, which is where their fault is (16 `the case has no name`; 17 and 18 `the case names a capability and expects no Bind to be accepted`). Three name the file and nothing in it, all with one sentence:

```
14  "capability": null
57  "includes": ["valve"], "excludes": []          (an empty list written out, in one Find)
58  "capability": ["memory", "read"]               (the two words as a list)
    REFUSED <dir>/shared-case-2-corrected-twice.json: the file writes a value by position, as an explicit default or null, or a word as an object
```

The sentence lists four causes and no member. In my file of 20 lines that is a short search. In the tree's files it is not: I wrote the same empty list into the last Find that states a count of `fixtures-version-2/deleted-beside-a-workspace.json` (54 lines, 49 steps, 405 members by `jq '[.. | objects | keys[]] | length'`) and got the same sentence:

```
$ jq '.steps[44].find.expect.excludes = []' crates/portable-conformance/fixtures-version-2/deleted-beside-a-workspace.json > noplace/deleted-beside-a-workspace.json
$ h448-author noplace write
REFUSED	noplace/deleted-beside-a-workspace.json: the file writes a value by position, as an explicit default or null, or a word as an object
```

An empty list is what a person leaves behind who takes the last name out of `excludes` or `includes`, and what `jq` and an editor's formatter keep. The file is valid JSON, every member is one the grammar knows, and the sentence gives the author 405 members to look through.

**Where it stands.** `crates/portable-conformance/src/case.rs`, `load_case`, lines 945 to 951: the loader decodes the text twice, once as a plain JSON value and once as a `Case`, encodes the `Case` again and refuses the file where the two values differ. It holds both values at that point and says nothing of where they part.

**What I would change.** At that return, walk the two values together and name the first place where they part, as a path of the file: `the file writes a value by position, as an explicit default or null, or a word as an object, at steps[44].find.expect.excludes`. About twenty lines in `case.rs` and no change of what is refused. I make this a prototype on my branch and take the three rows again on it (`OUTSIDE-use-prototype`).

**Limits.** Three rows of 67, each run once; one large file. The count of 405 is of object members; list items add to it.

**Added 17:00 UTC, behind the lead's answer of 15:49: two more of the class, from the second table and a later row.** (1) `OUTSIDE-use-table-mistakes-2`, row e08: an `end` that names another alias than the `reach` mapped is taken, and the case is refused with `a Find of an alias that a `reach` mapped joins no other Find`, with no step, in a file of 25 steps; its neighbour in `Declared::bounds` does name "the Finds at steps …". (2) A request that does not decode: `step 3: the call's request is malformed, so it is refused` names the step and neither the member nor the rule, for a deadline of 0 (row 29) and for a limit of 100 where the contract allows 32 (`records/setup-words/loader.txt`). The contract crate already names both for a provider's log (`request_fault`: `{"what":"out_of_range","member":"limit"}`). The prototype adds the steps to the first and the fault to the second.
