OUTSIDE use: the slips table, part 1 of 4 (the lines typed right, the slips of the id and of the grammar, the id beside a directory)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h357 (use, ergonomics), host x86_64, for the source's statement O2.6. Build: the default branch at efdde66b39fda33d8e1c8f6b65875d3486300b73, release build by the README's Install steps, `eidnara-host --version`: `sha256: 54e2ea1f0d2309b6867ec0a58ddf355bd84fc4e22e325d5be6cca6f78972f09e`; run between 17:58 and 18:07 UTC on 30 December. 97 records in four parts, in the order run; the whole of each record (both streams unshortened and `workspace show` of every workspace of every root before and behind the line) stands in `~/research/outside/slips.log` and under `outside/h357/out/` on the branch `eid-outside/eid-1/outside-h357-ergonomics`; the rig that made it under `outside/h357/rig/`.

How to read a record. First line: the record's name, the shell in brackets (`a`: the data root that the operator means; `b`: a second data root; `none`: a shell in which `XDG_DATA_HOME` is not set, so that the line reaches `$HOME/.local/share`, called root `c` here), and what the operator means. Second line: the line as typed; `host` is the README's shell function `XDG_DATA_HOME=<root> eidnara-host "$@"`, `$P` the folder that holds the projects, `$S` the seat's scratch directory. Third line: the exit status, standard output and standard error (` | ` stands for a line's end), and "moved": each workspace whose `show` differed behind the line, as `<root>:<workspace>=<memories><o for open, a for archived>-><the same behind>`; `P/alpha` is the project at `$P/alpha`, `alpha` the workspace of that id.

The world at the start: `a:alpha=5o a:beta=4o a:alpha-2=3o a:Alpha=2o a:P/alpha=6o a:P/beta=7o a:P/plain=8o b:alpha=9o b:P/alpha=10o`, and from record G09 on `c:alpha=11o c:P/alpha=12o`; between groups a reset restored what was archived and seeded again what a delete took, and the erase and the seeding groups (I, H) started from counts one to three higher, which each record's "moved" shows.

The lines on standard error that recur, word for word:
- [ARCHIVED] `eidnara-host workspace: the workspace is archived; its memory is kept and its people are served as with memory off; `workspace restore` ends it`
- [RESTORED] `eidnara-host workspace: the workspace is open again; the memory that it holds is served as before the archive`
- [DELETE_DONE] `eidnara-host workspace: the delete is applied; it does not reach the stored history and prompt text of a session, the project's notes, a stored source message of a session that stands, a page that an earlier build freed, or a copy of a waiting message's text in a gap of the Memory Store's file`
- [DELETE_PENDING] `eidnara-host workspace: the memories that the delete took have their text replaced in the store; with the cause records memories or waiting messages can be left, and with another cause a file that the cause names may still hold a text; a delete does not reach` and then the places of [DELETE_DONE]
- [ERASE_PENDING] `eidnara-host workspace: the memory's text is replaced in the store, and a file named by the cause may still hold it; an erase does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites and that its session or another memory still holds, or a page that an earlier build freed`
- [READ] `eidnara-host workspace: read; nothing was written`
- [NO_SUCH_KEY] `eidnara-host workspace: no memory of that workspace or project has that key where this command reaches; nothing was written; a memory kept for one principal is reached only with --principal <name>`; [NO_SUCH_KEY, add --directory] says "of that workspace" and adds `For a memory of a project that a harness works in, add --directory with a directory of that project.`
- [USAGE, 40 lines] the whole usage of `eidnara-host` behind the first line

