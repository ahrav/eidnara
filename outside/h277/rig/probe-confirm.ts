// Seat h277: the person reads a confirmation while the other hand acts. Pi asks in a dialog before a mark that changes
// what is served; OpenCode answers "Confirmation Needed" and gives the command that ends in --yes. Between the question
// and the yes the other window corrects the same memory. What is the person told at the yes, and what stands?
// Run: H277_LANE=b bun probe-confirm.ts <series>
import { env, idsIn, iso, lane, OcSession, OUT, PiSession, repo, setCell, sleep, writeFileSync } from "./hands";

const series = process.argv[2] ?? "c";
const label = `probe-confirm-${series}`;
setCell(lane, label);
const strip = (t: string): string => t.replace(/§\d+§ ?/g, "");
const out: Record<string, unknown> = { label, began: new Date().toISOString(), runs: [] as unknown[] };
const save = (): void => writeFileSync(`${OUT}/${label}.json`, JSON.stringify(out, null, 1));
const pi = await PiSession.open(repo, env, `${OUT}/${label}.pi.jsonl`);
const oc = await OcSession.open(repo, env, `${OUT}/${label}.oc.jsonl`);
const obs = await PiSession.open(repo, env, `${OUT}/${label}.obs.jsonl`);
const list = async (topic: string): Promise<string[]> => {
    const text = strip((await obs.commandFast(`/eidnara-memory-mark list ${topic}`)).join("\n"));
    return [...text.matchAll(/- (mem_[0-9a-f]{32})\n\s+([^\n]*)/g)].map((m) => `${m[1]} ${m[2]}`);
};
const tool = (s: PiSession | OcSession, j: Record<string, unknown>): Promise<string> => s.prompt(`CALL eidnara_memory ${JSON.stringify(j)}`).then(strip);
await oc.prompt("SAY ready");
await pi.prompt("SAY ready");
await sleep(2000);
for (const variant of ["rule: Pi's dialog, OpenCode types a correction", "note: Pi's dialog, OpenCode's agent revises", "rule: OpenCode's two steps, Pi types a correction", "note: OpenCode's two steps, Pi's agent revises"] as const) {
    for (let n = 1; n <= 4; n++) {
        const kind = variant.startsWith("rule") ? "rule" : "note";
        const piMarks = variant.includes("Pi's dialog");
        const topic = `${series}${kind[0]}${piMarks ? "p" : "o"}${n}`;
        let first: string;
        if (kind === "rule") {
            await obs.prompt(`For ${topic} we use amber.`);
            await sleep(2500);
            first = (await list(topic))[0]?.split(" ")[0] ?? "";
        } else first = idsIn(await tool(obs, { action: "create", content: `For ${topic} we use amber.`, category: "ARCHITECTURE" }))[0] ?? "";
        const other = async (): Promise<string> => {
            if (kind === "rule") return piMarks ? strip(await oc.prompt(`For ${topic} we use cedar.`)) : strip(await pi.prompt(`For ${topic} we use cedar.`));
            return tool(piMarks ? oc : pi, { action: "revise", objectId: first, content: `For ${topic} we use cedar.`, category: "ARCHITECTURE" });
        };
        const run: Record<string, unknown> = { variant, topic, first };
        if (piMarks) {
            let asked = "";
            let otherSaid = "";
            pi.confirmHook = async (text) => {
                asked = text;
                run.askedAt = iso();
                otherSaid = await other();
                run.otherAt = iso();
                await sleep(2500);
                run.yesAt = iso();
                return true;
            };
            const said = strip((await pi.commandFast(`/eidnara-memory-mark mark_stale ${first}`, 20_000)).join("\n"));
            await sleep(600);
            pi.confirmHook = undefined;
            run.question = asked;
            run.otherHandWasTold = otherSaid;
            run.markerWasTold = said.split("\n").filter((l) => !l.startsWith("[confirm]")).join("\n") || strip(pi.told.at(-1) ?? "");
        } else {
            run.question = strip(await oc.command("eidnara-memory-mark", `mark_stale ${first}`));
            run.askedAt = iso();
            run.otherHandWasTold = await other();
            await sleep(2500);
            run.yesAt = iso();
            run.markerWasTold = strip(await oc.command("eidnara-memory-mark", `mark_stale ${first} --yes`));
        }
        await sleep(1500);
        run.listAfter = await list(topic);
        (out.runs as unknown[]).push(run);
        save();
        console.log(`${iso()} ${variant} ${topic}: marker told: ${String(run.markerWasTold).replace(/\s+/g, " ").slice(0, 260)} || other told: ${String(run.otherHandWasTold).replace(/\s+/g, " ").slice(0, 80)} || list: ${JSON.stringify(run.listAfter).slice(0, 200)}`);
    }
}
await pi.quit();
await oc.quit();
await obs.quit();
console.log(`${iso()} done`);
process.exit(0);
