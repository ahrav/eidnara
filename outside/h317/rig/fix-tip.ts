// One-time edit of the seat's requests: the third walk, on a build of the default branch's tip, added to each.
import { readFileSync, writeFileSync } from "node:fs";
const dir = "/home/tsw/requests/";
const edit = (name: string, pairs: Array<[string, string]>): void => {
    let s = readFileSync(dir + name, "utf8");
    for (const [a, b] of pairs) {
        if (!s.includes(a)) throw new Error(`${name}: not found: ${a.slice(0, 70)}`);
        s = s.replace(a, b);
    }
    writeFileSync(dir + name, s);
};
const TIP = "A third walk, on a build of `origin/main` `3a878c455` installed over the release by the README's update steps (hal loses, ivy stays; `rig/walk.sh`, 06:17 to 06:21 UTC; `out/console.log` from the line `=== the walk on a build of origin/main`)";
edit("OUTSIDE-use-table-3-what-stays.md", [
    ["**The bytes of each place, as ben's sessions had them.**", `${TIP}, gave fay's numbers at every row, in Pi and in OpenCode: 4 and 4 at noon, 4 and 4 behind the first take-back, 11 and 11 behind the fold that was at work, 17 and 13 behind the last take-back, 13 and 11 one fold later, 13 and 11 in the session opened again, 1 and 1 in a new session (\`out/32-tip-walk-counts.txt\`).\n\n**The bytes of each place, as ben's sessions had them.**`],
    ["In the two walks the eight sessions were told ten lines in all", "In the first two walks the eight sessions were told ten lines in all"],
    ["**Limits.** Two walks on one host, the second a script of the first with the same made-up records;", "**Limits.** Three walks on one host, the second and the third a script of the first with the same made-up records;"],
]);
edit("OUTSIDE-use-pi-session-reads-on-behind-taking-out.md", [
    ["**What the sentence leaves the reader to believe, and what is so.**", `9. ${TIP}, gave the same again: \`kill -TERM 185027 185861\` at 06:20:12.879, then Pi's call answered \`content\` under \`call-1\` from a gateway 6 seconds old and OpenCode's \`Not connected\`; \`eidnara daemon stop\` at 06:20:26.766 and \`start\` at 06:20:27.834, then hal's Pi answered \`unavailable\` once and \`content\` again from a gateway 0 seconds old, and ivy's OpenCode had lost the two tools.\n\n**What the sentence leaves the reader to believe, and what is so.**`],
    ["**Limits.** Two runs of each step in the harnesses' RPC and server modes,", "**Limits.** Three runs of each step in the harnesses' RPC and server modes, two on the release and one on the default branch's tip,"],
]);
edit("OUTSIDE-use-nobody-is-told.md", [
    ["OUTSIDE use: at twenty-two take-backs in two walks no person was told anything", "OUTSIDE use: at twenty-nine take-backs in three walks no person was told anything"],
    ["Two walks: ben loses and cyd stays (05:12 to 05:30 UTC, typed step by step), fay loses and gus stays (05:51 to 05:59 UTC, `rig/walk.sh`); four sessions open in each.", "Three walks: ben loses and cyd stays (05:12 to 05:30 UTC, typed step by step), fay loses and gus stays (05:51 to 05:59 UTC, `rig/walk.sh`), and on a build of `origin/main` `3a878c455` hal loses and ivy stays (06:17 to 06:21 UTC, `rig/walk.sh`); four sessions open in each."],
    ["**The count.** Twenty-two acts that take something back: nine of a grant (`end` with a `source`: ben's at idle, twice in a turn in flight and at two folds at work; cyd's by mistake; fay's at idle and at two folds at work), five of a membership by a host (`end` of the binding: ben's at idle, in a turn and at two folds; fay's at idle), three removals of a tool-mode registration (ben's, fay's, and eve's in Pi's terminal), three ends of tool-mode servers by `kill -TERM`, and two stops of the team's daemon. The fourteen of a host are", "**The count.** Twenty-nine acts that take something back: twelve of a grant (`end` with a `source`: ben's at idle, twice in a turn in flight and at two folds at work; cyd's by mistake; fay's and hal's at idle and at two folds at work each), six of a membership by a host (`end` of the binding: ben's at idle, in a turn and at two folds; fay's and hal's at idle), four removals of a tool-mode registration (ben's, fay's, hal's, and eve's in Pi's terminal), four ends of tool-mode servers by `kill -TERM`, and three stops of the team's daemon. The eighteen of a host are"],
    ["The lines `told:` of the two walks in `out/console.log` (to 05:30 and from 05:51), less the context meter, are ten: eight answers to commands that were typed (`/eidnara-memory-mark`, `/mcp`, `/eidnara-status`) and two notices of a fold.", "The lines `told:` of the three walks in `out/console.log` (to 05:30, 05:51 to 05:59 and from 06:17), less the context meter, are thirteen: eleven answers to commands that were typed (`/eidnara-memory-mark`, `/mcp`, `/eidnara-status`) and two notices of a fold."],
    ["**Limits.** Two walks on one host;", "**Limits.** Three walks on one host, two on the release and one on the default branch's tip;"],
]);
edit("OUTSIDE-use-granted-text-stays-in-eidnaras-stores.md", [
    ["**Limits.** One walk on one host;", `A second walk on the release and a third on a build of \`origin/main\` \`3a878c455\`, each with two other people on fresh homes (\`rig/walk.sh\`), gave the same shape: 4 of the words in the request behind the first take-back, 11 behind the fold that was at work, 13 (Pi) and 11 (OpenCode) one fold behind the last take-back, 1 in a new session (\`OUTSIDE-use-table-3-what-stays\`).\n\n**Limits.** Three walks on one host, the counts of this request from the first;`],
]);
edit("OUTSIDE-use-take-back-has-no-place.md", [
    ["**Limits.** One run, each cell once, on one host;", "**Limits.** The cells above are of the first walk; a second walk on the release and a third on a build of `origin/main` `3a878c455` repeated the take-backs of points 3 and 5's first half with the same answers. One host;"],
]);
edit("OUTSIDE-use-table-1-the-grant.md", [
    ["one walk, each cell once; a second walk with two other people is in part 3.", "one walk, each cell once; a second walk on the release and a third on a build of `origin/main` `3a878c455`, each with two other people, repeated the rows of the idle moment and of the fold at work with the same answers, and their counts are in part 3."],
]);
edit("OUTSIDE-use-table-2-the-membership.md", [
    ["**Limits.** As in part 1.", "**Limits.** As in part 1. The rows of the tool mode (idle, a turn in flight, the daemon stopped and started) and the host's idle row were walked three times, twice on the release and once on a build of `origin/main` `3a878c455`, with the same answers; the other rows once."],
]);
edit("OUTSIDE-use-sentences-held-against-the-runs.md", [
    ["\"Stands\" means that the run did what the sentence says, once, on this host.", "\"Stands\" means that the run did what the sentence says on this host; rows 2, 3, 9, 15 and 18 were run three times, the third on a build of `origin/main` `3a878c455`, the others once."],
]);
console.log("edited");
