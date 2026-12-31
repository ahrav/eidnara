OUTSIDE use: the `workspace` commands name the data root only behind the deed and only on standard error, so with equal names an erase, a delete, an archive and an export reach the other organization's memory and answer `done` as for my own

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h480 (use, ergonomics; statement O2.3), host x86_64, default branch at `ea0815e01d`, the build installed by the README's Install block (inputs from the release `eidnara-2026.12.29`, 8 of 8). Two organizations with a data root and a daemon each (`$S/acme/data`, `$S/globex/data`, `S=/data/tsw/tmp/h480.vCUihk`), a third daemon on the login's default root (`$S/login/.local/share`), and byte-equal names in all three: workspace `ws-1`, memory name `first`, project directory `$S/proj/harbor`, operator `op-1`. Equal names give equal keys: the README's seeding statement printed `{"object_id":"mem_0f636002085af83afb14462a82143fda","revision":1}` under each of the three roots, and `mem_ebcde632aec0435d99a610d538d16f56` for the mapped project under each (`runs/01-seed.txt`). Each organization's text holds one made-up word: `zorvexa` (acme), `quimbly` (globex), `plorfin` (the login's root).

The slip: acme's operator runs a command with globex's root in `XDG_DATA_HOME`, or with the variable left out (then the login's root). Record: `runs/04-walk3-writes.txt` (script `walk3.sh`).

**What each command said, the slipped run beside the right one.** Standard output is byte for byte equal in every pair (the archive's `at` is its second, which here was the same for both runs); standard error differs in its last words alone (`; data root: <path>`), and it is written behind the act:

| command (all with `--workspace ws-1 --operator op-1`) | standard output, both runs | what the slipped run did |
|---|---|---|
| `workspace archive` | `{"state":"archived","at":"2026-12-31T20:40:44Z"}` | globex's workspace archived; `workspace show` as globex: `"state":"archived","operator":"op-1"`, the operator id that globex's own operator uses |
| `workspace export --to $S/acme/export-ws-1.jsonl` | `{"records":2,"revisions":2,"retired":0,"kept_for_one_person":0,"left_out":{…},"state":"written"}` | acme's operator holds a file of 729 bytes with globex's memory in it (`grep -c quimbly`: 1); standard error says "the file holds this workspace's memories and nothing of another" |
| `workspace restore` | `{"state":"open"}` | globex's archive ended |
| `workspace erase-record --key mem_0f636002085af83afb14462a82143fda` | `{"joined":[],"state":"done"}`, status 0 | globex's memory of that key erased ("No command brings it back"): files under globex's root that hold `quimbly` 3 to 2; acme's own stayed (3 to 3) |
| `workspace delete-memory --directory $S/proj/harbor` | `{"joined":[],"state":"done"}`, status 0 | globex's project memory deleted: files with `quimbly` under globex's root 2 to 0, and globex's own Find of `quimbly` answers `"results":[]` (`runs/05-finds-behind-walk3.txt`) |
| the same `delete-memory` with the variable left out | `{"joined":[],"state":"done"}`, status 0 | the project's memory under the login's root deleted (`plorfin` 3 files to 2); acme's stayed |

The whole of standard error of the slipped erase: `eidnara-host workspace: the erase is applied; it does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites and that its session or another memory still holds, or a page that an earlier build freed; data root: /data/tsw/tmp/h480.vCUihk/globex/data`. The slipped run's line is 317 bytes; the right run's is the same line with `acme` in the place of `globex`, 315 bytes.

**The README's own precaution reads the same in both organizations.** "Deleting one project's memory" says: "so check the id, and read the workspace first with `eidnara-host workspace show`, which prints how many memories it holds". Under the slip `workspace show --workspace ws-1 --directory $S/proj/harbor` printed `{"memories":1,"kept_for_one_person":0,"state":"open","root":"/data/tsw/tmp/h480.vCUihk/proj/harbor"}`, the same 101 bytes as acme's own and as the login's; `root` there is the project's directory, equal in all three. The data root stands on standard error alone (`eidnara-host workspace: read; nothing was written; data root: …/globex/data`).

**Sentences of the documents that a run of mine leaves short.**
- README, "Erasing one memory": "run it with the `HOME` and `XDG_DATA_HOME` that the daemon was started with" and "Where the erase is applied, the command prints one JSON line on standard output, and behind it one line on standard error that says what an erase leaves; that line is no error." No sentence of "Erasing one memory", "Deleting one project's memory" or "Handing one workspace's memory to another data root" says that this line names the data root, or that the operator should read it; `grep -n 'data root: ' README.md` finds one line, 1844, which speaks of the export's file ("keep it as you keep the data root: it holds…") and not of this line. The README names `data_root` for the gateway alone (lines 795 and 1130).
- README, on two organizations: "one that leaves it out is served by the default root with no refusal, so write the variable into every launch line, and read `data_root` in the log line of the first bound Bind, or in the tool mode's launch line." This speaks of a launch; the operator's `workspace` commands take the same variable and the sentence has no word for them.

**Against the statement.** With a data root each the product itself kept the two apart in every run: no command run for one organization with its own variable changed a count under the other's root. The interference is the operator's: because the names are identical, nothing in a command line, in its standard output or in its exit status tells the two organizations apart, the data root comes on the last words of a line the README calls "what an erase leaves", and it comes when the text is already replaced.

**Where it stands.** `crates/daemon/src/bin/eidnara-host.rs`: `workspace_line` (line 1108, added by #2487) appends `; data root: …` to the one line on standard error; `erase_record` (1127), `delete_memory`, `workspace_show`, `archive` and `export` call it behind the daemon's answer (lines 1146, 1204, 1232, 1256). The JSON line (`print_line`, 1100) carries the daemon's answer alone.

**What I would change, smallest first.** (1) Two sentences in the README's three sections: the line on standard error ends with the data root that the command used; read it on `workspace show` before an erase or a delete. (2) The `workspace` commands take the root as a statement of the operator, `--data-root <path>`, and refuse with `nothing was written` where the root they resolved is another one: the organization is then written twice in a line (the variable and the option), and a slip of one is refused ahead of the deed. (3) `data_root` as a member of the JSON line, for a script that reads standard output alone.

**The prototype of (1) and (2), with its run** (branch `eid-outside/eid-1/outside-h480-ergonomics`, the commit "Prototype (outside h480): a `workspace` command can state the data root that is meant"; record `runs/12-walk10-stated-root.txt`, script `walk10.sh`, on a build installed as before, launcher sha256 `668f4a40…f079`). Acme's six lines, each ending in `--data-root /data/tsw/tmp/h480.vCUihk/acme/data`, were sent with globex's root in the variable and with the variable left out: 12 of 12 were refused, status 1, nothing on standard output, and one line each, word for word:

```
eidnara-host workspace: refused: the data root is not the one that --data-root names; nothing was written; data root: /data/tsw/tmp/h480.vCUihk/globex/data
```

(with the variable left out the line ends `…/login/.local/share`). `workspace show` read the same counts before and behind the twelve lines: acme `{"memories":2,…}`, globex `{"memories":3,…}`, the login's root `{"memories":1,…}`; the refused export wrote no file. The same lines with acme's own variable ran: `show` answered acme's count and the erase replaced acme's text (acme 2 to 1, globex 3, login 1). A root stated through a link is the directory behind it, by the rule the data root itself is resolved with (`host_runtime::data_dir_path`). The option is about 50 lines in `crates/daemon/src/bin/eidnara-host.rs` (`parse_workspace`, `another_root`, the usage) and changes no line of a command that does not state it; the tree's `workspace_lifecycle` target and the program's own tests pass with it (340 of 340), with one test added (`roots::a_stated_data_root_holds_each_command_to_it`) and four rows in the table of usage errors. It does not help an operator who leaves the option out: its use is in the lines that a README, a runbook or a script carries.

Limits: one uid, so the organizations are two homes; with a user each the other's root is closed by mode and the slip is the wrong name behind `sudo -u`. Each pair run once. File counts are `grep -rlaF <word> <root> | wc -l` with the daemons running, so they count the store's files and logs that hold the word, not rows.
