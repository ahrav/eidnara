import { afterEach, beforeEach, expect, it, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    __resetProjectIdentityForTests,
    __setProjectIdentityTestHooks,
} from "@eidnara/opencode/features/context/project-identity";
import { resetKernelClientsForTest } from "@eidnara/opencode/hooks/context/kernel-transport";
import { HostModuleTransport } from "@eidnara/opencode/hooks/context/module-transport";
import type { KernelTransportCall } from "@eidnara/opencode/shared/kernel-client";
import { MAX_NOTICE_WORDS, wordsIn } from "@eidnara/opencode/shared/notice-limit";
import { everyLogCall } from "@eidnara/opencode/testing/every-log-call";
import {
    createCountingPi,
    fakeContext,
    fakeKernelResolver,
    toolResultMessage,
} from "./__tests__/test-utils";
import eidnaraPiExtension, { __test } from "./index";
import eidnaraSubagentExtension from "./subagent-entry";
import { EIDNARA_PI_SUBAGENT_ENV } from "./subagent-runner";

const WITHHELD =
    "What Eidnara withheld by `retention.transient_tools` is in no memory and no summary, so no search finds it. A tool that only reads can be run again for a fresh result.";
const NOT_ON =
    "What tools printed in this project's sessions was not searched: `source_capture.enabled` is not on in the user's file. A tool that only reads can be run again.";

const ENV = [EIDNARA_PI_SUBAGENT_ENV, "XDG_CONFIG_HOME", "XDG_DATA_HOME"];
const originalEnv = ENV.map((name) => [name, process.env[name]] as const);
const originalCwd = process.cwd();
let root: string;
let callSpy: { mockRestore: () => void } | undefined;
/** The methods that the daemon was called by. */
const methods: string[] = [];

beforeEach(() => {
    root = realpathSync.native(mkdtempSync(join(tmpdir(), "eidnara-pi-withheld-results-")));
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    mkdirSync(join(root, "config", "eidnara"), { recursive: true });
    mkdirSync(join(root, "checkout", ".git"), { recursive: true });
    process.chdir(join(root, "checkout"));
    __test.clearPiEidnaraActive();
    // A transport that a test file ahead of this one left was made ahead of any runtime, and starts no daemon.
    resetKernelClientsForTest();
    // A daemon that holds no memory and no summary.
    const { kernel } = fakeKernelResolver();
    callSpy = spyOn(HostModuleTransport.prototype, "call").mockImplementation(async (call) => {
        methods.push(call.method);
        return call.method === "eidnara_search"
            ? { content: [{ type: "text", text: "[]" }] }
            : kernel.reply(call as KernelTransportCall);
    });
});

afterEach(() => {
    callSpy?.mockRestore();
    process.chdir(originalCwd);
    for (const [name, value] of originalEnv) {
        if (value === undefined) delete process.env[name];
        else process.env[name] = value;
    }
    __test.clearPiEidnaraActive();
    __test.resetLoggedPiConfigDirs();
    __resetProjectIdentityForTests();
    rmSync(root, { recursive: true, force: true });
});

/** The tools of a session of Pi, and those of the child process of a subagent. */
const registrations = {
    session: async () => {
        const { pi, toolDefinitions } = createCountingPi();
        await eidnaraPiExtension(pi);
        return toolDefinitions;
    },
    child: async () => {
        const { pi, toolDefinitions, allHandlers } = createCountingPi();
        eidnaraSubagentExtension(pi);
        for (const handler of allHandlers.get("session_start") ?? []) await handler();
        return toolDefinitions;
    },
};

