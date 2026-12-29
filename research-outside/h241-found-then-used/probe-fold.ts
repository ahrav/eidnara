// Seat h241: a probe of the rig: what a folded Pi request looks like, and how many connections the sessions take.
import { filler, typed } from "./grammar";
import { Gate, note, openPi, requests, sessionDrained, shutdown, startDaemon, startOc, stopDaemon } from "./rig";

try {
    await startDaemon("first start");
    const f = await openPi(90, 30_000);
    await f.prompt(typed("rule", "valtren gauge", "kesto417", false));
    await f.prompt(typed("rule", "dulmar relay", "ravo330", false));
    note(`drained: ${await sessionDrained(f.id)}; file ${f.file}`);
    for (let i = 1; i <= 12; i += 1) {
        await f.prompt(`Step ${i}. ${filler(i, 4000)}`);
        const last = requests.at(-1)?.text ?? "";
        const raw = last.includes("The valtren gauge must always use the value kesto417.");
        note(`filler ${i}: request ${requests.length} of ${last.length} bytes; kesto417 at ${last.indexOf("kesto417")}; tags ${[...new Set(last.match(/<\/?[a-z_-]+[ >]/g) ?? [])].join(" ").slice(0, 600)}; raw sentence ${raw}`);
    }
    const last = requests.at(-1)?.text ?? "";
    const at = last.indexOf("kesto417");
    note(`around the value: ${JSON.stringify(last.slice(Math.max(0, at - 1500), at + 600))}`);
    await f.quit();
    const again = await openPi(90, 30_000, f.file);
    note(`reopened: id ${again.id} (was ${f.id})`);
    await again.prompt("Carry on.");
    const next = requests.at(-1)?.text ?? "";
    note(`behind the reopen: request of ${next.length} bytes; kesto417 at ${next.indexOf("kesto417")}`);
    // connections: Pi sessions held open, then gateways
    const held = [again];
    for (let lane = 1; lane <= 3; lane += 1) held.push(await openPi(lane, 200_000));
    for (const s of held.slice(1)) await s.prompt("Good morning.");
    const ocb = await startOc(200_000);
    const o1 = await ocb.session();
    await o1.prompt("Good morning.");
    const o2 = await ocb.session();
    await o2.prompt("Good morning.");
    const gates: Gate[] = [];
    for (let i = 1; i <= 4; i += 1) {
        const g = new Gate();
        const t = performance.now();
        const line = await g.bind([1]);
        note(`gateway ${i} beside 4 Pi sessions and one OpenCode server of two sessions: ${line.slice(0, 160)} in ${Math.round(performance.now() - t)} ms`);
        gates.push(g);
    }
    for (const g of gates) await g.close();
    for (const s of held) await s.quit();
    await ocb.kill();
} catch (error) {
    note(`probe ended early: ${String((error as Error)?.stack ?? error).slice(0, 3000)}`);
    process.exitCode = 1;
} finally {
    stopDaemon("probe end");
    await shutdown();
}
process.exit(process.exitCode ?? 0);
