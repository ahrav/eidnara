/**
 * What the person has to do to have each deletion hold again, on a home whose data root came back from the night's copy.
 *   bun ~/research/outside/redo.ts   (with the home standing as the case c1-dataroot leaves it before its look)
 */
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import * as L from "./lib.ts";

const at = () => new Date().toISOString().slice(11, 19);
const say = (text: string) => console.log(`${at()} ${text}`);
const ids = JSON.parse(readFileSync(join(L.S, "snap", "ids.json"), "utf8")) as Record<string, { id: string; file: string }>;
const acts = JSON.parse(readFileSync(join(L.S, "snap", "acts.json"), "utf8")) as Record<string, { id: string }>;
const RULES = Object.entries(L.RULE);
const held = (text: string): string[] => RULES.filter(([, rule]) => text.includes(rule)).map(([rule]) => rule);
const w = await L.world();
L.scriptCaptures(w);
const again = async (what: string, args: string[]): Promise<void> => {
    for (let run = 1; run <= 5; run += 1) {
        const said = L.host(...args);
        say(`${what}, run ${run}: ${said.slice(0, 330)}`);
        if (said.startsWith("exit 0")) return;
        if (said.includes("search_projection")) say(`search rebuild: ${L.host("search", "rebuild")}`);
        await Bun.sleep(3_000);
    }
};
try {
    const pi = await L.openPi(w, "alpha");
    await pi.prompt("Good morning, qzredo.");
    await Bun.sleep(3_000);
    await pi.prompt("Good morning again, qzredo.");
    say(`before: the block of Pi in alpha holds ${JSON.stringify(held(L.lastConversation(w)))}; told ${JSON.stringify(pi.told)}`);
    await again("1. the same erase-record command as on the day of the erase", ["workspace", "erase-record", "--workspace", "any", "--directory", L.P.proj("alpha"), "--key", acts.erase?.id ?? "", "--operator", "me"]);
    await again("2. the same delete-memory command for beta", ["workspace", "delete-memory", "--workspace", "any", "--directory", L.P.proj("beta"), "--operator", "me"]);
    await pi.quit();

    const screen = L.piScreen(w, "alpha");
    await screen.until(L.MODEL);
    await screen.say("/eidnara-forget");
    await L.waitFor("an answer", () => (/Type yes to delete:|whose file is gone/.test(screen.text()) ? true : undefined), 30_000, () => screen.text().slice(-1_000));
    const asked = screen.text().replace(/─+/g, "─").replace(/\s+/g, " ").trim();
    say(`3. /eidnara-forget in Pi: names a3: ${asked.includes(ids.a3?.id ?? "-")}; asks: ${asked.includes("Type yes to delete:")}; rows that name a3 before: ${JSON.stringify(L.rowsWith(L.P.data, ids.a3?.id ?? "-"))}`);
    if (asked.includes("Type yes to delete:")) {
        await screen.say("yes");
        await screen.until("Deleted: ");
        await Bun.sleep(2_000);
        say(`   answered yes; rows that name a3 now: ${JSON.stringify(L.rowsWith(L.P.data, ids.a3?.id ?? "-"))}`);
    } else say(`   it said: ${asked.slice(-400)}`);
    await screen.quit();
    say(`stop: ${(await L.stopDaemon()).slice(0, 60)}`);

    const file = join(L.P.config, "eidnara", "eidnara.jsonc");
    const settings = JSON.parse(readFileSync(file, "utf8"));
    settings.memory.auto_capture = true;
    writeFileSync(file, JSON.stringify(settings, null, 2));
    const oc = await L.openOc(w, "alpha");
    await L.awake(oc, "Good morning, qzredooc.");
    say(`4. mark_stale with the same id: ${(await oc.command?.("eidnara-memory-mark", `mark_stale ${acts.stale?.id} --yes`))?.replace(/\s+/g, " ").slice(0, 400)}`);
    await oc.prompt(L.RULE.newport);
    say(`5. the correction typed once more (capture turned on for it), read: ${await L.settled(oc)}; old ${JSON.stringify(L.memories(L.RULE.oldport))} new ${JSON.stringify(L.memories(L.RULE.newport))}`);
    say(`6. the OpenCode session a4: rows that name it in Eidnara's files: ${JSON.stringify(L.rowsWith(join(L.P.data, "eidnara"), ids.a4?.id ?? "-"))}; in OpenCode's own file: ${JSON.stringify(L.rowsWith(join(L.P.data, "opencode"), ids.a4?.id ?? "-"))}`);
    say(`   OpenCode asked to delete it once more: ${await oc.deleteSession?.(ids.a4?.id ?? "")}`);
    await oc.prompt("Good evening, qzredooc.");
    await Bun.sleep(4_000);
    say(`   rows that name a4 in Eidnara's files behind that and one turn: ${JSON.stringify(L.rowsWith(join(L.P.data, "eidnara"), ids.a4?.id ?? "-"))}`);
    await oc.quit();
    const oc2 = await L.openOc(w, "alpha");
    await oc2.prompt("Good morning, qzredolast.");
    await Bun.sleep(2_500);
    await oc2.prompt("Good morning again, qzredolast.");
    say(`after: the block of OpenCode in alpha holds ${JSON.stringify(held(L.lastConversation(w)))}`);
    await oc2.quit();
    const beta = await L.openOc(w, "beta");
    await beta.prompt("Good morning, qzredobeta.");
    say(`after: the block of OpenCode in beta holds ${JSON.stringify(held(L.lastConversation(w)))}`);
    await beta.quit();
    say(`stop: ${(await L.stopDaemon()).slice(0, 60)}`);
    for (const name of ["erase", "oldport", "stale", "betapi", "betaoc", "pigone", "ocgone"]) say(`${name}: memories ${L.memories(L.RULE[name] ?? "-").length}, rows ${JSON.stringify(L.rowsWith(join(L.P.data, "eidnara"), L.MARK(name)))}`);
    say(`Pi's file of a3 is there: ${existsSync(ids.a3?.file ?? "")}`);
} catch (error) {
    console.log(`NOT READ: ${error}`);
    console.log(`stop: ${await L.stopDaemon()}`);
} finally {
    await w.close();
}
process.exit(0);
