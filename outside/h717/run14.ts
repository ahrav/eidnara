// h717 run 14: while one workspace's memory is deleted (24,000 memories, run 9's workspace on root c), what the
// operator's commands on other workspaces and a neighbour's new and open sessions are answered, each second.
import { writeFileSync } from "node:fs";
import { OUT, opAsync, say, startRoot, transcriptTo, ws, wsAsync } from "./lib";
import { Session } from "./session";

const TAG = process.env.H717_TAG ?? "run14";
transcriptTo(`${TAG}-transcript.log`);
const C = process.env.H717_ROOT ?? "c";
startRoot(C);
const rows: string[] = [];
const row = (text: string) => {
    rows.push(text);
    say(text);
};
const BIG = process.env.H717_W ?? "grow";
const SMALL = process.env.H717_SMALL ?? "ws-5";
const ACT = (process.env.H717_ACT ?? "delete-memory").split(" ");
row(`before: show ${BIG}: ${ws(C, "show", BIG).out.trim().split("\n")[0]}; show ${SMALL}: ${ws(C, "show", SMALL).out.trim().split("\n")[0]}`);
const open = await Session.open(C, "ws-2", "ana", `c-${TAG}-open`);
const began = performance.now();
const at = () => Math.round((performance.now() - began) / 100) / 10;
let ended = false;
const acting = wsAsync(C, ACT[0], BIG, ACT.slice(1)).then((ran) => {
    ended = true;
    return ran;
});
interface Probe {
    kind: string;
    started: number;
    took: number;
    word: string;
}
const probes: Promise<Probe>[] = [];
const timed = (kind: string, run: () => Promise<string>) => {
    const started = at();
    const t0 = performance.now();
    probes.push(run().then((word) => ({ kind, started, took: Math.round(performance.now() - t0), word })));
};
for (let n = 0; !ended && n < 90; n++) {
    timed("a new session's Bind of ws-2", async () => {
        const session = await Session.open(C, "ws-2", "ana", `c-${TAG}-new-${n}`);
        const word = session.bound.handle ? "bound" : (session.bound.refusal ?? "other");
        await session.close();
        return word;
    });
    timed("show of ws-2", async () => ((await wsAsync(C, "show", "ws-2")).status === 0 ? "read" : "refused"));
    timed(`archive and restore of ${SMALL}`, async () => {
        const archived = await wsAsync(C, "archive", SMALL);
        const restored = await wsAsync(C, "restore", SMALL);
        return archived.status === 0 && restored.status === 0 ? "archived, open" : `${(archived.err + restored.err).trim().slice(0, 100)}`;
    });
    const found = await open.find(`f-${n}`, "tmark harbor");
    probes.push(Promise.resolve({ kind: "the open session's Find of ws-2", started: at(), took: Math.round(found.ms), word: found.val.sources?.[0]?.outcome ?? "?" }));
    const put = await open.put(`${TAG}-${n}`, { category: "FACT", summary: `probemark ${TAG} note ${n}`, rationale: "" });
    probes.push(Promise.resolve({ kind: "the open session's put into ws-2", started: at(), took: Math.round(put.ms), word: put.val.outcome ?? "?" }));
    await Bun.sleep(1000);
}
const ran = await acting;
row(`${ACT.join(" ")} of ${BIG}: status ${ran.status}, ${ran.ms} ms: ${(ran.out.trim() || ran.err.trim()).slice(0, 200)}`);
const all = await Promise.all(probes);
for (const kind of [...new Set(all.map((probe) => probe.kind))]) {
    const mine = all.filter((probe) => probe.kind === kind);
    const words: Record<string, number> = {};
    for (const probe of mine) words[probe.word] = (words[probe.word] ?? 0) + 1;
    const took = mine.map((probe) => probe.took).sort((a, b) => a - b);
    row(`${kind}: ${mine.length} started; answers ${JSON.stringify(words)}; time to the answer: least ${took[0]} ms, median ${took[Math.floor(took.length / 2)]} ms, longest ${took[took.length - 1]} ms; over 1 s: ${mine.filter((probe) => probe.took > 1000).length}`);
}
row(`behind: show ${BIG}: ${ws(C, "show", BIG).out.trim().split("\n")[0]}; show ${SMALL}: ${ws(C, "show", SMALL).out.trim().split("\n")[0]}`);
writeFileSync(`${OUT}/${TAG}-table.txt`, rows.join("\n") + "\n");
say("run 14 ended");
process.exit(0);
