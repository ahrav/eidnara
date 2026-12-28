/**
 * The keyed arm of Pi: one scripted text turn over an invented project, with the two tools of the log's server in Pi's
 * first model call and nothing of Eidnara loaded. No daemon runs, no credential is set, and no call is forwarded.
 */
import { describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { armSpec, keyedToolName, PiArm } from "../src/ab-eval/arms";
import type { CallRecord } from "../src/ab-eval/gateway";
import { lookup } from "../src/ab-eval/keyed-log";
import { sharedKeep } from "../src/ab-eval/sandbox";
import { pinnedNodeOnPath } from "../src/bedrock-peer/harness-runtime";

const node = pinnedNodeOnPath();
const reason = node.ok ? "" : node.reason;
/** Under `EIDNARA_E2E_REQUIRE_PI=1`, unmet prerequisites fail the run instead of skipping it. */
const REQUIRED = process.env.EIDNARA_E2E_REQUIRE_PI === "1";
const USER = "Say hello to the invented project.";

describe.skipIf(!node.ok)("the keyed arm of Pi", () => {
    it("offers the two tools in its first call and logs the turn it lived", async () => {
        const root = realpathSync(mkdtempSync(join(tmpdir(), "keyed-pi-")));
        const workdir = join(root, "work");
        mkdirSync(workdir);
        const calls: CallRecord[] = [];
        const forwarded: unknown[] = [];
        const arm = new PiArm(armSpec("pi-keyed"), {
            root,
            resultsDir: root,
            workdir,
            sandboxDir: "",
            enforceWindow: true,
            onCall: (record) => calls.push(record),
            fixtureBin: "/nonexistent/fixture",
            upstream: async (command) => {
                forwarded.push(command.input);
                throw new Error("the keyed arm of Pi forwards no call");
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
            expect({ answer, error }, arm.stderrTail()).toEqual({
                answer: "Hello.",
                error: undefined,
            });
            expect(forwarded).toEqual([]);
            const offered = calls[0]?.toolsOffered ?? [];
            expect(offered).toContain("mcp__keyed__lookup");
            expect(offered).toContain("mcp__keyed__search");
            expect(offered.filter((name) => name.includes("keyed"))).toEqual([
                keyedToolName("pi", "lookup"),
                keyedToolName("pi", "search"),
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

describe.skipIf(node.ok)("the keyed arm of Pi, prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1, and else name what is missing", () => {
        console.log(`[keyed-arm-pi] SKIPPED: ${reason}`);
        expect(REQUIRED, `EIDNARA_E2E_REQUIRE_PI=1 refuses to skip: ${reason}`).toBe(false);
        expect(reason).not.toBe("");
    });
});
