// repro-erase.ts: in each round one memory is seeded, readers ask for it over and over (the contract's Read through a
// gateway's plain mode and its tool mode, and the plugin's `get`), and the operator erases it meanwhile. A memory is
// its seeded text until the erase and gone behind it, so a reader that is told `content` with the erase's marker
// `[redacted:operator]`, or a `get` that lists the memory with that marker as its content, was told a state that the
// memory never had while it was live.
//   H313_SCRATCH=<dir> bun repro-erase.ts <root-name> <rounds>
// H313_BIN names another build of eidnara-host (the prototype's gateway); H313_PLUGIN_SRC another copy of the plugin.
import { mkdirSync } from "node:fs";
import { command, Daemon, GatewayCaller, type Json, PluginCaller, SCRATCH, seedMemory, seedStatement, sleep } from "./lib";

const root = `${SCRATCH}/${process.argv[2] ?? "re"}`;
const rounds = Number(process.argv[3] ?? "100");
const project = `${SCRATCH}/p/erase-${process.pid}`;
mkdirSync(project, { recursive: true });
const daemon = new Daemon(root);
await daemon.start();
const lines = await GatewayCaller.open(root, "lines", project, "lines-e");
const tools = await GatewayCaller.open(root, "tools", project, "tools-e");
const plugin = new PluginCaller(root, daemon.connectionFile, project, "plugin-e", "user:pi");
// With a third argument `more`, two more readers of the plugins ask meanwhile: the list of `/eidnara-memory-mark list` and `eidnara_search` for the memory's id.
const more = process.argv[4] === "more";
const lister = more ? new PluginCaller(root, daemon.connectionFile, project, "plugin-l", "user:pi") : undefined;
const searcher = more ? new PluginCaller(root, daemon.connectionFile, project, "plugin-s", "user:opencode") : undefined;
await Promise.all([lister, searcher].map((caller) => caller?.call({ kind: "warm" }, 30_000)));
await plugin.call({ kind: "warm" }, 30_000);

const MARKER = "[redacted:operator]";
const counts: Record<string, Record<string, number>> = { lines: {}, tools: {}, get: {}, list: {}, search: {} };
const samples: Record<string, string> = {};
const bump = (road: string, word: string, raw: unknown): void => {
    (counts[road] as Record<string, number>)[word] = ((counts[road] as Record<string, number>)[word] ?? 0) + 1;
    if (word.includes("marker") && samples[road] === undefined) samples[road] = JSON.stringify(raw);
};
let roundsWithMarker = 0;
for (let round = 0; round < rounds; round += 1) {
    const text = `the harbor opens at six, round ${round}`;
    const put = await command(root, ["gateway", "--seed", seedStatement(project, { put: { name: `e${round}`, memory: seedMemory(text) } })]);
    const key = (JSON.parse(put.out) as Json).object_id as string;
    let stop = false;
    let marked = false;
    const reading = async (road: "lines" | "tools"): Promise<void> => {
        const gateway = road === "lines" ? lines : tools;
        while (!stop) {
            const answer = await gateway.read(key, 1);
            const summary = ((answer?.content as Json | undefined)?.summary as string | undefined) ?? "";
            const word = answer?.outcome === "content" ? (summary === text ? "content, the seeded text" : summary.includes(MARKER) ? "content, the marker" : "content, other") : String(answer?.outcome ?? "none");
            if (word.includes("marker")) marked = true;
            bump(road, word, answer);
        }
    };
    const getting = async (): Promise<void> => {
        for (let n = 0; !stop; n += 1) {
            const answer = await plugin.call({ kind: "memory", toolCallId: `g-${round}-${n}`, action: "get", args: { action: "get", objectIds: [key] } });
            const body = typeof answer?.answer === "string" ? answer.answer : "";
            const word = body.includes(MARKER) ? "listed, the marker as its content" : body.includes(text) ? "listed, the seeded text" : body.includes(`"missingObjectIds":["${key}"]`) ? "missing" : "other";
            if (word.includes("marker")) marked = true;
            bump("get", word, body);
        }
    };
    const asking = async (road: "list" | "search"): Promise<void> => {
        const caller = road === "list" ? lister : searcher;
        while (!stop && caller !== undefined) {
            const answer = await caller.call(road === "list" ? { kind: "list", words: [] } : { kind: "search", query: `id:${JSON.stringify(key)}` });
            const body = String(answer?.[road] ?? "");
            const word = body.includes(MARKER) ? "shown, the marker as its text" : body.includes(text) ? "shown, the seeded text" : "not shown";
            if (word.includes("marker")) marked = true;
            bump(road, word, body);
        }
    };
    const readers = [reading("lines"), reading("tools"), getting(), asking("list"), asking("search")];
    await sleep(3);
    const erased = await command(root, ["workspace", "erase-record", "--workspace", "any", "--directory", project, "--key", key, "--operator", "h313"]);
    if (!erased.out.includes('"state"')) throw new Error(`round ${round}: the erase was not applied: ${erased.err}`);
    await sleep(2);
    stop = true;
    await Promise.all(readers);
    if (marked) roundsWithMarker += 1;
}
console.log(JSON.stringify({ rounds, roundsWithMarker, counts }, null, 1));
for (const [road, sample] of Object.entries(samples)) console.log(`${road}: ${sample.slice(0, 400)}`);
await Promise.all([lines.close(), tools.close(), plugin.close(), lister?.close(), searcher?.close()]);
await daemon.kill();
process.exit(0);