// Rejects a member that the loader, one of the two entries or the registry loses, one that goes by the parsed list alone,
// and an answer that differs by more than the query where one of the two words stands in a result of the listed tool.
for (const [when, transient_tools, said] of [
    ["a tool is listed", ["vault"], `\n${WITHHELD}`],
    ["the list cannot be read", "vault", `\n${WITHHELD}`],
    ["none is listed", [], ""],
] as const) {
    for (const [name, register] of Object.entries(registrations)) {
        it(`a miss of eidnara_search in a ${name} of Pi says where withheld results are while ${when}`, async () => {
            const file = join(root, "config", "eidnara", "eidnara.jsonc");
            const model = { history_summarizer: { model: "fixture/made" } };
            writeFileSync(file, JSON.stringify({ ...model, retention: { transient_tools } }));
            const search = (await register()).get("eidnara_search");
            const directory = process.cwd();
            const held = { ...toolResultMessage("c1", "a lantern hums"), toolName: "vault" };
            const ctx = fakeContext("ses", directory, ["entry-1"], [held as never]) as never;
            for (const [sources, where] of [
                [undefined, `the memories of ${directory}`],
                [["memory"], `the memories of ${directory}`],
                [["session"], "the summaries of this session"],
            ] as const) {
                const replies: (string | undefined)[] = [];
                for (const query of ["lantern", "umbrella"]) {
                    const args = { query, sources } as never;
                    const reply = await search?.execute("call", args, undefined, undefined, ctx);
                    const text = (reply?.content[0] as { text: string } | undefined)?.text;
                    // The user's file has no `source_capture`, which a session's search of every source says too.
                    // The child of a subagent is given nothing of what tools printed.
                    const isSaid = sources === undefined && name === "session";
                    expect(text?.slice(text.indexOf("No results found"))).toBe(
                        `No results found for "${query}" in ${where}.${said}${isSaid ? `\n${NOT_ON}` : ""}`,
                    );
                    replies.push(text?.replace(`"${query}"`, ""));
                }
                expect(replies[0]).toBe(replies[1]);
            }
        });
    }
}

// Rejects a child of a subagent, such as the context researcher, that is offered what tools printed or asks the daemon for it.
it("what tools printed is a source of a session's search where the switch is on, and of no child's", async () => {
    const file = join(root, "config", "eidnara", "eidnara.jsonc");
    const model = { history_summarizer: { model: "fixture/made" } };
    writeFileSync(file, JSON.stringify({ ...model, source_capture: { enabled: true } }));
    const ctx = fakeContext("ses", process.cwd()) as never;
    const asked = async (register: () => Promise<Map<string, unknown>>, sources?: string[]) => {
        const search = (await register()).get("eidnara_search") as ReturnType<
            Awaited<ReturnType<typeof registrations.session>>["get"]
        >;
        const before = methods.length;
        const args = { query: "lantern", ...(sources && { sources }) } as never;
        const reply = await search?.execute("call", args, undefined, undefined, ctx);
        return {
            offers: JSON.stringify([search?.description, search?.parameters]).includes(
                "tool_output",
            ),
            asks: methods.slice(before).includes("kernel.tool_output.search"),
            text: (reply?.content[0] as { text: string } | undefined)?.text,
        };
    };
    expect(await asked(registrations.session)).toMatchObject({ offers: true, asks: true });
    __test.clearPiEidnaraActive();
    expect(await asked(registrations.child)).toMatchObject({ offers: false, asks: false });
    expect(await asked(registrations.child, ["tool_output"])).toEqual({
        offers: false,
        asks: false,
        text: 'Error: unknown source: "tool_output". Supported sources: memory, session.',
    });
});

// Pi registers its tools once, and loads the settings again as a session enters a checkout that it has not seen. Rejects the
// member of the start, and one read anew for a checkout that has its settings.
it("a miss in a session of Pi goes by the list that each checkout's own load read", async () => {
    const file = join(root, "config", "eidnara", "eidnara.jsonc");
    const write = (transient_tools: string[]) => {
        const model = { history_summarizer: { model: "fixture/made" } };
        writeFileSync(file, JSON.stringify({ ...model, retention: { transient_tools } }));
    };
    write(["vault"]);
    const search = (await registrations.session()).get("eidnara_search");
    const isSaid = async (cwd: string) => {
        const args = { query: "lantern", sources: ["session"] } as never;
        const ctx = fakeContext("ses", cwd) as never;
        const reply = await search?.execute("call", args, undefined, undefined, ctx);
        return JSON.stringify(reply).includes("is in no memory and no summary");
    };
    const [repaired, listed] = ["repaired", "listed"].map((name) => join(root, name));
    for (const checkout of [repaired, listed])
        mkdirSync(join(checkout ?? "", ".git", "in"), { recursive: true });
    expect(await isSaid(process.cwd())).toBe(true);
    write([]);
    expect(await isSaid(repaired ?? "")).toBe(false);
    write(["vault"]);
    expect(await isSaid(listed ?? "")).toBe(true);
    expect([await isSaid(repaired ?? ""), await isSaid(process.cwd())]).toEqual([false, true]);
});

