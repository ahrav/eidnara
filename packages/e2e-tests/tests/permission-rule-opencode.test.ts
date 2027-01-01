import { describe, expect, it } from "bun:test";
import { createdId } from "../src/memory-tool-results";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { RustTestHarness } from "../src/rust-harness";
import { RustPassCursor } from "../src/rust-pass-cursor";
import { DEFAULT_SCRIPTED_TOOL_USAGE, publishedToolName } from "../src/scripted-tool-call";

const prereqs = RustTestHarness.detectPrereqs();
const TOOL = "eidnara_memory";

/** A question that OpenCode holds open for the person. */
interface Question {
    id: string;
    permission: string;
    patterns: string[];
}

interface CallOutcome {
    /** The questions put during the call, as permission and patterns. */
    asked: string[];
    applied: boolean;
    /** The tool's answer; empty where the write was rejected. */
    output: string;
}

let calls = 0;

function permissionApi(h: RustTestHarness, path: string, init?: RequestInit): Promise<Response> {
    const directory = encodeURIComponent(h.env.workdir);
    return fetch(`${h.opencode.url}/permission${path}?directory=${directory}`, init);
}

/** One turn in which the scripted model makes one `eidnara_memory` call and the person gives `reply` to each question. */
async function memoryCall(
    h: RustTestHarness,
    sessionId: string,
    input: Record<string, unknown>,
    reply: "once" | "always" | "reject",
): Promise<CallOutcome> {
    const callId = `toolu_permission_${++calls}`;
    let called = false;
    h.resetMock();
    h.mock.addMatcher((body) => {
        if (called || publishedToolName(body, TOOL) === null) return null;
        called = true;
        return {
            content: [{ type: "tool_use", id: callId, name: TOOL, input }],
            stop_reason: "tool_use" as const,
            usage: DEFAULT_SCRIPTED_TOOL_USAGE,
        };
    });
    h.mock.setDefault({ text: "Done.", usage: DEFAULT_SCRIPTED_TOOL_USAGE });

    const questions = new Map<string, Question>();
    let settled = false;
    const turn = h.sendPrompt(sessionId, "Keep the project's memory up to date.").finally(() => {
        settled = true;
    });
    const person = async () => {
        while (!settled) {
            const open = await permissionApi(h, "");
            expect(open.status).toBe(200);
            for (const question of (await open.json()) as Question[]) {
                if (questions.has(question.id)) continue;
                questions.set(question.id, question);
                const answered = await permissionApi(h, `/${question.id}/reply`, {
                    method: "POST",
                    headers: { "content-type": "application/json" },
                    body: JSON.stringify({ reply }),
                });
                expect(answered.status).toBe(200);
            }
            await Bun.sleep(100);
        }
    };
    await Promise.all([turn, person()]);

    const messages = (await h.client.session.messages({ path: { id: sessionId } })).data as Array<{
        parts: Array<{ callID?: string; state?: { status: string; output?: string } }>;
    }>;
    const state = messages
        .flatMap(({ parts }) => parts)
        .find((part) => part.callID === callId)?.state;
    // A call that never ran would read as one with no question.
    expect(["completed", "error"]).toContain(state?.status ?? "not called");
    const output = state?.output ?? "";
    return {
        asked: [...questions.values()].map((q) => `${q.permission}: ${q.patterns.join(", ")}`),
        applied: output.includes('"outcome":"applied"'),
        output,
    };
}

/** Five writes of the agent in one session of a real OpenCode that runs under `openCodeConfigExtra`; the plugin's log holds no word of what they wrote. */
async function fiveWrites(openCodeConfigExtra: Record<string, unknown>): Promise<CallOutcome[]> {
    const h = await RustTestHarness.create({ openCodeConfigExtra });
    try {
        await awaitStore(h.host, h.env.workdir);
        const session = await h.createSession();
        const A = "Release notes are written in the present tense.";
        const B = "The staging database is read-only on Fridays.";
        // A create of words that stand is answered with the memory that holds them and writes nothing, so each create has words of its own.
        const C = "Changelog entries name the pull request.";
        const create = (content: string) => ({
            action: "create",
            category: "PROJECT_RULES",
            content,
        });
        const first = await memoryCall(h, session, create(A), "once");
        const again = await memoryCall(h, session, create(C), "always");
        const other = await memoryCall(h, session, create(B), "reject");
        const revised = await memoryCall(
            h,
            session,
            { action: "revise", objectId: createdId(first.output), content: `${A} Always.` },
            "reject",
        );
        // An applied revise retires A's id, so the archive of that id applies only where no revise was made.
        const archived = await memoryCall(
            h,
            session,
            { action: "archive", objectId: createdId((revised.applied ? revised : first).output) },
            "once",
        );
        // The plugin writes its log on a timer, and a settled read holds what the five turns logged: each turn's pass at the least.
        const logged = await RustPassCursor.settle(h);
        expect(logged.start).toBeGreaterThanOrEqual(5);
        const log = h.diagnosticLog();
        expect([A, B, C].filter((text) => log.includes(text))).toEqual([]);
        return [first, again, other, revised, archived];
    } finally {
        await h.dispose();
    }
}

describe.skipIf(!prereqs.ok)("a permission rule for eidnara_memory in a real OpenCode", () => {
    it('asks before each write under "ask", takes "always" for the action, and drops a rejected write', async () => {
        const writes = await fiveWrites({ permission: { [TOOL]: "ask" } });
        expect(writes.map(({ asked }) => asked)).toEqual([
            [`${TOOL}: create`],
            [`${TOOL}: create`],
            [],
            [`${TOOL}: revise`],
            [`${TOOL}: archive`],
        ]);
        expect(writes.map(({ applied }) => applied)).toEqual([true, true, true, false, true]);
    }, 600_000);

    it("holds a rule by action for that action alone", async () => {
        const writes = await fiveWrites({
            permission: { [TOOL]: { "*": "allow", revise: "deny" } },
        });
        expect(writes.map(({ asked }) => asked)).toEqual([[], [], [], [], []]);
        expect(writes.map(({ applied }) => applied)).toEqual([true, true, true, false, true]);
    }, 600_000);

    it("asks nothing and makes each write with no rule", async () => {
        const writes = await fiveWrites({});
        expect(writes.map(({ asked }) => asked)).toEqual([[], [], [], [], []]);
        expect(writes.map(({ applied }) => applied)).toEqual([true, true, true, true, true]);
    }, 600_000);
});
