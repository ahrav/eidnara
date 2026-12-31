/**
 * Outside seat h406 (explore, system; O5.3): one real OpenCode session (`opencode serve`, the repository's plugin,
 * the fixture daemon of this branch, the repository's mock provider) in which a person types a rule and then works
 * on until Eidnara folds several times. At the end the record holds what the daemon's ledger of this branch says of
 * each answer: whether the request behind it named it as applied, and by which member.
 *
 * The frame of the run is borrowed from seat h365's `packages/e2e-tests/outside-h365/real-oc.ts` on
 * `eid-outside/eid-1/outside-h365-ergonomics` (fa70716d1f).
 *
 * `H406_SCRATCH=<dir> TMPDIR=<dir>/t bun outside-h406/real-oc.ts`. Options by environment: `H406_NAME`, `H406_TURNS`
 * (default 30), `H406_RESTART_AT` (a comma list of prompt numbers behind which `opencode serve` is ended and begun
 * anew on the same data), `H406_UNDO_AT` (prompt numbers behind which the user takes the last turn back and types
 * it again). No part of a tree that lands; it asserts nothing about the product.
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { RustTestHarness } from "../src/rust-harness";
import { publishedToolName } from "../src/scripted-tool-call";
import { ledgerLines, passLines, summarize } from "./ledger";

const SCRATCH = process.env.H406_SCRATCH ?? "";
if (!SCRATCH) throw new Error("H406_SCRATCH names the seat's scratch directory");
const OUT = process.env.H406_OUT ?? join(SCRATCH, "out");
const NAME = process.env.H406_NAME ?? "real-oc";
const TURNS = Number(process.env.H406_TURNS ?? 30);
const list = (name: string) => new Set((process.env[name] ?? "").split(",").filter(Boolean).map(Number));
const RESTART_AT = list("H406_RESTART_AT");
const UNDO_AT = list("H406_UNDO_AT");
/** Tool calls that the model makes in each turn behind the first two, each a request of its own with a pass ahead of it. */
const TOOLS = Number(process.env.H406_TOOLS ?? 0);
/** `size`: the mock provider says that it counted each request at its bytes divided by 3.5, in place of 60,200 tokens always. */
const USAGE_BY_SIZE = process.env.H406_USAGE === "size";
const FILL = "The build reads its settings from a file and writes down what it found there. ".repeat(30);

mkdirSync(OUT, { recursive: true });
mkdirSync(tmpdir(), { recursive: true });

type Any = Record<string, unknown>;
const record: Any = { cell: NAME, turns: TURNS, restart_at: [...RESTART_AT], undo_at: [...UNDO_AT], steps: [] as unknown[] };
const steps = record.steps as unknown[];
let h: RustTestHarness | undefined;
try {
    h = await RustTestHarness.create({
        ...(process.env.H406_SERVE_AT_CONFIRMATION ? { daemonEnv: { EIDNARA_H406_SERVE_AT_CONFIRMATION: process.env.H406_SERVE_AT_CONFIRMATION } } : {}),
        modelContextLimit: 70_000,
        mockDefault: { text: `Done. ${FILL}`, usage: { input_tokens: 60_200, output_tokens: 20 } },
    });
    const harness = h;
    let toolsLeft = 0;
    let toolCalls = 0;
    harness.mock.addMatcher((body) => {
        if (toolsLeft <= 0) return null;
        const name = publishedToolName(body, "bash");
        if (!name) return null;
        toolsLeft -= 1;
        toolCalls += 1;
        return {
            content: [{ type: "tool_use", id: `toolu_h406_${toolCalls}`, name, input: { command: `echo step ${toolCalls}`, description: "prints a word" } }],
            stop_reason: "tool_use" as const,
            usage: { input_tokens: 60_200, output_tokens: 20 },
        };
    });
    if (USAGE_BY_SIZE)
        harness.mock.addMatcher((body) => ({
            text: `Done. ${FILL}`,
            usage: { input_tokens: Math.ceil(JSON.stringify(body.messages ?? []).length / 3.5), output_tokens: 20 },
        }));
    const session = await harness.createSession();
    record.session = session;
    const say = async (text: string): Promise<void> => {
        await harness.sendPrompt(session, text, { timeoutMs: 120_000 });
        steps.push({ typed: text.slice(0, 60), requests: harness.mock.requests().length });
    };

    await say("Always run the linter before a commit.");
    await say("Thanks. Go on with the build.");
    for (let k = 1; k <= TURNS; k += 1) {
        toolsLeft = TOOLS;
        await say(`Step ${k} of the build. ${FILL}`);
        if (UNDO_AT.has(k)) {
            const messages = await harness.listMessages(session);
            const lastUser = [...messages].reverse().find((message) => (message as Any).role === "user" || ((message as Any).info as Any | undefined)?.role === "user");
            const id = ((lastUser as Any | undefined)?.id ?? ((lastUser as Any | undefined)?.info as Any | undefined)?.id) as string | undefined;
            if (id) {
                await harness.revertMessage(session, id);
                steps.push({ undone_behind: k, message: id });
                await say(`Step ${k} of the build, typed again. ${FILL}`);
            } else steps.push({ undone_behind: k, message: null });
        }
        if (RESTART_AT.has(k)) {
            await harness.restart();
            steps.push({ restarted_behind: k });
        }
    }

    for (const end = Date.now() + 60_000; Date.now() < end; await Bun.sleep(200)) {
        if (!(await harness.host.historySummarizerLive())) break;
    }
    const identity = { project_root: harness.env.workdir, harness: "opencode", session };
    const status = await harness.host.contextRequest(identity, { method: "session.status", session_id: session, include_history_segments_after_seq: -1 });
    record.segments = ((status.history_segments as { start_message_id: string; end_message_id: string }[] | undefined) ?? []).map(
        (segment) => `${segment.start_message_id}..${segment.end_message_id}`,
    );
    record.edit_confirmation = status.edit_confirmation ?? null;
    await Bun.sleep(1_500);
    const ledger = ledgerLines(harness.host.hostLog(), session);
    const passes = passLines(readFileSync(harness.logPath, "utf8"));
    record.ledger = ledger;
    record.passes = passes;
    record.summary = summarize(ledger, passes);
    record.provider_requests = harness.mock.requests().length;
    record.tool_calls = toolCalls;
} catch (error) {
    record.failure = { message: (error as Error).message.slice(0, 2000), stack: (error as Error).stack?.slice(0, 1500) };
    console.error(`${NAME} failed: ${(error as Error).message.slice(0, 600)}`);
} finally {
    writeFileSync(join(OUT, `${NAME}.json`), `${JSON.stringify(record, null, 1)}\n`);
    await h?.dispose().catch((error) => console.error(`dispose: ${(error as Error).message.slice(0, 300)}`));
}
console.log(`${NAME} done: ${JSON.stringify(record.summary ?? record.failure)}`);
process.exit(0);
