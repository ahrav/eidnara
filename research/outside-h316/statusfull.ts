/** The whole of /eidnara-status and of /eidnara-memory-mark show for the erased rule, behind the data root's return. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import * as L from "./lib.ts";
const acts = JSON.parse(readFileSync(join(L.S, "snap", "acts.json"), "utf8")) as Record<string, { id: string }>;
const w = await L.world();
try {
    const oc = await L.openOc(w, "alpha");
    await oc.prompt("Good morning, qzstatusfull.");
    await Bun.sleep(3_000);
    await oc.prompt("Good morning again, qzstatusfull.");
    console.log("=== /eidnara-status\n" + (await oc.command?.("eidnara-status", "")));
    console.log("=== /eidnara-memory-mark show\n" + (await oc.command?.("eidnara-memory-mark", `show ${acts.erase?.id}`)));
    await oc.quit();
    console.log(`stop: ${(await L.stopDaemon()).slice(0, 60)}`);
    console.log("=== daemon status, stopped\n" + L.cli(undefined, "daemon", "status"));
} catch (error) {
    console.log(`NOT READ: ${error}`);
    console.log(`stop: ${await L.stopDaemon()}`);
} finally {
    await w.close();
}
process.exit(0);
