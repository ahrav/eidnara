import { afterEach, beforeEach, expect, it, spyOn } from "bun:test";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { HostModuleTransport } from "@eidnara/opencode/hooks/context/module-transport";
import { BARE_NOTICE } from "@eidnara/opencode/hooks/context/transform-session-client";
import { HostCallError } from "@eidnara/opencode/shared/host-client";
import { WaiterDetachedError } from "@eidnara/opencode/shared/host-lifecycle/policy";
import { createTestAgentSession, type TestAgentSession } from "./__tests__/agent-session";
import eidnaraPiExtension, { __test } from "./index";
import { EIDNARA_PI_SUBAGENT_ENV } from "./subagent-runner";

type Json = Record<string, unknown>;
type Call = Parameters<HostModuleTransport["call"]>[0];

const WITHOUT =
    "This request went out without the project's memory: Eidnara's daemon is not up yet.";
const AGAIN = "Eidnara's daemon is up: this request carries the project's memory again.";
const NOT_UP =
    "## Eidnara Status: Unavailable\n\nEidnara's daemon is not up yet: it is still starting. Memory is off in this session until then.";
const STARTING = "Memory capture: daemon still starting";
const UNCONFIRMED = "Memory capture: unconfirmed";

const saved = Object.fromEntries(
    ["XDG_CONFIG_HOME", "XDG_DATA_HOME", EIDNARA_PI_SUBAGENT_ENV].map((key) => [
        key,
        process.env[key],
    ]),
);
let root: string;
let harness: TestAgentSession | undefined;
let notices: string[];
let footer: (string | undefined)[];

beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "eidnara-pi-starting-"));
    // The memory of a session belongs to a project.
    execFileSync("git", ["init", "-q"], { cwd: root });
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
});

async function endSession(): Promise<void> {
    await harness?.dispose();
    harness = undefined;
    __test.clearPiEidnaraActive();
}

