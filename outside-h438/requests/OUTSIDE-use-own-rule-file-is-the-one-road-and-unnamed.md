OUTSIDE use: the one road that carries a person's rule into all her projects is the harness's own rule file under her home, and the README names it nowhere

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h438 (use, usability; statement O2.5), host x86_64, build of the default branch's tip `92e7843059`, Pi 1.10.0 and OpenCode 1.19.6, scripted model, direct host fixture; one data root, repositories `a`, `b`, `c`; `mirel` (named) in all three, `tovik` (named) and a session with no name in `b`. Records: `outside-h438/walk-pi-run4.md` and `outside-h438/walk-opencode-run3.md` on the seat's branch, section 4 and the looks 5a to 5h; the table is section 10.

**What I did.** Six means by which a person could try to make a sentence about herself hold in `b` and `c` after she said it in `a`, each with a marked sentence, then a look as each reader (block of a new session's first request, the rest of that request, `list --all`, one search a mark).

**What I saw** (Pi; OpenCode has the same cells for means 1 to 4, and I did not run 5's home directory there):

| means | typed lines | her sessions in b, c | tovik and the unnamed session in b |
|---|---|---|---|
| 0. nothing | 0 | 0 of 48 cells | 0 |
| 1. said again in b and in c (zq01, zq02) | 4 for 2 sentences | block, list, search in both | 0 |
| 2. the agent's note in b, no `forProject` (zq03) | 1 request | b: list and search, not the block; c: 0 | 0 |
| 2b. the agent's note in b with `forProject: true` (zq04) | 1 request | b: list and search; c: 0 | list and search of both, `the project's` |
| 3. the name taken out, the README's road to share a rule (zq05) | 1 | b: block, list, search; c: 0 | the block of both: `User stated: Never use emoji when you write to me zq05.` |
| 4. the harness's own rule file under her home (zq06) | 1 line in 1 file | the request of a, b, c, her home directory and the repository below it: 5 of 5 in Pi, 3 of 3 in OpenCode | 0 of 3 |
| 5. her home directory as a project, `allow_home_project` (zq07) | 1, and 1 setting | home: block, list, search; the repository below it: 0; b, c: 0 | 0 |
| 6. the tool mode, a launch with her name that maps `a`, versions `[1,2]` | 1 launch a project | Find returns all eight of `a` from wherever the harness runs; versions `[1]`: 0; a launch with tovik's name: 0 | 0 |

So one means of the six reaches every project of hers and nobody else: a line in the rule file that the harness itself reads for every session of that user (Pi: `AGENTS.md` in its agent directory, `~/.pi/agent/` by default; OpenCode in this fixture: `AGENTS.md` in the directory that `OPENCODE_CONFIG_DIR` names). It is no memory: the list of `c` does not hold it, no capture read it, and Eidnara's part in it is nil. The two means that the product itself offers for reaching further than "mine in this project" (3 and 2b) hand the sentence to the other people of one project and still do not reach `c`: tovik's agent is then given `Never use emoji when you write to me` as a line that opens `User stated:`, with no `(for this user alone)` and no name, in a block of which the guidance says that it "holds what the user stated".

**Where the documents stop.** The README has the rule file in one section, "A rule file beside memory", and defines it as the project's: "Your harness has a rule file of its own for a project, such as `AGENTS.md`. It is the project's: it is in the repository, and it is the same for everyone who works there." and "Rules that hold for everyone who works on this repository belong in a file of the repository." A search of the README for a rule file of the user (`grep -n -i 'rule file\|AGENTS.md' README.md`) gives 5 lines, none of them a file under the home. So the documents tell a person where a rule of the repository belongs and where a rule of hers in one project belongs, and are silent on the third case, a rule of hers in every project, for which the only road is outside the product. The empty list of `c` comes nearest and points the other way: "Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here."

**What follows from taking that road.** In `a` the sentence then reaches the model twice, once as a block line and once from the file (the README: "keep it in one place"), so the person has one more `mark_stale` to type in each project where she had said it. What she writes there is given whole in every request, outside the block's budget of 4,000 tokens.

**Against the statement.** The case of the first finding, seen from the means: the only retrieval that returns a personal preference in a second project is the harness's own reading of a file, which records no author, no reader and no scope. And one cell row in which a sentence about one person became a line of another person's block: means 3, the road that the README gives for sharing a rule, used here by a person who wanted her own preference to reach further. She took the name out herself, so it is not silent for her; for tovik it is, since nothing in his block, his list (`block, the project's:`) or his search says who made the statement.

**What I would change.**

1. In "A rule file beside memory", one sentence for the third case: a rule about yourself that should hold in every project belongs in your harness's own rule file for the user (Pi's `AGENTS.md` in its agent directory, OpenCode's in its configuration directory); Eidnara keeps no memory across projects, and a rule that stands there and in a project's memory reaches the model from both.
2. In "Scope and lifetime", behind "reaches the block of that project's sessions only": a pointer to that sentence.
3. In the README's road for sharing ("state it in a new session with the name taken out"): that this is for a rule of the project, and that a sentence about yourself then reads to every other person's agent as its own user's statement.

Limits: the scripted extractor quotes every marked sentence, so whether a real model would store "Never use emoji when you write to me" from a session with no name is not measured; OpenCode's rule file was read in the directory that the fixture's `OPENCODE_CONFIG_DIR` names, and a run with the file at `opencode/AGENTS.md` below it alone brought nothing into the request, so the path of a default install is not established here; means 5 ran in Pi alone; the tool mode was launched by the walk, in no harness.
