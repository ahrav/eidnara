import { afterEach, beforeEach, expect, it, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionAPI, ExtensionUIContext } from "@earendil-works/pi-coding-agent";
import { __setProjectIdentityTestHooks } from "@eidnara/opencode/features/context/project-identity";
import { HostModuleTransport } from "@eidnara/opencode/hooks/context/module-transport";
import {
    BARE_NOTICE,
    refusedNotice,
} from "@eidnara/opencode/hooks/context/transform-session-client";
import { HostCallError } from "@eidnara/opencode/shared/host-client";
import { WaiterDetachedError } from "@eidnara/opencode/shared/host-lifecycle/policy";
import { createTestAgentSession, type TestAgentSession } from "./__tests__/agent-session";
import { createFakePi, fakeContext, fakeKernelResolver } from "./__tests__/test-utils";
import { registerCtxStatusCommand } from "./commands/eidnara-status";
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
    mkdirSync(join(root, ".git"));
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
    __setProjectIdentityTestHooks({});
    for (const [key, value] of Object.entries(saved)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    rmSync(root, { recursive: true, force: true });
});

const waitsForTheStart = () => new WaiterDetachedError("deadline");
const isRefused = () => Object.assign(new Error("dial"), { code: "ECONNREFUSED" });
const hasFailed = () => Object.assign(new Error("demand"), { code: "native_payload_missing" });
const isFull = () => Object.assign(new Error("full"), { code: "connections_full" });
const isLost = () => new HostCallError("outcome_unknown", "lost", "connection_dropped");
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
    const route = spyOn(HostModuleTransport.prototype, "hasSessionRoute").mockImplementation(
        (id) => (id === harness?.sessionManager.getSessionId()) === isServed,
    );
    try {
        await drive();
    } finally {
        await endSession();
        call.mockRestore();
        route.mockRestore();
    }
}

async function openSession(
    config: Json = {},
    custom?: ExtensionUIContext["custom"],
): Promise<TestAgentSession> {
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
            ...(custom ? { custom } : {}),
        },
    });
    return harness;
}

const passes = (input: Call) => {
    if (input.method === "transform.boundary") return { anchors: [] };
    return { state: input.method === "memory.capture.next" ? "ready" : "accepted" };
};

/** The memory block ahead of every message of the session. */
function servedBody(body: Json) {
    const rows = body.native_messages as { id: string }[];
    const text = "<project-memory>\nmem-1: Deliver it.\n</project-memory>";
    const m0 = {
        id: "eidnara:synthetic:m0",
        message: { role: "user", content: [{ type: "text", text }], timestamp: 0 },
    };
    return {
        status: "ok",
        action: "HARD",
        boundary: null,
        base_revision: body.base_revision,
        output_revision: `out-${String(body.base_revision)}`,
        operations: [
            { op: "insert", values: [m0] },
            { op: "keep", source: "input", start: 0, count: rows.length },
        ],
    };
}

it("the_footer_says_that_the_daemon_is_still_starting", async () => {
    const queueFull = { state: "queue_full" };
    const cases: [string, boolean, unknown, string][] = [
        ["a call that waited for the start", false, waitsForTheStart(), STARTING],
        ["nothing that answers", false, isRefused(), STARTING],
        ["a busy daemon that serves the session", true, isBusy(), UNCONFIRMED],
        // The transport's reader takes this word for a daemon that is not there.
        ["the daemon's full queue", false, queueFull, UNCONFIRMED],
        // The daemon can hold the batch, and its route went with the connection.
        ["a daemon that was lost behind the batch", false, isLost(), UNCONFIRMED],
        ["a daemon with no place left", false, isFull(), UNCONFIRMED],
        ["a start that failed for good", false, hasFailed(), UNCONFIRMED],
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
                // The drain behind the failed checkpoint has the daemon's answer, so no start is under way any more.
                expect([name, ...(await turn("first")).slice(-2)]).toEqual([
                    name,
                    said,
                    UNCONFIRMED,
                ]);
                failing = "none";
                const cleared = await turn("second");
                expect([name, cleared.length > 0, cleared.at(-1)]).toEqual([name, true, undefined]);
                failing = "memory.capture.next";
                expect([name, (await turn("third")).at(-1)]).toEqual([name, said]);
            },
        );
    }
});

