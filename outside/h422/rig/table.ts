// table.ts (seat h422): the rows of the result table for a real-Pi walk, from its JSON lines: the cell, what was sent or
// typed, the answer's first words, and the two counts behind the step (the project's line of `eidnara projects`, and
// `eidnara-host workspace show`).
//   bun table.ts <walk.jsonl> <project dir>
const [file, project] = process.argv.slice(2);
const lines = require("node:fs").readFileSync(file, "utf8").trim().split("\n").map((l: string) => JSON.parse(l));
const short = (text: string, n: number) => (text.length > n ? `${text.slice(0, n)}...` : text);
for (const l of lines) {
    const line = String(l.projects.text).split("\n").find((x: string) => x.startsWith(`${project}  `)) ?? "";
    const stored = /memories stored: (\d+)/.exec(line)?.[1] ?? "no line";
    const waiting = /waiting: (.*)$/.exec(line)?.[1] ?? "";
    const shown = /"memories":(\d+)/.exec(String(l.projects.workspaceShow))?.[1] ?? "?";
    let act = "";
    if (l.call) act = `${l.call.action}${l.call.objectId ? ` ${String(l.call.objectId).slice(0, 10)}…` : ""}, toolCallId ${l.callId}`;
    else if (l.typed) act = `typed: ${l.typed.replace(/mem_([0-9a-f]{6})[0-9a-f]{26}/g, "mem_$1…")}`;
    else if (l.said) act = `typed sentence: ${l.said}`;
    let answer = String(l.answer ?? l.shown ?? l.threw ?? "").replace(/\n/g, " ").replace(/\|/g, "/");
    const outcome = /"outcome":"([^"]+)"/.exec(answer)?.[1];
    const id = /"objectId":"(mem_[0-9a-f]{6})/.exec(answer)?.[1];
    if (outcome) answer = `outcome ${outcome}${id ? `, ${id}…` : ""}`;
    else answer = short(answer.replace("## Eidnara Memory: ", "").replace("## Eidnara Memory  ", ""), 150);
    console.log(`| ${l.label} | ${act} | ${answer} | ${stored} | ${shown} | ${waiting} |`);
}
