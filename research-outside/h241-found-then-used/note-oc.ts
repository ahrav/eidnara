// Seat h241: the note's road in OpenCode, which table.ts runs in Pi alone. One rule typed and captured, a note that
// cites it by id, the user's mark_stale from another session, and the note read back. Evidence in OUT/note-oc.json.
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { typed } from "./grammar";
import { OUT, note, rows, sessionDrained, shutdown, startDaemon, startOc, stopDaemon } from "./rig";

try {
    await startDaemon("first start");
    const server = await startOc(200_000);
    const typist = await server.session();
    await typist.prompt(typed("rule", "sornek valve", "tiba551", false));
    await sessionDrained(typist.id, 90_000);
    const id = (await rows()).find((row) => row.id.startsWith("mem_") && row.text.includes("tiba551"))?.id ?? "";
    const reader = await server.session();
    await reader.prompt("Good morning.");
    const written = await reader.tool("eidnara_note", { action: "write", content: `when the sornek valve is touched, rule ${id} holds: value tiba551` });
    const before = await reader.tool("eidnara_note", { action: "read" });
    const marked = await typist.command("eidnara-memory-mark", `mark_stale ${id} --yes`);
    const behind = await reader.tool("eidnara_note", { action: "read" });
    const result = { id, written: written?.text, before: before?.text, marked: marked.split("\n").find((line) => line.startsWith("Disposition")), behind: behind?.text };
    writeFileSync(join(OUT, "note-oc.json"), `${JSON.stringify(result, null, 1)}\n`);
    note(`before the mark: ${JSON.stringify(before?.text)}`);
    note(`the mark: ${result.marked}`);
    note(`behind the mark: ${JSON.stringify(behind?.text)}`);
    await server.kill();
} catch (error) {
    note(`note-oc ended early: ${String((error as Error)?.stack ?? error).slice(0, 3000)}`);
    process.exitCode = 1;
} finally {
    stopDaemon("note-oc end");
    await shutdown();
}
process.exit(process.exitCode ?? 0);
