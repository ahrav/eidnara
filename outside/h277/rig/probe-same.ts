// Seat h277: two windows of ONE harness (Pi beside Pi, OpenCode beside OpenCode). For each gap: once a rule amber
// stands and the windows type birch and cedar (a correction each), once no rule stands and they type amber and cedar.
// The list is read once both captures have answered, and again after each window typed one more unrelated line.
// Run: H277_LANE=b bun probe-same.ts <pi|oc> <series>
import { env, iso, lane, OcSession, OUT, PiSession, repo, S, setCell, sleep, valuesOf, writeFileSync } from "./hands";

const harness = (process.argv[2] ?? "pi") as "pi" | "oc";
const series = process.argv[3] ?? "s";
const DELAY = Number(process.env.H277_DELAY_MS ?? 0);
const label = `probe-same-${harness}-${series}`;
writeFileSync(`${S}/peer-${lane.name}/delay`, String(DELAY));
setCell(lane, label);
const strip = (t: string): string => t.replace(/§\d+§ ?/g, "");
const open = (n: number): Promise<PiSession | OcSession> => (harness === "pi" ? PiSession.open(repo, env, `${OUT}/${label}.w${n}.jsonl`) : OcSession.open(repo, env, `${OUT}/${label}.w${n}.jsonl`));
const one = await open(1);
const two = await open(2);
const obs = await PiSession.open(repo, env, `${OUT}/${label}.obs.jsonl`);
const list = async (topic: string): Promise<string[]> => {
    const text = strip((await obs.commandFast(`/eidnara-memory-mark list ${topic}`)).join("\n"));
    return [...text.matchAll(/- (mem_[0-9a-f]{32})\n\s+([^\n]*)/g)].map((m) => `${m[2]}`);
};
const out: Record<string, unknown> = { label, harness, delayMs: DELAY, began: new Date().toISOString(), tries: [] as unknown[] };
const save = (): void => writeFileSync(`${OUT}/${label}.json`, JSON.stringify(out, null, 1));
await one.prompt("SAY ready");
await two.prompt("SAY ready");
await sleep(2500 + DELAY);
const gaps = DELAY > 0 ? [300, 1000, 2000] : [0, 5, 15, 40, 100, 250];
let n = 0;
for (const standing of [true, false]) {
    for (const gap of gaps) {
        n += 1;
        const topic = `${series}${harness}s${String(n).padStart(2, "0")}`;
        if (standing) {
            await obs.prompt(`For ${topic} we use amber.`);
            await sleep(2500 + DELAY);
        }
        const firstWord = standing ? "birch" : "amber";
        await Promise.all([
            one.prompt(`For ${topic} we use ${firstWord}.`),
            (async () => { await sleep(gap); await two.prompt(`For ${topic} we use cedar.`); })(),
        ]);
        await sleep(2500 + DELAY);
        const once = await list(topic);
        await two.prompt("SAY The weather is fine.");
        await one.prompt("SAY The weather is fine.");
        await sleep(2500 + DELAY);
        const later = await list(topic);
        const v = (l: string[]): string => valuesOf(l.join("\n"), topic).join("+") || "(nothing)";
        (out.tries as unknown[]).push({ topic, ruleStoodBefore: standing, gapMs: gap, window1Typed: firstWord, window2Typed: "cedar", listOnceBothCapturesAnswered: once, valueThen: v(once), listAfterBothTypedAgain: later, valueLater: v(later) });
        save();
        console.log(`${iso()} ${harness} beside ${harness}, ${standing ? "a rule stood" : "no rule"}, window 2 ${gap} ms behind: then ${v(once)}; after both typed again ${v(later)}`);
    }
}
writeFileSync(`${S}/peer-${lane.name}/delay`, "0");
await one.quit();
await two.quit();
await obs.quit();
console.log(`${iso()} done`);
process.exit(0);
