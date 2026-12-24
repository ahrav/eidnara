import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    keepWindow,
    type RingRequest,
    ScriptedRingDaemon,
} from "@eidnara/opencode/hooks/context/__tests__/scripted-ring-daemon";
import { probeCapabilities } from "@eidnara/shm-native";

import { createTestAgentSession, type TestAgentSession } from "../__tests__/agent-session";
import eidnaraPiExtension, { __test } from "../index";
import { EIDNARA_PI_SUBAGENT_ENV } from "../subagent-runner";

/**
 * A whole Pi session over the plugin's real transport and real rings, whose daemon folds every
 * pass at once and is late with one background call, `memory.capture.next`, which the capture
 * drain sends as each run starts.
 *
 * Every call of one session passes through one serial lane of the module transport, so the
 * turn's `transform.boundary` and `transform` wait behind the capture call. A capture call that
 * takes two seconds holds each request to the model for two seconds. One that takes eight is
 * never overtaken: the pass gives up at its discovery budget, sends no transform at all, and Pi's
 * own array goes out with no fold and no project memory, with no word to the user. These cases
 * state that a request the daemon would have folded at once is folded, and fail.
 *
 * The cases need the native addon (`bun run --cwd packages/shm-native build:native`) and are
 * skipped without it.
 */

const NATIVE = probeCapabilities().available;
const FOLD_TITLE = "## 1-2 · the fold of the daemon";
const FOLD = `<session-history>\n${FOLD_TITLE}\n</session-history>`;

const saved = {
    XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
    XDG_DATA_HOME: process.env.XDG_DATA_HOME,
};
let root: string;
let harness: TestAgentSession | undefined;
let daemon: ScriptedRingDaemon;

beforeEach(async () => {
    if (!NATIVE) return;
    daemon = await ScriptedRingDaemon.start();
    root = mkdtempSync(join(tmpdir(), "eidnara-pi-late-background-"));
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    mkdirSync(join(root, "config", "eidnara"), { recursive: true });
    writeFileSync(
        join(root, "config", "eidnara", "eidnara.jsonc"),
        JSON.stringify({
            history_summarizer: { model: "fixture/deterministic" },
            host: { connection_file: daemon.connectionFile },
        }),
    );
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    __test.clearPiEidnaraActive();
});

afterEach(async () => {
    if (!NATIVE) return;
    await harness?.dispose();
    harness = undefined;
    __test.clearPiEidnaraActive();
    await daemon.stop();
    for (const [key, value] of Object.entries(saved)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    rmSync(root, { recursive: true, force: true });
});

const methodOf = (request: RingRequest) => String(request.json.method ?? request.json.op);

/** A daemon that folds each transform at once and answers `memory.capture.next` after `lateMs`. */
function lateCapture(lateMs: number): void {
    daemon.script = (request) => {
        const method = methodOf(request);
        if (method === "transform") {
            const kept = keepWindow(request.json);
            const first = {
                id: "eidnara:synthetic:m0",
                message: { role: "user", content: [{ type: "text", text: FOLD }], timestamp: 0 },
            };
            request.link.respond(request.header, {
                ...kept,
                operations: [{ op: "insert", values: [first] }, ...(kept.operations as unknown[])],
            });
            return "handled";
        }
        if (method !== "memory.capture.next") return undefined;
        setTimeout(() => {
            if (!request.link.closed && !request.link.peer.peerClosed()) daemon.answer(request);
        }, lateMs);
        return "handled";
    };
}

/** Runs four turns and returns, for each, whether the request to the model held the daemon's fold. */
async function foldedTurns(): Promise<boolean[]> {
    harness = await createTestAgentSession({ cwd: root, extensionFactories: [eidnaraPiExtension] });
    const folded: boolean[] = [];
    for (const text of ["first question", "second question", "third question", "fourth question"]) {
        await harness.session.prompt(text);
        folded.push(JSON.stringify(harness.requests.at(-1)?.messages).includes(FOLD_TITLE));
    }
    return folded;
}

describe.skipIf(!NATIVE)("a Pi session whose daemon is late with a background call", () => {
    it("folds every turn when memory.capture.next is answered at once", async () => {
        lateCapture(0);
        expect(await foldedTurns()).toEqual([true, true, true, true]);
    }, 60_000);

    it("folds every turn when memory.capture.next is answered after eight seconds", async () => {
        lateCapture(8_000);
        expect(await foldedTurns()).toEqual([true, true, true, true]);
        // The daemon was asked to fold each turn.
        expect(daemon.requests("transform")).toHaveLength(4);
    }, 120_000);
});