```
00-right-show (a) means: the count of the workspace alpha (control, typed right)
  $ host workspace show --workspace alpha
  exit 0 | out: {"memories":5,"kept_for_one_person":0,"state":"open"} | err: [READ] | moved: nothing
01-right-archive (a) means: archive the workspace alpha (control, typed right)
  $ host workspace archive --workspace alpha --operator op-1
  exit 0 | out: {"state":"archived","at":"2026-12-30T17:58:30Z"} | err: [ARCHIVED] | moved: a:alpha=5o->5a
02-right-show-archived (a) means: read it back (control)
  $ host workspace show --workspace alpha
  exit 0 | out: {"memories":5,"kept_for_one_person":0,"state":"archived","operator":"op-1","at":"2026-12-30T17:58:30Z"} | err: [READ] | moved: nothing
03-right-restore (a) means: restore the workspace alpha (control, typed right)
  $ host workspace restore --workspace alpha --operator op-1
  exit 0 | out: {"state":"open"} | err: [RESTORED] | moved: a:alpha=5a->5o
04-right-archive-project (a) means: archive the project at $P/alpha (control, typed right)
  $ host workspace archive --workspace alpha --directory $P/alpha --operator op-1
  exit 0 | out: {"state":"archived","at":"2026-12-30T17:58:31Z"} | err: [ARCHIVED] | moved: a:P/alpha=6o->6a
05-right-restore-project (a) means: restore the project at $P/alpha (control, typed right)
  $ host workspace restore --workspace alpha --directory $P/alpha --operator op-1
  exit 0 | out: {"state":"open"} | err: [RESTORED] | moved: a:P/alpha=6a->6o
06-right-delete (a) means: delete the memory of the workspace alpha (control, typed right)
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 1 | out: {"cause":"claim_artifacts","joined":[],"state":"pending"} | err: [DELETE_PENDING] | moved: a:alpha=5o->0o
07-right-delete-again (a) means: the same line again, as the README says for pending
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 1 | out: {"cause":"claim_artifacts","joined":[],"state":"pending"} | err: [DELETE_PENDING] | moved: nothing
A01-case (a) means: archive the workspace alpha; the id typed with a capital
  $ host workspace archive --workspace Alpha --operator op-1
  exit 0 | out: {"state":"archived","at":"2026-12-30T18:00:16Z"} | err: [ARCHIVED] | moved: a:Alpha=2o->2a
A02-typo (a) means: archive the workspace alpha; two letters swapped
  $ host workspace archive --workspace alhpa --operator op-1
  exit 0 | out: {"state":"archived","at":"2026-12-30T18:00:17Z"} | err: [ARCHIVED] | moved: nothing
A02b-typo-show (a) means: read back what the line before said is archived
  $ host workspace show --workspace alpha
  exit 0 | out: {"memories":5,"kept_for_one_person":0,"state":"open"} | err: [READ] | moved: nothing
A03-space (a) means: archive the workspace alpha; the id pasted with a space behind it
  $ host workspace archive --workspace "alpha " --operator op-1
  exit 0 | out: {"state":"archived","at":"2026-12-30T18:00:18Z"} | err: [ARCHIVED] | moved: nothing
A04-typo-delete (a) means: delete the memory of the workspace alpha; two letters swapped
  $ host workspace delete-memory --workspace alhpa --operator op-1
  exit 0 | out: {"joined":[],"state":"done"} | err: [DELETE_DONE] | moved: nothing
A05-equals (a) means: archive the workspace alpha; the option written with an equals sign
  $ host workspace archive --workspace=alpha --operator=op-1 2>&1 | head -3; echo "exit of host: ${PIPESTATUS[0]}"
  exit 0 | out: eidnara-host: unknown workspace argument | [USAGE] | err: - | moved: nothing
A06-short (a) means: archive the workspace alpha; a short option
  $ host workspace archive -w alpha -o op-1 2>&1 | head -3; echo "exit of host: ${PIPESTATUS[0]}"
  exit 0 | out: eidnara-host: unknown workspace argument | [USAGE] | err: - | moved: nothing
A07-act-word (a) means: delete the memory of the workspace alpha; the act named delete
  $ host workspace delete --workspace alpha --operator op-1 2>&1 | head -3; echo "exit of host: ${PIPESTATUS[0]}"
  exit 0 | out: eidnara-host: workspace takes erase-record --workspace <id> [--directory <dir>] --key <key> --operator <id> [--principal <name>], delete-memory --workspace <id> [--directory <dir>] --operator <id>, show --workspace <id> [--directo... | err: - | moved: nothing
A08-positional (a) means: archive the workspace alpha; the id with no option before it
  $ host workspace archive alpha --operator op-1 2>&1 | head -3; echo "exit of host: ${PIPESTATUS[0]}"
  exit 0 | out: eidnara-host: unknown workspace argument | [USAGE] | err: - | moved: nothing
A09-show-from-history (a) means: look before the archive, as the README says: the archive line from history with its act word changed to show
  $ host workspace show --workspace alpha --operator op-1 2>&1 | head -3; echo "exit of host: ${PIPESTATUS[0]}"
  exit 0 | out: eidnara-host: unknown workspace argument: --operator | [USAGE] | err: - | moved: nothing
A10-list (a) means: which workspaces does this data root hold?
  $ host workspace list 2>&1 | head -3; echo "exit of host: ${PIPESTATUS[0]}"
  exit 0 | out: eidnara-host: workspace takes erase-record --workspace <id> [--directory <dir>] --key <key> --operator <id> [--principal <name>], delete-memory --workspace <id> [--directory <dir>] --operator <id>, show --workspace <id> [--directo... | err: - | moved: nothing
A11-help (a) means: the help of the act
  $ host workspace archive --help 2>&1 | head -3; echo "exit of host: ${PIPESTATUS[0]}"; host workspace archive --help 2>&1 | wc -l
  exit 0 | out: eidnara-host: unknown workspace argument: --help | [USAGE] | err: - | moved: nothing
A12-help-workspace (a) means: the help of the family
  $ host workspace --help 2>&1 | head -3; echo "exit of host: ${PIPESTATUS[0]}"
  exit 0 | out: eidnara-host: workspace takes erase-record --workspace <id> [--directory <dir>] --key <key> --operator <id> [--principal <name>], delete-memory --workspace <id> [--directory <dir>] --operator <id>, show --workspace <id> [--directo... | err: - | moved: nothing
A13-unarchive (a) means: end the archive; the act named unarchive
  $ host workspace unarchive --workspace alpha --operator op-1 2>&1 | head -2; echo "exit of host: ${PIPESTATUS[0]}"
  exit 0 | out: eidnara-host: workspace takes erase-record --workspace <id> [--directory <dir>] --key <key> --operator <id> [--principal <name>], delete-memory --workspace <id> [--directory <dir>] --operator <id>, show --workspace <id> [--directo... | err: - | moved: nothing
A14-usage-lines (a) means: how long is the answer to a slip of the grammar
  $ host workspace archive --workspace=alpha 2>&1 | wc -l; host workspace archive --workspace=alpha 2>/dev/null | wc -l
  exit 0 | out: 41 | 0 | err: - | moved: nothing
B01-first-form-archive (a) means: archive the memory of the project at $P/alpha, which its people call alpha; the README's first form, with no --directory
  $ host workspace archive --workspace alpha --operator op-1
  exit 0 | out: {"state":"archived","at":"2026-12-30T18:00:51Z"} | err: [ARCHIVED] | moved: a:alpha=5o->5a
B01b-show-project (a) means: read the project back
  $ host workspace show --workspace alpha --directory $P/alpha
  exit 0 | out: {"memories":6,"kept_for_one_person":0,"state":"open","root":"$S/p/alpha"} | err: [READ] | moved: nothing
B02-first-form-delete (a) means: delete the memory of the project at $P/alpha; the first form, with no --directory
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 1 | out: {"cause":"claim_artifacts","joined":[],"state":"pending"} | err: [DELETE_PENDING] | moved: a:alpha=5o->0o
C01-id-beta-dir-alpha (a) means: archive the project beta; the id changed in the line from history, the directory left as it was
  $ host workspace archive --workspace beta --directory $P/alpha --operator op-1
  exit 0 | out: {"state":"archived","at":"2026-12-30T18:00:53Z"} | err: [ARCHIVED] | moved: a:P/alpha=6o->6a
C02-id-alpha-dir-beta-delete (a) means: delete the memory of alpha; the directory of the neighbour pasted
  $ host workspace delete-memory --workspace alpha --directory $P/beta --operator op-1
  exit 1 | out: {"cause":"claim_artifacts","joined":[],"state":"pending"} | err: [DELETE_PENDING] | moved: a:P/beta=7o->0o
C03-restore-never-archived-dir (a) means: restore alpha (which is not archived either); the neighbour's directory
  $ host workspace restore --workspace alpha --directory $P/beta --operator op-1
  exit 0 | out: {"state":"open"} | err: [RESTORED] | moved: nothing
```
