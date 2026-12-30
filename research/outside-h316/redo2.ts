/**
 * Where the whole data home came back (Eidnara's files and OpenCode's own), does deleting the session in OpenCode once
 * more take Eidnara's rows of it again?
 *   bun ~/research/outside/redo2.ts   (home: snap/after with c1-night's whole `data` in the place of its own)
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import * as L from "./lib.ts";

const at = () => new Date().toISOString().slice(11, 19);
const say = (text: string) => console.log(`${at()} ${text}`);
const ids = JSON.parse(readFileSync(join(L.S, "snap", "ids.json"), "utf8")) as Record<string, { id: string; file: string }>;
const rows = () => `Eidnara's files ${JSON.stringify(Object.keys(L.rowsWith(join(L.P.data, "eidnara"), ids.a4?.id ?? "-")).length)} tables, OpenCode's own file ${JSON.stringify(Object.keys(L.rowsWith(join(L.P.data, "opencode"), ids.a4?.id ?? "-")).length)} tables`;
const w = await L.world();
try {
    say(`rows that name a4 before: ${rows()}`);
    const oc = await L.openOc(w, "alpha");
    await oc.prompt("Good morning, qzredotwo.");
    await Bun.sleep(3_000);
    say(`OpenCode asked to delete a4 once more: ${await oc.deleteSession?.(ids.a4?.id ?? "")}`);
    await oc.prompt("Good evening, qzredotwo.");
    await Bun.sleep(4_000);
    say(`rows that name a4 behind that and one turn: ${rows()}; in detail ${JSON.stringify(L.rowsWith(join(L.P.data, "eidnara"), ids.a4?.id ?? "-"))}`);
    await oc.quit();
    say(`stop: ${(await L.stopDaemon()).slice(0, 60)}`);
} catch (error) {
    console.log(`NOT READ: ${error}`);
    console.log(`stop: ${await L.stopDaemon()}`);
} finally {
    await w.close();
}
process.exit(0);
