// Seat h302, joints C and F in OpenCode: the OpenCode plugin of this tree's release at the direct-host fixture of
// another build. First a typed sentence and the fixture's capture queue, then a session of 16 turns at a window of
// 20,000 tokens, folded by the fixture's deterministic summarizer, with the marks that each request still holds.
// Usage (from packages/e2e-tests of a release's tree): bun h302-cf-oc.ts <fixture binary> <out file>
import { Database } from "bun:sqlite";
import { readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { RustTestHarness } from "./src/rust-harness";
import { HermeticHostStack } from "./src/rust-runner/hermetic-host";

const [fixtureBin, outFile] = process.argv.slice(2);
const TURNS = 16;
const out: Record<string, unknown> = { harness: "opencode", turns: [] };
const cut = (value: unknown, n: number): string => String(value).slice(0, n);
const mark = (n: number): string => `MARK-${String(n).padStart(3, "0")}`;
const ballast = (n: number): string =>
    Array.from({ length: 120 }, (_, i) => `the ${mark(n)} cargo list holds crate ${i} of the hold`).join(". ");

function captureRows(dataDir: string): Array<{ role: unknown; text: unknown }> {
    for (const name of readdirSync(dataDir, { recursive: true, encoding: "utf8" })) {
        if (!/\.(db|sqlite|sqlite3)$/.test(name)) continue;
        const db = new Database(join(dataDir, name), { readonly: true });
        try {
            const table = db
                .query("SELECT name FROM sqlite_master WHERE type='table' AND name='memory_capture_jobs'")
                .get();
            if (!table) continue;
            return db.query("SELECT role, text FROM memory_capture_jobs ORDER BY rowid").all() as Array<{
                role: unknown;
                text: unknown;
            }>;
        } finally {
            db.close();
        }
    }
    return [];
}

function textOf(message: unknown): string {
    const content = (message as { content?: unknown } | null)?.content;
    if (typeof content === "string") return content;
    if (!Array.isArray(content)) return "";
    return content
        .map((part) => (typeof (part as { text?: unknown })?.text === "string" ? (part as { text: string }).text : ""))
        .join("\n");
}

let h: RustTestHarness | undefined;
let dataDir = "";
try {
    h = (await RustTestHarness.createWithHost(
        { modelContextLimit: 20_000, eidnaraConfig: { memory: { enabled: true, auto_capture: true } } },
        async (env) => {
            dataDir = env.dataDir;
            return HermeticHostStack.start({
                dataDir: env.dataDir,
                fixtureBin: fixtureBin as string,
                startTimeoutMs: 120_000,
                daemonConfig: {
                    history_summarizer: { module_model: "fixture/deterministic" },
                    memory: { auto_capture: true },
                },
            });
        },
    )) as unknown as RustTestHarness;
    const harness = h as unknown as {
        mock: { setDefault(r: unknown): void };
        createSession(): Promise<string>;
        sendPrompt(sessionId: string, text: string): Promise<unknown>;
        mainRequests(): Array<{ body: { messages?: unknown[]; system?: unknown } }>;
    };
    // Joint C: one typed sentence in a session of its own.
    const first = await harness.createSession();
    harness.mock.setDefault({
        text: "Noted.",
        usage: { input_tokens: 100, output_tokens: 10, cache_creation_input_tokens: 100 },
    });
    try {
        await harness.sendPrompt(first, "Always check the tide table before the ferry sails.");
        let rows: Array<{ role: unknown; text: unknown }> = [];
        for (let i = 0; i < 100; i++) {
            rows = captureRows(dataDir);
            if (rows.some((row) => row.role === "user")) break;
            await Bun.sleep(100);
        }
        out.capture_rows = rows.map((row) => ({ role: row.role, text: cut(row.text, 60) }));
    } catch (error) {
        out.capture_error = cut(error, 800);
    }
    // Joint F: a second session, long enough to be folded.
    const second = await harness.createSession();
    const turns = out.turns as unknown[];
    for (let n = 1; n <= TURNS; n++) {
        harness.mock.setDefault({
            text: `answer to ${mark(n)}`,
            usage: { input_tokens: 1_400 * n, output_tokens: 20, cache_creation_input_tokens: 0 },
        });
        try {
            await harness.sendPrompt(second, `${mark(n)} question. ${ballast(n)}`);
        } catch (error) {
            turns.push({ n, error: cut(error, 500) });
            break;
        }
        const request = harness.mainRequests().at(-1);
        const messages = request?.body.messages ?? [];
        const whole = JSON.stringify(messages);
        const m0 = textOf(messages[0]);
        turns.push({
            n,
            messages: messages.length,
            m0_history: m0.includes("<session-history>"),
            m0_bytes_of_history: m0.includes("<session-history>")
                ? m0.slice(m0.indexOf("<session-history>"), m0.indexOf("</session-history>")).length
                : 0,
            marks_as_questions: Array.from({ length: n }, (_, i) => i + 1).filter((k) =>
                whole.includes(`${mark(k)} question`),
            ).length,
            marks_anywhere: Array.from({ length: n }, (_, i) => i + 1).filter((k) => whole.includes(mark(k))).length,
        });
    }
} catch (error) {
    out.error = cut(error, 2500);
} finally {
    await h?.dispose().catch((error: unknown) => {
        out.dispose_error = cut(error, 300);
    });
}
writeFileSync(outFile as string, `${JSON.stringify(out)}\n`);
console.log(`H302-RESULT ${JSON.stringify(out)}`);
process.exit(0);
