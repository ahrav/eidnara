// restore-all.ts (seat h260): the control of restore-search.ts: `eidnara`, `search-families` and `search-lifecycle` copied and put back together.
// The README names `eidnara` as what a person copies and puts back; the search families stand beside it in the data
// root, so the copy that comes back is older than the search file that stayed.
//   1. start, admit search, write 120 memories (A), caught up, stop; copy `eidnara` (the backup).
//   2. start, write 120 more (B), retire 20 of A, correct 10 of A, caught up, stop: copy the root as `rs-later`.
//   3. move `eidnara` away, put the backup in its place: copy the root as `rs-pre-start`.
//   4. start, ask the search's status at 5 s and 30 s, write 60 new memories (C), ask at 20 s more, stop: `rs-after`.
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, renameSync } from "node:fs";
import { join } from "node:path";
import { isSearchLifecycleStatus, searchLifecycleStatus, waitForSearchAdmitted, waitForSearchCaughtUp } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host";
import { CATEGORIES, launch, log, mkRepo, mkRoot, openWire, R, start, stop, text, type Wire } from "../roads/lib";

const NAME = process.argv[2] ?? "rsa";
const X = "/data/tsw/tmp/h260.FVfAD5/x";
const GENERATOR = join(R, "ex-target/debug/examples/search_admission_records");
const root = mkRoot(NAME);
const host = { connectionFile: root.connectionFile, hostLog: () => "" };
const keep = (name: string): void => {
    const target = join(X, `${NAME}-${name}`);
    mkdirSync(target, { recursive: true, mode: 0o700 });
    const copied = spawnSync("cp", ["-a", `${root.dataDir}/.`, `${target}/`], { encoding: "utf8" });
    log(`kept ${name}`, `${target} exit ${copied.status} ${copied.stderr.slice(0, 200)}`);
};
const repos = [mkRepo(join(root.base, "pa")), mkRepo(join(root.base, "pb"))];
const status = async (label: string, session: string): Promise<unknown> => {
    const answer = await searchLifecycleStatus(root.connectionFile, repos[0] as string, session).catch((error: unknown) => `error ${String(error).slice(0, 200)}`);
    log(label, isSearchLifecycleStatus(answer) ? { record: answer.record, admission: answer.admission, progress: answer.progress } : answer);
    return answer;
};
const wiresOf = async (tag: string): Promise<Wire[]> => [await openWire(root, repos[0] as string, `h260-${NAME}-${tag}0`), await openWire(root, repos[1] as string, `h260-${NAME}-${tag}1`)];
const ids = new Map<number, string>();
const write = async (wires: Wire[], from: number, to: number): Promise<number> => {
    let applied = 0;
    await Promise.all(
        wires.map(async (wire, w) => {
            for (let i = from + w; i < to; i += 2) {
                const call = `call_${NAME}_${i}`;
                const answer = await wire.memory("create", call, { category: CATEGORIES[i % CATEGORIES.length], content: text(NAME, i) });
                if (/"outcome":"(applied|already applied)"/.test(answer)) {
                    applied += 1;
                    ids.set(i, wire.objectId(call));
                } else log(`create ${i}`, answer.slice(0, 200));
            }
        }),
    );
    return applied;
};

// 1
start(root);
const records = join(root.base, "admission");
mkdirSync(records, { recursive: true });
const written = spawnSync(GENERATOR, [join(root.payload, "payload/model/gte-modernbert-base-f32/manifest.json"), records], { encoding: "utf8", env: root.env });
log("admission records", `exit ${written.status} ${written.stderr.slice(0, 200)}`);
const installed = launch(root, ["install-search-admission", join(records, "runtime-manifest.json"), join(records, "campaign-evidence.json")]);
log("install-search-admission", `exit ${installed.status} ${installed.stdout.slice(0, 100)}`);
let wires = await wiresOf("a");
await waitForSearchAdmitted(host, repos[0] as string, wires[0]?.sessionId as string, 180_000);
log("A written", await write(wires, 0, 120));
log("A caught up", (await waitForSearchCaughtUp(host, repos[0] as string, wires[0]?.sessionId as string, 600_000)).progress);
for (const wire of wires) await wire.close();
await stop(root);
const backup = join(root.base, "backup");
mkdirSync(backup, { recursive: true, mode: 0o700 });
log("backup", `cp -a eidnara and search-families: exit ${spawnSync("cp", ["-a", join(root.dataDir, "eidnara"), join(root.dataDir, "search-families"), join(root.dataDir, "search-lifecycle"), backup]).status}; search-lifecycle stands: ${existsSync(join(root.dataDir, "search-lifecycle"))}`);

// 2
start(root);
wires = await wiresOf("b");
await waitForSearchAdmitted(host, repos[0] as string, wires[0]?.sessionId as string, 180_000);
log("B written", await write(wires, 120, 240));
let retired = 0;
let corrected = 0;
for (let i = 0; i < 120; i += 1) {
    const wire = wires[i % 2] as Wire;
    const id = ids.get(i);
    if (!id) continue;
    if (i % 6 === 1) {
        if (/"outcome":"(applied|already applied)"/.test(await wire.memory("archive", `call_${NAME}_${i}_retire`, { objectId: id, reason: "h260 retired behind the backup" }))) retired += 1;
    } else if (i % 12 === 0) {
        if (/"outcome":"(applied|already applied)"/.test(await wire.memory("revise", `call_${NAME}_${i}_fix`, { objectId: id, content: text(NAME, i, true) }))) corrected += 1;
    }
}
log("behind the backup", { retired, corrected });
log("B caught up", (await waitForSearchCaughtUp(host, repos[0] as string, wires[0]?.sessionId as string, 600_000)).progress);
for (const wire of wires) await wire.close();
await stop(root);
keep("later");

// 3
renameSync(join(root.dataDir, "eidnara"), join(root.base, "eidnara-later")); renameSync(join(root.dataDir, "search-families"), join(root.base, "search-families-later")); renameSync(join(root.dataDir, "search-lifecycle"), join(root.base, "search-lifecycle-later"));
log("put back", `cp -a backup/eidnara and backup/search-families: exit ${spawnSync("cp", ["-a", join(backup, "eidnara"), join(backup, "search-families"), join(backup, "search-lifecycle"), root.dataDir]).status}`);
keep("pre-start");

// 4
start(root);
wires = await wiresOf("c");
await Bun.sleep(5_000);
await status("status 5 s behind the start", wires[0]?.sessionId as string);
await Bun.sleep(25_000);
await status("status 30 s behind the start", wires[0]?.sessionId as string);
log("host status", launch(root, ["status"]).stdout.slice(0, 600));
log("C written", await write(wires, 240, 300));
await Bun.sleep(20_000);
await status("status 20 s behind the new writes", wires[0]?.sessionId as string);
for (const wire of wires) await wire.close();
await stop(root);
keep("after");
process.exit(0);
