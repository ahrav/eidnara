// The prototype's drop where nothing waits under the name: what it writes. Every table of the two stores is counted
// before and behind `workspace drop-waiting --principal`, at a workspace that no statement maps and at an existing
// project, each with one record and no part waiting; the daemon is stopped for each count, so the stores' files are whole.
import { Database } from "bun:sqlite";
import { spawnSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { Gateway, scene, host, HOST, envOf, stop } from "./lib";

const s = scene("dw");
const stores = ["eidnara/context/store.db", "eidnara/context/kernel/kernel.sqlite"];
const counts = () => {
    const out: Record<string, number> = {};
    for (const file of stores) {
        const db = new Database(join(s.root, "data", file), { readonly: true });
        const tables = db.query("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name").all() as { name: string }[];
        for (const { name } of tables) {
            try {
                out[`${file.split("/").pop()}:${name}`] = (db.query(`SELECT COUNT(*) AS n FROM "${name}"`).get() as { n: number }).n;
            } catch {
                out[`${file.split("/").pop()}:${name}`] = -1;
            }
        }
        db.close();
    }
    return out;
};
const start = () => {
    const started = spawnSync(HOST, ["start"], { env: envOf(s.root), stdio: ["ignore", "pipe", "pipe"] });
    if (!started.stdout.toString().includes('"state":"running"')) throw new Error(started.stdout.toString() + started.stderr.toString());
};
const rows: Record<string, unknown> = {};
let running = true;
try {
    const project = join(s.root, "north", "app");
    mkdirSync(join(project, ".git"), { recursive: true });
    const g = new Gateway(s, "mirel");
    await g.bind("ward", "mirel", "s-1");
    await g.write("w-1", { put: { content: { category: "FACT", summary: "The ward has twelve beds zqm05.", rationale: "" } } });
    await g.end();
    const m = new Gateway(s, "mirel-mapped");
    await m.bind("ward", "mirel", "s-1", { directory: project, existing_project: true });
    await m.write("w-1", { put: { content: { category: "FACT", summary: "The north app ships on Mondays zqn05.", rationale: "" } } });
    await m.end();
    stop(s);
    running = false;
    const before = counts();
    start();
    running = true;
    rows.drop_unmapped = host(s, ["workspace", "drop-waiting", "--workspace", "ward", "--principal", "mirel"]).out.trim();
    rows.drop_mapped = host(s, ["workspace", "drop-waiting", "--workspace", "ward", "--directory", project, "--principal", "mirel"]).out.trim();
    stop(s);
    running = false;
    const after = counts();
    // The control: the same start and stop with no drop between.
    start();
    running = true;
    stop(s);
    running = false;
    const control = counts();
    const diff = (a: Record<string, number>, b: Record<string, number>) => Object.keys({ ...a, ...b }).filter((k) => a[k] !== b[k]).map((k) => `${k}: ${a[k]} -> ${b[k]}`);
    rows.tables_counted = Object.keys(before).length;
    rows.tables_whose_count_changed_across_the_two_drops = diff(before, after);
    rows.tables_whose_count_changed_across_a_start_and_stop_alone = diff(after, control);
} finally {
    if (running) stop(s);
}
console.log(JSON.stringify(rows, null, 1));
