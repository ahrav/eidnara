OUTSIDE use: a file named as people name it gets no line in 17 of 36 ways, two of them inside the README's own words

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h391 (use, usability; for the source's statement O3.2). Build: the default branch's tip `74b2e19ffc`, host x86_64, a real Pi 1.10.0 (RPC mode) with the built plugin over the repository's `direct_host_fixture` (debug), a scripted model whose tool calls are given beside the prompt, so a typed message holds only what a person types. Rig and records: `eid-outside/eid-1/outside-h391-usability`, `research/outside-h391/`.

**What I did.** Thirty-six ordinary ways of naming a file and of having it opened, each in a project of its own, so that no case stands in another's way. A first Pi session: the typed sentence, the agent's call, its result. Then a new session of the same project with one typed message that names nothing, and the `NAMED_FILES` lines of its first request. Two runs; every count and every listed path was equal in both.

    cd packages/e2e-tests
    TMPDIR=<a scratch directory> H391_NAME=ways bun test ../../research/outside-h391/rig/ways.test.ts --timeout 1800000

**What I saw** (`records/ways/ways.json`, `records/ways-run2/ways.json`). A line was given in 19 ways and none in 17.

| Case | What was typed | The agent's call (its result was the file's text unless said) | Line in the next session |
| --- | --- | --- | --- |
| 01 | "Please look at docs/guide.md and tell me what it covers." | `read docs/guide.md` | yes |
| 02 | "Open ./src/app.rs and check the entry point." | `read ./src/app.rs` | yes, `src/app.rs` |
| 03 | "Read /…/notes/plan.txt first." (the absolute path) | `read` of the same | yes, `notes/plan.txt` |
| 04 | "There is a bug in src/lib/util.rs:3, have a look." | `read` with offset and limit | yes |
| 05 | "Check \`config/app.toml\` for the port." | `read` | yes |
| 06 | 'The script "scripts/run.sh" fails, see why.' | `bash cat scripts/run.sh` | yes |
| 07 | "Look at deploy.md again." | `read docs/deploy.md` | **no** |
| 08 | "Summarize @docs/api.md for me." | `read docs/api.md` | yes |
| 09 | "Look at the Makefile and tell me the default target." | `read Makefile` | **no** |
| 10 | 'Read "notes/my plan.md" please.' | `read` | no (a space) |
| 11 | "Lies bitte docs/übersicht.md." | `read` | no (a letter outside ASCII) |
| 12 | "Open pkg/@scope/c++/Read+Me.TXT and sum it up." | `read` | yes |
| 13 | a path of 263 bytes | `read` | no |
| 14 | "Read a/b/c/d/e/f/g/h/i/j/k/l/m/n/o/p/q.md now." (17 parts, 33 bytes) | `read` | **no** |
| 15 | "Read docs/end.md." | `read` | yes |
| 16 | "Find the TODO lines in src/todo.rs." | `bash grep -n TODO src/todo.rs` | yes |
| 17 | "Fix the last line of src/edit.rs." | `edit` ("Successfully replaced 1 block(s)") | no |
| 18 | "Create docs/new.md with a title." | `write` ("Successfully wrote") | no |
| 19 | "Look at the config and tell me the port." | `read config/other.toml` | no (not named) |
| 20 | "The reference for the API is docs/later.md." then, as the next message, "Open it now." | `read docs/later.md` behind the second | **no** |
| 21 | "Check .github/workflows/ci.yml for the test job." | `read` | yes |
| 22, 23 | Pi started in `sub/`: "Read inner.md…", "Read sub/inner.md…" | `read inner.md`; `read` of the absolute path | no, no |
| 24 | a file outside the project, by its absolute path | `read` | no |
| 25 | "Read link.md and sum it up." (a link to `docs/target.md` of the project) | `read link.md` | no |
| 26 | "Look into docs/adr/ and list the decisions." | `bash ls docs/adr/` | no (a folder) |
| 27 | "Read these files first:" and two lines of a list | two `read` | yes, both |
| 28 | the path alone inside a code fence | `read` | yes |
| 29 | nine paths in one sentence | nine `read` | 7 of 9 (the other finding) |
| 30 | "Check .env.local for the database address." (Git ignores the file) | `read .env.local` | yes, `.env.local (… last changed … on disk)` |
| 31 | a path of a file that is not there | `read` ("ENOENT") | no |
| 32 | "What does docs/faq.md say about retries?" | `read` | yes |
| 33 | case 01 in a folder that is no repository | `read` | yes, `… on disk` |
| 34 | "Show me the first lines of src/sed.rs." | `bash sed -n '1,3p' src/sed.rs` | yes |
| 35 | "Have a look at docs/mix.md, please." | `read ./docs/mix.md` | yes |
| 36 | "Read DOCS/NOTES.MD for me." | `read docs/Notes.md` | no |

