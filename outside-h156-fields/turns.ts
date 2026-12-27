// A session of N turns as a harness sends them: each pass's window is the whole conversation so far, each turn a new
// typed line and a new answer. Prints each pass's time and the tip its memory read answered at.
// argv: <harness> <turns> [quiet]
import { now, open, stats } from "./lib";
const harness = process.argv[2] ?? "pi";
const turns = Number(process.argv[3] ?? 10);
const quiet = process.argv[4] === "quiet";
const stamp = Date.now();
const s = await open(harness, `h156-turns-${harness}-${stamp}`);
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
const times: number[] = [];
const tips: number[] = [];
for (let turn = 0; turn < turns; turn++) {
    push("user", `Turn ${turn} of run ${stamp}: please look at step ${turn} of the plan and say what is left.`);
    const t0 = now();
    const r = await s.call({ kind: "transform", boundary: null, base_revision: `${s.session}-t${turn}`,
        serializer_profile: pi ? "pi" : "opencode-aisdk", render_config: "h156", native_messages: window });
    const ms = now() - t0;
    if (r.status !== "ok") throw new Error(JSON.stringify(r).slice(0, 300));
    times.push(ms);
    tips.push(r.project_memory?.known_as_of);
    if (!quiet) console.log(turn, r.action, ms.toFixed(1), "known_as_of", r.project_memory?.known_as_of);
    push("assistant", `Step ${turn} of run ${stamp} is done; the next step is open.`);
}
const st = stats(times);
console.log(JSON.stringify({ harness, turns, first_turn_ms: +times[0].toFixed(1), later_turns_ms: stats(times.slice(1)),
    all_ms: times.map((t) => +t.toFixed(1)), tip_first: tips[0], tip_last: tips[tips.length - 1], min: st.min, max: st.max }));
await s.close();
process.exit(0);
