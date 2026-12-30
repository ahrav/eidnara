/**
 * The second machine: the night's copy, put at the same path there, lives on beside the first.
 *   bun ~/research/outside/m2.ts   (with the home standing as snap/c1-night)
 */
import * as L from "./lib.ts";

const at = () => new Date().toISOString().slice(11, 19);
const say = (text: string) => console.log(`${at()} ${text}`);
const w = await L.world();
L.scriptCaptures(w);
let failed = false;
try {
    const pi = await L.openPi(w, "alpha");
    await L.awake(pi, "Good morning from the second machine, qzhellomtwo.");
    await pi.prompt(L.RULE.m2);
    say(`a rule typed on the second machine, read: ${await L.settled(pi)}: ${JSON.stringify(L.memories(L.RULE.m2))}; told: ${JSON.stringify(pi.told)}`);
    const keep = L.memories(L.RULE.keep).find(({ live }) => live);
    const args = ["workspace", "erase-record", "--workspace", "any", "--directory", L.P.proj("alpha"), "--key", keep?.id ?? "", "--operator", "me"];
    for (let run = 1; run <= 4; run += 1) {
        const said = L.host(...args);
        say(`erase-record of ${keep?.id} (the rule qzkeep) on the second machine, run ${run}: ${said.slice(0, 200)}`);
        if (said.startsWith("exit 0")) break;
        if (said.includes("search_projection")) say(`search rebuild: ${L.host("search", "rebuild")}`);
        await Bun.sleep(3_000);
    }
    await pi.quit();
    say(`stop: ${(await L.stopDaemon()).slice(0, 80)}`);
} catch (error) {
    failed = true;
    console.log(`NOT READ: ${error}`);
    console.log(`stop: ${await L.stopDaemon()}`);
} finally {
    await w.close();
}
process.exit(failed ? 1 : 0);
