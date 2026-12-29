// Seat h277: the agent's merge over a note that the person marked (stale, disputed), seconds later. No race.
// Run: H277_LANE=b bun probe-merge.ts <series>
import { spawnSync } from "node:child_process";
import { env, idsIn, iso, lane, OcSession, OUT, PiSession, repo, setCell, sleep, ToolHost, writeFileSync } from "./hands";
const series = process.argv[2] ?? "g";
const label = `probe-merge-${series}`;
setCell(lane, label);
const strip = (t: string): string => t.replace(/§\d+§ ?/g, "");
const out: Record<string, unknown> = { label, began: new Date().toISOString(), steps: [] as string[] };
const step = (what: string, said: unknown): void => {
    const text = typeof said === "string" ? said : JSON.stringify(said);
    (out.steps as string[]).push(`${iso()} ${what}: ${text}`);
    console.log(`${iso()} ${what}: ${text.replace(/\s+/g, " ").slice(0, 600)}`);
    writeFileSync(`${OUT}/${label}.json`, JSON.stringify(out, null, 1));
};
const pi = await PiSession.open(repo, env, `${OUT}/${label}.pi.jsonl`);
const oc = await OcSession.open(repo, env, `${OUT}/${label}.oc.jsonl`);
const host = new ToolHost();
const tool = (j: Record<string, unknown>): Promise<string> => pi.prompt(`CALL eidnara_memory ${JSON.stringify(j)}`).then(strip);
const cmd = async (line: string): Promise<string> => strip((await pi.commandFast(line)).join("\n")).split("\nThis checkout was made")[0] ?? "";
const oid = spawnSync("git", ["rev-parse", "HEAD:README.md"], { cwd: repo, encoding: "utf8" }).stdout.trim();
for (const [event, more] of [["mark_stale", ""], ["mark_disputed", ` --path README.md@${oid}`]] as const) {
    const topic = `${series}mg${event.slice(5, 7)}`;
    const a = idsIn(await tool({ action: "create", content: `For ${topic} we use amber.`, category: "ARCHITECTURE" }))[0] as string;
    const b = idsIn(await tool({ action: "create", content: `For ${topic} we use umber.`, category: "ARCHITECTURE" }))[0] as string;
    step(`${topic}: the person's ${event} on the first note`, await oc.command("eidnara-memory-mark", `${event} ${a}${more} --yes`).then(strip));
    step(`${topic}: host Find after the mark`, (await host.call("memory_find", { query: topic, sources: ["memory"], limit: 8 })).answer);
    await sleep(3000);
    step(`${topic}: the agent's merge of both notes, 3 s later`, await tool({ action: "merge", objectIds: [a, b], content: `For ${topic} we use amber and umber.`, category: "ARCHITECTURE" }));
    step(`${topic}: list`, await cmd(`/eidnara-memory-mark list ${topic}`));
    step(`${topic}: host Find after the merge`, (await host.call("memory_find", { query: topic, sources: ["memory"], limit: 8 })).answer);
    step(`${topic}: host Read by the marked note's id`, (await host.readKey(a, 1)).steps.at(-1));
}
await pi.quit();
await oc.quit();
host.end();
process.exit(0);
