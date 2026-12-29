// Seat h237: a smoke run of the rig: one rule typed in Pi, its capture, the list, a search by the tool, a note by the
// memory tool, the mark's list, and a Find and a Read through the gateway.
import { typed } from "./grammar";
import { cli, sessionDrained, figures, Gateway, host, note, openOc, openPi, rows, sent, shutdown, startDaemon, stopDaemon, toolResults, calls } from "./rig";

try {
    await startDaemon("first start");
    const pi = await openPi(0);
    await pi.prompt(typed("rule", "valtren gauge", "kesto417", false));
    note(`waiting behind the rule: ${await sessionDrained(pi.id)}`);
    note(`rows: ${JSON.stringify(await rows())}`);
    await pi.prompt(typed("rule", "valtren gauge", "pimra208", true));
    note(`waiting behind the correction: ${await sessionDrained(pi.id)}`);
    note(`rows: ${JSON.stringify(await rows())}`);
    const search = await pi.tool("eidnara_search", { query: "valtren gauge" });
    note(`search: ${JSON.stringify(search)}`);
    const created = await pi.tool("eidnara_memory", { action: "create", content: typed("note", "morbik ledger", "daxu551", false), category: "CONFIG_VALUES" });
    note(`create: ${JSON.stringify(created)}`);
    note(`list: ${JSON.stringify(await pi.command("eidnara-memory-mark", "list"))}`);
    await pi.quit();
    const pi2 = await openPi(0);
    await pi2.prompt("Good morning.");
    const first = sent.at(-1);
    note(`first request of a new Pi session: ${first?.bytes} bytes; block: ${JSON.stringify(`${first?.system}\n${first?.messages}`.match(/<project-memory>[\s\S]*<\/project-memory>/)?.[0] ?? "(none)")}`);
    await pi2.quit();
    const oc = await openOc();
    await oc.prompt("Good morning.");
    const ocFirst = sent.at(-1);
    note(`first request of a new OpenCode session: ${ocFirst?.bytes} bytes; block: ${JSON.stringify(`${ocFirst?.system}\n${ocFirst?.messages}`.match(/<project-memory>[\s\S]*<\/project-memory>/)?.[0] ?? "(none)")}`);
    note(`oc list: ${await oc.command("eidnara-memory-mark", "list")}`);
    await oc.quit();
    const gateway = new Gateway();
    note(`bind: ${JSON.stringify(await gateway.bind([1]))}`);
    const found = await gateway.find("valtren gauge", 3);
    note(`find: ${found.line}`);
    for (const result of (found.answer.results ?? []) as { source: string; key: string; revision: number }[])
        note(`read: ${(await gateway.read(result)).line}`);
    await gateway.close();
    note(`search status: ${JSON.stringify(host("search", "status"))}`);
    note(`daemon status: ${JSON.stringify(cli("daemon", "status"))}`);
    note(`calls: ${JSON.stringify(calls)}`);
    const f = figures();
    note(`figures: ${f.files} files, ${f.bytes} bytes; ${JSON.stringify(f.byDir)}`);
    note(`tables: ${JSON.stringify(f.tables)}`);
} catch (error) {
    note(`smoke ended early: ${String((error as Error)?.stack ?? error).slice(0, 3000)}`);
    process.exitCode = 1;
} finally {
    stopDaemon("smoke end");
    await shutdown();
}
process.exit(process.exitCode ?? 0);