it("the footer keeps the word of a drain that failed until one is answered", async () => {
    // What the drain meets, behind a checkpoint that waited for the start.
    for (const [failure, said] of [
        [{ state: "store_failed" }, UNCONFIRMED],
        [waitsForTheStart(), STARTING],
    ] as const) {
        let drained: unknown = failure;
        await withDaemon(
            false,
            (input) => {
                if (input.method === "memory.capture") return waitsForTheStart();
                return input.method === "memory.capture.next" ? drained : passes(input);
            },
            async () => {
                const { session } = await openSession();
                await session.prompt("first");
                await __test.settleMemoryCapture();
                expect(footer.at(-1)).toBe(said);
                drained = { state: "ready" };
                footer.length = 0;
                await session.prompt("second");
                await __test.settleMemoryCapture();
                expect(footer.slice(-2)).toEqual([STARTING, UNCONFIRMED]);
            },
        );
    }
});

// Rejects two notices for one request, a status that names a refusal while the daemon is away, and a count that such a
// request sets back.
it("a_daemon_that_is_not_up_and_a_session_that_is_refused_are_told_each_by_its_own_requests", async () => {
    const REFUSED = refusedNotice(
        { kind: "declined", servedLastApplied: false, refusedFor: "form" },
        "pi",
    ) as string;
    let answer: "not up" | "refuses" | "served" = "not up";
    await withDaemon(
        false,
        (input) => {
            // Without an answer of the daemon the status is a text and no dialog.
            if (input.method === "session.status") return new Error("no answer");
            if (input.method !== "transform" && input.method !== "transform.boundary")
                return passes(input);
            if (answer === "not up") return waitsForTheStart();
            if (input.method === "transform.boundary") return passes(input);
            return answer === "served"
                ? servedBody(input.body as Json)
                : new HostCallError("terminal", "refused", "unrecognized_request_shape");
        },
        async () => {
            const { session, sessionManager } = await openSession({
                history_summarizer: { model: "fixture/deterministic" },
            });
            for (const [says, told, stands] of [
                ["not up", [WITHOUT], false],
                ["refuses", [], false],
                ["not up", [], false],
                ["refuses", [REFUSED], true],
                ["not up", [], false],
                ["refuses", [], true],
                ["served", [AGAIN], false],
            ] as const) {
                answer = says;
                const before = notices.length;
                await session.prompt("go on");
                const said = notices.slice(before);
                expect([says, said.filter((text) => /^(?:This|Eidnara)/.test(text))]).toEqual([
                    says,
                    [...told],
                ]);
                await session.prompt("/eidnara-status");
                const entry = sessionManager.getEntries().at(-1) as unknown as { data?: Json };
                expect([says, String(entry.data?.text).includes(REFUSED)]).toEqual([says, stands]);
            }
        },
    );
});

