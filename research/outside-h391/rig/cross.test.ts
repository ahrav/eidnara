// Seat h391: the other harness. Files are named and read in a Pi session; an OpenCode 1.19.6 session of the same
// folder, on the same daemon, is read for the list. Then a file is named and read in OpenCode, and a new Pi session
// is read for it. The README promises the recording for Pi alone.
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { expect, it } from "bun:test";
import { RustTestHarness } from "../../../packages/e2e-tests/src/rust-harness.ts";
import { listed } from "./lines.ts";
import { blockOf, type Call, elementLines, type Message, namedRows, resultsBehindNewestTyped, Rig } from "./lib.ts";

const read = (file: string): Call => ({ tool: "read", input: { path: file } });

it("reads the list in the other harness", async () => {
    const rig = await Rig.start(process.env.H391_NAME ?? "cross", { history_summarizer: { module_model: "fixture/deterministic" } });
    const rows: Array<Record<string, unknown>> = [];
    let oc: RustTestHarness | null = null;
    try {
        const root = rig.project("cross", { "NOTICE.txt": "a project\n", "src/a.rs": "// a\n", "src/b.rs": "// b\n", "src/c.rs": "// c, h391crossc\n" });
        const s1 = await rig.open(root);
        for (const file of ["src/a.rs", "src/b.rs"]) await s1.say("pi.name", `Please read ${file} and keep it in mind.`, [read(file)], "Read.");
        await rig.settle(2_000);
        await s1.close();
        rows.push({ step: "Pi named and read two files", recorded: namedRows(rig.dataDir).map((row) => row.path) });

        const base = join(rig.env.baseDir, "oc");
        for (const dir of ["config", "data", "cache"]) mkdirSync(join(base, dir), { recursive: true });
        const stack = rig.stack;
        oc = await RustTestHarness.createWithHost(
            { env: { configDir: join(base, "config"), dataDir: join(base, "data"), cacheDir: join(base, "cache"), workdir: root } },
            async () => ({ connectionFile: String(stack.connectionFile), hostLog: () => stack.hostLog(), stop: async () => undefined }),
        );
        const main = () => (oc as RustTestHarness).mainRequests().at(-1)?.body as Record<string, unknown> | undefined;
        const sid = await oc.createSession();
        await oc.sendPrompt(sid, "What should I know before I start?");
        const first = blockOf(main() ?? {});
        rig.record("opencode-first-block.txt", first);
        rows.push({ step: "an OpenCode session of the same folder, its first request", blockBytes: first.length, given: elementLines(first, "NAMED_FILES"), changedDocs: elementLines(first, "CHANGED_DOCS") });

        // OpenCode's own read, scripted: one call behind the typed sentence, then an answer.
        let called = false;
        oc.mock.addMatcher((body) => {
            const tools = Array.isArray(body.tools) ? (body.tools as Array<{ name?: string }>) : [];
            const { results, typed } = resultsBehindNewestTyped((body.messages ?? []) as Message[]);
            if (!typed.includes("src/c.rs") || !tools.some((tool) => tool?.name === "read")) return null;
            if (results.length === 0 && !called) {
                called = true;
                return { content: [{ type: "tool_use", id: "toolu_h391_oc_1", name: "read", input: { filePath: join(root, "src/c.rs") } }], stop_reason: "tool_use" as const, usage: { input_tokens: 2_000, output_tokens: 20 } };
            }
            return { text: "Read.", usage: { input_tokens: 2_000, output_tokens: 20 } };
        });
        await oc.sendPrompt(sid, "Please read src/c.rs and keep it in mind.");
        const behind = resultsBehindNewestTyped(((main() ?? {}).messages ?? []) as Message[]);
        rows.push({ step: "OpenCode: a file named and read", toolCalled: called, result: behind.results.map((result) => result.slice(0, 80).replaceAll("\n", " | ")) });
        await rig.settle(3_000);
        rows.push({ step: "the records behind OpenCode's read", recorded: namedRows(rig.dataDir).map((row) => row.path) });
        const s2 = await rig.open(root);
        const turn = await s2.say("pi.next", "What should I know before I start?", [], "Nothing more.");
        await s2.close();
        rows.push({ step: "a new Pi session behind it", given: turn.named.map(listed) });
        rig.record("cross.json", rows);
        for (const row of rows) console.log(JSON.stringify(row).slice(0, 600));
        expect(rows.length).toBe(5);
    } finally {
        rig.record("cross.json", rows);
        await oc?.dispose().catch((error) => rig.record("oc-dispose-error.txt", String(error)));
        await rig.stop(process.env.H391_KEEP === "1");
    }
}, 900_000);