afterEach(async () => {
    await endSession();
    for (const [key, value] of Object.entries(saved)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    rmSync(root, { recursive: true, force: true });
});

const waitsForTheStart = () => new WaiterDetachedError("deadline");
const isRefused = () => Object.assign(new Error("dial"), { code: "ECONNREFUSED" });
const isBusy = () => new HostCallError("terminal", "busy", "server_busy");

/** A daemon in the place of the transport, which gives the session a route or none. */
async function withDaemon(
    isServed: boolean,
    answer: (call: Call) => unknown,
    drive: () => Promise<void>,
): Promise<void> {
    const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(async (input) => {
        const said = await answer(input);
        if (said instanceof Error) throw said;
        return said;
    });
    const route = spyOn(HostModuleTransport.prototype, "hasSessionRoute").mockReturnValue(isServed);
    try {
        await drive();
    } finally {
        await endSession();
        call.mockRestore();
        route.mockRestore();
    }
}

async function openSession(config: Json = {}): Promise<TestAgentSession> {
    mkdirSync(join(root, "config", "eidnara"), { recursive: true });
    writeFileSync(join(root, "config", "eidnara", "eidnara.jsonc"), JSON.stringify(config));
    notices = [];
    footer = [];
    harness = await createTestAgentSession({
        cwd: root,
        extensionFactories: [eidnaraPiExtension],
        ui: {
            notify: (message) => void notices.push(message),
            setStatus: (key, text) => {
                if (key === "eidnara-capture") footer.push(text);
            },
        },
    });
    return harness;
}

const passes = (input: Call) => {
    if (input.method === "transform.boundary") return { anchors: [] };
    return { state: input.method === "memory.capture.next" ? "ready" : "accepted" };
};

it("the_footer_says_that_the_daemon_is_still_starting", async () => {
    const queueFull = { state: "queue_full" };
    const cases: [string, boolean, unknown, string][] = [
        ["a call that waited for the start", false, waitsForTheStart(), STARTING],
        ["nothing that answers", false, isRefused(), STARTING],
        ["a busy daemon that serves the session", true, isBusy(), UNCONFIRMED],
        // The transport's reader takes this word for a daemon that is not there.
        ["the daemon's full queue", false, queueFull, UNCONFIRMED],
        ["the daemon's failed store", false, { state: "store_failed" }, UNCONFIRMED],
    ];
    for (const [name, isServed, failure, said] of cases) {
        let failing = "memory.capture";
        await withDaemon(
            isServed,
            (input) => (input.method === failing ? failure : passes(input)),
            async () => {
                const { session } = await openSession();
                const turn = async (text: string) => {
                    footer.length = 0;
                    await session.prompt(text);
                    await __test.settleMemoryCapture();
                    return footer;
                };
                // The drain behind the failed checkpoint ends with nothing to do, and repeats it.
                expect([name, ...(await turn("first")).slice(-2)]).toEqual([name, said, said]);
                failing = "none";
                expect([name, (await turn("second")).at(-1)]).toEqual([name, undefined]);
                failing = "memory.capture.next";
                expect([name, (await turn("third")).at(-1)]).toEqual([name, said]);
            },
        );
    }
});

it("the footer repeats the last failure of a checkpoint that nothing has made good", async () => {
    // What each drain meets, behind a checkpoint that waited for the start.
    for (const [drained, said] of [
        [{ state: "store_failed" }, UNCONFIRMED],
        [waitsForTheStart(), STARTING],
    ] as const) {
        let next: unknown = drained;
        await withDaemon(
            false,
            (input) => {
                if (input.method === "memory.capture") return waitsForTheStart();
                return input.method === "memory.capture.next" ? next : passes(input);
            },
            async () => {
                const { session } = await openSession();
                await session.prompt("first");
                await __test.settleMemoryCapture();
                expect(footer.at(-1)).toBe(said);
                // A drain by itself, as before a prompt, has nothing to do and tells of no other checkpoint.
                next = { state: "ready" };
                footer.length = 0;
                await session.extensionRunner?.emit({
                    type: "before_agent_start",
                    prompt: "",
                    systemPromptOptions: { cwd: root },
                } as never);
                await __test.settleMemoryCapture();
                expect(footer.at(-1)).toBe(said);
            },
        );
    }
});

it("a_request_without_memory_is_said_once_and_its_return_once", async () => {
    type Answer = "not up" | "store opens" | "served" | "served with a summary";
    const FOLDS = { history_summarizer: { model: "fixture/deterministic" } };
    // Pi has no case of a last output that goes out in the place of a pass: it serves none.
    const cases: [string, Json, [Answer, string[]][]][] = [
        [
            "a first start",
            {},
            [
                ["not up", [WITHOUT]],
                ["not up", []],
                ["store opens", []],
                ["served", [AGAIN]],
                ["served", []],
                ["not up", []],
            ],
        ],
        [
            "a session that has a summary",
            FOLDS,
            [
                ["served with a summary", []],
                ["not up", [WITHOUT]],
                ["not up", []],
                ["not up", []],
                ["served with a summary", [AGAIN]],
            ],
        ],
        [
            "memory that the user has turned off",
            { memory: { enabled: false } },
            [
                ["not up", []],
                ["served", []],
            ],
        ],
        [
            "the block of memory that the user has turned off",
            { memory: { auto_inject: { enabled: false } } },
            [
                ["not up", []],
                ["served", []],
            ],
        ],
    ];
    for (const [name, config, requests] of cases) {
        let answer: Answer = "served";
        await withDaemon(
            false,
            (input) => {
                if (input.method !== "transform") return passes(input);
                if (answer === "not up") return new WaiterDetachedError("deadline", "while queued");
                const body = input.body as Json;
                const rows = body.native_messages as { id: string }[];
                const text = "<project-memory>\nmem-1: Deliver it.\n</project-memory>";
                const m0 = {
                    id: "eidnara:synthetic:m0",
                    message: { role: "user", content: [{ type: "text", text }], timestamp: 0 },
                };
                const boundary =
                    answer === "served with a summary"
                        ? { mid: rows.at(-1)?.id, sequence: 1 }
                        : null;
                return {
                    status: "ok",
                    action: "HARD",
                    boundary,
                    base_revision: body.base_revision,
                    output_revision: `out-${String(body.base_revision)}`,
                    operations: [
                        { op: "insert", values: answer === "store opens" ? [] : [m0] },
                        { op: "keep", source: "input", start: 0, count: rows.length },
                    ].slice(answer === "store opens" ? 1 : 0),
                    project_memory:
                        answer === "store opens"
                            ? { kind: "withheld", state: "unavailable:store_starting" }
                            : { kind: "canonical" },
                };
            },
            async () => {
                const { session } = await openSession(config);
                for (const [index, [next, told]] of requests.entries()) {
                    answer = next;
                    notices.length = 0;
                    await session.prompt(`prompt ${index}`);
                    const said = notices.filter((notice) =>
                        [WITHOUT, AGAIN, BARE_NOTICE].includes(notice),
                    );
                    expect([name, index, next, said]).toEqual([name, index, next, told]);
                }
            },
        );
    }
});

it("a subagent's process tells of no request without memory", async () => {
    process.env[EIDNARA_PI_SUBAGENT_ENV] = "1";
    await withDaemon(false, waitsForTheStart, async () => {
        const { session, requests } = await openSession();
        await session.prompt("first");
        expect(requests).toHaveLength(1);
        expect(notices).toEqual([]);
    });
});

it("status_answers_at_once_where_the_daemon_is_not_connected", async () => {
    const cases: [string, boolean, Error, boolean][] = [
        ["the start", false, waitsForTheStart(), true],
        ["nothing that answers", false, isRefused(), true],
        ["a busy daemon that serves the session", true, isBusy(), false],
        // The time can run out on a daemon that is up and slow.
        ["a slow route", false, new WaiterDetachedError("deadline", "while it opened"), false],
    ];
    for (const [name, isServed, failure, isNotUp] of cases) {
        const times: unknown[] = [];
        await withDaemon(
            isServed,
            (input) => {
                if (input.method !== "session.status") return passes(input);
                times.push(input.timeoutMs);
                return failure;
            },
            async () => {
                const { session, sessionManager } = await openSession();
                await session.prompt("/eidnara-status");
                const texts = sessionManager
                    .getEntries()
                    .flatMap((entry) =>
                        entry.type === "custom" && entry.customType === "eidnara-status"
                            ? [(entry.data as { text: string }).text]
                            : [],
                    );
                expect([name, texts.length, texts[0] === NOT_UP]).toEqual([name, 1, isNotUp]);
                if (!isNotUp) {
                    const old = `Session status is unavailable: ${failure.message}`;
                    expect(texts[0]).toContain(old);
                }
                expect([name, times]).toEqual([name, [isServed ? undefined : 2_000]]);
            },
        );
    }
});
