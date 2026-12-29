// Seat h237: a second smoke run: one of each step of aging, with what each answers.
import { askReport, finished, remark, typed } from "./grammar";
import { cli, sessionDrained, host, note, openOc, openPi, rows, shutdown, startDaemon, stopDaemon, calls, reviews, settings, PROJECT, blockOf, sent } from "./rig";
import { extractionLog } from "./grammar";

const idOf = async (token: string): Promise<string> => (await rows()).find((row) => row.text.includes(token) && row.id.startsWith("mem_"))?.id ?? "";
try {
    settings.reviewer = process.env.H237_REVIEW === "1";
    await startDaemon("first start");
    const pi = await openPi(0);
    const say = async (text: string): Promise<void> => {
        await pi.prompt(text);
        const left = await sessionDrained(pi.id);
        if (left !== 0) note(`waiting behind "${text.slice(0, 60)}": ${left}`);
    };
    await say(typed("rule", "valtren gauge", "kesto417", false));
    await say(typed("decision", "morbik ledger", "daxu551", false));
    await say(typed("todo", "sarnel relay", "tivo332", false));
    await say(typed("rule", "plover valve", "uxor118", false));
    await say(typed("rule", "drimsel hatch", "wenk640", false));
    await say(typed("decision", "glostir winch", "hamp903", false));
    await say(remark("valtren gauge", "oldr111"));
    await say(askReport("valtren gauge", "seen222"));
    note(`rows behind the statements: ${JSON.stringify((await rows()).map((row) => `${row.id.slice(0, 12)} ${row.kind} ${row.visibility} ${row.text}`))}`);
    await say(typed("rule", "valtren gauge", "pimra208", true));
    await say(typed("decision", "morbik ledger", "zent774", true));
    await say(typed("todo", "sarnel relay", "bavo559", true));
    await say(finished("sarnel relay"));
    note(`rows behind the changes: ${JSON.stringify((await rows()).map((row) => `${row.id.slice(0, 12)} ${row.kind} ${row.visibility} ${row.text}`))}`);
    const created = await pi.tool("eidnara_memory", { action: "create", content: typed("note", "ferrow beacon", "lume345", false), category: "CONFIG_VALUES" });
    note(`create: ${created?.text}`);
    const noteId = /"objectId":"(mem_[0-9a-f]{32})"/.exec(created?.text ?? "")?.[1] ?? "";
    const revised = await pi.tool("eidnara_memory", { action: "revise", objectId: noteId, content: typed("note", "ferrow beacon", "nyra876", false), category: "CONFIG_VALUES" });
    note(`revise: ${revised?.text}`);
    const revisedId = /"objectId":"(mem_[0-9a-f]{32})"/.exec(revised?.text ?? "")?.[1] ?? "";
    note(`get old and new: ${(await pi.tool("eidnara_memory", { action: "get", objectIds: [noteId, revisedId] }))?.text}`);
    note(`archive: ${(await pi.tool("eidnara_memory", { action: "archive", objectId: revisedId, reason: "retired" }))?.text}`);
    const anti = await pi.tool("eidnara_memory", {
        action: "create",
        category: "REJECTED_APPROACH",
        antiMemory: { trigger: "touching the quendal sluice", rejectedStrategy: "using the value expi999", rejectionReason: "it failed in a trial", expiresAt: Date.now() + 20_000 },
    });
    note(`anti: ${anti?.text}`);
    note(`mark_stale: ${JSON.stringify(await pi.command("eidnara-memory-mark", `mark_stale ${await idOf("uxor118")} --yes`))}`);
    note(`explicit_reject: ${JSON.stringify(await pi.command("eidnara-memory-mark", `explicit_reject ${await idOf("wenk640")} --yes`))}`);
    const erased = host("workspace", "erase-record", "--workspace", "any", "--directory", PROJECT, "--key", await idOf("hamp903"), "--operator", "h237");
    note(`erase: ${JSON.stringify(erased)}`);
    note(`search rebuild: ${JSON.stringify(host("search", "rebuild"))}`);
    note(`list: ${await pi.command("eidnara-memory-mark", "list")}`);
    note(`search valtren: ${(await pi.tool("eidnara_search", { query: "valtren gauge" }))?.text}`);
    await Bun.sleep(21_000);
    note(`search quendal behind its expiry: ${(await pi.tool("eidnara_search", { query: "quendal sluice" }))?.text}`);
    await pi.quit();
    const oc = await openOc();
    await oc.prompt("Good morning.");
    note(`oc block: ${JSON.stringify(blockOf(`${sent.at(-1)?.system}\n${sent.at(-1)?.messages}`))}`);
    note(`oc mark by command: ${await oc.command("eidnara-memory-mark", "list valtren")}`);
    note(`oc search: ${(await oc.tool("eidnara_search", { query: "valtren gauge" }))?.text}`);
    await oc.prompt(typed("rule", "ostrel gauge", "frap020", false));
    note(`oc waiting: ${await sessionDrained(oc.id)}`);
    await oc.quit();
    const pi2 = await openPi(0);
    await pi2.prompt("Good morning.");
    note(`pi block: ${JSON.stringify(blockOf(`${sent.at(-1)?.system}\n${sent.at(-1)?.messages}`))}`);
    await pi2.quit();
    note(`rows at the end: ${JSON.stringify((await rows()).map((row) => `${row.id.slice(0, 12)} ${row.kind} ${row.visibility} ${row.text}`))}`);
    note(`calls: ${JSON.stringify(calls)}; extraction: ${JSON.stringify(extractionLog)}; reviews: ${JSON.stringify(reviews).slice(0, 3000)}`);
    note(`daemon status: ${cli("daemon", "status").out}`);
} catch (error) {
    note(`smoke ended early: ${String((error as Error)?.stack ?? error).slice(0, 3000)}`);
    process.exitCode = 1;
} finally {
    stopDaemon("smoke end");
    await shutdown();
}
process.exit(process.exitCode ?? 0);
