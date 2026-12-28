OUTSIDE use: there is no way to get a project's rules out; the one a person finds is the list, five rows a command, copied by hand

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h208 (use, ergonomics), build of the default branch at `61d414d03`, packed by the README's Install steps, Pi 1.10.0, x86_64. Ada's memory of the shared project behind 40 typed turns: 30 rules in the block and 3 rejected approaches. She wants to hand a colleague the rules: all of them, or five she picks. Every way but the whole copy of her store begins with getting the rules out as text.

**What I saw, by surface.**

- `/eidnara-memory-mark list`: "33 memories of <path>, page 1 of 7.", five rows a page. Seven typed commands (`list`, `list 2` ... `list 7`; 21 seconds at a script's speed), then 33 texts marked and copied out of the terminal by hand, each behind the words "block: User stated: " and some wrapped over two lines (`runs/04-ada-list-all-7-pages.txt`). No option gives more rows a page, and none writes to a file. In OpenCode 1.19.6 the same command opens a dialog with three rows a page ("11 memories ..., page 1 of 4" on Cyd's machine, `runs/19-*`), so 33 memories are 11 commands there. The README says of Pi: "the Pi terminal shows the rows but stores only a notice in their place", so Pi's `/export` of the session does not hold them either.
- The list's row for a rejected approach is its strategy alone: "not in block (written with the memory tool; a search finds it): Rejected approach: Cache the ledger totals in Redis." The reason ("It double-counted refunds.") and the trigger stand in no row; a search shows them ("⚠ Previously rejected: Cache the ledger totals in Redis.. Reason: It double-counted refunds.. Verify before proceeding: ..."). So a list copied out by hand hands over what was rejected without why.
- The list shows the newest wording of a corrected rule and, once a rule is marked stale, shows it as "not in block: User stated: ..." with no word that it is stale (see `OUTSIDE-use-retired-rule-stays-on-the-second-machine`), so a hand copy made later takes the retired rule along unless the person reads the label.
- Asking the agent: the block is in the agent's request (30 lines), so an agent can be asked to write them into a file; that is a model's work and my model is a script, so I did not count it. The agent's own search does not reach all: "Search your memory for: every" answered "Found 10 results for "every"" where 21 of the 30 rules hold that word (`runs/13-ada-search-every.txt`).
- The gateway's tool mode (README, "The gateway's tool mode"): Find takes "A few distinctive words that the record's text would hold" and returns at most 32 pointers, a Read each for the text; "A query with no word finds nothing." There is no listing.
- `eidnara` (the CLI): `setup`, `doctor`, `daemon`, `review`. No command prints or writes a project's memory.

The documents name no export, and the README says so for one case (line 99, "No command copies the statements of another one").

**Counts.** Commands to see 33 memories: 7. Commands that write them to a file: 0. Rows of a rejected approach that hold its reason: 0 of 3. Results of the agent's search for a word that 21 rules hold: 10.

**Where it stands.** `packages/opencode-plugin/src/shared/memory-list.ts` (the page of five; the row text). `packages/cli/README.md`, "Commands".

**What I would change.** One read that gives a project's present rules whole, as text a person can send or commit: `/eidnara-memory-mark list --all` writing a Markdown file, or `eidnara memory export --directory <dir>`. Its rows: the rule's words without the label, the rejected approaches with reason and trigger, stale and replaced rules left out unless asked for, the day each was stated. It is also the first half of any hand-over between two people that the product could later take in as such.

Evidence on this host: `~/research/outside/runs/04-ada-list-all-7-pages.txt`, `runs/13-ada-search-every.txt`, `shots/typed.log` (18:22 to 18:23 UTC).
