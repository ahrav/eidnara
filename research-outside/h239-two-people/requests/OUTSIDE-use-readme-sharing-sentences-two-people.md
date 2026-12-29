OUTSIDE use: the README's sentences for two people are in eight places, use "account" for two things, and no place says what two people on one data root share or that two accounts of one machine share nothing

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h239 (use, usability). The README of the default branch at `823552134` (1,755 lines), read beside a walk of two people on one machine (the build, the people and the runs: `OUTSIDE-use-table-1.md`, `OUTSIDE-use-table-2.md`).

**1. "Account" names two things.** Line 226: "The store belongs to one account and tells people apart only by a name that each sets … Give each person an `XDG_DATA_HOME` of their own": here an account is a login of the machine. Lines 630-650: "what you typed under the first account and what still waits can be sent with the second one: Eidnara does not keep two accounts apart in one project folder … Two accounts that must not see each other's text need a store each: open the harness with another `XDG_DATA_HOME` for each": here an account is a sign-in at a model provider. A person with two logins of one machine who reads the second sentence takes it that two logins share a store until each sets `XDG_DATA_HOME`. They do not: each login has its own `~/.local/share`, and in the walk two people with a data root each saw nothing of each other on 9 of 9 surfaces (arrangement 1).

**2. No sentence says what another login of the machine can read or join.** By mode, nothing of the product's: every directory it makes under the data root is 0700 and every file 0600, the plugins' logs are 0600 under `$TMPDIR/eidnara-<uid>` (0700) (`runs/modes.txt` on the seat's branch). By code, a second login can neither start on nor join the first one's data root: the root and the connection file's directory must be the caller's own (`crates/host-runtime/src/data_root.rs`, `connection_file.rs:273`). The README states that rule only for the contract release's pinned build (lines 824-832), and gives a mode only for a data home that is moved (lines 292 and 303). What the product does not own is open: OpenCode's `opencode.db` under the data home is 0644 and holds "Eidnara's extraction prompts, including your message and any memories it was compared with" (README lines 1286-1288), and Pi's session files are 0644.

**3. What two people on one data root share is spread over eight places, and four things have no sentence.** What the walk showed shared, and where the README says it:

| Shared on one data root (run) | README |
|---|---|
| Rules under no name: block, search, list of everyone in the folder | 226-228 |
| The other's rules inside one's own capture request to the model | 198-200, as "of all your sessions there" |
| After naming: the sentences captured before, and what the agent writes | 1433-1435 |
| Waiting messages: one person's `drop-waiting all` drops everyone's (no name set) | 606-607, as "all projects of the harness" |
| `delete-memory` takes every name's statements | 1371-1372 |
| A named statement cannot be erased alone | 1364 |
| Whose user file the daemon follows, and whose keys | 308-309, 1404-1411 |
| OpenCode's sessions and sign-in (one `opencode.db`: each lists and exports the other's sessions) | 299-300 and 650, for moving a data home; not for sharing one |
| A session id chosen with `pi --session-id`: the second person is refused or goes on in the first one's session | none for people (579-580 for organizations, in the pinned build's section) |
| The counts: `eidnara daemon status`, a note's number, the dialog of `drop-waiting all` | none |
| The sixteen terminals a daemon serves (line 267) are for both | none |
| The daemon's log names each person's user file with its path | none |

A person who shares a data root on purpose (one login for a team's build machine, one volume for two containers, `host.connection_file` for two homes) meets the first sentence at line 226 and the last at line 1440.

**The count.** Places of the README a person must find to know what is shared: 8 (lines 198, 226, 299, 606, 648, 1364, 1371, 1404-1440). Shared things with no sentence: 4 of 12. Lines that use "account" for a login: 2 (226, 228); for a provider's sign-in or an AWS account: 6 (631, 648, 659, 675, 1675, 1682).

**What I would change.** A short section "Two people on one machine", linked from line 226: (a) two logins: each has a data root of its own, and another login can neither read the product's files nor join its daemon; what the harness itself keeps readable (OpenCode's database, Pi's sessions) goes by the home directory's mode; (b) two people on one data root: the table above as a list, first without names, then with a `principal` each, with the three acts that take the other person's memory (`drop-waiting all`, `erase-record` by id, `delete-memory`); (c) "login" where the machine's account is meant and "provider account" or "sign-in" where the model's is.

Evidence: the README's lines as cited; the runs behind the left column in the two table requests and in the seat's other findings.