it("a_request_without_memory_and_its_return_are_each_said_once_in_an_outage", async () => {
    type Answer = "not up" | "store opens" | "no memories" | "served" | "served with a summary";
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
                ["no memories", []],
                ["served", [AGAIN]],
                ["served", []],
                // A second outage of the session is told anew, and so is its end.
                ["not up", [WITHOUT]],
                ["not up", []],
                ["served", [AGAIN]],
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
            "memory that the user has turned off in a session that has a summary",
            { ...FOLDS, memory: { enabled: false } },
            [
                ["served with a summary", []],
                ["not up", []],
                ["not up", [BARE_NOTICE]],
                ["served with a summary", []],
            ],
        ],
        [
            "a session in the user's home, which is no project",
            FOLDS,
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
                // The first call of a pass meets the start.
                if (answer === "not up") return waitsForTheStart();
                if (input.method !== "transform") return passes(input);
                const body = input.body as Json;
                const rows = body.native_messages as { id: string }[];
                const whole = servedBody(body);
                const boundary =
                    answer === "served with a summary"
                        ? { mid: rows.at(-1)?.id, sequence: 1 }
                        : null;
                return {
                    ...whole,
                    boundary,
                    operations: whole.operations.slice(
                        answer === "store opens" || answer === "no memories" ? 1 : 0,
                    ),
                    project_memory:
                        answer === "store opens"
                            ? { kind: "withheld", state: "unavailable:store_starting" }
                            : { kind: "canonical" },
                };
            },
            async () => {
                const isHome = name === "a session in the user's home, which is no project";
                __setProjectIdentityTestHooks(isHome ? { homeDirectory: () => root } : {});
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

// Rejects one notice for both causes, a notice at every request, one where nothing lacks the project's memory, and a
// return that waits for the block.
it("a_daemon_that_gave_no_answer_is_told_once_in_an_outage_as_the_cause_and_once_at_the_first_request_that_it_serves", async () => {
    const SILENT =
        "This request went out without the project's memory: Eidnara's daemon gave no answer.";
    const ANSWERS =
        "Eidnara's daemon answers again: this request went out as Eidnara prepared it now.";
    const REFUSED = refusedNotice(
        { kind: "declined", servedLastApplied: false, refusedFor: "form" },
        "pi",
    ) as string;
    type Answer = "no answer" | "lost" | "not up" | "refuses" | "no block" | "served" | "a summary";
    const FOLDS = { history_summarizer: { model: "fixture/deterministic" } };
    const untold: [Answer, string[]][] = [
        ["a summary", []],
        ["no answer", []],
        ["no answer", [BARE_NOTICE]],
        ["no block", []],
    ];
    const cases: [string, Json, [Answer, string[]][]][] = [
        [
            "a session of a project",
            {},
            [
                ["no answer", [SILENT]],
                ["no answer", []],
                ["no block", [ANSWERS]],
                ["served", []],
                ["no answer", [SILENT]],
                ["no answer", []],
                ["served", [ANSWERS]],
            ],
        ],
        [
            "a session that has a summary",
            FOLDS,
            [
                ["a summary", []],
                ["no answer", [SILENT]],
                ["no answer", []],
                ["no answer", []],
                ["a summary", [ANSWERS]],
            ],
        ],
        [
            "a daemon on its way up that then gives no answer",
            {},
            [
                ["not up", [WITHOUT]],
                ["no answer", [SILENT]],
                ["no block", [ANSWERS]],
                ["served", [AGAIN]],
            ],
        ],
        [
            "a daemon that was lost behind the request",
            FOLDS,
            [
                ["a summary", []],
                ["lost", [SILENT]],
                ["no answer", []],
                ["a summary", [ANSWERS]],
            ],
        ],
        [
            "a session that is refused as well",
            {},
            [
                ["refuses", []],
                ["no answer", [SILENT]],
                ["refuses", [REFUSED]],
                ["no answer", []],
                ["served", [ANSWERS]],
            ],
        ],
        ["memory that is off", { ...FOLDS, memory: { enabled: false } }, untold],
        ["a block that is off", { ...FOLDS, memory: { auto_inject: { enabled: false } } }, untold],
        ["the user's home", FOLDS, untold],
        ["a fold of an earlier version", {}, [["no answer", []]]],
    ];
    for (const [name, config, requests] of cases) {
        let answer: Answer = "served";
        await withDaemon(
            true,
            (input) => {
                if (!input.method.startsWith("transform")) return passes(input);
                if (answer === "no answer")
                    return new HostCallError("outcome_unknown", "no answer", "request_deadline");
                if (answer === "lost") return isLost();
                if (answer === "not up") return waitsForTheStart();
                if (input.method === "transform.boundary") return passes(input);
                if (answer === "refuses")
                    return new HostCallError("terminal", "refused", "unrecognized_request_shape");
                const whole = servedBody(input.body as Json);
                if (answer === "no block")
                    return { ...whole, operations: whole.operations.slice(1) };
                const rows = (input.body as Json).native_messages as { id: string }[];
                const boundary = { mid: rows.at(-1)?.id, sequence: 1 };
                return answer === "a summary" ? { ...whole, boundary } : whole;
            },
            async () => {
                const isHome = name === "the user's home";
                __setProjectIdentityTestHooks(isHome ? { homeDirectory: () => root } : {});
                const { session, sessionManager } = await openSession(config);
                if (name === "a fold of an earlier version") {
                    const message = {
                        role: "user",
                        content: "an earlier prompt",
                        timestamp: 1_000,
                    };
                    const first = sessionManager.appendMessage(message as never);
                    const memory = "<project-memory>\nmem-1: Deliver it.\n</project-memory>";
                    sessionManager.appendCompaction(memory, first, 10);
                }
                const kept = [WITHOUT, AGAIN, SILENT, ANSWERS, REFUSED, BARE_NOTICE];
                for (const [index, [next, told]] of requests.entries()) {
                    answer = next;
                    notices.length = 0;
                    await session.prompt(`prompt ${index}`);
                    const said = notices.filter((notice) => kept.includes(notice));
                    expect([name, index, next, said]).toEqual([name, index, next, told]);
                }
            },
        );
    }
});

// Rejects a word on a return that is spent on a request which never went out.
it.each([
    [
        "no answer",
        new HostCallError("outcome_unknown", "no answer", "request_deadline"),
        "Eidnara's daemon answers again: this request went out as Eidnara prepared it now.",
    ],
    ["a daemon that is not up", waitsForTheStart(), AGAIN],
])("keeps the word on a return behind %s for a request that goes out, behind one that the user stopped while its notes were told of", async (_what, failure, back) => {
    let isSilent = true;
    let hasNote = false;
    const asked = Promise.withResolvers<void>();
    const held = Promise.withResolvers<void>();
    const answers = async (input: Call) => {
        if (input.method === "transform.ack") {
            asked.resolve();
            await held.promise;
            return { ok: true };
        }
        if (isSilent && input.method.startsWith("transform")) return failure;
        if (input.method !== "transform") return passes(input);
        const note_deliveries = hasNote ? [{ transform_pass_id: "pass-1" }] : [];
        return { ...servedBody(input.body as Json), note_deliveries };
    };
    await withDaemon(back !== AGAIN, answers, async () => {
        const { session, requests } = await openSession();
        const told = () => notices.filter((notice) => notice.includes("Eidnara's daemon"));
        await session.prompt("first");
        expect([requests.length, told().length]).toEqual([1, 1]);
        isSilent = false;
        hasNote = true;
        const stopped = session.prompt("second");
        await asked.promise;
        const stop = session.abort();
        held.resolve();
        await Promise.all([stopped.catch(() => undefined), stop]);
        expect([requests.length, told().length]).toEqual([1, 1]);
        hasNote = false;
        await session.prompt("third");
        expect([requests.length, ...told().slice(1)]).toEqual([2, back]);
    });
});

it("tells once of a session that goes on behind a switch that was called off, and the next session of its own requests", async () => {
    let isUp = false;
    const answers = (input: Call) => {
        if (!isUp) return waitsForTheStart();
        return input.method === "transform" ? servedBody(input.body as Json) : passes(input);
    };
    await withDaemon(false, answers, async () => {
        const { session, sessionManager } = await openSession();
        const said = () => notices.filter((notice) => [WITHOUT, AGAIN].includes(notice));
        await session.prompt("first");
        await session.extensionRunner?.emit({ type: "session_before_switch", reason: "new" });
        await session.prompt("second");
        isUp = true;
        await session.prompt("third");
        expect(said()).toEqual([WITHOUT, AGAIN]);
        // Another session of the same process, as behind /new, has had no word of its own yet.
        const earlier = sessionManager.getSessionId();
        sessionManager.newSession();
        expect(sessionManager.getSessionId()).not.toBe(earlier);
        await session.prompt("fourth");
        expect(said()).toEqual([WITHOUT, AGAIN]);
        isUp = false;
        sessionManager.newSession();
        await session.prompt("fifth");
        isUp = true;
        await session.prompt("sixth");
        expect(said()).toEqual([WITHOUT, AGAIN, WITHOUT, AGAIN]);
    });
});

it("says nothing of a request that has the memory in the fold of an earlier version", async () => {
    for (const [memory, times] of [
        ["\n\n<project-memory>\nmem-1: Deliver it.\n</project-memory>", 0],
        ["\n\n<project-memory>\nmem-1: Deliver it.\n</project-memory>\n", 0],
        ["", 1],
        ["\n\nThe block ended in\n</project-memory>\nand mem-1 was its row.", 1],
    ] as const) {
        await withDaemon(false, waitsForTheStart, async () => {
            const { session, sessionManager, requests } = await openSession();
            const kept = sessionManager.appendMessage({
                role: "user",
                content: "an earlier prompt",
                timestamp: 1_000,
            });
            const history = "<session-history>\nIt began.\n</session-history>";
            sessionManager.appendCompaction(`${history}${memory}`, kept, 10);
            await session.prompt("go on");
            expect(JSON.stringify(requests[0]?.messages).includes("mem-1")).toBe(memory !== "");
            const said = notices.filter((notice) => notice === WITHOUT);
            expect([memory, said.length]).toEqual([memory, times]);
        });
    }
});

// Rejects "without the project's memory" for requests that have it in the fold of an earlier version.
it("says of a store that could not be written what memory the requests had in the fold of an earlier version", async () => {
    const full = (input: Call) => {
        if (input.method !== "transform") return passes(input);
        const words = "store: store: storage backend: database or disk is full";
        throw new HostCallError("terminal", words, "transform_failed");
    };
    for (const [memory, sent] of [
        [
            "\n\n<project-memory>\nmem-1: Deliver it.\n</project-memory>",
            "with the memory that the session had, also what you marked or erased since",
        ],
        ["", "without the project's memory"],
    ] as const) {
        await withDaemon(false, full, async () => {
            const { session, sessionManager, requests } = await openSession();
            const kept = sessionManager.appendMessage({
                role: "user",
                content: "an earlier prompt",
                timestamp: 1_000,
            });
            const history = "<session-history>\nIt began.\n</session-history>";
            sessionManager.appendCompaction(`${history}${memory}`, kept, 10);
            for (const prompt of ["one", "two", "three"]) await session.prompt(prompt);
            for (const { messages } of requests)
                expect(JSON.stringify(messages).includes("mem-1")).toBe(memory !== "");
            expect(notices.filter((notice) => notice.includes("the last three"))).toEqual([
                `Eidnara could not write its store, so the last three requests of this session went out ${sent}. The disk of its data root may be full or read-only. Eidnara's log has the reason.`,
            ]);
        });
    }
});

it("a pass that the daemon served goes out, also where a fold of the branch has no text for its summary", async () => {
    const serves = (input: Call) =>
        input.method === "transform" ? servedBody(input.body as Json) : passes(input);
    for (const summary of [undefined, { parts: ["\n</project-memory>"] }]) {
        await withDaemon(false, serves, async () => {
            const { session, sessionManager, requests } = await openSession();
            const kept = sessionManager.appendMessage({
                role: "user",
                content: "an earlier prompt",
                timestamp: 1_000,
            });
            // Pi's codec reads such a summary as an empty one.
            sessionManager.appendCompaction(summary as never, kept, 10);
            await session.prompt("go on");
            expect(JSON.stringify(requests[0]?.messages)).toContain("mem-1: Deliver it.");
        });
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
        ["a daemon that was lost behind the request", false, isLost(), false],
        ["a daemon with no place left", false, isFull(), false],
        ["a start that failed for good", false, hasFailed(), false],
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

it("a first status that the daemon answers inside the bound opens the dialog, whose own reads have the transport's time", async () => {
    const times: unknown[] = [];
    const status = {
        usage: { current_total_input_tokens: 42_000, context_limit_tokens: 100_000 },
        boundary_present: true,
        coverage_ordinal: 12,
        history_segment_count: 4,
    };
    const answers = (input: Call) => {
        if (input.method !== "session.status") return passes(input);
        times.push(input.timeoutMs);
        return { result: status };
    };
    await withDaemon(false, answers, async () => {
        let opened = 0;
        // Pi's interface, which builds the dialog. The test asks it for one more read, as its timer does each second.
        const custom = (async (factory: unknown) => {
            type Dialog = { refresh(): Promise<void>; dispose?(): void };
            const build = factory as (...args: unknown[]) => Dialog;
            const theme = {
                fg: (_name: string, text: string) => text,
                bold: (text: string) => text,
            };
            const dialog = build(
                { requestRender: () => undefined, terminal: { columns: 160, rows: 200 } },
                theme,
                undefined,
                () => undefined,
            );
            opened += 1;
            await dialog.refresh();
            dialog.dispose?.();
            return true;
        }) as ExtensionUIContext["custom"];
        const folds = { history_summarizer: { model: "fixture/deterministic" } };
        const { session, sessionManager } = await openSession(folds, custom);
        await session.prompt("/eidnara-status");
        const texts = sessionManager
            .getEntries()
            .filter((entry) => entry.type === "custom" && entry.customType === "eidnara-status");
        expect([opened, texts.length, times]).toEqual([1, 0, [2_000, undefined]]);
    });
});

it("a status asked over RPC in a start is answered by a notification, where Pi draws no entry", async () => {
    const fake = createFakePi();
    const appended: unknown[] = [];
    const pi = {
        ...fake.pi,
        appendEntry: (...entry: unknown[]) => void appended.push(entry),
    } as unknown as ExtensionAPI;
    registerCtxStatusCommand(pi, {
        moduleClient: {
            call: async () => {
                throw waitsForTheStart();
            },
            hasSessionRoute: () => false,
        },
        kernelClient: fakeKernelResolver().kernelClient,
        resolveProjectSettings: () => ({ projectIdentity: "proj", beginsWithMemories: true }),
    });
    const notified: unknown[] = [];
    const ui = { notify: (...said: unknown[]) => void notified.push(said) };
    const { handler } = fake.commands.get("eidnara-status") as {
        handler: (args: string, ctx: unknown) => Promise<void>;
    };
    await handler("", { ...fakeContext("ses-rpc", root), mode: "rpc", ui });
    expect([notified, appended]).toEqual([[[NOT_UP, "info"]], []]);
});
