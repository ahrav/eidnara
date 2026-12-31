OUTSIDE use: a preference that a named person states about herself reaches none of her other projects, and no surface says so

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h438 (use, usability; statement O2.5), host x86_64, build of the default branch's tip `92e7843059`, Pi 1.10.0 with a scripted model and the direct host fixture. One data root, three repositories `a`, `b`, `c`; `mirel` sets `"principal": "mirel"` in her user file and works in all three; `tovik` (a second name) and a session with no name work in `b`.

**What I did.** mirel typed eight sentences about herself in `a`, each a message of its own with a mark (`Always answer me in short sentences zq01.`, `Address me as Doctor Varn in every answer zq02.`, ... `Explain every shell command to me before you run it zq08.`), and waited until capture had read each. Then she opened a new session in `a`, in `b` and in `c` and looked: `/eidnara-memory-mark list --all`, the `<project-memory>` block of the session's first request, and one `eidnara_search` for each mark.

**What I saw** (three runs, the same counts each time; the record of the third is `outside-h438/walk-pi-run3.md` on the seat's branch, sections 3a to 3c):

| reader | block's rules | list --all | search hits |
|---|---|---|---|
| mirel in a | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 | all eight, each `block, yours:` | all eight |
| mirel in b | zr02 (the project's own rule) | zr02 | zr02 |
| mirel in c | none | none | none |

So 0 of 48 cells (8 sentences by block, list and search, in `b` and in `c`) hold a sentence that she stated about herself in `a`. Word for word, in `c`:

```
/data/tsw/tmp/h438-wiOc4R/h438w-lnXLJt/c has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
This session reads as "mirel".
```

and her agent's search there: `No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-lnXLJt/c.` The schema of `eidnara_search` that her model is given takes `query, limit, sources` and no project. A `get` in `b` of the id that the list of `a` shows answers `{"action":"get","knownAsOf":121,"memories":[],"missingObjectIds":["mem_2955d7498c4685e561dc589dbdd0271d"]}`, as for an id never written. `eidnara projects` prints a count for each project and no name: `.../a  directory: here  memories stored: 8  waiting: 1 (Pi)`.

**Where the path stops.** The README says it in one place and gives no next step: "A preference stated in one project, such as "no red or green in charts", reaches the block of that project's sessions only" (What it does, Scope and lifetime). The run agrees with that sentence. What the person is not told, on any surface that she meets in `b` or `c`: that the name she set holds eight statements elsewhere on the same data root. The empty list of `c` says "This session reads as "mirel"" and tells her how to store a rule; the list of `b` says "0 of them are kept under that name"; the status says `Name: mirel`. The words that the product uses for her shelf read wider than it is: the block's `(for this user alone)`, the tool's "Kept for mirel alone", the README's "kept for you alone" name the person and not the project.

**Against the statement.** O2.5 names personal beside project among the scopes that one retrieval searches at once. Here "personal" is a shelf inside one project: the scope of a named person's rows is built from the project and the name together (`principal_scope_spec` in `crates/daemon/src/kernel_routes/project.rs`, terms `(Dimension::Project, digest)` and `(Dimension::Entity, term)`), and no route reads a scope of the name alone. So this is one case in which the statement is not met: a personal preference that no retrieval of its person's second project searches. The other half held in every cell: nothing of hers reached `tovik` or the session with no name by this road (0 marks of zq01 to zq08 in their block, list and search, sections 5d to 5f, apart from the two that she handed over on purpose, see the finding on the means).

**What I would change**, smallest first:

1. One sentence in the README beside "reaches the block of that project's sessions only": where a rule about yourself that should hold in every project belongs (the harness's own rule file under the home, see the finding `OUTSIDE-use-own-rule-file-is-the-one-road-and-unnamed`), and that memory has no shelf for it.
2. The words "of this project" where a surface says whose a memory is: the list's line `"yours": kept under the name "mirel", for the sessions of this project that name it` already has them; the block's `(for this user alone)`, the tool's note "Kept for mirel alone" and the tool's description do not.
3. If the source's "personal" is to be a scope of its own: a third scope a route, of the name without the project, that the block, the list and the search read beside the two, with one road that writes it on purpose. The scope objects are already made a route (`scope_spec`, `principal_scope_spec`); h347's prototype (`eid-outside/eid-1/outside-h347-system`) merges the rows of two scopes in one matching walk.

The command: `cd packages/e2e-tests && TMPDIR=<short dir> H438_OUT=<file> bun scripts/outside-h438-walk.ts` on the branch `eid-outside/eid-1/outside-h438-usability`. Limits: a scripted model whose extractor quotes each marked sentence, the direct host fixture and its unranked search, the plugin loaded from the checkout's build, three runs.
