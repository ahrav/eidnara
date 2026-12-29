// Seat h277: how far apart two corrections can be typed and still cross, with an extraction that takes time.
// The scripted model answers each capture request DELAY ms late. For each gap: a rule amber stands; the first window
// types its correction, the second types another one `gap` ms later; the list is read once both captures have answered,
// and again after each window has typed one more unrelated line.
// Run: H277_LANE=b H277_DELAY_MS=3000 bun probe-window.ts <series>
import { env, iso, lane, ms, OcSession, OUT, PiSession, readFileSync, repo, S, setCell, sleep, valuesOf, writeFileSync, existsSync } from "./hands";

const series = process.argv[2] ?? "w";
const DELAY = Number(process.env.H277_DELAY_MS ?? 3000);
const label = `probe-window-${series}`;
setCell(lane, label);
writeFileSync(`${S}/peer-${lane.name}/delay`, String(DELAY));
const strip = (t: string): string => t.replace(/§\d+§ ?/g, "");
const peerFile = `${S}/peer-${lane.name}/logs/${label}.jsonl`;
const rows = (): Array<{ at: string; caller: string; agent?: string; reply?: { text?: string }; body?: unknown }> => (existsSync(peerFile) ? readFileSync(peerFile, "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l)) : []);
const pi = await PiSession.open(repo, env, `${OUT}/${label}.pi.jsonl`);
const oc = await OcSession.open(repo, env, `${OUT}/${label}.oc.jsonl`);
const obs = await PiSession.open(repo, env, `${OUT}/${label}.obs.jsonl`);
const list = async (topic: string): Promise<string[]> => {
    const text = strip((await obs.commandFast(`/eidnara-memory-mark list ${topic}`)).join("\n"));
    return [...text.matchAll(/- (mem_[0-9a-f]{32})\n\s+([^\n]*)/g)].map((m) => `${m[2]}`);
};
const out: Record<string, unknown> = { label, delayMs: DELAY, began: new Date().toISOString(), tries: [] as unknown[] };
const save = (): void => writeFileSync(`${OUT}/${label}.json`, JSON.stringify(out, null, 1));
await oc.prompt("SAY ready");
await pi.prompt("SAY ready");
await sleep(DELAY + 2000);
// gap > 0: Pi types first and OpenCode `gap` ms later; gap < 0: OpenCode first and Pi later
const gaps = [300, -300, 1000, -1000, 2000, -2000, 2700, -2700, 3400, -3400, 4500, -4500];
for (let n = 0; n < gaps.length; n++) {
    const gap = gaps[n] as number;
    const topic = `${series}win${String(n + 1).padStart(2, "0")}`;
    await obs.prompt(`For ${topic} we use amber.`);
    await sleep(DELAY + 2500);
    const from = rows().length;
    const t0 = ms();
    const first = gap > 0 ? pi : oc;
    const second = gap > 0 ? oc : pi;
    const firstWord = gap > 0 ? "birch" : "cedar";
    const secondWord = gap > 0 ? "cedar" : "birch";
    await Promise.all([
        first.prompt(`For ${topic} we use ${firstWord}.`),
        (async () => { await sleep(Math.abs(gap)); await second.prompt(`For ${topic} we use ${secondWord}.`); })(),
    ]);
    await sleep(DELAY + 2500);
    const once = await list(topic);
    const captures = rows().slice(from).filter((r) => r.caller === "memory_capture" && JSON.stringify(r.body ?? "").includes(`${topic} we use`) && /replaces/.test(String(r.reply?.text))).map((r) => {
        const body = JSON.stringify(r.body ?? "");
        return `${r.at.slice(11, 23)} ${/opencode/.test(String(r.agent)) ? "OpenCode" : "Pi"} offered: ${(/User stated: For \w+ we use (\w+)/.exec(body.replaceAll("\\", "")) ?? [])[1] ?? "?"}`;
    });
    // each window types one more line of something else: what waits in its harness's queue is read then
    await second.prompt("SAY The weather is fine.");
    await sleep(DELAY + 2500);
    const afterSecondSpoke = await list(topic);
    await first.prompt("SAY The weather is fine.");
    await sleep(DELAY + 2500);
    const afterBothSpoke = await list(topic);
    const v = (l: string[]): string => valuesOf(l.join("\n"), topic).join("+") || "(nothing)";
    (out.tries as unknown[]).push({ topic, gapMs: gap, typedFirst: gap > 0 ? "Pi (birch)" : "OpenCode (cedar)", typedSecond: gap > 0 ? "OpenCode (cedar)" : "Pi (birch)", at: iso(t0), captures, listOnceBothCapturesAnswered: once, valueThen: v(once), valueAfterTheSecondTypistTypedAgain: v(afterSecondSpoke), valueAfterBothTypedAgain: v(afterBothSpoke), laterTypedWord: secondWord });
    save();
    console.log(`${iso()} gap ${gap} ms (${gap > 0 ? "Pi first" : "OpenCode first"}): then ${v(once)}; after the second typist's next line ${v(afterSecondSpoke)}; after both ${v(afterBothSpoke)}; later-typed word ${secondWord}; captures ${captures.join(" | ")}`);
}
writeFileSync(`${S}/peer-${lane.name}/delay`, "0");
await pi.quit();
await oc.quit();
await obs.quit();
console.log(`${iso()} done`);
process.exit(0);
