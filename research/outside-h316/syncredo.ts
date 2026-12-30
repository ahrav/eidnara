/**
 * Behind a newest-of-each-file return of the data root: what the erase and the delete answer when they are run again,
 * and whether the artifact files that came back with the erased words go.
 *   bun ~/research/outside/syncredo.ts   (home: snap/after with `rsync -a --update` of c1-night's data/eidnara over it)
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import * as L from "./lib.ts";

const at = () => new Date().toISOString().slice(11, 19);
const say = (text: string) => console.log(`${at()} ${text}`);
const acts = JSON.parse(readFileSync(join(L.S, "snap", "acts.json"), "utf8")) as Record<string, { id: string }>;
const objects = join(L.P.data, "eidnara/context/kernel/artifacts");
const count = () => `files under kernel/artifacts with qzerase: ${JSON.stringify(L.filesWith(objects, "qzerase"))}; with qzbetapi: ${JSON.stringify(L.filesWith(objects, "qzbetapi"))}; with qzbetaoc: ${JSON.stringify(L.filesWith(objects, "qzbetaoc"))}`;
const w = await L.world();
try {
    say(`before any start: ${count()}`);
    const pi = await L.openPi(w, "alpha");
    await pi.prompt("Good morning, qzsyncredo.");
    await Bun.sleep(3_000);
    await pi.prompt("Good morning again, qzsyncredo.");
    say(`with the daemon up and two requests sent: ${count()}`);
    for (let run = 1; run <= 3; run += 1) {
        say(`the same erase-record command, run ${run}: ${L.host("workspace", "erase-record", "--workspace", "any", "--directory", L.P.proj("alpha"), "--key", acts.erase?.id ?? "", "--operator", "me").slice(0, 400)}`);
        await Bun.sleep(3_000);
    }
    for (let run = 1; run <= 3; run += 1) {
        say(`the same delete-memory command for beta, run ${run}: ${L.host("workspace", "delete-memory", "--workspace", "any", "--directory", L.P.proj("beta"), "--operator", "me").slice(0, 400)}`);
        await Bun.sleep(3_000);
    }
    say(`behind both: ${count()}`);
    say(`search status: ${L.host("search", "status").slice(0, 500)}`);
    await pi.quit();
    say(`stop: ${(await L.stopDaemon()).slice(0, 60)}`);
    say(`with the daemon stopped: ${count()}`);
} catch (error) {
    console.log(`NOT READ: ${error}`);
    console.log(`stop: ${await L.stopDaemon()}`);
} finally {
    await w.close();
}
process.exit(0);
