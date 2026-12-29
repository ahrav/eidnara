// Seat h241: a plugin's own copy that could outlive a change. Two open sessions hold a rule in their block; the user
// marks the rule stale; the daemon is stopped by `eidnara daemon stop`; each session then sends requests. The README
// says that where the daemon does not answer a request goes out as the harness has it, and that OpenCode "can send
// the form that Eidnara sent last, which holds the project's rules as they were then". Evidence in OUT/cache.json.
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { typed } from "./grammar";
import { OUT, blockOf, cli, note, openPi, requests, rows, sessionDrained, shutdown, startDaemon, startOc, stopDaemon } from "./rig";

const VALUE = "tiba551";
const look = (label: string): Record<string, unknown> => {
    const text = requests.at(-1)?.text ?? "";
    const block = blockOf(text);
    const seen = { step: label, request: requests.length, bytes: Buffer.byteLength(text), ruleInBlock: block.includes(VALUE), ruleAnywhere: text.includes(VALUE), block: block.length };
    note(`   ${JSON.stringify(seen)}`);
    return seen;
};
try {
    await startDaemon("first start");
    const typist = await openPi(9, 200_000);
    await typist.prompt(typed("rule", "sornek valve", VALUE, false));
    await sessionDrained(typist.id, 90_000);
    const id = (await rows()).find((row) => row.id.startsWith("mem_") && row.text.includes(VALUE))?.id ?? "";
    const server = await startOc(200_000);
    const oc = await server.session();
    const pi = await openPi(1, 200_000);
    const steps: Record<string, unknown>[] = [];
    await oc.prompt("Good morning.");
    steps.push(look("oc: first request"));
    await pi.prompt("Good morning.");
    steps.push(look("pi: first request"));
    const marked = await typist.command("eidnara-memory-mark", `mark_stale ${id} --yes`);
    note(`the mark: ${marked.split("\n").find((line) => line.includes("Disposition"))}`);
    await typist.quit();
    const stopped = cli("daemon", "stop");
    note(`daemon stop: exit ${stopped.status}: ${stopped.out.trim().split("\n")[0]}`);
    const status = (): string => (cli("daemon", "status").out.trim().split("\n")[0] ?? "").slice(0, 80);
    for (let i = 1; i <= 3; i += 1) {
        const before = status();
        await oc.prompt(`Carry on with step ${i}.`).catch((error: unknown) => note(`oc prompt ${i}: ${String(error).slice(0, 200)}`));
        steps.push({ ...look(`oc: request ${i} behind the mark and the stop`), daemonBefore: before, daemonBehind: status(), told: oc.told.slice(-2) });
        await pi.prompt(`Carry on with step ${i}.`).catch((error: unknown) => note(`pi prompt ${i}: ${String(error).slice(0, 200)}`));
        steps.push({ ...look(`pi: request ${i} behind the mark and the stop`), daemonBehind: status(), told: pi.told.slice(-3) });
    }
    writeFileSync(join(OUT, "cache.json"), `${JSON.stringify({ id, steps }, null, 1)}\n`);
    await pi.quit();
    await server.kill();
} catch (error) {
    note(`cache ended early: ${String((error as Error)?.stack ?? error).slice(0, 3000)}`);
    process.exitCode = 1;
} finally {
    stopDaemon("cache end");
    await shutdown();
}
process.exit(process.exitCode ?? 0);
