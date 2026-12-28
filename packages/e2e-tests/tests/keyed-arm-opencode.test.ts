/**
 * The keyed arm of OpenCode: one scripted text turn over an invented project, with the two tools of the log's server in
 * the first call of OpenCode's agent and nothing of Eidnara loaded. OpenCode titles the session through a call that the
 * gateway forwards; the test answers it, and any other forwarded call fails. No daemon runs and no credential is set.
 */
import { describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { armSpec, keyedToolName, OpencodeArm } from "../src/ab-eval/arms";
import { type CallRecord, type ConverseBody, classify } from "../src/ab-eval/gateway";
import { lookup } from "../src/ab-eval/keyed-log";
import { sharedKeep } from "../src/ab-eval/sandbox";
import { CONVERSATION_ANSWER } from "../src/bedrock-peer/answers";
import { pinnedOpencodeOnPath } from "../src/bedrock-peer/harness-runtime";

const opencode = pinnedOpencodeOnPath();
const USER = "Say hello to the invented project.";

async function* titled() {
    yield { messageStart: { role: "assistant" } };
    yield { contentBlockDelta: { contentBlockIndex: 0, delta: { text: CONVERSATION_ANSWER } } };
    yield { contentBlockStop: { contentBlockIndex: 0 } };
    yield { messageStop: { stopReason: "end_turn" } };
    yield { metadata: { usage: { inputTokens: 1, outputTokens: 1, totalTokens: 2 } } };
}

describe.skipIf(!opencode.ok)("the keyed arm of OpenCode", () => {
    it("offers the two tools in its agent's first call and logs the turn it lived", async () => {
        const root = realpathSync(mkdtempSync(join(tmpdir(), "keyed-oc-")));
        const workdir = join(root, "work");
        mkdirSync(workdir);
        const calls: CallRecord[] = [];
        const refused: unknown[] = [];
        const arm = new OpencodeArm(armSpec("oc-keyed"), {
            root,
            resultsDir: root,
            workdir,
            sandboxDir: "",
            enforceWindow: true,
            onCall: (record) => calls.push(record),
            fixtureBin: "/nonexistent/fixture",
            upstream: async (command) => {
                if (classify({ ...command.input } as ConverseBody) === "title")
                    return { stream: titled() };
                refused.push(command.input);
                throw new Error("the keyed arm of OpenCode forwards its title call alone");
            },
        });
        try {
            await arm.start();
            await arm.openSession(0);
            arm.setTurn({
                key: "0:0",
                turn: {
                    index: 0,
                    kind: "filler",
                    user: USER,
                    steps: [{ kind: "text", text: "Hello." }],
                    factIds: [],
                },
                probe: null,
                deadlineAt: Date.now() + 120_000,
            });
            const { answer, error } = await arm.prompt(USER, 120_000);
            expect({ answer, error }).toEqual({ answer: "Hello.", error: undefined });
            expect(refused).toEqual([]);
            // The title call offers no tool and can come in ahead of the agent's.
            const offered = calls.find((call) => call.caller !== "title")?.toolsOffered ?? [];
            expect(offered).toContain("keyed_lookup");
            expect(offered).toContain("keyed_search");
            expect(offered.filter((name) => name.includes("keyed"))).toEqual([
                keyedToolName("opencode", "lookup"),
                keyedToolName("opencode", "search"),
            ]);
            expect(offered.filter((name) => name.includes("eidnara"))).toEqual([]);
            expect(() => arm.assertAlive("0:0")).not.toThrow();
            expect(arm.hostPid()).toBeUndefined();
            // The arm's sandbox shows the server's Bun to the harness.
            expect(sharedKeep([arm.spec])).toContain(dirname(process.execPath));
            const row = { id: "0:0", session: 0, turn: 0, user: USER, answer };
            arm.logTurn(row);
            expect(lookup(join(arm.keyedDir, "turns.jsonl"), { id: "0:0" })).toEqual({
                ...row,
                tools: [],
            });
        } finally {
            await arm.stop();
            rmSync(root, { recursive: true, force: true });
        }
    }, 300_000);
});

describe.skipIf(opencode.ok)("the keyed arm of OpenCode, prerequisites", () => {
    it("names what is missing", () => {
        const reason = opencode.ok ? "" : opencode.reason;
        console.log(`[keyed-arm-opencode] SKIPPED: ${reason}`);
        expect(reason).not.toBe("");
    });
});
