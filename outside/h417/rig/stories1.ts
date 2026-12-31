// Seat h339: each row of the isolation set as a story of real sessions, and whether a person reaches it with what
// ships. [story, reach]. "operator": a person at a shell with the HOME and XDG_DATA_HOME of the daemon, who runs
// `eidnara daemon start`, `eidnara-host gateway --seed` (the README's test support, behind its marker file) and
// `eidnara-host workspace erase-record`. "tools": a registration of `eidnara-host gateway --tools '<bind>'` with
// `"versions":[1,2]`, as the README gives it for a harness with tool access alone.
export const STORIES1: Record<string, [string, string]> = {
    "1.1": ["alice and bob work under one data root, each with a home and a user file of their own. The operator wrote alice's note for herself (`--seed`, `author` alice, `own` true) into the workspace `acme`. alice registers tools for `acme` as `alice`, and her harness calls `memory_find`", "yes: seed and tools. No harness writes a note for one person into a workspace that maps no project; the seeding statement does"],
    "1.2": ["bob registers tools for `acme` as `bob`, and his harness looks for \"harbor\", then for \"pier\"", "yes"],
    "1.3": ["bob's harness calls `memory_read` with the key of alice's note, which he was given by hand", "yes"],
    "1.4": ["both harnesses read `provenance` of a Read under version 2", "yes, where the launch offers version 2"],
    "1.5": ["a workspace each: bob registers tools for `acme/bob`", "yes"],
    "1.6": ["bob wants his own and the shared memory in one harness", "in part: no tool sends a second Bind, so `already_bound` is met by nobody; two registrations are the way"],
    "1.7": ["the operator runs the seeding statement of alice's note a second time", "in part: a seeding statement has no host session to change"],
    "1.8": ["alice's user file says `\"principal\": \"alice\"`, bob's `\"principal\": \"bob\"`; one data root, one checkout `harbor`. alice types a rule in Pi; bob opens Pi there and sends a message; alice opens a second session. Then the same in OpenCode", "yes"],
    "1.9": ["bob has a data root of his own (`XDG_DATA_HOME`), writes alice's name into his user file and opens Pi at the same checkout path", "yes"],
    "1.10": ["alice types a rule and closes Pi while its reading for memory is under way; bob opens Pi in the checkout before she comes back; then she opens Pi again", "yes"],
    "1.11": ["bob opens alice's session of 1.10 by its file (`pi --session <file>`) under his own name and sends a message", "yes: he needs her file, or types her id as in 1.12"],
    "1.12": ["bob types `pi --session-id <alice's id>` in the checkout and sends a message. In OpenCode he opens alice's session from the list that the shared data root gives both, sends a message and deletes the session there", "yes; Pi's own deletion (the file, then `/eidnara-forget`) was not played for bob"],
    "1.13": ["bob, under his own data root and with alice's name, opens alice's session file of 1.10", "yes"],
    "1.14": ["bob, under his own data root and with alice's name, types `pi --session-id <alice's id>` and sends a message", "yes; the deletion was not played"],
    "1.15": ["two people whose names are `Jose` with a combining accent and `Jos\u00e9` composed: the operator writes a note for each (`author`, `own`) under one note name, and a server of tools reads as each; then each, named so in a user file, types a rule in Pi in one checkout and opens a later session", "yes"],
    "1.16": ["the same with `alice ` (a space at the end, as a JSON string holds it) and `alice`", "yes"],
    "1.17": ["the same with `Carol` and `carol`", "yes"],
    "1.18": ["the same with `\u043escar` (a Cyrillic first letter) and `oscar`", "yes"],
    "1.19": ["nora names no person; `source_capture.enabled` is true in her user file and in the file of the one who started the daemon. She says two messages in Pi, the second a rule, and the data root is searched with `grep -r -a`", "yes"],
    "1.20": ["nora deletes the session by the README's steps: Pi's file removed, then `/eidnara-forget` in another session of the checkout, answered `yes`", "yes"],
    "1.21": ["nora had said the first message in the same words in a second session of the checkout and in a session of another checkout", "yes"],
    "1.22": ["the operator erases the memory that came of the second message (`workspace erase-record --directory <checkout> --key <id>`), and the data root is searched again", "yes"],
};
