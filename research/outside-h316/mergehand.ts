/**
 * A merge by hand of the second machine into the first, by the means the documents name: the list on the second,
 * the sentence typed on the first, and the erase command with the id that both stores have.
 *   bun ~/research/outside/mergehand.ts   (with the home standing as snap/after, and snap/m2-after beside it)
 */
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import * as L from "./lib.ts";

const at = () => new Date().toISOString().slice(11, 19);
const say = (text: string) => console.log(`${at()} ${text}`);
const RULES = Object.entries(L.RULE);
const held = (text: string): string[] => RULES.filter(([, rule]) => text.includes(rule)).map(([rule]) => rule);
const m2 = join(L.S, "snap", "m2-after", "data");
const w = await L.world();
L.scriptCaptures(w);
try {
    say(`the second machine's store: the rule typed there ${JSON.stringify(L.memories(L.RULE.m2, m2))}; the rule erased there ${JSON.stringify(L.memories(L.RULE.keep, m2))}`);
    say(`the first machine's store: ${JSON.stringify(L.memories(L.RULE.m2))}; ${JSON.stringify(L.memories(L.RULE.keep))}`);
    const file = join(L.P.config, "eidnara", "eidnara.jsonc");
    const settings = JSON.parse(readFileSync(file, "utf8"));
    settings.memory.auto_capture = true;
    writeFileSync(file, JSON.stringify(settings, null, 2));
    const oc = await L.openOc(w, "alpha");
    await L.awake(oc, "Good morning, qzmergehand.");
    await oc.prompt(L.RULE.m2);
    say(`1. the second machine's rule typed on the first (capture on), read: ${await L.settled(oc)}: ${JSON.stringify(L.memories(L.RULE.m2))}`);
    const keep = L.memories(L.RULE.keep).find(({ live }) => live);
    for (let run = 1; run <= 4; run += 1) {
        const said = L.host("workspace", "erase-record", "--workspace", "any", "--directory", L.P.proj("alpha"), "--key", keep?.id ?? "", "--operator", "me");
        say(`2. the second machine's erase done on the first with the id ${keep?.id}, run ${run}: ${said.slice(0, 120)}`);
        if (said.startsWith("exit 0")) break;
        await Bun.sleep(3_000);
    }
    await oc.quit();
    const next = await L.openOc(w, "alpha");
    await next.prompt("Good morning, qzmergedone.");
    await Bun.sleep(2_500);
    await next.prompt("Good morning again, qzmergedone.");
    say(`the block of a new session on the first machine: ${JSON.stringify(held(L.lastConversation(w)))}`);
    await next.quit();
    say(`stop: ${(await L.stopDaemon()).slice(0, 60)}`);
} catch (error) {
    console.log(`NOT READ: ${error}`);
    console.log(`stop: ${await L.stopDaemon()}`);
} finally {
    await w.close();
}
process.exit(0);
