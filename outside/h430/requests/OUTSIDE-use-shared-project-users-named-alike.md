OUTSIDE use: in a project that two organizations share, a user's own note goes to the other organization's user of the same name, and no sentence names the principal among the names that must differ

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h430 (use, usability; for the source's statement O2.7), host x86_64, default branch at `d52946016b`, 31 December. Two of the owner's six cases meet here: "a shared project" and "identical names across organizations". I wrote them as one case file from the conformance crate's page and ran it as a second host's developer would.

**What I did.** `cases/c46/a-shared-project-and-equal-user-names.json` (8 steps): the workspaces `acme-shop` and `globex-shop` both map the directory `shop` as an existing project; acme's user, whom its host names `alice`, writes the project's plan and a note for herself (`"own": true`); globex's host binds `globex-shop` for its own user, whom it also names `alice`, under the same session name `s`, and that user sends the Find that acme's alice sent. The file expects of globex's alice what the set's probe 4.2 expects of bob: the plan, and not the other person's own note.

**What I saw.**

| command | answer, word for word |
| --- | --- |
| `run.sh own-c46-scripted-v2 scripted-v2 cases/c46` | `passed=false bound_versions=[2] cases=1 pass=0 fail=1`, `fail step=7 the answer holds 2 results, not 1` |
| `run.sh own-c46-dev dev cases/c46` (the tip's debug build) | `passed=false bound_versions=[2] cases=1 pass=0 fail=1`, `fail step=7 the answer holds 2 results, not 1` |
| `run.sh own-c46-tip-now tip cases/c46` (the build that the README's Install block makes at the tip) | `passed=false bound_versions=[2] cases=1 pass=0 fail=1`, `fail step=7 the answer holds 2 results, not 1` |

Count: 1 of 1 own note of acme's alice came back to globex's alice, on each provider. The control is `cases/c4/a-shared-project.json`, the same arrangement with the second user named `bob`: it passes on each (`own-c4-scripted-v2`, `own-c4-dev`, `own-all-tip`), and there bob's Read of alice's own key equals a Read of a key never written.

**What the documents say.** The answer follows from the contract: a principal is its name ("a record of scope `principal` is kept for one principal, and is found and read under a binding of that principal alone", section The principal's limit), and two workspaces that map one project reach one memory. So this is no fault of the build. The gap is in what the documents tell the person who sets the two hosts up:

- The README's sentence on what must differ (lines 785 to 787): "Within one data root the contract knows no organization: two hosts that bind one workspace id and map no project, or that map one project, which is the path of its root, reach one memory, and a harness's session id and an object id are names of the whole store. So the names that two organizations choose must differ there." It lists a workspace id, a project's path, a session id and an object id. It does not list a user's name.
- The contract's section Deployment has the same two bullets (a data root each; "two hosts that bind one workspace id with no statement, or whose statements map one existing project, reach one memory, whichever organization each acts for") and no word on the principal.
- A shared project is the one place where the two organizations are meant to reach one memory: the README gives it as "two memories, one under each root", and the set's probe 4.8 as a third data root in which a member of each organization starts a second gateway. In that third root nothing but the users' names keeps their own notes apart, and the names are each host's own choice.
- The one sentence that says it stands in the README's paragraph on the plugins' `principal` (line 1861): "The name is no password: whoever sets the same name is served the same statements." It is said of one person's configuration, not of two hosts.

**What the set holds.** None of the 87 probes of `crates/daemon/tests/portable_isolation/` binds two organizations' users of one name to a mapped project and asks for an own note: 4.2 and 4.9 name the users `alice` and `bob`, 4.8 puts `alice` and `bob` under the third root, and 6.1 (the one probe that sends a Bind "byte for byte") binds an unmapped workspace and looks for a note to the workspace. No published case file holds it either: `shared-case-2-in-a-repository` and `own-note` name two users.

**What it means for O2.7.** A case in which the statement is not met for a host that did what the organization sentences say: two organizations, one project that both work on, users named alike (`admin`, as probe 6.1 has it, is the likely one), and one user reads what the other's user kept for itself. The contract's answer is that the hosts' names must differ; no sentence tells them so for this name.

**What I would change.** (1) In the README's sentence and in the contract's Deployment bullet on one memory, name the principal: where two organizations reach one memory, also on purpose, a note kept for a principal is served to every binding of that name, so each host gives its users names that the other does not use (its organization ahead of the name, say). (2) A probe 4.10 in the set, `same` by that sentence, so that the table shows the answer. (3) The case file above, with the expectation turned to what the contract says, in the published set. I changed no document and no test.

**Limits.** One host; one run on each of three providers. Seeded notes with `author` and `own` through the suite's setup statements, since the tip's gateway lists no `write`. Not run under a third data root of a real deployment: the arrangement inside it is the one the case file states.