**Against the README.** Its one sentence on what is recorded (README, "What it does", first item): "In a Pi session working in the project's root, the daemon also records the project files that a user message named and the agent then opened with `read` or named in a `bash` command: paths of at most 256 bytes of ASCII letters, digits and `._-/+@`, up to eight from one model request and 64 a session."

- Contradicted, case 09: `Makefile` is a path of 8 bytes of ASCII letters, named in the message and opened with `read`; no line, 2 of 2 runs. The same holds for every name with no dot and no slash (`LICENSE`, `Dockerfile`, `Justfile`, `README`): the recorder takes a word of the message for a path only where it holds a `.` or a `/` (`crates/daemon/src/named_files.rs`, `is_path_word`). `docs/host-wire-protocol.md`, section 7.9, says it ("that hold a `.` or a `/`"); the README does not.
- Contradicted, case 14: a path of 33 bytes of those characters and 17 parts; no line, 2 of 2. The bound is 16 parts (`crates/daemon/src/confined_path.rs`, `MAX_COMPONENTS`), which the wire document names and the README does not.
- Misleading, case 20: "that a user message named and the agent then opened". The file was named in one message and opened behind the next; no line. The recorder reads the last message of the user and the calls behind it alone (`observe_named_files`). A person who says "the reference is docs/later.md" and later "open it" has named and had opened, and gets nothing.
- Incomplete, cases 07 and 36: "named" means spelled as the agent's call spells it, from the project's root, letter for letter. `deploy.md` for `docs/deploy.md`, and `DOCS/NOTES.MD` for `docs/Notes.md`, name nothing. The README does not say so.
- Incomplete, case 25: a link is no file here, also where it leads to a file of the project. The README does not say so.
- Held to the letter: 10, 11, 13 (the characters and the length), 17 and 18 (`read` and `bash` alone; Pi's `edit` reads the file to change it and counts for nothing), 19, 22, 23, 24, 26, 31.

**What the person is told at the time: nothing.** In none of the 36 first sessions was anything shown about a file being recorded or passed over (0 notices), and no surface shows it afterwards (`OUTSIDE-use-no-sight-of-the-list-and-no-way-out-for-one-path.md`). So a person learns which way of naming works only by opening a second session and asking the agent what it was given.

**A case for the statement's "permitted metadata", case 30.** `.env.local`, which Git ignores, was named once and read once. Its text is not in the store (the scan of the other walk: 0 of 13 bodies), and its path is given to every later session of the project under the note "This memory holds none of their content: open a file for what it says." Nothing asks whether that path may be kept, and no mark takes it back.

**What I would change.** In the README's sentence: "paths […] that hold a dot or a slash and at most 16 parts, spelled as the agent opens them from the project's root, in the message that the agent answers; a link is not followed". That is a sentence and no code. If the lead wants more than the sentence, the two cheapest moves in the recorder are a name of the project root's own directory with no dot (`Makefile`, `LICENSE`), matched against the `read` call's path as the dotted ones are, and the message before the last one; each wants the false-positive count on a corpus of real sessions first, which I did not take.

**Limits.** One build (debug), one host, RPC mode: Pi's terminal expands `@file` into an attached block, which RPC mode does not, so case 08 shows the typed characters alone. The fixture daemon has no summarizer model. OpenCode records no named file by the README and was not run. Each case twice.
