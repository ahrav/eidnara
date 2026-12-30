// Exploration: the call sequence of one fold and one eviction in an in-process Pi session over the real fixture daemon.
import { join } from "node:path";
import {
    buildBinaries,
    openPiSession,
    pluginModules,
    startFixture,
    textOf,
} from "../src/pi-runner/rust-fixture";

type Json = Record<string, unknown>;
const EVICTING = { compaction: { enabled: true, keepRecentTokens: 1 } };
const short = (value: unknown, n = 160) => {
    const text = typeof value === "string" ? value : JSON.stringify(value);
    return text === undefined ? "undefined" : text.length > n ? `${text.slice(0, n)}…(${text.length})` : text;
};

const binaries = await buildBinaries();
const f = await startFixture(binaries, ["pi-x"]);
const { transport } = await pluginModules();
const original = transport.HostModuleTransport.prototype.call;
let n = 0;
transport.HostModuleTransport.prototype.call = async function recorded(this: unknown, args: { method: string; body: Json }) {
    const k = ++n;
    const b = args.body ?? {};
    const rows = (b.native_messages as { id: string }[] | undefined)?.map((r) => r.id);
    console.log(`#${k} -> ${args.method} boundary=${short(b.boundary)} base=${short(b.base_revision, 12)} prev=${short(b.previous_output_revision, 12)} rows=${rows ? `${rows.length}[${rows[0]}..${rows.at(-1)}]` : "-"} keys=${Object.keys(b).filter((key) => key !== "native_messages").join(",").slice(0, 300)}`);
    try {
        const answer = (await original.call(this, args)) as Json;
        const { operations, ...rest } = answer ?? {};
        console.log(`#${k} <- ${short(rest, 900)} ops=${short((operations as Json[] | undefined)?.map((op) => (op.op === "keep" ? `keep:${op.source}:${op.start}+${op.count}` : `insert:${(op.values as unknown[]).length}`)))}`);
        return answer;
    } catch (error) {
        console.log(`#${k} !! ${String(error)}`);
        throw error;
    }
};
const run = await openPiSession(f.root, f.stack, "pi-x", join(f.root, "proj"), EVICTING);
const harness = run.harness as unknown as {
    session: { prompt(text: string): Promise<void> };
    sessionManager: { getEntries(): Json[]; getBranch(): Json[] };
    requests: { messages: unknown[] }[];
};
const status = async () =>
    (await f.stack.contextRequest(
        { project_root: join(f.root, "proj"), harness: "pi", session: "pi-x" },
        { method: "session.status", session_id: "pi-x", include_history_segments_after_seq: -1 },
    )) as Json;
try {
    for (const prompt of ["first", "second", "third"]) {
        console.log(`== prompt ${prompt}`);
        await harness.session.prompt(prompt);
        await Bun.sleep(300);
        const request = harness.requests.at(-1)?.messages ?? [];
        console.log(`request: ${request.length} messages; [0]=${short(textOf(request[0]), 200)}`);
        console.log(`request roles: ${request.map((m) => (m as Json).role).join(",")}`);
        const entries = harness.sessionManager.getEntries();
        console.log(`session entries: ${entries.length}; types tail: ${entries.slice(-6).map((e) => `${e.type}:${e.id}`).join(" ")}`);
        for (const entry of entries.filter((e) => e.type === "compaction"))
            console.log(`compaction entry: ${short({ ...entry, summary: short(entry.summary, 80) }, 500)}`);
        const s = await status();
        const { history_segments, ...rest } = s;
        console.log(`status: ${short(rest, 1500)}`);
        console.log(`segments: ${(history_segments as Json[]).length} first=${short((history_segments as Json[])[0], 400)}`);
    }
} finally {
    transport.HostModuleTransport.prototype.call = original;
    await run.close();
    await f.stack.stop();
}
