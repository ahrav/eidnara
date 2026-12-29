// Seat h270: what the table of folder names costs a Bind as it grows. bun probe-table.ts <lane> <port>  (H270_BUILD=2)
// A Pi session starts the daemon on a fresh data root; the gateway's tool mode is then bound twenty times to a plain
// folder with the table as the walk left it, with 1,000, with 10,000 and with 100,000 lines of made-up folders in it.
// The figure is `duration_us` of the bound answer in the gateway's own log.
import { appendFileSync, existsSync, readFileSync } from "node:fs";
import { BUILD } from "./lib";
import { makeCell, makePlaces, now, open, stop, toolModeBind } from "./common";

const [laneName, port] = process.argv.slice(2) as [string, string];
const c = makeCell(`${BUILD ? "p" : ""}tab`, { name: laneName, port: Number(port) }, { kind: "table probe" });
const place = makePlaces(c).K2;
const table = `${c.env.XDG_DATA_HOME}/eidnara/context/folder-names`;
const quantile = (sorted: number[], p: number): number => sorted[Math.min(sorted.length - 1, Math.floor(p * sorted.length))] ?? 0;
async function binds(label: string): Promise<void> {
    const us: number[] = [];
    for (let n = 0; n < 20; n++) us.push(await toolModeBind(c, place));
    us.sort((a, b) => a - b);
    const lines = existsSync(table) ? readFileSync(table, "utf8").split("\n").length - 1 : 0;
    c.steps.push({ step: label, at: now(), tableLines: lines, n: us.length, min: us[0], median: quantile(us, 0.5), p90: quantile(us, 0.9), max: us.at(-1) });
    console.log(`${label}: table lines ${lines}; Bind duration_us n=${us.length} min=${us[0]} median=${quantile(us, 0.5)} p90=${quantile(us, 0.9)} max=${us.at(-1)}`);
}
function grow(from: number, to: number): void {
    let text = "";
    for (let n = from; n < to; n++) {
        const path = Buffer.from(`/made/up/folder-${n}`).toString("hex");
        text += `${n.toString(16).padStart(64, "0")} 66305 ${9_000_000_000 + n} ${1_700_000_000_000_000_000n + BigInt(n)} ${path}\n`;
    }
    appendFileSync(table, text);
}
const session = await open(c, "pi", place, `${c.cell}-a0`);
await session.prompt("Hello.");
await session.quit();
await binds("as the walk left it");
if (BUILD) {
    grow(0, 1_000);
    await binds("with 1,000 made-up folders");
    grow(1_000, 10_000);
    await binds("with 10,000 made-up folders");
    grow(10_000, 100_000);
    await binds("with 100,000 made-up folders");
}
stop(c, "stop", place);
c.save();
process.exit(0);
