// Seat h277: what a mark looks like on each surface when nobody else acts, and what one revise by the agent's tool
// does to it afterwards (no race: the revise comes seconds later, with the same words and with other words).
// Run: [H277_LANE=b] bun probe-base.ts <series>
import { spawnSync } from "node:child_process";
import { env, idsIn, iso, lane, OcSession, OUT, PiSession, repo, setCell, sleep, ToolHost, writeFileSync } from "./hands";

const series = process.argv[2] ?? "m";
const label = `probe-base-${series}`;
setCell(lane, label);
const strip = (t: string): string => t.replace(/§\d+§ ?/g, "");
const out: Record<string, unknown> = { label, began: new Date().toISOString(), steps: [] as string[] };
const step = (what: string, said: unknown): void => {
    const text = typeof said === "string" ? said : JSON.stringify(said);
    (out.steps as string[]).push(`${iso()} ${what}: ${text}`);
    console.log(`${iso()} ${what}: ${text.replace(/\s+/g, " ").slice(0, 700)}`);
    writeFileSync(`${OUT}/${label}.json`, JSON.stringify(out, null, 1));
};
const pi = await PiSession.open(repo, env, `${OUT}/${label}.pi.jsonl`);
const oc = await OcSession.open(repo, env, `${OUT}/${label}.oc.jsonl`);
const host = new ToolHost();
const tool = (j: Record<string, unknown>): Promise<string> => pi.prompt(`CALL eidnara_memory ${JSON.stringify(j)}`).then(strip);
const cmd = async (line: string): Promise<string> => strip((await pi.commandFast(line)).join("\n")).split("\nThis checkout was made")[0] ?? "";
const mark = (line: string): Promise<string> => oc.command("eidnara-memory-mark", line).then(strip);
const oid = spawnSync("git", ["rev-parse", "HEAD:README.md"], { cwd: repo, encoding: "utf8" }).stdout.trim();
const surfaces = async (what: string, topic: string, first: string): Promise<void> => {
    step(`${what} | list ${topic}`, await cmd(`/eidnara-memory-mark list ${topic}`));
    step(`${what} | get ${first}`, await tool({ action: "get", objectIds: [first] }));
    const find = await host.call("memory_find", { query: topic, sources: ["memory"], limit: 8 });
    step(`${what} | host Find ${topic}`, find.answer);
    const read = await host.readKey(first, 1);
    step(`${what} | host Read by first id`, read.steps.at(-1));
    step(`${what} | agent search`, (await pi.prompt(`what about ${topic}?`).then(strip)).slice(0, 700));
};
for (const [kind, event, more] of [["note", "mark_stale", ""], ["finding", "mark_disputed", ` --path README.md@${oid}`]] as const) {
    for (const variant of ["same words", "other words", "no revise"] as const) {
        const topic = `${series}${kind.slice(0, 2)}${event.slice(5, 7)}${variant.slice(0, 2)}`.replace(/\s/g, "");
        const body = kind === "note" ? { content: `For ${topic} we use amber.`, category: "ARCHITECTURE" } : { content: `For ${topic} we use amber.`, category: "FINDING", evidence: `rg -n ${topic} printed src/x.rs:1: amber` };
        const first = idsIn(await tool({ action: "create", ...body }))[0] as string;
        step(`${kind} ${topic}: the person's ${event}`, await mark(`${event} ${first}${more} --yes`));
        await surfaces(`${kind} ${topic} after ${event}`, topic, first);
        if (variant === "no revise") continue;
        await sleep(3000);
        const revised = await tool({ action: "revise", objectId: first, ...body, content: `For ${topic} we use ${variant === "same words" ? "amber" : "birch"}.` });
        step(`${kind} ${topic}: the agent's revise, ${variant}, 3 s behind the mark`, revised);
        await surfaces(`${kind} ${topic} after ${event} and revise (${variant})`, topic, first);
    }
}
// the agent's archive behind the person's mark
{
    const topic = `${series}arst`;
    const first = idsIn(await tool({ action: "create", content: `For ${topic} we use amber.`, category: "ARCHITECTURE" }))[0] as string;
    step(`note ${topic}: the person's mark_stale`, await mark(`mark_stale ${first} --yes`));
    step(`note ${topic}: the agent's archive behind it`, await tool({ action: "archive", objectId: first }));
    await surfaces(`note ${topic} after mark_stale and archive`, topic, first);
}
await pi.quit();
await oc.quit();
host.end();
console.log(`${iso()} done`);
process.exit(0);
