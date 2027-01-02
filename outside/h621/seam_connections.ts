// The house's doors: the daemon admits a bounded number of connections. One person's hosts hold N gateways open (each
// bound and idle); another person then sends a Bind. What that Bind is answered, how long it takes, and what the
// operator's own commands are answered meanwhile.
import { Gateway, scene, stop, host } from "./lib";

const rows: unknown[] = [];
const s = scene("cn");
try {
    const held: Gateway[] = [];
    for (let n = 1; n <= 20; n += 1) {
        const g = new Gateway(s, `mirel${n}`);
        const t0 = Date.now();
        const answer = await g.bind("ward", "mirel", `s-${n}`);
        const ms = Date.now() - t0;
        rows.push({ gateways_of_mirel_open_before: n - 1, her_bind: answer.handle ? "bound" : (answer.refusal ?? answer.outcome), ms });
        if (!answer.handle) {
            await g.end();
            break;
        }
        held.push(g);
    }
    const t = new Gateway(s, "tovik");
    let t0 = Date.now();
    const his = await t.bind("annex", "tovik", "s-1");
    rows.push({ gateways_of_mirel_open: held.length, toviks_bind_of_another_workspace: his.handle ? "bound" : (his.refusal ?? his.outcome), ms: Date.now() - t0, stderr: t.stderr.split("\n").filter(Boolean).slice(-1) });
    await t.end();
    t0 = Date.now();
    const shown = host(s, ["workspace", "show", "--workspace", "annex"]);
    rows.push({ operators_show_meanwhile: `${shown.status}: ${shown.out.trim() || shown.err.trim().split(";")[0]}`, ms: Date.now() - t0 });
    // One of hers ends; he binds again.
    await held.pop()?.end();
    const t2 = new Gateway(s, "tovik2");
    t0 = Date.now();
    const again = await t2.bind("annex", "tovik", "s-1");
    rows.push({ gateways_of_mirel_open: held.length, toviks_bind: again.handle ? "bound" : (again.refusal ?? again.outcome), ms: Date.now() - t0 });
    await t2.end();
    for (const g of held) await g.end();
} finally {
    stop(s);
}
console.log(JSON.stringify(rows));
