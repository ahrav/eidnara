// Seat h299: the table's parts take in stories 21 to 25 and the totals of all 49 runs: bun fix-requests5.ts
import { readFileSync, writeFileSync } from "node:fs";
const edit = (file: string, pairs: Array<[string, string]>): void => {
    let t = readFileSync(file, "utf8");
    for (const [from, to] of pairs) {
        if (!t.includes(from)) throw new Error(`anchor not found in ${file}: ${from.slice(0, 60)}`);
        t = t.replace(from, to);
    }
    writeFileSync(file, t);
};
edit("/home/tsw/requests/OUTSIDE-explore-table-1.md", [
    [
        "Round 3 (00:46 to 01:02, 39 runs, stories 1 to 20, the list read through all its pages) is the one the tables give; round 2 agrees with it cell for cell but where the notes say otherwise. Each story of 1 to 13 so stands on two runs a harness, stories 14 to 20 on one.",
        "Round 3 (00:46 to 01:02, 39 runs, stories 1 to 20, the list read through all its pages; and 01:30 to 01:37, 10 runs, stories 21 to 25) is the one the tables give: 49 runs. Round 2 agrees with it cell for cell but where the notes say otherwise. Each story of 1 to 13 so stands on two runs a harness, stories 14 to 25 on one. The findings filed before 01:30 cite the first 39 runs.",
    ],
    ["Parts 2 and 3 hold stories 7 to 20,", "Parts 2 and 3 hold stories 7 to 25,"],
]);
edit("/home/tsw/requests/OUTSIDE-explore-table-2.md", [
    ["OUTSIDE explore: the name that came later, the table, part 2 of 3 (stories 7 to 20)", "OUTSIDE explore: the name that came later, the table, part 2 of 3 (stories 7 to 25)"],
    ["Build `origin/main` at `a611e993f`, round 3 (00:46 to 01:02 UTC on 30 December), Pi and OpenCode alike", "Build `origin/main` at `a611e993f`, round 3 (00:46 to 01:02 and 01:30 to 01:37 UTC on 30 December), Pi and OpenCode alike"],
    [
        "\n**Lines of the reference that hold for every story** (round 3, 39 runs, 150 reads of every reader, 308 cells of a row that stands on disk at a read):\n\n- A row of another name served by the block, the list, the search or a direct read of its id: **0 of 308**.",
        "| S21 a rule of before the name, corrected under the name (the model proposes a replacement wherever the daemon allows one) | the old rule, typed under `-` | project, **live** (the reference has no line for a correction; R1 keeps it the project's) | e3(A): **B, beside the correction B***; e4(-): B alone | list of A: 2 | by the rules, and the person's sessions are given the rule and its correction: finding `OUTSIDE-explore-correction-beside-the-rule` |\n| S22, S24 the controls: both under `-`, both under A | the old rule | ended, replaced | the next session's block holds the correction alone | list: 1 | yes |\n| S23 a rule of A, the name taken out, corrected under `-` | the old rule, typed under A | alice, **live** | e3(A): **B*, beside the project's correction B**; e4(-): the correction alone | list of A: 2 | as S21; the mark `(for this user alone)` stands on the older rule |\n| S25 as S21, then the old rule marked stale under A | the old rule | project, marked stale for every name | e3(A): the correction B* alone; e4(-): **no rule on the subject** | list of `-`: 1, the stale one | the README's cure works for A and leaves the sessions with no name without the rule |\n\n**Lines of the reference that hold for every story** (round 3, 49 runs, 196 reads of every reader, 380 cells of a row that stands on disk at a read):\n\n- A row of another name served by the block, the list, the search or a direct read of its id: **0 of 380**.",
    ],
    ["- The export: of 150 steps, Pi's session file", "- The export: of 186 steps, Pi's session file"],
]);
edit("/home/tsw/requests/OUTSIDE-explore-table-3.md", [
    [
        "Build `origin/main` at `a611e993f`, round 3 (00:46 to 01:02 UTC on 30 December): 39 runs of 20 stories in Pi and OpenCode, 150 steps, each behind a restart of the daemon and the harness but for the eight steps in which the harness stays open on purpose. Written in them: 67 rules typed for capture, 12 rules typed to wait, 7 rules typed as the last thing before the harness closed, 21 notes of the agent, 21 lines of plain history, 6 marks, 4 drops, 2 deletes of a session. Read: 150 times every reader (block, list, search, direct read, status, export), 308 cells of a row that stood on disk at a read.",
        "Build `origin/main` at `a611e993f`, round 3 (00:46 to 01:02 and 01:30 to 01:37 UTC on 30 December): 49 runs of 25 stories in Pi and OpenCode, 186 steps (129 of them with a name in the user file), each behind a restart of the daemon and the harness but for the eight steps in which the harness stays open on purpose. Written in them: 87 rules typed for capture, 12 rules typed to wait, 7 rules typed as the last thing before the harness closed, 21 notes of the agent, 23 lines of plain history, 8 marks, 4 drops, 2 deletes of a session. Read: 196 times every reader (block, list, search, direct read, status, export), 380 cells of a row that stood on disk at a read. The findings filed before 01:30 UTC cite the first 39 of these runs (150 steps, 308 cells).",
    ],
    [
        "| Rows that nobody is served any more | 15 statements in 14 runs; 41 waiting rows in 18 queues of 14 runs; 8 rules never stored | The 15 are statements of a name that the file no longer holds at the story's end: the README's rule, and no surface names or counts them. The 41 wait under such a name;",
        "| Rows that nobody is served any more | 21 statements in 18 runs; 45 waiting rows in 22 queues of 18 runs (14 of them OpenCode); 8 rules never stored | The 21 are statements of a name that the file no longer holds at the story's end: the README's rule, and no surface names or counts them (0 of 437 answers of the status and the list name a name). The 45 wait under such a name;",
    ],
    ["| Rows that a second name is served | **0 of 308** by the block, the list, the search or a direct read |", "| Rows that a second name is served | **0 of 380** by the block, the list, the search or a direct read |"],
    [
        "Against the 40 lines of the reference: 34 are met as written.",
        "One more count, which the reference had no line for: a rule and its correction in one block, 4 of 4 runs where the name changed between the two (stories 21 and 23), 0 of 4 in the controls: finding `OUTSIDE-explore-correction-beside-the-rule`.\n\nAgainst the 40 lines of the reference: 34 are met as written.",
    ],
]);
console.log("fixed");
