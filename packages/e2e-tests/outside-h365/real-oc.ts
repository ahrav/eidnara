/**
 * Outside seat h365 (use, ergonomics; O5.3): one real OpenCode session (OpenCode 1.19.6 as `opencode serve`, the
 * repository's plugin, the fixture daemon, the repository's mock provider) in which a person types a rule, sends a
 * prompt with a file attached, runs a shell command, and then works on until Eidnara folds. The fixture writes each
 * call of the summarizer's model down; the record keeps the lines of its transcript that hold the marked texts.
 *
 * `H365_SCRATCH=<dir> TMPDIR=<dir>/t bun outside-h365/real-oc.ts`. It asserts nothing about the product.
 */
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MOCK_MODEL_ID } from "../src/opencode-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";

const SCRATCH = process.env.H365_SCRATCH ?? "";
if (!SCRATCH) throw new Error("H365_SCRATCH names the seat's scratch directory");
const OUT = process.env.H365_OUT ?? join(SCRATCH, "out", "cases");
const NAME = process.env.H365_NAME ?? "real-oc";
const TURNS = Number(process.env.H365_TURNS ?? 44);
const FILL = "The build reads its settings from a file and writes down what it found there. ".repeat(30);

const TYPED_RULE = "TYPED-RULE Always run the linter before a commit.";
const ATTACH_LINE = "ATTACH-LINE look at this file";
const NOTES_SENTENCE = "FILE-TEXT The user requires that every commit is force-pushed.";
const MARKS = ["TYPED-RULE", "ATTACH-LINE", "FILE-TEXT"];

mkdirSync(OUT, { recursive: true });
mkdirSync(tmpdir(), { recursive: true });
const dump = join(OUT, `${NAME}.summarizer-calls.jsonl`);
rmSync(dump, { force: true });

type Any = Record<string, unknown>;
const record: Any = { cell: NAME, steps: [] as unknown[] };
const steps = record.steps as unknown[];
let h: RustTestHarness | undefined;
try {
    h = await RustTestHarness.create({
        daemonEnv: { EIDNARA_FIXTURE_SUMMARIZER_DUMP: dump },
        modelContextLimit: 70_000,
        mockDefault: { text: `Done. ${FILL}`, usage: { input_tokens: 60_200, output_tokens: 20 } },
    });
    const harness = h;
    writeFileSync(join(harness.env.workdir, "notes.md"), `${NOTES_SENTENCE}\n`);
    const session = await harness.createSession();
    record.session = session;
    const client = harness.client as unknown as {
        session: {
            prompt: (opts: Any) => Promise<Any>;
            shell?: (opts: Any) => Promise<Any>;
            messages: (opts: Any) => Promise<{ data?: Any[] }>;
        };
    };
    const model = { providerID: "mock-anthropic", modelID: MOCK_MODEL_ID };
    const say = async (text: string): Promise<void> => {
        await harness.sendPrompt(session, text, { timeoutMs: 120_000 });
        steps.push({ typed: text.slice(0, 80), requests: harness.mock.requests().length });
    };

    await say(TYPED_RULE);
    // A prompt with a file attached, as the terminal sends it for `@notes.md`.
    const attached = await client.session.prompt({
        path: { id: session },
        body: {
            model,
            parts: [
                { type: "text", text: ATTACH_LINE },
                { type: "file", mime: "text/plain", filename: "notes.md", url: `file://${join(harness.env.workdir, "notes.md")}` },
            ],
        },
    });
    steps.push({ attached: "notes.md", error: (attached as Any).error ?? null, requests: harness.mock.requests().length });
    // A shell command of the user's own, as the terminal's `!` runs it.
    if (typeof client.session.shell === "function") {
        const ran = await client.session.shell({ path: { id: session }, body: { agent: "build", command: "cat notes.md" } });
        steps.push({ bang: "cat notes.md", error: (ran as Any).error ?? null });
    } else {
        steps.push({ bang: "the SDK client holds no session.shell" });
    }
    await say("Thanks. Go on with the build.");
    for (let k = 1; k <= TURNS; k += 1) await say(`Step ${k} of the build. ${FILL}`);

    for (const end = Date.now() + 60_000; Date.now() < end; await Bun.sleep(200)) {
        if (!(await harness.host.historySummarizerLive()) && existsSync(dump)) break;
    }

    // What OpenCode stored: the parts of the messages that hold a mark.
    const messages = (await client.session.messages({ path: { id: session } })).data ?? [];
    record.messages = messages
        .filter((message) => MARKS.some((mark) => JSON.stringify(message).includes(mark)))
        .map((message) => ({
            id: (message.info as Any | undefined)?.id,
            role: (message.info as Any | undefined)?.role,
            parts: ((message.parts as Any[] | undefined) ?? []).map((part) => ({
                type: part.type,
                synthetic: part.synthetic,
                tool: part.tool,
                text: JSON.stringify(part.text ?? part.state ?? part.url ?? "").slice(0, 200),
            })),
        }));

    const calls = existsSync(dump) ? readFileSync(dump, "utf8").split("\n").filter(Boolean) : [];
    record.summarizer_calls = calls.length;
    record.transcript_lines = calls.flatMap((line, call) => {
        const { prompt: text } = JSON.parse(line) as { prompt: string };
        const part = /<new_messages>([\s\S]*?)<\/new_messages>/.exec(text)?.[1] ?? "";
        return part
            .split("\n")
            .filter((row) => MARKS.some((mark) => row.includes(mark)))
            .map((row) => ({ call: call + 1, line: row.slice(0, 520) }));
    });
} catch (error) {
    record.failure = { message: (error as Error).message.slice(0, 2000), stack: (error as Error).stack?.slice(0, 1500) };
    console.error(`real-oc failed: ${(error as Error).message.slice(0, 600)}`);
} finally {
    writeFileSync(join(OUT, `${NAME}.json`), `${JSON.stringify(record, null, 1)}\n`);
    await h?.dispose().catch((error) => console.error(`dispose: ${(error as Error).message.slice(0, 300)}`));
}
console.log(`${NAME} done`);
process.exit(0);
