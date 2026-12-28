// p01b-ids: keeps the stored probe rows of p01 for the next step.
import { readFileSync } from "node:fs";
export default async function (ctx: any) {
    ctx.probeStored = JSON.parse(readFileSync(`${ctx.L}/out/p01.ts.json`, "utf8")).result.stored;
    return { n: ctx.probeStored.length };
}
