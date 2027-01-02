// h717 run 13: while an import names more persons than the daemon has routes free (run 12: 1,100), what a neighbour
// workspace's new sessions, its open session and the operator's other commands are answered. A probe of each kind is
// started every second of the import's time and is timed to its answer.
import { writeFileSync } from "node:fs";
import { OUT, S, opAsync, say, startRoot, transcriptTo, ws, wsAsync } from "./lib";
import { Session } from "./session";

const PERSONS = Number(process.env.H717_PERSONS ?? 1100);
const TAG = process.env.H717_TAG ?? `run13-${PERSONS}`;
transcriptTo(`${TAG}-transcript.log`);
const B = process.env.H717_ROOT ?? "b";
startRoot(B);
const rows: string[] = [];
const row = (text: string) => {
    rows.push(text);
    say(text);
};
const id = process.env.H717_W ?? `team-${PERSONS}-x`;
const path = process.env.H717_FILE ?? `${S}/files/run12-${id}.jsonl`;
const people = Array.from({ length: PERSONS }, (_, n) => `person${n}`).flatMap((name) => ["--principal", `${name}=${name}`]);
const open = await Session.open(B, "ws-2", "ana", `b-${TAG}-open`);
row(`before: the open session of ws-2: ${(await open.find("f-0", "tmark harbor")).val.results.length} results`);
const began = performance.now();
const at = () => Math.round((performance.now() - began) / 100) / 10;
let ended = false;
const importing = opAsync(B, ["workspace", "import", "--workspace", id, "--operator", "op-h717", "--from", path, ...people]).then((ran) => {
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
for (let n = 0; !ended && n < 60; n++) {
    timed("a new session's Bind", async () => {
        const session = await Session.open(B, "ws-2", "ana", `b-${TAG}-new-${n}`);
        const word = session.bound.handle ? "bound" : (session.bound.refusal ?? "other");
        await session.close();
        return word;
    });
    timed("the operator's show", async () => {
        const ran = await wsAsync(B, "show", "ws-2");
        return ran.status === 0 ? "read" : ran.err.trim().slice(0, 80);
    });
    const found = await open.find(`f-${n + 1}`, "tmark harbor");
    probes.push(Promise.resolve({ kind: "the open session's Find", started: at(), took: Math.round(found.ms), word: found.val.sources?.[0]?.outcome ?? "?" }));
    await Bun.sleep(1000);
}
const ran = await importing;
row(`the import with ${PERSONS} --principal: status ${ran.status}, ${ran.ms} ms: ${(ran.out.trim() || ran.err.trim()).slice(0, 200)}`);
const all = await Promise.all(probes);
for (const kind of ["a new session's Bind", "the operator's show", "the open session's Find"]) {
    const mine = all.filter((probe) => probe.kind === kind);
    const words: Record<string, number> = {};
    for (const probe of mine) words[probe.word] = (words[probe.word] ?? 0) + 1;
    const took = mine.map((probe) => probe.took).sort((a, b) => a - b);
    row(`${kind}: ${mine.length} started during the import; answers ${JSON.stringify(words)}; time to the answer: least ${took[0]} ms, median ${took[Math.floor(took.length / 2)]} ms, longest ${took[took.length - 1]} ms; those over 1 s: ${mine.filter((probe) => probe.took > 1000).map((probe) => `started at ${probe.started} s, ${probe.took} ms, ${probe.word}`).join("; ") || "none"}`);
}
const after = await Session.open(B, "ws-2", "ana", `b-${TAG}-after`);
row(`behind it: a new session's Bind: ${after.bound.handle ? "bound" : "not bound"}; show of the import's workspace: ${ws(B, "show", id).out.trim().split("\n")[0]}`);
writeFileSync(`${OUT}/${TAG}-table.txt`, rows.join("\n") + "\n");
say("run 13 ended");
process.exit(0);
