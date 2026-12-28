OUTSIDE use: the road from "take this line out" to the erase: the surfaces in the harness lead to marks that keep the text, a reject hides the id that the erase needs, and the erase's first documented form answers "no memory ... has that key"

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h200 (use, ergonomics), host x86_64, tip `501de1778` (daemon: the tree's `direct_host_fixture`; harnesses: real Pi 1.10.0 in RPC mode and real OpenCode 1.19.6 through its server; `eidnara-host` of the same commit, debug build; data roots `r2`, `r3`). The whole walk and its table: `~/requests/OUTSIDE-use-table-1.md`, `-2.md`. Answers word for word: `~/research/outside/evidence/lab-out/b/c01.ts.json`, `c02.ts.json`, `p02.ts.json`; the erases: `evidence/r2-erase.log`, `r3-erase.log`, `r2-erase-forms.txt`.

**What works.** With the object id in hand, `eidnara-host workspace erase-record --workspace w1 --directory <project> --key <id> --operator <who>` did what the README says 25 times out of 25 (12 memories on `r2`, 12 on `r3`, 1 rejected memory): `{"joined":[],"state":"done"}`, exit 0, the kernel store and its log at 0 copies behind it, the list empty of it, new sessions given none of it, 0.03 s a call. The line on standard error says what it does not reach. This finding is about the way there.

**The person starts in the harness, and three surfaces there point away from the erase.**

1. The list. Every answer of `/eidnara-memory-mark list` ends, in Pi and in OpenCode:

```
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
```

The one act it names keeps the text and keeps it listed. Neither the list nor any command of the plugins names the erase (`grep -rn -i erase-record packages/pi-plugin/src packages/opencode-plugin/src`: 0 files), and the `eidnara` command on the person's PATH has no erase (`eidnara --help`: setup, doctor, daemon, review).

2. The marks. A person who reads the README's "Scope and lifetime" finds `explicit_reject` ("no read shows the memory") and runs it. Pi, word for word:

```
## Eidnara Memory: Applied

Disposition active -> rejected, by explicit_reject on mem_c1fa970c632ae6f20bf46d9dc838de48
The memory's text stays in the store and is hidden from every read while the memory is rejected.
To take it back, run:
/eidnara-memory-mark mark_stale mem_c1fa970c632ae6f20bf46d9dc838de48
```

It says honestly that the text stays, and names how to bring the memory back, not how to take the text out. `quarantine` answers the same; `mark_stale` answers "Disposition active -> stale" and no more.

3. The dead end behind a reject. The erase needs the object id, and the README sends the person to the list for it. Behind the reject the list no longer has the row: `/eidnara-memory-mark list Mirela` answers "No memory of /data/tsw/tmp/h200.zrbA2t/p-r2 has "mirela". A rejected memory is not listed, and one that a correction replaced can be missing as well." The only place that still shows the id is the answer of the reject itself, in the scrollback (in OpenCode's terminal a dialog; for another client "the text of a failed request"). With the id kept, the erase of the rejected memory works (`{"joined":[],"state":"done"}`, exit 0). So the natural order, reject in the harness and erase later, loses the key to the erase, and the order that works (erase first, never reject) is stated nowhere.

**Then the shell.**

4. The first form the README gives (l.1177) is `eidnara-host workspace erase-record --workspace <id> --key <key> --operator <id>`. A person has no workspace id; with a made-up one, and with the project's path in its place, a key that the list had just shown answers (twice, exit 1):

```
eidnara-host workspace: no memory of that workspace or project has that key; nothing was written
```

The same sentence comes for a key that is no memory at all. The cure stands eight lines further down the same paragraph ("add `--directory` with a directory of that project and give any id for `--workspace`"), and the usage line shows `[--directory <dir>]` as optional. The message could say it: "for a project that a harness works in, add --directory".

5. One line a memory, by id alone. For three values on two roads in two harnesses the person types 12 erase lines and, to get the ids, at least 5 list lines (`list Quandtborg` shows "8 of 28 ... The first 5 are listed; add a word to narrow them."; OpenCode pages 3 rows). There is no erase by words, and none by session.

6. Three of the five roads have no erase. A typed message that is no rule, a file's line and a tool's output are no memories: the list finds 0 of those 30 cells, `erase-record` with a word of the text answers "no memory ... has that key", and the text stands in `tags` (1 or 2 live rows a cell). The README's cure is the session: on OpenCode its delete, which works (`tags` to 0); on Pi "no command removes it short of deleting the store". That is said in the last paragraph of "Erasing one memory"; nothing in the harness says which sessions hold a text or were shown a memory (on `r3`, 3 `cache_state` rows a rule; for a rule typed in OpenCode 2 of them are rows of Pi sessions and stay behind the delete of every OpenCode session).

7. Behind the erase of a correction the rule that it replaced does not come back. On `r2` the list held 28 memories before the 12 erases and 16 behind them (6 of the 12 were corrections; none of the 6 rules they had replaced is listed again), and the block of a new session holds none of them. The erase's answer, `{"joined":[],"state":"done"}`, does not say so; the person has to state the earlier rule again.

**The count of the walk on `r2`.** Typed lines to the state "new sessions are given none of it, the kernel store holds none of it": 5 list lines, 12 erase lines, 1 session delete in OpenCode, 1 `rm` of Pi's session file: 19. Dead ends met: the two forms of item 4, the reject-first order of item 3 (1 memory), `erase-record --key stm_...` with the statement's id (`erase rejected (invalid: invalid_input)`). Bytes behind it: the tables. Wall time is a script's (3 minutes 44 seconds from the first list to the last check); a person's minutes were not measured.

**What I would change, smallest first.**

1. The answers of `explicit_reject` and `quarantine`, which already say "The memory's text stays in the store", add one line: how to take the text out (the README's section by name, or the erase command with this id filled in). Same for the list's footer.
2. The erase's refusal without `--directory` names `--directory`.
3. The list can show a rejected memory's id on request (`list --rejected WORDS`, ids alone), or the README says "erase before you reject".

Not asked for: an erase by words. It would be a larger change, and h161 and h187 have the store's side of it.

**Limits.** OpenCode was driven through its server, so its terminal's dialog and scrollback were not seen; the erase was run against the fixture daemon with the tree's debug `eidnara-host`, not from the installed package's `payload/bin`, so finding that path by the README is not walked.
