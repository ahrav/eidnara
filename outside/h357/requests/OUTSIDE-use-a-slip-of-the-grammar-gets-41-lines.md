OUTSIDE use: a slip of the grammar of `eidnara-host workspace` is answered with 41 lines whose first names no argument in 3 of 15; `--help` behind an act is refused as an error; the look-first that the README advises cannot be made by changing the act's word

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h357 (use, ergonomics), host x86_64, for the source's statement O2.6 (the commands by which a workspace's memory is archived, restored and deleted, as they read to the person who types them). Build: the default branch at efdde66b39fda33d8e1c8f6b65875d3486300b73 (release build, `eidnara-host --version`: `sha256: 54e2ea1f0d2309b6867ec0a58ddf355bd84fc4e22e325d5be6cca6f78972f09e`). Records: `~/research/outside/slips.log` and `outside/h357/` on the branch `eid-outside/eid-1/outside-h357-ergonomics`. None of these 15 lines changed a workspace; each was refused with exit status 2. Seat h342 met one of them (`workspace archive requires --workspace`, 41 lines).

**1. Fifteen slips, 41 lines each.** Every refusal of an argument prints one line of its own and then the whole usage of `eidnara-host` (serve, start, stop, restart, status, probe, release-info, input-lock-digest, build-profile, install-search-admission, search, workspace, gateway): 41 lines on standard error, 0 on standard output (record A14: `host workspace archive --workspace=alpha 2>&1 | wc -l` prints 41). The lines of the five acts of `workspace` stand at lines 21 to 34 of it.

| Record | Typed | First line |
|---|---|---|
| A05 | `archive --workspace=alpha --operator=op-1` | `eidnara-host: unknown workspace argument` |
| A06 | `archive -w alpha -o op-1` | `eidnara-host: unknown workspace argument` |
| A08 | `archive alpha --operator op-1` | `eidnara-host: unknown workspace argument` |
| A09 | `show --workspace alpha --operator op-1` | `eidnara-host: unknown workspace argument: --operator` |
| A11 | `archive --help` | `eidnara-host: unknown workspace argument: --help` |
| A07, A10, A13, A12 | `delete ...`, `list`, `unarchive ...`, `--help` | `eidnara-host: workspace takes erase-record --workspace <id> [--directory <dir>] --key <key> --operator <id> [--principal <name>], delete-memory ..., show ..., archive ..., or restore ...` |
| D04, D05 | `--directory alpha`, `--directory "~/p/alpha"` | `eidnara-host: --directory requires an absolute path of at most 4096 bytes` |
| E01, E02 | `--workspace "$WS"`, `--workspace $WS` (not set) | `eidnara-host: --workspace requires a value` |
| E06 | `--directory $DIR` (not set) | `eidnara-host: --directory requires a value` |
| E07 | `--operator "$USER"` (not set, as under cron) | `eidnara-host: --operator requires a value` |

In 12 of 15 the first line names the cause. In 3 of 15 (A05, A06, A08) it names no argument: the program keeps every word that is not one of its own options out of its lines (`refusal` in `crates/daemon/src/bin/eidnara-host.rs`, line 1288 at efdde66b3: "since any other can hold memory text"), so the person who wrote `--workspace=alpha`, a form that most programs take, is told "unknown workspace argument" and 40 lines in which the equals sign is not mentioned.

**2. `--help` behind an act is an error.** `eidnara-host --help` prints the usage on standard output with exit 0; its last line reads `--help | -h (also behind gateway)`. `eidnara-host workspace archive --help` (A11) and `eidnara-host workspace --help` (A12) print the same 40 lines behind a refusal, on standard error, with exit 2. A person who asks an act for its help before a delete that has no way back is answered as for a mistake.

**3. The look-first needs a second line.** The README says twice to look before the act ("read the workspace first with `eidnara-host workspace show`"). The line at hand is the act's, and changing its word to `show` is refused (A09), since `show` takes no `--operator`; the act in turn refuses `show`'s line (`workspace archive requires --operator`). So the look and the act are never the same arguments under two words, and a slip between the two lines (another id, another directory) is what `OUTSIDE-use-the-id-beside-a-directory-names-nothing.md` and `OUTSIDE-use-the-first-form-takes-a-same-named-workspace.md` show.

**What I would change.** (a) A refusal of a `workspace` line prints its first line and the usage of `workspace` alone (14 lines), or of the one act named (2 to 4 lines). (b) "unknown workspace argument" names the argument's place on the line where it withholds its text ("the 2nd argument behind `archive`"), and where an argument begins with a known option and an equals sign it says "write the value as an argument of its own". (c) `--help` or `-h` as the only argument behind `workspace` or behind one of its acts prints that part of the usage on standard output with exit 0. (d) `show` takes `--operator` and does not read it, as every act takes `--workspace` beside `--directory` and does not read it; then the look is the act's line with one word changed. Each is a few lines in `parse_workspace`, `workspace_values` and `parse_show` (lines 558 to 655); I prototyped none of them.

**Limits.** One build, one run of each line. I did not try `eidnara` (the installed command of `@eidnara/cli`), which has no `workspace` word that I found in the README.

**The second pass.** Every record of this finding was typed a second time on fresh data roots of a second build of the same commit (`~/research/outside/slips-2.log`, `outside/h357/out/slips-2.log`): the same exit status, the same lines but for the times, and the same workspaces moved.
