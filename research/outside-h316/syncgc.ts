/**
 * Behind a newest-of-each-file return whose files carry the age of a real backup (two days): do the returned artifact
 * files with the erased words go by themselves, and when?
 *   bun ~/research/outside/syncgc.ts
 */
import { join } from "node:path";
import * as L from "./lib.ts";

const at = () => new Date().toISOString().slice(11, 19);
const say = (text: string) => console.log(`${at()} ${text}`);
const objects = join(L.P.data, "eidnara/context/kernel/artifacts");
const count = () => ["qzerase", "qzbetapi", "qzbetaoc"].map((mark) => `${mark} ${L.filesWith(objects, mark).length}`).join(", ");
const w = await L.world();
try {
    say(`before any start, files under kernel/artifacts with: ${count()}`);
    const pi = await L.openPi(w, "alpha");
    await pi.prompt("Good morning, qzsyncgc.");
    for (let waited = 0; waited <= 100; waited += 10) {
        say(`daemon up for about ${waited} s: ${count()}`);
        if (L.filesWith(objects, "qz").length === 0) break;
        await Bun.sleep(10_000);
    }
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
