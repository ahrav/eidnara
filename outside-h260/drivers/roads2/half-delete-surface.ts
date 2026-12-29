// half-delete-surface.ts (seat h260): what the product says of a session whose delete a kill cut between its two steps.
// A copy of a killed root behind its next start and clean stop (the checker's U01 and Q03 name the session) is given a
// data root of its own and started by the launcher. The script asks `eidnara-host status`, the wire's `session.status`
// and `memory.capture.status` of the deleted session, prints the counts they give, sends `session.delete` once more
// and asks again. No text of a message is printed.
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { launch, log, mkRoot, openWire, start, stop } from "../roads/lib";

const [source, session, projectRoot] = process.argv.slice(2);
if (!source || !session || !projectRoot) throw new Error("usage: half-delete-surface.ts COPY SESSION PROJECT_ROOT");
const root = mkRoot("hd");
log("copy", `cp -a: exit ${spawnSync("cp", ["-a", `${source}/.`, `${root.dataDir}/`]).status}`);
start(root);
const brief = (value: unknown): string => JSON.stringify(value, (key, inner) => (typeof inner === "string" && inner.length > 160 ? `${inner.slice(0, 40)}...(${inner.length} bytes)` : inner)).slice(0, 1500);
const wire = await openWire(root, projectRoot, session);
const ask = async (label: string): Promise<void> => {
    for (let i = 0; i < 40; i += 1) {
        const status = await wire.raw({ method: "memory.capture.status" }, 10_000).catch((error: unknown) => `error ${String(error).slice(0, 200)}`);
        if (typeof status === "string" && /store_starting|opening|unavailable/.test(status)) {
            await Bun.sleep(500);
            continue;
        }
        log(`${label}: memory.capture.status`, brief(status));
        break;
    }
    const sessionStatus = await wire.raw({ method: "session.status" }, 10_000).catch((error: unknown) => `error ${String(error).slice(0, 200)}`);
    const picked = sessionStatus && typeof sessionStatus === "object" ? Object.fromEntries(Object.entries(sessionStatus as Record<string, unknown>).filter(([key]) => /capture|memory|session|deleted|queue/i.test(key))) : sessionStatus;
    log(`${label}: session.status (members that name capture, memory, session or queue)`, brief(picked));
};
await Bun.sleep(3_000);
await ask("behind the start");
log("eidnara-host status", launch(root, ["status"]).stdout.slice(0, 1200));
const again = await wire.raw({ method: "session.delete" }, 30_000).catch((error: unknown) => `error ${String(error).slice(0, 200)}`);
log("session.delete sent once more", brief(again));
await ask("behind the second delete");
await wire.close();
await stop(root);
log("kept", `cp -a: exit ${spawnSync("cp", ["-a", `${root.dataDir}/.`, join("/data/tsw/tmp/h260.FVfAD5/x", "hd-after-second-delete/")]).status}`);
process.exit(0);
