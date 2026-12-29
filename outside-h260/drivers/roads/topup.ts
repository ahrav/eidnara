// topup.ts <name> <count>: starts the stopped root of write.ts again and sends again, under the same sessions and
// tool call ids, each create, revise and archive that the manifest does not list as applied; stops; copies.
import { readFileSync, renameSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { CATEGORIES, deliver, log, mkRoot, OUT, openWire, ready, start, stop, text, type Wire, type Written, writtenId } from "./lib";

const [name = "m50000", countArg = "50000", wiresArg = "8"] = process.argv.slice(2);
const count = Number(countArg);
const perWorkspace = Number(wiresArg);
const manifestPath = join(OUT, `${name}.manifest.json`);
const manifest = JSON.parse(readFileSync(manifestPath, "utf8"));
const rows = new Map<number, Written>((manifest.written as Written[]).map((row) => [row.i, row]));
const before = { created: rows.size, corrected: [...rows.values()].filter((row) => row.corrected).length, retired: [...rows.values()].filter((row) => row.retired).length };
const root = mkRoot(name);
start(root);
const wires: Wire[] = [];
for (const [w, repo] of (manifest.workspaces as string[]).entries())
    for (let k = 0; k < perWorkspace; k += 1) wires.push(await openWire(root, repo, `h260-${name}-w${w}-s${String(k).padStart(2, "0")}`));
await ready(wires[0] as Wire);
const wireOf = (i: number) => wires[(i % 2) * perWorkspace + ((i >> 1) % perWorkspace)] as Wire;
const applied = (answer: string) => /"outcome":"(applied|already applied)"/.test(answer);
const sent = { created: 0, corrected: 0, retired: 0, errors: [] as string[] };
/** Sends one write up to 5 times, 2 s apart, while the answer is no applied outcome. */
async function send(wire: Wire, action: "create" | "revise" | "archive", call: string, args: Record<string, unknown>): Promise<string> {
    let answer = "";
    for (let tries = 0; tries < 5; tries += 1) {
        answer = await wire.memory(action, call, args);
        if (applied(answer)) return answer;
        await Bun.sleep(2_000);
    }
    sent.errors.push(`${action} ${call}: ${answer.slice(0, 200)}`);
    return answer;
}
for (let i = 0; i < count; i += 1) {
    const wire = wireOf(i);
    let row = rows.get(i);
    if (!row) {
        const call = `call_${name}_${i}`;
        const answer = await send(wire, "create", call, { category: CATEGORIES[i % CATEGORIES.length], content: text(name, i) });
        if (!applied(answer)) continue;
        row = { i, workspace: wire.projectRoot, session: wire.sessionId, id: writtenId(answer) ?? wire.objectId(call) };
        rows.set(i, row);
        sent.created += 1;
    }
    if (i % 10 === 0 && !row.corrected) {
        const call = `call_${name}_${i}_fix`;
        const answer = await send(wire, "revise", call, { objectId: row.id, content: text(name, i, true) });
        if (applied(answer)) {
            row.corrected = writtenId(answer) ?? wire.objectId(call);
            sent.corrected += 1;
        }
    } else if (i % 50 === 7 && !row.retired) {
        const answer = await send(wire, "archive", `call_${name}_${i}_retire`, { objectId: row.id, reason: "h260 retired by the driver" });
        if (applied(answer)) {
            row.retired = true;
            sent.retired += 1;
        }
    }
}
for (const wire of wires) await wire.close();
await stop(root);
const written = [...rows.values()].sort((a, b) => a.i - b.i);
const tally = { created: written.length, corrected: written.filter((row) => row.corrected).length, retired: written.filter((row) => row.retired).length };
log("top-up", { before, sent: { ...sent, errors: sent.errors.length }, tally, errors_sample: sent.errors.slice(0, 5) });
const firstName = `${name}-${before.created}`;
renameSync(join(OUT, name), join(OUT, firstName));
renameSync(manifestPath, join(OUT, `${firstName}.manifest.json`));
const lines = readFileSync(join(OUT, "roots.jsonl"), "utf8").split("\n").filter(Boolean).map((line) => {
    const entry = JSON.parse(line);
    if (entry.name !== name) return line;
    return JSON.stringify({ ...entry, name: firstName, path: join(OUT, firstName), manifest: join(OUT, `${firstName}.manifest.json`), note: "the root as the first run left it; the top-up run made the root of the full count" });
});
writeFileSync(join(OUT, "roots.jsonl"), `${lines.join("\n")}\n`);
writeFileSync(manifestPath, JSON.stringify({ ...manifest, tally, topup: { before, sent }, written }));
deliver(root, name, `the root of ${firstName} started again; each create, revise and archive that had answered store_busy sent again under its session and tool call id (${sent.created} creates, ${sent.corrected} revises, ${sent.retired} archives); ${tally.created} memories over 2 workspaces on ${wires.length} routes, every tenth (i % 10 == 0, all in pa) revised once, every fiftieth (i % 50 == 7, all in pb) archived; stopped with the launcher`, { ...tally, first_run: manifest.rate, first_run_tally: manifest.tally, asked: count, manifest: manifestPath });
process.exit(0);
