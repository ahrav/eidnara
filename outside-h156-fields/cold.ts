// A session whose first request arrives while the daemon's kernel store still opens: does it get the project's memory
// later? One session, a pass at once, and further passes of the same session 3 s and 6 s later.
import { now, open } from "./lib";
const harness = process.argv[2] ?? "pi";
const s = await open(harness, `h156-cold-${harness}-${Date.now()}`);
const pi = harness === "pi";
const window: any[] = [];
let parent: string | null = null;
const push = (role: "user" | "assistant", text: string) => {
    const id = `${s.session}-m${window.length + 1}`;
    window.push(pi
        ? { type: "message", id, parentId: parent,
            message: role === "user" ? { role, content: text, timestamp: Date.now() }
                : { role, content: [{ type: "text", text }], usage: {}, stopReason: "stop", timestamp: Date.now() } }
        : { info: { id, sessionID: s.session, role }, parts: [{ type: "text", text }] });
    parent = id;
};
for (let turn = 0; turn < 3; turn++) {
    push("user", `Turn ${turn}: please say what is left of the plan.`);
    const t0 = now();
    const r = await s.call({ kind: "transform", boundary: null, base_revision: `${s.session}-t${turn}`,
        serializer_profile: pi ? "pi" : "opencode-aisdk", render_config: "h156", native_messages: window });
    const text = JSON.stringify(r.operations ?? "");
    const rows = (text.match(/mem_[0-9a-f]{32}: /g) ?? []).length;
    console.log(`turn ${turn}: ${r.action} ${(now() - t0).toFixed(0)} ms, block ${text.includes("<project-memory>") ? "present" : "absent"}, rows ${rows}, project_memory ${JSON.stringify(r.project_memory)}`);
    push("assistant", `Step ${turn} is done.`);
    if (turn < 2) await new Promise((resolve) => setTimeout(resolve, 3000));
}
await s.close();
process.exit(0);
