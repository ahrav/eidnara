OUTSIDE use: the copy the README names for another machine is every project and every typed message of the first person

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h208 (use, ergonomics), build of the default branch at `61d414d03`, packed by the README's Install steps, Pi 1.10.0, x86_64; two people with a home and a data root each, one bare repository both cloned. The run is the one of `OUTSIDE-use-copy-serves-first-persons-path-alone`.

**What I saw.** The README's steps "To take the memory to another machine" (lines 260 to 275) are the one documented way that reaches a second machine, so they are what a person takes to give a colleague the project's rules. Their step 4 copies `$XDG_DATA_HOME/eidnara/context` whole, and the paragraph behind the steps says what is not in it: "Your sessions in OpenCode and Pi, their sign-in and your configuration are not in that copy." A person reads that as: the copy holds memory and no session.

Ada had two projects: the shared `harborlight` (40 typed turns) and a directory of her own, `ledgerbook`, where she typed one rule ("Keep the payroll export out of every shared folder.") and one sentence that is no rule ("The payroll figures for March are in the sheet named quillfeather"). She stopped her daemon (`Daemon status: stopped (not_running)`) and packed `context` (`tar -C ~/.local/share/eidnara -cpf ... context`, 4.5 MB). In the unpacked copy, counted with `grep -r -a -o -F` and `sqlite3 -readonly`:

| What stands in the copy | Count |
|---|---|
| sessions (`transform_session_roots`) | 5 of her 5 |
| rows of `memory_capture_jobs` (one a message that capture read; the text column is empty once read) | 92 |
| rows of `tags` (87 messages and 5 tool results of her sessions, each with its bytes in `source_bytes`) | 92 |
| "The payroll figures for March are in the sheet named quillfeather" (typed in the other project, no rule) | 1 |
| "Keep the payroll export out of every shared folder." (the other project's rule) | 6 |
| the other project's path `.../home/ada/work/ledgerbook` | 2 |
| "Which file holds the tide table code" (a typed question, no rule) | 1 |
| the model's answers ("Understood. (scripted answer") | 41 |
| "Keep the staging port at 4610." (a rule she had corrected to 4777) | 6 |
| "Run the slow suite only on the nightly build." (a rule she had marked stale) | 7 |

On Ben's machine, behind the first copy and one typed turn there, the same scan of Ben's data home gave Ada's project path 18 times and her typed sentences once each.

So the copy is not "the memory" of the project: it is the store of every project of the first person, with every message she typed and every answer she got in a session that Eidnara saw, the wording of rules she had since corrected or retired, and her paths. Nothing in the steps names a part of it that could be left out, and no command makes a copy of one project (README line 99: "No command copies the statements of another one").

**Counts.** Projects Ada meant to hand over: 1. Projects in the copy: 2 of 2. Messages of her sessions in the copy, with their bytes: 87 of 87 (`tags`). Sentences of the steps that say so: 0; one sentence reads as the opposite.

**Where it stands.** `README.md` lines 260 to 275; the sentence at line 274. What the store holds is said elsewhere, in "One local store" (lines 177 to 197: "its stored messages and prompt text ... stay in that store"), which the steps do not point to.

**What I would change.** In the steps, replace or extend the sentence at line 274: the copy holds every project's memory and, for every session Eidnara saw, the stored messages, prompt text and summaries; "your sessions are not in that copy" is true of the harness's own transcript files alone. And say in one line that the steps move one person's store to that person's next machine and are no way to give another person a project's rules.

Evidence on this host: `~/research/outside/shots/typed.log` (18:24 to 18:28 and 18:39 to 18:41 UTC); the copy was scanned in my scratch directory.
