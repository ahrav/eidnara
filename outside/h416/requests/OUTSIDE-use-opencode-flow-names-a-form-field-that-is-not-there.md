OUTSIDE use: OpenCode's issue flow sends the person to a "Diagnostics field" and a template `bug_report.yml` that the repository does not have

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h416 (use, ergonomics; O5.3), build `origin/main` at `3081c94d76841f24ae4b29fe88f2b1def6593ce0`, host x86_64, OpenCode 1.19.6 as `opencode serve` through the repository's runner. Seen in each of three runs (`outside/h416/records/oc1`, `oc2`, `oc3`, and `ocp1` to `ocp3`, on `eid-outside/eid-1/outside-h416-ergonomics`).

**What I did.** After two real OpenCode sessions, `eidnara doctor --issue --harness opencode` at a pseudo terminal; at "Post it?" I pressed Enter, which is a no.

`cd packages/e2e-tests && H416_SCRATCH=<dir> TMPDIR=<dir>/t-oc H416_NAME=oc1 H416_SESSIONS=plain,paused bun outside-h416/walk-oc.ts`

**What I saw, word for word** (`oc1/doctor-one.screen.txt`, its last lines):

```
●  Open this URL and paste the contents of <TMPDIR>/eidnara-issue-20261231-082402.md into the Diagnostics field:
●  https://github.com/ahrav/eidnara/issues/new?title=The%20agent%20lost%20the%20plan%20after%20a%20fold&template=bug_report.yml
└  Issue report ready
```

**What the repository holds.** No issue template: `git ls-files | grep -i -e issue_template -e bug_report` prints nothing at this commit, `.github` holds `workflows` alone (`gh api 'repos/ahrav/eidnara/contents/.github?ref=main' --jq '.[].name'` prints `workflows`), and the account has no `.github` repository to give a default one (`gh api repos/ahrav/.github` answers 404). The repository is public and takes issues (`has_issues: true`). So the address opens GitHub's plain form, a title and one body, and the person looks there for a field named "Diagnostics" that no form has. The only other place of the name `bug_report.yml` in the tree is the address itself in `packages/cli/src/commands/doctor-opencode.ts` (line 323) and its test.

Pi's flow says "Open https://github.com/ahrav/eidnara/issues/new and attach <the file>", which names nothing that is not there.

**The documents.** `packages/cli/README.md`: "For OpenCode without such a `gh`, a yes opens GitHub's form in the browser and posts nothing by itself." That holds as far as I went (I gave no yes; with none, the address is printed and nothing is opened). The sentence on the screen is the one that a run contradicts.

**What I would change.** One of two: the repository gets `.github/ISSUE_TEMPLATE/bug_report.yml` with a field of that label, which is the form the words were written for; or the line says what Pi's says ("paste the contents of the file into the issue's text"), and the address drops `template=bug_report.yml`. The second is a change of two strings and of the two addresses in `doctor-opencode.test.ts`.

**Limits.** I did not open the address in a browser: the repository's files and GitHub's answers above are what I read. Whether a form of that name is planned I cannot see from the tree; `docs/ROADMAP.md` does not name one (`grep -n -i 'issue template\|bug_report' docs/ROADMAP.md` prints nothing).