const PIPED_FILE_KEPT =
    "`retention.transient_tools` does not reach a file that you give beside piped input: Eidnara keeps the whole file. To keep a file out from now on, list `read`, leave the file out of the command, and have the agent read it with that tool.";

// Rejects a word under no list, one for a file at the start of a message, which the daemon knows, one for an opening with
// no closing behind it, one in a session with an interface, where nothing is piped, a second one in a session, a mark of the
// runtime in the place of the session's or one set ahead of a write that failed, a word on standard output, which carries
// the run's answer, a handler that takes the prompt, and a word or a log line that quotes the message or what was thrown.
for (const [when, transient_tools, told, home] of [
    ["a tool is listed", ["vault"], 1, false],
    ["the list cannot be read", "vault", 1, false],
    ["none is listed", [], 0, false],
    // The home directory is no project unless the user's file allows it. While Eidnara folds, a pass goes to the daemon there
    // all the same, and the file is kept in that session's store: rejects silence there. With folding and edits off nothing goes.
    ["a tool is listed, no project stands and Eidnara folds", ["vault"], 1, { enabled: true }],
    ["a tool is listed, no project stands and nothing folds", ["vault"], 0, { enabled: false }],
] as const) {
    it(`a run of Pi is told once in a session of a file beside piped input while ${when}`, async () => {
        const file = join(root, "config", "eidnara", "eidnara.jsonc");
        const model = {
            history_summarizer: { model: "fixture/made" },
            compaction: home || undefined,
        };
        writeFileSync(file, JSON.stringify({ ...model, retention: { transient_tools } }));
        if (home) __setProjectIdentityTestHooks({ homeDirectory: () => process.cwd() });
        const { pi, allHandlers } = createCountingPi();
        await eidnaraPiExtension(pi);
        const given = '<file name="/notes.md">\na lantern hums\n</file>\nWhat does it say?';
        /** Gives `text` as Pi's `input` event, and holds each handler to leaving the prompt as it is. */
        const give = (text: string, session: string, hasUI = false) => {
            const ctx = { ...fakeContext(session, process.cwd()), hasUI };
            const event = { type: "input", text, source: "interactive" };
            for (const handler of allHandlers.get("input") ?? [])
                expect(
                    (handler as (event: object, ctx: object) => unknown)(event, ctx),
                ).toBeUndefined();
        };
        const errors = spyOn(console, "error");
        const logs = everyLogCall(spyOn);
        /** What any writer was given of the notice: the log, the console and the two standard streams. */
        const said = () => logs.calls.filter(([text]) => String(text).includes("does not reach"));
        const line = [`[eidnara] ${PIPED_FILE_KEPT}`];
        try {
            give(given, "ses-a");
            give(`piped words${given}`, "ses-a", true);
            give(`piped words</file> and <file name="/notes.md"> is no file`, "ses-a");
            expect(said()).toEqual([]);
            for (const session of ["ses-a", "ses-a", "ses-b"]) give(`piped words${given}`, session);
            expect(said()).toEqual(Array(2 * told).fill(line));
            // A write that fails tells nobody, so the next such message of the session is told, and the one behind it is not.
            errors.mockImplementationOnce(() => {
                throw new Error("a lantern hums in /notes.md");
            });
            for (const _again of [1, 2, 3]) give(`piped words${given}`, "ses-c");
            expect(errors.mock.calls).toEqual(Array(4 * told).fill(line));
            expect(said()).toEqual(Array(3 * told).fill(line));
            const failed =
                "[eidnara][pi] WARN the notice of a file beside piped input was not shown";
            expect(logs.calls.filter(([text]) => String(text).includes("was not shown"))).toEqual(
                Array(told).fill([failed]),
            );
            for (const word of ["lantern", "notes.md", "piped words"])
                expect(logs.text()).not.toContain(word);
            expect(wordsIn(PIPED_FILE_KEPT)).toBeLessThanOrEqual(MAX_NOTICE_WORDS);
        } finally {
            logs.restore();
        }
    });
}
