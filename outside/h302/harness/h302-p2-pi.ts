// Seat h302, joint P2 (Pi): the memory tool's other actions and the note tool, through the Pi plugin of this tree's
// release against a daemon that runs already: create, get, revise, search, archive, search, note write, note read.
// Usage (from packages/e2e-tests of a release's tree): bun h302-p2-pi.ts <connection file> <out file>
import { rmSync, writeFileSync } from "node:fs";
import { PiTestHarness } from "./src/pi-harness";
import { createPiIsolatedEnv } from "./src/pi-runner/spawn";
import { runScriptedPiToolCall } from "./src/scripted-pi-tool-call";

const [connectionFile, outFile] = process.argv.slice(2);
const out: Record<string, unknown> = { harness: "pi" };
const cut = (value: unknown, n: number): string => String(value).slice(0, n);
const env = createPiIsolatedEnv();
let h: PiTestHarness | undefined;

async function call(name: string, tool: string, input: Record<string, unknown>): Promise<string | null> {
    try {
        const result = await runScriptedPiToolCall(h as PiTestHarness, tool, input);
        out[name] = cut(result, 500);
        return result;
    } catch (error) {
        out[`${name}_error`] = cut(error, 600);
        return null;
    }
}

try {
    h = await PiTestHarness.create({ env, eidnaraConfig: { host: { connection_file: connectionFile } } });
    const created = await call("create", "eidnara_memory", {
        action: "create",
        content: "h302 rule: the mooring lines are doubled in a gale",
        category: "PROJECT_RULES",
    });
    const id = /"objectId":"(mem_[0-9a-f]{32})"/.exec(created ?? "")?.[1];
    out.id = id ?? null;
    if (id) {
        const got = await call("get", "eidnara_memory", { action: "get", objectIds: [id] });
        out.get_has_text = got?.includes("the mooring lines are doubled in a gale") ?? false;
        const revised = await call("revise", "eidnara_memory", {
            action: "revise",
            objectId: id,
            content: "h302 rule: the mooring lines are tripled in a gale",
            category: "PROJECT_RULES",
        });
        const head = /"objectId":"(mem_[0-9a-f]{32})"/.exec(revised ?? "")?.[1] ?? id;
        const found = await call("search_after_revise", "eidnara_search", { query: "mooring lines gale", sources: ["memory"] });
        out.search_after_revise_texts = {
            tripled: found?.includes("tripled in a gale") ?? false,
            doubled: found?.includes("doubled in a gale") ?? false,
        };
        await call("archive", "eidnara_memory", { action: "archive", objectId: head, reason: "h302 probe ends this rule" });
        const after = await call("search_after_archive", "eidnara_search", { query: "mooring lines gale", sources: ["memory"] });
        out.search_after_archive_texts = {
            tripled: after?.includes("tripled in a gale") ?? false,
            doubled: after?.includes("doubled in a gale") ?? false,
        };
    }
    await call("note_write", "eidnara_note", { action: "write", content: "h302 note: check the bilge pump on Friday" });
    const read = await call("note_read", "eidnara_note", { action: "read" });
    out.note_read_has_text = read?.includes("check the bilge pump on Friday") ?? false;
} catch (error) {
    out.create_harness_error = cut(error, 2000);
} finally {
    await h?.dispose().catch(() => undefined);
    rmSync(env.baseDir, { recursive: true, force: true });
}
writeFileSync(outFile as string, `${JSON.stringify(out)}\n`);
console.log(`H302-RESULT ${JSON.stringify(out)}`);
process.exit(0);
