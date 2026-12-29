// search.ts: a root with search admitted; 240 memories, 20 corrected, 20 retired, caught up; stopped (pre);
// started, the projection rebuilt with the launcher's `search rebuild`, caught up again; stopped.
import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { isSearchLifecycleStatus, searchLifecycleStatus, waitForSearchAdmitted, waitForSearchCaughtUp } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host";
import { CATEGORIES, deliver, launch, log, mkRepo, mkRoot, OUT, openWire, R, start, stop, text, type Wire } from "./lib";

const NAME = "srch";
const COUNT = 240;
const GENERATOR = join(R, "ex-target/debug/examples/search_admission_records");
const root = mkRoot(NAME);
const host = { connectionFile: root.connectionFile, hostLog: () => "" };
start(root);
const records = join(root.base, "admission");
mkdirSync(records, { recursive: true });
const written = spawnSync(GENERATOR, [join(root.payload, "payload/model/gte-modernbert-base-f32/manifest.json"), records], { encoding: "utf8", env: root.env });
log("admission records", `exit ${written.status} ${written.stderr.slice(0, 300)}`);
const installed = launch(root, ["install-search-admission", join(records, "runtime-manifest.json"), join(records, "campaign-evidence.json")]);
log("install-search-admission", `exit ${installed.status} ${installed.stdout.slice(0, 200)} ${installed.stderr.slice(0, 300)}`);
if (installed.status !== 0) throw new Error("admission records were not installed");
const repos = [mkRepo(join(root.base, "pa")), mkRepo(join(root.base, "pb"))];
const wires: Wire[] = [await openWire(root, repos[0] as string, `h260-${NAME}-w0`), await openWire(root, repos[1] as string, `h260-${NAME}-w1`)];
await waitForSearchAdmitted(host, repos[0] as string, wires[0]?.sessionId as string, 180_000);
log("admitted", "search admission reads admitted");

const tally = { created: 0, corrected: 0, retired: 0, errors: 0 };
const rows: { i: number; workspace: string; id: string; corrected?: string; retired?: boolean }[] = [];
const good = (answer: string, what: string) => {
    if (/"outcome":"(applied|already applied)"/.test(answer)) return true;
    tally.errors += 1;
    log(`error ${what}`, answer.slice(0, 300));
    return false;
};
await Promise.all(
    wires.map(async (wire, w) => {
        for (let i = w; i < COUNT; i += 2) {
            const call = `call_${NAME}_${i}`;
            if (!good(await wire.memory("create", call, { category: CATEGORIES[i % CATEGORIES.length], content: text(NAME, i) }), `create ${i}`)) continue;
            tally.created += 1;
            rows.push({ i, workspace: wire.projectRoot, id: wire.objectId(call) });
        }
    }),
);
const caught = async (label: string) => {
    const status = await waitForSearchCaughtUp(host, repos[0] as string, wires[0]?.sessionId as string, 600_000);
    log(label, { record: status.record, progress: status.progress });
    return status;
};
await caught("caught up behind the writes");
for (const row of rows) {
    const wire = wires[row.i % 2] as Wire;
    if (row.i % 12 === 0) {
        const call = `call_${NAME}_${row.i}_fix`;
        if (good(await wire.memory("revise", call, { objectId: row.id, content: text(NAME, row.i, true) }), `revise ${row.i}`)) {
            tally.corrected += 1;
            row.corrected = wire.objectId(call);
        }
    } else if (row.i % 12 === 5) {
        if (good(await wire.memory("archive", `call_${NAME}_${row.i}_retire`, { objectId: row.id, reason: "h260 retired by the driver" }), `archive ${row.i}`)) {
            tally.retired += 1;
            row.retired = true;
        }
    }
}
const before = await caught("caught up behind the corrections and retirements");
for (const wire of wires) await wire.close();
await stop(root);
rows.sort((a, b) => a.i - b.i);
writeFileSync(join(OUT, "search-rebuild.manifest.json"), JSON.stringify({ workspaces: repos, tally, before, rows }));
deliver(root, "search-rebuild-pre", "search admission installed with the launcher's install-search-admission (fixture admission records for the payload's embedding bundle); memories written, corrected and retired through executeEidnaraMemory; search.lifecycle.status read current, admitted, lag 0; stopped; before the rebuild", { ...tally, status: before, manifest: join(OUT, "search-rebuild.manifest.json") });

start(root);
const session = "h260-srch-after";
await waitForSearchAdmitted(host, repos[0] as string, session, 180_000);
const settled = await waitForSearchCaughtUp(host, repos[0] as string, session, 600_000);
log("caught up behind the restart", { record: settled.record, progress: settled.progress });
const rebuild = launch(root, ["search", "rebuild"]);
log("search rebuild", `exit ${rebuild.status} ${rebuild.stdout.slice(0, 400)} ${rebuild.stderr.slice(0, 300)}`);
let after: unknown;
const deadline = Date.now() + 600_000;
while (Date.now() < deadline) {
    after = await searchLifecycleStatus(root.connectionFile, repos[0] as string, session);
    if (isSearchLifecycleStatus(after) && after.record.state === "current" && after.admission.state === "admitted" && after.progress.lag_commits === 0 && after.progress.rebuilds.completed > settled.progress.rebuilds.completed && JSON.stringify(after.record) !== JSON.stringify(settled.record)) break;
    await Bun.sleep(500);
}
log("caught up behind the rebuild", after);
await stop(root);
deliver(root, "search-rebuild", "the root of search-rebuild-pre started again, caught up; the launcher's `search rebuild` (search.lifecycle.rebuild); search.lifecycle.status polled until current, admitted, lag 0 and one more completed build under another record; stopped", { ...tally, rebuild: rebuild.stdout.slice(0, 400), status_before: settled, status_after: after, manifest: join(OUT, "search-rebuild.manifest.json") });
process.exit(0);
