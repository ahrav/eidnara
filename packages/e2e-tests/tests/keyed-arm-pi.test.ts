/**
 * The keyed arm of Pi: one scripted text turn over an invented project, with the two tools of the log's server in Pi's
 * first model call and nothing of Eidnara loaded. No daemon runs, no credential is set, and no call is forwarded.
 */
import { describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { armSpec, keyedToolName, PiArm } from "../src/ab-eval/arms";
import type { CallRecord } from "../src/ab-eval/gateway";
import { lookup } from "../src/ab-eval/keyed-log";
import { sharedKeep } from "../src/ab-eval/sandbox";
import type { ScriptedStep } from "../src/ab-eval/world";
import { pinnedNodeOnPath } from "../src/bedrock-peer/harness-runtime";

const node = pinnedNodeOnPath();
const reason = node.ok ? "" : node.reason;
/** Under `EIDNARA_E2E_REQUIRE_PI=1`, unmet prerequisites fail the run instead of skipping it. */
const REQUIRED = process.env.EIDNARA_E2E_REQUIRE_PI === "1";
const USER = "Say hello to the invented project.";

/** Where Pi reads its tool servers, and the command it is given for the log's. */
const CONFIG = "home/.pi/agent/mcp.json";
const serverCommand = ({ mcpServers }: any) => [mcpServers.keyed.command, ...mcpServers.keyed.args];
const SERVER = join(import.meta.dir, "../src/ab-eval/keyed-server.ts");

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
            expect({ answer, error }, arm.stderrTail()).toEqual({
                answer: "Hello.",
                error: undefined,
            });
            expect(forwarded).toEqual([]);
            const offered = calls[0]?.toolsOffered ?? [];
            expect(offered).toContain("mcp__keyed__lookup");
            expect(offered).toContain("mcp__keyed__search");
            expect(offered.filter((name) => name.includes("keyed")).sort()).toEqual([
                keyedToolName("pi", "lookup"),
                keyedToolName("pi", "search"),
            ]);
            expect(offered.filter((name) => name.includes("eidnara"))).toEqual([]);
            expect(() => arm.assertAlive("0:0")).not.toThrow();
            expect(arm.hostPid()).toBeUndefined();
            // The arm's sandbox shows the server's Bun to the harness, and nothing more than the off arm's.
            expect(sharedKeep([arm.spec])).toEqual([
                ...sharedKeep([armSpec("pi-off")]),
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

describe.skipIf(node.ok)("the keyed arm of Pi, prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1, and else name what is missing", () => {
        console.log(`[keyed-arm-pi] SKIPPED: ${reason}`);
        expect(REQUIRED, `EIDNARA_E2E_REQUIRE_PI=1 refuses to skip: ${reason}`).toBe(false);
        expect(reason).not.toBe("");
    });
});
