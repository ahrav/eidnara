OUTSIDE use: behind the `--` that the README and a mark's answer write, a number ends `opencode run --command eidnara-memory-mark` with "Unexpected error"

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h395 (use, usability; statement O5.1), build of the default branch at `9d78a21f2e`, host x86_64, 31 December 2026, real OpenCode 1.19.6 (`opencode run --version` prints `1.19.6`) over the fixture daemon, with five notes that the agent of an OpenCode session wrote with `eidnara_memory`.

**The sentences walked.** README lines 81 to 83: "With `opencode run --command`, put `--` after the command name and before its arguments if they include a flag such as `--yes`, `--evidence` or `--path`: `opencode run --command eidnara-memory-mark -- mark_stale <object_id> --yes`." A mark's own answer prints its command in that form (`opencode run --command eidnara-memory-mark -- mark_stale <id> --yes`; the repository's `command-run-opencode.test.ts` reads that line). The list's answer names its next page as `/eidnara-memory-mark list 2`, and the section "A rule file beside memory" sends a person to `list WORDS`.

**What I saw.** A person who has the `--` form from the README or from a mark's answer, and uses it for the list, is stopped by OpenCode itself wherever one of the words is a number: the next page that the list names, a port, a version. OpenCode prints an error of its own, which names neither Eidnara nor the number, and exits with 1. Without the `--` the same words work.

```
$ opencode run --command eidnara-memory-mark -- list 2
exit=1
Error: Unexpected error

t.includes is not a function. (In 't.includes(" ")', 't.includes' is undefined)

$ opencode run --command eidnara-memory-mark -- list 8080
exit=1
Error: Unexpected error

t.includes is not a function. (In 't.includes(" ")', 't.includes' is undefined)

$ opencode run --command eidnara-memory-mark -- list port 8080
exit=1
Error: Unexpected error

t.includes is not a function. (In 't.includes(" ")', 't.includes' is undefined)

$ opencode run --command eidnara-memory-mark list 2
exit=1
Error: Eidnara Memory

5 memories of /data/tsw/tmp/opencode-e2e-myay3d7g1n7v/work, page 2 of 2.

- mem_fb466c67941b058ee83cdd24008ae0ed
  not in block (written with the memory tool; a search finds it): Run the unit tests before each commit.
- mem_6aebf820bdd3df540371f2d16fd1b009
  not in block (written with the memory tool; a search finds it): The service listens on port 8080.
```

With the `--` and no number the list works (`-- list`, page 1 of 2 with "Next page: /eidnara-memory-mark list 2"; `-- list tests`, "1 of 5 memories ... with "tests"."). So the page that the first answer names cannot be asked for in the form in which that first answer was asked for.

One more form that a person tries, the words in one pair of shell quotes, with and without the `--`:

```
$ opencode run --command eidnara-memory-mark "list 2"
exit=1
Error: Eidnara Memory: Invalid Arguments

Unknown event ""list". Usage: /eidnara-memory-mark list [<page>|<words>], or [...]
```

OpenCode hands an argument that holds a space to the command inside quotation marks; README line 2010 says so for a typed sentence ("an argument that holds a space arrives in quotation marks") and not for a command's words. The same makes `list "unit tests"` look for the words `"unit` and `tests"` (finding `OUTSIDE-use-list-pasted-line-finds-nothing`), also where the shell took the quotes off.

**The counts.** 3 runs of 3 with `--` and a number among the words ended in OpenCode's "Unexpected error", exit 1; 1 run of 1 with the same words and no `--` answered; 2 runs of 2 with `--` and no number answered; 2 runs of 2 with the words in one quoted argument were answered "Invalid Arguments". One run each, in one OpenCode install; the record is `explore-opencode-run-number.txt` of the seat's `records/`.

**Where it stands.** The fault is in OpenCode 1.19.6's `run` command, which takes the words behind `--` as parsed values, a number among them, and calls `includes(" ")` on each. Eidnara's part is the form it documents and prints: the README's sentence, and the `opencode run --command eidnara-memory-mark -- ...` line of a mark's answer (`packages/opencode-plugin/src/hooks/context/command-handler.ts`, the reply of a mark without a dialog).

**What I would change.** In README lines 81 to 83, say that the `--` is for a line with a flag and that OpenCode 1.19.6 fails on a number behind it, so a page or a number among the words is typed without it: `opencode run --command eidnara-memory-mark list 2`. Where the list is answered to an `opencode run`, print the next page in that form, as the mark's answer prints its own command. The fault itself is the harness's to repair.

**For the statement.** No write is involved: a mark's line holds an id and flags, no number, and 0 marks were stopped. The path that stops is the list that leads to the mark.
