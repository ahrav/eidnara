// The house's doors: sixteen connections for all of the daemon's clients (docs/portable-contract.md, "Sixteen
// connections for the daemon's clients"). One person's hosts hold sixteen gateways open, bound and idle. What another
// person's Bind, the operator's commands and the daemon's own stop are answered then, and once one door is given back.
import { Gateway, scene, stop, host } from "./lib";

const rows: unknown[] = [];
const s = scene("dr");

try {
    const held: Gateway[] = [];
    for (let n = 1; n <= 20; n += 1) {
        const g = new Gateway(s, `mirel${n}`);
        const answer = await g.bind("ward", "mirel", `s-${n}`);
        if (!answer.handle) {
            rows.push({ gateways_of_mirel_bound: held.length, her_next_bind: answer.refusal ?? answer.outcome });
            await g.end();
            break;
        }
        held.push(g);
    }
    const timed = async (what: string, run: () => Promise<unknown> | unknown) => {
        const t0 = Date.now();
        const said = await run();
        rows.push({ what, said, ms: Date.now() - t0 });
    };
    await timed("another person's Bind of another workspace", async () => {
        const t = new Gateway(s, "tovik");
        const his = await t.bind("annex", "tovik", "s-1");
        await t.end();
        return his.handle ? "bound" : (his.refusal ?? his.outcome);
    });
    const op = (args: string[]) => {
        const ran = host(s, args);
        return `${ran.status}: ${(ran.out.trim() || ran.err.trim()).slice(0, 260)}`;
    };
    await timed("workspace show --workspace annex", () => op(["workspace", "show", "--workspace", "annex"]));
    await timed("workspace archive --workspace ward --operator op-1", () => op(["workspace", "archive", "--workspace", "ward", "--operator", "op-1"]));
    await timed("workspace drop-waiting --workspace ward --principal mirel (this branch's prototype)", () => op(["workspace", "drop-waiting", "--workspace", "ward", "--principal", "mirel"]));
    await timed("status", () => op(["status"]));
    // One of her gateways still answers its own binding meanwhile.
    await timed("a Find of one of her sixteen", async () => (await held[0].find("anything")).sources);
    await timed("stop", () => op(["stop"]));
    // Behind a stop that was refused the daemon still runs: the scene is stopped at the end, once her gateways are closed.
    await timed("status behind the stop", () => op(["status"]));
    for (const g of held) await g.end().catch(() => undefined);
} finally {
    stop(s);
}
console.log(JSON.stringify(rows, null, 1));
