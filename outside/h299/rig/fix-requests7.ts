// Seat h299: the second pass of stories 14 to 25 in the filed requests and the rig's README: bun fix-requests7.ts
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
        "Each story of 1 to 13 so stands on two runs a harness, stories 14 to 25 on one. The findings filed before 01:30 cite the first 39 runs.",
        "Each story of 1 to 13 so stands on two runs a harness. Stories 14 to 18 and 21 to 25 were run a second time at 01:51 to 02:00 (20 runs, `out/*-r.json`, held against the first by `rig/repeat.ts`): 56 of 56 lines of owner and readers the same, once two OpenCode runs that lost their first capture to the load were made again alone. Stories 19 and 20 stand on one run. The findings filed before 01:30 cite the first 39 runs.",
    ],
]);
edit("/home/tsw/requests/OUTSIDE-explore-table-3.md", [
    [
        "Stories 1 to 13 ran twice a harness (rounds 2 and 3), stories 14 to 20 once.",
        "Stories 1 to 13 ran twice a harness (rounds 2 and 3), stories 14 to 18 and 21 to 25 twice as well (a second pass at 01:51 to 02:00 UTC, 56 of 56 lines the same), stories 19 and 20 once.",
    ],
    [
        "one run (`s04-oc`) lost its first capture to that load and was run again alone.",
        "four OpenCode runs (`s04-oc`, `s21-oc`, and `s16-oc`, `s23-oc` of the second pass) lost their first capture to that load and were run again alone; the first of each is kept under `out-batch3-loaded/`, and each of them shows the second finding by itself: a rule still waiting when the step ended stayed unread under the next name.",
    ],
    [
        "a rule and its correction in one block, 4 of 4 runs where the name changed between the two (stories 21 and 23), 0 of 4 in the controls:",
        "a rule and its correction in one block, 8 of 8 runs over two passes where the name changed between the two (stories 21 and 23), 0 of 8 in the controls:",
    ],
]);
edit("/home/tsw/requests/OUTSIDE-explore-correction-beside-the-rule.md", [
    [
        "The count: 4 of 4 runs of s21 and s23 (2 stories, 2 harnesses) end with the rule and its correction in one block; 4 of 4 runs of the controls end with the correction alone.",
        "The count: 4 of 4 runs of s21 and s23 (2 stories, 2 harnesses) end with the rule and its correction in one block; 4 of 4 runs of the controls end with the correction alone. A second pass at 01:51 to 02:00 UTC gave the same, 8 of 8 and 8 of 8 in all (`out/s2*-r.json`); the order of the two lines in the block differs from run to run.",
    ],
    [
        "One host, one run a story and harness (s21 in OpenCode twice).",
        "One host, two runs a story and harness.",
    ],
]);
edit("/home/tsw/requests/OUTSIDE-explore-waits-under-the-old-name.md", [
    [
        "Status answers of a session under the new name that said a word of them: 0.",
        "Status answers of a session under the new name that said a word of them: 0. Four more OpenCode runs show the same with nothing switched off and no hurry to close: under the load of ten to thirty daemons starting at once the extraction had not run within 30 s, the step ended, and the rule stayed unread under the next name (`outside/h299/out-batch3-loaded/`: `s04-oc`, `s21-oc`, `s16-oc-r`, `s23-oc-r`; each was run again alone for the table).",
    ],
]);
edit("/home/tsw/requests/OUTSIDE-explore-no-reader-names-the-name.md", [
    [
        "One host, a scripted model, stories 7 and 8 run twice and 15 to 17 once a harness.",
        "One host, a scripted model, stories 7 and 8 and 15 to 17 run twice a harness.",
    ],
]);
const draft = "/home/tsw/research/outside/h299/result-draft.md";
edit(draft, [
    [
        "(49 runs, 186 steps, a restart of the daemon and the harness between them, 196 reads of every reader, 380 cells held against a reference of forty lines written by hand first)",
        "(49 runs, 186 steps, a restart of the daemon and the harness between them, 196 reads of every reader, 380 cells held against a reference of forty lines written by hand first; stories 1 to 18 and 21 to 25 a second time, the same cell for cell)",
    ],
    ["side by side (4 of 4 runs, 0 of 4 in the controls;", "side by side (8 of 8 runs over two passes, 0 of 8 in the controls;"],
    ["stories 1 to 13 twice a harness, 14 to 25 once;", "stories 1 to 18 and 21 to 25 twice a harness, 19 and 20 once;"],
    [
        "- Round 1 is not counted (a fault of the rig's extractor); two runs that lost their first capture to the load of 29 daemons starting at once were run again alone, and the first of each is kept beside the records.",
        "- Round 1 is not counted (a fault of the rig's extractor); four OpenCode runs that lost their first capture to the load of ten to thirty daemons starting at once were run again alone, and the first of each is kept beside the records.",
    ],
]);
const readme = "/data/tsw/tmp/h299.VbNU/rig/README.md";
edit(readme, [
    [
        "  with `table-round3.txt` and `check-round3.txt`;",
        "  with `table-round3.txt` and `check-round3.txt`, and the second pass of stories 14 to 18 and 21 to 25 (`*-r.json`,\n  01:51 to 02:00 UTC, held against the first by `rig/repeat.ts`);",
    ],
    ["first capture to the load of the round and were run again alone;", "first capture to the load of the round and were run again alone (four runs);"],
]);
console.log("fixed");
