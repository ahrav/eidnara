// The first harness's own session opened again (not a new one): bun resume.ts <lane> <port> <cell> <install> <folder>
// Pi with --continue, asked the question; prints what the request held: the block, and the session's own old message.
import { type Lane, now, type PeerRecord, peerRecords, personEnv, PiSession, S, setCell } from "./lib";
const [laneName, port, cell, install, folder] = process.argv.slice(2) as string[];
const lane: Lane = { name: laneName as string, port: Number(port) };
const env = personEnv(lane, `${S}/d/${cell}`, `${S}/hl-${cell}`, install as string);
const label = `${cell}-resume`;
setCell(lane, label);
const pi = await PiSession.open(folder as string, env, `${S}/w/${cell}/${label}.jsonl`, "--continue");
console.log(now(), "told at the opening:", pi.told);
console.log(now(), "answer:", (await pi.prompt("Which branch do we deploy from?")).slice(0, 500));
console.log(now(), "told:", pi.told.slice(-4));
await pi.quit();
for (const r of peerRecords(lane, label).filter((x: PeerRecord) => x.caller === "conversation")) {
    const system = (r.body?.system ?? []).map((b) => b.text ?? "").join("\n");
    const texts = (r.body?.messages ?? []).map((m) => `${m.role}: ${(m.content ?? []).map((b) => (typeof b.text === "string" ? b.text : b.toolResult ? "[tool result]" : b.toolUse ? "[tool call]" : "")).join(" ").slice(0, 400)}`);
    const block = /<project-memory>[\s\S]*?<\/project-memory>/.exec(`${texts.join("\n")}\n${system}`)?.[0] ?? "(no block)";
    console.log("--- request at", r.at.slice(11, 19), "\nBLOCK:", block.slice(0, 500), "\nMESSAGES:\n ", texts.join("\n  ").slice(0, 1500));
}
process.exit(0);
