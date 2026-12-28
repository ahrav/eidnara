/**
 * The keyed arm of OpenCode: one scripted text turn over an invented project, with the two tools of the log's server in
 * the first call of OpenCode's agent and nothing of Eidnara loaded. OpenCode titles the session through a call that the
 * gateway forwards; the test answers it, and any other forwarded call fails. No daemon runs and no credential is set.
 */
import { describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { armSpec, keyedToolName, OpencodeArm } from "../src/ab-eval/arms";
import { type CallRecord, type ConverseBody, classify } from "../src/ab-eval/gateway";
import { lookup } from "../src/ab-eval/keyed-log";
import { sharedKeep } from "../src/ab-eval/sandbox";
import type { ScriptedStep } from "../src/ab-eval/world";
import { CONVERSATION_ANSWER } from "../src/bedrock-peer/answers";
import { pinnedOpencodeOnPath } from "../src/bedrock-peer/harness-runtime";

const opencode = pinnedOpencodeOnPath();
const USER = "Say hello to the invented project.";

/** Where OpenCode reads its tool servers, and the command it is given for the log's. */
const CONFIG = "home/config/opencode.json";
const serverCommand = (given: any) => given.mcp.keyed.command;
const SERVER = join(import.meta.dir, "../src/ab-eval/keyed-server.ts");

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
            // The harness is given the Bun that runs the driver by its path, since an arm's PATH need hold none,
            // the server's file and the directory of this arm's log.
            const given = JSON.parse(readFileSync(join(root, CONFIG), "utf8"));
            expect(serverCommand(given)).toEqual([process.execPath, SERVER, join(root, "keyed")]);
            const live = async (key: string, user: string, steps: ScriptedStep[]) => {
                const turn = { index: 0, kind: "filler" as const, user, steps, factIds: [] };
                arm.setTurn({ key, turn, probe: null, deadlineAt: Date.now() + 120_000 });
                return arm.prompt(user, 120_000);
            };
            const { answer, error } = await live("0:0", USER, [{ kind: "text", text: "Hello." }]);
            expect({ answer, error }).toEqual({ answer: "Hello.", error: undefined });
            expect(refused).toEqual([]);
            // The title call offers no tool and can come in ahead of the agent's.
            const offered = calls.find((call) => call.caller !== "title")?.toolsOffered ?? [];
            expect(offered).toContain("keyed_lookup");
            expect(offered).toContain("keyed_search");
            expect(offered.filter((name) => name.includes("keyed")).sort()).toEqual([
                keyedToolName("opencode", "lookup"),
                keyedToolName("opencode", "search"),
            ]);
            expect(offered.filter((name) => name.includes("eidnara"))).toEqual([]);
            expect(() => arm.assertAlive("0:0")).not.toThrow();
            expect(arm.hostPid()).toBeUndefined();
            // The arm's sandbox shows the server's Bun to the harness, and nothing more than the off arm's.
            expect(sharedKeep([arm.spec])).toEqual([
                ...sharedKeep([armSpec("oc-off")]),
                dirname(process.execPath),
            ]);
            const row = { id: "0:0", session: 0, turn: 0, user: USER, answer };
            arm.logTurn(row);
            const log = join(arm.keyedDir, "turns.jsonl");
            expect(lookup(log, { id: "0:0" })).toEqual({
                ...row,
                tools: [],
            });
            // What a tool of the harness put out reaches the log in the form the harness sends it.
            const command = "echo invented-$((40000 + 1777))";
            await live("0:1", "Run the invented command.", [
                { kind: "tool", tool: "bash", command, description: "Print an invented value" },
                { kind: "text", text: "Done." },
            ]);
            arm.logTurn({ id: "0:1", session: 0, turn: 1, user: USER, answer: "Done." });
            const [use, ...others] = lookup(log, { id: "0:1" })?.tools ?? [];
            expect(others).toEqual([]);
            expect(use).toMatchObject({ name: "bash", input: { command } });
            expect(use?.output).toContain("invented-41777");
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
