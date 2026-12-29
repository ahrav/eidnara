// Seat h237: one rule, marked stale, asked for by its subject through the tool's search, the list and a Find.
import { typed } from "./grammar";
import { Gateway, note, openPi, rows, sessionDrained, shutdown, startDaemon, stopDaemon } from "./rig";

try {
    await startDaemon("stale");
    const pi = await openPi(0);
    await pi.prompt(typed("rule", "plover valve", "uxor118", false));
    await sessionDrained(pi.id);
    await pi.prompt(typed("rule", "drimsel hatch", "wenk640", false));
    await sessionDrained(pi.id);
    const id = (await rows()).find((row) => row.id.startsWith("mem_") && row.text.includes("uxor118"))?.id ?? "";
    note(`mark: ${JSON.stringify(await pi.command("eidnara-memory-mark", `mark_stale ${id} --yes`))}`);
    note(`search: ${(await pi.tool("eidnara_search", { query: "plover valve" }))?.text}`);
    note(`list: ${await pi.command("eidnara-memory-mark", "list plover")}`);
    const gateway = new Gateway();
    await gateway.bind([1]);
    const found = await gateway.find("plover valve", 3);
    note(`find: ${found.line}`);
    for (const result of (found.answer.results ?? []) as { source: string; key: string; revision: number }[]) note(`read: ${(await gateway.read(result)).line}`);
    await gateway.close();
    await pi.quit();
} catch (error) {
    note(`stale ended early: ${String((error as Error)?.stack ?? error).slice(0, 2000)}`);
    process.exitCode = 1;
} finally {
    stopDaemon("stale end");
    await shutdown();
}
process.exit(process.exitCode ?? 0);
