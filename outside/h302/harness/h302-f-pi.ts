// Seat h302, joint F (Pi): a session long enough to be folded, through the Pi plugin of this tree's release at the
// direct-host fixture of another build, whose summarizer is the fixture's deterministic one. Behind each turn it
// records which of the turns' marks the provider's request still holds, and the head of the first message.
// Usage (from packages/e2e-tests of a release's tree): bun h302-f-pi.ts <fixture binary> <out file> [turns]
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { PiTestHarness } from "./src/pi-harness";
import { awaitStore } from "./src/pi-runner/rust-fixture";
import { createPiIsolatedEnv } from "./src/pi-runner/spawn";
import { HermeticHostStack } from "./src/rust-runner/hermetic-host";

const [fixtureBin, outFile, turnsArg] = process.argv.slice(2);
const TURNS = Number(turnsArg ?? "16");
const WINDOW = 20_000;
const out: Record<string, unknown> = { harness: "pi", turns: [] };
const cut = (value: unknown, n: number): string => String(value).slice(0, n);
const mark = (n: number): string => `MARK-${String(n).padStart(3, "0")}`;
const ballast = (n: number): string =>
    Array.from({ length: 120 }, (_, i) => `the ${mark(n)} cargo list holds crate ${i} of the hold`).join(". ");

function textOf(message: unknown): string {
    const content = (message as { content?: unknown } | null)?.content;
    if (typeof content === "string") return content;
    if (!Array.isArray(content)) return "";
    return content
        .map((part) => (typeof (part as { text?: unknown })?.text === "string" ? (part as { text: string }).text : ""))
        .join("\n");
}

const hostRoot = realpathSync(mkdtempSync(join(tmpdir(), "h302f-")));
const dataDir = join(hostRoot, "data");
mkdirSync(dataDir, { recursive: true });
const env = createPiIsolatedEnv();
let stack: HermeticHostStack | undefined;
let h: PiTestHarness | undefined;
try {
    stack = await HermeticHostStack.start({
        dataDir,
        fixtureBin: fixtureBin as string,
        startTimeoutMs: 120_000,
        daemonConfig: {
            history_summarizer: { module_model: "fixture/deterministic" },
            memory: { auto_capture: false },
        },
    });
    await awaitStore(stack, env.workdir);
    h = await PiTestHarness.create({
        env,
        modelContextLimit: WINDOW,
        eidnaraConfig: { host: { connection_file: stack.connectionFile }, memory: { auto_capture: false } },
    });
    const turns = out.turns as unknown[];
    for (let n = 1; n <= TURNS; n++) {
        h.mock.setDefault({
            text: `answer to ${mark(n)}`,
            usage: { input_tokens: 1_400 * n, output_tokens: 20, cache_creation_input_tokens: 0 },
        });
        try {
            await h.sendPrompt(`${mark(n)} question. ${ballast(n)}`, { timeoutMs: 120_000 });
        } catch (error) {
            turns.push({ n, error: cut(error, 600) });
            break;
        }
        const request = h.mock.lastRequest() as { body: { messages?: unknown[] } } | null;
        const messages = request?.body.messages ?? [];
        const whole = JSON.stringify(messages);
        const m0 = textOf(messages[0]);
        const held = Array.from({ length: n }, (_, i) => i + 1).filter((k) => whole.includes(`${mark(k)} question`));
        turns.push({
            n,
            messages: messages.length,
            bytes: whole.length,
            m0_bytes: m0.length,
            m0_history: m0.includes("<session-history>"),
            marks_as_questions: held.length,
            first_mark_held: held[0] ?? null,
            marks_anywhere: Array.from({ length: n }, (_, i) => i + 1).filter((k) => whole.includes(mark(k))).length,
        });
        if (n === TURNS) out.m0_head_at_end = cut(m0, 1500);
    }
} catch (error) {
    out.error = cut(error, 2500);
} finally {
    await h?.dispose().catch(() => undefined);
    await stack?.stop().catch(() => undefined);
    rmSync(env.baseDir, { recursive: true, force: true });
    rmSync(hostRoot, { recursive: true, force: true });
}
writeFileSync(outFile as string, `${JSON.stringify(out)}\n`);
console.log(`H302-RESULT ${JSON.stringify(out)}`);
process.exit(0);
