OUTSIDE use: the store records in whose name a note was written or changed, and Pi and OpenCode answer "No source is kept"

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h405 (use, usability; statement O2.5). Build: the default branch's tip `97144c3e11`, the direct host fixture in debug, `target/debug/eidnara-host` of the same commit for the tool mode, Pi 1.10.0 and OpenCode 1.19.6 with a scripted model, host x86_64.

**What the statement asks here.** "A memory records who made the statement." For a note of the project's the question is a person's own: mirel had her agent write a note for the project; some days on its text is another one. Who changed it?

**What I did.** mirel (`"principal": "mirel"`): `eidnara_memory {"action":"create", ..., "content":"The nightly build writes every log below the directory hx02.","forProject":true}`, and a revise of her own. tovik (`"principal": "tovik"`), in his session: `eidnara_memory {"action":"revise","objectId":<its id>,"content":"The nightly build writes every log below the directory hx02. Changed by the second person.","forProject":true}`, answered `"outcome":"applied"`. Then mirel, in a new session, asks every surface the README names.

**What I saw, word for word.**

- `/eidnara-memory-mark list`: `not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. Changed by the second person.` No word that the text is another than the one her agent wrote, or whose session changed it.
- `/eidnara-memory-mark show <id>`, in Pi and in OpenCode alike:

      No source is kept: the memory tool or a gateway wrote this memory.

      It cannot enter the block: written with the memory tool; a search finds it.
      This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.

  The session file and the export that the last line sends her to are tovik's, in his home.
- `eidnara_memory get`: `{"objectId":…,"category":"PROJECT_RULES","content":…,"labeled":true,"sensitivity":"normal","knownAsOf":…}`. `eidnara_search`: `[1] [memory] score=1.00 id=… category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; …)`.
- The gateway's tool mode on the same data root and project, launched with version 2 (`eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"<project>","existing_project":true}'`), `memory_find {"query":"hx02"}` then `memory_read`:

      result: {"key":"mem_cb6d2cd75455c551552194e470638754","label":"inferred","provenance":{"author":"tovik","scope":"workspace"},"revision":3,"source":"memory"}
      memory_read -> outcome=content ... provenance={"author":"tovik","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}

So the store holds the name under which the newest revision was written (`author":"tovik"`, revision 3), and for mirel's own notes `{"applies_to":"mirel","author":"mirel","scope":"principal"}`. The README's own launch line for the tool mode names `"versions":[1]`, under which the same Read answers `provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}` with no author.

Counts: of 5 surfaces that a person with Pi or OpenCode has for one memory (list, show, search, get, block), 0 say in whose name a note was written or changed; 1 further surface says it (the tool mode under version 2), and the README's launch line does not reach it. Of the 5 notes that a named session wrote or changed last and that a Read still serves (hx01, hx02, both copies of hx04 as mirel; hx05 as tovik), the tool mode under version 2 named the author of 5, and Pi and OpenCode of 0. A note that a session with no name wrote or changed last carries no author on any surface (hx06 in the run: written under tovik's name, then revised by a session that names nobody; revision 2 reads `provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}`), and the contract says so.

**The sentence that misleads.** "No source is kept: the memory tool or a gateway wrote this memory." For the question "who wrote this", a stored answer exists and the product reads it out elsewhere. The sentence is true of the message that a capture would cite; a person reads it as "nothing is known".

**Where it stands.** `packages/opencode-plugin/src/shared/memory-show.ts` (the `show` answer) and `memory-list.ts` (`listedRow`); the plugin's read row (`shared/kernel-client/wire.ts`, `ReadRow`) carries `scope_id` and no author, while `crates/portable-gateway` answers `author` and `applies_to` for the same rows under version 2.

**What I would change.** Serve the author of the newest revision on the plugin's read as the gateway's Read has it, and print it in `show`, and in the list where it is another name than the session's: "written under the name tovik". Until then, one sentence in `show` in the place of the last line: "Under whose name it was written is read with the tool mode under version 2." A row for the lead, since it needs a field on the daemon's `kernel.read` answer; I prototyped nothing here.

**The runs.** `cd packages/e2e-tests && H405_OUT=<file> bun scripts/outside-h405-walk.ts pi` (and `opencode`), sections F and I; records `outside-h405/walk-pi-run4.md` and `outside-h405/walk-opencode-run3.md` on the branch `eid-outside/eid-1/outside-h405-usability`.
