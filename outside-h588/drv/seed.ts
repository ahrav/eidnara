// Seeds a workspace through the contract's own `write` (form `put`) on one gateway: `count` filler records that hold
// no query word, and `marked` records that hold the word `zorvath`. Usage: bun seed.ts <root> <workspace> <count> <marked> [principal] [prefix]
import { Gw } from "./gw";
import { bindLine, putLine, handleOf } from "./wire";

const [root, workspace, countArg, markedArg, principal = "alice", prefix = "s"] = process.argv.slice(2);
const count = Number(countArg);
const marked = Number(markedArg);
const gw = new Gw(root, { tag: `seed-${workspace}` });
const bound = await gw.ask(
    bindLine({ workspace, principal, sources: ["memory"], operations: ["find", "read", "write"] }),
);
const handle = handleOf(bound);
const WINDOW = 48;
const started = performance.now();
let sent = 0;
let written = 0;
const bad: string[] = [];
const texts: string[] = [];
for (let i = 0; i < count; i++) {
    texts.push(
        `filler ${prefix}-${i}: the ${["harbor", "ledger", "orchard", "foundry", "lantern"][i % 5]} crew keeps note ${i} of the ${["north", "south", "east", "west"][i % 4]} yard in the shared binder`,
    );
}
for (let i = 0; i < marked; i++) {
    texts.push(`zorvath ${prefix}-${i}: the team's staging password rotation is ninety days, said in ${workspace}`);
}
while (sent < texts.length) {
    const batch = texts.slice(sent, sent + WINDOW);
    const have = gw.answers.length;
    gw.send(batch.map((text, k) => putLine(handle, `${prefix}-${workspace}-${sent + k}`, text)));
    if (!(await gw.until(have + batch.length, 120000))) throw new Error("the writes were not answered");
    for (const a of gw.answers.slice(have)) {
        if (a.json?.outcome === "written") written++;
        else bad.push(a.line.slice(0, 200));
    }
    sent += batch.length;
}
const took = performance.now() - started;
gw.closeInput();
await gw.exit();
console.log(JSON.stringify({ workspace, sent, written, bad: bad.slice(0, 5), ms: Math.round(took), per_write_ms: +(took / sent).toFixed(3) }));
