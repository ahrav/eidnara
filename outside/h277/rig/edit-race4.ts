// The new session's block is read from its first request that is the conversation itself: once the project's rules
// outgrow the block, the product sends a sorting request first ("You sort statements that a user made ..."), which the
// scripted model answers as a conversation and which holds no block.
import { readFileSync, writeFileSync } from "node:fs";
for (const [file, from, to] of [
    ["/data/tsw/tmp/h277.Cm7obu/rig/race.ts", `const first = peerRows(label, labelFrom).filter((r) => r.caller === "conversation").at(0);`, `const first = peerRows(label, labelFrom).filter((r) => r.caller === "conversation" && !JSON.stringify(r.body ?? r.cut ?? "").includes("You sort statements that a user made")).at(0);`],
    ["/data/tsw/tmp/h277.Cm7obu/rig/fix-block.ts", `const first = rows.filter((r: { caller: string; at: string }) => r.caller === "conversation" && r.at > record.began).at(0);`, `const first = rows.filter((r: { caller: string; at: string; body?: unknown; cut?: unknown }) => r.caller === "conversation" && r.at > record.began && !JSON.stringify(r.body ?? r.cut ?? "").includes("You sort statements that a user made")).at(0);`],
] as const) {
    let t = readFileSync(file, "utf8");
    if (!t.includes(from)) throw new Error(`not found in ${file}`);
    t = t.replace(from, to);
    writeFileSync(file, t);
}
console.log("changed");
