// lists one workspace with small pages and a pause between them while another process writes into it
import { Gw } from "/home/tsw/research/outside/tools/gw.ts";
const [root, bin, workspace, limitText, pauseText] = process.argv.slice(2) as string[];
const gw = new Gw(root, bin);
const bound = await gw.bind({ versions: [1], workspace, principal: "p-one", host_session: `busy-${Date.now()}`, sources: ["memory"], operations: ["find", "read", "list"] });
const seen = new Map<string, number>();
let after: string | undefined;
let pages = 0;
const started = performance.now();
for (;;) {
    const { answer } = await gw.call("list", { handle: bound.handle, limit: Number(limitText), deadline_ms: 5000, ...(after === undefined ? {} : { after }) });
    if (answer.outcome !== "listed") throw new Error(JSON.stringify(answer));
    pages += 1;
    for (const entry of answer.records as Array<{ key: string }>) seen.set(entry.key, (seen.get(entry.key) ?? 0) + 1);
    if (typeof answer.next !== "string") break;
    after = answer.next;
    await Bun.sleep(Number(pauseText));
}
await gw.close();
await Bun.write(process.argv[7] as string, JSON.stringify({ keys: [...seen.keys()] }));
console.log(JSON.stringify({ pages, keys: seen.size, repeated: [...seen.values()].filter((n) => n > 1).length, ms: Math.round(performance.now() - started) }));
