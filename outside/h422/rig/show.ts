// show.ts (seat h422): a walk's JSON lines as a page a person can read: the label, the answer, the operator's line, workspace show.
const lines = require("node:fs").readFileSync(process.argv[2], "utf8").trim().split("\n").map((l: string) => JSON.parse(l));
const cut = Number(process.argv[3] ?? 100000);
for (const l of lines) {
    const a = l.answer ?? l.shown ?? l.said ?? "";
    console.log(`## ${l.label}`);
    if (l.call) console.log(`  call: ${JSON.stringify(l.call)} toolCallId=${l.callId}`);
    if (l.typed) console.log(`  typed: ${l.typed}`);
    if (a) console.log(`  answer: ${String(a).replace(/\n/g, " | ").slice(0, cut)}`);
    if (l.threw) console.log(`  threw: ${String(l.threw).replace(/\n/g, " | ").slice(0, 300)}`);
    console.log(`  eidnara projects: ${l.projects.text.replace(/\n/g, " | ")}  [status ${l.projects.status}]`);
    console.log(`  workspace show: ${String(l.projects.workspaceShow).split("\n")[0]}`);
}
